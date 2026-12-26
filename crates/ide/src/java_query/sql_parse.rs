//! 用 sqlparser 解析 SQL：不认识的厂商语法很多，所以任何一个候选方言接受就算对。

use std::ops::Range;

use sqlparser::{
    ast::Statement,
    dialect::{
        self, GenericDialect, MsSqlDialect, MySqlDialect, OracleDialect, PostgreSqlDialect,
        SQLiteDialect,
    },
    keywords::Keyword,
    parser::{Parser, ParserError, ParserOptions},
    tokenizer::{Location, Span, Token, TokenWithSpan, Tokenizer},
};

use super::{lex, source::QueryParam, sql_gaps::is_gap, sql_refs::is_word, Dialect};
use crate::spring_spel::closing_delimiter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlDialect {
    PostgreSql,
    /// 也包括 MariaDB
    MySql,
    H2,
    Sqlite,
    SqlServer,
    Oracle,
}

impl SqlDialect {
    /// 协议里和 JDBC 地址里的名字。
    pub fn from_name(name: &str) -> Option<SqlDialect> {
        Some(match name {
            "postgresql" => SqlDialect::PostgreSql,
            "mysql" | "mariadb" => SqlDialect::MySql,
            "h2" => SqlDialect::H2,
            "sqlite" => SqlDialect::Sqlite,
            "sqlserver" => SqlDialect::SqlServer,
            "oracle" => SqlDialect::Oracle,
            _ => return None,
        })
    }
}

fn candidates(dialect: Option<SqlDialect>) -> &'static [&'static dyn dialect::Dialect] {
    match dialect {
        Some(SqlDialect::PostgreSql) => &[&PostgreSqlDialect {}, &GenericDialect {}],
        Some(SqlDialect::MySql) => &[&MySqlDialect {}, &GenericDialect {}],
        Some(SqlDialect::Sqlite) => &[&SQLiteDialect {}, &GenericDialect {}],
        Some(SqlDialect::SqlServer) => &[&MsSqlDialect {}, &GenericDialect {}],
        Some(SqlDialect::Oracle) => &[&OracleDialect {}, &GenericDialect {}],
        // H2 有各种兼容模式
        Some(SqlDialect::H2) | None => &[
            &GenericDialect {},
            &PostgreSqlDialect {},
            &MySqlDialect {},
            &MsSqlDialect {},
            &OracleDialect {},
            &SQLiteDialect {},
        ],
    }
}

/// 解析不了的原因：位置和说明；看不准（太长、嵌套太深、错误可能来自 `${…}`）时没有。
pub(super) type Problem = Option<(Range<usize>, String)>;

pub(super) fn sql_problem(text: &str) -> Problem {
    parse(text, None, 1024).err().flatten()
}

pub(super) fn parse(
    text: &str,
    dialect: Option<SqlDialect>,
    max_tokens: usize,
) -> Result<Vec<Statement>, Problem> {
    let params = params(text);
    let mut first = None;
    let mut texts = Vec::new();
    if params.iter().any(|param| !param.fragment) {
        texts.push(substitute(text, &params, true));
    }
    if !params.is_empty() {
        texts.push(substitute(text, &params, false));
    }
    // 认错成参数的（数组切片 `[1:n]`、PostgreSQL 的 `?` 运算符）原样能解析
    texts.push(text.to_owned());
    for source in &texts {
        match parse_as(source, dialect, max_tokens) {
            Ok(statements) => return Ok(statements),
            Err(None) => return Err(None),
            Err(Some(problem)) => {
                first.get_or_insert(problem);
            }
        }
    }
    let Some((range, mut message)) = first else {
        return Err(None);
    };
    let fragment = params.iter().find(|param| param.fragment);
    if fragment.is_some_and(|fragment| range.end > fragment.range.start) {
        return Err(None);
    }
    if is_gap(text, &range, &message) {
        return Err(None);
    }
    // 换掉的参数在说明里用回原来的写法
    if params.iter().any(|param| param.range.start == range.start) {
        if let (Some(at), Some(found)) = (message.rfind("found: "), text.get(range.clone())) {
            message.truncate(at + "found: ".len());
            message.push_str(found);
        }
    }
    Err(Some((range, message)))
}

struct Param {
    range: Range<usize>,
    /// `${…}`、`#{#entityName}`：可以是任何一段 SQL，不只是一个值
    fragment: bool,
}

fn params(text: &str) -> Vec<Param> {
    let tokens = lex(text, Dialect::Sql);
    let mut params: Vec<Param> = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.hidden
            || params
                .last()
                .is_some_and(|last| token.start < last.range.end)
        {
            continue;
        }
        let rest = &text[token.start..];
        let previous = index.checked_sub(1).map(|index| &tokens[index]);
        let touching = previous.filter(|previous| previous.end == token.start);
        let next = tokens
            .get(index + 1)
            .filter(|next| next.start == token.end)
            .map_or("", |next| next.word);
        let mut push = |len: usize, fragment| {
            params.push(Param {
                range: token.start..token.start + len,
                fragment,
            })
        };
        let marker = usize::from(rest.starts_with([':', '?']));
        let body = &rest[marker..];
        if body.starts_with("#{") || body.starts_with("${") {
            let len = closing_delimiter(&body[2..], "}", body.starts_with('#'))
                .map_or(rest.len(), |end| marker + end + 3);
            // MyBatis 的 `#{name}` 是值，Spring Data 的 `#{#entityName}` 是名字
            let value = marker == 1 || body.starts_with("#{") && !body.starts_with("#{#");
            push(len, !value);
        } else if token.word == ":" {
            let slice = touching.is_some_and(|previous| {
                previous.word == ":"
                    // Hibernate 里 `\\:` 是冒号本身
                    || previous.word == "\\"
                    || previous.word == "]"
                    || previous.word == ")"
                    || previous.word.ends_with(super::ident)
            });
            if !slice && (is_word(next) || next.starts_with('\'')) {
                push(1 + next.len(), false);
            }
        } else if token.word == "?" && touching.is_none_or(|previous| previous.word != "?") {
            let digits = next.bytes().all(|byte| byte.is_ascii_digit());
            push(1 + if digits { next.len() } else { 0 }, false);
        }
    }
    params
}

/// 原生查询里方法没有声明的参数：`:name` 或 `?1`。
pub(super) fn undeclared_param(
    text: &str,
    declared: &[QueryParam],
) -> Option<(Range<usize>, String)> {
    // 名字算不出来的 `@Param`
    if declared.iter().any(|param| param.name.is_empty()) {
        return None;
    }
    params(text).into_iter().find_map(|param| {
        let written = &text[param.range.clone()];
        let known = match written.strip_prefix('?') {
            Some("") => true,
            Some(position) => position
                .parse::<usize>()
                .map_or(true, |position| (1..=declared.len()).contains(&position)),
            None => written.strip_prefix(':').is_none_or(|name| {
                !name.chars().all(super::ident) || declared.iter().any(|param| param.name == name)
            }),
        };
        (!known).then(|| {
            let message = base_db::tr!(
                "方法没有声明参数 `{written}`",
                "The method declares no parameter `{written}`"
            );
            (param.range, message)
        })
    })
}

/// 参数换成等长的数字或名字，后面的位置不变。
fn substitute(text: &str, params: &[Param], number: bool) -> String {
    let mut result = text.to_owned();
    for param in params {
        let len = param.range.len();
        if !number || param.fragment {
            result.replace_range(param.range.clone(), &"x".repeat(len));
            continue;
        }
        result.replace_range(param.range.clone(), &format!("{:len$}", "1"));
        // `in :ids`（没有括号）→ `=  1`
        let before = result[..param.range.start].trim_end();
        let at = before.len().saturating_sub(2);
        let is_in = before
            .get(at..)
            .is_some_and(|word| word.eq_ignore_ascii_case("in"));
        if is_in && !before[..at].ends_with(super::ident) {
            result.replace_range(at..at + 2, "= ");
            let negated = result[..at].trim_end();
            let not = negated.len().saturating_sub(3);
            if negated
                .get(not..)
                .is_some_and(|word| word.eq_ignore_ascii_case("not"))
            {
                result.replace_range(not..not + 3, "   ");
            }
        }
    }
    result
}

fn parse_as(
    text: &str,
    known: Option<SqlDialect>,
    max_tokens: usize,
) -> Result<Vec<Statement>, Problem> {
    if text.len() > 32 * max_tokens {
        return Err(None);
    }
    let mut first_error = None;
    for &dialect in candidates(known) {
        let problem = match Tokenizer::new(dialect, text).tokenize_with_location() {
            Err(error) => (error.location, error.message, None),
            Ok(tokens) => {
                if tokens.len() > max_tokens {
                    return Err(None);
                }
                if let Some((location, message, span)) = misplaced_keyword(&tokens) {
                    first_error.get_or_insert((location, message, Some(span)));
                    continue;
                }
                let options = ParserOptions {
                    // T-SQL 的语句之间可以没有分号
                    require_semicolon_stmt_delimiter: known != Some(SqlDialect::SqlServer),
                    ..ParserOptions::default()
                };
                let mut parser = Parser::new(dialect)
                    .with_options(options)
                    .with_recursion_limit(32)
                    .with_tokens_with_locations(tokens.clone());
                // sqlparser 里有几处 `unwrap`（MySQL 的 `a div`、SQLite 的 `a match` 后面没写完）
                let parsed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    parser.parse_statements()
                }));
                let Ok(parsed) = parsed else { continue };
                let message = match parsed {
                    Ok(statements) => return Ok(statements),
                    Err(ParserError::RecursionLimitExceeded) => return Err(None),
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
    let Some((location, message, span)) = first_error else {
        return Err(None);
    };
    let range = span
        .and_then(|span| {
            let (start, end) = (offset(text, span.start)?, offset(text, span.end)?);
            (start < end).then_some(start..end)
        })
        .or_else(|| {
            let start = offset(text, location)?;
            let end = start + text[start..].chars().next()?.len_utf8();
            Some(start..end)
        })
        .unwrap_or(0..text.len());
    Err(Some((range, message)))
}

/// sqlparser 的行列（从 1 开始，按字符数）→ 字节偏移。
pub(super) fn offset(text: &str, location: Location) -> Option<usize> {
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
}

fn misplaced_keyword(tokens: &[TokenWithSpan]) -> Option<(Location, String, Span)> {
    let mut previous = Keyword::NoKeyword;
    let mut comma = false;
    for token in tokens {
        let keyword = match &token.token {
            Token::Whitespace(_) => continue,
            Token::Word(word) if word.quote_style.is_none() => word.keyword,
            _ => Keyword::NoKeyword,
        };
        let after_comma = std::mem::replace(&mut comma, token.token == Token::Comma);
        let expected = match (previous, keyword) {
            // `select a, from t`：有的方言允许，这里支持的数据库都不允许
            (_, Keyword::FROM) if after_comma => "an expression",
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
