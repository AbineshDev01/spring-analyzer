//! pointcut 文本的位置检测与诊断。

use base_db::{Db, SourceFile};
use hir::{Semantics, TypeNs};
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, SyntaxToken,
};

use crate::aop_markers::resolved_annotations;
use crate::spring_spel::JavaStringSource;
use crate::{aop, Diagnostic, DiagnosticCode, Severity};

/// 带 pointcut 表达式的六个 AspectJ 注解（Spring `AbstractAspectJAdvisorFactory`）。
const ANNOTATIONS: &[&str] = &[
    "org/aspectj/lang/annotation/Pointcut",
    "org/aspectj/lang/annotation/Around",
    "org/aspectj/lang/annotation/Before",
    "org/aspectj/lang/annotation/After",
    "org/aspectj/lang/annotation/AfterReturning",
    "org/aspectj/lang/annotation/AfterThrowing",
];

/// 注解里承载 pointcut 的属性。顺序同 Spring 的 `EXPRESSION_ATTRIBUTES`：
/// 解析时从前往后取第一个非空的，后面的属性不会到达 AspectJ。
const ATTRIBUTES: &[&str] = &["pointcut", "value"];

pub(super) struct At {
    pub(super) source: JavaStringSource,
    pub(super) annotation: ast::Annotation,
    /// 字面量所在的属性名（无名单实参按 Spring 规则算 `value`）。
    pub(super) attribute: &'static str,
}

/// 字符串字面量是否是 pointcut 表达式属性。
pub(super) fn at(db: &dyn Db, file: SourceFile, token: &SyntaxToken) -> Option<At> {
    if token.kind() != SyntaxKind::STRING_LITERAL {
        return None;
    }
    let literal = token.parent()?;
    let arg = ast::AnnotationArg::cast(literal.parent()?)?;
    let attribute: &'static str = match arg
        .name_ref()
        .as_ref()
        .map(|name| name.text().to_string())
        .as_deref()
    {
        Some("pointcut") => "pointcut",
        Some("value") | None => "value",
        Some(_) => return None,
    };
    let annotation = ast::Annotation::cast(arg.syntax().parent()?.parent()?)?;
    let scope = Semantics::new(db).type_scope(file, annotation.syntax());
    let TypeNs::Class(class) = hir::resolve_type_path(db, &scope, &annotation.name()?.segments())?
    else {
        return None;
    };
    if !ANNOTATIONS.contains(&class.binary_name(db).as_str()) {
        return None;
    }
    Some(At {
        source: JavaStringSource::new(token)?,
        annotation,
        attribute,
    })
}

/// 光标所在的 pointcut 表达式和光标在解码文本里的字节位置。
pub(super) fn at_offset(
    db: &dyn Db,
    file: SourceFile,
    offset: syntax::TextSize,
) -> Option<(At, usize)> {
    let root = base_db::parse(db, file).syntax_node();
    let token = root
        .token_at_offset(offset)
        .find(|token| token.kind() == SyntaxKind::STRING_LITERAL)?;
    let at = at(db, file, &token)?;
    let cursor = at.source.position(offset)?;
    Some((at, cursor))
}

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<Diagnostic> {
    let text: &str = file.text(db);
    if !text.contains("aspectj.lang.annotation") {
        return Vec::new();
    }
    let root = base_db::parse(db, file).syntax_node();
    let mut diagnostics = Vec::new();
    for token in root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
    {
        if token.kind() != SyntaxKind::STRING_LITERAL {
            continue;
        }
        let Some(at) = at(db, file, &token) else {
            continue;
        };
        let source = &at.source;
        // Spring 的 `AspectJAnnotation` 构造时从 `EXPRESSION_ATTRIBUTES` 里取
        // 第一个非空属性；全空则抛 `IllegalArgumentException`（"is not a
        // valid AspectJ annotation"），`BeanFactoryAspectJAdvisorsBuilder` 捕获
        // 后整个 aspect 被静默丢弃，只留 debug 日志——方法上必然失效。
        if source.text.is_empty() {
            // 兄弟属性非空（或解不出原文的常量）时 Spring 会回退过去，空属性无害
            if on_method(&at.annotation) && !rescued_by_sibling(&at.annotation, at.attribute) {
                diagnostics.push(Diagnostic {
                    range: token.text_range(),
                    message: "Pointcut: empty pointcut expression; Spring discards the entire \
                              aspect containing it at startup (logged at debug level only)"
                        .to_string(),
                    severity: Severity::Error,
                    code: DiagnosticCode::SyntaxError,
                    unused: false,
                });
            }
            continue;
        }
        if source.text.trim().is_empty() {
            // 非空但全空白：Spring 视其为表达式（`isEmpty` 才跳过），匹配期解析
            // 失败，这条 advice 静默死亡。被更高优先级的非空属性盖住时无害。
            if on_method(&at.annotation) && !outranked(&at.annotation, at.attribute) {
                diagnostics.push(Diagnostic {
                    range: token.text_range(),
                    message: "Pointcut: blank pointcut expression; Spring cannot parse it and \
                              the advice never matches any join point"
                        .to_string(),
                    severity: Severity::Error,
                    code: DiagnosticCode::SyntaxError,
                    unused: false,
                });
            }
            continue;
        }
        // Spring 只解析第一个非空属性；被更高优先级非空属性（或解不出的常量）
        // 盖住的属性不会到达 AspectJ，语法错误无后果
        if outranked(&at.annotation, at.attribute) {
            continue;
        }
        let problem = match aop::parse(&source.text) {
            Err(aop::PointcutError::UnsupportedDesignator { name, offset }) => Some((
                offset..offset + name.len(),
                format!("Spring AOP does not support the `{name}` pointcut designator"),
            )),
            Err(aop::PointcutError::Malformed { offset, message }) => {
                Some((offset..offset, message))
            }
            Err(error) => Some((source.text.len()..source.text.len(), error.to_string())),
            Ok(_) => None,
        };
        if let Some((range, message)) = problem {
            diagnostics.push(Diagnostic {
                range: source.range(range),
                message: format!("Pointcut: {message}"),
                severity: Severity::Error,
                code: DiagnosticCode::SyntaxError,
                unused: false,
            });
        }
    }
    // 方法上直接标注的 advice 注解完全没写表达式属性（裸 `@Before` 等）：
    // `resolvePointcutExpression` 两个属性全空时同样抛异常，整个 aspect 被丢弃
    let sema = Semantics::new(db);
    for method in root.descendants().filter_map(ast::MethodDecl::cast) {
        db.unwind_if_revision_cancelled();
        for (class, annotation) in resolved_annotations(db, &sema, file, method.syntax()) {
            if !ANNOTATIONS.contains(&class.binary_name(db).as_str()) {
                continue;
            }
            if !expression_args(&annotation).is_empty() {
                continue;
            }
            diagnostics.push(Diagnostic {
                range: annotation.syntax().text_range(),
                message: "Pointcut: no pointcut expression set; Spring discards the entire \
                          aspect containing it at startup (logged at debug level only)"
                    .to_string(),
                severity: Severity::Error,
                code: DiagnosticCode::SyntaxError,
                unused: false,
            });
        }
    }
    diagnostics
}

/// 注解是否直接标在方法声明上。`@interface` 声明处的 `@Before("")` 是组合注解
/// （`@AliasFor` 在使用点覆盖）的合法默认值，参数/字段上的 advice 注解 Spring
/// 不读——只有方法上的空/缺失表达式才是死代码。
fn on_method(annotation: &ast::Annotation) -> bool {
    annotation
        .syntax()
        .parent()
        .and_then(ast::ModifierList::cast)
        .and_then(|list| list.syntax().parent())
        .is_some_and(|element| ast::MethodDecl::can_cast(element.kind()))
}

/// `pointcut`/`value` 属性实参的字面量状态：`None` = 写了但解不出原文（常量
/// 引用、拼接、文本块），`Some(text)` = 字面量原文（不解码转义，只看空不空）。
/// 没写的属性不在返回值里；无名的单实参按 Spring 的规则算 `value`。
fn expression_args(annotation: &ast::Annotation) -> Vec<(&'static str, Option<String>)> {
    let Some(list) = annotation.arg_list() else {
        return Vec::new();
    };
    let args: Vec<_> = list.args().collect();
    if args.iter().all(|arg| arg.name_ref().is_none()) {
        return match args.as_slice() {
            [arg] => vec![("value", literal_text(arg))],
            _ => Vec::new(),
        };
    }
    let mut res = Vec::new();
    for arg in args {
        let Some(name) = arg.name_ref() else {
            continue;
        };
        let Some(&key) = ATTRIBUTES.iter().find(|key| **key == name.text()) else {
            continue;
        };
        res.push((key, literal_text(&arg)));
    }
    res
}

fn literal_text(arg: &ast::AnnotationArg) -> Option<String> {
    let expr = arg.value_expr()?;
    let token = expr.syntax().first_token()?;
    // 整个表达式必须是这一个字符串字面量；拼接/常量/文本块解不出原文
    if token.kind() != SyntaxKind::STRING_LITERAL || expr.syntax().last_token()? != token {
        return None;
    }
    let raw = token.text().strip_prefix('"')?.strip_suffix('"')?;
    if raw.contains('"') {
        return None; // 文本块
    }
    Some(raw.to_string())
}

/// 空属性是否被兄弟属性救走：兄弟非空（含全空白——Spring 的判空只看
/// `isEmpty`）或解不出原文时，Spring 用的是兄弟属性。
fn rescued_by_sibling(annotation: &ast::Annotation, attribute: &str) -> bool {
    expression_args(annotation).iter().any(|(key, literal)| {
        key != &attribute && literal.as_deref().is_none_or(|text| !text.is_empty())
    })
}

/// 属性是否被更高优先级的非空属性（`pointcut` 先于 `value`）盖住：被盖住的
/// 属性 Spring 根本不解析，语法错误没有后果。解不出的常量也按盖住处理。
fn outranked(annotation: &ast::Annotation, attribute: &str) -> bool {
    let Some(index) = ATTRIBUTES.iter().position(|key| *key == attribute) else {
        return false;
    };
    expression_args(annotation).iter().any(|(key, literal)| {
        ATTRIBUTES[..index].contains(key) && literal.as_deref().is_none_or(|text| !text.is_empty())
    })
}
