//! 客户端写进 `.java-analyzer/database/schema.sql` 的已连接数据库结构，以及据此做的诊断。

use std::ops::Range;

use super::{
    lex,
    schema::identifier,
    sql_refs::{self, is_word, ColumnRef},
    Dialect,
};
use base_db::{workspace, Db, ResourceFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Column {
    pub name: String,
    pub ty: String,
    pub not_null: bool,
    pub primary_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Table {
    pub schema: Option<String>,
    pub name: String,
    pub columns: Vec<Column>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Live {
    /// 数据源名（首行 `-- live schema: <名字>`）
    pub source: String,
    pub tables: Vec<Table>,
}

pub(super) fn is_live(resource: &ResourceFile) -> bool {
    resource.name == "schema.sql" && resource.dir.ends_with(".java-analyzer/database")
}

/// 没有文件或里面一张表都没有时为 `None`：那时不能当作封闭世界。
pub(super) fn live(db: &dyn Db) -> Option<Live> {
    let resources = workspace(db).resources(db).clone();
    let mut live = Live {
        source: String::new(),
        tables: Vec::new(),
    };
    for resource in resources.iter().filter(|resource| is_live(resource)) {
        if let Some(name) = resource
            .text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("-- live schema:"))
        {
            live.source = name.trim().to_owned();
        }
        live.tables.extend(parse(&resource.text));
    }
    (!live.tables.is_empty()).then_some(live)
}

pub(super) fn parse(text: &str) -> Vec<Table> {
    let tokens = lex(text, Dialect::Sql)
        .into_iter()
        .filter(|token| !token.hidden || token.word.starts_with('\''))
        .collect::<Vec<_>>();
    let word = |at: usize| tokens.get(at).map_or("", |token| token.word);
    let is = |at: usize, keyword: &str| word(at).eq_ignore_ascii_case(keyword);
    let mut tables = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        if !(is(at, "create") && is(at + 1, "table")) {
            at += 1;
            continue;
        }
        at += if is(at + 2, "if") { 5 } else { 2 };
        let mut schema = None;
        let mut name = identifier(word(at));
        at += 1;
        while word(at) == "." {
            schema = Some(name);
            name = identifier(word(at + 1));
            at += 2;
        }
        if word(at) != "(" {
            continue;
        }
        // 按第一层逗号切开
        let mut items = Vec::new();
        let (mut start, mut depth) = (at + 1, 0);
        while at < tokens.len() {
            match word(at) {
                "(" => depth += 1,
                ")" => depth -= 1,
                "," if depth == 1 => {
                    items.push(start..at);
                    start = at + 1;
                }
                _ => {}
            }
            if depth == 0 {
                items.push(start..at);
                break;
            }
            at += 1;
        }
        let mut columns: Vec<Column> = Vec::new();
        let mut keys = Vec::new();
        for item in items.into_iter().filter(|item| !item.is_empty()) {
            let first = item.start;
            let constraint = is(first, "constraint")
                || (is(first, "primary") || is(first, "foreign")) && is(first + 1, "key")
                || ["unique", "check", "exclude"].iter().any(|k| is(first, k))
                    && word(first + 1) == "(";
            if constraint {
                if let Some(primary) = item.clone().find(|&i| is(i, "primary")) {
                    keys.extend(
                        (primary + 2..item.end)
                            .take_while(|&i| word(i) != ")")
                            .filter(|&i| is_word(word(i)))
                            .map(|i| identifier(word(i))),
                    );
                }
                continue;
            }
            let mut depth = 0;
            let end = (first + 1..item.end)
                .find(|&i| {
                    match word(i) {
                        "(" => depth += 1,
                        ")" => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                        && [
                            "not",
                            "null",
                            "default",
                            "primary",
                            "references",
                            "unique",
                            "check",
                            "constraint",
                            "generated",
                            "collate",
                        ]
                        .iter()
                        .any(|k| is(i, k))
                })
                .unwrap_or(item.end);
            let ty = if end > first + 1 {
                text[tokens[first + 1].start..tokens[end - 1].end]
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                String::new()
            };
            let primary_key = item.clone().any(|i| is(i, "primary") && is(i + 1, "key"));
            columns.push(Column {
                name: identifier(word(first)),
                ty,
                not_null: primary_key || item.clone().any(|i| is(i, "not") && is(i + 1, "null")),
                primary_key,
            });
        }
        for column in &mut columns {
            if keys.contains(&column.name) {
                column.primary_key = true;
                column.not_null = true;
            }
        }
        tables.push(Table {
            schema,
            name,
            columns,
        });
    }
    tables
}

/// SQL 文本里定义的表、视图名和它们的位置（含改名后的新名字）。
pub(super) fn definitions(text: &str) -> Vec<(String, Range<usize>)> {
    let tokens = lex(text, Dialect::Sql)
        .into_iter()
        .filter(|token| !token.hidden)
        .collect::<Vec<_>>();
    let word = |at: usize| tokens.get(at).map_or("", |token| token.word);
    let any = |at: usize, words: &[&str]| words.iter().any(|k| word(at).eq_ignore_ascii_case(k));
    let mut result = Vec::new();
    let mut statement = 0;
    for at in 0..tokens.len() {
        if word(at) == ";" {
            statement = at + 1;
        }
        let creates =
            any(at, &["table", "view", "synonym"]) && (statement..at).any(|i| any(i, &["create"]));
        let renames = any(at, &["to"]) && (statement..at).any(|i| any(i, &["rename"]));
        // `select … into 新表 from …`
        let selects = any(at, &["into"])
            && !any(
                at.wrapping_sub(1),
                &["insert", "ignore", "replace", "merge", "overwrite"],
            );
        if !(creates || renames || selects) {
            continue;
        }
        let mut next = at + 1;
        while any(next, &["if", "not", "exists"]) {
            next += 1;
        }
        while word(next + 1) == "." {
            next += 2;
        }
        if is_word(word(next)) {
            let token = &tokens[next];
            result.push((identifier(token.word), token.start..token.end));
        }
    }
    result
}

/// 名字本身，以及 Spring 的物理命名（驼峰转下划线）。
pub(super) fn variants(name: &str) -> [String; 2] {
    let mut snake = String::new();
    let mut lower = false;
    for ch in name.chars() {
        if ch == '.' {
            snake.push('_');
            continue;
        }
        if ch.is_uppercase() && lower {
            snake.push('_');
        }
        lower = ch.is_lowercase() || ch.is_ascii_digit();
        snake.extend(ch.to_lowercase());
    }
    [name.to_lowercase(), snake]
}

pub(super) fn same(written: &str, actual: &str) -> bool {
    variants(written).contains(&actual.to_lowercase())
}

impl Live {
    pub fn find(&self, schema: Option<&str>, name: &str) -> Vec<&Table> {
        self.tables
            .iter()
            .filter(|table| {
                same(name, &table.name)
                    && schema.is_none_or(|schema| {
                        table
                            .schema
                            .as_deref()
                            .is_some_and(|own| own.eq_ignore_ascii_case(schema))
                    })
            })
            .collect()
    }

    pub fn has_schema(&self, schema: &str) -> bool {
        self.tables.iter().any(|table| {
            table
                .schema
                .as_deref()
                .is_some_and(|own| own.eq_ignore_ascii_case(schema))
        })
    }

    /// `别名.列` 可能指向的表；看不清来源时为空。
    pub fn sources(&self, refs: &sql_refs::Refs, column: &ColumnRef) -> Vec<&Table> {
        let mut tables = Vec::new();
        let qualifier = column.qualifier.to_lowercase();
        for (_, index) in refs.bindings.iter().filter(|(name, _)| *name == qualifier) {
            let Some(table) = index.map(|index| &refs.tables[index]) else {
                return Vec::new();
            };
            let schema = column.schema.as_deref().or(table.schema.as_deref());
            let before = tables.len();
            tables.extend(self.find(schema, &table.name));
            if tables.len() == before {
                return Vec::new();
            }
        }
        tables
    }
}
