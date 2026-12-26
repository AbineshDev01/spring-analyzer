//! 对照已连接数据库结构的诊断。

use std::{
    collections::{BTreeSet, HashSet},
    ops::Range,
};

use base_db::{workspace, Db, FileKind, ModuleId, SourceFile, SourceRootKind};
use sqlparser::ast::Statement;
use syntax::{
    ast::{self, AstNode},
    SyntaxNode,
};

use super::{
    lex,
    live::{definitions, is_live, live, same, variants, Live},
    mapped::{has_argument, literal, plain, Mapped},
    migrations::{self, Migrations},
    schema::{identifier, mapping},
    sql_buffer::SqlSchema,
    sql_names,
    sql_parse::SqlDialect,
    sql_refs::{self, TableRef},
    sql_split::{is_dml, split},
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

pub(super) const PSEUDO_COLUMNS: &[&str] = &[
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
    "sysdate",
    "systimestamp",
    "uid",
    "inserted",
    "deleted",
];

/// 迁移脚本和本文件里建的表：可能还没执行、或是临时表。
pub(super) struct Checker {
    pub live: Live,
    /// 小写
    defined: HashSet<String>,
    scripts: Vec<std::sync::Arc<str>>,
    /// 双引号里的一定是名字，不是字符串
    pub quoted_names: bool,
    /// 没有连接数据库，`live` 是从项目的迁移脚本里读的；这里是实体类等其它来源
    migrations: Option<Migrations>,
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
        let module = crate::beans::location(db, file.file_id(db)).0;
        let mut checker = Checker::load(db, module, project_dialect(db), None)?;
        for token in base_db::parse(db, file)
            .syntax_node()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
        {
            if let Some((text, _)) = super::source::content(&token) {
                checker.define(text);
            }
        }
        Some(checker)
    }

    /// `.sql` 缓冲区：客户端连接的就是实时结构的那个数据库，配置了几个数据源都可以检查。
    /// 缓冲区里建的表也算有，它可能是还没保存的迁移脚本。
    pub fn for_buffer(
        db: &dyn Db,
        path: &std::path::Path,
        text: &str,
        dialect: Option<SqlDialect>,
    ) -> Option<Checker> {
        let (module, test) = match workspace(db).project(db).module_at(path) {
            Some((module, test)) => (Some(module), test),
            None => (None, false),
        };
        if test
            || path
                .to_string_lossy()
                .replace('\\', "/")
                .contains("/src/test/")
        {
            return None;
        }
        let mut checker = Checker::load(db, module, dialect, Some(path))?;
        checker.define(text);
        // 只有 DDL 能说明一列存在，查询自己提到的不算
        let script = split(text, dialect);
        let ddl = script
            .statements
            .into_iter()
            .map(|range| &script.text[range]);
        checker.scripts.extend(
            ddl.filter(|statement| !is_dml(statement))
                .map(std::sync::Arc::from),
        );
        Some(checker)
    }

    pub fn schema(&self) -> SqlSchema {
        match self.migrations {
            Some(_) => SqlSchema::Migrations,
            None => SqlSchema::Live(self.live.source.clone()),
        }
    }

    fn define(&mut self, text: &str) {
        let names = definitions(text).into_iter();
        self.defined
            .extend(names.map(|(name, _)| name.to_lowercase()));
    }

    fn load(
        db: &dyn Db,
        module: Option<ModuleId>,
        dialect: Option<SqlDialect>,
        buffer: Option<&std::path::Path>,
    ) -> Option<Checker> {
        let (live, migrations) = match live(db) {
            Some(live) => (live, None),
            None if datasource_urls(db).len() > 1 => return None,
            None => {
                let (live, migrations) = migrations::load(db, module)?;
                (live, Some(migrations))
            }
        };
        let scripts = workspace(db)
            .resources(db)
            .iter()
            .filter(|resource| resource.name.ends_with(".sql") && !is_live(resource))
            // 缓冲区在磁盘上的旧内容不算
            .filter(|resource| {
                buffer.is_none_or(|path| {
                    path.file_name() != Some(resource.name.as_str().as_ref())
                        || base_db::file_dir(&path.to_string_lossy()) != resource.dir
                })
            })
            .map(|resource| resource.text.clone())
            .collect::<Vec<_>>();
        let mut checker = Checker {
            live,
            defined: HashSet::new(),
            scripts: Vec::new(),
            quoted_names: !matches!(dialect, None | Some(SqlDialect::MySql | SqlDialect::Sqlite)),
            migrations,
        };
        for script in &scripts {
            checker.define(script);
        }
        checker.scripts = scripts;
        Some(checker)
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
            || self
                .migrations
                .as_ref()
                .is_some_and(|migrations| migrations.has_table(&table.name))
    }

    /// 迁移脚本里和这张表一起出现过的词：可能是还没执行的新列。
    pub fn pending_column(&self, table: &str, column: &str) -> bool {
        let entity = self
            .migrations
            .as_ref()
            .is_some_and(|migrations| migrations.has_column(table, column));
        entity
            || self.scripts.iter().any(|script| {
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
        if self.migrations.is_some() {
            return base_db::tr!(
                "没有迁移脚本或实体类定义表 `{name}`",
                "No migration or entity defines the table `{name}`"
            );
        }
        let source = &self.live.source;
        base_db::tr!(
            "连接的数据库 `{source}` 中没有表 `{name}`",
            "The connected database `{source}` has no table `{name}`"
        )
    }

    /// `tables` 是带反引号的表名，几张时用逗号隔开。
    fn missing_column(&self, tables: &str, column: &str) -> String {
        if self.migrations.is_some() {
            return base_db::tr!(
                "没有迁移脚本或实体类在表 {tables} 中定义列 `{column}`",
                "No migration or entity defines the column `{column}` in table {tables}"
            );
        }
        let source = &self.live.source;
        base_db::tr!(
            "连接的数据库 `{source}` 的表 {tables} 中没有列 `{column}`",
            "Table {tables} in the connected database `{source}` has no column `{column}`"
        )
    }

    /// 原生查询里的问题：位置是 `text` 里的字节范围。
    pub fn query(
        &self,
        text: &str,
        statements: &[Statement],
    ) -> Vec<(Range<usize>, DiagnosticCode, String)> {
        let refs = sql_refs::refs(text);
        let mut problems = Vec::new();
        // T-SQL 的 `update u set … from users u`：`u` 是后面的别名
        let alias = |at: usize, table: &TableRef| {
            table.schema.is_none()
                && refs
                    .bindings
                    .iter()
                    .any(|(name, other)| *other != Some(at) && *name == table.name.to_lowercase())
        };
        for (_, table) in refs
            .tables
            .iter()
            .enumerate()
            .filter(|(at, table)| !self.known_table(table) && !alias(*at, table))
        {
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
                self.missing_column(&format!("`{}`", table.name), &column.name),
            ));
        }
        let bare = sql_names::unknown_columns(self, text, statements).into_iter();
        problems.extend(bare.map(|(range, column, tables)| {
            let message = self.missing_column(&tables, &column);
            (range, DiagnosticCode::UnknownColumn, message)
        }));
        problems
    }

    /// `@Table` / `@Column` / `@JoinColumn` 里写明的名字。
    pub fn mappings(&self, db: &dyn Db, file: SourceFile, root: &SyntaxNode) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        // 没有连接数据库时实体类自己就是定义
        if self.migrations.is_some() {
            return diagnostics;
        }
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
                        self.missing_column(&format!("`{}`", tables[0].name), &name),
                    );
                }
            }
        }
        diagnostics
    }
}

/// 配置的数据源地址说明的方言：有看不出来的或互相不同的就是未知。
pub(super) fn project_dialect(db: &dyn Db) -> Option<SqlDialect> {
    let mut dialects = datasource_urls(db).into_iter().map(|url| {
        // `jdbc:tc:postgresql:16:///`、`${DB_URL:jdbc:mysql://…}`
        url.split(':')
            .find_map(|part| SqlDialect::from_name(&part.to_lowercase()))
    });
    let first = dialects.next()??;
    dialects
        .all(|dialect| dialect == Some(first))
        .then_some(first)
}

/// 配置里写的数据源地址（不算测试资源）。
fn datasource_urls(db: &dyn Db) -> BTreeSet<String> {
    main_properties(db)
        .into_iter()
        .filter(|property| {
            let key = property.key.to_lowercase();
            (key.contains("datasource") || key.contains("r2dbc"))
                && (key.ends_with(".url") || key.ends_with("jdbc-url") || key.ends_with("jdbcurl"))
        })
        .map(|property| property.value)
        .collect()
}

/// 不在测试资源里的全部配置。
pub(super) fn main_properties(db: &dyn Db) -> Vec<ide_db::spring::ConfigProperty> {
    let mut properties = Vec::new();
    for resource in ide_db::spring::visible_resources(db, None)
        .iter()
        .filter(|resource| !format!("{}/", resource.dir).contains("/src/test/"))
    {
        ide_db::spring::parse_resource(resource, &mut properties);
    }
    properties
}
