//! 类型 → 示例值。结果是确定的：日期、UUID 都是固定的。

use hir::{ClassId, ClassKind, PrimitiveType, Ty};
use serde_json::{json, Map, Value};
use syntax::ast::{self, AstNode};

use super::{
    find,
    properties::{is_library, properties},
    Annotation, Context,
};

/// 值写成什么：JSON 按 Jackson 的规则，参数按 Spring 的类型转换。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Format {
    Json,
    Text,
}

pub(super) fn binary_name(cx: &Context<'_>, ty: &Ty) -> String {
    ty.as_class()
        .map(|class| class.binary_name(cx.db).to_string())
        .unwrap_or_default()
}

/// `ty` 是 `binary` 或它的子类型。
pub(super) fn extends(cx: &Context<'_>, ty: &Ty, binary: &str) -> bool {
    binary_name(cx, ty) == binary || super_args(cx, ty, binary).is_some()
}

/// `ty` 看作父类型 `binary` 时的类型实参。
fn super_args(cx: &Context<'_>, ty: &Ty, binary: &str) -> Option<Vec<Ty>> {
    ty.as_class()?;
    let target = hir::lookup_class(cx.db, binary)?;
    let found = hir::find_super(cx.db, ty, target)?;
    let args = found.type_args().iter();
    Some(args.map(|arg| arg.upper_bound(cx.db)).collect())
}

/// 数组、集合、`Flux` 的元素类型；原始类型的集合是 `Unknown`。
pub(super) fn element(cx: &Context<'_>, ty: &Ty) -> Option<Ty> {
    if let Ty::Array(element) = ty {
        // `byte[]` 是一个值
        let bytes = **element == Ty::Primitive(PrimitiveType::Byte);
        return (!bytes).then(|| (**element).clone());
    }
    [
        "java/util/Collection",
        "java/lang/Iterable",
        "java/util/stream/Stream",
        "reactor/core/publisher/Flux",
    ]
    .iter()
    .find_map(|binary| super_args(cx, ty, binary))
    // `Path`、`JsonNode` 也是 Iterable
    .filter(|_| scalar(&binary_name(cx, ty), "2025").is_none())
    .filter(|_| !binary_name(cx, ty).contains("/databind/"))
    .map(|args| args.first().cloned().unwrap_or(Ty::Unknown))
}

/// Spring 当作一个值转换的类型。
pub(super) fn is_scalar(cx: &Context<'_>, ty: &Ty) -> bool {
    match ty {
        Ty::Primitive(_) => true,
        Ty::Array(element) => **element == Ty::Primitive(PrimitiveType::Byte),
        Ty::Class(class, _) => {
            ty.unboxed(cx.db).is_some()
                || scalar(&class.binary_name(cx.db), "2025").is_some()
                || hir::class_data(cx.db, *class).is_some_and(|data| data.kind == ClassKind::Enum)
        }
        _ => false,
    }
}

/// 按名字认识的值类型。
fn scalar(binary: &str, year: &str) -> Option<Value> {
    let date = format!("{year}-01-15");
    Some(match binary {
        "java/lang/String" | "java/lang/CharSequence" => json!("string"),
        "java/math/BigDecimal" | "java/lang/Number" => json!(1.5),
        "java/math/BigInteger"
        | "java/util/concurrent/atomic/AtomicInteger"
        | "java/util/concurrent/atomic/AtomicLong"
        | "java/util/OptionalInt"
        | "java/util/OptionalLong" => json!(1),
        "java/util/OptionalDouble" => json!(1.5),
        "java/util/UUID" => json!("123e4567-e89b-12d3-a456-426614174000"),
        "java/time/LocalDate" | "java/sql/Date" => json!(date),
        "java/time/LocalDateTime" => json!(format!("{date}T10:30:00")),
        "java/time/Instant"
        | "java/time/OffsetDateTime"
        | "java/time/ZonedDateTime"
        | "java/util/Date"
        | "java/util/Calendar"
        | "java/sql/Timestamp" => json!(format!("{date}T10:30:00Z")),
        "java/time/LocalTime" | "java/sql/Time" => json!("10:30:00"),
        "java/time/OffsetTime" => json!("10:30:00Z"),
        "java/time/YearMonth" => json!(format!("{year}-01")),
        "java/time/Year" => json!(year.parse::<i32>().unwrap_or(2025)),
        "java/time/MonthDay" => json!("--01-15"),
        "java/time/Duration" => json!("PT1H"),
        "java/time/Period" => json!("P1D"),
        "java/time/ZoneId" | "java/util/TimeZone" => json!("UTC"),
        "java/time/ZoneOffset" => json!("Z"),
        "java/util/Locale" => json!("en"),
        "java/util/Currency" => json!("USD"),
        "java/net/URI" | "java/net/URL" => json!("https://example.com"),
        "java/net/InetAddress" => json!("127.0.0.1"),
        "java/nio/charset/Charset" => json!("UTF-8"),
        "java/nio/file/Path" | "java/io/File" => json!("file.txt"),
        "java/lang/Class" => json!("java.lang.String"),
        _ => return None,
    })
}

pub(super) struct Examples<'a> {
    cx: &'a Context<'a>,
    format: Format,
    /// 正在展开的类型：再遇到就是递归
    parents: Vec<Ty>,
    /// 还能展开几个对象。互相引用的实体图不设上限会按路径数爆炸
    budget: usize,
}

impl<'a> Examples<'a> {
    pub(super) fn new(cx: &'a Context<'a>, format: Format) -> Examples<'a> {
        Examples {
            cx,
            format,
            parents: Vec::new(),
            budget: 100,
        }
    }

    pub(super) fn value(&mut self, ty: &Ty, annotations: &[Annotation]) -> Value {
        const MAX_DEPTH: usize = 12;
        let db = self.cx.db;
        if let Some(primitive) = ty.unboxed(db) {
            return match primitive {
                PrimitiveType::Boolean => json!(true),
                PrimitiveType::Char => json!("a"),
                PrimitiveType::Float | PrimitiveType::Double => self.number(annotations, 1.5),
                _ => self.number(annotations, 1.0),
            };
        }
        if let Some(element) = element(self.cx, ty) {
            let value = self.value(&element, &[]);
            return if value.is_null() {
                json!([])
            } else {
                json!([value])
            };
        }
        let class = match ty {
            Ty::Array(_) => return json!("c3RyaW5n"),
            Ty::Class(class, _) => *class,
            Ty::TypeParam(param) => {
                // 没有代换掉的类型参数取上界；`T extends Comparable<T>` 不会再往下展开
                let bounds = hir::type_param_bounds(db, *param);
                return match bounds.first() {
                    Some(bound) if !self.parents.contains(ty) => {
                        self.nested(ty, |this| this.value(bound, annotations))
                    }
                    _ => json!({}),
                };
            }
            Ty::Intersection(parts) => {
                return parts
                    .first()
                    .map_or(json!({}), |part| self.value(part, annotations))
            }
            Ty::Wildcard(_) => return self.value(&ty.upper_bound(db), annotations),
            _ => return json!({}),
        };
        let binary = class.binary_name(db);
        let future = find(annotations, &["Future", "FutureOrPresent"]).is_some();
        let year = if future { "2099" } else { "2025" };
        if let Some(value) = scalar(&binary, year) {
            return match binary.as_str() {
                "java/lang/String" | "java/lang/CharSequence" => self.text(annotations),
                "java/math/BigDecimal" => self.number(annotations, 1.5),
                "java/math/BigInteger" => self.number(annotations, 1.0),
                _ if binary.starts_with("java/time/")
                    || binary.starts_with("java/sql/")
                    || matches!(binary.as_str(), "java/util/Date" | "java/util/Calendar") =>
                {
                    self.pattern(annotations, year).unwrap_or(value)
                }
                _ => value,
            };
        }
        if binary == "java/util/Optional" || binary.ends_with("/JsonNullable") {
            let arg = ty.type_args().first().map(|arg| arg.upper_bound(db));
            return arg.map_or(Value::Null, |arg| self.value(&arg, annotations));
        }
        if let Some(args) = super_args(self.cx, ty, "java/util/Map") {
            let [key, value] = args.as_slice() else {
                return json!({});
            };
            // 键是对象或没有写出类型时就叫 `key`
            let key = match self.value(key, &[]) {
                Value::String(text) if text != "string" => text,
                value @ (Value::Number(_) | Value::Bool(_)) => value.to_string(),
                _ => "key".to_owned(),
            };
            let value = self.value(value, &[]);
            return if value.is_null() {
                json!({})
            } else {
                Value::Object(Map::from_iter([(key, value)]))
            };
        }
        if hir::class_data(db, class).is_some_and(|data| data.kind == ClassKind::Enum) {
            return self.first_constant(class);
        }
        if is_library(&binary) {
            return if binary.ends_with("/ArrayNode") {
                json!([])
            } else {
                json!({})
            };
        }
        if self.parents.contains(ty) || self.parents.len() >= MAX_DEPTH || self.budget == 0 {
            return Value::Null;
        }
        self.budget -= 1;
        self.nested(ty, |this| {
            let mut object = Map::new();
            for property in properties(this.cx, ty) {
                if !property.ignored {
                    let value = this.value(&property.ty, &property.annotations);
                    object.insert(property.json, value);
                }
            }
            Value::Object(object)
        })
    }

    fn nested(&mut self, ty: &Ty, f: impl FnOnce(&mut Self) -> Value) -> Value {
        self.parents.push(ty.clone());
        let value = f(self);
        self.parents.pop();
        value
    }

    /// 注解里这个属性的数值。
    fn limit(&self, annotations: &[Annotation], names: &[&str], key: &str) -> Option<f64> {
        let annotation = find(annotations, names)?;
        self.cx.strings(annotation, &[key]).first()?.parse().ok()
    }

    fn number(&self, annotations: &[Annotation], start: f64) -> Value {
        let mut value = start;
        if find(annotations, &["Negative"]).is_some() {
            value = -1.0;
        } else if find(annotations, &["NegativeOrZero"]).is_some() {
            value = 0.0;
        }
        let limits = [
            self.limit(annotations, &["Min", "DecimalMin"], "value"),
            self.limit(annotations, &["Range"], "min"),
        ];
        value = limits.into_iter().flatten().fold(value, f64::max);
        let limits = [
            self.limit(annotations, &["Max", "DecimalMax"], "value"),
            self.limit(annotations, &["Range"], "max"),
        ];
        value = limits.into_iter().flatten().fold(value, f64::min);
        if start.fract() == 0.0 {
            json!(value as i64)
        } else {
            json!(value)
        }
    }

    fn text(&self, annotations: &[Annotation]) -> Value {
        if find(annotations, &["Email"]).is_some() {
            return json!("user@example.com");
        }
        if find(annotations, &["URL"]).is_some() {
            return json!("https://example.com");
        }
        if find(annotations, &["UUID"]).is_some() {
            return json!("123e4567-e89b-12d3-a456-426614174000");
        }
        const MAX_LENGTH: usize = 1000;
        let sizes = ["Size", "Length"];
        let length = |key| {
            self.limit(annotations, &sizes, key)
                .map(|v| (v.max(0.0) as usize).min(MAX_LENGTH))
        };
        let count = "string"
            .len()
            .max(length("min").unwrap_or(0))
            .min(length("max").unwrap_or(MAX_LENGTH));
        json!("string".chars().cycle().take(count).collect::<String>())
    }

    /// `@JsonFormat(pattern = …)` / `@DateTimeFormat(pattern = …)` 写出的日期；没有或含不认识的
    /// 字母时为空。
    fn pattern(&self, annotations: &[Annotation], year: &str) -> Option<Value> {
        let name = match self.format {
            Format::Json => "JsonFormat",
            Format::Text => "DateTimeFormat",
        };
        let pattern = self.cx.string(find(annotations, &[name])?, &["pattern"])?;
        format_date(&pattern, year).map(Value::String)
    }

    /// 枚举的第一个常量。JSON 里认 `@JsonProperty`，以及 `@JsonValue` 加上唯一的字面量实参。
    fn first_constant(&self, class: ClassId) -> Value {
        let Some(data) = hir::class_data(self.cx.db, class) else {
            return Value::Null;
        };
        let Some(constant) = data.fields.iter().find(|f| f.is_enum_constant()) else {
            return Value::Null;
        };
        let name = json!(constant.name.as_str());
        let declared = constant
            .decl
            .filter(|_| self.format == Format::Json)
            .and_then(|decl| self.cx.decl(class, decl));
        let Some((file, node)) = declared else {
            return name;
        };
        let Some(node) = ast::EnumConstant::cast(node) else {
            return name;
        };
        let renamed = node
            .annotations()
            .chain(
                node.syntax()
                    .children()
                    .filter_map(ast::ModifierList::cast)
                    .flat_map(|m| m.annotations()),
            )
            .filter(|a| {
                let segments = a.name().map(|name| name.segments()).unwrap_or_default();
                segments.last().is_some_and(|name| name == "JsonProperty")
            })
            .find_map(|a| {
                self.cx
                    .source(file)
                    .strings(&a, &["value"])
                    .into_iter()
                    .next()
            });
        if let Some(renamed) = renamed {
            return json!(renamed);
        }
        let by_value = self.cx.class_decl(class).is_some_and(|(_, node)| {
            node.descendants()
                .filter_map(ast::Annotation::cast)
                .filter_map(|a| a.name())
                .any(|name| name.segments().last().is_some_and(|n| n == "JsonValue"))
        });
        let mut args = node.arg_list().into_iter().flat_map(|list| list.args());
        match (by_value, args.next(), args.next()) {
            (true, Some(arg), None) => match self.cx.source(file).constant(&arg) {
                Some(text) => text.parse::<i64>().map_or(json!(text), |n| json!(n)),
                None => name,
            },
            _ => name,
        }
    }
}

/// `2025-01-15 10:30:00 UTC`（或另一年）按 `DateTimeFormatter` 的模式写出来。
fn format_date(pattern: &str, year: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        if c == '\'' {
            let (quoted, after) = rest[1..].split_once('\'')?;
            out.push_str(if quoted.is_empty() { "'" } else { quoted });
            rest = after;
            continue;
        }
        let count = rest.chars().take_while(|other| *other == c).count();
        rest = &rest[count * c.len_utf8()..];
        let two_digits = |value: &str| match count {
            1 => value.trim_start_matches('0').to_owned(),
            _ => value.to_owned(),
        };
        out.push_str(&match (c, count) {
            ('y' | 'u', 2) => year[2..].to_owned(),
            ('y' | 'u', _) => year.to_owned(),
            ('M' | 'L', 1 | 2) => two_digits("01"),
            ('M' | 'L', 3) => "Jan".to_owned(),
            ('M' | 'L', 4) => "January".to_owned(),
            ('d', 1 | 2) => "15".to_owned(),
            ('H' | 'h' | 'k' | 'K', 1 | 2) => "10".to_owned(),
            ('m', 1 | 2) => "30".to_owned(),
            ('s', 1) => "0".to_owned(),
            ('s', 2) => "00".to_owned(),
            ('S' | 'n', _) => "0".repeat(count),
            ('a', 1) => "AM".to_owned(),
            ('X', _) => "Z".to_owned(),
            ('Z', 1..=3) => "+0000".to_owned(),
            ('x', 1) => "+00".to_owned(),
            ('x', 2) => "+0000".to_owned(),
            ('x', 3) => "+00:00".to_owned(),
            _ if c.is_ascii_alphabetic() => return None,
            _ => c.to_string().repeat(count),
        });
    }
    Some(out)
}
