//! Analysis of Spring expression strings in Java sources.

mod analysis;
mod composed;
mod context;
mod highlight;
mod parser;
mod source;
mod types;

pub(crate) use highlight::{expression_highlights, highlight};
pub(crate) use source::closing_delimiter;
pub(crate) use source::diagnostics;
pub(crate) use source::Source as JavaStringSource;

use std::collections::BTreeMap;

use self::{
    analysis::Analysis,
    context::{
        cache_variables, event_variables, expression_words, principal_variables,
        security_context_variables, security_variables, type_names, type_prefix,
    },
    parser::Kind,
    source::{Context, Source},
};

use base_db::{Db, SourceFile};
use hir::{Modifiers, Ty};
use syntax::{SyntaxKind, TextSize};

use crate::{
    beans, CompletionConfig, CompletionItem, CompletionItemKind, CompletionList, HoverResult,
    NavigationTarget, RangeInfo, SymbolKind,
};

const VALUE: &str = "org/springframework/beans/factory/annotation/Value";
const SECURITY: &str = "org/springframework/security/access/prepost/";

pub(crate) fn complete(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
    config: &CompletionConfig,
) -> Option<CompletionList> {
    let root = base_db::parse(db, file).syntax_node();
    let literal = root
        .token_at_offset(offset)
        .find(|token| token.kind() == SyntaxKind::STRING_LITERAL)?;
    let context = source::context(db, file, &literal)?;
    let source = Source::new(&literal)?;
    let position = source.position(offset)?;
    let (start, text, _) = source
        .expressions(&context)
        .into_iter()
        .find(|(start, text, _)| *start <= position && position <= *start + text.len())?;
    let cursor = position - start;
    if let Some((quote, range)) = parser::quoted_bean(text, cursor) {
        let prefix = &text[range.start..cursor];
        let source_range = source.range(start + range.start..start + range.end);
        let items = beans::visible_bean_names(db, file)
            .into_iter()
            .filter_map(|name| {
                let escaped = name.replace(quote, &format!("{quote}{quote}"));
                escaped.starts_with(prefix).then(|| CompletionItem {
                    label: name.to_string(),
                    kind: CompletionItemKind::Symbol(SymbolKind::Field),
                    label_detail: None,
                    detail: Some("Spring bean".to_owned()),
                    lookup: name.to_string(),
                    insert_text: source::encode(&escaped),
                    is_snippet: false,
                    source_range,
                    additional_edits: Vec::new(),
                    deprecated: false,
                    score: 0,
                    resolve: None,
                })
            })
            .take(config.limit)
            .collect();
        return Some(CompletionList {
            items,
            is_incomplete: true,
        });
    }
    let before = text.get(..cursor)?;
    let name_start = before.trim_end_matches(is_identifier_part).len();
    let receiver = &before[..name_start];
    if !parser::outside_quotes(receiver) {
        return None;
    }

    let prefix = &before[name_start..];
    let suffix = &text[cursor..];
    let end = text.len() - suffix.trim_start_matches(is_identifier_part).len();
    let followed_by_paren = text[end..].trim_start().starts_with('(');
    let parsed = parser::parse(before);
    let variables = variables(db, file, &context);
    let analysis = Analysis {
        db,
        file,
        parsed: &parsed,
        root: cache_root(&context, &variables),
        variables,
        budget: 4096.into(),
    };
    let (replace_start, candidates) = if let Some((type_start, type_prefix)) = type_prefix(before) {
        (type_start, type_names(db, file, type_prefix))
    } else if receiver.ends_with(['@', '&']) {
        (
            name_start,
            beans::visible_bean_names(db, file)
                .into_iter()
                .filter(|name| name.starts_with(prefix) && is_unquoted_name(name))
                .map(|name| (name.to_string(), None, "Spring bean".to_owned()))
                .collect(),
        )
    } else if receiver.trim_end().ends_with('.') {
        let target = parsed.nodes.iter().rev().find_map(|node| {
            (node.focus.start == name_start && matches!(node.kind, Kind::Member | Kind::Call))
                .then_some(node.receiver)
                .flatten()
        });
        let types = target.map_or_else(Vec::new, |id| {
            analysis.resolve(id).into_iter().map(|sym| sym.ty).collect()
        });
        let static_access = target.is_some_and(|id| parsed.nodes[id].kind == Kind::Type);
        (
            name_start,
            members(db, &types, prefix, followed_by_paren, static_access)
                .into_iter()
                .map(|((name, params), ty)| (name, params, ty.display(db)))
                .collect(),
        )
    } else {
        (name_start, {
            let mut words = expression_words(
                receiver,
                prefix,
                matches!(context, Context::Security(..)),
                || analysis.variables.clone(),
            );
            if !receiver.trim_end().ends_with('#') {
                let types = analysis
                    .element_scope(&(name_start..cursor), 0)
                    .into_iter()
                    .map(|sym| sym.ty)
                    .collect::<Vec<_>>();
                words.extend(
                    members(db, &types, prefix, followed_by_paren, false)
                        .into_iter()
                        .map(|((name, params), ty)| (name, params, ty.display(db))),
                );
            }
            words
        })
    };
    let replace_end = if replace_start < name_start {
        text.len()
            - suffix
                .trim_start_matches(|ch| ch == '.' || is_identifier_part(ch))
                .len()
    } else {
        end
    };
    let source_range = source.range(start + replace_start..start + replace_end);
    let items = candidates
        .into_iter()
        .take(config.limit)
        .map(|(name, params, detail)| {
            let method = params.is_some();
            let is_snippet = config.snippets
                && !followed_by_paren
                && params.as_deref().is_some_and(|p| p != "()");
            CompletionItem {
                label: name.clone(),
                kind: CompletionItemKind::Symbol(if method {
                    SymbolKind::Method
                } else {
                    SymbolKind::Field
                }),
                label_detail: params,
                detail: Some(detail),
                lookup: name.clone(),
                insert_text: if is_snippet {
                    format!("{name}($0)")
                } else if method && !followed_by_paren {
                    format!("{name}()")
                } else {
                    name
                },
                is_snippet,
                source_range,
                additional_edits: Vec::new(),
                deprecated: false,
                score: 0,
                resolve: None,
            }
        })
        .collect();
    Some(CompletionList {
        items,
        is_incomplete: true,
    })
}

fn variables(db: &dyn Db, file: SourceFile, context: &Context) -> BTreeMap<String, Ty> {
    match context {
        Context::Security(annotation, name) => security_variables(db, file, annotation, name),
        Context::Cache(method, result) => cache_variables(db, file, method.as_ref(), *result),
        Context::Event(annotation, method) => {
            event_variables(db, file, annotation, method.as_ref())
        }
        Context::Principal => principal_variables(db),
        Context::SecurityContext => security_context_variables(db),
        _ => BTreeMap::from([("#root".into(), Ty::Unknown), ("#this".into(), Ty::Unknown)]),
    }
}

fn cache_root(context: &Context, variables: &BTreeMap<String, Ty>) -> Option<Ty> {
    match context {
        Context::Cache(..) | Context::Event(..) | Context::Principal | Context::SecurityContext => {
            Some(variables["#root"].clone())
        }
        _ => None,
    }
}

fn symbols_at(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<Vec<analysis::Symbol>>> {
    let root = base_db::parse(db, file).syntax_node();
    let token = root
        .token_at_offset(offset)
        .find(|token| token.kind() == SyntaxKind::STRING_LITERAL)?;
    let context = source::context(db, file, &token)?;
    let source = Source::new(&token)?;
    let position = source.position(offset)?;
    let (start, expression, _) = source
        .expressions(&context)
        .into_iter()
        .find(|(start, text, _)| *start <= position && position <= *start + text.len())?;
    let at = position - start;
    let parsed = parser::parse(expression);
    let (id, node) = parsed
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            !node.focus.is_empty() && node.focus.start <= at && at <= node.focus.end
        })
        .min_by_key(|(_, node)| (usize::from(node.focus.end == at), node.focus.len()))?;
    let variables = variables(db, file, &context);
    let analysis = Analysis {
        db,
        file,
        parsed: &parsed,
        root: cache_root(&context, &variables),
        variables,
        budget: 4096.into(),
    };
    let symbols = analysis.resolve(id);
    (!symbols.is_empty()).then(|| RangeInfo {
        range: source.range(start + node.focus.start..start + node.focus.end),
        info: symbols,
    })
}

pub(crate) fn hover(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<HoverResult>> {
    let symbols = symbols_at(db, file, offset)?;
    let info = symbols
        .info
        .iter()
        .find_map(|symbol| symbol.definition.as_ref())
        .map(|def| crate::hover::hover_for_definition(db, def))
        .or_else(|| {
            let ty = &symbols.info.first()?.ty;
            (!ty.is_unknown()).then(|| HoverResult {
                signature: ty.display(db),
                ..HoverResult::default()
            })
        })?;
    Some(RangeInfo {
        range: symbols.range,
        info,
    })
}

pub(crate) fn goto_definition(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<Vec<NavigationTarget>>> {
    let symbols = symbols_at(db, file, offset)?;
    let mut targets = Vec::new();
    for target in symbols
        .info
        .iter()
        .filter_map(|symbol| crate::navigation::to_nav(db, symbol.definition.as_ref()?))
    {
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    (!targets.is_empty()).then_some(RangeInfo {
        range: symbols.range,
        info: targets,
    })
}

type Candidates = BTreeMap<(String, Option<String>), Ty>;
type Suggestions = Vec<(String, Option<String>, String)>;

fn members(
    db: &dyn Db,
    types: &[Ty],
    prefix: &str,
    methods_only: bool,
    static_access: bool,
) -> Candidates {
    let mut result = BTreeMap::new();
    let mut add = |name: &str, params: Option<String>, ty: &Ty| {
        if name.starts_with(prefix) && is_unquoted_name(name) {
            result
                .entry((name.to_owned(), params))
                .or_insert_with(|| ty.clone());
        }
    };
    let accessible = |flags: Modifiers| public_member(flags, static_access);
    for ty in types {
        if !methods_only {
            for field in hir::all_fields(db, ty) {
                if let Some(data) = hir::field_data(db, field.id).filter(|f| accessible(f.flags)) {
                    add(&data.name, None, &field.ty);
                }
            }
        }
        for method in hir::all_methods(db, ty) {
            let Some(data) = hir::method_data(db, method.id).filter(|m| accessible(m.flags)) else {
                continue;
            };
            // Getters may match the prefix through their property name.
            if !data.name.starts_with(prefix)
                && (methods_only || !(data.name.starts_with("get") || data.name.starts_with("is")))
            {
                continue;
            }
            let ret = method.ret_ty(db);
            if !methods_only && !static_access && data.params.is_empty() {
                if let Some(property) = property_name(&data.name, &ret) {
                    add(&property, None, &ret);
                }
            }
            if data.name.starts_with(prefix) {
                let params = method
                    .param_tys(db)
                    .iter()
                    .map(|ty| ty.display(db))
                    .collect::<Vec<_>>()
                    .join(", ");
                add(&data.name, Some(format!("({params})")), &ret);
            }
        }
    }
    result
}

fn public_member(flags: Modifiers, static_access: bool) -> bool {
    flags.contains(Modifiers::PUBLIC) && flags.is_static() == static_access
}

fn property_name(name: &str, ty: &Ty) -> Option<syntax::SmolStr> {
    if *ty == Ty::Void || name == "getClass" {
        return None;
    }
    let property = name.strip_prefix("get").or_else(|| {
        (*ty == Ty::BOOLEAN)
            .then(|| name.strip_prefix("is"))
            .flatten()
    })?;
    (!property.is_empty()).then(|| beans::decapitalize(property))
}

fn is_identifier_part(ch: char) -> bool {
    ch.is_alphabetic() || ch.is_ascii_digit() || matches!(ch, '_' | '$')
}

fn is_unquoted_name(name: &str) -> bool {
    name.starts_with(|ch: char| ch.is_alphabetic() || ch == '_')
        && name.chars().all(is_identifier_part)
}
