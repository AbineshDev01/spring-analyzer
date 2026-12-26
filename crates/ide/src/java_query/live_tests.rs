use std::sync::Arc;

use base_db::{workspace, ResourceFile};
use salsa::Setter;
use syntax::TextSize;
use test_fixture::{fixture, Fixture};

use super::{complete, diagnostics, goto_definition, hover};
use crate::{CompletionConfig, DiagnosticCode, FileId};

const LIVE: &str = "-- live schema: shop-db
create table public.users (
  id bigint not null,
  user_name character varying(255) not null,
  score numeric(10, 2),
  \"Created At\" timestamp(6) with time zone,
  primary key (id)
);
create table public.order_item (id int primary key, user_id bigint,
  foreign key (user_id) references users(id));
";

const STUBS: &str = "//- /jakarta/persistence/Entity.java
package jakarta.persistence; public @interface Entity { String name() default \"\"; }
//- /jakarta/persistence/Table.java
package jakarta.persistence; public @interface Table { String name() default \"\"; String schema() default \"\"; }
//- /jakarta/persistence/Column.java
package jakarta.persistence; public @interface Column { String name() default \"\"; String table() default \"\"; }
//- /jakarta/persistence/JoinColumn.java
package jakarta.persistence; public @interface JoinColumn { String name() default \"\"; }
//- /jakarta/persistence/OneToMany.java
package jakarta.persistence; public @interface OneToMany {}
//- /jakarta/persistence/SecondaryTable.java
package jakarta.persistence; public @interface SecondaryTable { String name(); }
//- /jakarta/persistence/MappedSuperclass.java
package jakarta.persistence; public @interface MappedSuperclass {}
//- /org/springframework/data/jpa/repository/Query.java
package org.springframework.data.jpa.repository; public @interface Query { String value(); boolean nativeQuery() default false; }
";

pub(super) fn setup(java: &str, resources: &[(&str, &str)]) -> (Fixture, FileId) {
    let mut fx = fixture(&format!("//- /app/Repo.java\n{java}\n{STUBS}"));
    let file = fx.files[0].file_id;
    let resources = resources
        .iter()
        .enumerate()
        .map(|(index, (path, text))| ResourceFile {
            file_id: FileId(1000 + index as u32),
            name: path.rsplit('/').next().unwrap().into(),
            dir: base_db::file_dir(path),
            module: None,
            text: Arc::from(*text),
        })
        .collect::<Vec<_>>();
    workspace(&fx.db)
        .set_resources(&mut fx.db)
        .to(Arc::new(resources));
    (fx, file)
}

const SCHEMA: (&str, &str) = ("/p/.java-analyzer/database/schema.sql", LIVE);

fn repo(sql: &str) -> String {
    format!(
        "package app;\nimport org.springframework.data.jpa.repository.Query;\ninterface Repo {{\n    @Query(value = \"\"\"\n        {sql}\n        \"\"\", nativeQuery = true)\n    Object find();\n}}\n"
    )
}

/// 报告的代码和它指着的文字。
fn reported(java: &str, resources: &[(&str, &str)]) -> Vec<(&'static str, String)> {
    let (fx, _) = setup(java, resources);
    let source = fx.files[0].source;
    let text = source.text(&fx.db).clone();
    diagnostics(&fx.db, source)
        .into_iter()
        .filter(|d| {
            matches!(
                d.code,
                DiagnosticCode::UnknownTable | DiagnosticCode::UnknownColumn
            )
        })
        .map(|d| (d.code.as_str(), text[d.range].to_owned()))
        .collect()
}

#[test]
fn unknown_tables_and_columns_in_native_queries() {
    for (sql, want) in [
        ("select * from userz", &["userz"][..]),
        (
            "select * from public.userz u join users x on x.id = u.id",
            &["public.userz"],
        ),
        ("select u.nmae from users u where u.id = 1", &["nmae"]),
        ("select users.nope from users", &["nope"]),
        (
            "select * from users, missing m where m.id = 1",
            &["missing"],
        ),
        ("update missing set a = 1", &["missing"]),
        ("insert into missing(a) values (1)", &["missing"]),
        ("delete from missing where id = 1", &["missing"]),
        (
            "select * from users where id in (select user_id from orderz)",
            &["orderz"],
        ),
    ] {
        let found = reported(&repo(sql), &[SCHEMA]);
        let found = found
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(found, want, "{sql}");
    }
}

#[test]
fn nothing_is_reported_when_unsure() {
    for sql in [
        "select U.ID, u.USER_NAME, u.userName, u.ctid from USERS u",
        "select * from PUBLIC.OrderItem o join \"users\" u on u.id = o.user_id",
        "with recent as (select id from users), t(a) as (select 1) select recent.id, t.a from recent, t",
        "select x.anything from (select id from users) x",
        "select x.anything from (select id from users) as x",
        "select g.value from generate_series(1, 3) g",
        "select * from unnest(array[1]) as t",
        "select * from rows from (generate_series(1, 2)) as t",
        "select extract(year from u.id), substring(u.user_name from 1), trim(both from u.user_name) from users u",
        "select * from users u where u.id is distinct from u.score",
        "select * from information_schema.tables t where t.table_name = 'x'",
        "select c.relname from pg_catalog.pg_class c",
        "select * from pg_stat_activity",
        "select 1 from dual",
        "select * from other_schema.thing",
        "select * from #{#entityName} e where e.whatever = :#{#filter.name}",
        "select * from users_${suffix} s where s.x = 1",
        "select * from ${schema}.users",
        "select * from users u where u.id = 1 for update of u skip locked",
        "insert into users(id) values (1) on conflict (id) do update set score = excluded.score",
        "select public.lower(u.user_name), seq.nextval from users u",
        "select * from users u where exists (select 1 from order_item i where i.user_id = u.id)",
        "create temporary table scratch(a int)",
        "select * from users # where nope",
    ] {
        assert_eq!(reported(&repo(sql), &[SCHEMA]), [], "{sql}");
    }
}

#[test]
fn migrations_multiple_datasources_and_missing_schema_stay_silent() {
    let java = repo("select u.nickname from users u join invoices i on i.id = u.id");
    let migration = (
        "/p/src/main/resources/db/migration/V2__x.sql",
        "create table invoices (id int);\nalter table users add column nickname text;",
    );
    assert_eq!(reported(&java, &[SCHEMA, migration]), []);
    assert_eq!(reported(&java, &[]), []);
    assert_eq!(
        reported(
            &java,
            &[(
                "/p/.java-analyzer/database/schema.sql",
                "-- live schema: x\n"
            )]
        ),
        []
    );
    let two = (
        "/p/src/main/resources/application.properties",
        "spring.datasource.url=jdbc:a\napp.orders.datasource.url=jdbc:b\n",
    );
    assert_eq!(reported(&java, &[SCHEMA, two]), []);
    assert_eq!(reported(&java, &[SCHEMA]).len(), 2);
}

#[test]
fn entity_mappings() {
    let java = "package app;
import jakarta.persistence.*;
@Entity @Table(name = \"users\") class User {
    @Column(name = \"userName\") String name;
    @Column(name = \"missing_col\") String other;
    @OneToMany @JoinColumn(name = \"elsewhere\") Object items;
    @Column(name = \"x\", table = \"extra\") String extra;
}
@Entity @Table(name = \"ghosts\") class Ghost { @Column(name = \"whatever\") String a; }
@Entity @Table(name = \"thing\", schema = \"unknown\") class Elsewhere {}
@Entity class Special extends User { @Column(name = \"child_only\") String c; }
@Entity @SecondaryTable(name = \"users\") @Table(name = \"order_item\") class Split { @Column(name = \"zzz\") String z; }
@MappedSuperclass class Base { @Column(name = \"base_col\") String b; }
";
    assert_eq!(
        reported(java, &[SCHEMA]),
        [
            ("unknown-column", "missing_col".to_owned()),
            ("unknown-table", "ghosts".to_owned()),
        ]
    );
}

fn at(java: &str, needle: &str) -> TextSize {
    TextSize::new((java.find(needle).unwrap() + 1) as u32)
}

#[test]
fn completion_offers_live_columns_with_types() {
    let java = repo("select u. from public.users u");
    let (fx, _) = setup(&java, &[SCHEMA]);
    let offset = TextSize::new((java.find("u. from").unwrap() + 2) as u32);
    let list = complete(
        &fx.db,
        fx.files[0].source,
        offset,
        &CompletionConfig::default(),
    )
    .unwrap();
    let detail = |label: &str| {
        list.items
            .iter()
            .find(|item| item.label == label)
            .and_then(|item| item.detail.clone())
    };
    assert_eq!(
        detail("user_name").as_deref(),
        Some("character varying(255)")
    );
    assert_eq!(detail("score").as_deref(), Some("numeric(10, 2)"));
    assert_eq!(
        detail("Created At").as_deref(),
        Some("timestamp(6) with time zone")
    );
}

#[test]
fn hover_shows_tables_and_columns() {
    let java = repo("select u.score, user_name from users u");
    let (fx, _) = setup(&java, &[SCHEMA]);
    let signature = |needle: &str| {
        hover(&fx.db, fx.files[0].source, at(&java, needle)).map(|found| found.info.signature)
    };
    let table = signature("users u").unwrap();
    assert!(table.contains("table public.users"), "{table}");
    assert!(table.contains("id bigint not null primary key"), "{table}");
    assert_eq!(
        signature("score,").as_deref(),
        Some("column public.users.score numeric(10, 2)")
    );
    assert_eq!(
        signature("user_name from").as_deref(),
        Some("column public.users.user_name character varying(255) not null")
    );
    assert_eq!(signature("select"), None);

    let java = "package app;\nimport jakarta.persistence.*;\n@Entity @Table(name = \"users\") class User {\n    @Column(name = \"score\") int s;\n}\n";
    let (fx, _) = setup(java, &[SCHEMA]);
    let found = hover(&fx.db, fx.files[0].source, at(java, "users")).unwrap();
    assert!(found.info.docs.unwrap().contains("shop-db"));
    let found = hover(&fx.db, fx.files[0].source, at(java, "score")).unwrap();
    assert_eq!(
        found.info.signature,
        "column public.users.score numeric(10, 2)"
    );
}

#[test]
fn goto_definition_prefers_migrations_and_offers_entities() {
    let java = format!(
        "{}@jakarta.persistence.Entity @jakarta.persistence.Table(name = \"users\") class User {{}}\n",
        repo("select * from users")
    );
    let migration = (
        "/p/src/main/resources/db/migration/V1__x.sql",
        "create table if not exists public.users (id int);",
    );
    for (resources, want) in [
        (&[SCHEMA][..], FileId(1000)),
        (&[SCHEMA, migration][..], FileId(1001)),
    ] {
        let (fx, _) = setup(&java, resources);
        let found = goto_definition(&fx.db, fx.files[0].source, at(&java, "users\n")).unwrap();
        let names = found
            .info
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["users", "User"]);
        assert_eq!(found.info[0].file, crate::navigation::NavFile::Source(want));
        let found = goto_definition(&fx.db, fx.files[0].source, at(&java, "users\")")).unwrap();
        assert_eq!(found.info.len(), 1);
    }
}
