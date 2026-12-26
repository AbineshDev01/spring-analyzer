use crate::DiagnosticCode;

use super::{live_tests::setup, sql_buffer, sql_parse::SqlDialect};

/// 去掉列不全的建表语句。
fn plain_tables(text: &str) -> String {
    text.split(';')
        .filter(|statement| {
            let lower = statement.to_lowercase();
            !lower.contains("inherits") && !lower.contains("like")
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// 真实脚本上的误报：`SQL_CORPUS=<目录> cargo test -p ide corpus -- --ignored --nocapture`。
/// 方言按文件名猜，不认识的按未知。
#[test]
#[ignore]
fn corpus_has_no_errors() {
    let mut pending = vec![std::path::PathBuf::from(
        std::env::var("SQL_CORPUS").unwrap(),
    )];
    let (mut files, mut found) = (0, 0);
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "sql") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let name = path.to_string_lossy().to_lowercase();
        let guess = [
            ("postgres", "postgresql"),
            ("mysql", "mysql"),
            ("mariadb", "mysql"),
            ("h2", "h2"),
            ("sqlite", "sqlite"),
            ("mssql", "sqlserver"),
            ("sqlserver", "sqlserver"),
            ("oracle", "oracle"),
        ]
        .into_iter()
        .find(|(part, _)| name.contains(part))
        .and_then(|(_, dialect)| SqlDialect::from_name(dialect));
        files += 1;
        let start = std::time::Instant::now();
        // 脚本自己建的表当作连接的数据库，它后面用到的列就都应该有
        let schema = plain_tables(&text);
        let (fx, _) = setup("", &[("/p/.java-analyzer/database/schema.sql", &schema)]);
        for dialect in [guess, None] {
            let (_, problems) = sql_buffer::sql_diagnostics(&fx.db, &path, &text, dialect);
            for problem in problems
                .into_iter()
                // 升级脚本用到的表在别的脚本里
                .filter(|problem| problem.code != DiagnosticCode::UnknownTable)
                .map(|problem| (usize::from(problem.range.start()), problem.message))
            {
                found += 1;
                let at = problem.0;
                let line = text[..at].matches('\n').count() + 1;
                let from = text[..at]
                    .char_indices()
                    .rev()
                    .nth(70)
                    .map_or(0, |(i, _)| i);
                let to = text[at..]
                    .char_indices()
                    .nth(40)
                    .map_or(text.len(), |(i, _)| at + i);
                println!(
                    "{}:{line} {dialect:?}: {} | {}⟪⟫{}",
                    path.file_name().unwrap().to_string_lossy(),
                    problem.1,
                    text[from..at]
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" "),
                    text[at..to]
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        if start.elapsed().as_millis() > 500 {
            println!("SLOW {} {:?}", path.display(), start.elapsed());
        }
    }
    println!("{files} files, {found} problems");
}

fn setup_buffer(resources: &[(&str, &str)]) -> test_fixture::Fixture {
    setup("package app; class Main {}", resources).0
}

/// 诊断代码和它指着的文字。
fn found(
    fx: &test_fixture::Fixture,
    path: &str,
    text: &str,
    dialect: Option<&str>,
) -> Vec<(&'static str, String)> {
    let dialect = dialect.and_then(SqlDialect::from_name);
    sql_buffer::sql_diagnostics(&fx.db, std::path::Path::new(path), text, dialect)
        .1
        .into_iter()
        .map(|problem| (problem.code.as_str(), text[problem.range].to_owned()))
        .collect()
}

const CONSOLE: &str = "/p/.java-analyzer/database/console.sql";

fn syntax(text: &str, dialect: Option<&str>) -> Vec<String> {
    found(&setup_buffer(&[]), CONSOLE, text, dialect)
        .into_iter()
        .map(|(code, text)| {
            assert_eq!(code, "syntax-error");
            text
        })
        .collect()
}

#[test]
fn one_syntax_error_per_statement() {
    for (text, want) in [
        (
            "selct * from x; select 1; updaet t set a = 1;",
            &["selct", "updaet"][..],
        ),
        ("select * from a where; select 1;", &["where"]),
        (
            "select 1\nselect 2;\nselect * frm t;\nselect 3;",
            &["select", "frm"],
        ),
        ("select 'é𝄞', a b c from t; select 1", &["c"]),
        ("select a, from t", &["from"]),
        ("insert into t (a, b values (1, 2)", &["values"]),
        ("update t st a = 1", &["a"]),
        (
            "select count(* from t; -- x ; y\nselect /* ; */ ';', \";\" from t",
            &["from"],
        ),
        ("with x as (select 1 selct * from x", &["*"]),
        ("select * from t where a = 'x' and and b = 1", &["and"]),
    ] {
        for dialect in [None, Some("postgresql"), Some("mysql")] {
            assert_eq!(syntax(text, dialect), want, "{dialect:?} {text}");
        }
    }
    assert_eq!(
        syntax(
            "create table t (id int, b varchar(5) nul nul)",
            Some("postgresql")
        )
        .len(),
        1
    );
}

#[test]
fn splits_statements() {
    let bad = "\nselect * from a where;\nselect 1;";
    for (dialect, text) in [
        ("postgresql", "create function f() returns int as $$ begin; selct; ' end $$ language plpgsql;"),
        ("postgresql", "do $x$ begin perform 1; $$ ; end $x$;"),
        ("postgresql", "create function f() returns int begin atomic select 1; select case when true then 1 end; end;"),
        ("postgresql", "select e'it\\'s; ';"),
        ("postgresql", "/* a /* ; ' */ ; */ select 1;"),
        ("postgresql", "\\d users ' \n\\set x 1\nselect 1 \\gexec"),
        ("postgresql", "copy t from stdin;\n1\tit's\nselct x\n\\."),
        ("postgresql", "begin;"),
        ("postgresql", "create rule r as on insert to t do also (update a set b = 1; delete from c);"),
        ("mysql", "select 'it\\'s; ', \"a\\\";\"; # don't ; \n"),
        ("mysql", "delimiter //\ncreate trigger t before insert on a for each row begin set new.a = 1; if x then set y = 2; end if; end//\ndelimiter ;"),
        ("mysql", "create procedure p() begin declare x int; case x when 1 then select 1; end case; while x do select 2; end while; end;"),
        ("sqlite", "create trigger t after insert on a begin update b set c = case when 1 then 2 end; select 1; end;"),
        ("sqlite", ".mode column\n"),
        ("sqlserver", "create procedure p as begin select 1; select 2; end\ngo"),
        ("sqlserver", "select [it's;] from t;"),
        ("oracle", "create or replace procedure p is x number; begin x := 1; if x = 1 then null; end if; end;\n/"),
        ("oracle", "declare x number; begin selct; end;\n/"),
        ("oracle", "create or replace procedure p is x number; begin x := 1; end;"),
        ("oracle", "select q'[it's; ]' from dual;"),
        ("h2", "select 1;"),
    ] {
        let text = format!("{text}{bad}");
        assert_eq!(syntax(&text, Some(dialect)), ["where"], "{dialect}: {text}");
        // 方言未知时可以不报，但不能报错地方
        let unknown = syntax(&text, None);
        assert!(unknown.is_empty() || unknown == ["where"], "{unknown:?}: {text}");
    }
}

#[test]
fn parameters_are_fine_everywhere() {
    for text in [
        "select * from t where a = :name and b = ? and c = ?1 and d = #{user.id} and e = ${x}",
        "select * from t where a in (:ids) or a in :ids or a not in ? limit :n offset ?",
        "select * from ${schema}.t ${where} order by ${order}",
        "select * from #{#entityName} e where e.a = :#{#f.a} and e.b = ?#{[0]}",
        "insert into t (a, b) values (:a, ?), (#{b,jdbcType=VARCHAR}, :b::jsonb)",
        "update t set a = :a, b = ? where c = '${x}'",
        "select interval :x, a[1:2], a::text, cast(:x as int), :'v', :a from t",
        "select * from t where a @> :b and a ? 'x' and b between :c and :d",
    ] {
        assert_eq!(syntax(text, None), [""; 0], "{text}");
        assert_eq!(syntax(text, Some("postgresql")), [""; 0], "{text}");
    }
    // 参数旁边的错误照样报
    assert_eq!(syntax("select * from t where a = :a b", None), ["b"]);
    assert_eq!(syntax("select * from t where and a = ${x}", None), ["and"]);
}

const LIVE: (&str, &str) = (
    "/p/.java-analyzer/database/schema.sql",
    "-- live schema: shop\ncreate table public.users (id bigint, user_name text, score int, type text);
create table public.orders (id bigint, user_id bigint, total numeric);",
);

#[test]
fn unqualified_columns() {
    let fx = setup_buffer(&[LIVE]);
    for (sql, want) in [
        ("select nmae from users", &["nmae"][..]),
        ("select name from users", &["name"]),
        ("select id, \"nmae\" from users u where scor > 1 order by scroe", &["nmae", "scor", "scroe"]),
        ("insert into users (id, nmae) values (1, 2) returning idd", &["nmae", "idd"]),
        ("insert into users (id) values (1) on conflict (idd) do update set scor = excluded.score where totl = 1", &["idd", "scor", "totl"]),
        ("update users set scor = 1, score = scoer + 1 where idd = 2", &["scor", "scoer", "idd"]),
        ("delete from users where idd = 1", &["idd"]),
        ("select 1 from users join orders on user_idd = users.id group by totl having sum(totl2) > 1", &["totl", "totl2", "user_idd"]),
        ("select 1 from users where exists (select 1 from orders where user_id = score and totl = 1)", &["totl"]),
        ("select x from (select nmae as x from users) t", &["nmae"]),
        ("with c as (select nmae from users) select whatever from c", &["nmae"]),
        ("insert into orders (id) select totl from users", &["totl"]),
        ("select coalesce(nmae, 'x'), cast(scor as int) from users", &["nmae", "scor"]),
        ("(select nmae from users) union (select id from orders)", &["nmae"]),
        ("select sum(scor) over (partition by nmae) from users", &["scor", "nmae"]),
    ] {
        let mut names = found(&fx, CONSOLE, sql, Some("postgresql"))
            .into_iter()
            .map(|(code, text)| {
                assert_eq!(code, "unknown-column", "{sql}");
                text.trim_matches('"').to_owned()
            })
            .collect::<Vec<_>>();
        names.sort();
        let mut want = want.to_vec();
        want.sort();
        assert_eq!(names, want, "{sql}");
    }
}

#[test]
fn unqualified_columns_stay_silent_when_unsure() {
    let fx = setup_buffer(&[LIVE]);
    for sql in [
        "select x from (select id as x from users) t",
        "select whatever from users, (select 1 as whatever) t",
        "select whatever from users join lateral (select 1 as whatever) t on true",
        "select n from users, generate_series(1, 2) n",
        "with c as (select 1 as x) select x from c, users",
        "select score as s, count(*) from users group by s order by s",
        "select users, u from users u",
        "select current_date, current_user, now(), true, null, ctid from users",
        "select extract(year from user_name), interval '1 day', cast(id as varchar) from users",
        "select rank() over w from users window w as (order by id)",
        "select make_interval(days => 10) from users",
        "select whatever from users u(whatever, b), orders",
        "insert into users (id) values (default)",
        "select id from users where score = (select max(total) from orders where user_id = user_name)",
        "select lower(user_name) from users order by lower",
        "create temp table scratch (a int); select a from scratch; select zzz from scratch",
        "create table made as select id as x from users; select x from made",
        "select (user_name).part from users",
        "select id from users where ${cond} and foo = 1",
        "select unknown_thing from other.table_here",
    ] {
        assert_eq!(found(&fx, CONSOLE, sql, Some("postgresql")), [], "{sql}");
    }
    for (dialect, sql) in [
        (
            "mysql",
            "select sql_calc_found_rows id from users where user_name = \"abc\"",
        ),
        (
            "mysql",
            "select timestampdiff(minute, id, score) from users",
        ),
        (
            "mysql",
            "insert into users (id) values (1) on duplicate key update score = values(score)",
        ),
        ("sqlserver", "select total = id from users"),
        ("sqlserver", "update u set score = 1 from users u"),
        (
            "sqlserver",
            "select datediff(day, id, score), convert(int, id), @x, @@rowcount from users",
        ),
        ("oracle", "select sysdate, rownum, level from users"),
        ("sqlite", "select rowid, \"nope\" from users"),
    ] {
        assert_eq!(found(&fx, CONSOLE, sql, Some(dialect)), [], "{sql}");
    }
}

const V1: (&str, &str) = (
    "/p/src/main/resources/db/migration/V1__init.sql",
    "create table users (id bigint primary key, user_name text);
create index i on users (user_name);
create table orders (id bigint, user_id bigint references users (id));",
);
const V2: (&str, &str) = (
    "/p/src/main/resources/db/migration/V2__more.sql",
    "alter table users add column nick text;",
);

#[test]
fn migrations_are_the_schema_without_a_connection() {
    let bad = "select u.nmae, nick from users u; select totl from orders; select * from userz;";
    let fx = setup_buffer(&[V1, V2]);
    let names = [
        ("unknown-column", "nmae".to_owned()),
        ("unknown-column", "totl".to_owned()),
        ("unknown-table", "userz".to_owned()),
    ];
    assert_eq!(found(&fx, CONSOLE, bad, None), names);
    let (schema, problems) =
        sql_buffer::sql_diagnostics(&fx.db, std::path::Path::new(CONSOLE), bad, None);
    assert_eq!(schema, sql_buffer::SqlSchema::Migrations);
    assert!(problems
        .iter()
        .all(|problem| problem.severity == crate::Severity::Warning));
    // 正在写的迁移：缓冲区里建的算有
    let text = "alter table users add x int; create table fresh (a int);
        insert into fresh (a) values (1); update users set x = 1; update users set y = 1;";
    let found_in = |path: &str| found(&fx, path, text, None);
    let y = [("unknown-column", "y".to_owned())];
    assert_eq!(found_in("/p/src/main/resources/db/migration/V3__x.sql"), y);
    // 库建的表
    let library = "select * from spring_session; select * from batch_job_instance; select * from qrtz_locks; select * from users_aud";
    assert_eq!(found(&fx, CONSOLE, library, None), []);
}

#[test]
fn incomplete_migrations_stay_silent() {
    let bad = "select u.nmae from users u; select * from userz;";
    for (path, text) in [
        (
            "/p/src/main/resources/db/migration/V3__x.sql",
            "do $$ begin execute 'create table ' || n; end $$;",
        ),
        (
            "/p/src/main/resources/db/migration/V3__x.sql",
            "create table ${prefix}things (id int);",
        ),
        (
            "/p/src/main/resources/db/migration/V3__x.sql",
            "alter table legacy add x int;",
        ),
        (
            "/p/src/main/resources/db/changelog/changes.sql",
            "create table a (id int);",
        ),
        (
            "/p/src/main/resources/application.properties",
            "spring.jpa.hibernate.ddl-auto=update",
        ),
        (
            "/p/src/main/resources/application-dev.yml",
            "spring:\n  jpa:\n    hibernate:\n      ddl-auto: create-drop\n",
        ),
        (
            "/p/src/main/resources/application.properties",
            "spring.flyway.baseline-on-migrate=true",
        ),
        (
            "/p/src/main/resources/application.properties",
            "spring.flyway.locations=classpath:db/migration,classpath:db/extra",
        ),
        (
            "/p/src/main/resources/application.properties",
            "a.datasource.url=jdbc:x\nb.datasource.url=jdbc:y",
        ),
    ] {
        let fx = setup_buffer(&[V1, V2, (path, text)]);
        assert_eq!(found(&fx, CONSOLE, bad, None), [], "{path}: {text}");
    }
    let ok = "spring.jpa.hibernate.ddl-auto=validate\nspring.flyway.locations=classpath:/db/migration/{vendor}";
    let fx = setup_buffer(&[V1, V2, ("/p/src/main/resources/application.properties", ok)]);
    assert_eq!(found(&fx, CONSOLE, bad, None).len(), 2);
    let java =
        "package app; class V9__x extends org.flywaydb.core.api.migration.BaseJavaMigration {}";
    let (fx, _) = setup(java, &[V1, V2]);
    assert_eq!(found(&fx, CONSOLE, bad, None), []);
}

#[test]
fn entities_count_as_definitions_without_a_connection() {
    let java = "package app; import jakarta.persistence.*;
@Entity @Table(name = \"accounts\") class Account { String displayName; Object owner; @Column(name = \"legacy_no\") int no; }
class Setup { String sql = \"create table made_in_java (id int)\"; }";
    let (fx, _) = setup(java, &[V1]);
    let sql =
        "select display_name, owner_id, legacy_no from accounts; select * from accounts_roles;
        select * from made_in_java; select * from missing;";
    assert_eq!(
        found(&fx, CONSOLE, sql, None),
        [("unknown-table", "missing".to_owned())]
    );
}

#[test]
fn several_data_sources_do_not_matter_for_a_connected_buffer() {
    let two = (
        "/p/src/main/resources/application.properties",
        "spring.datasource.url=jdbc:postgresql:a\napp.orders.datasource.url=jdbc:mysql:b\n",
    );
    let fx = setup_buffer(&[LIVE, two]);
    let names = found(&fx, CONSOLE, "select * from userz", None);
    assert_eq!(names, [("unknown-table", "userz".to_owned())]);
}

#[test]
fn unfinished_operators_do_not_panic() {
    for text in [
        "select a div",
        "select a match",
        "select a regexp ;",
        "'",
        "\"",
        "$$",
        "/*",
        "[",
        "create",
        "with",
        "(",
        "q'",
        "${",
        ":",
        "\\",
    ] {
        for dialect in [
            None,
            Some("mysql"),
            Some("sqlite"),
            Some("oracle"),
            Some("sqlserver"),
            Some("postgresql"),
            Some("h2"),
        ] {
            syntax(text, dialect);
        }
    }
}

#[test]
fn undeclared_native_parameters() {
    let declared = |names: &[&str]| {
        names
            .iter()
            .map(|name| super::source::QueryParam {
                name: (*name).to_owned(),
                ty: hir::Ty::Unknown,
            })
            .collect::<Vec<_>>()
    };
    for (text, names, want) in [
        ("select 1 where a = :idd", &["id"][..], Some(":idd")),
        ("select 1 where a = ?2", &["id"], Some("?2")),
        ("select 1 where a = :id and b = ?1 and c = ?", &["id"], None),
        (
            "select a::int, ':x', :#{#id} where a = :id -- :y",
            &["id"],
            None,
        ),
        ("select a\\:\\:int, a \\:b", &["id"], None),
        ("select 1 where a = :idd", &["id", ""], None),
    ] {
        let found = super::sql_parse::undeclared_param(text, &declared(names));
        assert_eq!(found.map(|(range, _)| &text[range]), want, "{text}");
    }
}
