use std::ops::Range;

use base_db::{Db, SourceFile};
use syntax::{SyntaxKind, SyntaxToken, TextRange, TextSize};

use super::{
    diagnostics::spring_binding, ident, identifier_token, is_keyword, lex, source, Dialect,
};
use crate::{
    highlight::{HlRange, HlTag},
    spring_spel::{closing_delimiter, expression_highlights, JavaStringSource},
    SymbolKind,
};

pub(crate) fn highlight(
    db: &dyn Db,
    file: SourceFile,
    literal: &SyntaxToken,
    visible: Option<TextRange>,
    result: &mut Vec<HlRange>,
) {
    let Some((raw, skip)) = source::content(literal) else {
        return;
    };
    let Some((dialect, text, start, end, templated)) = source::find_query(
        db,
        file,
        literal,
        true,
        |_, dialect, annotation, text, start, end| {
            (dialect, text, start, end, annotation.is_some())
        },
    ) else {
        return;
    };

    let decoded = (literal.kind() == SyntaxKind::STRING_LITERAL && raw.contains('\\'))
        .then(|| JavaStringSource::new(literal))
        .flatten();
    let literal_start = literal.text_range().start();
    let raw_start = literal_start + TextSize::try_from(skip).unwrap();
    let mut emit = |span: Range<usize>, tag| {
        let begin = span.start.max(start);
        let finish = span.end.min(end);
        if begin >= finish {
            return;
        }
        let range = begin - start..finish - start;
        let mapped = match &decoded {
            Some(decoded) => decoded.range(range),
            None => TextRange::new(
                raw_start + TextSize::try_from(range.start).unwrap(),
                raw_start + TextSize::try_from(range.end).unwrap(),
            ),
        };
        let range = match visible {
            Some(visible) => match visible.intersect(mapped) {
                Some(range) => range,
                None => return,
            },
            None => mapped,
        };
        // Semantic tokens must fit on a single physical Java source line.
        let mut start = range.start();
        let Some(text) = literal
            .text()
            .get(usize::from(start - literal_start)..usize::from(range.end() - literal_start))
        else {
            return;
        };
        for line in text.split_inclusive('\n') {
            let length = TextSize::of(line.trim_end_matches(['\r', '\n']));
            if length != TextSize::from(0) {
                result.push(HlRange {
                    range: TextRange::at(start, length),
                    tag,
                    mods: Default::default(),
                });
            }
            start += TextSize::of(line);
        }
    };
    let tokens = lex(&text, dialect);
    let mut previous = "";
    let mut consumed = 0;
    for (index, token) in tokens.iter().enumerate() {
        if token.start < consumed {
            continue;
        }
        if token.start >= end {
            break;
        }
        let rest = &text[token.start..];
        if templated {
            let prefix = if spring_binding(rest) {
                3
            } else if rest.starts_with("#{") || rest.starts_with("${") {
                2
            } else {
                0
            };
            if prefix != 0 {
                let spel = rest.as_bytes()[prefix - 2] == b'#';
                let expression = &rest[prefix..];
                let close = closing_delimiter(expression, "}", spel);
                let start = token.start + prefix;
                consumed = close.map_or(text.len(), |at| start + at + 1);
                if spel {
                    for (span, tag) in
                        expression_highlights(&expression[..close.unwrap_or(expression.len())])
                    {
                        emit(start + span.start..start + span.end, tag);
                    }
                }
                continue;
            }
        }
        let word = token.word;
        let next = tokens.get(index + 1);
        let mut finish = token.end;
        let tag = if word.starts_with("/*") || dialect == Dialect::Sql && word.starts_with("--") {
            HlTag::Comment
        } else if token.hidden {
            HlTag::String
        } else if word == ":"
            && next.is_some_and(|next| next.word == ":" && next.start == token.end)
        {
            finish = token.end + 1;
            HlTag::Operator
        } else if word == "?"
            || word == ":" && next.is_some_and(|next| next.word.chars().next().is_some_and(ident))
        {
            if let Some(next) = next.filter(|next| {
                if word == "?" {
                    next.word.bytes().all(|byte| byte.is_ascii_digit())
                } else {
                    next.word.chars().all(ident)
                }
            }) {
                finish = next.end;
            }
            HlTag::Symbol(SymbolKind::Param)
        } else if word.as_bytes()[0].is_ascii_digit() {
            HlTag::Number
        } else if previous != "." && keyword(word) {
            HlTag::Keyword
        } else if identifier_token(word) {
            let kind = if next.is_some_and(|next| next.word == "(") {
                SymbolKind::Method
            } else if ["from", "join", "into", "update", "table"]
                .iter()
                .any(|clause| previous.eq_ignore_ascii_case(clause))
            {
                SymbolKind::Class
            } else if previous == "." || word.starts_with(['"', '`']) {
                SymbolKind::Field
            } else {
                SymbolKind::Local
            };
            HlTag::Symbol(kind)
        } else if matches!(
            word,
            "+" | "-" | "*" | "/" | "%" | "=" | "<" | ">" | "!" | "|" | "&" | "^" | "~"
        ) {
            HlTag::Operator
        } else {
            previous = word;
            continue;
        };
        if tag != HlTag::Comment {
            previous = word;
        }
        consumed = finish;
        emit(token.start..finish, tag);
    }
}

fn keyword(word: &str) -> bool {
    is_keyword(word)
        || [
            "all",
            "any",
            "between",
            "by",
            "cast",
            "create",
            "escape",
            "except",
            "false",
            "filter",
            "ilike",
            "intersect",
            "into",
            "lateral",
            "materialized",
            "null",
            "nulls",
            "of",
            "over",
            "partition",
            "recursive",
            "right",
            "row",
            "rows",
            "table",
            "true",
            "window",
        ]
        .iter()
        .any(|keyword| word.eq_ignore_ascii_case(keyword))
}
