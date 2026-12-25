use hql_syntax::{validate, Limit, ValidationError};

#[test]
fn recognizes_hibernate_statements() {
    for query in [
        "select 1",
        "select 1 where 1 = 1",
        "select a.id from AppUser a where a.name like :name",
        "select from",
        "from AppUser a where a.id = ?",
        "from AppUser a where a.id = ?1 and a.name = :name",
        "from AppUser a select a.id",
        "delete AppUser a where a.id = :id",
        "(select 1) union (select 2)",
        "with c as (select a.id as id from AppUser a) select c.id from c",
        "select cast(a.id as java.lang.String) from AppUser a",
        "select row_number() over (partition by a.name order by a.id) from AppUser a",
        "select a.id id from AppUser a order by id",
        "select a.id from AppUser a order by a.name nulls first",
        "select '😀'",
        "select a from AppUser a where a.name = '😀' and a.id = : id",
    ] {
        assert_eq!(validate(query), Ok(()), "{query}");
    }
}

#[test]
fn rejects_malformed_statements() {
    for query in [
        "select from AppUser a",
        "select 1;",
        "select 1 @",
        "select 'él' @",
        "select 'é' xyz garbage",
        "from AppUser a where a.id = 1 garbage",
        "from AppUser a -- comment",
        "select a.id from AppUser a where (a.id = 1",
    ] {
        assert!(
            matches!(validate(query), Err(ValidationError::Syntax(_))),
            "{query}"
        );
    }
}

#[test]
fn reports_byte_spans_for_lexer_parser_and_eof_errors() {
    for (query, bad_text) in [
        ("select '😀' ;", ";"),
        ("select '😀' from AppUser a\nwhere a.id = 1 œuf", "œuf"),
        ("select 'é' 😀", "😀"),
        ("select 'é' from AppUser a where a.id =", ""),
        ("select 'unterminated", "'"),
        ("", ""),
    ] {
        let Err(ValidationError::Syntax(error)) = validate(query) else {
            panic!("expected syntax error for {query:?}");
        };
        let start = query.rfind(bad_text).unwrap();
        assert_eq!(error.span, start..start + bad_text.len(), "{query}");
        assert!(!error.message.is_empty());
    }
}

#[test]
fn applies_limits_before_recursive_parsing() {
    let stack = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(|| {
            for (query, limit) in [
                (format!("select '{}'", "x".repeat(32_768)), Limit::Input),
                (
                    format!("select {}1{}", "(".repeat(512), ")".repeat(512)),
                    Limit::Nesting,
                ),
                (
                    format!("select 1 where {}true", "not ".repeat(128)),
                    Limit::Nesting,
                ),
                (
                    format!(
                        "select 1 where {}true{}",
                        "not not not (".repeat(6),
                        ")".repeat(6)
                    ),
                    Limit::Nesting,
                ),
                (
                    format!(
                        "select {}1{}",
                        "case when true then ".repeat(64),
                        " end".repeat(64)
                    ),
                    Limit::Nesting,
                ),
                (format!("select a[0]{}", ".a[0]".repeat(32)), Limit::Nesting),
                (format!("select {}1", "1, ".repeat(512)), Limit::Tokens),
            ] {
                assert_eq!(validate(&query), Err(ValidationError::Limit(limit)));
            }
            let grouped = format!("select {}1{}", "(".repeat(8), ")".repeat(8));
            assert_eq!(validate(&grouped), Ok(()));
            let subqueries = format!("{}select 1{}", "select (".repeat(8), ")".repeat(8));
            assert_eq!(validate(&subqueries), Ok(()));
            let cases = format!(
                "select {}1{}",
                "case when true then ".repeat(8),
                " end".repeat(8)
            );
            assert_eq!(validate(&cases), Ok(()));
        })
        .unwrap();
    stack.join().unwrap();
}

#[test]
fn nesting_like_text_in_literals_and_comments_is_ignored() {
    let fake_query = format!("{}{}", "(".repeat(100), "case not [ ".repeat(100));
    let query = format!("select '{fake_query}' /* {fake_query} */");
    assert_eq!(validate(&query), Ok(()));
}
