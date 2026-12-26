//! 应用自己的 HTTP 端点连同调用它需要的一切：参数、示例请求体、前缀
//! （`java-analyzer/springEndpoints`）。
//!
//! 哪些方法是端点、路径是什么由 [`crate::endpoints`] 决定；这里只留 Spring 控制器的，按源码补上
//! 细节。注解按简单名认，和那边一样。
//!
//! 不覆盖：JAX-RS、函数式路由（`RouterFunction`）、按类型起作用的自定义
//! `HandlerMethodArgumentResolver`（这种形参会被当成绑定对象）。

mod example;
mod parameters;
mod properties;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use base_db::{workspace, Db, FileId, SourceFile};
use hir::{ClassId, MethodId, Semantics, Subst, Ty, TypeNs, TypeScope};
use rustc_hash::{FxHashMap, FxHashSet};
use serde_json::Value;
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, SyntaxNode, TextRange,
};

use crate::{
    endpoints::{annotations, join_path, request_methods, workspace_endpoints, Endpoint, Source},
    spring_env::{environment_for, SpringEnvironment},
    web_binding::template_vars,
};

#[derive(Debug, Clone, PartialEq)]
pub struct HttpEndpoint {
    /// 空：任何方法
    pub methods: Vec<String>,
    pub path: String,
    pub file_id: FileId,
    /// 方法名
    pub name_range: TextRange,
    /// 整个方法，包括注解
    pub range: TextRange,
    pub handler: String,
    pub module_root: Option<PathBuf>,
    pub base_path: String,
    pub consumes: Vec<String>,
    pub produces: Vec<String>,
    pub secured: Option<String>,
    pub parameters: Vec<EndpointParameter>,
    pub body: Option<EndpointBody>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EndpointParameter {
    /// `path`、`query`、`header`、`cookie`、`form`、`part`
    pub place: &'static str,
    pub name: String,
    pub ty: String,
    pub required: bool,
    pub default: Option<String>,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EndpointBody {
    pub ty: String,
    pub required: bool,
    pub content_type: String,
    pub example: Value,
}

/// 一个注解和它所在的文件（继承来的注解在别的文件里）。
#[derive(Clone)]
struct Annotation {
    name: String,
    file: SourceFile,
    node: ast::Annotation,
}

struct Context<'a> {
    db: &'a dyn Db,
    sema: &'a Semantics<'a>,
    env: &'a SpringEnvironment,
}

impl Context<'_> {
    fn annotations(&self, file: SourceFile, node: &SyntaxNode) -> Vec<Annotation> {
        annotations(node)
            .into_iter()
            .map(|(name, node)| Annotation { name, file, node })
            .collect()
    }

    fn source(&self, file: SourceFile) -> Source<'_> {
        Source {
            sema: self.sema,
            db: self.db,
            file,
        }
    }

    fn strings(&self, annotation: &Annotation, keys: &[&str]) -> Vec<String> {
        self.source(annotation.file).strings(&annotation.node, keys)
    }

    /// 第一个不空的字符串值，`${...}` 已代入。
    fn string(&self, annotation: &Annotation, keys: &[&str]) -> Option<String> {
        self.strings(annotation, keys)
            .into_iter()
            .find(|text| !text.is_empty())
            .map(|text| self.env.interpolate(&text))
    }

    /// 类的声明；库里的类没有。
    fn class_decl(&self, class: ClassId) -> Option<(SourceFile, SyntaxNode)> {
        self.decl(class, hir::class_data(self.db, class)?.decl?)
    }

    /// `class` 所在文件里编号为 `decl` 的声明。
    fn decl(&self, class: ClassId, decl: u32) -> Option<(SourceFile, SyntaxNode)> {
        let file = hir::class_source_file(self.db, class)?;
        let root = base_db::parse(self.db, file).syntax_node();
        let node = hir::source_map(self.db, file).to_node(decl, &root)?;
        Some((file, node))
    }

    /// 类和它的父类型（近的在前）上的注解。
    fn class_annotations(&self, class: ClassId) -> Vec<Annotation> {
        std::iter::once(class)
            .chain(hir::all_supers(self.db, class).iter().copied())
            .filter_map(|class| self.class_decl(class))
            .flat_map(|(file, node)| self.annotations(file, &node))
            .collect()
    }
}

fn find<'a>(annotations: &'a [Annotation], names: &[&str]) -> Option<&'a Annotation> {
    annotations
        .iter()
        .find(|a| names.contains(&a.name.as_str()))
}

/// 注解里这个属性的原文（`false`、`Access.READ_ONLY`）。
fn raw(annotation: &Annotation, key: &str) -> Option<String> {
    crate::endpoints::attribute_exprs(&annotation.node, &[key])
        .first()
        .map(|expr| expr.syntax().text().to_string())
}

/// 类上（或父类型上）有 `@Controller`，直接写的或经由元注解。
fn is_controller(db: &dyn Db, class: ClassId) -> bool {
    let mut queue = vec![class];
    queue.extend(hir::all_supers(db, class).iter().copied());
    let mut seen = FxHashSet::default();
    while let Some(class) = queue.pop() {
        if !seen.insert(class) {
            continue;
        }
        let Some(data) = hir::class_data(db, class) else {
            continue;
        };
        if data.has_annotation("Controller") || data.has_annotation("RestController") {
            return true;
        }
        let scope = TypeScope::class_header(db, class);
        for name in &data.annotations {
            let meta = if data.is_source {
                let segments: Vec<&str> = name.split('.').collect();
                match hir::resolve_type_path(db, &scope, &segments) {
                    Some(TypeNs::Class(meta)) => Some(meta),
                    _ => None,
                }
            } else {
                hir::lookup_class(db, name)
            };
            queue.extend(meta.filter(|m| !m.binary_name(db).starts_with("java/")));
        }
    }
    false
}

/// 端点的方法声明，和实际注册它的具体类。
fn handler(
    db: &dyn Db,
    sema: &Semantics<'_>,
    endpoint: &Endpoint,
) -> Option<(SourceFile, ast::MethodDecl, ClassId)> {
    let files = workspace(db).files(db);
    let file = files.get(endpoint.file_id)?.source;
    let root = base_db::parse(db, file).syntax_node();
    let method = root
        .covering_element(endpoint.focus_range)
        .ancestors()
        .find_map(ast::MethodDecl::cast)?;
    let wanted = endpoint.class_name.as_deref()?;
    let named = |decl: &ast::TypeDecl| decl.name().is_some_and(|name| name.text() == wanted);
    let own = method.syntax().ancestors().find_map(ast::TypeDecl::cast);
    let class = match own.filter(|decl| endpoint.class_file == endpoint.file_id && named(decl)) {
        Some(decl) => sema.class_of_decl(file, &decl)?,
        None => {
            let file = files.get(endpoint.class_file)?.source;
            let root = base_db::parse(db, file).syntax_node();
            let mut decls = root.descendants().filter_map(ast::TypeDecl::cast);
            sema.class_of_decl(file, &decls.find(named)?)?
        }
    };
    Some((file, method, class))
}

/// `server.servlet.context-path` + `spring.mvc.servlet.path`，或 `spring.webflux.base-path`。
fn base_path(env: &SpringEnvironment) -> String {
    let value = |key: &str| {
        env.property(key)
            .and_then(|property| property.value.clone())
            .unwrap_or_default()
    };
    let servlet = join_path(
        &value("server.servlet.context-path"),
        &value("spring.mvc.servlet.path"),
    );
    let path = if servlet == "/" {
        join_path(&value("spring.webflux.base-path"), "")
    } else {
        servlet
    };
    path.trim_end_matches('/').to_owned()
}

/// 代入占位符，路径变量只留名字：`{id:\d+}`、`{*rest}` → `{id}`、`{rest}`。连同变量名。
fn resolve_path(env: &SpringEnvironment, endpoint: &Endpoint) -> (String, Vec<String>) {
    let path = join_path("", &env.interpolate(&endpoint.path));
    let mut out = String::new();
    let mut names = Vec::new();
    let mut last = 0;
    for (name, start, end) in template_vars(&path) {
        // 代入不了的 `${key}` 不是路径变量
        if path[..start].ends_with('$') {
            continue;
        }
        out.push_str(&path[last..start]);
        out.push_str(&format!("{{{name}}}"));
        names.push(name);
        last = end;
    }
    out.push_str(&path[last..]);
    if endpoint.trailing_slash && !out.ends_with('/') {
        out.push('/');
    }
    (out, names)
}

/// 工作区里 Spring 控制器的全部端点；给了 `only` 就只要位置或具体类在这个文件里的。
/// 测试代码里的控制器只在指明它的文件时才给。
pub(crate) fn http_endpoints(db: &dyn Db, only: Option<FileId>) -> Vec<HttpEndpoint> {
    let sema = Semantics::new(db);
    // 同一个类的同一条路径一项，HTTP 方法合在一起
    let mut groups: Vec<(&Endpoint, Vec<String>)> = Vec::new();
    let mut index = FxHashMap::default();
    let all = workspace_endpoints(db);
    for endpoint in all.iter().filter(|e| !e.is_client()) {
        let wanted = match only {
            Some(file) => endpoint.file_id == file || endpoint.class_file == file,
            None => !crate::beans::location(db, endpoint.class_file).1,
        };
        if !wanted {
            continue;
        }
        let key = (
            (endpoint.file_id, endpoint.focus_range),
            (endpoint.class_file, &endpoint.class_name),
            (&endpoint.path, endpoint.trailing_slash),
        );
        let at = *index.entry(key).or_insert_with(|| {
            groups.push((endpoint, Vec::new()));
            groups.len() - 1
        });
        let verb = endpoint.verb.to_string();
        if verb != "ANY" && !groups[at].1.contains(&verb) {
            groups[at].1.push(verb);
        }
    }
    let mut controllers: FxHashMap<ClassId, bool> = FxHashMap::default();
    let mut res = Vec::new();
    for (endpoint, methods) in groups {
        db.unwind_if_revision_cancelled();
        let Some((file, decl, class)) = handler(db, &sema, endpoint) else {
            continue;
        };
        let registered = *controllers.entry(class).or_insert_with(|| {
            hir::class_data(db, class).is_some_and(|data| !data.flags.is_abstract())
                && is_controller(db, class)
        });
        let Some(method) = sema
            .method_of_decl(file, decl.syntax())
            .filter(|_| registered)
        else {
            continue;
        };
        let (module, test) = crate::beans::location(db, endpoint.class_file);
        let env = environment_for(db, module, test);
        let cx = Context {
            db,
            sema: &sema,
            env: &env,
        };
        res.push(describe(&cx, endpoint, methods, class, method, module));
    }
    res.sort_by(|a, b| (&a.path, &a.methods, &a.handler).cmp(&(&b.path, &b.methods, &b.handler)));
    res
}

fn describe(
    cx: &Context<'_>,
    endpoint: &Endpoint,
    mut methods: Vec<String>,
    class: ClassId,
    method: MethodId,
    module: Option<base_db::ModuleId>,
) -> HttpEndpoint {
    let db = cx.db;
    // 注解从被覆写的方法继承，自己的在前
    let mut declarations = vec![method];
    declarations.extend(
        ide_db::overrides::overridden_methods(db, method)
            .methods
            .iter()
            .map(|overridden| overridden.method),
    );
    let declarations: Vec<(SourceFile, SyntaxNode)> = declarations
        .into_iter()
        .filter_map(|id| cx.decl(id.class, hir::method_data(db, id)?.decl?))
        .filter(|(_, node)| node.kind() == SyntaxKind::METHOD_DECL)
        .collect();
    let on_method: Vec<Annotation> = declarations
        .iter()
        .flat_map(|(file, node)| cx.annotations(*file, node))
        .collect();
    let on_class = cx.class_annotations(class);
    let is_mapping = |a: &&Annotation| a.name.ends_with("Mapping") || a.name.ends_with("Exchange");
    let mapping = on_method.iter().find(is_mapping);
    let class_mapping = on_class.iter().find(is_mapping);
    // 类上限定的 HTTP 方法对每个方法都有效
    if let Some(class_mapping) = class_mapping {
        for verb in request_methods(&class_mapping.node) {
            if !methods.contains(&verb) {
                methods.push(verb);
            }
        }
    }
    // 方法上写了就盖过类上的
    let media = |keys: &[&str]| {
        [mapping, class_mapping]
            .into_iter()
            .flatten()
            .map(|a| cx.strings(a, keys))
            .find(|types| !types.is_empty())
            .unwrap_or_default()
    };
    let consumes = media(&["consumes", "contentType"]);
    let secured = ["PreAuthorize", "Secured", "RolesAllowed"];
    let secured = find(&on_method, &secured).or(find(&on_class, &secured));

    let (path, variables) = resolve_path(cx.env, endpoint);
    // 方法声明在泛型父类里时，形参类型里的类型参数按具体类代换
    let subst = match hir::find_super(db, &hir::this_ty(db, class), method.class) {
        Some(Ty::Class(owner, args)) => Subst::for_class(db, owner, &args),
        _ => Subst::empty(),
    };
    let types: Vec<Ty> = hir::method_sig(db, method)
        .params
        .iter()
        .map(|ty| ty.subst(&subst))
        .collect();
    let request = parameters::request(cx, &declarations, &types, &methods, &variables, &consumes);
    let project = workspace(db).project(db);
    HttpEndpoint {
        methods,
        path,
        file_id: endpoint.file_id,
        name_range: endpoint.focus_range,
        range: endpoint.full_range,
        handler: format!(
            "{}.{}",
            endpoint.class_name.as_deref().unwrap_or_default(),
            endpoint.method_name
        ),
        module_root: module
            .and_then(|module| project.modules.get(module.0 as usize))
            .map(|module| module.root.clone()),
        base_path: base_path(cx.env),
        produces: media(&["produces", "accept"]),
        consumes,
        secured: secured.map(|a| a.node.syntax().text().to_string()),
        parameters: request.parameters,
        body: request.body,
    }
}
