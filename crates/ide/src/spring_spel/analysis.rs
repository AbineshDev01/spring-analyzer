use std::{cell::Cell, collections::BTreeMap, ops::Range};

use base_db::{Db, SourceFile};
use hir::{Definition, Modifiers, PrimitiveType, Ty};

use super::{
    beans,
    context::resolve_type,
    parser::{ExprId, Kind, Parsed},
    property_name, public_member,
    types::{accepts_arguments, indexed_type},
};

#[derive(Clone)]
pub(super) struct Symbol {
    pub ty: Ty,
    pub definition: Option<Definition>,
}

impl Symbol {
    fn new(ty: Ty, definition: Option<Definition>) -> Self {
        Self { ty, definition }
    }
}

pub(super) struct Analysis<'a> {
    pub db: &'a dyn Db,
    pub file: SourceFile,
    pub parsed: &'a Parsed<'a>,
    pub variables: BTreeMap<String, Ty>,
    pub root: Option<Ty>,
    pub budget: Cell<usize>,
}

impl Analysis<'_> {
    pub fn resolve(&self, id: ExprId) -> Vec<Symbol> {
        self.symbols(id, 0)
    }

    fn symbols(&self, id: ExprId, depth: usize) -> Vec<Symbol> {
        let remaining = self.budget.get();
        if depth >= 64 || remaining == 0 {
            return Vec::new();
        }
        self.budget.set(remaining - 1);
        let node = &self.parsed.nodes[id];
        let resolve = |id| self.symbols(id, depth + 1);
        let typed = |ty| vec![Symbol::new(ty, None)];
        let child = |index: usize| node.children.get(index).copied();
        match node.kind {
            Kind::Literal => typed(literal_type(self.db, node.name)),
            Kind::Bean => {
                let name = unquote(node.name);
                beans::visible_bean_refs(self.db, self.file, &name)
                    .into_iter()
                    .map(|(ty, def)| Symbol::new(ty, Some(def)))
                    .collect()
            }
            Kind::Variable if node.name == "this" => {
                let scope = self.element_scope(&node.range, depth + 1);
                if scope.is_empty() {
                    self.variable("#this")
                } else {
                    scope
                }
            }
            Kind::Variable => self.variable(&format!("#{}", node.name)),
            Kind::Type | Kind::Constructor | Kind::Array => {
                let name = node
                    .name
                    .split(|ch: char| ch == '.' || ch.is_whitespace())
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(".");
                let Some(mut ty) =
                    resolve_type(self.db, self.file, &name).or_else(|| primitive(&name))
                else {
                    return vec![];
                };
                let definition = ty.as_class().map(Definition::Class);
                if node.kind == Kind::Array {
                    let dimensions = node.dimensions.max(1);
                    for _ in 0..dimensions {
                        ty = Ty::Array(ty.into());
                    }
                }
                vec![Symbol::new(ty, definition)]
            }
            Kind::Name | Kind::Member | Kind::Call => {
                if node.kind == Kind::Name {
                    let variable = self.variable(node.name);
                    if !variable.is_empty() {
                        return variable;
                    }
                }
                let receiver = node.receiver;
                let receivers =
                    receiver.map_or_else(|| self.element_scope(&node.range, depth + 1), resolve);
                let access = receiver.is_some_and(|id| self.parsed.nodes[id].kind == Kind::Type);
                let args = (node.kind == Kind::Call).then(|| {
                    node.children
                        .iter()
                        .skip(usize::from(receiver.is_some()))
                        .map(|arg| {
                            let symbols = resolve(*arg);
                            match symbols.as_slice() {
                                [symbol] => symbol.ty.clone(),
                                _ => Ty::Unknown,
                            }
                        })
                        .collect::<Vec<_>>()
                });
                receivers
                    .into_iter()
                    .flat_map(|symbol| self.member(&symbol.ty, node.name, args.as_deref(), access))
                    .collect()
            }
            Kind::Group => child(0).map_or_else(Vec::new, resolve),
            Kind::Index => {
                let Some(receiver) = node.receiver else {
                    return vec![];
                };
                resolve(receiver)
                    .into_iter()
                    .filter_map(|symbol| indexed_type(self.db, &symbol.ty))
                    .map(|ty| Symbol::new(ty, None))
                    .collect()
            }
            Kind::Select => {
                let receivers = child(0).map_or_else(Vec::new, resolve);
                receivers
                    .into_iter()
                    .filter_map(|symbol| {
                        if node.name == "?[" || map_type(self.db, &symbol.ty).is_some() {
                            Some(symbol.ty)
                        } else {
                            indexed_type(self.db, &symbol.ty)
                        }
                    })
                    .map(|ty| Symbol::new(ty, None))
                    .collect()
            }
            Kind::Project => {
                let element = child(1).map_or(Ty::Unknown, |id| {
                    common_type(self.db, resolve(id).into_iter().map(|sym| sym.ty))
                });
                if child(0)
                    .is_some_and(|id| resolve(id).iter().any(|sym| matches!(sym.ty, Ty::Array(_))))
                {
                    typed(Ty::Array(element.into()))
                } else {
                    typed(generic(self.db, "java/util/List", vec![element]))
                }
            }
            Kind::List => {
                let element = common_type(
                    self.db,
                    node.children
                        .iter()
                        .flat_map(|id| resolve(*id))
                        .map(|sym| sym.ty),
                );
                typed(generic(self.db, "java/util/List", vec![element]))
            }
            Kind::Map => {
                let item = |index| {
                    common_type(
                        self.db,
                        node.children
                            .iter()
                            .filter_map(|id| self.parsed.nodes[*id].children.get(index))
                            .flat_map(|id| resolve(*id))
                            .map(|sym| sym.ty),
                    )
                };
                typed(generic(self.db, "java/util/Map", vec![item(0), item(1)]))
            }
            Kind::Operator => {
                let types = |index| child(index).map_or_else(Vec::new, resolve);
                let left = types(0);
                let right = types(1);
                match node.name.to_ascii_lowercase().as_str() {
                    "!" | "not" | "and" | "or" | "&&" | "||" | "eq" | "ne" | "lt" | "gt" | "ge"
                    | "le" | "==" | "!=" | "<" | ">" | ">=" | "<=" | "instanceof" | "matches"
                    | "between" => typed(Ty::BOOLEAN),
                    "?" => join(right, types(2)),
                    "?:" => join(left, right),
                    "=" => right,
                    "+" if left
                        .iter()
                        .chain(&right)
                        .any(|sym| is_string(self.db, &sym.ty)) =>
                    {
                        typed(Ty::well_known(self.db, "java/lang/String"))
                    }
                    _ => typed(common_type(
                        self.db,
                        left.into_iter().chain(right).map(|sym| sym.ty),
                    )),
                }
            }
            _ => vec![],
        }
    }

    pub fn element_scope(&self, range: &Range<usize>, depth: usize) -> Vec<Symbol> {
        let scope = self
            .parsed
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, Kind::Select | Kind::Project))
            .filter_map(|node| {
                let [receiver, body] = node.children.as_slice() else {
                    return None;
                };
                let body = &self.parsed.nodes[*body].range;
                (body.start <= range.start && range.end <= body.end)
                    .then_some((*receiver, body.len()))
            })
            .min_by_key(|(_, len)| *len);
        let Some((receiver, _)) = scope else {
            return self
                .root
                .iter()
                .map(|ty| Symbol::new(ty.clone(), None))
                .collect();
        };
        self.symbols(receiver, depth + 1)
            .into_iter()
            .filter_map(|sym| {
                let ty = map_type(self.db, &sym.ty)
                    .map(|args| generic(self.db, "java/util/Map$Entry", args))
                    .or_else(|| indexed_type(self.db, &sym.ty))?;
                Some(Symbol::new(ty, None))
            })
            .collect()
    }

    fn variable(&self, name: &str) -> Vec<Symbol> {
        self.variables
            .get(name)
            .map(|ty| Symbol::new(ty.clone(), None))
            .into_iter()
            .collect()
    }

    fn member(&self, ty: &Ty, name: &str, args: Option<&[Ty]>, static_access: bool) -> Vec<Symbol> {
        let db = self.db;
        if name == "length" && args.is_none() && matches!(ty, Ty::Array(_)) {
            return vec![Symbol::new(Ty::INT, None)];
        }
        let candidates = if args.is_some() {
            hir::lookup_methods(db, ty, name)
        } else {
            hir::all_methods(db, ty)
        };
        let mut methods = Vec::new();
        for method in candidates {
            let Some(data) = hir::method_data(db, method.id)
                .filter(|data| public_member(data.flags, static_access))
            else {
                continue;
            };
            let ret = method.ret_ty(db);
            if let Some(args) = args {
                let params = method.param_tys(db);
                let varargs = data.flags.contains(Modifiers::VARARGS);
                if accepts_arguments(db, &params, args, varargs) {
                    let conversions = args
                        .iter()
                        .zip(&params)
                        .filter(|(arg, param)| *arg != *param)
                        .count();
                    methods.push((
                        (conversions, varargs),
                        Symbol::new(ret, Some(Definition::Method(method.id))),
                    ));
                }
            } else if !static_access
                && data.params.is_empty()
                && property_name(&data.name, &ret).as_deref() == Some(name)
            {
                methods.push((
                    (0, false),
                    Symbol::new(ret, Some(Definition::Method(method.id))),
                ));
            }
        }
        if let Some(best) = methods.iter().map(|(rank, _)| *rank).min() {
            return methods
                .into_iter()
                .filter_map(|(rank, sym)| (rank == best).then_some(sym))
                .collect();
        }
        if args.is_none() {
            if let Some(field) = hir::all_fields(db, ty).into_iter().find(|field| {
                hir::field_data(db, field.id).is_some_and(|data| {
                    data.name == name && public_member(data.flags, static_access)
                })
            }) {
                return vec![Symbol::new(field.ty, Some(Definition::Field(field.id)))];
            }
        }
        vec![]
    }
}

fn join(mut left: Vec<Symbol>, right: Vec<Symbol>) -> Vec<Symbol> {
    for symbol in right {
        if !left.iter().any(|existing| existing.ty == symbol.ty) {
            left.push(symbol);
        }
    }
    left
}

fn map_type(db: &dyn Db, ty: &Ty) -> Option<Vec<Ty>> {
    hir::all_super_tys(db, ty)
        .into_iter()
        .find_map(|ty| match ty {
            Ty::Class(class, args) if class.binary_name(db) == "java/util/Map" => {
                Some(args.to_vec())
            }
            _ => None,
        })
}

fn generic(db: &dyn Db, name: &str, args: Vec<Ty>) -> Ty {
    Ty::well_known(db, name)
        .as_class()
        .map_or(Ty::Unknown, |class| Ty::class_with_args(class, args))
}

fn common_type(db: &dyn Db, mut types: impl Iterator<Item = Ty>) -> Ty {
    let Some(first) = types.next() else {
        return Ty::object(db);
    };
    if types.all(|ty| ty == first) {
        first
    } else {
        Ty::object(db)
    }
}

fn is_string(db: &dyn Db, ty: &Ty) -> bool {
    ty.as_class()
        .is_some_and(|id| id.binary_name(db) == "java/lang/String")
}

fn unquote(name: &str) -> String {
    for quote in ['\'', '"'] {
        if let Some(inner) = name
            .strip_prefix(quote)
            .and_then(|name| name.strip_suffix(quote))
        {
            return inner.replace(&format!("{quote}{quote}"), &quote.to_string());
        }
    }
    name.to_owned()
}

fn literal_type(db: &dyn Db, name: &str) -> Ty {
    if name.starts_with(['\'', '"']) {
        return Ty::well_known(db, "java/lang/String");
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("0x") {
        return if lower.ends_with('l') {
            Ty::Primitive(PrimitiveType::Long)
        } else {
            Ty::INT
        };
    }
    match lower.as_str() {
        "true" | "false" => Ty::BOOLEAN,
        "null" => Ty::Null,
        _ if lower.ends_with('l') => Ty::Primitive(PrimitiveType::Long),
        _ if lower.ends_with('f') => Ty::Primitive(PrimitiveType::Float),
        _ if lower.contains(['.', 'e', 'd']) => Ty::Primitive(PrimitiveType::Double),
        _ => Ty::INT,
    }
}

fn primitive(name: &str) -> Option<Ty> {
    Some(Ty::Primitive(match name {
        "boolean" => PrimitiveType::Boolean,
        "byte" => PrimitiveType::Byte,
        "short" => PrimitiveType::Short,
        "char" => PrimitiveType::Char,
        "int" => PrimitiveType::Int,
        "long" => PrimitiveType::Long,
        "float" => PrimitiveType::Float,
        "double" => PrimitiveType::Double,
        _ => return None,
    }))
}
