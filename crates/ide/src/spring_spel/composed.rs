//! 用户自定义组合注解（元注解 + `@AliasFor`）。
//!
//! Spring 在运行时用 `MergedAnnotations` 合并元注解：使用点注解的属性只有经
//! `@AliasFor(annotation = F.class, attribute = "x")` 声明才覆盖元注解 F 的属性 x，
//! 同名不会隐式覆盖；同一注解内 `@AliasFor("sibling")` 让两个属性互为别名；被引用的
//! 元注解必须（传递地）元出现。这里按同样的规则把使用点的字符串属性映射回框架注解的
//! 被覆盖属性，交给 [`super::source::framework_context`] 构造求值上下文。
//!
//! 只有工作区源码里定义的注解类型能走通：库注解的 `@AliasFor` 参数读不到，链到它就断
//! （和未解析的 pointcut 引用一样，宁缺毋滥）。

use base_db::{Db, SourceFile};
use hir::{ClassId, Semantics, Ty};
use rustc_hash::FxHashSet;
use syntax::ast::{self, AstNode};

use super::source::{framework_context, is_framework, Context};
use crate::{aop_markers::resolved_annotations, endpoints::attribute_strings};

const ALIAS_FOR: &str = "org/springframework/core/annotation/AliasFor";
/// `@AliasFor` 链的深度上限（防环；正常代码两三层）。
const MAX_DEPTH: usize = 6;

/// 使用点注解 `class`（工作区里定义）的属性 `attribute` 是不是某个框架注解的被覆盖
/// 属性，是则给出对应上下文。`annotation` 是使用点的注解写法（宿主方法从它向上找）。
pub(super) fn context(
    db: &dyn Db,
    sema: &Semantics<'_>,
    class: ClassId,
    annotation: &ast::Annotation,
    attribute: &str,
) -> Option<Context> {
    let (target, target_attribute) = resolve_alias(
        db,
        sema,
        class,
        attribute,
        MAX_DEPTH,
        &mut FxHashSet::default(),
    )?;
    // 被覆盖的框架注解必须传递地元出现在使用点注解上，否则 Spring 会忽略这个别名；
    // 它在 `@interface` 上的声明处写法用于 `beforeInvocation` 这类定义处属性。
    let (_, decl) = meta_closure(db, sema, class)
        .into_iter()
        .find(|(meta, _)| *meta == target)?;
    let binary = target.binary_name(db);
    framework_context(&binary, &target_attribute, annotation, Some(&decl))
}

/// `class` 的属性 `attribute` 经 `@AliasFor` 链映射到的（注解, 属性名）。
/// 没写 `@AliasFor`、链到库注解或超过深度时为 `None`。
fn resolve_alias(
    db: &dyn Db,
    sema: &Semantics<'_>,
    class: ClassId,
    attribute: &str,
    depth: usize,
    visited: &mut FxHashSet<(ClassId, String)>,
) -> Option<(ClassId, String)> {
    if depth == 0 || !visited.insert((class, attribute.to_owned())) {
        return None;
    }
    let (file, decl) = type_decl(db, class)?;
    let method = decl
        .body()?
        .syntax()
        .children()
        .filter_map(ast::MethodDecl::cast)
        .find(|method| method.name().is_some_and(|name| name.text() == attribute))?;
    let list = resolved_annotations(db, sema, file, method.syntax());
    let (_, alias) = list
        .iter()
        .find(|(class, _)| class.binary_name(db) == ALIAS_FOR)?;
    let (target, target_attribute) = alias_target(db, sema, file, alias, attribute)?;
    // `@AliasFor` 省略 `annotation` 实参时指同一注解（注解内互为别名）
    let target = target.unwrap_or(class);
    if target == class {
        return resolve_alias(db, sema, class, &target_attribute, depth - 1, visited);
    }
    if is_framework(db, target) {
        return Some((target, target_attribute));
    }
    resolve_alias(db, sema, target, &target_attribute, depth - 1, visited)
}

/// `@AliasFor` 的目标：`annotation` 类字面量（省略时为 `None`，指同一注解）和
/// `attribute`/`value` 字符串（省略时与本属性同名）。
fn alias_target(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    alias: &ast::Annotation,
    own_name: &str,
) -> Option<(Option<ClassId>, String)> {
    let mut target = None;
    for arg in alias.arg_list()?.args() {
        if arg
            .name_ref()
            .is_some_and(|name| name.text() == "annotation")
        {
            let ast::Expr::ClassLiteral(literal) = arg.value_expr()? else {
                continue;
            };
            // `Foo.class` 的类型多数情况下不在语法树里存成 Type，按标识符段解析
            let ty = match literal.ty() {
                Some(ty) => sema.resolve_type(file, &ty),
                None => {
                    let segments: Vec<syntax::SmolStr> = literal
                        .syntax()
                        .descendants_with_tokens()
                        .filter_map(|element| element.into_token())
                        .filter(|token| token.kind() == syntax::SyntaxKind::IDENT)
                        .map(|token| syntax::SmolStr::new(token.text()))
                        .collect();
                    let scope = sema.type_scope(file, literal.syntax());
                    match hir::resolve_type_path(db, &scope, &segments) {
                        Some(hir::TypeNs::Class(class)) => Ty::class(class),
                        _ => Ty::Unknown,
                    }
                }
            };
            if let Ty::Class(class, _) = ty {
                target = Some(class);
            }
        }
    }
    let attribute = attribute_strings(alias, &["attribute", "value"])
        .into_iter()
        .next()
        .unwrap_or_else(|| own_name.to_owned());
    Some((target, attribute))
}

/// `class` 的传递元注解。只沿工作区源码里的类型递归（库注解读不到声明）。
fn meta_closure(
    db: &dyn Db,
    sema: &Semantics<'_>,
    class: ClassId,
) -> Vec<(ClassId, ast::Annotation)> {
    let mut result = Vec::new();
    let mut seen = FxHashSet::default();
    let mut queue = Vec::from([class]);
    while let Some(class) = queue.pop() {
        let Some((file, decl)) = type_decl(db, class) else {
            continue;
        };
        for (meta, annotation) in resolved_annotations(db, sema, file, decl.syntax()) {
            if seen.insert(meta) {
                result.push((meta, annotation));
                queue.push(meta);
            }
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
