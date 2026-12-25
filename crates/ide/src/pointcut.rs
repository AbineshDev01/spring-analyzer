//! Spring AOP pointcut 表达式的编辑器支持：高亮、补全、诊断、悬停和跳转。
//!
//! pointcut 文本来自 `@Pointcut` / `@Before` / `@After` / `@AfterReturning` / `@AfterThrowing` /
//! `@Around` 的 `pointcut` / `value` 属性（Spring `AbstractAspectJAdvisorFactory` 的
//! `EXPRESSION_ATTRIBUTES`，两个属性按这个顺序取第一个非空值）。这里的词法分析与
//! [`crate::aop::parser`] 接受的语法一致：`execution` / `within` / `args` / `this` / `target` /
//! `bean` / `@annotation` / `@within` / `@args` / `@this` / `@target`、具名引用（可带绑定实参）、
//! `&&` / `||` / `!`（及 `and` / `or` / `not`）和括号。
//!
//! 类型名不带点时的作用域和标记层一致：声明切面的包 + `java.lang`（见
//! [`crate::aop_markers::scopes_of`]）。诊断只报 Spring 下必然失效的错误：不
//! 支持的 designator、语法错误，以及空/全空白/缺失的表达式——Spring 的
//! `AspectJAnnotation` 构造取不到非空属性时抛异常，`BeanFactoryAspect-
//! JAdvisorsBuilder` 捕获后把整个 aspect 静默丢弃（只留 debug 日志）；被更高
//! 优先级非空属性（`pointcut` 先于 `value`）盖住的属性不判，Spring 不会解析
//! 它们。引用解析不做诊断——依赖库里没有源码的 `@Pointcut` 方法看不到，
//! 无法证明引用未解析。

mod highlight;
mod nav;
mod source;

pub(crate) use highlight::highlight;

use base_db::{Db, SourceFile};
use syntax::TextSize;

use crate::{CompletionConfig, CompletionList, HoverResult, NavigationTarget, RangeInfo};

/// 不带 `@` 的 designator。
pub(super) const DESIGNATORS: &[&str] = &["execution", "within", "args", "this", "target", "bean"];
/// `@` 开头的 designator（去掉 `@` 后的名字）。
pub(super) const AT_DESIGNATORS: &[&str] = &["annotation", "within", "args", "this", "target"];
/// AspectJ 允许的词操作符别名。
pub(super) const WORD_OPERATORS: &[&str] = &["and", "or", "not"];

pub(super) fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '$'
}

/// 词法片段：一段文本和它在 pointcut 里的角色。
pub(super) struct Piece<'a> {
    pub(super) text: &'a str,
    /// 片段在解码后文本里的字节起点。
    pub(super) start: usize,
    pub(super) role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// designator 名（`@` 开头的带 `@`）。
    Designator,
    /// `execution` 签名里的修饰符和 `throws`。
    Modifier,
    /// 类型模式里的点分段。
    Type,
    /// `execution` 签名里参数表 `(` 前的最后一段（方法名）。
    Method,
    /// 具名 pointcut 引用最后一段的名字。
    Reference,
    /// `bean(...)` 里的名字模式（整段一个片段）。
    Bean,
    /// 引用实参里的绑定名。
    Param,
    /// `&&`、`||`、`!`、括号、逗号、`..`、`*`、`+`、`[]`。
    Operator,
    /// `and` / `or` / `not`。
    WordOperator,
}

/// 括号区域：designator 或具名引用的括号内容。
pub(super) struct Region {
    pub(super) kind: RegionKind,
    /// 括号内范围（解码文本字节）。
    pub(super) content: std::ops::Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RegionKind {
    /// `execution(...)`：内容还要分 head / 参数表。
    Execution,
    /// `within` / `this` / `target`：类型模式。
    Type,
    /// `@annotation` / `@within` / `@this` / `@target`：注解类型模式。
    AnnotationType,
    /// `args(...)` / `@args(...)`：参数模式（类型或绑定名）。
    Params,
    /// `bean(...)`：bean 名字模式。
    Bean,
    /// 具名引用的实参（绑定名）。
    RefArgs,
}

/// 一次词法分析的结果：源文本、片段和括号区域。
pub(super) struct Lexed<'a> {
    pub(super) text: &'a str,
    pub(super) pieces: Vec<Piece<'a>>,
    pub(super) regions: Vec<Region>,
}

struct Scanner<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.text[self.pos..].starts_with(prefix)
    }

    fn skip_ws(&mut self, end: usize) {
        while self.pos < end && self.text[self.pos..].starts_with(char::is_whitespace) {
            self.pos += char_len_at(self.text, self.pos);
        }
    }

    /// 读一个标识符，返回它的范围。
    fn word(&mut self) -> Option<std::ops::Range<usize>> {
        let start = self.pos;
        let first = self.peek()?;
        if !is_ident_start(first) {
            return None;
        }
        self.pos += first.len_utf8();
        while self.peek().is_some_and(is_ident_continue) {
            self.pos += char_len_at(self.text, self.pos);
        }
        Some(start..self.pos)
    }
}

/// `text[at..]` 首字符的 UTF-8 长度。
fn char_len_at(text: &str, at: usize) -> usize {
    text[at..].chars().next().map_or(1, char::len_utf8)
}

/// 词法分析整个表达式。括号不闭合时区域延伸到文本结尾（补全要在半成品上工作）。
pub(super) fn lex(text: &str) -> Lexed<'_> {
    let mut pieces = Vec::new();
    let mut regions = Vec::new();
    let mut scanner = Scanner { text, pos: 0 };
    scan_expr(&mut scanner, text.len(), &mut pieces, &mut regions);
    Lexed {
        text,
        pieces,
        regions,
    }
}

fn push<'a>(pieces: &mut Vec<Piece<'a>>, text: &'a str, range: std::ops::Range<usize>, role: Role) {
    let start = range.start;
    pieces.push(Piece {
        text: &text[range],
        start,
        role,
    });
}

/// 从 `)` 往前找配对的 `(`；不闭合时返回 `end`。
fn matching_paren(scanner: &Scanner, from: usize, end: usize) -> usize {
    let bytes = scanner.text.as_bytes();
    let mut depth = 0usize;
    let mut at = from;
    while at < end {
        match bytes[at] {
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at;
                }
            }
            _ => {}
        }
        at += 1;
    }
    end
}

/// 表达式层：designator / 引用 / 操作符 / 括号子表达式。
fn scan_expr<'a>(
    scanner: &mut Scanner<'a>,
    end: usize,
    pieces: &mut Vec<Piece<'a>>,
    regions: &mut Vec<Region>,
) {
    loop {
        scanner.skip_ws(end);
        if scanner.pos >= end {
            return;
        }
        let start = scanner.pos;
        let Some(c) = scanner.peek() else {
            return;
        };
        match c {
            '(' => {
                scanner.pos += 1;
                push(pieces, scanner.text, start..scanner.pos, Role::Operator);
                let close = matching_paren(scanner, scanner.pos, end);
                scan_expr(scanner, close, pieces, regions);
                if close < end {
                    scanner.pos = close + 1;
                    push(pieces, scanner.text, close..scanner.pos, Role::Operator);
                }
            }
            '!' => {
                scanner.pos += 1;
                push(pieces, scanner.text, start..scanner.pos, Role::Operator);
            }
            '&' if scanner.starts_with("&&") => {
                scanner.pos += 2;
                push(pieces, scanner.text, start..scanner.pos, Role::Operator);
            }
            '|' if scanner.starts_with("||") => {
                scanner.pos += 2;
                push(pieces, scanner.text, start..scanner.pos, Role::Operator);
            }
            '@' => {
                scanner.pos += 1;
                let name = scanner.word();
                if let Some(range) = name.clone() {
                    push(pieces, scanner.text, start..range.end, Role::Designator);
                }
                let name = name.map(|range| scanner.text[range].to_string());
                scan_designator_parens(scanner, end, pieces, regions, name, true);
            }
            c if is_ident_start(c) => {
                let word = scanner.word().expect("ident start checked");
                let text = scanner.text;
                if WORD_OPERATORS.contains(&&text[word.clone()]) {
                    push(pieces, text, word, Role::WordOperator);
                } else if DESIGNATORS.contains(&&text[word.clone()]) {
                    push(pieces, text, word.clone(), Role::Designator);
                    scan_designator_parens(
                        scanner,
                        end,
                        pieces,
                        regions,
                        Some(text[word].to_string()),
                        false,
                    );
                } else {
                    scan_reference(scanner, end, pieces, regions, word);
                }
            }
            _ => {
                scanner.pos += c.len_utf8();
            }
        }
    }
}

/// designator 名之后的 `(...)`；`at` 表示 `@` 开头的 designator。
fn scan_designator_parens<'a>(
    scanner: &mut Scanner<'a>,
    end: usize,
    pieces: &mut Vec<Piece<'a>>,
    regions: &mut Vec<Region>,
    name: Option<String>,
    at: bool,
) {
    let after_name = scanner.pos;
    scanner.skip_ws(end);
    if scanner.peek() != Some('(') {
        scanner.pos = after_name;
        return; // `(` 前有别的东西：交给语法诊断
    }
    let open = scanner.pos;
    scanner.pos += 1;
    push(pieces, scanner.text, open..scanner.pos, Role::Operator);
    let close = matching_paren(scanner, scanner.pos, end);
    let content = scanner.pos..close;
    let Some(name) = name.as_deref() else {
        scanner.pos = close;
        return;
    };
    let known = if at {
        AT_DESIGNATORS.contains(&name)
    } else {
        DESIGNATORS.contains(&name)
    };
    if known {
        let kind = match name {
            "execution" => RegionKind::Execution,
            "bean" => RegionKind::Bean,
            "args" => RegionKind::Params,
            "within" | "this" | "target" if !at => RegionKind::Type,
            _ => RegionKind::AnnotationType,
        };
        match kind {
            RegionKind::Execution => scan_execution(scanner, content.clone(), pieces),
            RegionKind::Bean => {
                let content_text = &scanner.text[content.clone()];
                let leading = content_text.len() - content_text.trim_start().len();
                let trimmed = content_text.trim();
                if !trimmed.is_empty() {
                    push(
                        pieces,
                        scanner.text,
                        content.start + leading..content.start + leading + trimmed.len(),
                        Role::Bean,
                    );
                }
                scanner.pos = close;
            }
            RegionKind::Params => scan_type_pattern(scanner, content.clone(), pieces),
            RegionKind::Type | RegionKind::AnnotationType => {
                scan_type_pattern(scanner, content.clone(), pieces)
            }
            RegionKind::RefArgs => unreachable!("references are not designators"),
        }
        regions.push(Region { kind, content });
    } else {
        // 不认识的 designator：内容不高亮，语法诊断会指出它
        scanner.pos = close;
    }
    if close < end {
        scanner.pos = close + 1;
        push(pieces, scanner.text, close..scanner.pos, Role::Operator);
    }
}

/// 具名引用：`name`、`Type.name`，可带绑定实参 `name(a, b)`。
fn scan_reference<'a>(
    scanner: &mut Scanner<'a>,
    end: usize,
    pieces: &mut Vec<Piece<'a>>,
    regions: &mut Vec<Region>,
    first: std::ops::Range<usize>,
) {
    let text = scanner.text;
    let mut segments = vec![first.clone()];
    loop {
        let dot = scanner.pos;
        scanner.skip_ws(end);
        if scanner.pos >= end || !scanner.starts_with(".") {
            scanner.pos = dot;
            break;
        }
        scanner.pos += 1;
        scanner.skip_ws(end);
        let Some(segment) = scanner.word() else {
            scanner.pos = dot;
            break;
        };
        segments.push(segment);
    }
    for (index, segment) in segments.iter().enumerate() {
        let role = if index + 1 == segments.len() {
            Role::Reference
        } else {
            Role::Type
        };
        push(pieces, text, segment.clone(), role);
    }
    let after_segments = scanner.pos;
    scanner.skip_ws(end);
    if scanner.peek() != Some('(') {
        scanner.pos = after_segments;
        return;
    }
    let open = scanner.pos;
    scanner.pos += 1;
    push(pieces, text, open..scanner.pos, Role::Operator);
    let close = matching_paren(scanner, scanner.pos, end);
    let content = scanner.pos..close;
    // 实参：逗号分隔的绑定名
    let mut at = content.start;
    while at < close {
        let c = text[at..].chars().next().expect("char boundary");
        if c.is_whitespace() {
            at += c.len_utf8();
        } else if c == ',' {
            push(pieces, text, at..at + 1, Role::Operator);
            at += 1;
        } else if is_ident_start(c) {
            let start = at;
            at += c.len_utf8();
            while at < close && text[at..].chars().next().is_some_and(is_ident_continue) {
                at += char_len_at(text, at);
            }
            push(pieces, text, start..at, Role::Param);
        } else {
            at += c.len_utf8();
        }
    }
    regions.push(Region {
        kind: RegionKind::RefArgs,
        content,
    });
    scanner.pos = close;
    if close < end {
        scanner.pos = close + 1;
        push(pieces, text, close..scanner.pos, Role::Operator);
    }
}

/// 类型模式（`within(...)`、`execution` 的各类型段、参数模式）：标识符 → 类型，`*` / `+` /
/// `..` / `[]` / `,` → 操作符，`.` 和引号不高亮。
fn scan_type_pattern<'a>(
    scanner: &mut Scanner<'a>,
    range: std::ops::Range<usize>,
    pieces: &mut Vec<Piece<'a>>,
) {
    let text = scanner.text;
    let mut at = range.start;
    while at < range.end {
        let c = text[at..].chars().next().expect("char boundary");
        if c.is_whitespace() || c == '.' || c == '"' || c == '\'' {
            at += c.len_utf8();
        } else if matches!(c, '[' | ']' | ',' | '*' | '+' | '?') {
            push(pieces, text, at..at + 1, Role::Operator);
            at += 1;
        } else if is_ident_start(c) {
            let start = at;
            at += c.len_utf8();
            while at < range.end && text[at..].chars().next().is_some_and(is_ident_continue) {
                at += char_len_at(text, at);
            }
            push(pieces, text, start..at, Role::Type);
        } else {
            at += c.len_utf8();
        }
    }
    scanner.pos = range.end;
}

/// `execution(...)` 的内容：`[修饰符] 返回类型 [声明类型.]方法名(参数) [throws ...]`。
fn scan_execution<'a>(
    scanner: &mut Scanner<'a>,
    range: std::ops::Range<usize>,
    pieces: &mut Vec<Piece<'a>>,
) {
    let text = scanner.text;
    // 参数表的 `(`：内容里第一个深度 0 的括号
    let mut depth = 0usize;
    let mut open = None;
    let mut at = range.start;
    while at < range.end {
        match text.as_bytes()[at] {
            b'(' if depth == 0 => {
                open = Some(at);
                break;
            }
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += 1;
    }
    let Some(open) = open else {
        scan_type_pattern(scanner, range, pieces);
        return;
    };
    let close = matching_paren(scanner, open + 1, range.end);
    scan_head(scanner, range.start..open, pieces);
    push(pieces, text, open..open + 1, Role::Operator);
    scan_type_pattern(scanner, open + 1..close, pieces);
    if close < range.end {
        push(pieces, text, close..close + 1, Role::Operator);
    }
    // `throws` 子句
    let tail = &text[(close + 1).min(range.end)..range.end];
    let leading = tail.len() - tail.trim_start().len();
    let tail_start = (close + 1).min(range.end) + leading;
    if text[tail_start..range.end].starts_with("throws") {
        let throws_end = (tail_start + "throws".len()).min(range.end);
        push(pieces, text, tail_start..throws_end, Role::Modifier);
        scan_type_pattern(scanner, throws_end..range.end, pieces);
    } else if !tail.trim().is_empty() {
        scan_type_pattern(scanner, tail_start..range.end, pieces);
    }
    scanner.pos = range.end;
}

/// `execution` 的 head：空白分组，前面的组是修饰符或类型，最后一组是 `[声明类型.]方法名`。
fn scan_head<'a>(
    scanner: &mut Scanner<'a>,
    range: std::ops::Range<usize>,
    pieces: &mut Vec<Piece<'a>>,
) {
    let text = scanner.text;
    // 空白分组
    let mut groups = Vec::new();
    let mut at = range.start;
    while at < range.end {
        let c = text[at..].chars().next().expect("char boundary");
        if c.is_whitespace() {
            at += c.len_utf8();
            continue;
        }
        let start = at;
        while at < range.end && !text[at..].starts_with(char::is_whitespace) {
            at += char_len_at(text, at);
        }
        groups.push(start..at);
    }
    let count = groups.len();
    for (index, group) in groups.iter().enumerate() {
        if index + 1 < count {
            let word = &text[group.clone()];
            if index + 2 < count && is_modifier(word) {
                push(pieces, text, group.clone(), Role::Modifier);
            } else {
                // 返回类型（或解析器会拒绝的组）
                scan_type_pattern(scanner, group.clone(), pieces);
            }
        } else {
            // 方法组：最后一个单点（`..` 里的点不算）后的段是方法名
            let word = &text[group.clone()];
            let last_dot = word
                .char_indices()
                .filter(|(at, c)| {
                    *c == '.'
                        && (*at == 0 || word[..*at].ends_with(|prev: char| prev != '.'))
                        && word[*at + 1..].starts_with(|next: char| next != '.')
                })
                .map(|(at, _)| at)
                .next_back();
            match last_dot {
                Some(dot) => {
                    scan_type_pattern(scanner, group.start..group.start + dot, pieces);
                    let method = group.start + dot + 1..group.end;
                    let name = &text[method.clone()];
                    if !name.is_empty() && name.chars().all(is_ident_continue) {
                        push(pieces, text, method, Role::Method);
                    } else {
                        scan_type_pattern(scanner, method, pieces);
                    }
                }
                None => {
                    if !word.is_empty() && word.chars().all(is_ident_continue) {
                        push(pieces, text, group.clone(), Role::Method);
                    } else {
                        scan_type_pattern(scanner, group.clone(), pieces);
                    }
                }
            }
        }
    }
}

/// 与 `aop::parser` 一致的修饰符表。
fn is_modifier(word: &str) -> bool {
    matches!(
        word,
        "public"
            | "protected"
            | "private"
            | "static"
            | "final"
            | "abstract"
            | "synchronized"
            | "native"
            | "strictfp"
            | "default"
    )
}

pub(crate) fn complete(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
    config: &CompletionConfig,
) -> Option<CompletionList> {
    nav::complete(db, file, offset, config)
}

pub(crate) fn hover(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<HoverResult>> {
    nav::hover(db, file, offset)
}

pub(crate) fn goto_definition(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<Vec<NavigationTarget>>> {
    nav::goto_definition(db, file, offset)
}

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<crate::Diagnostic> {
    source::diagnostics(db, file)
}
