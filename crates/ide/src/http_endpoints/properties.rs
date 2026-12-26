//! 请求对象的属性：Jackson 反序列化认的（示例请求体），以及 Spring 数据绑定认的（查询 / 表单参数）。

use hir::{ClassData, ClassId, ClassKind, FieldData, MethodData, Modifiers, Subst, Ty, Visibility};
use syntax::{ast::AstNode, SyntaxKind};

use super::{find, raw, Annotation, Context};

pub(super) struct Property {
    /// Java 里的名字
    pub(super) name: String,
    /// JSON 里的名字
    pub(super) json: String,
    pub(super) ty: Ty,
    /// 字段、访问器和构造器形参上的
    pub(super) annotations: Vec<Annotation>,
    /// JSON 里不要：`@JsonIgnore`、只读
    pub(super) ignored: bool,
    /// Spring 能绑定：有 setter 或构造器形参
    pub(super) bindable: bool,
}

/// 类和父类里的一层，类型参数已代换。
struct Level {
    class: ClassId,
    data: std::sync::Arc<ClassData>,
    subst: Subst,
}

/// 按声明顺序（父类的在前，和 Jackson 相同）。
pub(super) fn properties(cx: &Context<'_>, ty: &Ty) -> Vec<Property> {
    let db = cx.db;
    let Some(class) = ty.as_class() else {
        return Vec::new();
    };
    let is_interface = hir::class_data(db, class).is_some_and(|data| data.is_interface());
    let mut levels: Vec<Level> = hir::all_super_tys(db, ty)
        .into_iter()
        .filter_map(|ty| {
            let Ty::Class(class, args) = ty else {
                return None;
            };
            let data = hir::class_data(db, class)?;
            let ours = data.is_interface() == is_interface && !is_library(&data.binary_name);
            ours.then(|| Level {
                class,
                data,
                subst: Subst::for_class(db, class, &args),
            })
        })
        .collect();
    levels.reverse();
    let on_class = cx.class_annotations(class);
    let naming = find(&on_class, &["JsonNaming"])
        .and_then(|a| raw(a, "value"))
        .or_else(|| {
            let property = cx.env.property("spring.jackson.property-naming-strategy")?;
            property.value.clone()
        })
        .unwrap_or_default();
    let ignored: Vec<String> = on_class
        .iter()
        .filter(|a| a.name == "JsonIgnoreProperties")
        .filter(|a| raw(a, "allowSetters").as_deref() != Some("true"))
        .flat_map(|a| cx.strings(a, &["value"]))
        .collect();
    // `@Jacksonized` 的 builder、放开字段可见性：全部字段都能写
    let open = find(&on_class, &["Jacksonized"]).is_some()
        || find(&on_class, &["JsonAutoDetect"])
            .and_then(|a| raw(a, "fieldVisibility"))
            .is_some_and(|value| value.ends_with("ANY"));

    let mut res: Vec<Property> = Vec::new();
    for at in 0..levels.len() {
        for mut property in level_properties(cx, &levels, at, open) {
            let explicit = property
                .annotations
                .iter()
                .filter(|a| matches!(a.name.as_str(), "JsonProperty" | "JsonSetter"))
                .find_map(|a| cx.string(a, &["value"]));
            property.json = explicit.unwrap_or_else(|| rename(&property.json, &naming));
            property.ignored |= ignored.contains(&property.json);
            // 子类的同名属性盖过父类的，位置不变
            match res.iter_mut().find(|p| p.name == property.name) {
                Some(existing) => *existing = property,
                None => res.push(property),
            }
        }
    }
    res
}

/// JDK 和框架的类，不当作请求对象展开。按包名认；Spring 官方示例的包名也以框架的开头。
pub(super) fn is_library(binary_name: &str) -> bool {
    !binary_name.starts_with("org/springframework/samples/")
        && [
            "java/",
            "javax/",
            "jakarta/",
            "org/springframework/",
            "com/fasterxml/",
            "tools/jackson/",
            "reactor/",
        ]
        .iter()
        .any(|package| binary_name.starts_with(package))
}

/// 第 `at` 层声明的属性，`json` 是还没有改名的隐含名字。访问器在子类里也可以。
fn level_properties(cx: &Context<'_>, levels: &[Level], at: usize, open: bool) -> Vec<Property> {
    let Level { class, data, subst } = &levels[at];
    let scope = hir::TypeScope::class(cx.db, *class);
    let lower = |ty: &hir::TypeRef| hir::lower_type_ref(cx.db, &scope, ty).subst(subst);
    let methods: Vec<(&Level, &MethodData)> = levels[at..]
        .iter()
        .flat_map(|level| level.data.methods.iter().map(move |m| (level, m)))
        .filter(|(_, m)| !m.is_constructor && !m.flags.is_static())
        .collect();
    let method = |names: &[String], arity: usize| {
        methods.iter().rev().find(|(_, m)| {
            m.params.len() == arity
                && names.iter().any(|name| m.name == name.as_str())
                && m.flags.visibility() != Visibility::Private
        })
    };
    let member = |class: ClassId, decl: Option<u32>| -> Vec<Annotation> {
        let Some((file, node)) = decl.and_then(|decl| cx.decl(class, decl)) else {
            return Vec::new();
        };
        // 字段的注解在整个声明上；Lombok 合成的访问器没有自己的声明
        match node.kind() {
            SyntaxKind::VARIABLE_DECLARATOR => node
                .parent()
                .map(|field| cx.annotations(file, &field))
                .unwrap_or_default(),
            _ => cx.annotations(file, &node),
        }
    };
    // 构造器的形参：名字、类型、注解
    let constructors: Vec<Vec<(String, Ty, Vec<Annotation>)>> = data
        .constructors()
        .filter(|(_, m)| m.flags.visibility() != Visibility::Private)
        .map(|(_, m)| {
            let list = m
                .decl
                .and_then(|decl| cx.decl(*class, decl))
                .and_then(|(file, node)| {
                    let list = syntax::ast::ConstructorDecl::cast(node)?.param_list()?;
                    Some((file, list.params().collect::<Vec<_>>()))
                });
            m.params
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let annotations = list
                        .as_ref()
                        .and_then(|(file, list)| Some(cx.annotations(*file, list.get(i)?.syntax())))
                        .unwrap_or_default();
                    Some((p.name.as_ref()?.to_string(), lower(&p.ty), annotations))
                })
                .collect()
        })
        .collect();

    let mut res = Vec::new();
    let mut setters_used = Vec::new();
    for field in &data.fields {
        if field.flags.is_static()
            || field.flags.contains(Modifiers::TRANSIENT)
            || field.is_enum_constant()
        {
            continue;
        }
        let name = field.name.to_string();
        let record = data.kind == ClassKind::Record;
        let mut annotations = member(*class, field.decl);
        let setter = method(&accessors("set", field), 1);
        let getter = method(&accessors("get", field), 0)
            .filter(|(_, m)| m.flags.visibility() == Visibility::Public || data.is_interface());
        let argument = constructors
            .iter()
            .flatten()
            .find(|(param, _, _)| *param == name);
        // 没有可见的 setter 时 Jackson 直接写字段，前提是有同名的 getter 或注解让它可见
        let implicit = match (&setter, record) {
            (Some((_, m)), false) => property_name(&m.name),
            _ => name.clone(),
        };
        for (level, m) in [setter, getter].into_iter().flatten() {
            setters_used.push(m.name.clone());
            annotations.extend(member(level.class, m.decl));
        }
        annotations.extend(argument.into_iter().flat_map(|(_, _, a)| a.iter().cloned()));
        let explicit = find(&annotations, &["JsonProperty"]).is_some();
        let same_getter = getter.is_some_and(|(_, m)| property_name(&m.name) == name);
        let writable = record
            || open
            || explicit
            || setter.is_some()
            || same_getter
            || argument.is_some()
            || field.flags.visibility() == Visibility::Public;
        if writable {
            res.push(Property {
                ignored: is_ignored(&annotations),
                bindable: record || setter.is_some() || argument.is_some(),
                ty: lower(&field.ty),
                json: implicit,
                name,
                annotations,
            });
        }
    }
    // `@JsonCreator` 里改了名、对不上字段的形参
    for (name, ty, annotations) in constructors.into_iter().flatten() {
        let known = res.iter().any(|p: &Property| p.name == name);
        if !known && find(&annotations, &["JsonProperty"]).is_some() {
            res.push(Property {
                ignored: is_ignored(&annotations),
                bindable: true,
                json: name.clone(),
                name,
                ty,
                annotations,
            });
        }
    }
    // 没有同名字段的 setter；接口只有 getter 可看
    let (prefixes, arity): (&[&str], usize) = if data.is_interface() {
        (&["get", "is"], 0)
    } else {
        (&["set"], 1)
    };
    for m in data.methods.iter().filter(|m| {
        !m.is_constructor
            && !m.flags.is_static()
            && m.params.len() == arity
            && (m.flags.visibility() == Visibility::Public || data.is_interface())
    }) {
        let is_accessor = prefixes.iter().any(|prefix| {
            m.name
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with(|c: char| !c.is_lowercase()))
        });
        if !is_accessor || setters_used.contains(&m.name) || data.kind == ClassKind::Record {
            continue;
        }
        let annotations = member(*class, m.decl);
        let name = property_name(&m.name);
        res.push(Property {
            ignored: is_ignored(&annotations),
            bindable: arity == 1,
            ty: lower(m.params.first().map_or(&m.ret, |p| &p.ty)),
            json: name.clone(),
            name,
            annotations,
        });
    }
    res
}

fn is_ignored(annotations: &[Annotation]) -> bool {
    let property = find(annotations, &["JsonProperty"]);
    let access = property.and_then(|a| raw(a, "access")).unwrap_or_default();
    // getter 上 `@JsonIgnore`、setter 上 `@JsonProperty`：只写
    let ignore = find(annotations, &["JsonIgnore"])
        .is_some_and(|a| raw(a, "value").as_deref() != Some("false"));
    access.ends_with("READ_ONLY")
        || (ignore && property.is_none())
        || find(annotations, &["JsonBackReference"]).is_some()
}

/// 字段的访问器可能的名字；`boolean isActive` 的是 `setActive` / `isActive`。
fn accessors(prefix: &str, field: &FieldData) -> Vec<String> {
    let capitalize = |name: &str| {
        let mut chars = name.chars();
        chars.next().map_or(String::new(), |first| {
            first.to_uppercase().chain(chars).collect()
        })
    };
    let name = capitalize(&field.name);
    let mut res = vec![format!("{prefix}{name}")];
    if prefix == "get" {
        res.push(format!("is{name}"));
    }
    if let Some(rest) = field.name.strip_prefix("is") {
        if rest.starts_with(|c: char| c.is_uppercase()) {
            res.push(if prefix == "get" {
                field.name.to_string()
            } else {
                format!("{prefix}{rest}")
            });
        }
    }
    res
}

/// 访问器对应的 Jackson 属性名：去掉前缀，开头连续的大写字母都变小写（`setURL` → `url`）。
fn property_name(accessor: &str) -> String {
    let rest = ["set", "get", "is"]
        .iter()
        .find_map(|prefix| accessor.strip_prefix(prefix))
        .unwrap_or(accessor);
    let upper = rest.chars().take_while(|c| c.is_uppercase()).count();
    rest.chars()
        .enumerate()
        .flat_map(|(i, c)| {
            let lower = (i < upper).then(|| c.to_lowercase());
            let same = (i >= upper).then_some(c);
            lower.into_iter().flatten().chain(same)
        })
        .collect()
}

/// 按命名策略改名。策略是类名（`PropertyNamingStrategies.SnakeCaseStrategy.class`）或配置里的
/// 常量名（`SNAKE_CASE`）。
fn rename(name: &str, strategy: &str) -> String {
    let strategy: String = strategy
        .rsplit_once("Strategies")
        .map_or(strategy, |(_, rest)| rest)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase();
    let separated = |separator: char| {
        let mut out = String::new();
        let mut previous_upper = true;
        for c in name.chars() {
            if c.is_uppercase() && !previous_upper && !out.ends_with(separator) {
                out.push(separator);
            }
            previous_upper = c.is_uppercase();
            out.extend(c.to_lowercase());
        }
        out
    };
    if strategy.contains("uppersnake") {
        separated('_').to_uppercase()
    } else if strategy.contains("snake") {
        separated('_')
    } else if strategy.contains("kebab") {
        separated('-')
    } else if strategy.contains("lowerdot") {
        separated('.')
    } else if strategy.contains("uppercamel") {
        let mut chars = name.chars();
        chars.next().map_or(String::new(), |first| {
            first.to_uppercase().chain(chars).collect()
        })
    } else if strategy.contains("lowercase") {
        name.to_lowercase()
    } else {
        name.to_owned()
    }
}
