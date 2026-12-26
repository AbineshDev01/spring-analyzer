//! 实体类的 `@Table` 映射。

use base_db::{Db, SourceFile};
use syntax::{
    ast::{self, AstNode},
    TextRange, TextSize,
};

use super::schema::mapping;

/// 一个 `@Entity` 类映射到哪张表。
pub(super) struct Mapped {
    pub schema: Option<String>,
    pub table: String,
    /// `@Table(name = "…")` 写明的名字和它的范围
    pub explicit: Option<(String, TextRange)>,
    /// 名字看不准（catalog、占位符、抽象类等）
    pub unsure: bool,
    /// 本类声明的列确实在这张表里（继承、`@SecondaryTable` 时说不准）
    pub own_columns: bool,
}

impl Mapped {
    pub fn of(db: &dyn Db, file: SourceFile, class: &ast::TypeDecl) -> Option<Mapped> {
        let node = class.syntax();
        let entity = mapping(db, file, node, "Entity")?;
        let table = mapping(db, file, node, "Table");
        let explicit = table.as_ref().and_then(|table| literal(table, "name"));
        let schema = table.as_ref().and_then(|table| literal(table, "schema"));
        let mut unsure = table.as_ref().is_some_and(|table| {
            has_argument(table, "catalog")
                || has_argument(table, "schema") && schema.is_none()
                || has_argument(table, "name") && explicit.is_none()
        });
        unsure |= explicit.as_ref().is_some_and(|(name, _)| !plain(name));
        let name = match (&explicit, literal(&entity, "name")) {
            (Some((name, _)), _) => name.clone(),
            (None, Some((name, _))) => name,
            (None, None) => class.name()?.text().to_string(),
        };
        let id = hir::Semantics::new(db).class_of_decl(file, class)?;
        unsure |= hir::class_data(db, id)
            .is_none_or(|data| data.flags.contains(hir::Modifiers::ABSTRACT));
        // 父类是实体时，默认的单表继承会把列放进父类的表
        let inherits = hir::all_super_tys(db, &hir::Ty::class(id))
            .iter()
            .skip(1)
            .any(|ty| match ty {
                hir::Ty::Class(parent, _) => hir::class_data(db, *parent).is_none_or(|data| {
                    data.annotations
                        .iter()
                        .any(|name| name.ends_with("persistence/Entity"))
                }),
                _ => true,
            });
        let secondary = ["SecondaryTable", "SecondaryTables"]
            .iter()
            .any(|kind| mapping(db, file, node, kind).is_some());
        Some(Mapped {
            schema: schema.map(|(schema, _)| schema),
            table: name,
            explicit,
            unsure,
            own_columns: !inherits && !secondary,
        })
    }
}

/// 写明的名字是不是一个普通的标识符。
pub(super) fn plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
}

pub(super) fn has_argument(annotation: &ast::Annotation, key: &str) -> bool {
    annotation
        .arg_list()
        .into_iter()
        .flat_map(|args| args.args())
        .any(|arg| arg.name_ref().is_some_and(|name| name.text() == key))
}

/// 参数是单个字符串字面量时的值（去掉引号、反引号）和内容范围。
pub(super) fn literal(annotation: &ast::Annotation, key: &str) -> Option<(String, TextRange)> {
    let value = annotation
        .arg_list()?
        .args()
        .find(|arg| arg.name_ref().is_some_and(|name| name.text() == key))?
        .value_expr()?;
    let ast::Expr::Literal(literal) = value else {
        return None;
    };
    let token = literal.token()?;
    let text = token.text().strip_prefix('"')?.strip_suffix('"')?;
    let range = TextRange::at(
        token.text_range().start() + TextSize::from(1),
        TextSize::of(text),
    );
    let name = text
        .trim_start_matches("\\\"")
        .trim_end_matches("\\\"")
        .trim_matches(['`', '[', ']']);
    Some((name.to_owned(), range))
}
