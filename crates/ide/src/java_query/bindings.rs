use std::collections::BTreeSet;

use base_db::{Db, SourceFile};
use hir::Semantics;
use sqlparser::{
    dialect::GenericDialect,
    tokenizer::{Token, Tokenizer},
};
use syntax::{
    ast::{self, AstNode},
    SyntaxToken, TextRange, TextSize,
};

use super::{
    diagnostics::static_sql_text,
    source::{call_dialect, content, variable_value},
    sql_parse::sql_problem,
};
use crate::{
    CompletionConfig, CompletionItem, CompletionItemKind, CompletionList, Diagnostic,
    DiagnosticCode, Severity, SymbolKind,
};

pub(super) const NAMED_JDBC: &str =
    "org/springframework/jdbc/core/namedparam/NamedParameterJdbcOperations";
pub(super) const SQL_PARAMS: &str =
    "org/springframework/jdbc/core/namedparam/MapSqlParameterSource";
pub(super) const JDBC_CLIENT: &str = "org/springframework/jdbc/core/simple/JdbcClient";
pub(super) const DATABASE_CLIENT: &str = "org/springframework/r2dbc/core/DatabaseClient";
const MAP: &str = "java/util/Map";

pub(super) fn complete(
    db: &dyn Db,
    file: SourceFile,
    literal: &SyntaxToken,
    offset: TextSize,
    config: &CompletionConfig,
) -> Option<CompletionList> {
    let (text, skip) = content(literal)?;
    let start = literal.text_range().start() + TextSize::try_from(skip).ok()?;
    let prefix = text.get(..usize::from(offset.checked_sub(start)?))?;
    let arg = literal.parent()?;
    let args = ast::ArgList::cast(arg.parent()?)?;
    let call = ast::MethodCall::cast(args.syntax().parent()?)?;
    let index = args.args().position(|expr| expr.syntax() == &arg)?;
    let name = call.name_ref()?.text();
    let sema = Semantics::new(db);

    let names = match (name.as_str(), index) {
        ("param" | "bind" | "bindNull" | "setParameter" | "setParameterList", 0) => {
            let (sql_file, sql) = receiver_query(db, &sema, file, call.receiver()?, &name, 0)?;
            parameter_names(&static_sql_text(db, &sema, sql_file, &sql)?)
        }
        ("addValue", 0) if receiver_has_type(db, &sema, file, &call, SQL_PARAMS) => {
            let origin = container_origin(db, &sema, file, call.receiver()?, 0)?;
            template_names(db, &sema, file, &call, origin)
        }
        ("put" | "putIfAbsent", 0) if receiver_has_type(db, &sema, file, &call, MAP) => {
            let origin = container_origin(db, &sema, file, call.receiver()?, 0)?;
            template_names(db, &sema, file, &call, origin)
        }
        ("of", index) if index % 2 == 0 && is_map_factory(db, &sema, file, &call) => {
            template_names(db, &sema, file, &call, call.syntax().text_range())
        }
        ("entry", 0) if is_map_factory(db, &sema, file, &call) => {
            let entries = call.syntax().parent().and_then(ast::ArgList::cast)?;
            let factory = entries.syntax().parent().and_then(ast::MethodCall::cast)?;
            if factory.name_ref()?.text() != "ofEntries"
                || !is_map_factory(db, &sema, file, &factory)
            {
                return None;
            }
            template_names(db, &sema, file, &call, factory.syntax().text_range())
        }
        _ => return None,
    };
    if names.is_empty() {
        return None;
    }
    let source_range = TextRange::at(start, TextSize::of(text));
    let items = names
        .into_iter()
        .filter(|name| name.starts_with(prefix))
        .take(config.limit)
        .map(|name| CompletionItem {
            label: name.clone(),
            kind: CompletionItemKind::Symbol(SymbolKind::Param),
            label_detail: None,
            detail: Some("Query parameter".into()),
            lookup: name.clone(),
            insert_text: name,
            is_snippet: false,
            source_range,
            additional_edits: Vec::new(),
            deprecated: false,
            score: 0,
            resolve: None,
        })
        .collect();
    Some(CompletionList {
        items,
        is_incomplete: false,
    })
}

pub(super) fn jdbc_positional_binding_warning(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
) -> Option<Diagnostic> {
    if call.arg_list()?.args().count() != 1 {
        return None;
    }
    let (sql_file, sql) = receiver_query(db, sema, file, call.receiver()?, "param", 0)?;
    let text = static_sql_text(db, sema, sql_file, &sql)?;
    if text.contains("#{") || text.contains("${") {
        return None;
    }
    let mut names = Vec::new();
    for parameter in query_parameters(&text)? {
        let Parameter::Named(name) = parameter else {
            return None;
        };
        names.push(format!("`:{name}`"));
    }
    if names.is_empty() || sql_problem(&text).is_some() {
        return None;
    }
    Some(Diagnostic {
        range: call.name_ref()?.syntax().text_range(),
        message: format!(
            "SQL: `param(value)` binds a positional value; use `param(name, value)` for {}",
            names.join(", ")
        ),
        severity: Severity::Warning,
        code: DiagnosticCode::UnboundQueryParameter,
        unused: false,
    })
}

fn receiver_query(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: ast::Expr,
    binding: &str,
    depth: usize,
) -> Option<(SourceFile, ast::Expr)> {
    if depth == 32 {
        return None;
    }
    let (file, receiver) = match expr {
        ast::Expr::MethodCall(call) => {
            let name = call.name_ref()?.text();
            if let Some(dialect) = call_dialect(db, sema, file, &call) {
                let matches = match binding {
                    "param" => {
                        name == "sql" && receiver_has_type(db, sema, file, &call, JDBC_CLIENT)
                    }
                    "bind" | "bindNull" => {
                        name == "sql" && receiver_has_type(db, sema, file, &call, DATABASE_CLIENT)
                    }
                    _ => {
                        dialect == super::Dialect::Jpql
                            || matches!(
                                name.as_str(),
                                "createNativeQuery" | "createNativeMutationQuery"
                            )
                    }
                };
                return if matches {
                    Some((file, call.arg_list()?.args().next()?))
                } else {
                    None
                };
            }
            if !matches!(
                name.as_str(),
                "param"
                    | "params"
                    | "paramSource"
                    | "bind"
                    | "bindNull"
                    | "bindValues"
                    | "bindProperties"
                    | "setParameter"
                    | "setParameterList"
                    | "setProperties"
                    | "setMaxResults"
                    | "setFirstResult"
                    | "setHint"
                    | "setFlushMode"
                    | "setLockMode"
                    | "setTimeout"
                    | "setFetchSize"
            ) {
                return None;
            }
            (file, call.receiver()?)
        }
        ast::Expr::ParenExpr(paren) => (file, paren.expr()?),
        expr => variable_value(db, sema, file, &expr, true)?,
    };
    receiver_query(db, sema, file, receiver, binding, depth + 1)
}

fn template_names(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    context: &ast::MethodCall,
    origin: TextRange,
) -> BTreeSet<String> {
    let scope = context
        .syntax()
        .ancestors()
        .find(|node| ast::MethodDecl::can_cast(node.kind()))
        .or_else(|| context.syntax().ancestors().last());
    let mut names = BTreeSet::new();
    for call in scope
        .into_iter()
        .flat_map(|scope| scope.descendants())
        .filter_map(ast::MethodCall::cast)
    {
        db.unwind_if_revision_cancelled();
        let Some(name) = call.name_ref().map(|name| name.text()) else {
            continue;
        };
        let Some(mut args) = call.arg_list().map(|args| args.args()) else {
            continue;
        };
        let (params, query) = match name.as_str() {
            "params" | "paramSource" | "bindValues" => (args.next(), None),
            _ => {
                let sql = args.next();
                (args.next(), sql)
            }
        };
        let Some(params) = params else { continue };
        if !params.syntax().text_range().contains_range(origin)
            && container_origin(db, sema, file, params, 0) != Some(origin)
        {
            continue;
        }
        let query = match (name.as_str(), query) {
            ("params" | "paramSource" | "bindValues", _) => call.receiver().and_then(|receiver| {
                receiver_query(
                    db,
                    sema,
                    file,
                    receiver,
                    if name == "bindValues" {
                        "bind"
                    } else {
                        "param"
                    },
                    0,
                )
            }),
            (_, Some(sql))
                if call_dialect(db, sema, file, &call).is_some()
                    && receiver_has_type(db, sema, file, &call, NAMED_JDBC) =>
            {
                Some((file, sql))
            }
            _ => None,
        };
        if let Some((sql_file, sql)) = query {
            if let Some(text) = static_sql_text(db, sema, sql_file, &sql) {
                names.extend(parameter_names(&text));
            }
        }
    }
    names
}

fn container_origin(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: ast::Expr,
    depth: usize,
) -> Option<TextRange> {
    if depth == 32 {
        return None;
    }
    let next = match expr {
        ast::Expr::MethodCall(call) if call.name_ref()?.text() == "addValue" => call.receiver()?,
        ast::Expr::MethodCall(call)
            if call
                .name_ref()
                .is_some_and(|name| matches!(name.text().as_str(), "of" | "ofEntries"))
                && is_map_factory(db, sema, file, &call) =>
        {
            return Some(call.syntax().text_range())
        }
        ast::Expr::NewExpr(expr) => return Some(expr.syntax().text_range()),
        ast::Expr::ParenExpr(paren) => paren.expr()?,
        expr => {
            let (value_file, value) = variable_value(db, sema, file, &expr, true)?;
            if value_file != file {
                return None;
            }
            value
        }
    };
    container_origin(db, sema, file, next, depth + 1)
}

pub(super) fn is_map_factory(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
) -> bool {
    let Some(receiver) = call.receiver() else {
        return false;
    };
    receiver
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .last()
        .and_then(|name| sema.classify_name_ref(file, &name))
        .is_some_and(
            |def| matches!(def, hir::Definition::Class(class) if class.binary_name(db) == MAP),
        )
}

pub(super) fn receiver_has_type(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
    owner: &str,
) -> bool {
    call.receiver()
        .and_then(|expr| sema.type_of_expr(file, &expr))
        .is_some_and(|ty| {
            hir::all_super_tys(db, &ty).into_iter().any(|ty| {
                ty.as_class()
                    .is_some_and(|class| class.binary_name(db) == owner)
            })
        })
}

fn parameter_names(text: &str) -> BTreeSet<String> {
    query_parameters(text)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|parameter| match parameter {
            Parameter::Named(name) => Some(name),
            Parameter::Indexed(..) => None,
        })
        .collect()
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Parameter {
    Named(String),
    Indexed(u32, char),
}

pub(super) fn query_parameters(text: &str) -> Option<BTreeSet<Parameter>> {
    if text.len() > 32 * 1024 {
        return None;
    }
    let tokens = Tokenizer::new(&GenericDialect {}, text)
        .tokenize_with_location()
        .ok()?;
    let mut positional = 0;
    Some(
        tokens
            .iter()
            .enumerate()
            .filter_map(|(index, token)| match &token.token {
                Token::Colon => {
                    let next = tokens.get(index + 1)?;
                    if next.span.start != token.span.end {
                        return None;
                    }
                    match &next.token {
                        Token::Word(word) if word.quote_style.is_none() => {
                            Some(Parameter::Named(word.value.clone()))
                        }
                        _ => None,
                    }
                }
                Token::Placeholder(value) if value == "?" => {
                    // A standalone question mark between two expressions can be a PostgreSQL JSON operator.
                    if tokens[index + 1..]
                        .iter()
                        .find(|token| !matches!(token.token, Token::Whitespace(_)))
                        .is_some_and(|token| {
                            matches!(
                                token.token,
                                Token::SingleQuotedString(_)
                                    | Token::Pipe
                                    | Token::Ampersand
                                    | Token::Placeholder(_)
                            )
                        })
                    {
                        return None;
                    }
                    positional += 1;
                    Some(Parameter::Indexed(positional, ' '))
                }
                Token::Placeholder(value) => {
                    let marker = value.chars().next()?;
                    let index = value.get(1..)?.parse().ok()?;
                    Some(Parameter::Indexed(index, marker))
                }
                _ => None,
            })
            .collect(),
    )
}
