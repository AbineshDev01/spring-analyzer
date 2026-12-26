//! 没有连接数据库时，把项目自己的 SQL 迁移脚本当作数据库结构。
//!
//! 只有脚本看起来写全了整个结构才用：有 Java 迁移、Liquibase、动态 SQL、Hibernate 自动建表，
//! 或者脚本改了一张它们没建过的表时都不用。

use std::sync::Arc;

use base_db::{workspace, Db, ModuleId, ResourceFile, SourceFile};
use hir::Ty;
use ide_db::spring::canonical;
use syntax::SyntaxKind;

use super::{
    lex,
    live::{self, definitions, same, variants, Live, Table},
    live_check::main_properties,
    schema::{file_entities, identifier},
    sql_refs::is_word,
    sql_split::split,
    Dialect,
};

/// 实体类和 Java 代码里提到的表和列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Migrations {
    /// 实体映射的表，和实体（连同父类、嵌入类）源码里的词
    entities: Vec<(String, Arc<Vec<String>>)>,
    /// 实体的注解和建表语句里写的名字（中间表等）
    named: Vec<String>,
}

/// 库自己建的表：完整的名字，或以 `_` 结尾的前缀。
const LIBRARY_TABLES: &[&str] = &[
    // Spring
    "spring_",
    "batch_",
    "int_",
    "event_publication",
    "event_publication_archive",
    "acl_",
    "oauth2_",
    "persistent_logins",
    "users",
    "authorities",
    "groups",
    "group_authorities",
    "group_members",
    "vector_store",
    "ai_chat_memory",
    // 迁移工具和调度
    "flyway_",
    "schema_version",
    "databasechangelog",
    "databasechangeloglock",
    "qrtz_",
    "shedlock",
    "scheduled_tasks",
    "jobrunr_",
    // 工作流
    "act_",
    "flw_",
    "camunda_",
    // Hibernate
    "hibernate_",
    "revinfo",
    "revchanges",
    "hte_",
    "ht_",
    // Axon
    "domain_event_entry",
    "snapshot_event_entry",
    "token_entry",
    "saga_entry",
    "association_value_entry",
    "dead_letter_entry",
    // PostGIS
    "spatial_ref_sys",
    "geometry_columns",
    "geography_columns",
    "raster_columns",
];

impl Migrations {
    pub fn has_table(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        LIBRARY_TABLES.iter().any(|library| {
            lower == *library || library.ends_with('_') && lower.starts_with(library)
        }) || ["_aud", "_audit", "_seq"]
            .iter()
            .any(|suffix| lower.ends_with(suffix))
            || self.named.iter().any(|named| same(named, name))
            || self.entities.iter().any(|(table, _)| {
                // 默认的中间表、集合表以实体的表名开头
                variants(table).iter().any(|table| {
                    lower
                        .strip_prefix(table.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
                })
            })
    }

    /// 实体的字段：名字本身，或外键默认的 `字段_id`。
    pub fn has_column(&self, table: &str, column: &str) -> bool {
        self.entities
            .iter()
            .filter(|(entity, _)| same(entity, table))
            .flat_map(|(_, words)| words.iter())
            .any(|word| {
                variants(word).iter().any(|word| {
                    variants(column).iter().any(|column| {
                        column
                            .strip_prefix(word.as_str())
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
                    })
                })
            })
    }
}

/// 一个 Java 文件里和数据库结构有关的东西。
#[derive(Debug, Default, PartialEq, Eq)]
struct FileFacts {
    java_migration: bool,
    /// 字符串里建的表
    defined: Vec<String>,
}

#[salsa::tracked]
fn file_facts(db: &dyn Db, file: SourceFile) -> Arc<FileFacts> {
    let text = file.text(db);
    let creates = ["create ", "CREATE ", "Create "]
        .iter()
        .any(|word| text.contains(word));
    let mut facts = FileFacts {
        java_migration: text.contains("BaseJavaMigration") || text.contains("JavaMigration"),
        ..FileFacts::default()
    };
    if creates {
        facts.defined = strings(db, file)
            .iter()
            .flat_map(|text| definitions(text))
            .map(|(name, _)| name)
            .collect();
    }
    Arc::new(facts)
}

fn strings(db: &dyn Db, file: SourceFile) -> Vec<String> {
    base_db::parse(db, file)
        .syntax_node()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter_map(|token| super::source::content(&token).map(|(text, _)| text.to_owned()))
        .collect()
}

/// 源码里的标识符和字符串。
#[salsa::tracked]
fn file_words(db: &dyn Db, file: SourceFile) -> Arc<Vec<String>> {
    let mut words = strings(db, file);
    words.extend(
        base_db::parse(db, file)
            .syntax_node()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == SyntaxKind::IDENT)
            .map(|token| token.text().to_owned()),
    );
    words.sort();
    words.dedup();
    Arc::new(words)
}

/// 实体自己、父类和字段类型（嵌入类）所在的源文件里的词。
fn entity_words(db: &dyn Db, class: hir::ClassId) -> Arc<Vec<String>> {
    let ty = Ty::class(class);
    let mut classes = hir::all_super_tys(db, &ty);
    classes.extend(hir::all_fields(db, &ty).into_iter().map(|field| field.ty));
    let mut files = classes
        .iter()
        .filter_map(|ty| ty.as_class())
        .filter_map(|class| hir::class_source_file(db, class))
        .filter(|file| super::schema::in_workspace(db, *file))
        .collect::<Vec<_>>();
    files.sort_by_key(|file| file.file_id(db));
    files.dedup();
    let mut words = Vec::new();
    for file in files {
        words.extend(file_words(db, file).iter().cloned());
    }
    Arc::new(words)
}

/// `V1__x.sql`、`R__x.sql`
fn flyway_name(name: &str) -> bool {
    name.starts_with('V') && name.contains("__") || name.starts_with("R__")
}

fn is_main(resource: &ResourceFile) -> bool {
    !format!("{}/", resource.dir).contains("/src/test/")
}

/// 从 `module` 的角度看，项目的脚本定义的结构。
pub(super) fn load(db: &dyn Db, module: Option<ModuleId>) -> Option<(Live, Migrations)> {
    schema(db, module, ()).as_ref().clone()
}

// 只有一个参数时 salsa 要求它是 salsa 的结构，所以多带一个空的
#[salsa::tracked]
fn schema(db: &dyn Db, module: Option<ModuleId>, _unit: ()) -> Arc<Option<(Live, Migrations)>> {
    Arc::new(read(db, module))
}

fn read(db: &dyn Db, module: Option<ModuleId>) -> Option<(Live, Migrations)> {
    let ws = workspace(db);
    let resources = ws.resources(db);
    let visibility = crate::beans::module_visibility(db);
    let module = module.map(|module| crate::spring_env::application_module(db, module));
    let visible = |resource: &ResourceFile| match (module, resource.module) {
        (Some(module), Some(owner)) => visibility
            .get(module.0 as usize)
            .is_some_and(|seen| seen.contains(&owner)),
        _ => true,
    };
    let scripts = resources
        .iter()
        .filter(|resource| resource.name.ends_with(".sql") && !live::is_live(resource))
        .filter(|resource| is_main(resource) && visible(resource))
        .filter(|resource| {
            flyway_name(&resource.name)
                || format!("{}/", resource.dir).contains("/db/migration/")
                || resource.name.starts_with("schema")
        })
        .collect::<Vec<_>>();
    let creates = |script: &&ResourceFile| !definitions(&script.text).is_empty();
    if !scripts.iter().any(creates)
        || scripts.iter().any(|script| dynamic(&script.text))
        || !configured(db, &scripts)
        || ws
            .project(db)
            .libraries
            .iter()
            .any(|library| library.name.starts_with("org.liquibase:"))
        || resources.iter().any(|resource| {
            resource.name.contains("changelog")
                || format!("{}/", resource.dir).contains("/db/changelog/")
        })
    {
        return None;
    }
    let mut migrations = Migrations::default();
    for (_, file) in ws.files(db).workspace_files() {
        db.unwind_if_revision_cancelled();
        let facts = file_facts(db, file);
        if facts.java_migration {
            return None;
        }
        migrations.named.extend(facts.defined.iter().cloned());
        let entities = file_entities(db, file);
        if entities.is_empty() {
            continue;
        }
        migrations.named.extend(strings(db, file));
        for entity in entities.iter() {
            let words = entity_words(db, entity.class);
            migrations.entities.push((entity.table.clone(), words));
        }
    }
    let texts = scripts
        .iter()
        .map(|script| unbracket(&script.text))
        .collect::<Vec<_>>();
    let mut live = Live {
        source: String::new(),
        tables: Vec::new(),
    };
    for text in &texts {
        let names = definitions(text).into_iter();
        migrations.named.extend(names.map(|(name, _)| name));
        // 继承来的列、`like` 和 `select` 来的列不在建表语句里
        let script = split(text, None);
        live.tables.extend(
            script
                .statements
                .into_iter()
                .map(|range| &script.text[range])
                .filter(|statement| !statement.to_lowercase().contains("inherits"))
                .flat_map(live::parse)
                .filter(columns_complete),
        );
    }
    // 改了一张谁也没建过的表：真正的结构在别处
    let complete = texts
        .iter()
        .flat_map(|text| used(text))
        .all(|table| migrations.has_table(&table));
    complete.then_some((live, migrations))
}

fn columns_complete(table: &Table) -> bool {
    !table.columns.iter().any(|column| {
        ["like", "select", "with", "period"]
            .iter()
            .any(|word| column.name.eq_ignore_ascii_case(word))
    })
}

/// 配置允许只看脚本：脚本的位置都读到了，表不是 Hibernate 建的，也不是从已有的数据库开始。
fn configured(db: &dyn Db, scripts: &[&ResourceFile]) -> bool {
    main_properties(db).iter().all(|property| {
        let key = canonical(&property.key);
        let value = property.value.to_lowercase();
        let generates = key.ends_with("ddlauto")
            || key.ends_with("hbm2ddl.auto")
            || key.contains("schemageneration")
            || key.contains("hibernateorm.database.generation");
        if generates {
            return !["create", "update"].iter().any(|mode| value.contains(mode));
        }
        if key.contains("jpa.generateddl") || key.ends_with("baselineonmigrate") {
            return !value.contains("true");
        }
        if key.contains("flyway.locations") || key.contains("sql.init.schemalocations") {
            return property.value.split(',').all(|location| {
                let path = location.trim().trim_matches(['"', '\'', '[', ']']);
                let path = path.rsplit(':').next().unwrap_or(path);
                let path = path
                    .split(['{', '*'])
                    .next()
                    .unwrap_or(path)
                    .trim_matches('/');
                scripts.iter().any(|script| {
                    format!("{}/{}/", script.dir, script.name).contains(&format!("/{path}"))
                })
            });
        }
        true
    })
}

/// 脚本里有拼出来的 DDL、占位符里的表名，或读别的文件。
fn dynamic(text: &str) -> bool {
    let tokens = lex(text, Dialect::Sql);
    let mentions = |word: &str, wanted: &[&str]| {
        let word = word.to_lowercase();
        wanted.iter().any(|wanted| word.contains(wanted))
    };
    let executes = tokens.iter().enumerate().any(|(at, token)| {
        !token.hidden
            && ["execute", "exec", "prepare", "sp_executesql", "sp_rename"]
                .iter()
                .any(|word| token.word.eq_ignore_ascii_case(word))
            && !tokens
                .get(at + 1)
                .is_some_and(|next| mentions(next.word, &["function", "procedure"]))
    }) && tokens.iter().any(|token| {
        token.word.starts_with('\'') && mentions(token.word, &["table", "sp_", "select", "."])
    });
    let words = tokens
        .iter()
        .filter(|token| !token.hidden)
        .map(|token| token.word)
        .collect::<Vec<_>>();
    let placeholders = words.iter().enumerate().any(|(at, word)| {
        word.eq_ignore_ascii_case("table")
            && words[at..]
                .iter()
                .take(8)
                .take_while(|word| **word != "(")
                .any(|word| word.contains('$') || *word == "#" || *word == "@")
    });
    executes
        || placeholders
        || text
            .lines()
            .any(|line| line.trim_start().starts_with("\\i"))
}

/// `alter table x`、`references x` 里的表。
fn used(text: &str) -> Vec<String> {
    let tokens = lex(text, Dialect::Sql)
        .into_iter()
        .filter(|token| !token.hidden)
        .collect::<Vec<_>>();
    let word = |at: usize| tokens.get(at).map_or("", |token| token.word);
    let is = |at: usize, keyword: &str| word(at).eq_ignore_ascii_case(keyword);
    let mut result = Vec::new();
    for at in 0..tokens.len() {
        let mut next = if is(at, "alter") && is(at + 1, "table") {
            at + 2
        } else if is(at, "references") {
            at + 1
        } else {
            continue;
        };
        while ["if", "exists", "only"].iter().any(|word| is(next, word)) {
            next += 1;
        }
        while word(next + 1) == "." {
            next += 2;
        }
        if is_word(word(next)) {
            result.push(identifier(word(next)));
        }
    }
    result
}

/// T-SQL 的 `[名字]` → `"名字"`，长度不变。
fn unbracket(text: &str) -> String {
    let mut result = text.to_owned();
    if !text.to_lowercase().contains("table [") {
        return result;
    }
    let mut from = 0;
    while let Some(open) = result[from..].find('[').map(|at| at + from) {
        let Some(close) = result[open..].find(']').map(|at| at + open) else {
            break;
        };
        result.replace_range(open..=open, "\"");
        result.replace_range(close..=close, "\"");
        from = close + 1;
    }
    result
}
