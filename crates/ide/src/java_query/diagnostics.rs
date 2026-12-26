use std::{collections::HashSet, ops::Range};

use base_db::{Db, SourceFile};
use hir::{Constant, Semantics};
use sqlparser::{
    dialect::{GenericDialect, MsSqlDialect, MySqlDialect, PostgreSqlDialect},
    parser::{Parser, ParserError},
    tokenizer::{Location, Token, Tokenizer},
};
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, TextRange, TextSize,
};

use super::{jpql, lex, live_check, source, Dialect};
use crate::spring_spel::JavaStringSource;
use crate::{Diagnostic, DiagnosticCode, Severity};

struct QueryPiece {
    file: SourceFile,
    query: Range<usize>,
    start: TextSize,
    decoded: Option<JavaStringSource>,
}

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<Diagnostic> {
    let root = base_db::parse(db, file).syntax_node();
    let sema = Semantics::new(db);
    let mut diagnostics = Vec::new();
    let mut reported_sql = HashSet::new();
    // 第一次用到时才解析实时结构
    let checker = std::cell::OnceCell::new();
    let checker = || {
        checker
            .get_or_init(|| live_check::Checker::new(db, file))
            .as_ref()
    };
    source::scan(
        db,
        &sema,
        file,
        &root,
        None,
        &mut |file, expr, dialect, annotation| {
            let mut query = StaticQuery::default();
            if !query.append(db, &sema, file, &expr, dialect) {
                return None;
            }
            let StaticQuery {
                mut text, pieces, ..
            } = query;
            let range_of = |problem: &Range<usize>, length: usize| {
                pieces
                    .iter()
                    .find_map(
                        |QueryPiece {
                             file: piece_file,
                             query: piece,
                             start,
                             decoded,
                         }| {
                            (*piece_file == file
                                && (piece.contains(&problem.start)
                                    || problem.is_empty()
                                        && problem.start == length
                                        && piece.end == length))
                                .then(|| {
                                    let range = problem.start - piece.start
                                        ..problem.end.min(piece.end) - piece.start;
                                    decoded.as_ref().map_or_else(
                                        || {
                                            TextRange::new(
                                                *start + TextSize::try_from(range.start).unwrap(),
                                                *start + TextSize::try_from(range.end).unwrap(),
                                            )
                                        },
                                        |decoded| decoded.range(range.clone()),
                                    )
                                })
                        },
                    )
                    .unwrap_or_else(|| expr.syntax().text_range())
            };
            let (problem, message, prefix) = if dialect == Dialect::Sql {
                let Some((span, message)) = sql_problem(&text) else {
                    for (span, code, message) in checker()?.query(&text) {
                        let range = range_of(&span, text.len());
                        if reported_sql.insert((range, message.clone())) {
                            diagnostics.push(Diagnostic {
                                range,
                                message: format!("SQL: {message}"),
                                severity: Severity::Warning,
                                code,
                                unused: false,
                            });
                        }
                    }
                    return None;
                };
                (span, message, "SQL")
            } else {
                let repository = annotation.filter(|annotation| {
                    source::annotation_name(db, file, annotation).as_deref()
                        == Some("org/springframework/data/jpa/repository/Query")
                });
                let params = repository
                    .clone()
                    .map(|annotation| source::query_params(db, file, Some(annotation)));
                let mut positional_expression = false;
                let mut synthetic_bindings = Vec::new();
                let mut templated_entities = Vec::new();
                let mut like_bindings = Vec::new();
                if repository.is_some() {
                    text = spring_query(
                        &text,
                        &mut positional_expression,
                        &mut synthetic_bindings,
                        &mut templated_entities,
                    );
                    if text.contains('%') {
                        text = spring_like_query(&text, &mut like_bindings);
                    }
                }
                let (problem, message) = match hql_syntax::validate(&text) {
                    Err(hql_syntax::ValidationError::Limit(_)) => return None,
                    Err(hql_syntax::ValidationError::Syntax(error)) => (error.span, error.message),
                    Ok(()) => jpql::semantic_problem(
                        db,
                        file,
                        &text,
                        params.as_deref(),
                        positional_expression,
                        &synthetic_bindings,
                        &templated_entities,
                        repository
                            .as_ref()
                            .filter(|_| !templated_entities.is_empty())
                            .and_then(|annotation| {
                                source::query_domain(db, &sema, file, annotation)
                            })
                            .as_ref(),
                        &like_bindings,
                    )?,
                };
                (problem, message, "JPQL")
            };
            let range = range_of(&problem, text.len());
            if dialect == Dialect::Sql && !reported_sql.insert((range, message.clone())) {
                return None;
            }
            diagnostics.push(Diagnostic {
                range,
                message: format!("{prefix}: {message}"),
                severity: Severity::Error,
                code: DiagnosticCode::SyntaxError,
                unused: false,
            });
            None::<()>
        },
    );
    diagnostics.extend(super::unbound::diagnostics(db, file, &root, &sema));
    if root
        .descendants()
        .filter_map(ast::Annotation::cast)
        .any(|annotation| {
            annotation
                .name()
                .and_then(|name| name.segments().last().cloned())
                .is_some_and(|name| name == "Entity")
        })
    {
        if let Some(checker) = checker() {
            diagnostics.extend(checker.mappings(db, file, &root));
        }
    }
    diagnostics
}

// Keep query byte offsets intact so diagnostics still point to the original Java string.
fn spring_query(
    text: &str,
    positional_expression: &mut bool,
    synthetic_bindings: &mut Vec<usize>,
    templated_entities: &mut Vec<usize>,
) -> String {
    let mut result = text.to_owned();
    let mut copied_through = 0;
    for token in lex(text, Dialect::Jpql) {
        if token.start < copied_through {
            continue;
        }
        let rest = &text[token.start..];
        if rest.starts_with("#{#entityName}") {
            let end = token.start + "#{#entityName}".len();
            result.replace_range(
                token.start..end,
                &format!("_{:width$}", "", width = end - token.start - 1),
            );
            templated_entities.push(token.start);
            copied_through = end;
        } else if spring_binding(rest) {
            let body = &rest[3..];
            let Some(end) =
                crate::spring_spel::closing_delimiter(body, "}", rest.as_bytes()[1] == b'#')
            else {
                continue;
            };
            let end = token.start + end + 4;
            let start = if text[..token.start].ends_with('%') {
                token.start - 1
            } else {
                token.start
            };
            let end = end + usize::from(text[end..].starts_with('%'));
            result.replace_range(
                start..end,
                &format!(":_  {:padding$}", "", padding = end - start - 4),
            );
            synthetic_bindings.push(start);
            *positional_expression |= rest.starts_with('?');
            copied_through = end;
        }
    }
    result
}

pub(super) fn spring_binding(text: &str) -> bool {
    [":#{", "?#{", ":${", "?${"]
        .iter()
        .any(|prefix| text.starts_with(prefix))
}

fn spring_like_query(text: &str, bindings: &mut Vec<usize>) -> String {
    let mut result = String::with_capacity(text.len());
    let tokens = lex(text, Dialect::Jpql);
    let mut previous_end = 0;
    for (index, token) in tokens.iter().enumerate() {
        result.push_str(&text[previous_end..token.start]);
        let prefix = tokens
            .get(index + 1)
            .filter(|next| token.end == next.start && matches!(next.word, ":" | "?"));
        let suffix = index
            .checked_sub(2)
            .map(|previous| &tokens[previous])
            .filter(|marker| {
                matches!(marker.word, ":" | "?")
                    && marker.end == tokens[index - 1].start
                    && tokens[index - 1].end == token.start
            });
        if token.word == "%" && (prefix.is_some() || suffix.is_some()) {
            bindings.extend(prefix.into_iter().chain(suffix).map(|marker| marker.start));
            result.push(' ');
        } else {
            result.push_str(token.word);
        }
        previous_end = token.end;
    }
    result.push_str(&text[previous_end..]);
    result
}

#[derive(Default)]
struct StaticQuery {
    text: String,
    pieces: Vec<QueryPiece>,
    visits: usize,
}

pub(super) fn static_sql_text(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: &ast::Expr,
) -> Option<String> {
    let mut query = StaticQuery::default();
    query
        .append(db, sema, file, expr, Dialect::Sql)
        .then_some(query.text)
}

impl StaticQuery {
    fn append(
        &mut self,
        db: &dyn Db,
        sema: &Semantics<'_>,
        file: SourceFile,
        expr: &ast::Expr,
        dialect: Dialect,
    ) -> bool {
        if dialect == Dialect::Sql && (self.visits >= 128 || self.text.len() > 32 * 1024) {
            return false;
        }
        self.visits += 1;
        match expr {
            ast::Expr::Literal(literal) => {
                if let Some(token) = literal.token() {
                    if let Some((content, skip)) = source::content(&token) {
                        let delimiter = if token.kind() == SyntaxKind::TEXT_BLOCK {
                            "\"\"\""
                        } else {
                            "\""
                        };
                        if token.text()[skip..].ends_with(delimiter) {
                            let start =
                                token.text_range().start() + TextSize::of(&token.text()[..skip]);
                            let decoded = (token.kind() == SyntaxKind::STRING_LITERAL
                                && content.contains('\\'))
                            .then(|| JavaStringSource::new(&token))
                            .flatten();
                            if dialect == Dialect::Sql
                                && content.contains('\\')
                                && decoded.is_none()
                            {
                                return false;
                            }
                            let content = decoded
                                .as_ref()
                                .map_or(content, |literal| literal.text.as_str());
                            let query = self.text.len()..self.text.len() + content.len();
                            self.text.push_str(content);
                            self.pieces.push(QueryPiece {
                                file,
                                query,
                                start,
                                decoded,
                            });
                            return true;
                        }
                    }
                }
            }
            ast::Expr::ParenExpr(paren) => {
                return paren
                    .expr()
                    .is_some_and(|expr| self.append(db, sema, file, &expr, dialect))
            }
            ast::Expr::BinaryExpr(binary) if binary.op_kind() == Some(SyntaxKind::PLUS) => {
                return binary
                    .lhs()
                    .is_some_and(|lhs| self.append(db, sema, file, &lhs, dialect))
                    && binary
                        .rhs()
                        .is_some_and(|rhs| self.append(db, sema, file, &rhs, dialect));
            }
            ast::Expr::NameExpr(_) | ast::Expr::FieldAccess(_) if dialect == Dialect::Sql => {
                if let Some((file, value)) = source::variable_value(db, sema, file, expr, true) {
                    return self.append(db, sema, file, &value, dialect);
                }
            }
            _ => {}
        }
        if let Some(Constant::Str(value)) = source::constant(db, sema, file, expr) {
            self.text.push_str(&value);
            return true;
        }
        false
    }
}

pub(super) fn sql_problem(text: &str) -> Option<(Range<usize>, String)> {
    if text.len() > 32 * 1024 || text.contains("#{") || text.contains("${") {
        return None;
    }
    let mut first_error = None;
    // Native statements use the application's database dialect, which may be unknown.
    for dialect in [
        &GenericDialect {} as &dyn sqlparser::dialect::Dialect,
        &PostgreSqlDialect {},
        &MySqlDialect {},
        &MsSqlDialect {},
    ] {
        let problem = match Tokenizer::new(dialect, text).tokenize_with_location() {
            Err(error) => (error.location, error.message, None),
            Ok(tokens) => {
                if tokens.len() > 1024 {
                    return None;
                }
                if let Some((location, message, span)) = misplaced_keyword(&tokens) {
                    first_error.get_or_insert((location, message, Some(span)));
                    continue;
                }
                let mut parser = Parser::new(dialect)
                    .with_recursion_limit(32)
                    .with_tokens_with_locations(tokens.clone());
                let message = match parser.parse_statements() {
                    Ok(_) | Err(ParserError::RecursionLimitExceeded) => return None,
                    Err(
                        ParserError::ParserError(message) | ParserError::TokenizerError(message),
                    ) => message,
                };
                let (short, location) = message
                    .rsplit_once(" at Line: ")
                    .and_then(|(short, position)| {
                        let (line, column) = position.split_once(", Column: ")?;
                        Some((
                            short,
                            Location::new(line.parse().ok()?, column.parse().ok()?),
                        ))
                    })
                    .unwrap_or((&message, Location::empty()));
                let mut significant = tokens
                    .into_iter()
                    .filter(|token| !matches!(token.token, Token::Whitespace(_) | Token::EOF));
                let span = if location == Location::empty() {
                    significant.next_back().map(|token| token.span)
                } else {
                    significant
                        .find(|token| token.span.start == location)
                        .map(|token| token.span)
                };
                (location, short.to_owned(), span)
            }
        };
        first_error.get_or_insert(problem);
    }
    let (location, message, span) = first_error?;
    let offset = |location: Location| {
        let line = usize::try_from(location.line.checked_sub(1)?).ok()?;
        let start = if line == 0 {
            0
        } else {
            text.match_indices('\n').nth(line - 1)?.0 + 1
        };
        let rest = text[start..].split('\n').next()?;
        let column = usize::try_from(location.column.checked_sub(1)?).ok()?;
        Some(
            start
                + rest
                    .char_indices()
                    .nth(column)
                    .map_or(rest.len(), |(offset, _)| offset),
        )
    };
    let range = span
        .and_then(|span| {
            let (start, end) = (offset(span.start)?, offset(span.end)?);
            (start < end).then_some(start..end)
        })
        .or_else(|| {
            let start = offset(location)?;
            let end = start + text[start..].chars().next()?.len_utf8();
            Some(start..end)
        })
        .unwrap_or(0..text.len());
    Some((range, message))
}

fn misplaced_keyword(
    tokens: &[sqlparser::tokenizer::TokenWithSpan],
) -> Option<(Location, String, sqlparser::tokenizer::Span)> {
    use sqlparser::keywords::Keyword;

    let mut previous = Keyword::NoKeyword;
    for token in tokens {
        let keyword = match &token.token {
            Token::Whitespace(_) => continue,
            Token::Word(word) if word.quote_style.is_none() => word.keyword,
            _ => Keyword::NoKeyword,
        };
        let expected = match (previous, keyword) {
            (
                Keyword::FROM | Keyword::JOIN,
                Keyword::WHERE
                | Keyword::GROUP
                | Keyword::ORDER
                | Keyword::HAVING
                | Keyword::JOIN
                | Keyword::UNION
                | Keyword::ON,
            ) => "a table or subquery",
            (
                Keyword::WHERE | Keyword::HAVING | Keyword::AND | Keyword::OR,
                Keyword::AND
                | Keyword::OR
                | Keyword::WHERE
                | Keyword::HAVING
                | Keyword::GROUP
                | Keyword::ORDER
                | Keyword::UNION,
            ) => "a predicate",
            _ => {
                previous = keyword;
                continue;
            }
        };
        return Some((
            token.span.start,
            format!("Expected {expected}, found {}", token.token),
            token.span,
        ));
    }
    None
}
