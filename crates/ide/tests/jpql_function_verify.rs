use base_db::SourceRootKind;
use ide::{AnalysisHost, Change, DiagnosticsConfig, FileChange, FileId, FileKind};

#[allow(clippy::type_complexity)]
const CASES: &[(&str, &str, Option<(&str, &str)>)] = &[
    ("cte_root", "with r as materialized (select u.id as id from User u) select r.id from r r", None),
    ("cte_physical_attribute", "with r as (select u.bogus as id from User u) select r.id from r r", Some(("bogus", "unknown persistent attribute"))),
    ("derived_physical_attribute", "select d.id from (select u.bogus as id from User u) d", Some(("bogus", "unknown persistent attribute"))),
    ("derived_opaque_attribute", "select d.id from (select u.id as id from User u) d", None),
    ("cte_nested", "select u from User u where exists (with r as (select b.id as id from User b) select r.id from r r)", None),
    ("cte_chain", "with r as (select u.id as id from User u), s as (select r.id as id from r r) select s.id from s s", None),
    ("lateral_root", "select u from User u join lateral (select b.id as id from User b where b.id = u.id) l where l.id = u.id", None),
    ("derived_duplicate_alias", "select u from User u join lateral (select b.id as id from User b) u", Some(("u", "duplicate identification variable"))),
    ("spaced_named_type", "from User u where u.id = : flag", Some((": flag", "compare"))),
    (
        "bad_projection",
        "select lower(u.id) from User u",
        Some(("u.id", "string")),
    ),
    (
        "bad_nested_argument",
        "select lower(length(u.name)) from User u",
        Some(("length(u.name)", "string")),
    ),
    (
        "bad_left_return",
        "from User u where lower(trim(u.name)) = true",
        Some(("true", "compare")),
    ),
    (
        "bad_right_return",
        "from User u where u.active = upper(u.name)",
        Some(("upper(u.name)", "compare")),
    ),
    (
        "bad_in_return",
        "from User u where u.active in (true, lower(u.name))",
        Some(("lower(u.name)", "IN expects")),
    ),
    (
        "bad_like_return",
        "from User u where length(u.name) like '1'",
        Some(("length(u.name)", "LIKE requires")),
    ),
    (
        "empty_lower",
        "select lower() from User u",
        Some(("lower", "argument")),
    ),
    (
        "bad_upper_arity",
        "select upper(u.name, u.name) from User u",
        Some(("upper", "argument")),
    ),
    (
        "bad_trim_input",
        "select trim(leading from u.id) from User u",
        Some(("u.id", "string")),
    ),
    (
        "bad_avg_input",
        "select avg(distinct u.name) from User u",
        Some(("u.name", "numeric")),
    ),
    (
        "bad_sum_arity",
        "select sum(u.id, u.id) from User u",
        Some(("sum", "argument")),
    ),
    (
        "bad_sum_result",
        "from User u group by u.name having sum(u.id) = '4'",
        Some(("'4'", "compare")),
    ),
    ("sum_conversion", "select sum(u.active) from User u", None),
    (
        "bad_abs_input",
        "select abs(:flag) from User u",
        Some((":flag", "numeric")),
    ),
    (
        "bad_count_result",
        "from User u group by u.name having count(*) = '4'",
        Some(("'4'", "compare")),
    ),
    (
        "bad_min_result",
        "from User u group by u.name having min(u.name) = true",
        Some(("true", "compare")),
    ),
    (
        "bad_coalesce_result",
        "from User u where coalesce(null, u.name, 'x') = false",
        Some(("false", "compare")),
    ),
    (
        "valid_nested",
        "from User u where LOWER(trim(both ',' from u.name)) = upper(:text)",
        None,
    ),
    (
        "valid_parameters",
        "from User u where length(:text) = :id",
        None,
    ),
    (
        "valid_parenthesized",
        "select length((u.name)) from User u",
        None,
    ),
    (
        "bad_grouped_return",
        "from User u where (upper(u.name)) = false",
        Some(("false", "compare")),
    ),
    (
        "valid_aggregate",
        "select count(u), sum(u.id), avg(distinct u.id), max(u.name) from User u",
        None,
    ),
    (
        "valid_count_tuple",
        "select count(distinct u.id, u.name) from User u",
        None,
    ),
    (
        "valid_arithmetic",
        "from User u where length(u.name) + 1 = u.id",
        None,
    ),
    (
        "complex_argument",
        "select lower(case when u.active then u.name else 'anonymous' end) from User u",
        None,
    ),
    (
        "mixed_coalesce",
        "from User u where coalesce(u.name, u.id) = 1",
        None,
    ),
    (
        "empty_coalesce",
        "select coalesce() from User u",
        Some(("coalesce", "argument")),
    ),
    (
        "invalid_coalesce_separator",
        "select coalesce(u.name,) from User u",
        Some((")", "no viable alternative")),
    ),
    (
        "bad_between",
        "from User u where u.active between 1 and 5",
        Some(("1", "BETWEEN expects")),
    ),
    (
        "bad_between_upper",
        "from User u where u.id not between 1 and 'x'",
        Some(("'x'", "BETWEEN expects")),
    ),
    (
        "good_between",
        "from User u where u.id between length(u.name) and 50",
        None,
    ),
    (
        "bad_in_subquery",
        "from User u where u.active in (select b.name from User b)",
        Some(("b.name", "IN expects")),
    ),
    (
        "bad_scalar_subquery",
        "from User u where u.active = (select count(b) from User b)",
        Some(("(select count(b) from User b)", "compare")),
    ),
    (
        "good_scalar_subquery",
        "from User u where u.id = (select count(b) from User b)",
        None,
    ),
    (
        "bad_boolean_predicate",
        "from User u where u.name",
        Some(("u.name", "boolean predicate")),
    ),
    (
        "bad_boolean_and",
        "from User u where u.active and u.id",
        Some(("u.id", "boolean predicate")),
    ),
    (
        "enum_is_not_a_predicate",
        "select u from User u where u.name = ?1 and u.scope",
        Some(("u.scope", "expected a boolean predicate; found enum")),
    ),
    (
        "enum_comparison_is_a_predicate",
        "select u from User u where u.name = ?1 and u.scope = ?2",
        None,
    ),
    (
        "enum_names_are_strings",
        "from User u where u.scope = 'PUBLIC' or 'PRIVATE' <> u.scope or u.scope in ('PUBLIC', 'PRIVATE')",
        None,
    ),
    (
        "enum_ordinals_are_numbers",
        "from User u where u.scope between 0 and 1",
        None,
    ),
    (
        "enum_against_string_attribute",
        "from User u where u.scope = u.name",
        Some(("u.name", "cannot compare enum and string")),
    ),
    (
        "good_boolean_predicate",
        "from User u where (u.active) and u.id between 1 and 5",
        None,
    ),
    (
        "bad_distinct_type",
        "from User u where u.active is distinct from u.name",
        Some(("u.name", "compare")),
    ),
    (
        "bad_cast_type",
        "from User u where cast(u.active as String) = false",
        Some(("false", "compare")),
    ),
    (
        "bad_nested_case_result",
        "from User u where u.active = case when u.active then case when u.active then 1 else 2 end else 0 end",
        Some(("case when u.active then case when u.active then 1 else 2 end else 0 end", "compare")),
    ),
    (
        "bad_extract_input",
        "select extract(year from u.name) from User u",
        Some(("u.name", "temporal")),
    ),
    (
        "valid_extract",
        "select extract(year from current_date) from User u",
        None,
    ),
    (
        "bad_in_scalar",
        "from User u where u.name in 'x'",
        Some(("'x'", "collection")),
    ),
    (
        "subtraction_without_whitespace",
        "from User u where length(u.name)--1 > 1",
        None,
    ),
    (
        "double_quoted_string",
        "from User u where u.name = \"abc\"",
        None,
    ),
    (
        "jdbc_timestamp",
        "from User u where current_timestamp > {ts '2025-12-21 00:00:00'}",
        None,
    ),
    (
        "bad_treat_path",
        "select treat(u as User).nmae from User u",
        Some(("nmae", "persistent attribute")),
    ),
    (
        "valid_treat_path",
        "select treat(u as User).name from User u",
        None,
    ),
    (
        "missing_distinct_projection",
        "select distinct from User u",
        Some(("distinct", "expression")),
    ),
    ("unbound_projection", "select distinct u", Some(("u", "unknown identification variable"))),
    ("valid_position", "select position('x' in u.name) from User u", None),
    ("bad_position", "select position(1 in u.name) from User u", Some(("1", "string"))),
    (
        "missing_not_predicate",
        "select u from User u where not",
        Some(("not", "predicate")),
    ),
    (
        "single_coalesce",
        "select coalesce(u.name) from User u",
        None,
    ),
    (
        "unknown_coalesce",
        "from User u where coalesce(u.name, function('vendor', u.id)) = true",
        None,
    ),
    (
        "unknown_result",
        "from User u where a_custom(u.name) = true",
        None,
    ),
    (
        "custom_lower",
        "from User u where function('lower', u.id, u.id) = true",
        None,
    ),
    (
        "unknown_argument",
        "select upper(function('vendor', u.id)) from User u",
        None,
    ),
    (
        "qualified_custom_lower",
        "select vendor.lower(u.id, u.id) from User u",
        None,
    ),
    (
        "constructor_named_lower",
        "select new Lower(u.id, u.id) from User u",
        None,
    ),
    (
        "concat_conversion",
        "select concat(u.name, u.id, 'x') from User u",
        None,
    ),
];

#[test]
fn diagnoses_only_provable_jpql_function_type_errors() {
    let mut source = String::from(
        "package app;\nimport org.springframework.data.jpa.repository.Query;\n\
         @jakarta.persistence.Entity class User { enum Scope { PUBLIC, PRIVATE } long id; boolean active; String name; Scope scope; }\n\
         interface Queries {\n",
    );
    for (name, query, _) in CASES {
        let params = match *name {
            "bad_abs_input" | "spaced_named_type" => "boolean flag",
            "valid_nested" => "String text",
            "valid_parameters" => "String text, long id",
            "enum_is_not_a_predicate" | "enum_comparison_is_a_predicate" => {
                "String name, User.Scope scope"
            }
            _ => "",
        };
        source.push_str(&format!(
            "    @Query(\"{}\") Object {name}({params});\n",
            query.replace('"', "\\\"")
        ));
    }
    source.push('}');
    let kind = FileKind::Workspace {
        module: None,
        root: SourceRootKind::Main,
    };
    let files = [
        ("/app/Queries.java", source.as_str()),
        ("/java/lang/String.java", "package java.lang; public final class String {}"),
        ("/jakarta/persistence/Entity.java", "package jakarta.persistence; public @interface Entity { String name() default \"\"; }"),
        ("/org/springframework/data/jpa/repository/Query.java", "package org.springframework.data.jpa.repository; public @interface Query { String value(); }"),
    ];
    let mut host = AnalysisHost::new();
    host.apply_change(Change {
        files: files
            .into_iter()
            .enumerate()
            .map(|(index, (path, text))| {
                (
                    FileId(index as u32),
                    Some(FileChange::at_path(path, text.into(), kind)),
                )
            })
            .collect(),
        ..Change::default()
    });
    let diagnostics = host
        .analysis()
        .diagnostics(FileId(0), &DiagnosticsConfig::default())
        .unwrap();
    let mut by_line = std::collections::BTreeMap::new();
    for diagnostic in &diagnostics {
        if let Some(message) = diagnostic.message.strip_prefix("JPQL: ") {
            let start = usize::from(diagnostic.range.start());
            let line = source[..start]
                .bytes()
                .filter(|&byte| byte == b'\n')
                .count();
            by_line
                .entry(line)
                .or_insert_with(Vec::new)
                .push((&source[diagnostic.range], message));
        }
    }
    let mut errors = Vec::new();
    for (index, (name, _, expected)) in CASES.iter().enumerate() {
        let actual = by_line.remove(&(index + 4)).unwrap_or_default();
        let matched = match (expected, actual.as_slice()) {
            (None, []) => true,
            (Some((text, message)), [(actual_text, actual_message)]) => {
                text == actual_text && actual_message.contains(message)
            }
            _ => false,
        };
        if !matched {
            errors.push(format!("{name}: expected {expected:?}, found {actual:?}"));
        }
    }
    assert!(
        errors.is_empty() && by_line.is_empty(),
        "{}\nUnexpected lines: {by_line:?}",
        errors.join("\n")
    );
}
