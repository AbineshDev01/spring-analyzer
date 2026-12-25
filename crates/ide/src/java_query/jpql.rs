use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use base_db::{Db, SourceFile};
use hir::{ClassId, Ty};

use super::{
    identifier_token, is_keyword, jpql_types, lex, schema, source::QueryParam, Dialect, Token,
};

#[derive(Default)]
struct Scope {
    parent: Option<usize>,
    aliases: BTreeMap<String, Option<Ty>>,
    ctes: BTreeSet<String>,
    results: BTreeSet<String>,
    in_from: bool,
    in_select: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn semantic_problem(
    db: &dyn Db,
    file: SourceFile,
    text: &str,
    params: Option<&[QueryParam]>,
    positional_expression: bool,
    synthetic_bindings: &[usize],
    templated_entities: &[usize],
    domain: Option<&Ty>,
    like_bindings: &[usize],
) -> Option<(Range<usize>, String)> {
    let tokens = lex(text, Dialect::Jpql)
        .into_iter()
        .filter(|token| !token.word.starts_with("/*"))
        .collect::<Vec<_>>();
    if let [statement, keyword] = tokens.as_slice() {
        if is(statement.word, &["select", "delete"]) && is(keyword.word, &["from"]) {
            return Some(problem(keyword, "expected an entity after FROM"));
        }
    }
    if let [.., clause, not] = tokens.as_slice() {
        if is(clause.word, &["where", "having", "on", "and", "or"]) && is(not.word, &["not"]) {
            return Some(problem(not, "expected a predicate after NOT"));
        }
    }
    if let Some(problem) =
        parameter_problem(&tokens, params, positional_expression, synthetic_bindings)
    {
        return Some(problem);
    }

    if tokens
        .first()
        .is_some_and(|token| is(token.word, &["insert"]))
    {
        return None;
    }
    let mut scopes = vec![Scope::default()];
    let mut token_scopes = Vec::with_capacity(tokens.len());
    let mut nesting = Vec::new();
    let mut scope = 0;
    for (index, token) in tokens.iter().enumerate() {
        token_scopes.push((scope, nesting.last().copied().unwrap_or(false)));
        if token.word == "(" {
            let subquery = tokens
                .get(index + 1)
                .is_some_and(|next| is(next.word, &["select", "from", "with"]));
            nesting.push(!subquery);
            if subquery {
                scopes.push(Scope {
                    parent: Some(scope),
                    ..Scope::default()
                });
                scope = scopes.len() - 1;
            }
        } else if token.word == ")" && nesting.pop() == Some(false) {
            scope = scopes[scope].parent.unwrap_or_default();
        } else if !nesting.last().copied().unwrap_or(false)
            && is(token.word, &["union", "intersect", "except"])
            && !qualified(&tokens, index)
            && tokens[index + 1..]
                .iter()
                .find(|next| !is(next.word, &["all", "distinct"]))
                .is_some_and(|next| is(next.word, &["select", "from", "("]))
        {
            scopes.push(Scope {
                parent: scopes[scope].parent,
                ..Scope::default()
            });
            scope = scopes.len() - 1;
        }
    }

    let mut entities = schema::entities(db, file);
    let mut declarations = BTreeSet::new();
    let mut order_by = BTreeMap::new();
    let mut joins = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if !is(token.word, &["with"]) || index > 0 && tokens[index - 1].word != "(" {
            continue;
        }
        let (scope, _) = token_scopes[index];
        declarations.insert(index);
        let mut name = index + 1;
        while tokens
            .get(name + 1)
            .is_some_and(|token| is(token.word, &["as"]))
        {
            let mut open = name + 2;
            if tokens
                .get(open)
                .is_some_and(|token| is(token.word, &["not"]))
            {
                open += 1;
            }
            if tokens
                .get(open)
                .is_some_and(|token| is(token.word, &["materialized"]))
            {
                open += 1;
            }
            if !tokens.get(open).is_some_and(|token| token.word == "(") {
                break;
            }
            let end = after_paren(&tokens, open);
            declarations.extend(name..open);
            scopes[scope]
                .ctes
                .insert(schema::identifier(tokens[name].word).to_ascii_lowercase());
            if !tokens.get(end).is_some_and(|token| token.word == ",") {
                break;
            }
            name = end + 1;
        }
    }
    for (index, token) in tokens.iter().enumerate() {
        let (scope, in_expression) = token_scopes[index];
        let word = token.word;
        if in_expression
            || declarations.contains(&index)
            || qualified(&tokens, index)
            || is(word, &["from"])
                && index > 1
                && is(tokens[index - 1].word, &["distinct"])
                && !is(tokens[index - 2].word, &["select"])
        {
            continue;
        }
        if is(
            word,
            &["from", "where", "group", "having", "order", "set", "select"],
        ) {
            scopes[scope].in_from = false;
            scopes[scope].in_select = is(word, &["select"]);
        }
        if is(word, &["order"]) {
            order_by.insert(scope, index);
        }
        if is(word, &["as"]) && !scopes[scope].in_from {
            if let Some(next) = tokens
                .get(index + 1)
                .filter(|next| identifier_token(next.word))
            {
                declarations.insert(index + 1);
                scopes[scope]
                    .results
                    .insert(schema::identifier(next.word).to_ascii_lowercase());
            }
        }
        if scopes[scope].in_select
            && identifier_token(word)
            && !reserved(word)
            && tokens
                .get(index + 1)
                .is_some_and(|next| is(next.word, &[",", "from"]))
            && index > 0
            && (tokens[index - 1].word == ")"
                || tokens[index - 1].word.starts_with('\'')
                || identifier_token(tokens[index - 1].word) && !reserved(tokens[index - 1].word))
        {
            declarations.insert(index);
            scopes[scope]
                .results
                .insert(schema::identifier(word).to_ascii_lowercase());
        }
        let join = is(word, &["join"]);
        if !join
            && !is(word, &["from", "update", "into"])
            && !(is(word, &["delete"])
                && tokens
                    .get(index + 1)
                    .is_some_and(|next| !is(next.word, &["from"])))
            && !(word == "," && scopes[scope].in_from)
        {
            continue;
        }
        if !join {
            scopes[scope].in_from = is(word, &["from", ","]);
        }
        let mut start = index + 1;
        if join
            && tokens.get(start).is_some_and(|token| {
                is(token.word, &["fetch"])
                    || is(token.word, &["lateral"])
                        && tokens.get(start + 1).is_some_and(|next| next.word == "(")
            })
        {
            declarations.insert(start);
            start += 1;
        }
        let derived = tokens.get(start).is_some_and(|token| token.word == "(");
        let end = if derived {
            after_paren(&tokens, start)
        } else {
            path_end(&tokens, start)
        };
        if start == end {
            continue;
        }
        if !derived {
            declarations.extend(start..end);
        }
        let mut alias_at = end;
        if tokens
            .get(alias_at)
            .is_some_and(|token| is(token.word, &["as"]))
        {
            declarations.insert(alias_at);
            alias_at += 1;
        }
        let alias = tokens
            .get(alias_at)
            .filter(|token| identifier_token(token.word) && !reserved(token.word));
        let name = if derived {
            String::new()
        } else {
            path(&tokens[start..end])
        };
        let cte = end == start + 1
            && std::iter::successors(Some(scope), |&scope| scopes[scope].parent)
                .any(|scope| scopes[scope].ctes.contains(&name.to_ascii_lowercase()));
        if !derived
            && !cte
            && entity_type(db, &entities, &name).is_none()
            && (join || scopes[scope].parent.is_none() || end == start + 1)
        {
            if let Some(class) = schema::dependency_entity(db, file, &name) {
                entities.insert(name.clone(), class);
            }
        }
        let alias_name = alias.map(|token| {
            declarations.insert(alias_at);
            schema::identifier(token.word).to_ascii_lowercase()
        });
        if !derived
            && !cte
            && (join
                || scopes[scope].parent.is_some()
                    && end > start + 1
                    && entity_type(db, &entities, &name).is_none())
        {
            joins.push((scope, start, end, alias_name));
        } else {
            let is_template = templated_entities.contains(&tokens[start].start);
            let ty = if derived || cte {
                None
            } else if is_template {
                domain.cloned()
            } else {
                entity_type(db, &entities, &name)
            };
            if ty.is_none() && !entities.is_empty() && !is_template && !derived && !cte {
                return Some((
                    tokens[start].start..tokens[end - 1].end,
                    format!("unknown entity `{name}`"),
                ));
            }
            if let Some(alias) = alias_name {
                if scopes[scope].aliases.insert(alias.clone(), ty).is_some() {
                    return Some(problem(
                        &tokens[alias_at],
                        format!("duplicate identification variable `{alias}`"),
                    ));
                }
            } else {
                scopes[scope].aliases.insert(format!("@{index}"), ty);
            }
        }
    }

    for (scope, start, end, alias) in joins {
        let name = path(&tokens[start..end]);
        let ty = if let Some(ty) = entity_type(db, &entities, &name) {
            Some(ty)
        } else {
            match resolve(
                db,
                &scopes,
                scope,
                &tokens[start..end],
                !entities.is_empty(),
            ) {
                Ok(ty) => ty,
                Err(problem) => return Some(problem),
            }
        };
        if let Some(alias) = alias {
            if scopes[scope].aliases.insert(alias.clone(), ty).is_some() {
                return Some(problem(
                    &tokens[start],
                    format!("duplicate identification variable `{alias}`"),
                ));
            }
        }
    }
    for (index, token) in tokens.iter().enumerate() {
        if is(token.word, &["distinct"])
            && index > 0
            && is(tokens[index - 1].word, &["select"])
            && tokens
                .get(index + 1)
                .is_some_and(|next| is(next.word, &["from"]))
            && resolve(
                db,
                &scopes,
                token_scopes[index].0,
                &tokens[index..index + 1],
                false,
            )
            .ok()
            .flatten()
            .is_none()
        {
            return Some(problem(
                token,
                "expected a SELECT expression after DISTINCT",
            ));
        }
        if declarations.contains(&index)
            || qualified(&tokens, index)
            || token.hidden
            || reserved(token.word) && !is(token.word, &["treat"])
            || !identifier_token(token.word)
        {
            continue;
        }
        let end = path_end(&tokens, index);
        let (scope, _) = token_scopes[index];
        let prev = index.checked_sub(1).map(|index| tokens[index].word);
        if is(token.word, &["treat"]) && tokens.get(end).is_some_and(|next| next.word == "(") {
            let target = path_end(&tokens, end + 1);
            if tokens
                .get(target)
                .is_some_and(|next| is(next.word, &["as"]))
            {
                let close = path_end(&tokens, target + 1);
                if tokens.get(close).is_some_and(|next| next.word == ")")
                    && tokens.get(close + 1).is_some_and(|next| next.word == ".")
                {
                    let entity = path(&tokens[target + 1..close]);
                    let ty = entity_type(db, &entities, &entity);
                    let end = path_end(&tokens, close + 2);
                    if let Err(issue) = resolve_attributes(db, ty, &tokens[close + 2..end]) {
                        return Some(issue);
                    }
                }
            }
        }
        if tokens.get(end).is_some_and(|next| next.word == "(")
            || prev.is_some_and(|word| is(word, &["new", "as"]))
            || prev == Some("{") && is(token.word, &["d", "t", "ts"])
            || index >= 2
                && tokens[index - 1].word == "("
                && is(tokens[index - 2].word, &["extract"])
                && tokens.get(end).is_some_and(|next| is(next.word, &["from"]))
        {
            continue;
        }
        if prev.is_some_and(|word| matches!(word, "=" | "<>"))
            && entity_type(db, &entities, &path(&tokens[index..end])).is_some()
            || order_by.get(&scope).is_some_and(|start| index > *start)
                && scopes[scope]
                    .results
                    .contains(&token.word.to_ascii_lowercase())
        {
            continue;
        }
        if enum_literal(db, &scopes, scope, &tokens, index) {
            continue;
        }
        if end > index + 2 {
            let class = path(&tokens[index..end - 2]).replace('.', "/");
            if let Some(class) = hir::lookup_class_from(db, Some(file), &class) {
                let constant = &tokens[end - 1];
                let ty = Ty::class(class);
                if hir::class_data(db, class).is_some_and(|data| data.kind == hir::ClassKind::Enum)
                {
                    if !has_enum_constant(db, &ty, constant.word) {
                        return Some(problem(
                            constant,
                            format!("unknown enum constant `{}`", constant.word),
                        ));
                    }
                    continue;
                }
                if hir::all_fields(db, &ty).into_iter().any(|field| {
                    hir::field_data(db, field.id).is_some_and(|data| {
                        data.name == constant.word
                            && data
                                .flags
                                .contains(hir::Modifiers::STATIC | hir::Modifiers::FINAL)
                    })
                }) {
                    continue;
                }
            }
        }
        if scopes[scope].parent.is_none() && scopes[scope].aliases.is_empty() {
            return Some(problem(
                token,
                format!(
                    "unknown identification variable or attribute `{}`",
                    token.word
                ),
            ));
        }
        if let Err(issue) = resolve(
            db,
            &scopes,
            scope,
            &tokens[index..end],
            !entities.is_empty(),
        ) {
            return Some(issue);
        }
    }
    jpql_types::comparison_problem(
        db,
        &tokens,
        params.unwrap_or_default(),
        like_bindings,
        synthetic_bindings,
        |range| {
            let scope = token_scopes[range.start].0;
            resolve(db, &scopes, scope, &tokens[range], false)
                .ok()
                .flatten()
        },
    )
}

fn resolve(
    db: &dyn Db,
    scopes: &[Scope],
    mut scope: usize,
    tokens: &[Token<'_>],
    check_unknown: bool,
) -> Result<Option<Ty>, (Range<usize>, String)> {
    let first = &tokens[0];
    let name = schema::identifier(first.word);
    let alias = name.to_ascii_lowercase();
    let mut implicit = None;
    let mut has_alias = false;
    let mut has_opaque_alias = false;
    let (ty, start) = loop {
        let aliases = &scopes[scope].aliases;
        if let Some(ty) = aliases.get(&alias) {
            break (ty.clone(), 2);
        }
        has_alias |= !aliases.is_empty();
        has_opaque_alias |= aliases.values().any(|ty| {
            ty.as_ref()
                .is_none_or(|ty| !schema::properties_complete(db, ty))
        });
        if implicit.is_none() {
            let mut matching = aliases
                .values()
                .flatten()
                .filter(|ty| schema::properties(db, ty).contains_key(&name));
            implicit = matching.next().cloned();
            if matching.next().is_some() {
                return Err(problem(
                    first,
                    format!("ambiguous persistent attribute `{name}`"),
                ));
            }
        }
        let Some(parent) = scopes[scope].parent else {
            if let Some(ty) = implicit {
                break (Some(ty), 0);
            }
            if !check_unknown || !has_alias || has_opaque_alias {
                return Ok(None);
            }
            return Err(problem(
                first,
                format!("unknown identification variable or attribute `{name}`"),
            ));
        };
        scope = parent;
    };
    resolve_attributes(db, ty, tokens.get(start..).unwrap_or_default())
}

fn resolve_attributes(
    db: &dyn Db,
    mut ty: Option<Ty>,
    tokens: &[Token<'_>],
) -> Result<Option<Ty>, (Range<usize>, String)> {
    for part in tokens.iter().step_by(2) {
        let Some(receiver) = ty else { break };
        let name = schema::identifier(part.word);
        let Some(property) = schema::properties(db, &receiver).remove(&name) else {
            if !schema::properties_complete(db, &receiver) {
                return Ok(None);
            }
            return Err(problem(
                part,
                format!("unknown persistent attribute `{name}`"),
            ));
        };
        ty = Some(schema::association(db, property));
    }
    Ok(ty)
}

fn enum_literal(
    db: &dyn Db,
    scopes: &[Scope],
    scope: usize,
    tokens: &[Token<'_>],
    index: usize,
) -> bool {
    let Some(end) = enum_context(tokens, index) else {
        return false;
    };
    let Some(mut start) = end.checked_sub(1) else {
        return false;
    };
    if !identifier_token(tokens[start].word) {
        return false;
    }
    while start >= 2 && tokens[start - 1].word == "." && identifier_token(tokens[start - 2].word) {
        start -= 2;
    }
    let Ok(Some(ty)) = resolve(db, scopes, scope, &tokens[start..end], false) else {
        return false;
    };
    has_enum_constant(db, &ty, tokens[index].word)
}

fn enum_context(tokens: &[Token<'_>], index: usize) -> Option<usize> {
    let previous = index.checked_sub(1)?;
    let operator = tokens[previous].word;
    if matches!(operator, "=" | "<" | ">") {
        let mut end = previous;
        while end > 0 && matches!(tokens[end - 1].word, "=" | "!" | "<" | ">") {
            end -= 1;
        }
        return Some(end);
    }
    if is(operator, &["when"]) {
        let case = tokens[..previous]
            .iter()
            .rposition(|token| is(token.word, &["case"]))?;
        return Some(path_end(tokens, case + 1));
    }
    if matches!(operator, "(" | ",") {
        let open = tokens[..index]
            .iter()
            .rposition(|token| matches!(token.word, "(" | ")"))?;
        let in_keyword = open.checked_sub(1)?;
        if tokens[open].word == "(" && is(tokens[in_keyword].word, &["in"]) {
            return Some(
                in_keyword
                    - usize::from(in_keyword > 0 && is(tokens[in_keyword - 1].word, &["not"])),
            );
        }
    }
    None
}

fn has_enum_constant(db: &dyn Db, ty: &Ty, name: &str) -> bool {
    hir::all_fields(db, ty).into_iter().any(|field| {
        hir::field_data(db, field.id)
            .is_some_and(|data| data.is_enum_constant() && data.name == name)
    })
}

fn parameter_problem(
    tokens: &[Token<'_>],
    params: Option<&[QueryParam]>,
    positional_expression: bool,
    synthetic_bindings: &[usize],
) -> Option<(Range<usize>, String)> {
    let mut named = false;
    let mut positional = BTreeSet::new();
    for (index, marker) in tokens.iter().enumerate() {
        if !matches!(marker.word, ":" | "?") || synthetic_bindings.contains(&marker.start) {
            continue;
        }
        let Some(value) = tokens.get(index + 1) else {
            return Some(problem(marker, "expected a parameter name or position"));
        };
        if marker.word == ":" {
            if !positional.is_empty() {
                return Some(problem(
                    marker,
                    "cannot mix named and positional parameters",
                ));
            }
            named = true;
            if !identifier_token(value.word)
                || params.is_some_and(|params| !params.iter().any(|param| param.name == value.word))
            {
                return Some(problem(
                    value,
                    format!("unknown named parameter `:{}`", value.word),
                ));
            }
        } else {
            if named {
                return Some(problem(
                    marker,
                    "cannot mix named and positional parameters",
                ));
            }
            let Ok(position) = value.word.parse::<usize>() else {
                return Some(problem(value, "expected a numeric parameter position"));
            };
            if position == 0 || params.is_some_and(|params| position > params.len()) {
                return Some(problem(
                    value,
                    format!("no bindable parameter at position {position}"),
                ));
            }
            positional.insert(position);
        }
    }
    if let Some(&last) = positional.last().filter(|_| !positional_expression) {
        if last != positional.len() {
            let marker = tokens.iter().find(|token| token.word == "?")?;
            return Some(problem(
                marker,
                "positional parameter numbers must be consecutive from ?1",
            ));
        }
    }
    None
}

fn entity_type(db: &dyn Db, entities: &BTreeMap<String, ClassId>, name: &str) -> Option<Ty> {
    entities
        .get(name)
        .or_else(|| {
            name.contains('.')
                .then(|| name.replace('.', "/"))
                .and_then(|binary| {
                    entities
                        .values()
                        .find(|class| class.binary_name(db) == binary)
                })
        })
        .copied()
        .map(Ty::class)
}

fn after_paren(tokens: &[Token<'_>], open: usize) -> usize {
    let mut depth = 1;
    for (index, token) in tokens.iter().enumerate().skip(open + 1) {
        match token.word {
            "(" => depth += 1,
            ")" => {
                depth -= 1;
                if depth == 0 {
                    return index + 1;
                }
            }
            _ => {}
        }
    }
    tokens.len()
}

pub(super) fn path_end(tokens: &[Token<'_>], start: usize) -> usize {
    if !tokens
        .get(start)
        .is_some_and(|token| identifier_token(token.word))
    {
        return start;
    }
    let mut end = start + 1;
    while tokens.get(end).is_some_and(|token| token.word == ".")
        && tokens
            .get(end + 1)
            .is_some_and(|token| identifier_token(token.word))
    {
        end += 2;
    }
    end
}

fn path(tokens: &[Token<'_>]) -> String {
    tokens
        .iter()
        .map(|token| schema::identifier(token.word))
        .collect()
}

fn qualified(tokens: &[Token<'_>], index: usize) -> bool {
    index
        .checked_sub(1)
        .is_some_and(|index| matches!(tokens[index].word, "." | ":" | "?"))
}

fn reserved(word: &str) -> bool {
    is_keyword(word)
        || is(
            word,
            &[
                "true",
                "false",
                "null",
                "unknown",
                "delete",
                "empty",
                "of",
                "member",
                "escape",
                "leading",
                "trailing",
                "both",
                "for",
                "first",
                "last",
                "nulls",
                "current_date",
                "current_time",
                "current_timestamp",
                "local",
                "date",
                "time",
                "datetime",
                "over",
                "partition",
                "filter",
                "within",
                "intersect",
                "except",
                "all",
                "offset",
                "rows",
                "row",
                "only",
                "next",
                "ties",
                "percent",
            ],
        )
}

fn is(word: &str, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|candidate| word.eq_ignore_ascii_case(candidate))
}

fn problem(token: &Token<'_>, message: impl Into<String>) -> (Range<usize>, String) {
    (token.start..token.end, message.into())
}
