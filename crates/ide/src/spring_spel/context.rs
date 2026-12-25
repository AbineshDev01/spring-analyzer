use std::collections::BTreeMap;

use base_db::{Db, SourceFile};
use hir::{Modifiers, Ty};
use syntax::ast::{self, AstNode};

use super::{is_identifier_part, types::indexed_type, Suggestions};

pub(super) fn type_prefix(before: &str) -> Option<(usize, &str)> {
    let (open, marker) = [
        before.rmatch_indices("T(").next(),
        before.rmatch_indices("new ").next(),
    ]
    .into_iter()
    .flatten()
    .max_by_key(|(offset, _)| *offset)?;
    let prefix = before[open + marker.len()..].trim_start();
    (prefix.chars().all(|ch| ch == '.' || is_identifier_part(ch))
        && !before[..open].ends_with(is_identifier_part)
        && super::parser::outside_quotes(&before[..open]))
    .then_some((before.len() - prefix.len(), prefix))
}

pub(super) fn type_names(db: &dyn Db, file: SourceFile, prefix: &str) -> Suggestions {
    let (package, name) = prefix.rsplit_once('.').unwrap_or(("java.lang", prefix));
    let package_path = package.replace('.', "/");
    let mut names = Vec::new();
    for class in hir::package_classes(db, &package_path) {
        if class.starts_with(name)
            && hir::lookup_class_from(db, Some(file), &format!("{package_path}/{class}"))
                .and_then(|class| hir::class_header(db, class))
                .is_some_and(|header| header.flags.contains(Modifiers::PUBLIC))
        {
            let label = if prefix.contains('.') {
                format!("{package}.{class}")
            } else {
                class.to_string()
            };
            names.push((label, None, "SpEL type".to_owned()));
        }
    }
    if prefix.contains('.') || !prefix.is_empty() {
        let parent = if prefix.contains('.') {
            package_path.as_str()
        } else {
            ""
        };
        for part in hir::subpackages(db, parent) {
            if part.starts_with(name) {
                let label = if parent.is_empty() {
                    part.to_string()
                } else {
                    format!("{package}.{part}")
                };
                names.push((label, None, "Java package".to_owned()));
            }
        }
    }
    names.sort_unstable();
    names
}

pub(super) fn resolve_type(db: &dyn Db, file: SourceFile, name: &str) -> Option<Ty> {
    let qualified = if name.contains('.') {
        name.to_owned()
    } else {
        format!("java.lang.{name}")
    };
    let parts = qualified
        .split('.')
        .map(syntax::SmolStr::new)
        .collect::<Vec<_>>();
    hir::resolve_qualified_class_visible(db, file, &parts).map(Ty::class)
}

pub(super) fn security_variables(
    db: &dyn Db,
    file: SourceFile,
    annotation: &ast::Annotation,
    context: &str,
) -> BTreeMap<String, Ty> {
    let sema = hir::Semantics::new(db);
    let mut variables = BTreeMap::from([
        (
            "authentication".to_owned(),
            Ty::well_known(db, "org/springframework/security/core/Authentication"),
        ),
        ("principal".to_owned(), Ty::object(db)),
        ("this".to_owned(), Ty::object(db)),
        ("#root".to_owned(), Ty::object(db)),
        ("#this".to_owned(), Ty::object(db)),
    ]);
    let filter_target = crate::endpoints::attribute_strings(annotation, &["filterTarget"])
        .into_iter()
        .next()
        .filter(|name| !name.is_empty());
    let mut filter_types = Vec::new();
    if let Some(method) = annotation
        .syntax()
        .ancestors()
        .find_map(ast::MethodDecl::cast)
    {
        if let Some(params) = method.param_list() {
            for (index, param) in params.params().enumerate() {
                let Some(ty) = param.ty().map(|ty| sema.resolve_type(file, &ty)) else {
                    continue;
                };
                if let Some(name) = param.name() {
                    variables.insert(format!("#{}", name.text()), ty.clone());
                    if context == "PreFilter"
                        && filter_target
                            .as_deref()
                            .is_none_or(|target| name.text() == target)
                    {
                        filter_types.extend(indexed_type(db, &ty));
                    }
                }
                variables.insert(format!("#p{index}"), ty.clone());
                variables.insert(format!("#a{index}"), ty);
            }
        }
        if let Some(ty) = method.return_type().map(|ty| sema.resolve_type(file, &ty)) {
            if context == "PostAuthorize" {
                variables.insert("returnObject".to_owned(), ty);
            } else if context == "PostFilter" {
                filter_types.extend(indexed_type(db, &ty));
            }
        }
    }
    if matches!(context, "PreFilter" | "PostFilter") {
        let ty = match filter_types.as_slice() {
            [ty] => ty.clone(),
            _ => Ty::object(db),
        };
        variables.insert("filterObject".to_owned(), ty);
    }
    variables
}

pub(super) fn event_variables(
    db: &dyn Db,
    file: SourceFile,
    annotation: &ast::Annotation,
    method: Option<&ast::MethodDecl>,
) -> BTreeMap<String, Ty> {
    let sema = hir::Semantics::new(db);
    let root = Ty::well_known(
        db,
        "org/springframework/context/event/EventExpressionRootObject",
    );
    let mut variables = BTreeMap::from([
        ("#root".to_owned(), root.clone()),
        ("#this".to_owned(), root),
    ]);
    // `event` and `args` are properties of the root object; the dedicated
    // context also exposes them unqualified.
    variables.insert(
        "event".to_owned(),
        event_type(db, &sema, file, annotation, method),
    );
    variables.insert("args".to_owned(), Ty::array(Ty::object(db)));
    if let Some(params) = method.and_then(|method| method.param_list()) {
        for (index, param) in params.params().enumerate() {
            let Some(ty) = param.ty().map(|ty| sema.resolve_type(file, &ty)) else {
                continue;
            };
            if let Some(name) = param.name() {
                variables.insert(format!("#{}", name.text()), ty.clone());
            }
            variables.insert(format!("#p{index}"), ty.clone());
            variables.insert(format!("#a{index}"), ty);
        }
    }
    variables
}

/// The type of the `event` root property: the `classes`/`value` class literal,
/// else the listener method's first parameter, else `ApplicationEvent`.
fn event_type(
    db: &dyn Db,
    sema: &hir::Semantics<'_>,
    file: SourceFile,
    annotation: &ast::Annotation,
    method: Option<&ast::MethodDecl>,
) -> Ty {
    let classes = annotation
        .arg_list()
        .into_iter()
        .flat_map(|list| list.args())
        .find(|arg| {
            arg.name_ref()
                .is_none_or(|name| matches!(name.text().as_str(), "classes" | "value"))
        })
        .and_then(|arg| arg.value_expr());
    let literal = |expr: &ast::Expr| match expr {
        ast::Expr::ClassLiteral(literal) => literal
            .ty()
            .map(|ty| sema.resolve_type(file, &ty))
            .unwrap_or(Ty::Unknown),
        _ => Ty::Unknown,
    };
    let ty = match classes {
        Some(ast::Expr::ArrayInitializer(list)) => list
            .exprs()
            .map(|expr| literal(&expr))
            .find(|ty| !ty.is_unknown())
            .unwrap_or(Ty::Unknown),
        Some(expr) => literal(&expr),
        None => Ty::Unknown,
    };
    if ty.is_unknown() {
        method
            .and_then(|method| method.param_list())
            .and_then(|params| params.params().next())
            .and_then(|param| param.ty())
            .map(|ty| sema.resolve_type(file, &ty))
            .filter(|ty| !ty.is_unknown())
            .unwrap_or_else(|| Ty::well_known(db, "org/springframework/context/ApplicationEvent"))
    } else {
        ty
    }
}

/// `@AuthenticationPrincipal(expression)`: the principal object is the root.
pub(super) fn principal_variables(db: &dyn Db) -> BTreeMap<String, Ty> {
    let principal = Ty::object(db);
    BTreeMap::from([
        ("#root".to_owned(), principal.clone()),
        ("#this".to_owned(), principal),
    ])
}

/// `@CurrentSecurityContext(expression)`: the security context is the root.
pub(super) fn security_context_variables(db: &dyn Db) -> BTreeMap<String, Ty> {
    let context = Ty::well_known(
        db,
        "org/springframework/security/core/context/SecurityContext",
    );
    BTreeMap::from([
        ("#root".to_owned(), context.clone()),
        ("#this".to_owned(), context),
    ])
}

pub(super) fn cache_variables(
    db: &dyn Db,
    file: SourceFile,
    method: Option<&ast::MethodDecl>,
    result: Option<bool>,
) -> BTreeMap<String, Ty> {
    let sema = hir::Semantics::new(db);
    let root = Ty::well_known(
        db,
        "org/springframework/cache/interceptor/CacheExpressionRootObject",
    );
    let mut variables = BTreeMap::from([("#root".into(), root.clone()), ("#this".into(), root)]);
    if let Some(params) = method.and_then(|method| method.param_list()) {
        for (index, param) in params.params().enumerate() {
            let mut ty = param
                .ty()
                .map_or(Ty::Unknown, |ty| sema.resolve_type(file, &ty));
            for _ in 0..param.extra_dims() + usize::from(param.is_varargs()) {
                ty = Ty::array(ty);
            }
            if let Some(name) = param.name() {
                variables.insert(format!("#{}", name.text()), ty.clone());
            }
            variables.insert(format!("#p{index}"), ty.clone());
            variables.insert(format!("#a{index}"), ty);
        }
    }
    if result != Some(false) {
        let ty = method
            .and_then(|method| method.return_type())
            .map_or(Ty::Unknown, |ty| sema.resolve_type(file, &ty));
        let value = match &ty {
            Ty::Class(class, args) => match class.binary_name(db).as_str() {
                "java/util/Optional"
                | "java/util/concurrent/CompletableFuture"
                | "reactor/core/publisher/Mono" => {
                    args.first().map_or(Ty::Unknown, |ty| ty.upper_bound(db))
                }
                "reactor/core/publisher/Flux" => Ty::well_known(db, "java/util/List")
                    .as_class()
                    .map_or(Ty::Unknown, |class| {
                        Ty::class_with_args(class, args.to_vec())
                    }),
                _ => ty,
            },
            _ => ty,
        };
        variables.insert("#result".into(), value);
    }
    variables
}

pub(super) fn expression_words(
    before: &str,
    prefix: &str,
    security: bool,
    variables: impl FnOnce() -> BTreeMap<String, Ty>,
) -> Suggestions {
    let last = before.trim_end().chars().next_back();
    if last.is_some_and(|ch| matches!(ch, '.' | '@')) {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut add = |name: &str, params: Option<&str>, detail: &str| {
        if name.starts_with(prefix) {
            result.push((
                name.to_owned(),
                params.map(str::to_owned),
                detail.to_owned(),
            ));
        }
    };
    if last == Some('#') {
        for name in variables().keys().filter_map(|name| name.strip_prefix('#')) {
            add(name, None, "SpEL variable");
        }
        return result;
    }
    const OPERATORS: &[&str] = &[
        "and",
        "or",
        "eq",
        "ne",
        "lt",
        "le",
        "gt",
        "ge",
        "div",
        "mod",
        "matches",
        "between",
        "instanceof",
    ];
    let trimmed = before.trim_end();
    let word = &trimmed[trimmed.trim_end_matches(is_identifier_part).len()..];
    let after_operand = before.ends_with(char::is_whitespace)
        && !OPERATORS.contains(&word)
        && word != "not"
        && last.is_some_and(|ch| is_identifier_part(ch) || matches!(ch, ')' | ']' | '\'' | '"'));
    if after_operand {
        for word in OPERATORS {
            add(word, None, "SpEL operator");
        }
        return result;
    }
    for word in ["true", "false", "null", "new", "not"] {
        add(word, None, "SpEL keyword");
    }
    add("T", Some("(type)"), "SpEL type reference");
    // Unqualified names resolve against the evaluation context's root object
    // (Spring Security's `principal`, `@EventListener`'s `event` and `args`).
    for name in variables().keys().filter(|name| !name.starts_with('#')) {
        add(
            name,
            None,
            if security {
                "Spring Security variable"
            } else {
                "Spring context property"
            },
        );
    }
    if security {
        for (name, params) in [
            ("hasRole", "(role)"),
            ("hasAnyRole", "(roles...)"),
            ("hasAuthority", "(authority)"),
            ("hasAnyAuthority", "(authorities...)"),
            ("isAnonymous", "()"),
            ("isRememberMe", "()"),
            ("isAuthenticated", "()"),
            ("isFullyAuthenticated", "()"),
            ("permitAll", "()"),
            ("denyAll", "()"),
            ("hasPermission", "(target, permission)"),
            ("hasPermission", "(id, type, permission)"),
        ] {
            add(name, Some(params), "Spring Security function");
        }
    }
    result
}
