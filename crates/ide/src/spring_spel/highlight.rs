use std::{collections::BTreeMap, ops::Range};

use base_db::{Db, SourceFile};
use syntax::{SyntaxKind, SyntaxToken, TextRange};

use super::{
    parser::{self, Kind, TokenKind},
    source,
};
use crate::{
    highlight::{HlRange, HlTag},
    SymbolKind,
};

pub(crate) fn highlight(
    db: &dyn Db,
    file: SourceFile,
    literal: &SyntaxToken,
    visible: Option<TextRange>,
    result: &mut Vec<HlRange>,
) {
    if literal.kind() != SyntaxKind::STRING_LITERAL {
        return;
    }
    let Some(context) = source::context(db, file, literal) else {
        return;
    };
    let Some(source) = source::Source::new(literal) else {
        return;
    };
    for (start, text, _) in source.expressions(&context) {
        for (span, tag) in expression_highlights(text) {
            let range = source.range(start + span.start..start + span.end);
            let range = if let Some(visible) = visible {
                let Some(range) = visible.intersect(range) else {
                    continue;
                };
                range
            } else {
                range
            };
            if !range.is_empty() {
                result.push(HlRange {
                    range,
                    tag,
                    mods: Default::default(),
                });
            }
        }
    }
}

pub(crate) fn expression_highlights(text: &str) -> Vec<(Range<usize>, HlTag)> {
    if text.contains("${") {
        return Vec::new();
    }
    let tokens = parser::tokenize(text);
    let parsed = parser::parse_tokens(text, &tokens);
    let mut tags = BTreeMap::new();
    for node in parsed.nodes.iter().filter(|node| !node.focus.is_empty()) {
        let mut span = node.focus.clone();
        let tag = match node.kind {
            Kind::Variable | Kind::Bean => {
                if span.start == node.range.start + 1 {
                    span.start = node.range.start;
                }
                let kind = if node.kind == Kind::Bean {
                    SymbolKind::Field
                } else if text[span.end..].trim_start().starts_with('(') {
                    SymbolKind::Method
                } else {
                    SymbolKind::Local
                };
                HlTag::Symbol(kind)
            }
            Kind::Type | Kind::Constructor | Kind::Array => {
                let start = node.range.start;
                let len = if node.kind == Kind::Type { 1 } else { 3 };
                tags.insert(start, (start + len, HlTag::Keyword));
                HlTag::Symbol(SymbolKind::Class)
            }
            Kind::Name | Kind::Member if node.name != "#" => HlTag::Symbol(SymbolKind::Field),
            Kind::Call => HlTag::Symbol(SymbolKind::Method),
            Kind::Operator => HlTag::Operator,
            _ => continue,
        };
        tags.insert(span.start, (span.end, tag));
    }

    let mut highlights = Vec::new();
    let mut end = 0;
    for token in tokens {
        if token.start < end {
            continue;
        }
        let (finish, tag) = if let Some(&tag) = tags.get(&token.start) {
            tag
        } else {
            let tag = match token.kind {
                TokenKind::Number => HlTag::Number,
                TokenKind::String => HlTag::String,
                TokenKind::Word
                    if ["true", "false", "null"]
                        .iter()
                        .any(|word| token.text.eq_ignore_ascii_case(word)) =>
                {
                    HlTag::Keyword
                }
                TokenKind::Symbol
                    if !matches!(token.text, "(" | ")" | "[" | "]" | "{" | "}" | "." | ",") =>
                {
                    HlTag::Operator
                }
                _ => continue,
            };
            (token.end(), tag)
        };
        end = finish;
        highlights.push((token.start..end, tag));
    }
    highlights
}
