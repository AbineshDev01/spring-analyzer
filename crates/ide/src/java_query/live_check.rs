//! 对照已连接数据库结构的诊断。

use std::{
    collections::{BTreeSet, HashSet},
    ops::Range,
};

use base_db::{workspace, Db, FileKind, SourceFile, SourceRootKind};
use syntax::{
    ast::{self, AstNode},
    SyntaxNode, TextRange, TextSize,
};

use super::{
    lex,
    live::{definitions, is_live, live, same, variants, Live},
    schema::{identifier, mapping},
    sql_refs::{self, TableRef},
    Dialect,
};
use crate::{Diagnostic, DiagnosticCode, Severity};

fn system_table(table: &TableRef) -> bool {
    let name = table.name.to_lowercase();
    if table.schema.as_deref().is_some_and(|schema| {
        [
            "information_schema",
            "pg_catalog",
            "pg_toast",
            "pg_temp",
            "sys",
            "mysql",
            "performance_schema",
            "sysibm",
            "syscat",
        ]
        .iter()
        .any(|system| schema.eq_ignore_ascii_case(system))
    }) {
        return true;
    }
    let oracle = ["user_", "all_", "dba_"].iter().any(|prefix| {
        name.strip_prefix(prefix).is_some_and(|rest| {
            [
                "tables",
                "tab_columns",
                "views",
                "objects",
                "sequences",
                "indexes",
                "constraints",
                "cons_columns",
                "triggers",
                "users",
            ]
            .contains(&rest)
        })
    });
    oracle
        || ["pg_", "sqlite_", "tmp_", "temp_"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        || [
            "dual",
            "sysobjects",
            "syscolumns",
            "sysindexes",
            "systables",
            "sysdummy1",
        ]
        .contains(&name.as_str())
}

const PSEUDO_COLUMNS: &[&str] = &[
    "ctid",
    "xmin",
    "xmax",
    "cmin",
    "cmax",
    "xid",
    "tableoid",
    "oid",
    "rowid",
    "_rowid",
    "_rowid_",
    "rownum",
    "ora_rowscn",
    "nextval",
    "currval",
    "level",
];

/// 迁移脚本和本文件里建的表：可能还没执行、或是临时表。
pub(super) struct Checker {
    pub live: Live,
    /// 小写
    defined: HashSet<String>,
    scripts: Vec<std::sync::Arc<str>>,
}

impl Checker {
    /// 没有实时结构、配置了多个数据源或在测试源码里时不检查。
    pub fn new(db: &dyn Db, file: SourceFile) -> Option<Checker> {
        let test = workspace(db)
            .files(db)
            .get(file.file_id(db))
            .is_some_and(|entry| {
                matches!(
                    entry.kind,
                    FileKind::Workspace {
                        root: SourceRootKind::Test,
                        ..
                    }
                )
            });
        if test || datasource_urls(db).len() > 1 {
            return None;
        }
        let live = live(db)?;
        let scripts = workspace(db)
            .resources(db)
            .iter()
            .filter(|resource| resource.name.ends_with(".sql") && !is_live(resource))
            .map(|resource| resource.text.clone())
            .collect::<Vec<_>>();
        let mut defined = scripts
            .iter()
            .flat_map(|script| definitions(script))
            .map(|(name, _)| name.to_lowercase())
            .collect::<HashSet<_>>();
        for token in base_db::parse(db, file)
            .syntax_node()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
        {
            if let Some((text, _)) = super::source::content(&token) {
                defined.extend(
                    definitions(text)
                        .into_iter()
                        .map(|(name, _)| name.to_lowercase()),
                );
            }
        }
        Some(Checker {
            live,
            defined,
            scripts,
        })
    }

    fn known_table(&self, table: &TableRef) -> bool {
        table.cte
            || system_table(table)
            || table
                .schema
                .as_deref()
                .is_some_and(|schema| !self.live.has_schema(schema))
            || !self
                .live
                .find(table.schema.as_deref(), &table.name)
                .is_empty()
            || variants(&table.name)
                .iter()
                .any(|name| self.defined.contains(name))
    }

    /// 迁移脚本里和这张表一起出现过的词：可能是还没执行的新列。
    fn pending_column(&self, table: &str, column: &str) -> bool {
        self.scripts.iter().any(|script| {
            let tokens = lex(script, Dialect::Sql);
            tokens.split(|token| token.word == ";").any(|statement| {
                let has = |name: &str| {
                    statement
                        .iter()
                        .any(|token| !token.hidden && same(name, &identifier(token.word)))
                };
                has(table) && has(column)
            })
        })
    }

    fn missing_table(&self, name: &str) -> String {
        let source = &self.live.source;
        base_db::tr!(
            "连接的数据库 `{source}` 中没有表 `{name}`",
            "The connected database `{source}` has no table `{name}`"
        )
    }

    fn missing_column(&self, table: &str, column: &str) -> String {
        let source = &self.live.source;
        base_db::tr!(
            "连接的数据库 `{source}` 的表 `{table}` 中没有列 `{column}`",
            "Table `{table}` in the connected database `{source}` has no column `{column}`"
        )
    }

    /// 原生查询里的问题：位置是 `text` 里的字节范围。
    pub fn query(&self, text: &str) -> Vec<(Range<usize>, DiagnosticCode, String)> {
        let refs = sql_refs::refs(text);
        let mut problems = Vec::new();
        for table in refs.tables.iter().filter(|table| !self.known_table(table)) {
            problems.push((
                table.range.clone(),
                DiagnosticCode::UnknownTable,
                self.missing_table(&table.name),
            ));
        }
        for column in &refs.columns {
            let tables = self.live.sources(&refs, column);
            let Some(table) = tables.first() else {
                continue;
            };
            if PSEUDO_COLUMNS.contains(&column.name.to_lowercase().as_str())
                || tables
                    .iter()
                    .flat_map(|table| &table.columns)
                    .any(|own| same(&column.name, &own.name))
                || self.pending_column(&table.name, &column.name)
            {
                continue;
            }
            problems.push((
                column.range.clone(),
                DiagnosticCode::UnknownColumn,
                self.missing_column(&table.name, &column.name),
            ));
        }
        problems
    }

    /// `@Table` / `@Column` / `@JoinColumn` 里写明的名字。
    pub fn mappings(&self, db: &dyn Db, file: SourceFile, root: &SyntaxNode) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        // 自定义的物理命名策略可能改写写明的名字
        let renamed = ide_db::spring::config_properties(db, None)
            .iter()
            .any(|property| {
                property.key.contains("physical")
                    && property.key.contains("strategy")
                    && !property.value.contains("CamelCase")
                    && !property
                        .value
                        .contains("PhysicalNamingStrategyStandardImpl")
            });
        if renamed {
            return diagnostics;
        }
        let mut report = |range, code, message| {
            diagnostics.push(Diagnostic {
                range,
                message,
                severity: Severity::Warning,
                code,
                unused: false,
            })
        };
        for class in root.descendants().filter_map(ast::TypeDecl::cast) {
            let Some(entity) = Mapped::of(db, file, &class) else {
                continue;
            };
            if let Some((name, range)) = &entity.explicit {
                let table = TableRef {
                    schema: entity.schema.clone(),
                    name: name.clone(),
                    range: 0..0,
                    cte: false,
                };
                if !entity.unsure && !self.known_table(&table) {
                    report(
                        *range,
                        DiagnosticCode::UnknownTable,
                        self.missing_table(name),
                    );
                }
            }
            let tables = self.live.find(entity.schema.as_deref(), &entity.table);
            if entity.unsure || !entity.own_columns || tables.is_empty() {
                continue;
            }
            for member in class.syntax().children().flat_map(|body| body.children()) {
                if [
                    "OneToMany",
                    "ManyToMany",
                    "ElementCollection",
                    "Transient",
                    "JoinTable",
                    "Embedded",
                    "EmbeddedId",
                ]
                .iter()
                .any(|kind| mapping(db, file, &member, kind).is_some())
                {
                    continue;
                }
                for kind in ["Column", "JoinColumn"] {
                    let Some(annotation) = mapping(db, file, &member, kind) else {
                        continue;
                    };
                    let Some((name, range)) = literal(&annotation, "name") else {
                        continue;
                    };
                    if has_argument(&annotation, "table")
                        || !plain(&name)
                        || tables
                            .iter()
                            .flat_map(|table| &table.columns)
                            .any(|column| same(&name, &column.name))
                        || self.pending_column(&tables[0].name, &name)
                    {
                        continue;
                    }
                    report(
                        range,
                        DiagnosticCode::UnknownColumn,
                        self.missing_column(&tables[0].name, &name),
                    );
                }
            }
        }
        diagnostics
    }
}

/// 一个 `@Entity` 类映射到哪张表。
pub(super) struct Mapped {
    pub schema: Option<String>,
    pub table: String,
    /// `@Table(name = "…")` 写明的名字和它的范围
    pub explicit: Option<(String, TextRange)>,
    /// 名字看不准（catalog、占位符、抽象类等）
    unsure: bool,
    /// 本类声明的列确实在这张表里（继承、`@SecondaryTable` 时说不准）
    own_columns: bool,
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
fn plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
}

fn has_argument(annotation: &ast::Annotation, key: &str) -> bool {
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

/// 配置里写的数据源地址（不算测试资源）。
fn datasource_urls(db: &dyn Db) -> BTreeSet<String> {
    ide_db::spring::visible_resources(db, None)
        .iter()
        .filter(|resource| !format!("{}/", resource.dir).contains("/src/test/"))
        .flat_map(|resource| {
            let mut properties = Vec::new();
            ide_db::spring::parse_resource(resource, &mut properties);
            properties
        })
        .filter(|property| {
            let key = property.key.to_lowercase();
            (key.contains("datasource") || key.contains("r2dbc"))
                && (key.ends_with(".url") || key.ends_with("jdbc-url") || key.ends_with("jdbcurl"))
        })
        .map(|property| property.value)
        .collect()
}
