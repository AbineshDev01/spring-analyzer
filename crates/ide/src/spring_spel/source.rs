use std::ops::Range;

use base_db::{Db, SourceFile};
use hir::{Semantics, Ty, TypeNs};
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, SyntaxToken, TextRange, TextSize,
};

use super::{parser, SECURITY, VALUE};
use crate::{Diagnostic, DiagnosticCode, Severity};

const PARSER: &str = "org/springframework/expression/spel/standard/SpelExpressionParser";
const CACHE: &str = "org/springframework/cache/annotation/";
const EVENT_LISTENER: &str = "org/springframework/context/event/EventListener";
const TRANSACTIONAL_EVENT_LISTENER: &str =
    "org/springframework/transaction/event/TransactionalEventListener";
const CONDITIONAL_ON_EXPRESSION: &str =
    "org/springframework/boot/autoconfigure/condition/ConditionalOnExpression";
const AUTHENTICATION_PRINCIPAL: &str =
    "org/springframework/security/core/annotation/AuthenticationPrincipal";
const CURRENT_SECURITY_CONTEXT: &str =
    "org/springframework/security/core/annotation/CurrentSecurityContext";

/// Annotation attributes that the framework resolves as embedded values at
/// startup: `${...}` placeholders first, then `#{...}` SpEL templates — the
/// same evaluation as `@Value`.
const EMBEDDED_VALUE: &[(&str, &[&str])] = &[
    // spring-web: request mapping paths (RequestMappingHandlerMapping)
    (
        "org/springframework/web/bind/annotation/RequestMapping",
        &["path", "value"],
    ),
    (
        "org/springframework/web/bind/annotation/GetMapping",
        &["path", "value"],
    ),
    (
        "org/springframework/web/bind/annotation/PostMapping",
        &["path", "value"],
    ),
    (
        "org/springframework/web/bind/annotation/PutMapping",
        &["path", "value"],
    ),
    (
        "org/springframework/web/bind/annotation/DeleteMapping",
        &["path", "value"],
    ),
    (
        "org/springframework/web/bind/annotation/PatchMapping",
        &["path", "value"],
    ),
    // spring-web: HTTP interface URLs (RequestMappingHandlerMapping)
    (
        "org/springframework/web/service/annotation/HttpExchange",
        &["url", "value"],
    ),
    (
        "org/springframework/web/service/annotation/GetExchange",
        &["url", "value"],
    ),
    (
        "org/springframework/web/service/annotation/PostExchange",
        &["url", "value"],
    ),
    (
        "org/springframework/web/service/annotation/PutExchange",
        &["url", "value"],
    ),
    (
        "org/springframework/web/service/annotation/DeleteExchange",
        &["url", "value"],
    ),
    (
        "org/springframework/web/service/annotation/PatchExchange",
        &["url", "value"],
    ),
    // spring-web: named-value defaults (AbstractNamedValueMethodArgumentResolver)
    (
        "org/springframework/web/bind/annotation/RequestParam",
        &["defaultValue"],
    ),
    (
        "org/springframework/web/bind/annotation/RequestHeader",
        &["defaultValue"],
    ),
    (
        "org/springframework/web/bind/annotation/CookieValue",
        &["defaultValue"],
    ),
    (
        "org/springframework/web/bind/annotation/MatrixVariable",
        &["defaultValue"],
    ),
    // spring-web: CORS values (RequestMappingHandlerMapping)
    (
        "org/springframework/web/bind/annotation/CrossOrigin",
        &[
            "value",
            "origins",
            "originPatterns",
            "allowedHeaders",
            "exposedHeaders",
            "allowCredentials",
            "allowPrivateNetwork",
        ],
    ),
    // spring-context: scheduling strings (ScheduledAnnotationBeanPostProcessor)
    (
        "org/springframework/scheduling/annotation/Scheduled",
        &[
            "cron",
            "zone",
            "fixedDelayString",
            "fixedRateString",
            "initialDelayString",
        ],
    ),
    // spring-context: common annotation lifecycle (CommonAnnotationBeanPostProcessor)
    ("jakarta/annotation/Resource", &["name"]),
    // spring-test: JUnit conditions (AbstractExpressionEvaluatingCondition)
    (
        "org/springframework/test/context/junit/jupiter/EnabledIf",
        &["value", "expression"],
    ),
    (
        "org/springframework/test/context/junit/jupiter/DisabledIf",
        &["value", "expression"],
    ),
    // spring-context: resilience strings (RetryAnnotationBeanPostProcessor)
    (
        "org/springframework/resilience/annotation/Retryable",
        &[
            "maxRetriesString",
            "timeoutString",
            "delayString",
            "jitterString",
            "multiplierString",
            "maxDelayString",
        ],
    ),
    (
        "org/springframework/resilience/annotation/ConcurrencyLimit",
        &["limitString"],
    ),
];

fn embedded_value_attribute(binary: &str, attribute: &str) -> bool {
    EMBEDDED_VALUE
        .iter()
        .any(|(annotation, attributes)| *annotation == binary && attributes.contains(&attribute))
}

#[allow(clippy::enum_variant_names)]
pub(super) enum Context {
    Value,
    Security(ast::Annotation, syntax::SmolStr),
    /// 方法在组合注解的定义处（`@interface` 上）时没有宿主方法。
    Cache(Option<ast::MethodDecl>, Option<bool>),
    Event(ast::Annotation, Option<ast::MethodDecl>),
    /// Spring Boot `@ConditionalOnExpression`: the value is wrapped in `#{...}`
    /// unless it already is a template.
    Expression,
    /// `@AuthenticationPrincipal(expression)`: the root is the principal.
    Principal,
    /// `@CurrentSecurityContext(expression)`: the root is the security context.
    SecurityContext,
    Parser,
    Template(String, String),
}

pub(super) fn context(db: &dyn Db, file: SourceFile, token: &SyntaxToken) -> Option<Context> {
    let literal = token.parent()?;
    let parent = literal.parent()?;
    let sema = Semantics::new(db);
    if let Some(arg) = ast::AnnotationArg::cast(parent.clone()) {
        let annotation = ast::Annotation::cast(arg.syntax().parent()?.parent()?)?;
        let scope = sema.type_scope(file, annotation.syntax());
        let TypeNs::Class(class) =
            hir::resolve_type_path(db, &scope, &annotation.name()?.segments())?
        else {
            return None;
        };
        let binary = class.binary_name(db);
        let attribute = arg
            .name_ref()
            .map_or_else(|| "value".into(), |name| name.text());
        if let Some(context) = framework_context(&binary, &attribute, &annotation, None) {
            return Some(context);
        }
        // 不是表内的框架注解：也许是被元注解 + `@AliasFor` 组合出的用户注解
        return super::composed::context(db, &sema, class, &annotation, &attribute);
    }
    let args = ast::ArgList::cast(parent)?;
    let mut arguments = args.args();
    if arguments.next()?.syntax() != &literal {
        return None;
    }
    let call = ast::MethodCall::cast(args.syntax().parent()?)?;
    if call.name_ref()?.text() != "parseExpression" {
        return None;
    }
    let ty = sema.type_of_expr(file, &call.receiver()?)?;
    if !hir::all_super_tys(db, &ty)
        .into_iter()
        .any(|ty| matches!(ty, Ty::Class(class, _) if class.binary_name(db) == PARSER))
    {
        return None;
    }
    let Some(argument) = arguments.next() else {
        return Some(Context::Parser);
    };
    if arguments.next().is_some() {
        return None;
    }
    if argument.syntax().text() == "null" {
        return Some(Context::Parser);
    }
    let ast::Expr::NewExpr(template) = argument else {
        return None;
    };
    if !matches!(sema.type_of_expr(file, &ast::Expr::NewExpr(template.clone())), Some(Ty::Class(class, _)) if class.binary_name(db) == "org/springframework/expression/common/TemplateParserContext")
    {
        return None;
    }
    let args = template.arg_list()?;
    let mut delimiters = args.args();
    let Some(prefix) = delimiters.next() else {
        return Some(Context::Template("#{".into(), "}".into()));
    };
    let suffix = delimiters.next()?;
    if delimiters.next().is_some() {
        return None;
    }
    let decode = |expr: ast::Expr| {
        let token = expr.syntax().first_token()?;
        (token.kind() == SyntaxKind::STRING_LITERAL
            && token.text_range() == expr.syntax().text_range())
        .then(|| Source::new(&token))
        .flatten()
        .map(|source| source.text)
        .filter(|text| !text.is_empty())
    };
    Some(Context::Template(decode(prefix)?, decode(suffix)?))
}

/// 框架注解（`binary`）的 `attribute` 属性按哪个上下文求值。`annotation` 是使用点的
/// 注解写法（方法等宿主声明从它向上找）；组合注解时 `decl` 是框架注解在 `@interface`
/// 上的声明处写法（`beforeInvocation` 这类定义处属性从这里读）。
pub(super) fn framework_context(
    binary: &str,
    attribute: &str,
    annotation: &ast::Annotation,
    decl: Option<&ast::Annotation>,
) -> Option<Context> {
    if let Some(operation) = binary.strip_prefix(CACHE) {
        let result = match (operation, attribute) {
            ("Cacheable", "key" | "condition") => Some(false),
            ("Cacheable", "unless") | ("CachePut", "key" | "condition" | "unless") => Some(true),
            ("CacheEvict", "key" | "condition") => {
                let annotation = decl.unwrap_or(annotation);
                let before = annotation.arg_list()?.args().find(|arg| {
                    arg.name_ref()
                        .is_some_and(|name| name.text() == "beforeInvocation")
                });
                match before {
                    None => Some(true),
                    Some(arg) => match arg.value_expr()?.syntax().text().to_string().as_str() {
                        "true" => Some(false),
                        "false" => Some(true),
                        _ => return None,
                    },
                }
            }
            _ => return None,
        };
        let method = annotation
            .syntax()
            .ancestors()
            .find_map(ast::MethodDecl::cast);
        return Some(Context::Cache(method, result));
    }
    // `@TransactionalEventListener` aliases `@EventListener.condition`.
    if binary == EVENT_LISTENER || binary == TRANSACTIONAL_EVENT_LISTENER {
        if attribute != "condition" {
            return None;
        }
        let method = annotation
            .syntax()
            .ancestors()
            .find_map(ast::MethodDecl::cast);
        return Some(Context::Event(annotation.clone(), method));
    }
    if embedded_value_attribute(binary, attribute) {
        return Some(Context::Value);
    }
    if binary == CONDITIONAL_ON_EXPRESSION && attribute == "value" {
        return Some(Context::Expression);
    }
    if binary == AUTHENTICATION_PRINCIPAL && attribute == "expression" {
        return Some(Context::Principal);
    }
    if binary == CURRENT_SECURITY_CONTEXT && attribute == "expression" {
        return Some(Context::SecurityContext);
    }
    if attribute != "value" {
        return None;
    }
    if binary == VALUE {
        return Some(Context::Value);
    }
    let name = binary.strip_prefix(SECURITY)?;
    matches!(
        name,
        "PreAuthorize" | "PostAuthorize" | "PreFilter" | "PostFilter"
    )
    .then(|| Context::Security(annotation.clone(), name.into()))
}

/// `class` 是否是属性表覆盖的框架注解（组合注解的 `@AliasFor` 链到这里终止）。
pub(super) fn is_framework(db: &dyn Db, class: hir::ClassId) -> bool {
    let binary = class.binary_name(db);
    if let Some(operation) = binary.strip_prefix(CACHE) {
        return matches!(operation, "Cacheable" | "CachePut" | "CacheEvict");
    }
    if let Some(name) = binary.strip_prefix(SECURITY) {
        return matches!(
            name,
            "PreAuthorize" | "PostAuthorize" | "PreFilter" | "PostFilter"
        );
    }
    binary == VALUE
        || binary == EVENT_LISTENER
        || binary == TRANSACTIONAL_EVENT_LISTENER
        || binary == CONDITIONAL_ON_EXPRESSION
        || binary == AUTHENTICATION_PRINCIPAL
        || binary == CURRENT_SECURITY_CONTEXT
        || EMBEDDED_VALUE
            .iter()
            .any(|(annotation, _)| *annotation == binary)
}

pub(crate) struct Source {
    pub(crate) text: String,
    offsets: Vec<usize>,
    start: TextSize,
}

impl Source {
    pub(crate) fn new(token: &SyntaxToken) -> Option<Self> {
        let raw = token.text().strip_prefix('"')?;
        let raw = raw.strip_suffix('"').unwrap_or(raw);
        let mut chars = raw.char_indices().peekable();
        let mut text = String::new();
        let mut offsets = vec![0];
        while let Some((_, ch)) = chars.next() {
            let decoded = if ch == '\\' {
                match chars.next()?.1 {
                    'b' => '\u{8}',
                    't' => '\t',
                    'n' => '\n',
                    'f' => '\u{c}',
                    'r' => '\r',
                    's' => ' ',
                    first @ '0'..='7' => {
                        let mut value = first.to_digit(8)?;
                        for _ in 1..if first <= '3' { 3 } else { 2 } {
                            let Some(digit) = chars.peek().and_then(|(_, ch)| ch.to_digit(8))
                            else {
                                break;
                            };
                            chars.next();
                            value = value * 8 + digit;
                        }
                        char::from_u32(value)?
                    }
                    'u' => {
                        while chars.next_if(|(_, ch)| *ch == 'u').is_some() {}
                        let mut unit = 0;
                        for _ in 0..4 {
                            unit = unit * 16 + chars.next()?.1.to_digit(16)?;
                        }
                        char::from_u32(unit)?
                    }
                    escaped @ ('\'' | '"' | '\\') => escaped,
                    _ => return None,
                }
            } else {
                ch
            };
            let end = chars.peek().map_or(raw.len(), |(at, _)| *at);
            offsets.resize(text.len() + decoded.len_utf8(), *offsets.last()?);
            text.push(decoded);
            offsets.push(end);
        }
        Some(Self {
            text,
            offsets,
            start: token.text_range().start() + TextSize::from(1),
        })
    }

    pub(crate) fn position(&self, offset: TextSize) -> Option<usize> {
        let source = usize::from(offset.checked_sub(self.start)?);
        self.offsets
            .iter()
            .enumerate()
            .find_map(|(at, raw)| (*raw == source && self.text.is_char_boundary(at)).then_some(at))
    }

    pub(crate) fn range(&self, range: Range<usize>) -> TextRange {
        let offset = |at| self.start + TextSize::try_from(self.offsets[at]).unwrap();
        TextRange::new(offset(range.start), offset(range.end))
    }

    pub(super) fn expressions(&self, context: &Context) -> Vec<(usize, &str, bool)> {
        if matches!(context, Context::Expression) && !self.text.starts_with("#{") {
            // Spring Boot wraps a bare value in `#{...}`: the whole string is one
            // expression. `${...}` placeholders are substituted before that.
            return if self.text.contains("${") {
                Vec::new()
            } else {
                vec![(0, &self.text, true)]
            };
        }
        let (prefix, suffix, placeholders) = match context {
            Context::Value | Context::Expression => ("#{", "}", true),
            Context::Template(prefix, suffix) => (prefix.as_str(), suffix.as_str(), false),
            _ => return vec![(0, &self.text, true)],
        };
        let mut regions = Vec::new();
        let mut at = 0;
        while at < self.text.len() {
            let rest = &self.text[at..];
            let expr = rest.find(prefix);
            let property = placeholders.then(|| rest.find("${")).flatten();
            let (index, spel) = match (expr, property) {
                (None, None) => break,
                (Some(index), None) => (index, true),
                (Some(index), Some(property)) if index < property => (index, true),
                (_, Some(property)) => (property, false),
            };
            at += index + if spel { prefix.len() } else { 2 };
            let close = if spel { suffix } else { "}" };
            let end = closing_delimiter(&self.text[at..], close, spel).map(|index| at + index);
            if spel {
                regions.push((
                    at,
                    &self.text[at..end.unwrap_or(self.text.len())],
                    end.is_some(),
                ));
            }
            let Some(end) = end else { break };
            at = end + close.len();
        }
        regions
    }
}

pub(super) fn encode(text: &str) -> String {
    let mut encoded = String::new();
    for ch in text.chars() {
        match ch {
            '\\' => encoded.push_str("\\\\"),
            '"' => encoded.push_str("\\\""),
            '\n' => encoded.push_str("\\n"),
            '\r' => encoded.push_str("\\r"),
            '\t' => encoded.push_str("\\t"),
            _ => encoded.push(ch),
        }
    }
    encoded
}

pub(crate) fn closing_delimiter(text: &str, suffix: &str, spel: bool) -> Option<usize> {
    let mut brackets = Vec::new();
    let mut quote = None;
    let mut chars = text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        if let Some(delimiter) = quote {
            if ch == delimiter && chars.next_if(|(_, next)| *next == delimiter).is_none() {
                quote = None;
            }
            continue;
        }
        if brackets.is_empty() && text[at..].starts_with(suffix) {
            return Some(at);
        }
        match ch {
            '\'' | '"' if spel => quote = Some(ch),
            '{' => brackets.push('}'),
            '(' if spel => brackets.push(')'),
            '[' if spel => brackets.push(']'),
            '}' | ')' | ']' if brackets.last() == Some(&ch) => {
                brackets.pop();
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<Diagnostic> {
    let root = base_db::parse(db, file).syntax_node();
    let mut diagnostics = Vec::new();
    for token in root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
    {
        if token.kind() != SyntaxKind::STRING_LITERAL {
            continue;
        }
        let Some(context) = context(db, file, &token) else {
            continue;
        };
        let Some(source) = Source::new(&token) else {
            continue;
        };
        for (start, text, closed) in source.expressions(&context) {
            // Property placeholders are substituted before SpEL is parsed by Spring.
            if text.contains("${")
                || matches!(context, Context::Cache(..)) && text.trim().is_empty()
            {
                continue;
            }
            let parsed = parser::parse(text);
            let problem = if !closed {
                Some((
                    text.len()..text.len(),
                    "expected closing delimiter for template expression",
                ))
            } else {
                parsed
                    .errors
                    .first()
                    .map(|error| (error.range.clone(), error.message))
                    .or_else(|| {
                        let Context::Cache(method, Some(false)) = &context else {
                            return None;
                        };
                        if method
                            .as_ref()
                            .and_then(|method| method.param_list())
                            .is_some_and(|params| {
                                params.params().any(|param| {
                                    param.name().is_some_and(|name| name.text() == "result")
                                })
                            })
                        {
                            return None;
                        }
                        parsed
                            .nodes
                            .iter()
                            .find(|node| {
                                node.kind == parser::Kind::Variable && node.name == "result"
                            })
                            .map(|node| {
                                (
                                    node.range.clone(),
                                    "#result is unavailable before the cached method returns",
                                )
                            })
                    })
            };
            if let Some((range, message)) = problem {
                diagnostics.push(Diagnostic {
                    range: source.range(start + range.start..start + range.end),
                    message: format!("SpEL: {message}"),
                    severity: Severity::Error,
                    code: DiagnosticCode::SyntaxError,
                    unused: false,
                });
            }
        }
    }
    diagnostics
}
