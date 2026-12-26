//! 数据库接受、sqlparser 0.61 不认识的写法。解析失败的语句里有这些时不报错。
//!
//! 来自真实脚本（Spring、Quartz、Flowable、Camunda 等 jar 里的）、PostgreSQL 的回归测试和
//! 各数据库的文档，见 `sql_tests.rs`。升级 sqlparser 后可以删掉已经支持的。

use std::ops::Range;

use super::{lex, Dialect};

/// 连续的词（小写，空格隔开）。
const GAPS: &[&str] = &[
    // PostgreSQL
    "variadic",
    "operator (",
    "overlaps",
    "similar",
    "symmetric",
    "asymmetric",
    "collate",
    "normalized",
    "normalize (",
    "grouping sets",
    "with ordinality",
    "tablesample",
    "exclude using",
    "no inherit",
    "* <",
    "* >",
    "exclude ties",
    "exclude group",
    "exclude current",
    "exclude no",
    "groups between",
    "rows from",
    "for no key",
    "for key share",
    "overriding",
    "search depth",
    "search breadth",
    ") cycle",
    "current of",
    "from only",
    "using <",
    "using >",
    "is json",
    "is not json",
    "is document",
    "is not document",
    "xmlelement",
    "xmlforest",
    "xmlattributes",
    "xmlparse",
    "xmlserialize",
    "xmltable",
    "xmlpi",
    "xmlroot",
    "xmlexists",
    "xmlnamespaces",
    "json (",
    "json_array",
    "json_arrayagg",
    "json_exists",
    "json_object",
    "json_objectagg",
    "json_query",
    "json_scalar",
    "json_serialize",
    "json_table",
    "json_value",
    "graph_table",
    ") . *",
    ". * : :",
    "u & '",
    "including",
    "excluding",
    "increment by",
    "compression",
    "without overlaps",
    "period",
    "with options",
    "not enforced",
    "not null no",
    "partition of",
    "merge",
    // MySQL
    "mod",
    "sounds like",
    "outfile",
    "dumpfile",
    "in share mode",
    "( both from",
    "( leading from",
    "( trailing from",
    "character set",
    "zerofill",
    "low_priority",
    "high_priority",
    "quick",
    "procedure analyse",
    "partition (",
    // Oracle
    "siblings",
    "keep (",
    "as of",
    "versions between",
    "wait",
    "cursor (",
    "dimension by",
    "match_recognize",
    "log errors",
    "insert all",
    "insert first",
    "insert into (",
    "the (",
    // SQL Server
    "option (",
    "output",
    "exec",
    "execute",
    "with (",
    "delete top",
    "update top",
    "+ =",
    "- =",
    "* =",
    "/ =",
    "% =",
    "| =",
    "& =",
    "^ =",
    // SQLite
    "glob",
    "match",
    "indexed",
    "on conflict replace",
    "on conflict ignore",
    "on conflict abort",
    "on conflict fail",
    "on conflict rollback",
    // H2
    "table (",
    "next value",
    "direct",
    "with data",
    "with no data",
];

fn symbol(word: &str) -> bool {
    word.starts_with(['<', '>', '=', '-', '+', '*', '/', '%'])
}

pub(super) fn is_gap(text: &str, error: &Range<usize>, message: &str) -> bool {
    if [
        "No infix parser",
        "Expected one of [",
        "Expected: joined table",
    ]
    .iter()
    .any(|unsupported| message.starts_with(unsupported))
    {
        return true;
    }
    let tokens = lex(text, Dialect::Sql);
    let words = tokens
        .iter()
        .filter(|token| !token.hidden || token.word.starts_with('\''))
        .map(|token| {
            if token.hidden {
                "'".to_owned()
            } else {
                token.word.to_lowercase()
            }
        })
        .collect::<Vec<_>>();
    let known = GAPS.iter().any(|gap| {
        let gap = gap.split(' ').collect::<Vec<_>>();
        words.windows(gap.len()).any(|window| window == gap)
    });
    let statement = words.first().map_or("", String::as_str);
    let has = |word: &str| words.iter().any(|other| other == word);
    let at = tokens
        .iter()
        .position(|token| token.start <= error.start && error.start < token.end);
    let found = at.map_or("", |at| tokens[at].word).to_lowercase();
    let previous = at
        .and_then(|at| at.checked_sub(1))
        .map_or("", |at| tokens[at].word);
    known
        // 自定义运算符、数组下标、`{fn …}` 等
        || found.starts_with(['!', '@', '#', '~', '&', '|', '^', '[', ']', ':', '{', '}', '$', '?', '\\'])
        || match found.as_str() {
            // MySQL：`update a, b set …`、`left join (b, c)`
            "," => {
                message.contains("SET") || has("join") || previous.eq_ignore_ascii_case("interval")
            }
            // `((select 1) union select 2)`
            "union" | "intersect" | "except" => previous == ")",
            // `update … order by … limit`
            "order" | "limit" => statement == "update" || statement == "delete",
            // `on conflict (lower(a)) where … do select`，`from f() as (a int)`
            "(" => has("conflict") || message.contains("after AS") || statement == "create",
            "where" | "select" => has("conflict"),
            // `a isnull`，`a join b join c on … on …`，`order by a using ~<~`
            "isnull" | "notnull" | "on" | "using" => true,
            // `insert into t (a.b)`、`delete t.* from t`
            "." => statement == "insert",
            "*" => statement == "delete" || message.contains("end of statement"),
            // `inet '10.0.0.1' + 1`
            "+" | "-" | "=" | "<" | ">" => previous.starts_with('\''),
            // `join … using (id) as j`
            "as" => has("using"),
            // `returning id into :id`
            "into" => has("returning"),
            _ => false,
        }
        // `<->` 这类拼出来的运算符
        || symbol(&found) && symbol(previous) && at.is_some_and(|at| at > 0 && tokens[at - 1].end == tokens[at].start)
        // 单独一个 `select` PostgreSQL 也接受，但只会是没写完
        || words.len() == 1 && statement != "select"
        || statement == "create"
            // `create table a (b, c) as select …`
            && (message.contains("a data type name") && has("as")
                || ["not", "include", "storage", "virtual"].contains(&found.as_str())
                || found.ends_with("_ops")
                // `create table (…)` 后面的选项
                || message.starts_with("Expected: end of statement")
                    && !(previous == ")"
                        && ["create", "select", "insert", "alter"].contains(&found.as_str())))
}
