use std::ops::Range;

use base_db::Db;
use hir::{PrimitiveType, Ty};

use super::{jpql::path_end, source::QueryParam, Token};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scalar {
    Number,
    String,
    Boolean,
    Enum,
    Uuid,
    Temporal,
}

impl Scalar {
    fn name(self) -> &'static str {
        match self {
            Self::Number => "numeric",
            Self::String => "string",
            Self::Boolean => "boolean",
            Self::Enum => "enum",
            Self::Uuid => "UUID",
            Self::Temporal => "temporal",
        }
    }

    fn of(db: &dyn Db, ty: &Ty) -> Option<Self> {
        let primitive = match ty {
            Ty::Primitive(primitive) => Some(*primitive),
            Ty::Class(class, _) => {
                let name = class.binary_name(db);
                match name.as_str() {
                    "java/lang/String" => return Some(Self::String),
                    "java/util/UUID" => return Some(Self::Uuid),
                    "java/math/BigDecimal" | "java/math/BigInteger" => return Some(Self::Number),
                    "java/time/LocalDate"
                    | "java/time/LocalTime"
                    | "java/time/LocalDateTime"
                    | "java/time/OffsetTime"
                    | "java/time/OffsetDateTime"
                    | "java/time/ZonedDateTime"
                    | "java/time/Instant"
                    | "java/util/Date"
                    | "java/util/Calendar"
                    | "java/sql/Date"
                    | "java/sql/Time"
                    | "java/sql/Timestamp" => return Some(Self::Temporal),
                    _ if hir::class_header(db, *class)
                        .is_some_and(|header| header.kind == hir::ClassKind::Enum) =>
                    {
                        return Some(Self::Enum);
                    }
                    _ => PrimitiveType::from_boxed_class(&name),
                }
            }
            _ => None,
        }?;
        Some(match primitive {
            PrimitiveType::Boolean => Self::Boolean,
            PrimitiveType::Char => Self::String,
            _ => Self::Number,
        })
    }
}

pub(super) fn comparison_problem(
    db: &dyn Db,
    tokens: &[Token<'_>],
    params: &[QueryParam],
    like_bindings: &[usize],
    synthetic_bindings: &[usize],
    mut resolve: impl FnMut(Range<usize>) -> Option<Ty>,
) -> Option<(Range<usize>, String)> {
    let mut operands = Operands::new(tokens, synthetic_bindings);
    if let Some(problem) = operands.function_problem(db, params, &mut resolve) {
        return Some(problem);
    }
    let mut between_pending = false;
    for (index, operator) in tokens.iter().enumerate() {
        let like = operator.word.eq_ignore_ascii_case("like");
        let in_list =
            operator.word.eq_ignore_ascii_case("in") && !operands.in_position_function(index);
        let between = operator.word.eq_ignore_ascii_case("between");
        let distinct_from = operator
            .word
            .eq_ignore_ascii_case("is")
            .then(|| {
                let mut next = index + 1;
                next += usize::from(word_is(tokens, next, "not"));
                (word_is(tokens, next, "distinct") && word_is(tokens, next + 1, "from"))
                    .then_some(next + 2)
            })
            .flatten();
        if between {
            between_pending = true;
        }
        if operator.word.eq_ignore_ascii_case("and") && std::mem::take(&mut between_pending) {
            continue;
        }
        if ["where", "having", "on", "and", "or"]
            .iter()
            .any(|word| operator.word.eq_ignore_ascii_case(word))
            && !index
                .checked_sub(1)
                .is_some_and(|previous| matches!(tokens[previous].word, "." | ":"))
        {
            let start = index + 1 + usize::from(word_is(tokens, index + 1, "not"));
            if let Some(range) = operands.following(start).filter(|range| {
                tokens.get(range.end).is_none_or(|next| {
                    matches!(next.word, ")" | ";")
                        || [
                            "and",
                            "or",
                            "group",
                            "order",
                            "having",
                            "union",
                            "intersect",
                            "except",
                        ]
                        .iter()
                        .any(|word| next.word.eq_ignore_ascii_case(word))
                })
            }) {
                if let Some(kind) = operands
                    .scalar(db, range.clone(), params, false, &mut resolve)
                    .filter(|&kind| kind != Scalar::Boolean)
                {
                    return Some((
                        span(tokens, &range),
                        format!("expected a boolean predicate; found {}", kind.name()),
                    ));
                }
            }
        }
        if !matches!(operator.word, "=" | "<" | ">")
            && !like
            && !in_list
            && !between
            && distinct_from.is_none()
        {
            continue;
        }
        let mut right = distinct_from.unwrap_or(index + 1);
        if tokens.get(right).is_some_and(|next| {
            operator.end == next.start
                && matches!((operator.word, next.word), ("<", ">") | ("<" | ">", "="))
        }) {
            right += 1;
        }
        let mut left = index;
        if let Some(previous) = index.checked_sub(1).map(|index| &tokens[index]) {
            if previous.end == operator.start && matches!(previous.word, "!" | "<" | ">") {
                if previous.word != "!" || operator.word != "=" {
                    continue;
                }
                left -= 1;
            } else if (like || in_list || between) && previous.word.eq_ignore_ascii_case("not") {
                left -= 1;
            }
        }
        let Some(left_range) = operands.preceding(left) else {
            continue;
        };
        let left = operands.scalar(db, left_range.clone(), params, false, &mut resolve);
        if in_list {
            let Some(left) = left else { continue };
            if let Some(problem) = list_problem(db, &operands, right, left, params, &mut resolve) {
                return Some(problem);
            }
            continue;
        }
        let Some(right_range) = operands.following(right) else {
            continue;
        };
        if between {
            let Some(left) = left else { continue };
            let Some(upper) = tokens
                .get(right_range.end)
                .filter(|and| and.word.eq_ignore_ascii_case("and"))
                .and_then(|_| operands.following(right_range.end + 1))
            else {
                continue;
            };
            for range in [right_range, upper] {
                let bound = operands.scalar(db, range.clone(), params, false, &mut resolve);
                if let Some(bound) = bound
                    .filter(|&bound| bound != left && !enum_literal(left, bound, tokens, &range))
                {
                    return Some((
                        span(tokens, &range),
                        format!(
                            "BETWEEN expects {} bounds; found {}",
                            left.name(),
                            bound.name()
                        ),
                    ));
                }
            }
            continue;
        }
        let right = if like && like_bindings.contains(&tokens[right_range.start].start) {
            Some(Scalar::String)
        } else {
            operands.scalar(db, right_range.clone(), params, false, &mut resolve)
        };
        if like {
            for (kind, range) in [(left, &left_range), (right, &right_range)] {
                if let Some(kind) = kind.filter(|kind| *kind != Scalar::String) {
                    return Some((
                        span(tokens, range),
                        format!("LIKE requires string operands; found {}", kind.name()),
                    ));
                }
            }
        }
        if let (Some(left), Some(right)) = (left, right) {
            if left != right
                && !enum_literal(left, right, tokens, &right_range)
                && !enum_literal(right, left, tokens, &left_range)
            {
                return Some((
                    span(tokens, &right_range),
                    format!(
                        "cannot compare {} and {} expressions",
                        left.name(),
                        right.name()
                    ),
                ));
            }
        }
    }
    None
}

/// Hibernate 允许 `@Enumerated(STRING)` 的属性和 `'ACTIVE'` 比，按序号存的和数字比。
fn enum_literal(
    attribute: Scalar,
    literal: Scalar,
    tokens: &[Token<'_>],
    range: &Range<usize>,
) -> bool {
    attribute == Scalar::Enum
        && matches!(literal, Scalar::String | Scalar::Number)
        && range.len() == 1
        && tokens[range.start]
            .word
            .starts_with(|first: char| first == '\'' || first.is_ascii_digit())
}

fn word_is(tokens: &[Token<'_>], index: usize, word: &str) -> bool {
    tokens
        .get(index)
        .is_some_and(|token| token.word.eq_ignore_ascii_case(word))
}

fn list_problem(
    db: &dyn Db,
    operands: &Operands<'_, '_>,
    mut start: usize,
    left: Scalar,
    params: &[QueryParam],
    resolve: &mut impl FnMut(Range<usize>) -> Option<Ty>,
) -> Option<(Range<usize>, String)> {
    let tokens = operands.tokens;
    let parenthesized = tokens.get(start)?.word == "(";
    start += usize::from(parenthesized);
    let first = start;
    if let Some(projection) = operands.subquery_projection(start) {
        let kind = operands.scalar(db, projection.clone(), params, false, resolve)?;
        return (kind != left).then(|| {
            (
                span(tokens, &projection),
                format!("IN expects {} values; found {}", left.name(), kind.name()),
            )
        });
    }
    loop {
        let range = operands.following(start)?;
        let next = tokens.get(range.end).map(|token| token.word);
        let expandable = !parenthesized || start == first && next == Some(")");
        if let Some(right) = operands.scalar(db, range.clone(), params, expandable, resolve) {
            if !parenthesized && !matches!(tokens[start].word, ":" | "?") {
                return Some((
                    span(tokens, &range),
                    "IN requires a collection or array expression outside parentheses".into(),
                ));
            }
            if left != right && !enum_literal(left, right, tokens, &range) {
                return Some((
                    span(tokens, &range),
                    format!("IN expects {} values; found {}", left.name(), right.name()),
                ));
            }
        }
        if !parenthesized || next != Some(",") {
            return None;
        }
        start = range.end + 1;
    }
}

fn span(tokens: &[Token<'_>], range: &Range<usize>) -> Range<usize> {
    tokens[range.start].start..tokens[range.end - 1].end
}

fn arithmetic(token: Option<&Token<'_>>) -> bool {
    token.is_some_and(|token| matches!(token.word, "+" | "-" | "*" | "/" | "%" | "|"))
}

struct Operands<'a, 'query> {
    tokens: &'a [Token<'query>],
    synthetic_bindings: &'a [usize],
    matching: Vec<Option<usize>>,
    functions: Vec<Option<Scalar>>,
}

impl<'a, 'query> Operands<'a, 'query> {
    fn new(tokens: &'a [Token<'query>], synthetic_bindings: &'a [usize]) -> Self {
        let mut stack = Vec::new();
        let mut matching = vec![None; tokens.len()];
        for (index, token) in tokens.iter().enumerate() {
            match token.word {
                "(" => stack.push((index, ")")),
                "[" => stack.push((index, "]")),
                "{" => stack.push((index, "}")),
                word if stack.last().is_some_and(|&(_, close)| word == close) => {
                    let (open, _) = stack.pop().unwrap();
                    matching[open] = Some(index);
                    matching[index] = Some(open);
                }
                _ => {}
            }
        }
        Self {
            tokens,
            synthetic_bindings,
            matching,
            functions: vec![None; tokens.len()],
        }
    }

    fn function_problem(
        &mut self,
        db: &dyn Db,
        params: &[QueryParam],
        resolve: &mut impl FnMut(Range<usize>) -> Option<Ty>,
    ) -> Option<(Range<usize>, String)> {
        use Scalar::{Number, String as Text};

        let tokens = self.tokens;
        // Visit closing parentheses in order: inner function kinds are ready for the outer call.
        for (close, _) in tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| token.word == ")")
        {
            let Some(open) = self.matching[close] else {
                continue;
            };
            let Some(name) = open.checked_sub(1) else {
                continue;
            };
            if name.checked_sub(1).is_some_and(|previous| {
                let word = tokens[previous].word;
                matches!(word, "." | ":" | "?") || word.eq_ignore_ascii_case("new")
            }) {
                continue;
            }
            let function = tokens[name].word.to_ascii_lowercase();
            if function == "position" {
                if let Some(separator) = (open + 1..close)
                    .find(|&at| word_is(tokens, at, "in") && self.in_position_function(at))
                {
                    for argument in [open + 1..separator, separator + 1..close] {
                        if let Some(kind) = self
                            .scalar(db, argument.clone(), params, false, resolve)
                            .filter(|&kind| kind != Text)
                        {
                            return Some((
                                span(tokens, &argument),
                                format!(
                                    "position requires string arguments; found {}",
                                    kind.name()
                                ),
                            ));
                        }
                    }
                    self.functions[name] = Some(Number);
                }
                continue;
            }
            if function == "extract" {
                if let Some(from) = (open + 1..close).find(|&at| word_is(tokens, at, "from")) {
                    let argument = from + 1..close;
                    if let Some(kind) = self
                        .scalar(db, argument.clone(), params, false, resolve)
                        .filter(|&kind| kind != Scalar::Temporal)
                    {
                        return Some((
                            span(tokens, &argument),
                            format!(
                                "extract requires a temporal argument; found {}",
                                kind.name()
                            ),
                        ));
                    }
                    // EXTRACT(date/time from a timestamp) returns a temporal value.
                    self.functions[name] = Some(
                        if word_is(tokens, open + 1, "date") || word_is(tokens, open + 1, "time") {
                            Scalar::Temporal
                        } else {
                            Number
                        },
                    );
                }
                continue;
            }
            if function == "cast" {
                self.functions[name] =
                    self.following(open + 1)
                        .filter(|range| word_is(tokens, range.end, "as"))
                        .and_then(|range| tokens.get(range.end + 1))
                        .and_then(|target| match target.word.to_ascii_lowercase().as_str() {
                            "string" | "character" => Some(Text),
                            "boolean" => Some(Scalar::Boolean),
                            "integer" | "long" | "float" | "double" | "bigdecimal"
                            | "biginteger" => Some(Number),
                            _ => None,
                        });
                continue;
            }
            let (min, max, expected, result) = match function.as_str() {
                "lower" | "upper" | "trim" => (1, 1, Some(Text), Some(Text)),
                "length" => (1, 1, Some(Text), Some(Number)),
                "abs" | "sqrt" | "avg" => (1, 1, Some(Number), Some(Number)),
                // Hibernate accepts dialect-dependent coercions for SUM.
                "count" | "sum" => (1, 1, None, Some(Number)),
                "min" | "max" => (1, 1, None, None),
                "nullif" => (2, 2, None, None),
                // Hibernate accepts a single argument and coerces non-string CONCAT arguments.
                "concat" => (1, usize::MAX, None, Some(Text)),
                "coalesce" => (1, usize::MAX, None, None),
                _ => continue,
            };
            let aggregate = matches!(function.as_str(), "count" | "sum" | "avg" | "min" | "max");
            let distinct = aggregate && tokens[open + 1].word.eq_ignore_ascii_case("distinct");
            let start = open + 1 + usize::from(distinct);
            let mut args = self.arguments(start, close);
            if let Some(empty) = args.iter().find(|arg| arg.is_empty()) {
                return Some((
                    span(tokens, &(empty.start..empty.start + 1)),
                    format!("expected an argument to {}", tokens[name].word),
                ));
            }
            if args.len() < min || args.len() > max && !(function == "count" && distinct) {
                return Some((
                    span(tokens, &(name..name + 1)),
                    format!(
                        "{} expects {}{min} argument{}; found {}",
                        tokens[name].word,
                        if min == max { "" } else { "at least " },
                        if min == 1 && min == max { "" } else { "s" },
                        args.len(),
                    ),
                ));
            }
            if let Some(expected) = expected {
                let arg = &mut args[0];
                if function == "trim" {
                    // TRIM([LEADING|TRAILING|BOTH] [character] FROM value).
                    let mut from = arg.start;
                    if ["leading", "trailing", "both"]
                        .iter()
                        .any(|word| tokens[from].word.eq_ignore_ascii_case(word))
                    {
                        from += 1;
                    }
                    if from < arg.end && tokens[from].word.starts_with('\'') {
                        from += 1;
                    }
                    if from + 1 < arg.end && tokens[from].word.eq_ignore_ascii_case("from") {
                        arg.start = from + 1;
                    }
                }
                if let Some(kind) = self.scalar(db, arg.clone(), params, false, resolve) {
                    if kind != expected {
                        return Some((
                            span(tokens, arg),
                            format!(
                                "{} requires a {} argument; found {}",
                                tokens[name].word,
                                expected.name(),
                                kind.name(),
                            ),
                        ));
                    }
                }
            }
            self.functions[name] = match function.as_str() {
                "min" | "max" | "nullif" => {
                    self.scalar(db, args[0].clone(), params, false, resolve)
                }
                "coalesce" => {
                    // Unknown or mixed branches leave type promotion to the provider.
                    let mut kinds = args
                        .into_iter()
                        .filter(|arg| {
                            arg.len() != 1 || !tokens[arg.start].word.eq_ignore_ascii_case("null")
                        })
                        .map(|arg| self.scalar(db, arg, params, false, resolve));
                    kinds
                        .next()
                        .flatten()
                        .filter(|&first| kinds.all(|kind| kind == Some(first)))
                }
                _ => result,
            };
        }
        None
    }

    fn arguments(&self, mut start: usize, close: usize) -> Vec<Range<usize>> {
        let mut args = Vec::new();
        let mut index = start;
        while index < close {
            if let Some(end) = self.matching[index].filter(|&end| end > index) {
                index = end + 1;
                continue;
            }
            if self.tokens[index].word == "," {
                args.push(start..index);
                start = index + 1;
            }
            index += 1;
        }
        if start < close || !args.is_empty() {
            args.push(start..close);
        }
        args
    }

    fn in_position_function(&self, index: usize) -> bool {
        if index > 0 && matches!(self.tokens[index - 1].word, "." | ":" | "?") {
            return false;
        }
        (0..index)
            .rev()
            .find(|&open| self.matching[open].is_some_and(|close| close > index))
            .is_some_and(|open| open > 0 && word_is(self.tokens, open - 1, "position"))
    }

    fn following(&self, start: usize) -> Option<Range<usize>> {
        let tokens = self.tokens;
        let first = tokens.get(start)?.word;
        let end = if first == "(" {
            self.matching[start]? + 1
        } else if matches!(first, ":" | "?") {
            start + 2
        } else if first.starts_with(['\'', '"']) {
            start + 1
        } else if first.eq_ignore_ascii_case("case")
            && !tokens.get(start + 1).is_some_and(|next| next.word == ".")
        {
            self.case_parts(start)?.0 + 1
        } else if first.as_bytes()[0].is_ascii_digit() {
            if tokens.get(start + 1).is_some_and(|token| token.word == ".")
                && tokens
                    .get(start + 2)
                    .is_some_and(|token| token.word.as_bytes()[0].is_ascii_digit())
            {
                start + 3
            } else {
                start + 1
            }
        } else {
            let path = path_end(tokens, start);
            if path > start && tokens.get(path).is_some_and(|token| token.word == "(") {
                self.matching[path]? + 1
            } else {
                path
            }
        };
        (start < end
            && end <= tokens.len()
            && !arithmetic(tokens.get(end))
            && !tokens
                .get(end)
                .is_some_and(|token| matches!(token.word, "(" | "[" | ".")))
        .then_some(start..end)
    }

    fn preceding(&self, end: usize) -> Option<Range<usize>> {
        let tokens = self.tokens;
        let mut start = end.checked_sub(1)?;
        if tokens[start].word == ")" {
            start = self.matching[start]?;
            if let Some(name) = start.checked_sub(1) {
                let mut head = name;
                while head >= 2 && tokens[head - 1].word == "." {
                    head -= 2;
                }
                let after_keyword = [
                    "where", "having", "on", "and", "or", "not", "when", "then", "else",
                ]
                .iter()
                .any(|word| tokens[head].word.eq_ignore_ascii_case(word));
                if !after_keyword && self.following(head).is_some_and(|range| range.end == end) {
                    start = head;
                }
            }
        } else {
            while start >= 2 && tokens[start - 1].word == "." {
                start -= 2;
            }
            if start > 0 && matches!(tokens[start - 1].word, ":" | "?") {
                start -= 1;
            }
        }
        if arithmetic(start.checked_sub(1).map(|previous| &tokens[previous])) {
            return None;
        }
        self.following(start).filter(|range| range.end == end)
    }

    fn subquery_projection(&self, start: usize) -> Option<Range<usize>> {
        let tokens = self.tokens;
        if !tokens.get(start)?.word.eq_ignore_ascii_case("select") {
            return None;
        }
        let mut first = start + 1;
        if tokens.get(first)?.word.eq_ignore_ascii_case("distinct") {
            first += 1;
        }
        let range = self.following(first)?;
        tokens
            .get(range.end)?
            .word
            .eq_ignore_ascii_case("from")
            .then_some(range)
    }

    fn scalar(
        &self,
        db: &dyn Db,
        mut range: Range<usize>,
        params: &[QueryParam],
        expandable: bool,
        resolve: &mut impl FnMut(Range<usize>) -> Option<Ty>,
    ) -> Option<Scalar> {
        let tokens = self.tokens;
        while range.len() >= 2
            && tokens[range.start].word == "("
            && self.matching[range.start] == Some(range.end - 1)
        {
            range = range.start + 1..range.end - 1;
        }
        if let Some(projection) = self.subquery_projection(range.start) {
            range = projection;
        }
        if self.following(range.start)? != range {
            return None;
        }
        if tokens[range.end - 1].word == ")" {
            return self.functions[range.start];
        }
        let first = tokens[range.start].word;
        if first.eq_ignore_ascii_case("case") && word_is(tokens, range.end - 1, "end") {
            let (_, branches) = self.case_parts(range.start)?;
            let mut kinds = branches
                .into_iter()
                .filter(|branch| branch.len() != 1 || !word_is(tokens, branch.start, "null"))
                .map(|branch| self.scalar(db, branch, params, false, resolve));
            return kinds
                .next()
                .flatten()
                .filter(|&first| kinds.all(|kind| kind == Some(first)));
        }
        if self.synthetic_bindings.contains(&tokens[range.start].start) {
            return None;
        }
        let value = || tokens[range.start + 1].word;
        let ty = match first {
            ":" => params
                .iter()
                .find(|param| param.name == value())?
                .ty
                .clone(),
            "?" => params
                .get(value().parse::<usize>().ok()?.checked_sub(1)?)?
                .ty
                .clone(),
            _ if first.starts_with(['\'', '"']) => return Some(Scalar::String),
            _ if first.eq_ignore_ascii_case("true") || first.eq_ignore_ascii_case("false") => {
                return Some(Scalar::Boolean)
            }
            _ if first.as_bytes()[0].is_ascii_digit() => return Some(Scalar::Number),
            _ => resolve(range)?,
        };
        let ty = if expandable && matches!(first, ":" | "?") {
            match ty {
                Ty::Array(element) => element.as_ref().clone(),
                _ => hir::all_super_tys(db, &ty)
                    .into_iter()
                    .find_map(|candidate| match candidate {
                        Ty::Class(class, args)
                            if class.binary_name(db) == "java/util/Collection" =>
                        {
                            args.first().map(|argument| argument.upper_bound(db))
                        }
                        _ => None,
                    })
                    .unwrap_or(ty),
            }
        } else {
            ty
        };
        Scalar::of(db, &ty)
    }

    fn case_parts(&self, start: usize) -> Option<(usize, Vec<Range<usize>>)> {
        let tokens = self.tokens;
        let mut depth = 1;
        let mut branch = None;
        let mut branches = Vec::new();
        let mut at = start + 1;
        while let Some(token) = tokens.get(at) {
            if let Some(close) = self.matching[at].filter(|&close| close > at) {
                at = close + 1;
                continue;
            }
            if !matches!(tokens[at - 1].word, "." | ":" | "?") {
                if token.word.eq_ignore_ascii_case("case") {
                    depth += 1;
                } else if token.word.eq_ignore_ascii_case("end") {
                    depth -= 1;
                    if depth == 0 {
                        branches.push(branch?..at);
                        return Some((at, branches));
                    }
                } else if depth == 1 && token.word.eq_ignore_ascii_case("then") {
                    branch = Some(at + 1);
                } else if depth == 1 && token.word.eq_ignore_ascii_case("when") {
                    if let Some(start) = branch.take() {
                        branches.push(start..at);
                    }
                } else if depth == 1 && token.word.eq_ignore_ascii_case("else") {
                    branches.push(branch.replace(at + 1)?..at);
                }
            }
            at += 1;
        }
        None
    }
}
