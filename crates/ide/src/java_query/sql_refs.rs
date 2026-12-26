//! 原生 SQL 里引用的表和 `别名.列`。宁可漏掉，不可认错。

use std::{collections::HashSet, ops::Range};

use super::{lex, schema::identifier, Dialect, Token};

pub(super) struct TableRef {
    pub schema: Option<String>,
    pub name: String,
    pub range: Range<usize>,
    pub cte: bool,
}

pub(super) struct ColumnRef {
    pub schema: Option<String>,
    pub qualifier: String,
    pub name: String,
    pub range: Range<usize>,
}

#[derive(Default)]
pub(super) struct Refs {
    pub tables: Vec<TableRef>,
    pub columns: Vec<ColumnRef>,
    /// 小写的别名或表名 → `tables` 下标；`None` 是派生表、CTE、函数等看不出列的来源
    pub bindings: Vec<(String, Option<usize>)>,
}

/// 表名或别名之后出现时不是别名的词。
const STOP: &[&str] = &[
    "where",
    "on",
    "inner",
    "left",
    "right",
    "full",
    "cross",
    "outer",
    "join",
    "group",
    "order",
    "having",
    "limit",
    "offset",
    "union",
    "except",
    "intersect",
    "minus",
    "set",
    "values",
    "using",
    "natural",
    "window",
    "for",
    "fetch",
    "returning",
    "when",
    "select",
    "with",
    "lateral",
    "tablesample",
    "partition",
    "straight_join",
    "force",
    "use",
    "ignore",
    "option",
    "pivot",
    "unpivot",
    "qualify",
    "connect",
    "start",
    "as",
    "and",
    "or",
    "default",
    "overriding",
];

pub(super) fn is_word(word: &str) -> bool {
    word.starts_with(|ch: char| ch.is_alphabetic() || matches!(ch, '_' | '"' | '`'))
}

/// 把 `#{…}`、`${…}` 整段换成 `#`：里面的 `a.b` 不是列，紧挨着它的名字不完整。
fn mask(text: &str) -> String {
    let mut masked = text.to_owned();
    let mut from = 0;
    while let Some(at) = masked[from..]
        .match_indices(['#', '$'])
        .map(|(at, _)| at + from)
        .find(|&at| masked[at + 1..].starts_with('{'))
    {
        let body = at + 2;
        let end = crate::spring_spel::closing_delimiter(
            &masked[body..],
            "}",
            masked.as_bytes()[at] == b'#',
        )
        .map_or(masked.len(), |end| body + end + 1);
        masked.replace_range(at..end, &"#".repeat(end - at));
        from = end;
    }
    masked
}

pub(super) fn refs(text: &str) -> Refs {
    let mut refs = Refs::default();
    // MySQL 的 `#` 注释、`\'` 转义和 PostgreSQL 的 `$$` 字符串分词器不认识
    if text.len() > 32 * 1024
        || text.contains("\\'")
        || text.contains("$$")
        || text
            .match_indices('#')
            .any(|(at, _)| !text[at + 1..].starts_with('{') && !text[..at].ends_with('{'))
    {
        return refs;
    }
    let masked = mask(text);
    let tokens = lex(&masked, Dialect::Sql)
        .into_iter()
        .filter(|token| !token.hidden)
        .collect::<Vec<_>>();
    let word = |at: usize| tokens.get(at).map_or("", |token| token.word);
    let is = |at: usize, keyword: &str| word(at).eq_ignore_ascii_case(keyword);
    let any = |at: usize, words: &[&str]| words.iter().any(|keyword| is(at, keyword));
    if (0..tokens.len()).any(|at| any(at, &["create", "drop", "alter", "declare", "truncate"])) {
        return refs;
    }
    // 紧挨着占位符、dblink 之类的名字不是完整的名字
    let partial = |at: usize| {
        tokens.get(at + 1).is_some_and(|next| {
            next.start == tokens[at].end && matches!(next.word, "#" | "$" | "{" | "%" | "@")
        }) || word(at).contains('$')
    };

    // CTE：`name [(列)] as [not materialized] (`
    let mut ctes = HashSet::new();
    for at in 0..tokens.len() {
        if !is(at, "as") {
            continue;
        }
        let mut next = at + 1;
        while any(next, &["not", "materialized"]) {
            next += 1;
        }
        if word(next) != "(" {
            continue;
        }
        let Some(mut name) = at.checked_sub(1) else {
            continue;
        };
        if word(name) == ")" {
            while name > 0 && word(name) != "(" {
                name -= 1;
            }
            name = name.saturating_sub(1);
        }
        ctes.insert(identifier(word(name)).to_lowercase());
    }

    // 名字链 `a.b.c`：返回各段的下标
    let chain = |mut at: usize| {
        let mut parts = vec![at];
        while word(at + 1) == "." && is_word(word(at + 2)) {
            at += 2;
            parts.push(at);
        }
        parts
    };
    let alias_at = |mut at: usize| {
        if is(at, "as") {
            at += 1;
        }
        (is_word(word(at)) && !any(at, STOP)).then_some(at)
    };
    // 每层括号里的 `from` 是不是表子句（函数参数里的不是）
    let mut parens = Vec::new();
    let mut consumed = HashSet::new();
    for at in 0..tokens.len() {
        let previous = at.checked_sub(1).map_or("", word);
        let after = |words: &[&str]| words.iter().any(|w| previous.eq_ignore_ascii_case(w));
        match word(at) {
            "(" => {
                parens.push(
                    any(at + 1, &["select", "with", "insert", "update", "delete"])
                        || after(&["from", "join"])
                        || word(at + 1) == "(" && !is_word(previous),
                );
                continue;
            }
            ")" => {
                parens.pop();
                if let Some(alias) = alias_at(at + 1) {
                    refs.bindings
                        .push((identifier(word(alias)).to_lowercase(), None));
                }
                continue;
            }
            _ => {}
        }
        let clause = parens.last() != Some(&false)
            && (is(at, "from") && !after(&["distinct"]) || is(at, "join"));
        let update = is(at, "update") && matches!(previous, "" | ";" | ")" | "(");
        let into = is(at, "into") && after(&["insert", "ignore", "replace", "merge", "overwrite"]);
        if !(clause || update || into) {
            continue;
        }
        let mut next = at + 1;
        loop {
            while any(next, &["only", "ignore", "low_priority", "lateral"]) {
                next += 1;
            }
            if !is_word(word(next)) || any(next, STOP) {
                break;
            }
            let parts = chain(next);
            consumed.extend(parts.iter().copied());
            let last = *parts.last().unwrap_or(&next);
            next = last + 1;
            let function = !into && (word(next) == "(" || is(next, "from"));
            let name = identifier(word(last));
            let index = if function || parts.len() > 2 || parts.iter().any(|&part| partial(part)) {
                None
            } else {
                let cte = parts.len() == 1 && ctes.contains(&name.to_lowercase());
                refs.tables.push(TableRef {
                    schema: (parts.len() == 2).then(|| identifier(word(parts[0]))),
                    name: name.clone(),
                    range: tokens[parts[0]].start..tokens[last].end,
                    cte,
                });
                (!cte).then(|| refs.tables.len() - 1)
            };
            refs.bindings.push((name.to_lowercase(), index));
            if let Some(alias) = alias_at(next) {
                // `users u(a, b)`：列改了名
                let index = index.filter(|_| into || word(alias + 1) != "(");
                refs.bindings
                    .push((identifier(word(alias)).to_lowercase(), index));
                next = alias + 1;
            }
            if !(is(at, "from") && word(next) == ",") {
                break;
            }
            next += 1;
        }
    }
    let mut at = 0;
    while at < tokens.len() {
        if !is_word(word(at)) || consumed.contains(&at) {
            at += 1;
            continue;
        }
        let parts = chain(at);
        let previous = at.checked_sub(1).map_or("", word);
        let last = *parts.last().unwrap_or(&at);
        if (2..=3).contains(&parts.len())
            && !matches!(previous, "." | ":")
            && word(last + 1) != "("
            && !parts.iter().any(|&part| partial(part))
        {
            let token: &Token<'_> = &tokens[last];
            refs.columns.push(ColumnRef {
                schema: (parts.len() == 3).then(|| identifier(word(parts[0]))),
                qualifier: identifier(word(parts[parts.len() - 2])),
                name: identifier(token.word),
                range: token.start..token.end,
            });
        }
        at = last + 1;
    }
    refs
}
