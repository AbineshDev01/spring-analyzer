//! `.sql` 文本的诊断：客户端发来全文，这里不留状态。

use std::ops::Range;

use base_db::Db;
use syntax::{TextRange, TextSize};

use super::{
    live_check::{self, Checker},
    sql_parse::{self, SqlDialect},
    sql_split::{is_dml, split},
};
use crate::{Diagnostic, DiagnosticCode, Severity};

/// 语句开头写错的词：只认和这些只差一点的，不认识的命令不报。
const STATEMENTS: &[&str] = &[
    "select", "insert", "update", "delete", "with", "create", "alter", "drop", "truncate",
];

/// sqlparser 认全了 `create table` 的方言；`alter table` 哪个都没认全。
const CREATE_TABLE: &[Option<SqlDialect>] = &[
    Some(SqlDialect::PostgreSql),
    Some(SqlDialect::MySql),
    Some(SqlDialect::H2),
    Some(SqlDialect::Sqlite),
];

/// 只差一次增、删、改或相邻交换。
fn near(word: &str, wanted: &str) -> bool {
    let (word, wanted) = (word.as_bytes(), wanted.as_bytes());
    let head = word.iter().zip(wanted).take_while(|(a, b)| a == b).count();
    let (word, wanted) = (&word[head..], &wanted[head..]);
    let tail = |a: &[u8], b: &[u8], skip_a: usize, skip_b: usize| {
        a.len() >= skip_a && b.len() >= skip_b && a[skip_a..] == b[skip_b..]
    };
    !(word.is_empty() && wanted.is_empty())
        && (tail(word, wanted, 1, 1)
            || tail(word, wanted, 1, 0)
            || tail(word, wanted, 0, 1)
            || word.len() >= 2
                && wanted.len() >= 2
                && word[0] == wanted[1]
                && word[1] == wanted[0]
                && word[2..] == wanted[2..])
}

/// `text` 里的语法问题，每条语句最多一个；`parsed` 收到解析成功的语句。
pub(super) fn check(
    text: &str,
    dialect: Option<SqlDialect>,
    mut parsed: impl FnMut(Range<usize>, &str, &[sqlparser::ast::Statement]),
) -> Vec<(Range<usize>, String)> {
    let mut problems = Vec::new();
    let script = split(text, dialect);
    for range in script.statements {
        let statement = &script.text[range.clone()];
        let mut words = statement
            .split(|ch| !super::ident(ch))
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase);
        let first = words.next().unwrap_or_default();
        let second = words.next().unwrap_or_default();
        let validated = is_dml(statement)
            || first == "create" && second == "table" && CREATE_TABLE.contains(&dialect);
        if validated {
            match sql_parse::parse(statement, dialect, 16 * 1024) {
                Ok(statements) => parsed(range, statement, &statements),
                Err(Some((problem, message))) => problems.push((
                    range.start + problem.start..range.start + problem.end,
                    message,
                )),
                Err(None) => {}
            }
        } else if statement
            .get(..first.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(&first))
            && statement[first.len()..].starts_with(char::is_whitespace)
            && (!second.is_empty() || statement.contains('*'))
        {
            if let Some(wanted) = STATEMENTS.iter().find(|wanted| near(&first, wanted)) {
                problems.push((
                    range.start..range.start + first.len(),
                    base_db::tr!(
                        "未知的语句 `{first}`，是不是 `{wanted}`？",
                        "Unknown statement `{first}`, did you mean `{wanted}`?"
                    ),
                ));
            }
        }
    }
    problems
}

/// 表名列名对照的是什么。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlSchema {
    /// 连接的数据库；数据源名
    Live(String),
    Migrations,
    None,
}

pub(crate) fn sql_diagnostics(
    db: &dyn Db,
    path: &std::path::Path,
    text: &str,
    dialect: Option<SqlDialect>,
) -> (SqlSchema, Vec<Diagnostic>) {
    let dialect = dialect.or_else(|| live_check::project_dialect(db));
    let checker = Checker::for_buffer(db, path, text, dialect);
    let mut names = Vec::new();
    let problems = check(text, dialect, |range, statement, parsed| {
        for (span, code, message) in checker
            .iter()
            .flat_map(|checker| checker.query(statement, parsed))
        {
            names.push((
                range.start + span.start..range.start + span.end,
                code,
                message,
            ));
        }
    });
    // Hibernate 的 `import.sql` 每行一条语句，可以没有分号
    let lines = path.file_name().is_some_and(|name| name == "import.sql");
    let mut diagnostics = problems
        .into_iter()
        .filter(|_| !lines)
        .map(|(range, message)| (range, DiagnosticCode::SyntaxError, message))
        .chain(names)
        .map(|(range, code, message)| Diagnostic {
            range: TextRange::new(
                TextSize::new(range.start as u32),
                TextSize::new(range.end as u32),
            ),
            message,
            severity: if code == DiagnosticCode::SyntaxError {
                Severity::Error
            } else {
                Severity::Warning
            },
            code,
            unused: false,
        })
        .collect::<Vec<_>>();
    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start());
    let schema = checker.map_or(SqlSchema::None, |checker| checker.schema());
    (schema, diagnostics)
}
