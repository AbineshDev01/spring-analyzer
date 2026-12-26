//! Editor support for statically identified Java query strings.

mod bindings;
mod diagnostics;
mod highlight;
mod jpql;
mod jpql_types;
mod live;
mod live_check;
mod live_ide;
#[cfg(test)]
mod live_tests;
mod mapped;
mod migrations;
mod schema;
mod source;
mod sql_buffer;
mod sql_gaps;
mod sql_names;
mod sql_parse;
mod sql_refs;
mod sql_split;
#[cfg(test)]
mod sql_tests;
mod unbound;

pub(crate) use diagnostics::diagnostics;
pub(crate) use highlight::highlight;
pub(crate) use live_ide::{goto_definition, hover};
pub(crate) use sql_buffer::sql_diagnostics;
pub use sql_buffer::SqlSchema;
pub use sql_parse::SqlDialect;

use std::collections::BTreeMap;

use base_db::{Db, SourceFile};
use hir::Ty;
use syntax::{TextRange, TextSize};

use crate::{CompletionConfig, CompletionItem, CompletionItemKind, CompletionList, SymbolKind};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialect {
    Jpql,
    Sql,
}

struct Token<'a> {
    word: &'a str,
    start: usize,
    end: usize,
    hidden: bool,
}

fn ident(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '$')
}

fn lex(mut text: &str, dialect: Dialect) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut start = 0;
    while let Some(ch) = text.chars().next() {
        let mut hidden = false;
        let len = if ch.is_whitespace() {
            let len = ch.len_utf8();
            text = &text[len..];
            start += len;
            continue;
        } else if dialect == Dialect::Sql && text.starts_with("--") {
            hidden = true;
            text.find('\n').unwrap_or(text.len())
        } else if let Some(comment) = text.strip_prefix("/*") {
            hidden = true;
            let end = comment.find("*/");
            end.map_or(text.len(), |end| end + 4)
        } else if matches!(ch, '\'' | '"' | '`') {
            hidden = ch == '\'' || dialect == Dialect::Jpql && ch == '"';
            let mut chars = text.char_indices().skip(1).peekable();
            let mut end = text.len();
            while let Some((at, next)) = chars.next() {
                if next == ch && chars.next_if(|(_, next)| *next == ch).is_none() {
                    end = at + 1;
                    break;
                }
            }
            end
        } else if ident(ch) {
            text.find(|ch| !ident(ch)).unwrap_or(text.len())
        } else {
            ch.len_utf8()
        };
        tokens.push(Token {
            word: &text[..len],
            start,
            end: start + len,
            hidden,
        });
        text = &text[len..];
        start += len;
    }
    tokens
}

const KEYWORDS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "JOIN",
    "LEFT JOIN",
    "INNER JOIN",
    "ON",
    "AS",
    "AND",
    "OR",
    "NOT",
    "IN",
    "IS NULL",
    "IS NOT NULL",
    "LIKE",
    "BETWEEN",
    "EXISTS",
    "DISTINCT",
    "ORDER BY",
    "GROUP BY",
    "HAVING",
    "ASC",
    "DESC",
    "COUNT",
    "SUM",
    "AVG",
    "MIN",
    "MAX",
    "COALESCE",
    "CASE",
    "WHEN",
    "THEN",
    "ELSE",
    "END",
    "UPDATE",
    "SET",
    "DELETE FROM",
];
const SQL: &[&str] = &[
    "INSERT INTO",
    "VALUES",
    "LIMIT",
    "OFFSET",
    "WITH",
    "UNION",
    "UNION ALL",
    "RETURNING",
    "CROSS JOIN",
    "FULL JOIN",
    "RIGHT JOIN",
];
const JPQL: &[&str] = &[
    "JOIN FETCH",
    "LEFT JOIN FETCH",
    "NEW",
    "IS EMPTY",
    "IS NOT EMPTY",
    "MEMBER OF",
    "SIZE",
    "TYPE",
    "TREAT",
];

pub(crate) fn complete(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
    config: &CompletionConfig,
) -> Option<CompletionList> {
    let root = base_db::parse(db, file).syntax_node();
    let literal = root
        .token_at_offset(offset)
        .find(|token| source::content(token).is_some())?;
    if let Some(items) = bindings::complete(db, file, &literal, offset, config) {
        return Some(items);
    }
    let query = source::query_at(db, file, &literal, offset)?;
    let text = query.text.as_str();
    let start = text[query.start..query.cursor]
        .trim_end_matches(ident)
        .len()
        + query.start;
    let end = text[query.cursor..query.end]
        .find(|ch| !ident(ch))
        .map_or(query.end, |at| at + query.cursor);
    let prefix = &text[start..query.cursor];
    let before = text[..start].trim_end();
    let tokens = lex(text, query.dialect);
    if tokens
        .iter()
        .any(|token| token.hidden && token.start < query.cursor && query.cursor <= token.end)
    {
        return Some(CompletionList::default());
    }
    if query.spring_jpa
        && tokens.iter().any(|token| {
            let rest = &text[token.start..];
            if token.start >= query.cursor {
                return false;
            }
            let prefix = if diagnostics::spring_binding(rest) {
                3
            } else if rest.starts_with("#{#entityName}") {
                2
            } else {
                return false;
            };
            let start = token.start + prefix;
            query.cursor >= start
                && query.cursor
                    <= crate::spring_spel::closing_delimiter(
                        &text[start..],
                        "}",
                        rest.as_bytes()[prefix - 2] == b'#',
                    )
                    .map_or(text.len(), |end| start + end)
        })
    {
        return Some(CompletionList::default());
    }
    let words = tokens
        .iter()
        .filter(|token| !token.hidden)
        .map(|token| token.word)
        .collect::<Vec<_>>();
    let previous = tokens
        .iter()
        .rev()
        .find(|token| !token.hidden && token.end <= start)
        .map(|token| token.word);
    let relation = previous.is_some_and(|word| {
        ["from", "join", "update", "into", "fetch"]
            .iter()
            .any(|keyword| word.eq_ignore_ascii_case(keyword))
    });
    let path = before.strip_suffix('.').map(path_before);
    let mut candidates = BTreeMap::new();
    let mut add = |name: String, kind, detail: &str| {
        let matches = if kind == CompletionItemKind::Keyword || query.dialect == Dialect::Sql {
            name.get(..prefix.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
        } else {
            name.starts_with(prefix)
        };
        if matches {
            candidates.entry(name).or_insert((kind, detail.to_owned()));
        }
    };
    let field = CompletionItemKind::Symbol(SymbolKind::Field);
    let class = CompletionItemKind::Symbol(SymbolKind::Class);
    if before.ends_with(':') && !before.ends_with("::") {
        for param in query.params {
            add(param, field, "Query parameter");
        }
    } else if query.dialect == Dialect::Jpql {
        let entities = schema::entities(db, file);
        let aliases = aliases(&words, |_, _| true);
        if let Some(path) = path {
            if let Some(ty) = resolve_path(db, &aliases, &entities, path, 0) {
                for name in schema::properties(db, &ty).into_keys() {
                    add(name, field, "JPQL property");
                }
            }
        } else {
            if relation {
                for name in entities.into_keys() {
                    add(name, class, "JPA entity");
                }
            }
            if !relation {
                for name in aliases.into_keys() {
                    add(name, field, "JPQL alias");
                }
            }
        }
    } else {
        let tables = schema::tables(db, file);
        let aliases = aliases(&words, |_, name| {
            tables
                .keys()
                .any(|table| table.eq_ignore_ascii_case(name.rsplit('.').next().unwrap_or(name)))
        });
        let live = live::live(db);
        // 实时结构里有类型的列用类型作说明
        let column_type = |table: &str, column: &str| -> String {
            live.iter()
                .flat_map(|live| live.find(None, table))
                .flat_map(|table| &table.columns)
                .find(|own| own.name.eq_ignore_ascii_case(column) && !own.ty.is_empty())
                .map_or_else(|| "SQL column".to_owned(), |column| column.ty.clone())
        };
        if relation {
            for name in tables.keys() {
                add(name.clone(), class, "SQL table");
            }
        } else if let Some(path) = path {
            // `schema.` 之后是这个模式里的表
            for table in live.iter().flat_map(|live| &live.tables) {
                if table
                    .schema
                    .as_deref()
                    .is_some_and(|schema| schema.eq_ignore_ascii_case(path))
                {
                    add(table.name.clone(), class, "SQL table");
                }
            }
            let table = aliases
                .iter()
                .find_map(|(alias, source)| {
                    alias.eq_ignore_ascii_case(path).then_some(source.as_str())
                })
                .unwrap_or(path);
            let table = table.rsplit('.').next().unwrap_or(table);
            if let Some((_, columns)) = tables
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(table))
            {
                for name in columns {
                    add(name.clone(), field, &column_type(table, name));
                }
            }
        } else {
            for (alias, table) in aliases {
                add(alias, field, "SQL alias");
                let table = table.rsplit('.').next().unwrap_or(&table);
                if let Some((_, columns)) = tables
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(table))
                {
                    for name in columns {
                        add(name.clone(), field, &column_type(table, name));
                    }
                }
            }
        }
    }
    if path.is_none() && !before.ends_with(':') {
        let dialect = if query.dialect == Dialect::Sql {
            SQL
        } else {
            JPQL
        };
        for keyword in KEYWORDS.iter().chain(dialect) {
            add(
                (*keyword).to_owned(),
                CompletionItemKind::Keyword,
                if query.dialect == Dialect::Sql {
                    "SQL keyword"
                } else {
                    "JPQL keyword"
                },
            );
        }
    }
    let source_range = TextRange::new(
        query.piece.start() + TextSize::of(&text[query.start..start]),
        query.piece.start() + TextSize::of(&text[query.start..end]),
    );
    let mut items = candidates.into_iter().collect::<Vec<_>>();
    items.sort_by_key(|(_, (kind, _))| *kind == CompletionItemKind::Keyword);
    let items = items
        .into_iter()
        .take(config.limit)
        .map(|(name, (kind, detail))| CompletionItem {
            label: name.clone(),
            kind,
            label_detail: None,
            detail: Some(detail),
            lookup: name.clone(),
            insert_text: if kind == CompletionItemKind::Keyword
                && prefix.starts_with(char::is_lowercase)
            {
                name.to_ascii_lowercase()
            } else {
                name
            },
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
        is_incomplete: true,
    })
}

fn path_before(text: &str) -> &str {
    text.rsplit(|ch| !ident(ch) && ch != '.')
        .next()
        .unwrap_or("")
}

fn aliases(words: &[&str], accept: impl Fn(&str, &str) -> bool) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    for (index, word) in words.iter().enumerate() {
        if !["from", "join", "update", "into"]
            .iter()
            .any(|keyword| word.eq_ignore_ascii_case(keyword))
        {
            continue;
        }
        let mut next = index + 1;
        if words
            .get(next)
            .is_some_and(|word| word.eq_ignore_ascii_case("fetch"))
        {
            next += 1;
        }
        let Some(first) = words.get(next).filter(|word| identifier_token(word)) else {
            continue;
        };
        let mut path = schema::identifier(first);
        next += 1;
        while words.get(next) == Some(&".") {
            let Some(part) = words.get(next + 1).filter(|word| identifier_token(word)) else {
                break;
            };
            path.push('.');
            path.push_str(&schema::identifier(part));
            next += 2;
        }
        if !accept(word, &path) {
            continue;
        }
        if words
            .get(next)
            .is_some_and(|word| word.eq_ignore_ascii_case("as"))
        {
            next += 1;
        }
        let alias = words
            .get(next)
            .copied()
            .filter(|word| identifier_token(word) && !is_keyword(word))
            .map(schema::identifier)
            .unwrap_or_else(|| path.rsplit('.').next().unwrap_or(&path).to_owned());
        result.insert(alias, path);
    }
    result
}

fn identifier_token(word: &str) -> bool {
    word.starts_with(|ch: char| ch.is_alphabetic() || matches!(ch, '_' | '"' | '`'))
}

fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().chain(SQL).chain(JPQL).any(|keyword| {
        keyword
            .split(' ')
            .next()
            .is_some_and(|head| head.eq_ignore_ascii_case(word))
    }) || ["by", "fetch", "union", "outer"]
        .iter()
        .any(|keyword| word.eq_ignore_ascii_case(keyword))
}

fn resolve_path(
    db: &dyn Db,
    aliases: &BTreeMap<String, String>,
    entities: &BTreeMap<String, hir::ClassId>,
    path: &str,
    depth: usize,
) -> Option<Ty> {
    if depth > 16 {
        return None;
    }
    if let Some(class) = entities.get(path) {
        return Some(Ty::class(*class));
    }
    let mut parts = path.split('.');
    let alias = parts.next()?;
    let mut ty = resolve_path(db, aliases, entities, aliases.get(alias)?, depth + 1)?;
    for part in parts {
        ty = schema::association(db, schema::properties(db, &ty).remove(part)?);
    }
    Some(ty)
}
