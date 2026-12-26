//! Spring MVC / Spring HTTP 接口 / Spring Messaging 的模板变量绑定诊断。
//!
//! 双向核对映射路径里的 `{变量}` 和形参上的绑定注解：
//! - 占位符没有任何 `@PathVariable` / `@DestinationVariable` 绑定 → 警告（服务端是
//!   死占位符；`@HttpExchange` 客户端接口更严重，运行时展开模板直接失败）；
//! - 绑定注解（必需、非 `Optional`/`required = false`）在任何路径变体里都没有
//!   同名占位符 → 警告（每个请求都会 `MissingPathVariableException` /
//!   `MessageHandlingException`）；
//! - 占位符没绑定但同名形参写的是 `@RequestParam` → 在消息里提示注解用错。
//!
//! 覆盖的映射 / 绑定（语义依据 spring-web / spring-webmvc / spring-messaging
//! 7.1.0 源码）：
//! - MVC / WebFlux：`@RequestMapping` + 各动词映射（`value`/`path`）对
//!   `@PathVariable`（`PathVariableMethodArgumentResolver`：必需变量缺失抛
//!   `MissingPathVariableException`；不带名字的 `Map` 形参收下全部变量）；
//! - HTTP 接口客户端：`@HttpExchange` 家族（`value`/`url`），接口方法全检查；
//! - 消息：`@MessageMapping`、`@SubscribeMapping`、`@ConnectMapping`（`value`）
//!   对 `@DestinationVariable`（恒为必需，缺失抛 `MessageHandlingException`；
//!   名字取 `value()`，缺省回退形参名）。类级 `@MessageMapping` 是三种方法映射
//!   共同的前缀（`combine`）。空目的地的 `@MessageMapping` 是标记用法，方法不
//!   会注册，跳过。
//!
//! 语义依据 `UriTemplate.TemplateInfo.parse` / `AntPathMatcher` / `PathPattern`
//! （`{name}` / `{name:regex}` / `{*name}`，花括号按层级配对）和
//! `AnnotatedMethodParameter.getParameterAnnotations`（形参注解会从被覆写的方法
//! 继承，所以实现类方法的绑定集合要并入接口/父类上声明的；没有显式名的注解落在
//! 实现方法的形参上，名字按实现方法的形参取）。
//!
//! 宁缺毋滥（不能证明就不报）：
//! - 抽象类和契约接口（带 MVC / 消息映射但没有 `@HttpExchange`）的方法可能被
//!   实现类整个换掉，不检查；
//! - 路径或显式名是常量引用（`@GetMapping(PATHS.DETAIL)`、`@PathVariable(NAMES.K)`）
//!   时解不出原文，整个方法跳过；类级前缀是常量时反方向不报；
//! - `required` 是常量时按非必需处理；
//! - 父类型是二进制且不在 `java`/`jakarta`/`javax` 包里、或解析不了时，看不到它
//!   的映射和绑定，整个类型跳过；父类型前缀里的占位符只用于反方向的排除；
//! - 多个路径变体取并集（任一变体里有该变量就算存在）；
//! - `@RequestHeader` / `@CookieValue` 缺省值与否由客户端决定，证明不了，不检查；
//! - `@MatrixVariable` 绑定的是段内 `;name=value`，不占模板变量，不参与核对；
//! - `@RSocketExchange` 客户端的 `@DestinationVariable` 是按位置追加路由段的
//!   （不读名字），不按名字核对。

use std::collections::BTreeSet;

use base_db::{Db, SourceFile};
use hir::{ClassId, Semantics, Ty};
use rustc_hash::FxHashSet;
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, SyntaxToken, TextRange, TextSize,
};

use crate::aop_markers::resolved_annotations;
use crate::endpoints::attribute_strings;
use crate::{Diagnostic, DiagnosticCode, Severity};

const WEB: &str = "org/springframework/web/bind/annotation/";
const SERVICE: &str = "org/springframework/web/service/annotation/";
const PATH_VARIABLE: &str = "org/springframework/web/bind/annotation/PathVariable";
const REQUEST_PARAM: &str = "org/springframework/web/bind/annotation/RequestParam";
const HTTP_EXCHANGE: &str = "org/springframework/web/service/annotation/HttpExchange";
const DESTINATION_VARIABLE: &str =
    "org/springframework/messaging/handler/annotation/DestinationVariable";
const PATHS: &[&str] = &["value", "path"];
const URLS: &[&str] = &["value", "url"];
const VALUES: &[&str] = &["value"];
/// 消息家族的方法映射（`@MessageMapping` 一注解两用：STOMP 和 RSocket 服务端）。
const MESSAGING_MAPPINGS: &[&str] = &[
    "org/springframework/messaging/handler/annotation/MessageMapping",
    "org/springframework/messaging/simp/annotation/SubscribeMapping",
    "org/springframework/messaging/rsocket/annotation/ConnectMapping",
];

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<Diagnostic> {
    let root = base_db::parse(db, file).syntax_node();
    let sema = Semantics::new(db);
    let mut diagnostics = Vec::new();
    for decl in root.descendants().filter_map(ast::TypeDecl::cast) {
        db.unwind_if_revision_cancelled();
        check_type(db, &sema, file, &decl, &mut diagnostics);
    }
    diagnostics
}

/// `binary` 是映射注解时给出读路径的属性名。
fn mapping_keys(binary: &str) -> Option<&'static [&'static str]> {
    if let Some(name) = binary.strip_prefix(WEB) {
        return match name {
            "RequestMapping" | "GetMapping" | "PostMapping" | "PutMapping" | "DeleteMapping"
            | "PatchMapping" => Some(PATHS),
            _ => None,
        };
    }
    if MESSAGING_MAPPINGS.contains(&binary) {
        return Some(VALUES);
    }
    let name = binary.strip_prefix(SERVICE)?;
    match name {
        "HttpExchange" | "GetExchange" | "PostExchange" | "PutExchange" | "DeleteExchange"
        | "PatchExchange" => Some(URLS),
        _ => None,
    }
}

fn check_type(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    decl: &ast::TypeDecl,
    out: &mut Vec<Diagnostic>,
) {
    let Some(body) = decl.body() else { return };
    let is_interface = decl.syntax().kind() == SyntaxKind::INTERFACE_DECL;
    // 抽象类的方法可能被子类覆写后换掉映射和绑定
    let is_abstract = decl
        .modifier_list()
        .is_some_and(|list| list.has(SyntaxKind::ABSTRACT_KW));
    let annotations = resolved_annotations(db, sema, file, decl.syntax());
    let type_client = annotations
        .iter()
        .any(|(class, _)| class.binary_name(db) == HTTP_EXCHANGE);
    // 本类型前缀（类上的 @RequestMapping / @HttpExchange / @MessageMapping）路径
    // 字面量；常量前缀解不出原文（里面可能有占位符），反方向整体不报
    let mut own_literals = Vec::new();
    let mut prefix_unknown = false;
    for (class, annotation) in &annotations {
        let Some(keys) = mapping_keys(&class.binary_name(db)) else {
            continue;
        };
        if opaque_arg(annotation, keys) {
            prefix_unknown = true;
        }
        own_literals.extend(literal_tokens(annotation, keys));
    }
    let supers = collect_supers(db, sema, file, decl);
    if supers.unknown {
        return;
    }
    for method in body.syntax().children().filter_map(ast::MethodDecl::cast) {
        db.unwind_if_revision_cancelled();
        let method_annotations = resolved_annotations(db, sema, file, method.syntax());
        let mappings: Vec<(&ClassId, &ast::Annotation)> = method_annotations
            .iter()
            .filter(|(class, _)| mapping_keys(&class.binary_name(db)).is_some())
            .map(|(class, annotation)| (class, annotation))
            .collect();
        if mappings.is_empty() {
            continue;
        }
        let method_client = type_client
            || mappings
                .iter()
                .any(|(class, _)| class.binary_name(db).starts_with(SERVICE));
        // 契约接口（MVC / 消息映射、没有 @HttpExchange）：真正的绑定在实现类的方法上
        if (is_interface && !method_client) || is_abstract {
            continue;
        }
        check_method(
            db,
            sema,
            file,
            &method,
            &mappings,
            &own_literals,
            prefix_unknown,
            &supers,
            out,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn check_method(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    method: &ast::MethodDecl,
    mappings: &[(&ClassId, &ast::Annotation)],
    own_literals: &[SyntaxToken],
    prefix_unknown: bool,
    supers: &Supers,
    out: &mut Vec<Diagnostic>,
) {
    let mapping = mappings
        .iter()
        .any(|(class, _)| MESSAGING_MAPPINGS.contains(&class.binary_name(db).as_str()));
    let mut literals: Vec<SyntaxToken> = Vec::new();
    for (class, annotation) in mappings {
        let keys = mapping_keys(&class.binary_name(db)).unwrap_or(PATHS);
        // 常量路径：占位符集合证明不了
        if opaque_arg(annotation, keys) {
            return;
        }
        literals.extend(literal_tokens(annotation, keys));
    }
    literals.extend(own_literals.iter().cloned());
    if mapping && literals.is_empty() && supers.prefix_vars.is_empty() {
        // 空目的地的 @MessageMapping 是标记用法，方法不会注册
        return;
    }
    // 转义、文本块或属性占位符：解不出路径的原文，证明不了任何方向
    let mut texts = Vec::new();
    for token in &literals {
        let Some(inner) = literal_inner(token) else {
            return;
        };
        if inner.contains("${") {
            return;
        }
        texts.push(inner);
    }
    // 占位符（名字 + 在文件里的范围）
    let mut vars: Vec<(String, TextRange)> = Vec::new();
    for (token, text) in literals.iter().zip(&texts) {
        let base = token.text_range().start() + TextSize::from(1);
        for (name, start, end) in template_vars(text) {
            vars.push((
                name,
                TextRange::new(
                    base + TextSize::try_from(start).unwrap(),
                    base + TextSize::try_from(end).unwrap(),
                ),
            ));
        }
    }
    let method_vars: BTreeSet<&str> = vars.iter().map(|(name, _)| name.as_str()).collect();
    // 反方向的排除集：父类型前缀里的占位符也算存在
    let all_vars: BTreeSet<&str> = method_vars
        .iter()
        .copied()
        .chain(supers.prefix_vars.iter().map(String::as_str))
        .collect();

    // 绑定：本方法形参上的 @PathVariable / @DestinationVariable
    let params: Vec<ast::Param> = method
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .collect();
    let mut bindings = Vec::new();
    let mut request_params = Vec::new();
    let mut catchall = false;
    for param in &params {
        let annotations = resolved_annotations(db, sema, file, param.syntax());
        let find = |binary: &str| {
            annotations
                .iter()
                .find(|(class, _)| class.binary_name(db) == binary)
                .map(|(_, annotation)| annotation)
        };
        let path_variable = find(PATH_VARIABLE);
        let destination_variable = if path_variable.is_some() {
            None
        } else {
            find(DESTINATION_VARIABLE)
        };
        let Some(annotation) = path_variable.or(destination_variable) else {
            if let Some(annotation) = find(REQUEST_PARAM) {
                // 同名提示只在名字解得出时给（常量名可能名不副实）
                if !opaque_arg(annotation, &["value", "name"]) {
                    request_params.push(
                        attribute_strings(annotation, &["value", "name"])
                            .into_iter()
                            .next()
                            .filter(|name| !name.is_empty())
                            .or_else(|| param.name().map(|name| name.text().to_string()))
                            .unwrap_or_default(),
                    );
                }
            }
            continue;
        };
        let kind = if path_variable.is_some() {
            "@PathVariable"
        } else {
            "@DestinationVariable"
        };
        // 显式名是常量：绑定名证明不了，两个方向都没法证明
        if opaque_arg(annotation, &["value", "name"]) {
            return;
        }
        let explicit = attribute_strings(annotation, &["value", "name"])
            .into_iter()
            .next()
            .filter(|name| !name.is_empty());
        let Some(name) = explicit
            .clone()
            .or_else(|| param.name().map(|name| name.text().to_string()))
        else {
            continue;
        };
        let ty = param
            .ty()
            .map(|ty| sema.resolve_type(file, &ty))
            .unwrap_or(Ty::Unknown);
        let binary = match &ty {
            Ty::Class(class, _) => class.binary_name(db).to_string(),
            _ => String::new(),
        };
        // 不带显式名的 Map 形参收下全部变量（仅 @PathVariable）
        if kind == "@PathVariable" && binary == "java/util/Map" && explicit.is_none() {
            catchall = true;
            continue;
        }
        let optional = binary == "java/util/Optional"
            || annotations
                .iter()
                .any(|(class, _)| class.binary_name(db).rsplit('/').next() == Some("Nullable"));
        // @PathVariable 的 required 可配置（常量时按非必需处理）；
        // @DestinationVariable 恒为必需
        let required = if kind == "@PathVariable" && has_arg(annotation, "required") {
            bool_attribute(annotation, "required").unwrap_or(false)
        } else {
            true
        };
        bindings.push((
            name,
            kind,
            required && !optional,
            annotation.syntax().text_range(),
        ));
    }
    // 被覆写方法上声明的绑定对本方法同样生效
    let (inherited, inherited_catchall) =
        inherited_bindings(db, sema, file, supers, method, &params);
    let bound: BTreeSet<&str> = bindings
        .iter()
        .map(|(name, _, _, _)| name.as_str())
        .chain(inherited.iter().map(String::as_str))
        .collect();

    if !catchall && !inherited_catchall {
        let (noun, binder) = if mapping {
            ("destination template variable", "@DestinationVariable")
        } else {
            ("URI template variable", "@PathVariable")
        };
        for (name, range) in &vars {
            if bound.contains(name.as_str()) {
                continue;
            }
            let mut message =
                format!("Spring: {noun} '{{{name}}}' is not bound by any {binder} parameter");
            if request_params.iter().any(|param| param == name) {
                message.push_str(&format!(
                    " (a @RequestParam parameter is named '{name}'; URI variables are bound with @PathVariable)"
                ));
            }
            out.push(Diagnostic {
                range: *range,
                message,
                severity: Severity::Warning,
                code: DiagnosticCode::UnboundUriVariable,
                unused: false,
            });
        }
    }
    for (name, kind, unmatched, range) in &bindings {
        if *unmatched && !prefix_unknown && !all_vars.contains(name.as_str()) {
            let (place, consequence) = if *kind == "@PathVariable" {
                (
                    "in the mapped path",
                    "requests fail with MissingPathVariableException",
                )
            } else {
                (
                    "in the destination",
                    "message handling fails with MessageHandlingException",
                )
            };
            out.push(Diagnostic {
                range: *range,
                message: format!(
                    "Spring: {kind} '{name}' has no matching '{{{name}}}' {place}; {consequence}"
                ),
                severity: Severity::Warning,
                code: DiagnosticCode::UnboundUriVariable,
                unused: false,
            });
        }
    }
}

/// 父类型（传递闭包）里能静态看到的东西。
struct Supers {
    methods: Vec<SuperMethod>,
    /// 父类型前缀里的占位符
    prefix_vars: BTreeSet<String>,
    /// 有看不到映射/绑定的父类型（二进制且不在已知无映射的包里、解析不了、或名字
    /// 是常量）
    unknown: bool,
}

/// 父类型里可以被覆写的方法。
struct SuperMethod {
    name: String,
    arity: usize,
    /// 每个形参位置上的绑定注解。
    bindings: Vec<ParamBinding>,
}

enum ParamBinding {
    None,
    /// 有显式名（`@PathVariable("x")`）。
    Named(String),
    /// 注解存在但没有显式名：落在实现方法的形参上，名字按实现方法的形参取。
    Implicit,
}

fn collect_supers(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    decl: &ast::TypeDecl,
) -> Supers {
    let mut supers = Supers {
        methods: Vec::new(),
        prefix_vars: BTreeSet::new(),
        unknown: false,
    };
    let mut seen = FxHashSet::default();
    let mut queue = super_classes(sema, file, decl, &mut supers.unknown);
    while let Some(class) = queue.pop() {
        if !seen.insert(class) {
            continue;
        }
        let Some((super_file, super_decl)) = type_decl(db, class) else {
            let binary = class.binary_name(db);
            if !binary.starts_with("java/")
                && !binary.starts_with("jakarta/")
                && !binary.starts_with("javax/")
            {
                supers.unknown = true;
            }
            continue;
        };
        for (ann_class, annotation) in
            resolved_annotations(db, sema, super_file, super_decl.syntax())
        {
            let Some(keys) = mapping_keys(&ann_class.binary_name(db)) else {
                continue;
            };
            if opaque_arg(&annotation, keys) {
                supers.unknown = true;
            }
            for token in literal_tokens(&annotation, keys) {
                if let Some(inner) = literal_inner(&token) {
                    supers
                        .prefix_vars
                        .extend(template_vars(inner).into_iter().map(|(name, _, _)| name));
                }
            }
        }
        if let Some(body) = super_decl.body() {
            for method in body.syntax().children().filter_map(ast::MethodDecl::cast) {
                let Some(name) = method.name() else { continue };
                let params: Vec<ast::Param> = method
                    .param_list()
                    .into_iter()
                    .flat_map(|list| list.params())
                    .collect();
                let mut bindings = Vec::new();
                for param in &params {
                    let annotations = resolved_annotations(db, sema, super_file, param.syntax());
                    let annotation = annotations
                        .iter()
                        .find(|(class, _)| class.binary_name(db) == PATH_VARIABLE)
                        .or_else(|| {
                            annotations
                                .iter()
                                .find(|(class, _)| class.binary_name(db) == DESTINATION_VARIABLE)
                        })
                        .map(|(_, annotation)| annotation);
                    let Some(annotation) = annotation else {
                        bindings.push(ParamBinding::None);
                        continue;
                    };
                    if opaque_arg(annotation, &["value", "name"]) {
                        supers.unknown = true;
                    }
                    let explicit = attribute_strings(annotation, &["value", "name"])
                        .into_iter()
                        .next()
                        .filter(|name| !name.is_empty());
                    bindings.push(match explicit {
                        Some(name) => ParamBinding::Named(name),
                        None => ParamBinding::Implicit,
                    });
                }
                supers.methods.push(SuperMethod {
                    name: name.text().to_string(),
                    arity: params.len(),
                    bindings,
                });
            }
        }
        queue.extend(super_classes(
            sema,
            super_file,
            &super_decl,
            &mut supers.unknown,
        ));
    }
    supers
}

/// 被本方法覆写的方法上声明的绑定（名字并集 + 是否 Map 收集）。
fn inherited_bindings(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    supers: &Supers,
    method: &ast::MethodDecl,
    params: &[ast::Param],
) -> (Vec<String>, bool) {
    let Some(name) = method.name() else {
        return (Vec::new(), false);
    };
    let name = name.text().to_string();
    let arity = params.len();
    let mut names = Vec::new();
    let mut catchall = false;
    for super_method in &supers.methods {
        if super_method.name != name || super_method.arity != arity {
            continue;
        }
        for (index, binding) in super_method.bindings.iter().enumerate() {
            match binding {
                ParamBinding::None => {}
                ParamBinding::Named(name) => names.push(name.clone()),
                ParamBinding::Implicit => {
                    // 没有显式名：注解落在实现方法的形参上
                    let Some(param) = params.get(index) else {
                        continue;
                    };
                    let ty = param
                        .ty()
                        .map(|ty| sema.resolve_type(file, &ty))
                        .unwrap_or(Ty::Unknown);
                    let binary = match &ty {
                        Ty::Class(class, _) => class.binary_name(db).to_string(),
                        _ => String::new(),
                    };
                    if binary == "java/util/Map" {
                        catchall = true;
                    } else if let Some(param_name) = param.name() {
                        names.push(param_name.text().to_string());
                    }
                }
            }
        }
    }
    (names, catchall)
}

fn super_classes(
    sema: &Semantics<'_>,
    file: SourceFile,
    decl: &ast::TypeDecl,
    unknown: &mut bool,
) -> Vec<ClassId> {
    let types = decl
        .extends_clause()
        .into_iter()
        .flat_map(|clause| clause.types())
        .chain(
            decl.implements_clause()
                .into_iter()
                .flat_map(|clause| clause.types()),
        );
    let mut result = Vec::new();
    for ty in types {
        match sema.resolve_type(file, &ty) {
            Ty::Class(class, _) => result.push(class),
            // 解析不了的父类型：映射和绑定都可能在那里
            _ => *unknown = true,
        }
    }
    result
}

/// 注解里有没有叫 `key` 的属性。
fn has_arg(annotation: &ast::Annotation, key: &str) -> bool {
    annotation.arg_list().is_some_and(|args| {
        args.args()
            .any(|arg| arg.name_ref().is_some_and(|name| name.text() == key))
    })
}

/// `boolean` 属性的值（`required = false`）。
fn bool_attribute(annotation: &ast::Annotation, key: &str) -> Option<bool> {
    let args = annotation.arg_list()?;
    for arg in args.args() {
        if arg.name_ref().is_some_and(|name| name.text() == key) {
            return match arg.value_expr()?.syntax().text().to_string().as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            };
        }
    }
    None
}

/// 实参的值是不是只由字符串字面量组成（拼接、数组都算）。出现标识符引用
/// （常量）就解不出原文。
fn value_is_literal_only(arg: &ast::AnnotationArg) -> bool {
    arg.value_expr().is_some_and(|expr| {
        !expr
            .syntax()
            .descendants()
            .any(|node| matches!(node.kind(), SyntaxKind::NAME | SyntaxKind::NAME_REF))
    })
}

/// 路径/名字属性里有解不出来的实参（常量引用）：路径或绑定名证明不了。
fn opaque_arg(annotation: &ast::Annotation, keys: &[&str]) -> bool {
    let Some(args) = annotation.arg_list() else {
        return false;
    };
    let named: Vec<ast::AnnotationArg> = args.args().collect();
    let all_unnamed = named.iter().all(|arg| arg.name_ref().is_none());
    named.into_iter().any(|arg| {
        let relevant = all_unnamed
            || arg
                .name_ref()
                .is_some_and(|name| keys.contains(&name.text().as_str()));
        relevant && !value_is_literal_only(&arg)
    })
}

/// 注解里路径属性下的字符串字面量（数组、拼接里的都算）。
fn literal_tokens(annotation: &ast::Annotation, keys: &[&str]) -> Vec<SyntaxToken> {
    let Some(args) = annotation.arg_list() else {
        return Vec::new();
    };
    let named: Vec<ast::AnnotationArg> = args.args().collect();
    let all_unnamed = named.iter().all(|arg| arg.name_ref().is_none());
    named
        .into_iter()
        .filter(|arg| {
            all_unnamed
                || arg
                    .name_ref()
                    .is_some_and(|name| keys.contains(&name.text().as_str()))
        })
        .flat_map(|arg| {
            arg.syntax()
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
        })
        .filter(|token| token.kind() == SyntaxKind::STRING_LITERAL)
        .filter(|token| !token.text().starts_with("\"\"\""))
        .collect()
}

/// 字面量的内容（不解码转义；带转义或文本块返回 `None`）。
fn literal_inner(token: &SyntaxToken) -> Option<&str> {
    let text = token.text();
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('\\')).then_some(inner)
}

/// URI 模板里的变量（`UriTemplate.TemplateInfo.parse` / `AntPathMatcher` /
/// `PathPattern` 的移植）：名字、在文本里的起止。正则里的花括号按层级配对跳过。
pub(crate) fn template_vars(text: &str) -> Vec<(String, usize, usize)> {
    let mut result = Vec::new();
    let mut level = 0usize;
    let mut start = 0;
    for (index, ch) in text.char_indices() {
        match ch {
            '{' => {
                if level == 0 {
                    start = index;
                }
                level += 1;
            }
            '}' => {
                if level == 0 {
                    continue;
                }
                level -= 1;
                if level == 0 {
                    // `{name:regex}` 取冒号前；`{*name}` 去掉星号
                    let name = text[start + 1..index]
                        .split(':')
                        .next()
                        .unwrap_or("")
                        .trim_start_matches('*');
                    if !name.is_empty()
                        && name
                            .chars()
                            .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '$')
                        && name.chars().next().is_some_and(|ch| !ch.is_numeric())
                    {
                        result.push((name.to_owned(), start, index + 1));
                    }
                }
            }
            _ => {}
        }
    }
    result
}

/// `class` 的声明：源码文件加语法树里的类型声明节点。
fn type_decl(db: &dyn Db, class: ClassId) -> Option<(SourceFile, ast::TypeDecl)> {
    let file = hir::class_source_file(db, class)?;
    let decl = hir::class_data(db, class)?.decl?;
    let root = base_db::parse(db, file).syntax_node();
    let node = hir::source_map(db, file).to_node(decl, &root)?;
    ast::TypeDecl::cast(node).map(|decl| (file, decl))
}
