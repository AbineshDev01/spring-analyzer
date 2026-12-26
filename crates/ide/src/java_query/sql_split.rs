//! 把 `.sql` 文本切成语句。切错会让后面全部误报，所以看不清时宁可停下。

use std::ops::Range;

use super::{ident, sql_parse::SqlDialect};
use crate::spring_spel::closing_delimiter;

pub(super) struct Script {
    /// 和原文等长：注释换成了空格
    pub text: String,
    pub statements: Vec<Range<usize>>,
}

/// 查询或增删改；`with` 后面也是。
pub(super) fn is_dml(statement: &str) -> bool {
    let first = &statement[..statement.find(|ch| !ident(ch)).unwrap_or(statement.len())];
    statement.starts_with('(')
        || ["select", "insert", "update", "delete", "with"]
            .iter()
            .any(|word| first.eq_ignore_ascii_case(word))
}

/// `create` / `alter` 的对象：第一个出现的决定后面有没有过程体。
const OBJECTS: &[&str] = &[
    "table",
    "view",
    "index",
    "sequence",
    "schema",
    "database",
    "user",
    "role",
    "domain",
    "extension",
    "policy",
    "server",
    "synonym",
    "operator",
    "cast",
    "rule",
    "type",
    "trigger",
    "procedure",
    "proc",
    "function",
    "package",
    "event",
];

/// 正在读的语句。
#[derive(Default)]
struct Current {
    start: usize,
    /// 小写的词
    words: Vec<String>,
    object: Option<&'static str>,
    /// `begin … end` 的层数
    depth: usize,
    /// 有过程体：数 `begin` 和 `end`
    block: bool,
    /// Oracle 的过程：`begin` 之前的声明里也有分号
    declares: bool,
    parens: usize,
}

struct Splitter<'a> {
    text: &'a str,
    dialect: Option<SqlDialect>,
    at: usize,
    current: Option<Current>,
    delimiter: Option<&'a str>,
    script: Script,
}

pub(super) fn split(text: &str, dialect: Option<SqlDialect>) -> Script {
    let mut splitter = Splitter {
        text,
        dialect,
        at: 0,
        current: None,
        delimiter: None,
        script: Script {
            text: text.to_owned(),
            statements: Vec::new(),
        },
    };
    if splitter.run().is_some() {
        splitter.finish(text.len());
    }
    splitter.script
}

impl Splitter<'_> {
    fn is(&self, dialects: &[SqlDialect]) -> bool {
        self.dialect
            .is_none_or(|dialect| dialects.contains(&dialect))
    }

    /// 从 `from` 到行尾（不含换行）。
    fn line_end(&self, from: usize) -> usize {
        self.text[from..]
            .find('\n')
            .map_or(self.text.len(), |end| from + end)
    }

    fn line_start(&self) -> bool {
        self.text[..self.at]
            .trim_end_matches([' ', '\t', '\u{feff}'])
            .chars()
            .next_back()
            .is_none_or(|ch| matches!(ch, '\n' | '\r'))
    }

    fn blank(&mut self, end: usize) {
        let blank: String = self.text[self.at..end]
            .bytes()
            .map(|byte| if byte == b'\n' { '\n' } else { ' ' })
            .collect();
        self.script.text.replace_range(self.at..end, &blank);
        self.at = end;
    }

    /// 语句在 `end` 结束。
    fn finish(&mut self, end: usize) {
        let Some(current) = self.current.take() else {
            return;
        };
        let end = current.start + self.script.text[current.start..end].trim_end().len();
        self.script.statements.push(current.start..end);
        // `copy … from stdin;` 后面是数据，到 `\.` 为止
        let copies = current.words.first().is_some_and(|word| word == "copy")
            && current.words.iter().any(|word| word == "stdin");
        if copies {
            self.at = self.text[self.at..]
                .find("\n\\.")
                .map_or(self.text.len(), |data| self.at + data + 1);
        }
    }

    /// 引号从 `self.at` 开始；返回结尾之后的位置。`None`：看不清在哪里结束。
    fn quoted(&self, quote: char, escapes: bool) -> Option<usize> {
        let mut chars = self.text[self.at + 1..].char_indices().peekable();
        while let Some((offset, ch)) = chars.next() {
            if ch == '\\'
                && chars
                    .peek()
                    .is_some_and(|(_, next)| *next == quote || escapes)
            {
                if escapes {
                    chars.next();
                } else if self.dialect.is_none() && quote != '`' {
                    // MySQL 的转义，还是以反斜杠结尾的字符串？
                    return None;
                }
            } else if ch == quote && chars.next_if(|(_, next)| *next == quote).is_none() {
                return Some(self.at + 1 + offset + ch.len_utf8());
            }
        }
        Some(self.text.len())
    }

    /// `$$ … $$`、`$tag$ … $tag$`
    fn dollar_quoted(&self) -> Option<usize> {
        let rest = &self.text[self.at..];
        let tag = 2 + rest[1..].find('$')?;
        let name = &rest[1..tag - 1];
        if name.starts_with(|ch: char| ch.is_ascii_digit())
            || !name.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
        {
            return None;
        }
        let end = rest[tag..].find(&rest[..tag]);
        Some(self.at + end.map_or(rest.len(), |end| end + 2 * tag))
    }

    fn comment(&self) -> Option<Option<usize>> {
        use SqlDialect::*;
        let rest = &self.text[self.at..];
        if let Some(comment) = rest.strip_prefix("--") {
            // MySQL 的 `5--3` 是减法
            let minus = self.dialect == Some(MySql)
                && comment.starts_with(|ch: char| !ch.is_whitespace() && !ch.is_control());
            return (!minus).then(|| Some(self.line_end(self.at)));
        }
        if rest.starts_with('#') && !rest.starts_with("#{") {
            let comment = match self.dialect {
                Some(MySql) => true,
                None => self.line_start(),
                _ => false,
            };
            return comment.then(|| Some(self.line_end(self.at)));
        }
        if !rest.starts_with("/*") {
            return None;
        }
        let nests = matches!(self.dialect, Some(PostgreSql | SqlServer | H2));
        let (mut at, mut depth) = (2, 1);
        while depth > 0 {
            let Some(found) = rest[at..].find(['*', '/']) else {
                return Some(Some(self.text.len()));
            };
            at += found;
            if rest[at..].starts_with("*/") {
                depth -= 1;
                at += 2;
            } else if rest[at..].starts_with("/*") {
                if self.dialect.is_none() {
                    // 有的数据库里注释可以嵌套
                    return Some(None);
                }
                depth += usize::from(nests);
                at += 2;
            } else {
                at += 1;
            }
        }
        Some(Some(self.at + at))
    }

    /// `None`：后面看不清了。
    fn run(&mut self) -> Option<()> {
        use SqlDialect::*;
        while let Some(ch) = self.text[self.at..].chars().next() {
            let rest = &self.text[self.at..];
            if let Some(delimiter) = self.delimiter {
                if rest.starts_with(delimiter) {
                    self.finish(self.at);
                    self.at += delimiter.len();
                    continue;
                }
            }
            if ch.is_whitespace() || ch == '\u{feff}' {
                self.at += ch.len_utf8();
                continue;
            }
            if let Some(end) = self.comment() {
                let end = end?;
                self.blank(end);
                continue;
            }
            if ch == ';' && self.delimiter.is_none() {
                let inside = self.current.as_ref().is_some_and(|current| {
                    current.depth > 0
                        || current.declares
                        || current.object == Some("rule") && current.parens > 0
                });
                self.at += 1;
                if !inside {
                    self.finish(self.at - 1);
                }
                continue;
            }
            // psql 的 `\d`、`\gexec`，MySQL 的 `\G`
            if ch == '\\' {
                self.finish(self.at);
                self.at = self.line_end(self.at);
                continue;
            }
            if self.line_start() {
                let line = self.text[self.at..self.line_end(self.at)].trim();
                let batch = self.is(&[SqlServer])
                    && line.split_whitespace().next().is_some_and(|word| {
                        word.trim_end_matches(';').eq_ignore_ascii_case("go")
                            && line[word.len()..]
                                .trim()
                                .bytes()
                                .all(|b| b.is_ascii_digit())
                    });
                let slash = self.is(&[Oracle]) && line == "/";
                // SQLite 的 `.mode`，SQL*Plus 的 `@file`
                let command = self.current.is_none() && matches!(ch, '.' | '@');
                if batch || slash || command {
                    self.finish(self.at);
                    self.at = self.line_end(self.at);
                    continue;
                }
            }
            if self.current.is_none() {
                let word = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
                if word.eq_ignore_ascii_case("delimiter") {
                    let end = self.line_end(self.at);
                    let delimiter = self.text[self.at + word.len()..end].trim();
                    self.delimiter = (!matches!(delimiter, "" | ";")).then_some(delimiter);
                    self.at = end;
                    continue;
                }
                self.current = Some(Current {
                    start: self.at,
                    ..Current::default()
                });
            }
            self.at = match ch {
                '\'' => {
                    let before = &self.text[..self.at];
                    let prefix = |letters: [char; 2]| {
                        before
                            .strip_suffix(letters)
                            .is_some_and(|before| !before.ends_with(ident))
                    };
                    if prefix(['q', 'Q']) && self.is(&[Oracle]) {
                        self.oracle_quoted()
                    } else {
                        self.quoted(ch, self.dialect == Some(MySql) || prefix(['e', 'E']))?
                    }
                }
                '"' => self.quoted(ch, self.dialect == Some(MySql))?,
                '`' => self.quoted(ch, false)?,
                '[' if matches!(self.dialect, Some(SqlServer | Sqlite)) => rest
                    .find(']')
                    .map_or(self.text.len(), |end| self.at + end + 1),
                // `[it's]` 是 T-SQL 的名字，别的数据库里引号是字符串的开头
                '[' if self.dialect.is_none()
                    && rest
                        .split_once(']')
                        .is_some_and(|(name, _)| name.matches('\'').count() % 2 == 1) =>
                {
                    return None
                }
                '$' | '#' if rest[1..].starts_with('{') => {
                    closing_delimiter(&rest[2..], "}", ch == '#')
                        .map_or(self.text.len(), |end| self.at + end + 3)
                }
                '$' if self.is(&[PostgreSql, H2]) => self.dollar_quoted().unwrap_or(self.at + 1),
                _ if ident(ch) => {
                    let len = rest.find(|ch| !ident(ch)).unwrap_or(rest.len());
                    let word = rest[..len].to_lowercase();
                    self.at += len;
                    self.word(word);
                    self.at
                }
                _ => {
                    if let Some(current) = &mut self.current {
                        match ch {
                            '(' => current.parens += 1,
                            ')' => current.parens = current.parens.saturating_sub(1),
                            _ => {}
                        }
                    }
                    self.at + ch.len_utf8()
                }
            };
        }
        Some(())
    }

    /// `q'[…]'`
    fn oracle_quoted(&self) -> usize {
        let rest = &self.text[self.at + 1..];
        let Some(open) = rest.chars().next() else {
            return self.text.len();
        };
        let close = match open {
            '[' => ']',
            '(' => ')',
            '{' => '}',
            '<' => '>',
            other => other,
        };
        let end = rest[open.len_utf8()..].find(&format!("{close}'"));
        end.map_or(self.text.len(), |end| {
            self.at + 1 + open.len_utf8() + end + close.len_utf8() + 1
        })
    }

    /// 读完一个词（`self.at` 在它后面）。
    fn word(&mut self, word: String) {
        use SqlDialect::*;
        let oracle_like = self.is(&[Oracle]);
        let blocks = self.is(&[Oracle, SqlServer, H2]);
        let rest = self.script.text[self.at..].trim_start();
        let next = rest[..rest.find(|ch| !ident(ch)).unwrap_or(rest.len())].to_lowercase();
        let transaction = |next: &str| {
            [
                "transaction",
                "tran",
                "work",
                "isolation",
                "read",
                "deferred",
                "immediate",
                "exclusive",
                "concurrent",
            ]
            .contains(&next)
        };
        let Some(current) = &mut self.current else {
            return;
        };
        let mut routine = false;
        if current.words.is_empty() {
            let commits = rest.is_empty() || rest.starts_with(';') || transaction(&next);
            current.block = blocks
                && match word.as_str() {
                    "begin" => !commits,
                    "declare" | "if" | "while" => true,
                    _ => false,
                };
            routine = word == "declare" && blocks;
        } else if current.object.is_none()
            && matches!(current.words[0].as_str(), "create" | "alter")
        {
            current.object = OBJECTS.iter().find(|object| **object == word).copied();
            routine = matches!(
                current.object,
                Some("trigger" | "procedure" | "proc" | "function" | "package" | "event")
            ) || current.object == Some("type") && next == "body";
            current.block = routine;
        }
        if routine && oracle_like {
            // 过程体到单独一行的 `/` 为止
            let mut from = self.at;
            while let Some(found) = self.text[from..].find("\n/") {
                let line = from + found + 1;
                from = line + 1;
                let end = self.text[line..]
                    .find('\n')
                    .map_or(self.text.len(), |end| line + end);
                if self.text[line..end].trim() == "/" {
                    self.at = line;
                    return;
                }
            }
            current.declares = self.dialect == Some(Oracle);
            if current.object == Some("package") {
                current.depth = 1;
            }
        }
        if current.block {
            match word.as_str() {
                "begin" if !transaction(&next) || current.words.is_empty() => {
                    current.depth += 1;
                    current.declares = false;
                }
                "case" if current.words.last().is_none_or(|last| last != "end") => {
                    current.depth += 1
                }
                // `end if` 对应的 `if` 没有数过
                "end" if !["if", "loop", "while", "repeat", "for"].contains(&next.as_str()) => {
                    current.depth = current.depth.saturating_sub(1)
                }
                _ => {}
            }
        }
        current.words.push(word);
    }
}
