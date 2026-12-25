//! pointcut 表达式里的名字解析（悬停 / 跳转）和补全。

use base_db::{Db, SourceFile};
use hir::{ClassId, ClassKind, Definition, Semantics, Ty};
use syntax::{
    ast::{self, AstNode},
    TextRange, TextSize,
};

use super::{
    is_ident_continue, lex, source, Lexed, Region, RegionKind, Role, AT_DESIGNATORS, DESIGNATORS,
    WORD_OPERATORS,
};
use crate::aop_markers;
use crate::{
    beans, CompletionConfig, CompletionItem, CompletionItemKind, CompletionList, HoverResult,
    NavigationTarget, RangeInfo, SymbolKind,
};

/// 光标所在的名字和它解析到的定义，以及名字在文件里的范围。
fn symbol_at(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<(TextRange, Vec<Definition>)> {
    let (at, cursor) = source::at_offset(db, file, offset)?;
    let lexed = lex(&at.source.text);
    let (index, piece) = lexed
        .pieces
        .iter()
        .enumerate()
        .find(|(_, piece)| piece.start <= cursor && cursor <= piece.start + piece.text.len())?;
    let range = |start: usize, end: usize| at.source.range(start..end);
    let piece_range = range(piece.start, piece.start + piece.text.len());
    match piece.role {
        Role::Type => {
            let (name, name_start, name_end) = dotted_name(&lexed, index)?;
            let class = enclosing_class(db, file, &at.annotation)
                .and_then(|class| resolve_type_name(db, class, &name));
            class.map(|class| (range(name_start, name_end), vec![Definition::Class(class)]))
        }
        Role::Method => {
            let declaring = declaring_type_of_method(&lexed, index)?;
            let class = enclosing_class(db, file, &at.annotation)
                .and_then(|owner| resolve_type_name(db, owner, &declaring))?;
            let methods = method_defs(db, class, piece.text);
            (!methods.is_empty()).then_some((piece_range, methods))
        }
        Role::Reference => {
            let (owner, name) = reference_name(&lexed, index);
            let defs = lookup_pointcut(
                db,
                enclosing_class(db, file, &at.annotation),
                owner.as_deref(),
                &name,
            );
            (!defs.is_empty()).then_some((piece_range, defs))
        }
        Role::Bean => {
            let name = piece.text.trim();
            if name.is_empty() || name.contains(['*', '?']) {
                return None;
            }
            let defs = beans::visible_bean_refs(db, file, name)
                .into_iter()
                .map(|(_, def)| def)
                .collect::<Vec<_>>();
            (!defs.is_empty()).then_some((piece_range, defs))
        }
        _ => None,
    }
}

/// 光标所在的片段（designator 的悬停说明用）。
fn piece_at(db: &dyn Db, file: SourceFile, offset: TextSize) -> Option<(TextRange, Role, String)> {
    let (at, cursor) = source::at_offset(db, file, offset)?;
    let lexed = lex(&at.source.text);
    let piece = lexed
        .pieces
        .iter()
        .find(|piece| piece.start <= cursor && cursor <= piece.start + piece.text.len())?;
    Some((
        at.source.range(piece.start..piece.start + piece.text.len()),
        piece.role,
        piece.text.to_string(),
    ))
}

pub(super) fn hover(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<HoverResult>> {
    if let Some((range, defs)) = symbol_at(db, file, offset) {
        let info = defs
            .first()
            .map(|def| crate::hover::hover_for_definition(db, def))?;
        return Some(RangeInfo { range, info });
    }
    let (range, role, text) = piece_at(db, file, offset)?;
    if role != Role::Designator {
        return None;
    }
    let docs = designator_docs(&text)?;
    Some(RangeInfo {
        range,
        info: HoverResult {
            signature: format!("{text}(…)"),
            container: Some("org.aspectj.lang".to_string()),
            docs: Some(docs.to_string()),
        },
    })
}

pub(super) fn goto_definition(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
) -> Option<RangeInfo<Vec<NavigationTarget>>> {
    let (range, defs) = symbol_at(db, file, offset)?;
    let mut targets = Vec::new();
    for def in &defs {
        if let Some(target) = crate::navigation::to_nav(db, def) {
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
    }
    (!targets.is_empty()).then_some(RangeInfo {
        range,
        info: targets,
    })
}

/// designator 的悬停说明（依据 aspectjweaver 1.9.27 注解的 javadoc 与
/// `AspectJExpressionPointcut` 的语义）。
fn designator_docs(name: &str) -> Option<&'static str> {
    let at = name.starts_with('@');
    let bare = name.trim_start_matches('@');
    Some(match (at, bare) {
        (false, "execution") => {
            "Matches method execution join points: \
`[modifiers] ReturnType [DeclaringType.]methodName(params) [throws ...]`."
        }
        (false, "within") => {
            "Matches join points within types matching the type pattern \
(only method execution join points exist in Spring AOP)."
        }
        (false, "args") => {
            "Matches join points whose arguments match the parameter type patterns, \
checked against the runtime types of the arguments."
        }
        (false, "this") => {
            "Matches join points where the AOP proxy object is an instance of the given type \
(JDK dynamic proxy or CGLIB subclass)."
        }
        (false, "target") => {
            "Matches join points where the target object behind the proxy \
is an instance of the given type."
        }
        (false, "bean") => {
            "Spring-specific designator: matches join points on beans \
whose name matches the given pattern."
        }
        (true, "annotation") => {
            "Matches join points where the executing method has an annotation \
of the given type."
        }
        (true, "within") => {
            "Matches join points where the declaring type has an annotation of the given type."
        }
        (true, "args") => {
            "Matches join points where the runtime type of an argument \
has an annotation of the given type."
        }
        (true, "this") => {
            "Matches join points where the runtime type of the proxy object \
has an annotation of the given type."
        }
        (true, "target") => {
            "Matches join points where the runtime type of the target object \
has an annotation of the given type."
        }
        _ => return None,
    })
}

/// 片段 `index` 所在的点分全名（`com.example.Foo`），返回 (名字, 起点, 终点)。
/// 相邻片段之间必须正好是一个 `.`。
fn dotted_name(lexed: &Lexed<'_>, index: usize) -> Option<(String, usize, usize)> {
    let gap_is_dot = |a: usize, b: usize| {
        let first = &lexed.pieces[a];
        let second = &lexed.pieces[b];
        let gap = &lexed.text[first.start + first.text.len()..second.start];
        !gap.is_empty() && gap.chars().all(|c| c == '.')
    };
    let mut first = index;
    while first > 0
        && lexed.pieces[first - 1].role == Role::Type
        && lexed.pieces[first - 1].start + lexed.pieces[first - 1].text.len()
            < lexed.pieces[first].start
        && gap_is_dot(first - 1, first)
    {
        first -= 1;
    }
    let mut last = index;
    while last + 1 < lexed.pieces.len()
        && lexed.pieces[last + 1].role == Role::Type
        && lexed.pieces[last + 1].start > lexed.pieces[last].start + lexed.pieces[last].text.len()
        && gap_is_dot(last, last + 1)
    {
        last += 1;
    }
    let start = lexed.pieces[first].start;
    let end = lexed.pieces[last].start + lexed.pieces[last].text.len();
    Some((lexed.text[start..end].to_string(), start, end))
}

/// 方法名片段的声明类型：同一分组里它前面紧邻（用 `.` 连接）的点分类型段。
fn declaring_type_of_method(lexed: &Lexed<'_>, index: usize) -> Option<String> {
    let previous = index.checked_sub(1)?;
    let piece = &lexed.pieces[previous];
    if piece.role != Role::Type {
        return None;
    }
    let gap = &lexed.text[piece.start + piece.text.len()..lexed.pieces[index].start];
    if !gap.chars().all(|c| c == '.') || gap.is_empty() {
        return None;
    }
    dotted_name(lexed, previous).map(|(name, _, _)| name)
}

/// 引用片段的 `(声明类型, 名字)`；单段引用的声明类型为 `None`。
fn reference_name(lexed: &Lexed<'_>, index: usize) -> (Option<String>, String) {
    let name = lexed.pieces[index].text.to_string();
    let owner = declaring_type_of_method(lexed, index);
    (owner, name)
}

/// 按标记层 [`crate::aop::Pointcuts`] 的语义查 `@Pointcut` 定义。
fn lookup_pointcut(
    db: &dyn Db,
    current: Option<ClassId>,
    owner: Option<&str>,
    name: &str,
) -> Vec<Definition> {
    let defs = aop_markers::workspace_pointcut_defs(db);
    let matched: Vec<&aop_markers::PointcutDef> = match owner {
        // 单段引用只在当前切面里找
        None => {
            let current = current.map(|class| class.qualified_name(db));
            defs.iter()
                .filter(|def| Some(def.owner.as_str()) == current.as_deref() && def.name == name)
                .collect()
        }
        Some(owner) => {
            let exact: Vec<&aop_markers::PointcutDef> = defs
                .iter()
                .filter(|def| def.name == name && def.owner == owner)
                .collect();
            if !exact.is_empty() {
                exact
            } else if !owner.contains('.') {
                // 简单类名：按声明类型的最后一段匹配
                defs.iter()
                    .filter(|def| def.name == name && def.owner.rsplit('.').next() == Some(owner))
                    .collect()
            } else {
                Vec::new()
            }
        }
    };
    matched
        .into_iter()
        .map(|def| def.definition.clone())
        .collect()
}

fn method_defs(db: &dyn Db, class: ClassId, name: &str) -> Vec<Definition> {
    hir::all_methods(db, &Ty::class(class))
        .into_iter()
        .filter(|method| hir::method_data(db, method.id).is_some_and(|data| &*data.name == name))
        .map(|method| Definition::Method(method.id))
        .collect()
}

fn enclosing_class(db: &dyn Db, file: SourceFile, annotation: &ast::Annotation) -> Option<ClassId> {
    let decl = annotation
        .syntax()
        .ancestors()
        .find_map(ast::TypeDecl::cast)?;
    Semantics::new(db).class_of_decl(file, &decl)
}

/// 类型名的解析：带点的按全限定名找，简单名在声明切面的包和 `java.lang` 里找。
fn resolve_type_name(db: &dyn Db, owner: ClassId, name: &str) -> Option<ClassId> {
    if name.contains('.') {
        aop_markers::class_by_name(db, name)
    } else {
        aop_markers::scopes_of(db, owner)
            .iter()
            .map(|scope| format!("{scope}.{name}"))
            .chain(std::iter::once(name.to_string()))
            .find_map(|candidate| aop_markers::class_by_name(db, &candidate))
    }
}

/// advice / pointcut 方法的形参名（引用实参和 `args` 绑定名的补全候选）。
fn method_params(annotation: &ast::Annotation) -> Vec<String> {
    annotation
        .syntax()
        .ancestors()
        .find_map(ast::MethodDecl::cast)
        .and_then(|method| method.param_list())
        .map(|list| {
            list.params()
                .filter_map(|param| param.name())
                .map(|name| name.text().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// 补全候选：标签、插入文本（不含括号补全）、种类、说明。
type Suggestion = (String, String, CompletionItemKind, String);

pub(super) fn complete(
    db: &dyn Db,
    file: SourceFile,
    offset: TextSize,
    config: &CompletionConfig,
) -> Option<CompletionList> {
    let (at, cursor) = source::at_offset(db, file, offset)?;
    let text = at.source.text.clone();
    let start = text[..cursor].trim_end_matches(is_ident_continue).len();
    let prefix = &text[start..cursor];
    let suffix = &text[cursor..];
    let end = text.len() - suffix.trim_start_matches(is_ident_continue).len();
    let before = &text[..start];
    let lexed = lex(before);
    let current = enclosing_class(db, file, &at.annotation);
    let scopes = current
        .map(|class| aop_markers::scopes_of(db, class))
        .unwrap_or_else(|| vec!["java.lang".to_string()]);
    let region = lexed
        .regions
        .iter()
        .rev()
        .find(|region| region.content.start <= start && start <= region.content.end);
    let last = lexed.pieces.last();
    let mut items: Vec<Suggestion> = Vec::new();
    let keyword = CompletionItemKind::Keyword;
    match region {
        Some(region) => match region.kind {
            RegionKind::Bean => {
                for name in beans::visible_bean_names(db, file) {
                    if name.starts_with(prefix) {
                        items.push((
                            name.to_string(),
                            name.to_string(),
                            CompletionItemKind::Symbol(SymbolKind::Field),
                            "Spring bean".to_string(),
                        ));
                    }
                }
            }
            RegionKind::Type | RegionKind::AnnotationType | RegionKind::Params => {
                let annotations_only = matches!(region.kind, RegionKind::AnnotationType);
                let mut typed = text[region.content.start..start].to_string();
                if matches!(region.kind, RegionKind::Params) {
                    // 逗号后的新一段
                    typed = typed
                        .rsplit_once(',')
                        .map(|(_, rest)| rest.to_string())
                        .unwrap_or(typed);
                }
                let full = format!("{}{prefix}", typed.trim());
                items.extend(type_names(db, &scopes, &full, annotations_only));
                if region.kind == RegionKind::Params {
                    add_params(&mut items, &method_params(&at.annotation), prefix);
                }
            }
            RegionKind::RefArgs => {
                add_params(&mut items, &method_params(&at.annotation), prefix);
            }
            RegionKind::Execution => {
                items.extend(execution_items(db, &scopes, region, &text, start, prefix));
            }
        },
        None => {
            let primary = match last {
                None => true,
                Some(piece) => {
                    matches!(piece.role, Role::WordOperator)
                        || matches!(piece.role, Role::Operator if piece.text != ")")
                }
            };
            if primary {
                for name in DESIGNATORS {
                    items.push((
                        name.to_string(),
                        name.to_string(),
                        keyword,
                        "pointcut designator".to_string(),
                    ));
                }
                for name in AT_DESIGNATORS {
                    items.push((
                        format!("@{name}"),
                        format!("@{name}"),
                        keyword,
                        "pointcut designator".to_string(),
                    ));
                }
                add_pointcuts(db, &mut items, current.as_ref(), prefix);
            } else if matches!(last, Some(piece) if piece.role == Role::Operator && piece.text == ")")
            {
                for name in WORD_OPERATORS {
                    items.push((
                        name.to_string(),
                        name.to_string(),
                        keyword,
                        "pointcut operator".to_string(),
                    ));
                }
            } else if matches!(last, Some(piece) if piece.role == Role::Reference) {
                // 点分路径的续段（`before` 以 `.` 结尾）：包 / 类 / 该类型里声明的具名 pointcut
                let index = lexed.pieces.len() - 1;
                if let Some((dotted, ..)) = dotted_name(&lexed, index) {
                    items.extend(type_names(
                        db,
                        &scopes,
                        &format!("{dotted}.{prefix}"),
                        false,
                    ));
                    for def in aop_markers::workspace_pointcut_defs(db).iter() {
                        if def.owner == dotted {
                            items.push((
                                format!(
                                    "{}.{}",
                                    def.owner.rsplit('.').next().unwrap_or(&def.owner),
                                    def.name
                                ),
                                format!("{}()", def.name),
                                CompletionItemKind::Symbol(SymbolKind::Method),
                                format!("pointcut in {}", def.owner),
                            ));
                        }
                    }
                }
            }
        }
    }
    let at_typed = before.ends_with('@');
    let method_kind = CompletionItemKind::Symbol(SymbolKind::Method);
    let class_kind = CompletionItemKind::Symbol(SymbolKind::Class);
    let mut seen = std::collections::BTreeSet::new();
    let items = items
        .into_iter()
        .filter(|(label, _, kind, _)| {
            let is_at = label.starts_with('@');
            let bare = label.trim_start_matches('@');
            let simple = label.rsplit('.').next().unwrap_or(label);
            let typed_prefix = prefix.trim_start_matches('@');
            let matches = if at_typed {
                // `@` 已经打了：只补 `@` designator
                is_at && bare.starts_with(typed_prefix)
            } else if *kind == keyword {
                bare.starts_with(typed_prefix)
            } else if *kind == method_kind || *kind == class_kind {
                // 点分标签：完整标签或最后一段（点后只打了续段）都能匹配
                label.starts_with(prefix) || simple.starts_with(prefix)
            } else {
                label.starts_with(prefix)
            };
            matches && seen.insert(label.clone())
        })
        .take(config.limit)
        .map(|(label, mut insert, kind, detail)| {
            // 点分类型标签按最后一段匹配到时只插入最后一段（前面的点分前缀已经打了）；
            // 具名 pointcut 的插入文本保持原样——单段引用只在当前切面里能解析。
            if kind == class_kind && !label.starts_with(prefix) && label.contains('.') {
                insert = label.rsplit('.').next().unwrap_or(&label).to_string();
            }
            let designator = kind == keyword
                && (DESIGNATORS.contains(&label.as_str())
                    || AT_DESIGNATORS.contains(&label.trim_start_matches('@')));
            CompletionItem {
                label: label.clone(),
                kind,
                label_detail: None,
                detail: Some(detail),
                lookup: label,
                insert_text: if designator && config.snippets {
                    format!("{insert}($0)")
                } else {
                    insert
                },
                is_snippet: designator && config.snippets,
                source_range: at.source.range(start..end),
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

fn add_params(items: &mut Vec<Suggestion>, params: &[String], prefix: &str) {
    for param in params {
        if param.starts_with(prefix) {
            items.push((
                param.clone(),
                param.clone(),
                CompletionItemKind::Symbol(SymbolKind::Param),
                "advice parameter".to_string(),
            ));
        }
    }
}

/// 具名 pointcut 的补全：当前切面里的用简单名，其余用 `Owner.name`。
fn add_pointcuts(
    db: &dyn Db,
    items: &mut Vec<Suggestion>,
    current: Option<&ClassId>,
    prefix: &str,
) {
    let current = current.map(|class| class.qualified_name(db));
    for def in aop_markers::workspace_pointcut_defs(db).iter() {
        let (label, insert) = if Some(def.owner.as_str()) == current.as_deref() {
            (def.name.to_string(), format!("{}()", def.name))
        } else {
            let simple = def.owner.rsplit('.').next().unwrap_or(&def.owner);
            (
                format!("{simple}.{}", def.name),
                format!("{simple}.{}()", def.name),
            )
        };
        let matches = label.starts_with(prefix) || def.name.starts_with(prefix);
        if matches {
            items.push((
                label,
                insert,
                CompletionItemKind::Symbol(SymbolKind::Method),
                format!("pointcut in {}", def.owner),
            ));
        }
    }
}

/// `execution(...)` 内容里的补全：head（修饰符 / 类型 / 方法名）或参数表。
fn execution_items(
    db: &dyn Db,
    scopes: &[String],
    region: &Region,
    text: &str,
    start: usize,
    prefix: &str,
) -> Vec<Suggestion> {
    // 参数表的 `(`：内容里第一个深度 0 的括号
    let mut depth = 0usize;
    let mut open = None;
    let mut at = region.content.start;
    while at < region.content.end {
        match text.as_bytes()[at] {
            b'(' if depth == 0 => {
                open = Some(at);
                break;
            }
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += 1;
    }
    let Some(open) = open else {
        // 还没有参数表：整个内容按 head 处理
        return head_items(db, scopes, text, region.content.start, start, prefix);
    };
    if start > open {
        // 参数表或 throws 子句：类型补全（逗号后的新一段）
        let mut typed = text[open + 1..start].to_string();
        if let Some((_, rest)) = typed.rsplit_once(',') {
            typed = rest.to_string();
        }
        return type_names(db, scopes, &format!("{}{prefix}", typed.trim()), false);
    }
    head_items(db, scopes, text, region.content.start, start, prefix)
}

/// `execution` head 里的补全：最后一组带点时先试类的方法，否则类型 / 修饰符。
fn head_items(
    db: &dyn Db,
    scopes: &[String],
    text: &str,
    head_start: usize,
    start: usize,
    prefix: &str,
) -> Vec<Suggestion> {
    let head = &text[head_start..start];
    let group_start = head
        .rfind(char::is_whitespace)
        .map_or(head_start, |at| head_start + at + 1);
    let group_so_far = &text[group_start..start];
    if group_so_far.contains('.') {
        // `com.example.Foo.up|`：类的方法；不是类则按包 / 类续段
        let owner = group_so_far
            .rsplit_once('.')
            .map(|(owner, _)| owner)
            .unwrap_or_default();
        if !owner.is_empty() && !owner.contains('*') {
            if let Some(class) = aop_markers::class_by_name(db, owner) {
                let mut out = Vec::new();
                let mut seen = std::collections::BTreeSet::new();
                for method in hir::all_methods(db, &Ty::class(class)) {
                    let Some(data) = hir::method_data(db, method.id) else {
                        continue;
                    };
                    let name = &*data.name;
                    if name.starts_with(prefix) && seen.insert(name.to_string()) {
                        out.push((
                            name.to_string(),
                            name.to_string(),
                            CompletionItemKind::Symbol(SymbolKind::Method),
                            format!("method of {owner}"),
                        ));
                    }
                }
                if !out.is_empty() {
                    return out;
                }
            }
        }
        return type_names(db, scopes, &format!("{group_so_far}{prefix}"), false);
    }
    // 简单词：修饰符或类型
    let mut out = Vec::new();
    for modifier in [
        "public",
        "protected",
        "private",
        "static",
        "final",
        "abstract",
        "synchronized",
    ] {
        if modifier.starts_with(prefix) {
            out.push((
                modifier.to_string(),
                modifier.to_string(),
                CompletionItemKind::Keyword,
                "modifier".to_string(),
            ));
        }
    }
    out.extend(type_names(db, scopes, prefix, false));
    out
}

/// 类型补全：点分前缀按包找类和子包，简单名在作用域包里找。
fn type_names(
    db: &dyn Db,
    scopes: &[String],
    prefix: &str,
    annotations_only: bool,
) -> Vec<Suggestion> {
    let mut out = Vec::new();
    let class_kind = CompletionItemKind::Symbol(SymbolKind::Class);
    let is_annotation = |binary: &str| {
        hir::lookup_class(db, binary).is_some_and(|class| {
            hir::class_data(db, class).is_some_and(|data| data.kind == ClassKind::Annotation)
        })
    };
    if let Some((package, name)) = prefix.rsplit_once('.') {
        let path = package.replace('.', "/");
        for class in hir::package_classes(db, &path) {
            if !class.starts_with(name) {
                continue;
            }
            let binary = format!("{path}/{class}");
            if annotations_only && !is_annotation(&binary) {
                continue;
            }
            out.push((
                format!("{package}.{class}"),
                format!("{package}.{class}"),
                class_kind,
                "Java class".to_string(),
            ));
        }
        for part in hir::subpackages(db, &path) {
            if part.starts_with(name) {
                out.push((
                    format!("{package}.{part}"),
                    format!("{package}.{part}"),
                    class_kind,
                    "Java package".to_string(),
                ));
            }
        }
        return out;
    }
    for scope in scopes {
        let path = scope.replace('.', "/");
        for class in hir::package_classes(db, &path) {
            if !class.starts_with(prefix) {
                continue;
            }
            let binary = format!("{path}/{class}");
            if annotations_only && !is_annotation(&binary) {
                continue;
            }
            let class = class.to_string();
            out.push((class.clone(), class, class_kind, "Java class".to_string()));
        }
    }
    if !prefix.is_empty() {
        for part in hir::subpackages(db, "") {
            if part.starts_with(prefix) {
                let part = part.to_string();
                out.push((part.clone(), part, class_kind, "Java package".to_string()));
            }
        }
    }
    out
}
