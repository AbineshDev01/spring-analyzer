//! 处理方法的形参 → 请求的参数和请求体，按 Spring MVC / WebFlux 解析形参的规则。

use base_db::SourceFile;
use hir::{NullAnnotation, PrimitiveType, Ty};
use syntax::{
    ast::{self, AstNode},
    SyntaxNode,
};

use super::{
    example::{binary_name, element, extends, is_scalar, Examples, Format},
    find,
    properties::{is_library, properties, Property},
    raw, Annotation, Context, EndpointBody, EndpointParameter,
};

#[derive(Default)]
pub(super) struct Request {
    pub(super) parameters: Vec<EndpointParameter>,
    pub(super) body: Option<EndpointBody>,
}

/// 由框架提供、和请求内容无关的形参：注解。
const PROVIDED: &[&str] = &[
    "AuthenticationPrincipal",
    "CurrentSecurityContext",
    "RegisteredOAuth2AuthorizedClient",
    "RequestAttribute",
    "SessionAttribute",
    "MatrixVariable",
    "Value",
];

/// `declarations`：方法自己和它覆写的方法（形参的注解从那里继承）。
pub(super) fn request(
    cx: &Context<'_>,
    declarations: &[(SourceFile, SyntaxNode)],
    types: &[Ty],
    methods: &[String],
    variables: &[String],
    consumes: &[String],
) -> Request {
    let params: Vec<(SourceFile, Vec<ast::Param>)> = declarations
        .iter()
        .filter_map(|(file, node)| {
            let list = ast::MethodDecl::cast(node.clone())?.param_list()?;
            Some((*file, list.params().collect()))
        })
        .collect();
    let query = methods.is_empty() || methods.iter().any(|m| m == "GET" || m == "HEAD");
    let mut out = Request::default();
    for (index, ty) in types.iter().enumerate() {
        let annotations: Vec<Annotation> = params
            .iter()
            .filter_map(|(file, params)| Some(cx.annotations(*file, params.get(index)?.syntax())))
            .flatten()
            .collect();
        let name = params
            .first()
            .and_then(|(_, params)| params.get(index)?.name())
            .map(|name| name.text().to_string())
            .unwrap_or_default();
        let place = if query { "query" } else { "form" };
        Parameter {
            cx,
            name,
            ty,
            annotations,
            variables,
        }
        .add(&mut out, place, consumes);
    }
    // 路径变量以路径为准：同一个方法的别的路径里的不要，没有形参绑定的也得填
    out.parameters
        .retain(|p| p.place != "path" || variables.contains(&p.name));
    for (index, name) in variables.iter().enumerate() {
        let bound = |p: &EndpointParameter| p.place == "path" && p.name == *name;
        if !out.parameters.iter().any(bound) {
            let at = index.min(out.parameters.len());
            out.parameters.insert(
                at,
                EndpointParameter {
                    place: "path",
                    name: name.clone(),
                    ty: "String".to_owned(),
                    required: true,
                    default: None,
                    example: "string".to_owned(),
                },
            );
        }
    }
    out
}

struct Parameter<'a> {
    cx: &'a Context<'a>,
    name: String,
    ty: &'a Ty,
    annotations: Vec<Annotation>,
    /// 路径里的变量
    variables: &'a [String],
}

impl Parameter<'_> {
    fn add(&self, out: &mut Request, object_place: &'static str, consumes: &[String]) {
        let cx = self.cx;
        let has = |names: &[&str]| find(&self.annotations, names);
        if has(PROVIDED).is_some() {
            return;
        }
        let ty = self.unwrapped();
        let binary = binary_name(cx, &ty);
        if let Some(annotation) = has(&["RequestBody"]) {
            out.body = Some(self.body(&ty, self.required(Some(annotation)), consumes));
            return;
        }
        for (name, place) in [
            ("PathVariable", "path"),
            ("RequestParam", "query"),
            ("RequestHeader", "header"),
            ("CookieValue", "cookie"),
            ("RequestPart", "part"),
        ] {
            let Some(annotation) = has(&[name]) else {
                continue;
            };
            // 收下全部参数的 Map / HttpHeaders 没有名字可写
            if extends(cx, &ty, "java/util/Map") || binary.ends_with("/HttpHeaders") {
                return;
            }
            let place = if is_file(cx, &ty) { "part" } else { place };
            out.parameters.push(self.named(&ty, place, annotation));
            return;
        }
        match binary.as_str() {
            "org/springframework/data/domain/Pageable" => {
                out.parameters.push(optional("page", "int", "0"));
                out.parameters.push(optional("size", "int", "20"));
                out.parameters.push(optional("sort", "String", "id,asc"));
                return;
            }
            "org/springframework/data/domain/Sort" => {
                out.parameters.push(optional("sort", "String", "id,asc"));
                return;
            }
            "org/springframework/http/HttpEntity" | "org/springframework/http/RequestEntity" => {
                if let Some(content) = ty.type_args().first() {
                    out.body = Some(self.body(&content.upper_bound(cx.db), false, consumes));
                }
                return;
            }
            _ => {}
        }
        if is_file(cx, &ty) {
            out.parameters.push(self.plain(&ty, "part", true));
        } else if self.custom_resolver() || is_provided_type(cx, &ty, &binary) {
            // 不是请求的一部分
        } else if is_simple(cx, &ty) {
            // 没有注解的简单类型：可以不给，但是基本类型没有值就会出错（`boolean` 是 `false`）
            let required = matches!(ty, Ty::Primitive(p) if p != PrimitiveType::Boolean);
            out.parameters.push(self.plain(&ty, "query", required));
        } else {
            self.expand("", &ty, object_place, &mut Vec::new(), out);
        }
    }

    /// `Optional<T>`、`Mono<T>` → `T`。
    fn unwrapped(&self) -> Ty {
        let binary = binary_name(self.cx, self.ty);
        match binary.as_str() {
            "java/util/Optional" | "reactor/core/publisher/Mono" => self
                .ty
                .type_args()
                .first()
                .map_or(Ty::Unknown, |arg| arg.upper_bound(self.cx.db)),
            _ => self.ty.clone(),
        }
    }

    fn required(&self, annotation: Option<&Annotation>) -> bool {
        let stated = annotation
            .and_then(|a| raw(a, "required"))
            .is_none_or(|value| value != "false");
        let nullable = self
            .annotations
            .iter()
            .any(|a| NullAnnotation::from_name(&a.name) == NullAnnotation::Nullable);
        stated && !nullable && !binary_name(self.cx, self.ty).starts_with("java/util/Optional")
    }

    fn named(&self, ty: &Ty, place: &'static str, annotation: &Annotation) -> EndpointParameter {
        let default = self.cx.strings(annotation, &["defaultValue"]);
        let default = default.first().map(|text| self.cx.env.interpolate(text));
        let mut out = self.plain(
            ty,
            place,
            default.is_none() && self.required(Some(annotation)),
        );
        if let Some(name) = self.cx.string(annotation, &["value", "name"]) {
            out.name = name;
        }
        if let Some(default) = default {
            if !default.is_empty() {
                out.example = default.clone();
            }
            out.default = Some(default);
        }
        out
    }

    fn plain(&self, ty: &Ty, place: &'static str, required: bool) -> EndpointParameter {
        EndpointParameter {
            place,
            name: self.name.clone(),
            ty: ty.display(self.cx.db),
            required,
            default: None,
            example: example_text(self.cx, ty, &self.annotations),
        }
    }

    fn body(&self, ty: &Ty, required: bool, consumes: &[String]) -> EndpointBody {
        let cx = self.cx;
        let binary = binary_name(cx, ty);
        let content_type = consumes
            .iter()
            .find(|media| !media.starts_with('!') && !media.contains('*'))
            .cloned()
            .unwrap_or_else(|| {
                let default = match binary.as_str() {
                    "java/lang/String" => "text/plain",
                    _ if binary.ends_with("/MultiValueMap") => "application/x-www-form-urlencoded",
                    _ if binary.ends_with("/Resource") || binary == "java/io/InputStream" => {
                        "application/octet-stream"
                    }
                    _ => "application/json",
                };
                default.to_owned()
            });
        EndpointBody {
            ty: ty.display(cx.db),
            required,
            content_type,
            example: Examples::new(cx, Format::Json).value(ty, &self.annotations),
        }
    }

    /// 工作区里自定义的注解（除了校验注解）：形参由应用自己的解析器提供，不是请求参数。
    fn custom_resolver(&self) -> bool {
        self.annotations.iter().any(|a| {
            let Some(name) = a.node.name() else {
                return false;
            };
            let scope = self.cx.sema.type_scope(a.file, a.node.syntax());
            match hir::resolve_type_path(self.cx.db, &scope, &name.segments()) {
                Some(hir::TypeNs::Class(class)) => {
                    a.name != "ModelAttribute"
                        && hir::class_data(self.cx.db, class).is_some_and(|data| {
                            data.is_source
                                && !data.has_annotation("Constraint")
                                && !is_library(&data.binary_name)
                        })
                }
                _ => false,
            }
        })
    }

    /// 绑定对象：每个能绑定的属性一个参数，嵌套对象用 `a.b`。
    fn expand(
        &self,
        prefix: &str,
        ty: &Ty,
        place: &'static str,
        parents: &mut Vec<Ty>,
        out: &mut Request,
    ) {
        const MAX_DEPTH: usize = 4;
        const MAX_PARAMETERS: usize = 200;
        if parents.contains(ty) || parents.len() >= MAX_DEPTH {
            return;
        }
        parents.push(ty.clone());
        for property in properties(self.cx, ty) {
            if !property.bindable || out.parameters.len() >= MAX_PARAMETERS {
                continue;
            }
            let name = format!("{prefix}{}", property.name);
            let cx = self.cx;
            let element = element(cx, &property.ty);
            if is_file(cx, &property.ty) {
                out.parameters.push(bound(cx, name, &property, "part"));
            } else if is_scalar(cx, element.as_ref().unwrap_or(&property.ty)) {
                // 和路径变量同名的属性从路径绑定
                let from_path = self.variables.contains(&name);
                let place = if from_path { "path" } else { place };
                out.parameters.push(bound(cx, name, &property, place));
            } else if element.is_none() && !extends(cx, &property.ty, "java/util/Map") {
                self.expand(&format!("{name}."), &property.ty, place, parents, out);
            }
        }
        parents.pop();
    }
}

fn bound(
    cx: &Context<'_>,
    name: String,
    property: &Property,
    place: &'static str,
) -> EndpointParameter {
    EndpointParameter {
        place,
        name,
        ty: property.ty.display(cx.db),
        required: place == "path"
            || find(&property.annotations, &["NotNull", "NotBlank", "NotEmpty"]).is_some(),
        default: None,
        example: example_text(cx, &property.ty, &property.annotations),
    }
}

fn optional(name: &str, ty: &str, example: &str) -> EndpointParameter {
    EndpointParameter {
        place: "query",
        name: name.to_owned(),
        ty: ty.to_owned(),
        required: false,
        default: None,
        example: example.to_owned(),
    }
}

/// 参数的示例是文本：集合取一个元素，对象（`@RequestPart`）是 JSON。
fn example_text(cx: &Context<'_>, ty: &Ty, annotations: &[Annotation]) -> String {
    if is_file(cx, ty) {
        return "file.txt".to_owned();
    }
    let element = element(cx, ty).filter(|element| is_scalar(cx, element));
    let ty = element.as_ref().unwrap_or(ty);
    let format = if is_scalar(cx, ty) {
        Format::Text
    } else {
        Format::Json
    };
    match Examples::new(cx, format).value(ty, annotations) {
        serde_json::Value::String(text) => text,
        value => value.to_string(),
    }
}

/// 上传的文件，或者它们的集合。
fn is_file(cx: &Context<'_>, ty: &Ty) -> bool {
    let element = element(cx, ty);
    let ty = element.as_ref().unwrap_or(ty);
    [
        "org/springframework/web/multipart/MultipartFile",
        "org/springframework/http/codec/multipart/Part",
        "org/springframework/http/codec/multipart/FilePart",
        "jakarta/servlet/http/Part",
        "javax/servlet/http/Part",
    ]
    .iter()
    .any(|file| extends(cx, ty, file))
}

/// 框架按类型提供的形参：Servlet、`Principal`、`Model`、`BindingResult`、`Locale` 等。
fn is_provided_type(cx: &Context<'_>, ty: &Ty, binary: &str) -> bool {
    const TYPES: &[&str] = &["java/util/Locale", "java/util/TimeZone", "java/time/ZoneId"];
    if TYPES.contains(&binary) || extends(cx, ty, "java/security/Principal") {
        return true;
    }
    // Map 是 Model；没有注解的集合 Spring 绑定不了
    !is_simple(cx, ty)
        && (is_library(binary) || extends(cx, ty, "java/util/Map") || element(cx, ty).is_some())
}

/// 没有注解时按 `@RequestParam` 处理的类型：值和值的数组。
fn is_simple(cx: &Context<'_>, ty: &Ty) -> bool {
    match ty {
        Ty::Array(element) => is_scalar(cx, element),
        _ => is_scalar(cx, ty),
    }
}
