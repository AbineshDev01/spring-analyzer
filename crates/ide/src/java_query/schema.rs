use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use base_db::{workspace, Db, SourceFile};
use hir::{ClassId, Definition, Semantics, Ty};
use syntax::ast::{self, AstNode};

use super::{lex, source::annotation_name};

pub(super) type Tables = BTreeMap<String, BTreeSet<String>>;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Entity {
    pub name: String,
    pub class: ClassId,
    pub table: String,
}

pub(super) fn mapping(
    db: &dyn Db,
    file: SourceFile,
    node: &syntax::SyntaxNode,
    kind: &str,
) -> Option<ast::Annotation> {
    crate::endpoints::annotations(node)
        .into_iter()
        .find_map(|(name, annotation)| {
            if name != kind {
                return None;
            }
            let binary = annotation_name(db, file, &annotation)?;
            (binary.starts_with("jakarta/persistence/") || binary.starts_with("javax/persistence/"))
                .then_some(annotation)
        })
}

fn attribute(annotation: &ast::Annotation, key: &str) -> Option<String> {
    crate::endpoints::attribute_strings(annotation, &[key])
        .into_iter()
        .find(|name| !name.is_empty())
}

#[salsa::tracked]
pub(super) fn file_entities(db: &dyn Db, file: SourceFile) -> Arc<Vec<Entity>> {
    let root = base_db::parse(db, file).syntax_node();
    let sema = Semantics::new(db);
    Arc::new(
        root.descendants()
            .filter_map(ast::TypeDecl::cast)
            .filter_map(|decl| {
                let entity = mapping(db, file, decl.syntax(), "Entity")?;
                let default = decl.name()?.text().to_string();
                let name = attribute(&entity, "name").unwrap_or(default);
                let table = mapping(db, file, decl.syntax(), "Table")
                    .and_then(|table| attribute(&table, "name"))
                    .unwrap_or_else(|| name.clone());
                Some(Entity {
                    name,
                    class: sema.class_of_decl(file, &decl)?,
                    table,
                })
            })
            .collect(),
    )
}

pub(super) fn entities(db: &dyn Db, file: SourceFile) -> BTreeMap<String, ClassId> {
    let mut result = BTreeMap::new();
    for (_, candidate) in workspace(db).files(db).workspace_files() {
        db.unwind_if_revision_cancelled();
        for entity in file_entities(db, candidate).iter() {
            if hir::is_visible_from(db, Some(file), entity.class) {
                result.insert(entity.name.clone(), entity.class);
            }
        }
    }
    result
}

pub(super) fn dependency_entity(db: &dyn Db, file: SourceFile, name: &str) -> Option<ClassId> {
    let is_entity = |class| {
        hir::is_visible_from(db, Some(file), class)
            && hir::class_data(db, class).is_some_and(|data| {
                !data.is_source
                    && data.annotations.iter().any(|name| {
                        matches!(
                            name.as_str(),
                            "jakarta/persistence/Entity" | "javax/persistence/Entity"
                        )
                    })
            })
    };
    if name.contains('.') {
        return hir::lookup_class_from(db, Some(file), &name.replace('.', "/"))
            .filter(|&class| is_entity(class));
    }
    let mut candidates = ide_db::symbol_index::binary_class_index(db)
        .exact(db, name)
        .filter_map(|entry| match entry.def {
            Definition::Class(class) => {
                hir::lookup_class_from(db, Some(file), &class.binary_name(db))
            }
            _ => None,
        })
        .filter(|&class| is_entity(class))
        .collect::<BTreeSet<_>>();
    (candidates.len() == 1)
        .then(|| candidates.pop_first())
        .flatten()
}

fn declaration(db: &dyn Db, def: Definition) -> Option<(SourceFile, syntax::SyntaxNode)> {
    let source = def.source(db)?;
    let root = base_db::parse(db, source.file).syntax_node();
    let covered = root.covering_element(source.full_range);
    let node = match covered {
        syntax::NodeOrToken::Node(node) => node,
        syntax::NodeOrToken::Token(token) => token.parent()?,
    };
    Some((source.file, node))
}

pub(super) fn properties(db: &dyn Db, ty: &Ty) -> BTreeMap<String, Ty> {
    let mut result = BTreeMap::new();
    let fields = hir::all_fields(db, ty);
    let methods = hir::all_methods(db, ty);
    let access = access_mode(db, ty, &fields, &methods);
    for field in fields {
        if !source_mapping(db, field.id.class) {
            continue;
        }
        let Some(data) = hir::field_data(db, field.id) else {
            continue;
        };
        if data.flags.contains(hir::Modifiers::STATIC)
            || data.flags.contains(hir::Modifiers::TRANSIENT)
        {
            continue;
        }
        let source = field_declaration(db, field.id);
        if !persistent(db, source.as_ref(), Access::Field, access) {
            continue;
        }
        let target = source
            .as_ref()
            .and_then(|(file, node)| association_target(db, *file, node));
        result.insert(data.name.to_string(), target.unwrap_or(field.ty));
    }
    for method in methods {
        if !source_mapping(db, method.id.class) {
            continue;
        }
        let Some(data) = hir::method_data(db, method.id) else {
            continue;
        };
        if !data.params.is_empty()
            || data.flags.contains(hir::Modifiers::STATIC)
            || data.name == "getClass"
        {
            continue;
        }
        let Some(source) = declaration(db, Definition::Method(method.id)) else {
            continue;
        };
        if !persistent(db, Some(&source), Access::Property, access) {
            continue;
        }
        if let Some(property) = data
            .name
            .strip_prefix("get")
            .or_else(|| data.name.strip_prefix("is"))
            .filter(|name| !name.is_empty())
        {
            result
                .entry(crate::beans::decapitalize(property).to_string())
                .or_insert_with(|| {
                    association_target(db, source.0, &source.1).unwrap_or_else(|| method.ret_ty(db))
                });
        }
    }
    result
}

fn source_mapping(db: &dyn Db, class: ClassId) -> bool {
    hir::class_source_file(db, class).is_some_and(|file| in_workspace(db, file))
}

pub(super) fn in_workspace(db: &dyn Db, file: SourceFile) -> bool {
    workspace(db)
        .files(db)
        .get(file.file_id(db))
        .is_some_and(|entry| matches!(entry.kind, base_db::FileKind::Workspace { .. }))
}

fn association_target(db: &dyn Db, file: SourceFile, node: &syntax::SyntaxNode) -> Option<Ty> {
    for (kind, key) in [
        ("ManyToOne", "targetEntity"),
        ("OneToOne", "targetEntity"),
        ("OneToMany", "targetEntity"),
        ("ManyToMany", "targetEntity"),
        ("ElementCollection", "targetClass"),
    ] {
        let Some(annotation) = mapping(db, file, node, kind) else {
            continue;
        };
        let Some(value) = annotation
            .arg_list()
            .into_iter()
            .flat_map(|args| args.args())
            .find(|arg| arg.name_ref().is_some_and(|name| name.text() == key))
            .and_then(|arg| arg.value_expr())
        else {
            continue;
        };
        let sema = Semantics::new(db);
        let ty = if let ast::Expr::ClassLiteral(literal) = value {
            if let Some(ty) = literal.ty() {
                sema.resolve_type(file, &ty)
            } else {
                let segments = literal
                    .syntax()
                    .descendants_with_tokens()
                    .filter_map(|element| element.into_token())
                    .filter(|token| token.kind() == syntax::SyntaxKind::IDENT)
                    .map(|token| smol_str::SmolStr::new(token.text()))
                    .collect::<Vec<_>>();
                let scope = sema.type_scope(file, literal.syntax());
                match hir::resolve_type_path(db, &scope, &segments) {
                    Some(hir::TypeNs::Class(class)) => Ty::class(class),
                    _ => Ty::Unknown,
                }
            }
        } else {
            Ty::Unknown
        };
        return (!matches!(ty, Ty::Void)).then_some(ty);
    }
    None
}

pub(super) fn properties_complete(db: &dyn Db, ty: &Ty) -> bool {
    // Binary members lack JPA access/transient metadata, even with attached source.
    matches!(ty, Ty::Primitive(_))
        || matches!(ty, Ty::Class(..))
            && hir::all_super_tys(db, ty).iter().all(|ty| match ty {
                Ty::Class(class, _) => {
                    class.binary_name(db) == "java/lang/Object" || source_mapping(db, *class)
                }
                _ => false,
            })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Field,
    Property,
}

fn field_declaration(db: &dyn Db, field: hir::FieldId) -> Option<(SourceFile, syntax::SyntaxNode)> {
    let (file, node) = declaration(db, Definition::Field(field))?;
    Some((
        file,
        node.ancestors()
            .find_map(ast::FieldDecl::cast)?
            .syntax()
            .clone(),
    ))
}

fn explicit_access(db: &dyn Db, file: SourceFile, node: &syntax::SyntaxNode) -> Option<Access> {
    let annotation = mapping(db, file, node, "Access")?;
    let value = annotation.arg_list()?.args().next()?.value_expr()?;
    let reference = match value {
        ast::Expr::FieldAccess(field) => field.name_ref(),
        ast::Expr::NameExpr(name) => name.name_ref(),
        _ => None,
    }?;
    match reference.text().as_str() {
        "FIELD" => Some(Access::Field),
        "PROPERTY" => Some(Access::Property),
        _ => None,
    }
}

fn access_mode(
    db: &dyn Db,
    ty: &Ty,
    fields: &[hir::FieldCandidate],
    methods: &[hir::MethodCandidate],
) -> Option<Access> {
    if let Ty::Class(class, _) = ty {
        if let Some((file, node)) = declaration(db, Definition::Class(*class)) {
            if let Some(access) = explicit_access(db, file, &node) {
                return Some(access);
            }
        }
    }
    let id = |(file, node): (SourceFile, syntax::SyntaxNode)| {
        mapping(db, file, &node, "Id").is_some() || mapping(db, file, &node, "EmbeddedId").is_some()
    };
    if fields
        .iter()
        .any(|field| field_declaration(db, field.id).is_some_and(id))
    {
        Some(Access::Field)
    } else if methods
        .iter()
        .any(|method| declaration(db, Definition::Method(method.id)).is_some_and(id))
    {
        Some(Access::Property)
    } else {
        // Embeddables can inherit their access mode from the usage site.
        None
    }
}

fn persistent(
    db: &dyn Db,
    source: Option<&(SourceFile, syntax::SyntaxNode)>,
    member: Access,
    default: Option<Access>,
) -> bool {
    if let Some((file, node)) = source {
        if mapping(db, *file, node, "Transient").is_some() {
            return false;
        }
        if let Some(access) = explicit_access(db, *file, node) {
            return access == member;
        }
    }
    default.is_none_or(|access| access == member)
}

pub(super) fn association(db: &dyn Db, ty: Ty) -> Ty {
    for candidate in hir::all_super_tys(db, &ty) {
        if let Ty::Class(class, args) = candidate {
            let index = match class.binary_name(db).as_str() {
                "java/util/Collection" => 0,
                "java/util/Map" => 1,
                _ => continue,
            };
            if let Some(element) = args.get(index) {
                return element.upper_bound(db);
            }
        }
    }
    ty
}

pub(super) fn tables(db: &dyn Db, file: SourceFile) -> Tables {
    let mut result = Tables::new();
    for (_, candidate) in workspace(db).files(db).workspace_files() {
        db.unwind_if_revision_cancelled();
        for entity in file_entities(db, candidate).iter() {
            if !hir::is_visible_from(db, Some(file), entity.class) {
                continue;
            }
            let fields = result.entry(entity.table.clone()).or_default();
            for field in hir::all_fields(db, &Ty::class(entity.class)) {
                let Some(data) = hir::field_data(db, field.id) else {
                    continue;
                };
                if data.flags.contains(hir::Modifiers::STATIC)
                    || data.flags.contains(hir::Modifiers::TRANSIENT)
                {
                    continue;
                }
                let mut name = data.name.to_string();
                if let Some((file, node)) = declaration(db, Definition::Field(field.id)) {
                    if let Some(decl) = node.ancestors().find_map(ast::FieldDecl::cast) {
                        if mapping(db, file, decl.syntax(), "Transient").is_some() {
                            continue;
                        }
                        for kind in ["Column", "JoinColumn"] {
                            if let Some(column) = mapping(db, file, decl.syntax(), kind)
                                .and_then(|column| attribute(&column, "name"))
                            {
                                name = column;
                                break;
                            }
                        }
                    }
                }
                fields.insert(name);
            }
        }
    }
    let module = crate::beans::location(db, file.file_id(db)).0;
    let ws = workspace(db);
    for resource in ws.resources(db).iter() {
        let visible = module.is_none_or(|from| resource.module.is_none_or(|owner| {
            from == owner || ws.project(db).modules.get(from.0 as usize).is_some_and(|module| {
                module.dependencies.iter().any(|dependency| matches!(dependency.target,
                    base_db::DependencyTarget::Module(id) | base_db::DependencyTarget::ModuleTests(id) if id == owner))
            })
        }));
        if visible && resource.name.ends_with(".sql") {
            ddl(&resource.text, &mut result);
        }
    }
    result
}

fn ddl(text: &str, tables: &mut Tables) {
    let mut tokens = lex(text, super::Dialect::Sql);
    tokens.retain(|token| !token.hidden);
    let tokens = tokens.iter().map(|token| token.word).collect::<Vec<_>>();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        at += 1;
        let create = token.eq_ignore_ascii_case("create");
        let alter = token.eq_ignore_ascii_case("alter");
        if (!create && !alter)
            || !tokens
                .get(at)
                .is_some_and(|word| word.eq_ignore_ascii_case("table"))
        {
            continue;
        }
        at += 1;
        if tokens
            .get(at)
            .is_some_and(|word| word.eq_ignore_ascii_case("if"))
        {
            at += if create { 3 } else { 2 };
        }
        let Some(first) = tokens.get(at) else { break };
        let mut table = identifier(first);
        at += 1;
        if tokens.get(at) == Some(&".") {
            let Some(name) = tokens.get(at + 1) else {
                break;
            };
            table = identifier(name);
            at += 2;
        }
        let columns = tables.entry(table).or_default();
        if alter {
            if tokens
                .get(at)
                .is_some_and(|word| word.eq_ignore_ascii_case("add"))
            {
                at += 1;
                if tokens
                    .get(at)
                    .is_some_and(|word| word.eq_ignore_ascii_case("column"))
                {
                    at += 1;
                }
                if tokens
                    .get(at)
                    .is_some_and(|word| word.eq_ignore_ascii_case("if"))
                {
                    at += 3;
                }
                if let Some(column) = tokens.get(at).filter(|word| column_name(word)) {
                    columns.insert(identifier(column));
                }
            }
        } else if tokens.get(at) == Some(&"(") {
            at += 1;
            let mut depth = 1;
            let mut next_column = true;
            while let Some(word) = tokens.get(at) {
                at += 1;
                if next_column && column_name(word) {
                    columns.insert(identifier(word));
                }
                next_column = depth == 1 && *word == ",";
                match *word {
                    "(" => depth += 1,
                    ")" => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
        }
    }
}

pub(super) fn identifier(word: &str) -> String {
    word.trim_matches(['"', '`']).to_owned()
}

fn column_name(word: &str) -> bool {
    word.starts_with(|ch: char| ch.is_alphabetic() || matches!(ch, '_' | '"' | '`'))
        && ![
            "constraint",
            "unique",
            "foreign",
            "primary",
            "check",
            "exclude",
        ]
        .iter()
        .any(|keyword| word.eq_ignore_ascii_case(keyword))
}
