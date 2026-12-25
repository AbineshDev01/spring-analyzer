//! A syntax-only SpEL parser. Byte ranges are relative to the decoded expression.

use std::ops::Range;

pub(super) type ExprId = usize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Missing,
    Literal,
    Name,
    Bean,
    Variable,
    Type,
    Constructor,
    Array,
    Group,
    List,
    Map,
    Entry,
    Member,
    Call,
    Index,
    Select,
    Project,
    Operator,
}

pub(super) struct Expr<'a> {
    pub kind: Kind,
    pub name: &'a str,
    pub focus: Range<usize>,
    pub range: Range<usize>,
    pub children: Vec<ExprId>,
    pub receiver: Option<ExprId>,
    pub dimensions: usize,
}

pub(super) struct Error {
    pub range: Range<usize>,
    pub message: &'static str,
}

pub(super) struct Parsed<'a> {
    pub nodes: Vec<Expr<'a>>,
    pub errors: Vec<Error>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TokenKind {
    Word,
    String,
    Number,
    Symbol,
    Invalid,
    End,
}

#[derive(Clone, Copy)]
pub(super) struct Token<'a> {
    pub kind: TokenKind,
    pub text: &'a str,
    pub start: usize,
}

impl Token<'_> {
    pub(super) fn end(self) -> usize {
        self.start + self.text.len()
    }
}

pub(super) fn parse(text: &str) -> Parsed<'_> {
    parse_tokens(text, &tokenize(text))
}

pub(super) fn parse_tokens<'a>(text: &'a str, tokens: &[Token<'a>]) -> Parsed<'a> {
    let mut parser = Parser {
        text,
        tokens,
        at: 0,
        depth: 0,
        result: Parsed {
            nodes: Vec::new(),
            errors: Vec::new(),
        },
    };
    parser.expression(0);
    if parser.current().kind != TokenKind::End && parser.result.errors.is_empty() {
        parser.error("unexpected token after expression");
    }
    parser.result
}

struct Parser<'a, 'tokens> {
    text: &'a str,
    tokens: &'tokens [Token<'a>],
    at: usize,
    depth: usize,
    result: Parsed<'a>,
}

impl<'a> Parser<'a, '_> {
    fn current(&self) -> Token<'a> {
        self.tokens[self.at]
    }

    fn bump(&mut self) -> Token<'a> {
        let token = self.current();
        self.at += usize::from(token.kind != TokenKind::End);
        token
    }

    fn eat(&mut self, text: &str) -> bool {
        self.current().text == text && {
            self.bump();
            true
        }
    }

    fn expect(&mut self, token: &str, message: &'static str) {
        if !self.eat(token) {
            self.error(message);
        }
    }

    fn error(&mut self, message: &'static str) {
        let token = self.current();
        if self.result.errors.len() < 8 {
            self.result.errors.push(Error {
                range: token.start..token.end(),
                message,
            });
        }
    }

    fn node(
        &mut self,
        kind: Kind,
        token: Token<'a>,
        start: usize,
        children: Vec<ExprId>,
    ) -> ExprId {
        let end = self
            .at
            .checked_sub(1)
            .map_or(start, |at| self.tokens[at].end());
        let id = self.result.nodes.len();
        self.result.nodes.push(Expr {
            kind,
            name: token.text,
            focus: token.start..token.end(),
            range: start..end.max(token.end()),
            children,
            receiver: None,
            dimensions: 0,
        });
        id
    }

    fn missing(&mut self, message: &'static str) -> ExprId {
        self.error(message);
        let token = Token {
            text: "",
            ..self.current()
        };
        self.node(Kind::Missing, token, token.start, vec![])
    }

    fn expression(&mut self, minimum: u8) -> ExprId {
        if self.depth >= 96 {
            return self.missing("expression nesting limit exceeded");
        }
        self.depth += 1;
        let mut left = self.primary();
        let start = self.result.nodes[left].range.start;
        if minimum <= 7 && matches!(self.current().text, "++" | "--") {
            let operator = self.bump();
            left = self.node(Kind::Operator, operator, start, vec![left]);
        }
        let mut last_single = None;
        while let Some((precedence, single)) = infix(self.current().text) {
            if precedence < minimum
                || last_single == Some(precedence)
                || self.result.nodes[left].kind == Kind::Missing
            {
                break;
            }
            let operator = self.bump();
            let mut children = vec![left];
            if operator.text == "?" {
                children.push(self.expression(0));
                self.expect(":", "expected ':' in conditional expression");
            }
            let right_minimum = match operator.text {
                "?" | "?:" => 0,
                _ => precedence + 1,
            };
            children.push(self.expression(right_minimum));
            left = self.node(Kind::Operator, operator, start, children);
            last_single = single.then_some(precedence);
        }
        self.depth -= 1;
        left
    }

    fn primary(&mut self) -> ExprId {
        let token = self.current();
        if matches!(token.text, "+" | "-" | "!" | "++" | "--")
            || token.text.eq_ignore_ascii_case("not")
        {
            self.bump();
            // Unary precedence is higher than exponentiation in SpEL.
            let operand = self.expression(9);
            return self.node(Kind::Operator, token, token.start, vec![operand]);
        }
        let mut value = match token.text {
            "(" => {
                self.bump();
                let value = self.expression(0);
                self.expect(")", "expected ')'");
                self.node(Kind::Group, token, token.start, vec![value])
            }
            "{" => self.collection(),
            "@" | "&" | "#" => self.reference(),
            "T" if self
                .tokens
                .get(self.at + 1)
                .is_some_and(|next| next.text == "(") =>
            {
                self.type_reference(false)
            }
            "new"
                if self
                    .tokens
                    .get(self.at + 1)
                    .is_some_and(|next| next.kind == TokenKind::Word) =>
            {
                self.type_reference(true)
            }
            "[" => {
                self.bump();
                let key = self.expression(0);
                self.expect("]", "expected ']'");
                self.node(Kind::Index, token, token.start, vec![key])
            }
            _ if matches!(token.kind, TokenKind::String | TokenKind::Number)
                || ["true", "false", "null"]
                    .iter()
                    .any(|word| token.text.eq_ignore_ascii_case(word)) =>
            {
                self.bump();
                self.node(Kind::Literal, token, token.start, vec![])
            }
            _ if token.kind == TokenKind::Word => self.member(token.start, None),
            _ => {
                let missing = self.missing(if token.kind == TokenKind::Invalid {
                    "invalid token or unterminated literal"
                } else {
                    "expected expression"
                });
                if token.kind == TokenKind::Invalid {
                    self.bump();
                }
                return missing;
            }
        };
        loop {
            let op = self.current();
            let dotted = self.eat(".") || self.eat("?.");
            let start = self.result.nodes[value].range.start;
            let token = self.current();
            let kind = match token.text {
                "[" if !dotted || op.text == "?." => Kind::Index,
                "?[" | "^[" | "$[" if dotted => Kind::Select,
                "![" if dotted => Kind::Project,
                "#" if dotted => {
                    let reference = self.reference();
                    value = self.node(Kind::Member, token, start, vec![value, reference]);
                    continue;
                }
                _ if dotted => {
                    value = self.member(start, Some(value));
                    continue;
                }
                _ => break,
            };
            self.bump();
            let expression = self.expression(0);
            self.expect("]", "expected ']'");
            let receiver = value;
            value = self.node(kind, token, start, vec![receiver, expression]);
            self.result.nodes[value].receiver = Some(receiver);
        }
        value
    }

    fn member(&mut self, start: usize, receiver: Option<ExprId>) -> ExprId {
        let mut children: Vec<_> = receiver.into_iter().collect();
        if self.current().kind != TokenKind::Word {
            self.error("expected property or method after '.'");
            let token = Token {
                text: "",
                ..self.current()
            };
            let id = self.node(Kind::Member, token, start, children);
            self.result.nodes[id].receiver = receiver;
            return id;
        }
        let name = self.bump();
        let kind = if self.eat("(") {
            self.arguments(&mut children);
            Kind::Call
        } else if receiver.is_some() {
            Kind::Member
        } else {
            Kind::Name
        };
        let id = self.node(kind, name, start, children);
        self.result.nodes[id].receiver = receiver;
        id
    }

    fn reference(&mut self) -> ExprId {
        let operator = self.bump();
        let variable = operator.text == "#";
        let kind = if variable { Kind::Variable } else { Kind::Bean };
        let mut name = self.current();
        if name.kind == TokenKind::Word || (!variable && name.kind == TokenKind::String) {
            self.bump();
        } else {
            self.error("expected reference name");
            name.text = "";
        }
        let mut children = Vec::new();
        if variable && self.eat("(") {
            self.arguments(&mut children);
        }
        self.node(kind, name, operator.start, children)
    }

    fn type_reference(&mut self, constructor: bool) -> ExprId {
        let start = self.bump().start;
        if !constructor {
            self.bump();
        }
        let mut name = self.current();
        if name.kind == TokenKind::Word {
            let mut end = self.bump().end();
            while self.current().kind == TokenKind::Word || self.current().text == "." {
                end = self.bump().end();
            }
            name.text = &self.text[name.start..end];
        } else {
            self.error("expected type name");
            name.text = "";
        }
        let mut children = Vec::new();
        let mut dimensions = 0;
        while self.eat("[") {
            dimensions += 1;
            if constructor && self.current().text != "]" {
                children.push(self.expression(0));
            }
            self.expect("]", "expected ']' in array type");
        }
        let kind = if !constructor {
            self.expect(")", "expected ')' after type reference");
            Kind::Type
        } else if dimensions > 0 {
            if self.current().text == "{" {
                children.push(self.collection());
            }
            Kind::Array
        } else {
            if self.eat("(") {
                self.arguments(&mut children);
            } else {
                self.error("expected constructor arguments");
            }
            Kind::Constructor
        };
        let id = self.node(kind, name, start, children);
        self.result.nodes[id].dimensions = dimensions;
        id
    }

    fn arguments(&mut self, children: &mut Vec<ExprId>) {
        if self.eat(")") {
            return;
        }
        loop {
            children.push(self.expression(0));
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")", "expected ')' after arguments");
    }

    fn collection(&mut self) -> ExprId {
        let open = self.bump();
        let mut children = Vec::new();
        let map = if self.eat(":") {
            true
        } else if self.current().text == "}" {
            false
        } else {
            let first = self.expression(0);
            let map = self.current().text == ":";
            let mut item = first;
            loop {
                if map {
                    let colon = self.current();
                    self.expect(":", "expected ':' between map key and value");
                    let value = self.expression(0);
                    let start = self.result.nodes[item].range.start;
                    item = self.node(Kind::Entry, colon, start, vec![item, value]);
                }
                children.push(item);
                if !self.eat(",") {
                    break;
                }
                item = self.expression(0);
            }
            map
        };
        self.expect("}", "expected '}' after inline collection");
        self.node(
            if map { Kind::Map } else { Kind::List },
            open,
            open.start,
            children,
        )
    }
}

fn infix(text: &str) -> Option<(u8, bool)> {
    Some(match text.to_ascii_lowercase().as_str() {
        "=" => (1, true),
        "?" | "?:" => (1, false),
        "||" | "or" => (2, false),
        "&&" | "and" => (3, false),
        "==" | "!=" | "<" | "<=" | ">" | ">=" | "eq" | "ne" | "lt" | "le" | "gt" | "ge"
        | "matches" | "between" | "instanceof" => (4, true),
        "+" | "-" => (5, false),
        "*" | "/" | "%" | "div" | "mod" => (6, false),
        "^" => (7, true),
        _ => return None,
    })
}

pub(super) fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let ch = rest.chars().next().unwrap();
        let (kind, count) = if ch.is_whitespace() {
            at += ch.len_utf8();
            continue;
        } else if matches!(ch, '\'' | '"') {
            string_token(rest, ch)
        } else if ch.is_ascii_digit() {
            number_token(rest)
        } else if ch.is_alphabetic() || matches!(ch, '_' | '$') && !rest.starts_with("$[") {
            (
                TokenKind::Word,
                rest.find(|ch: char| !super::is_identifier_part(ch))
                    .unwrap_or(rest.len()),
            )
        } else if let Some(symbol) = [
            "?.", "?:", "?[", "^[", "$[", "![", "&&", "||", "==", "!=", "<=", ">=", "++", "--",
        ]
        .into_iter()
        .find(|symbol| rest.starts_with(symbol))
        {
            (TokenKind::Symbol, symbol.len())
        } else {
            (
                if "()[]{}.,:?@#&+-*/%^!=<>".contains(ch) {
                    TokenKind::Symbol
                } else {
                    TokenKind::Invalid
                },
                ch.len_utf8(),
            )
        };
        tokens.push(Token {
            kind,
            text: &rest[..count],
            start: at,
        });
        at += count;
    }
    tokens.push(Token {
        kind: TokenKind::End,
        text: "",
        start: at,
    });
    tokens
}

fn string_token(text: &str, delimiter: char) -> (TokenKind, usize) {
    let mut chars = text.char_indices().skip(1).peekable();
    while let Some((at, ch)) = chars.next() {
        if ch == delimiter && chars.next_if(|(_, next)| *next == delimiter).is_none() {
            return (TokenKind::String, at + 1);
        }
    }
    (TokenKind::Invalid, text.len())
}

pub(super) fn outside_quotes(text: &str) -> bool {
    !tokenize(text)
        .iter()
        .any(|token| token.kind == TokenKind::Invalid && token.text.starts_with(['\'', '"']))
}

pub(super) fn quoted_bean(text: &str, cursor: usize) -> Option<(char, Range<usize>)> {
    let tokens = tokenize(text);
    tokens.windows(2).find_map(|pair| {
        let [operator, name] = pair else { return None };
        if !matches!(operator.text, "@" | "&")
            || !matches!(name.kind, TokenKind::String | TokenKind::Invalid)
        {
            return None;
        }
        let quote = name
            .text
            .chars()
            .next()
            .filter(|ch| matches!(ch, '\'' | '"'))?;
        let start = name.start + 1;
        let end = name.end() - usize::from(name.kind == TokenKind::String);
        (start <= cursor && cursor <= end).then_some((quote, start..end))
    })
}

fn number_token(text: &str) -> (TokenKind, usize) {
    let mut bytes = text.bytes().peekable();
    let hex = text.starts_with("0x") || text.starts_with("0X");
    if hex {
        bytes.next();
        bytes.next();
    }
    let mut digits = 0;
    while bytes
        .next_if(|ch| {
            if hex {
                ch.is_ascii_hexdigit()
            } else {
                ch.is_ascii_digit()
            }
        })
        .is_some()
    {
        digits += 1;
    }
    let mut real = false;
    if !hex
        && text.as_bytes().get(digits) == Some(&b'.')
        && text
            .as_bytes()
            .get(digits + 1)
            .is_some_and(u8::is_ascii_digit)
    {
        real = true;
        bytes.next();
        while bytes.next_if(u8::is_ascii_digit).is_some() {
            digits += 1;
        }
    }
    let mut valid = digits != 0;
    if !hex && bytes.next_if(|ch| matches!(ch, b'e' | b'E')).is_some() {
        real = true;
        bytes.next_if(|ch| matches!(ch, b'+' | b'-'));
        valid &= bytes.next_if(u8::is_ascii_digit).is_some();
        while bytes.next_if(u8::is_ascii_digit).is_some() {}
    }
    if !real {
        bytes.next_if(|ch| matches!(ch, b'l' | b'L'));
    }
    if !hex {
        bytes.next_if(|ch| matches!(ch, b'f' | b'F' | b'd' | b'D'));
    }
    (
        if valid {
            TokenKind::Number
        } else {
            TokenKind::Invalid
        },
        text.len() - bytes.count(),
    )
}

#[cfg(test)]
#[test]
fn grammar_matches_spring_corpus() {
    for line in include_str!("grammar_cases.txt").lines() {
        let (expected, expression) = line.split_once(' ').unwrap();
        let parsed = parse(expression);
        assert_eq!(
            parsed.errors.is_empty(),
            expected == "+",
            "{expression}: {:?}",
            parsed
                .errors
                .iter()
                .map(|error| error.message)
                .collect::<Vec<_>>()
        );
    }
}
