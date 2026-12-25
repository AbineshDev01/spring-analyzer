//! pointcut 表达式的语义高亮。

use base_db::{Db, SourceFile};
use syntax::{SyntaxKind, SyntaxToken, TextRange};

use super::{lex, source, Role};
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
    let Some(at) = source::at(db, file, literal) else {
        return;
    };
    let lexed = lex(&at.source.text);
    for piece in &lexed.pieces {
        let tag = match piece.role {
            Role::Designator | Role::Modifier => HlTag::Keyword,
            Role::WordOperator | Role::Operator => HlTag::Operator,
            Role::Type => HlTag::Symbol(SymbolKind::Class),
            Role::Method | Role::Reference => HlTag::Symbol(SymbolKind::Method),
            Role::Bean => HlTag::Symbol(SymbolKind::Field),
            Role::Param => HlTag::Symbol(SymbolKind::Param),
        };
        let range = at.source.range(piece.start..piece.start + piece.text.len());
        // 语义令牌不能跨物理行
        let mut start = range.start();
        let Some(text) = literal.text().get(
            usize::from(start - literal.text_range().start())
                ..usize::from(range.end() - literal.text_range().start()),
        ) else {
            continue;
        };
        for line in text.split_inclusive('\n') {
            let length = syntax::TextSize::of(line.trim_end_matches(['\r', '\n']));
            if length != syntax::TextSize::from(0) {
                let line_range = TextRange::at(start, length);
                if let Some(visible) = visible {
                    if let Some(range) = visible.intersect(line_range) {
                        result.push(HlRange {
                            range,
                            tag,
                            mods: Default::default(),
                        });
                    }
                } else {
                    result.push(HlRange {
                        range: line_range,
                        tag,
                        mods: Default::default(),
                    });
                }
            }
            start += syntax::TextSize::of(line);
        }
    }
}
