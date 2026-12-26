//! 表名和列名上的悬停与跳转。

use base_db::{workspace, Db, SourceFile};
use hir::ClassId;
use syntax::{
    ast::{self, AstNode},
    TextRange, TextSize,
};

use super::{
    lex,
    live::{self, same, Column, Table},
    live_check::{literal, Mapped},
    schema::{file_entities, identifier, mapping},
    source,
    sql_refs::{self, is_word},
    Dialect,
};
use crate::{navigation::NavFile, HoverResult, NavigationTarget, RangeInfo, SymbolKind};

/// 光标指着的数据库对象。
struct Target {
    range: TextRange,
    schema: Option<String>,
    table: String,
    column: Option<String>,
    /// 在查询字符串里（跳转时也给出实体类）
    query: bool,
}

fn targets(db: &dyn Db, file: SourceFile, offset: TextSize) -> Vec<Target> {
    let root = base_db::parse(db, file).syntax_node();
    let Some(token) = root
        .token_at_offset(offset)
        .find(|token| source::content(token).is_some())
    else {
        return Vec::new();
    };
    if let Some(target) = mapping_target(db, file, &token) {
        return vec![target];
    }
    let Some(query) = source::query_at(db, file, &token, offset) else {
        return Vec::new();
    };
    if query.dialect != Dialect::Sql {
        return Vec::new();
    }
    let at = query.cursor;
    let refs = sql_refs::refs(&query.text);
    let range = |span: &std::ops::Range<usize>| {
        // 只处理落在光标所在字面量里的名字
        (span.start >= query.start && span.end <= query.end).then(|| {
            TextRange::new(
                query.piece.start() + TextSize::of(&query.text[query.start..span.start]),
                query.piece.start() + TextSize::of(&query.text[query.start..span.end]),
            )
        })
    };
    let inside = |span: &std::ops::Range<usize>| span.start <= at && at <= span.end;
    let target = |span, schema: &Option<String>, table: &str, column: Option<&str>| {
        Some(Target {
            range: range(span)?,
            schema: schema.clone(),
            table: table.to_owned(),
            column: column.map(str::to_owned),
            query: true,
        })
    };
    if let Some(table) = refs.tables.iter().find(|table| inside(&table.range)) {
        if table.cte {
            return Vec::new();
        }
        return target(&table.range, &table.schema, &table.name, None)
            .into_iter()
            .collect();
    }
    if let Some(column) = refs.columns.iter().find(|column| inside(&column.range)) {
        let qualifier = column.qualifier.to_lowercase();
        return refs
            .bindings
            .iter()
            .filter(|(name, _)| *name == qualifier)
            .filter_map(|(_, index)| *index)
            .filter_map(|index| {
                let table = &refs.tables[index];
                target(
                    &column.range,
                    &table.schema,
                    &table.name,
                    Some(&column.name),
                )
            })
            .take(1)
            .collect();
    }
    // 不带限定的列名：查询引用的表里有这一列的
    let Some(word) = lex(&query.text, Dialect::Sql)
        .into_iter()
        .find(|word| !word.hidden && word.start <= at && at <= word.end && is_word(word.word))
    else {
        return Vec::new();
    };
    let name = identifier(word.word);
    let span = word.start..word.end;
    refs.tables
        .iter()
        .filter(|table| !table.cte)
        .filter_map(|table| target(&span, &table.schema, &table.name, Some(&name)))
        .collect()
}

/// `@Table` / `@Column` / `@JoinColumn` 的 `name`。
fn mapping_target(db: &dyn Db, file: SourceFile, token: &syntax::SyntaxToken) -> Option<Target> {
    let annotation = token.parent_ancestors().find_map(ast::Annotation::cast)?;
    let (name, range) = literal(&annotation, "name")?;
    if !range.contains_inclusive(token.text_range().start() + TextSize::from(1)) {
        return None;
    }
    let owner = annotation.syntax().parent()?.parent()?;
    let is = |kind| mapping(db, file, &owner, kind).is_some_and(|found| found == annotation);
    if is("Table") {
        let entity = Mapped::of(db, file, &ast::TypeDecl::cast(owner.clone())?)?;
        return Some(Target {
            range,
            schema: entity.schema,
            table: name,
            column: None,
            query: false,
        });
    }
    if !is("Column") && !is("JoinColumn") {
        return None;
    }
    let class = owner.ancestors().skip(1).find_map(ast::TypeDecl::cast)?;
    let entity = Mapped::of(db, file, &class)?;
    let (schema, table) = match literal(&annotation, "table") {
        Some((table, _)) => (None, table),
        None => (entity.schema, entity.table),
    };
    Some(Target {
        range,
        schema,
        table,
        column: Some(name),
        query: false,
    })
}

/// 映射到 `table` 的实体类。
pub(super) fn entities_of_table(db: &dyn Db, file: SourceFile, table: &str) -> Vec<ClassId> {
    let mut result = Vec::new();
    for (_, candidate) in workspace(db).files(db).workspace_files() {
        db.unwind_if_revision_cancelled();
        for entity in file_entities(db, candidate).iter() {
            if same(&entity.table, table) && hir::is_visible_from(db, Some(file), entity.class) {
                result.push(entity.class);
            }
        }
    }
    result
}

fn qualified(table: &Table) -> String {
    match &table.schema {
        Some(schema) => format!("{schema}.{}", table.name),
        None => table.name.clone(),
    }
}

fn describe(column: &Column) -> String {
    let mut text = format!("{} {}", column.name, column.ty);
    if column.not_null {
        text.push_str(" not null");
    }
    if column.primary_key {
        text.push_str(" primary key");
    }
    text
}

pub(crate) fn hover(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<HoverResult>> {
    let targets = targets(db, file, offset);
    let live = (!targets.is_empty()).then(|| live::live(db)).flatten()?;
    targets.into_iter().find_map(|target| {
        let table = *live.find(target.schema.as_deref(), &target.table).first()?;
        let signature = match &target.column {
            None => format!(
                "table {} (\n{}\n)",
                qualified(table),
                table
                    .columns
                    .iter()
                    .map(|column| format!("  {}", describe(column)))
                    .collect::<Vec<_>>()
                    .join(",\n")
            ),
            Some(name) => {
                let column = table.columns.iter().find(|own| same(name, &own.name))?;
                format!("column {}.{}", qualified(table), describe(column))
            }
        };
        let source = &live.source;
        Some(RangeInfo {
            range: target.range,
            info: HoverResult {
                signature,
                container: None,
                docs: Some(base_db::tr!(
                    "数据源：`{source}`",
                    "Data source: `{source}`"
                )),
            },
        })
    })
}

pub(crate) fn goto_definition(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<Vec<NavigationTarget>>> {
    let target = targets(db, file, offset)
        .into_iter()
        .find(|target| target.column.is_none())?;
    let resources = workspace(db).resources(db).clone();
    let scripts = |live: bool| {
        resources
            .iter()
            .filter(|resource| resource.name.ends_with(".sql") && live::is_live(resource) == live)
            .flat_map(|resource| {
                live::definitions(&resource.text)
                    .into_iter()
                    .filter(|(name, _)| same(&target.table, name))
                    .map(|(name, span)| {
                        let range = TextRange::new(
                            TextSize::new(span.start as u32),
                            TextSize::new(span.end as u32),
                        );
                        NavigationTarget {
                            file: NavFile::Source(resource.file_id),
                            full_range: range,
                            focus_range: range,
                            name: name.into(),
                            kind: SymbolKind::Class,
                            container: Some(resource.name.to_string()),
                            detail: None,
                            deprecated: false,
                            key: None,
                        }
                    })
            })
            .collect::<Vec<_>>()
    };
    let mut found = scripts(false);
    if found.is_empty() {
        found = scripts(true);
    }
    if target.query {
        for class in entities_of_table(db, file, &target.table) {
            found.extend(crate::navigation::to_nav(
                db,
                &hir::Definition::Class(class),
            ));
        }
    }
    (!found.is_empty()).then_some(RangeInfo {
        range: target.range,
        info: found,
    })
}
