use base_db::{workspace, Db, SourceFile};
use hir::{Constant, Definition, Semantics, Ty};
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, SyntaxNode, SyntaxToken, TextRange,
};

use super::Dialect;

pub(super) struct Query {
    pub dialect: Dialect,
    pub text: String,
    pub cursor: usize,
    pub piece: TextRange,
    pub start: usize,
    pub end: usize,
    pub params: Vec<String>,
    pub spring_jpa: bool,
}

pub(super) fn annotation_name(
    db: &dyn Db,
    file: SourceFile,
    annotation: &ast::Annotation,
) -> Option<String> {
    let scope = Semantics::new(db).type_scope(file, annotation.syntax());
    let hir::TypeNs::Class(class) =
        hir::resolve_type_path(db, &scope, &annotation.name()?.segments())?
    else {
        return None;
    };
    Some(class.binary_name(db).to_string())
}

pub(super) fn content(token: &SyntaxToken) -> Option<(&str, usize)> {
    let raw = token.text();
    match token.kind() {
        SyntaxKind::STRING_LITERAL => {
            let text = raw.strip_prefix('"')?;
            Some((text.strip_suffix('"').unwrap_or(text), 1))
        }
        SyntaxKind::TEXT_BLOCK => {
            let start = raw.find('\n')? + 1;
            let text = &raw[start..];
            Some((text.strip_suffix("\"\"\"").unwrap_or(text), start))
        }
        _ => None,
    }
}

pub(super) fn query_at(
    db: &dyn Db,
    file: SourceFile,
    token: &SyntaxToken,
    offset: syntax::TextSize,
) -> Option<Query> {
    let (text, skip) = content(token)?;
    let cursor = usize::from(offset.checked_sub(token.text_range().start())?).checked_sub(skip)?;
    if !text.is_char_boundary(cursor) {
        return None;
    }
    let range = TextRange::at(
        token.text_range().start() + syntax::TextSize::of(&token.text()[..skip]),
        syntax::TextSize::of(text),
    );
    find_query(
        db,
        file,
        token,
        false,
        |using_file, dialect, annotation, text, start, end| Query {
            dialect,
            text,
            cursor: start + cursor,
            piece: range,
            start,
            end,
            spring_jpa: dialect == Dialect::Jpql
                && annotation.as_ref().is_some_and(|annotation| {
                    annotation_name(db, using_file, annotation).as_deref()
                        == Some("org/springframework/data/jpa/repository/Query")
                }),
            params: query_params(db, using_file, annotation)
                .into_iter()
                .map(|param| param.name)
                .filter(|name| !name.is_empty())
                .collect(),
        },
    )
}

pub(super) fn find_query<T>(
    db: &dyn Db,
    file: SourceFile,
    token: &SyntaxToken,
    decode: bool,
    finish: impl Fn(SourceFile, Dialect, Option<ast::Annotation>, String, usize, usize) -> T,
) -> Option<T> {
    let literal = token.parent()?;
    if decode
        && !literal
            .ancestors()
            .skip(1)
            .find(|node| {
                !matches!(
                    node.kind(),
                    SyntaxKind::PAREN_EXPR | SyntaxKind::BINARY_EXPR | SyntaxKind::CONDITIONAL_EXPR
                )
            })
            .is_some_and(|node| {
                matches!(
                    node.kind(),
                    SyntaxKind::ARG_LIST
                        | SyntaxKind::ANNOTATION_ARG
                        | SyntaxKind::VARIABLE_DECLARATOR
                        | SyntaxKind::ASSIGN_EXPR
                )
            })
    {
        return None;
    }
    let sema = Semantics::new(db);
    let target = (file, token.text_range());
    let mut find = |using_file, expr: ast::Expr, dialect, annotation: Option<ast::Annotation>| {
        let mut text = String::new();
        let mut selected = None;
        let mut visits = 0;
        expand(
            db,
            &sema,
            using_file,
            expr,
            target,
            decode,
            &mut text,
            &mut selected,
            &mut visits,
        );
        let (start, end) = selected?;
        Some(finish(using_file, dialect, annotation, text, start, end))
    };

    let scope = literal
        .ancestors()
        .find(|node| ast::MethodDecl::can_cast(node.kind()))
        .unwrap_or_else(|| base_db::parse(db, file).syntax_node());
    if let Some(query) = scan(db, &sema, file, &scope, Some(target), &mut find) {
        return Some(query);
    }
    let declaration = literal
        .ancestors()
        .find_map(ast::VariableDeclarator::cast)?;
    if declaration
        .syntax()
        .parent()
        .and_then(ast::FieldDecl::cast)
        .is_some()
    {
        // Highlighting runs for every visible literal. Follow references to this field
        // rather than scanning every Java file once per literal.
        let candidates = if decode {
            let def = sema.classify_name(file, &declaration.name()?)?;
            ide_db::search::find_references(db, &def)
                .into_iter()
                .map(|reference| reference.file_id)
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .filter_map(|id| base_db::source_file(db, id))
                .collect::<Vec<_>>()
        } else {
            workspace(db)
                .files(db)
                .workspace_files()
                .into_iter()
                .map(|(_, file)| file)
                .collect()
        };
        for candidate in candidates {
            db.unwind_if_revision_cancelled();
            if candidate == file {
                continue;
            }
            let root = base_db::parse(db, candidate).syntax_node();
            if let Some(query) = scan(db, &sema, candidate, &root, Some(target), &mut find) {
                return Some(query);
            }
        }
    }
    None
}

pub(super) fn scan<T>(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    scope: &SyntaxNode,
    target: Option<(SourceFile, TextRange)>,
    find: &mut impl FnMut(SourceFile, ast::Expr, Dialect, Option<ast::Annotation>) -> Option<T>,
) -> Option<T> {
    for node in scope.descendants() {
        if let Some(call) = ast::MethodCall::cast(node.clone()) {
            let Some(expr) = call.arg_list().and_then(|args| args.args().next()) else {
                continue;
            };
            if target.is_some_and(|target| !may_contain_query_source(file, &expr, target)) {
                continue;
            }
            if let Some(dialect) = call_dialect(db, sema, file, &call) {
                if let Some(query) = find(file, expr, dialect, None) {
                    return Some(query);
                }
            }
        } else if let Some(annotation) = ast::Annotation::cast(node) {
            let Some(args) = annotation.arg_list() else {
                continue;
            };
            if !annotation
                .name()
                .and_then(|name| name.segments().last().cloned())
                .is_some_and(|name| {
                    matches!(
                        name.as_str(),
                        "Query" | "NativeQuery" | "NamedQuery" | "NamedNativeQuery"
                    )
                })
            {
                continue;
            }
            let Some(binary) = annotation_name(db, file, &annotation) else {
                continue;
            };
            let (keys, dialect): (&[&str], _) = match binary.as_str() {
                "org/springframework/data/jpa/repository/Query" => {
                    let native = args.args().any(|arg| {
                        arg.name_ref()
                            .is_some_and(|name| name.text() == "nativeQuery")
                            && arg.value_expr().is_some_and(|expr| {
                                expr.syntax().text() == "true"
                                    || constant(db, sema, file, &expr)
                                        == Some(hir::Constant::Bool(true))
                            })
                    });
                    (
                        &["value", "countQuery"],
                        if native { Dialect::Sql } else { Dialect::Jpql },
                    )
                }
                "org/springframework/data/jpa/repository/NativeQuery" => {
                    (&["value", "countQuery"], Dialect::Sql)
                }
                "org/springframework/data/jdbc/repository/query/Query"
                | "org/springframework/data/r2dbc/repository/Query" => (&["value"], Dialect::Sql),
                "jakarta/persistence/NamedQuery" | "javax/persistence/NamedQuery" => {
                    (&["query"], Dialect::Jpql)
                }
                "jakarta/persistence/NamedNativeQuery" | "javax/persistence/NamedNativeQuery" => {
                    (&["query"], Dialect::Sql)
                }
                _ => continue,
            };
            for arg in args.args() {
                let key = arg.name_ref().map(|name| name.text());
                if !keys.contains(&key.as_deref().unwrap_or("value")) {
                    continue;
                }
                let Some(expr) = arg.value_expr() else {
                    continue;
                };
                if target.is_some_and(|target| !may_contain_query_source(file, &expr, target)) {
                    continue;
                }
                if let Some(query) = find(file, expr, dialect, Some(annotation.clone())) {
                    return Some(query);
                }
            }
        }
    }
    None
}

pub(super) struct QueryParam {
    pub name: String,
    pub ty: Ty,
}

pub(super) fn query_params(
    db: &dyn Db,
    file: SourceFile,
    annotation: Option<ast::Annotation>,
) -> Vec<QueryParam> {
    let sema = Semantics::new(db);
    let Some(method) = annotation.and_then(|annotation| {
        annotation
            .syntax()
            .ancestors()
            .find_map(ast::MethodDecl::cast)
    }) else {
        return Vec::new();
    };
    let projection = projection_type(db, &sema, file, &method);
    method
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|param| {
            let mut ty = param
                .ty()
                .map_or(Ty::Unknown, |ty| sema.resolve_type(file, &ty));
            for _ in 0..param.extra_dims() + usize::from(param.is_varargs()) {
                ty = Ty::array(ty);
            }
            if is_special_parameter(db, &ty) {
                return None;
            }
            let explicit = crate::endpoints::annotations(param.syntax())
                .into_iter()
                .find(|(name, attr)| {
                    name == "Param"
                        && annotation_name(db, file, attr).as_deref()
                            == Some("org/springframework/data/repository/query/Param")
                });
            if explicit.is_none()
                && projection.as_ref().is_some_and(|projection| {
                    matches!(&ty, Ty::Class(class, args)
                        if class.binary_name(db) == "java/lang/Class"
                            && matches!(&args[..], [arg] if arg == projection))
                })
            {
                return None;
            }
            // An unresolved explicit name still occupies its positional binding slot.
            let name = match explicit {
                Some((_, annotation)) => {
                    param_name(db, &sema, file, &annotation).unwrap_or_default()
                }
                None => param.name()?.text().to_string(),
            };
            Some(QueryParam { name, ty })
        })
        .collect()
}

fn is_special_parameter(db: &dyn Db, ty: &Ty) -> bool {
    let erased = ty.erasure(db);
    erased.as_class().is_some()
        && hir::all_super_tys(db, &erased).iter().any(|ty| {
            ty.as_class().is_some_and(|class| {
                matches!(
                    class.binary_name(db).as_str(),
                    "org/springframework/data/domain/Pageable"
                        | "org/springframework/data/domain/Sort"
                        | "org/springframework/data/domain/Limit"
                        | "org/springframework/data/domain/ScrollPosition"
                        | "kotlin/coroutines/Continuation"
                )
            })
        })
}

fn projection_type(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    method: &ast::MethodDecl,
) -> Option<Ty> {
    if method.extra_dims() != 0 {
        return None;
    }
    let mut ty = sema.resolve_type(file, &method.return_type()?);
    let mut wrappers = Vec::new();
    while let Ty::Class(class, _) = &ty {
        let wrapper = hir::all_super_tys(db, &ty)
            .into_iter()
            .find_map(|super_ty| {
                let Ty::Class(super_class, args) = super_ty else {
                    return None;
                };
                let name = super_class.binary_name(db);
                (matches!(
                    name.as_str(),
                    "java/util/Collection"
                        | "java/util/Optional"
                        | "java/util/concurrent/Future"
                        | "java/util/stream/Stream"
                        | "org/springframework/data/util/Streamable"
                        | "com/google/common/base/Optional"
                        | "io/vavr/control/Option"
                        | "io/vavr/control/Try"
                        | "scala/Option"
                ) || name == "java/lang/Iterable" && super_class == *class)
                    .then_some(args)
            });
        let Some(args) = wrapper else { break };
        if wrappers.contains(&ty) || wrappers.len() == 16 {
            return None;
        }
        let component = args.first()?.clone();
        wrappers.push(ty);
        ty = component;
    }
    if !matches!(ty, Ty::Class(..) | Ty::TypeParam(_)) {
        return None;
    }
    match repository_domain(db, sema, file, method) {
        Some(domain) => (!hir::is_subtype(db, &ty.erasure(db), &domain.erasure(db))).then_some(ty),
        None => matches!(ty, Ty::TypeParam(_)).then_some(ty),
    }
}

pub(super) fn query_domain(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    annotation: &ast::Annotation,
) -> Option<Ty> {
    let method = annotation
        .syntax()
        .ancestors()
        .find_map(ast::MethodDecl::cast)?;
    repository_domain(db, sema, file, &method)
}

fn repository_domain(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    method: &ast::MethodDecl,
) -> Option<Ty> {
    sema.method_of_decl(file, method.syntax())
        .and_then(|method| {
            hir::all_super_tys(db, &Ty::class(method.class))
                .into_iter()
                .find_map(|ty| match ty {
                    Ty::Class(class, args)
                        if class.binary_name(db)
                            == "org/springframework/data/repository/Repository" =>
                    {
                        args.first().cloned().filter(|ty| *ty != Ty::Unknown)
                    }
                    _ => None,
                })
        })
}

fn param_name(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    annotation: &ast::Annotation,
) -> Option<String> {
    fn string_value(
        db: &dyn Db,
        sema: &Semantics<'_>,
        file: SourceFile,
        expr: &ast::Expr,
    ) -> Option<String> {
        // Annotation values are outside body inference, but the evaluator can fold literal expressions.
        if let Some(Constant::Str(value)) = constant(db, sema, file, expr)
            .or_else(|| hir::expr_constant(db, &hir::InferenceResult::default(), expr.syntax()))
        {
            return Some(value);
        }
        match expr {
            ast::Expr::ParenExpr(paren) => string_value(db, sema, file, &paren.expr()?),
            ast::Expr::BinaryExpr(binary) if binary.op_kind() == Some(SyntaxKind::PLUS) => Some(
                string_value(db, sema, file, &binary.lhs()?)?
                    + &string_value(db, sema, file, &binary.rhs()?)?,
            ),
            _ => None,
        }
    }
    let arg = annotation
        .arg_list()?
        .args()
        .find(|arg| arg.name_ref().is_none_or(|name| name.text() == "value"))?;
    string_value(db, sema, file, &arg.value_expr()?)
}

pub(super) fn constant(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: &ast::Expr,
) -> Option<hir::Constant> {
    if let Some(body) = sema.body_of(file, expr.syntax()) {
        if let Some(value) = hir::expr_constant(db, &sema.infer(body), expr.syntax()) {
            return Some(value);
        }
    }
    let reference = match expr {
        ast::Expr::NameExpr(name) => name.name_ref(),
        ast::Expr::FieldAccess(field) => field.name_ref(),
        _ => None,
    }?;
    match sema.classify_name_ref(file, &reference)? {
        Definition::Field(field) => hir::field_constant(db, field),
        Definition::Local(local) => hir::local_constant(db, &local),
        _ => None,
    }
}

fn may_contain_query_source(
    file: SourceFile,
    expr: &ast::Expr,
    target: (SourceFile, TextRange),
) -> bool {
    if file == target.0 && expr.syntax().text_range().contains_range(target.1) {
        return true;
    }
    expr.syntax()
        .descendants()
        .any(|node| ast::NameExpr::can_cast(node.kind()) || ast::FieldAccess::can_cast(node.kind()))
}

pub(super) fn call_dialect(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
) -> Option<Dialect> {
    let name = call.name_ref()?.text();
    let owners: &[(&str, Dialect)] = match name.as_str() {
        "sql" => &[
            (
                "org/springframework/jdbc/core/simple/JdbcClient",
                Dialect::Sql,
            ),
            (
                "org/springframework/r2dbc/core/DatabaseClient",
                Dialect::Sql,
            ),
        ],
        "createQuery" | "createSelectionQuery" | "createMutationQuery" => &[
            ("jakarta/persistence/EntityManager", Dialect::Jpql),
            ("javax/persistence/EntityManager", Dialect::Jpql),
            ("org/hibernate/query/QueryProducer", Dialect::Jpql),
        ],
        "createNativeQuery" | "createNativeMutationQuery" => &[
            ("jakarta/persistence/EntityManager", Dialect::Sql),
            ("javax/persistence/EntityManager", Dialect::Sql),
            ("org/hibernate/query/QueryProducer", Dialect::Sql),
        ],
        "prepareStatement" | "prepareCall" => &[("java/sql/Connection", Dialect::Sql)],
        "execute" | "executeQuery" | "executeUpdate" | "executeLargeUpdate" | "addBatch" => &[
            ("java/sql/Statement", Dialect::Sql),
            ("org/springframework/jdbc/core/JdbcOperations", Dialect::Sql),
            (
                "org/springframework/jdbc/core/namedparam/NamedParameterJdbcOperations",
                Dialect::Sql,
            ),
        ],
        "query" | "queryForObject" | "queryForList" | "queryForMap" | "queryForRowSet"
        | "queryForStream" | "update" | "batchUpdate" => &[
            ("org/springframework/jdbc/core/JdbcOperations", Dialect::Sql),
            (
                "org/springframework/jdbc/core/namedparam/NamedParameterJdbcOperations",
                Dialect::Sql,
            ),
        ],
        _ => return None,
    };
    hir::all_super_tys(db, &sema.type_of_expr(file, &call.receiver()?)?)
        .into_iter()
        .find_map(|ty| {
            let Ty::Class(class, _) = ty else { return None };
            let binary = class.binary_name(db);
            owners
                .iter()
                .find_map(|(name, dialect)| (*name == binary.as_str()).then_some(*dialect))
        })
}

#[allow(clippy::too_many_arguments)]
fn expand(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: ast::Expr,
    target: (SourceFile, TextRange),
    decode: bool,
    text: &mut String,
    selected: &mut Option<(usize, usize)>,
    visits: &mut usize,
) {
    if *visits >= 128 || text.len() > 64 * 1024 {
        return;
    }
    *visits += 1;
    let mut append =
        |file, expr| expand(db, sema, file, expr, target, decode, text, selected, visits);
    match expr {
        ast::Expr::Literal(literal) => {
            if let Some(token) = literal.token() {
                if let Some((content, _)) = content(&token) {
                    let start = text.len();
                    let decoded = (decode
                        && content.contains('\\')
                        && token.kind() == SyntaxKind::STRING_LITERAL)
                        .then(|| crate::spring_spel::JavaStringSource::new(&token))
                        .flatten();
                    text.push_str(decoded.as_ref().map_or(content, |source| &source.text));
                    if target == (file, token.text_range()) {
                        *selected = Some((start, text.len()));
                    }
                }
            }
        }
        ast::Expr::ParenExpr(paren) => {
            if let Some(expr) = paren.expr() {
                append(file, expr);
            }
        }
        ast::Expr::BinaryExpr(binary) if binary.op_kind() == Some(SyntaxKind::PLUS) => {
            for child in [binary.lhs(), binary.rhs()].into_iter().flatten() {
                append(file, child);
            }
        }
        ast::Expr::ConditionalExpr(conditional) => {
            let start = text.len();
            for branch in [conditional.then_expr(), conditional.else_expr()]
                .into_iter()
                .flatten()
            {
                expand(
                    db, sema, file, branch, target, decode, text, selected, visits,
                );
                if selected.is_some_and(|(at, _)| at >= start) {
                    return;
                }
                text.truncate(start);
            }
            text.push(' ');
        }
        ast::Expr::NameExpr(_) | ast::Expr::FieldAccess(_) => {
            if let Some((file, value)) = variable_value(db, sema, file, &expr, false) {
                append(file, value);
            }
        }
        _ => text.push(' '),
    }
}

pub(super) fn variable_value(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: &ast::Expr,
    require_static: bool,
) -> Option<(SourceFile, ast::Expr)> {
    let reference = match expr {
        ast::Expr::NameExpr(expr) => expr.name_ref(),
        ast::Expr::FieldAccess(expr) => expr.name_ref(),
        _ => None,
    }?;
    let def = sema.classify_name_ref(file, &reference)?;
    let local = match def {
        Definition::Local(_) => true,
        Definition::Field(_)
            if !require_static || ide_db::definition_flags(db, &def).is_final() =>
        {
            false
        }
        _ => return None,
    };
    let value = if let Some(assigned) = local
        .then(|| preceding_assignment(sema, file, reference.syntax(), &def))
        .flatten()
    {
        (file, assigned)
    } else {
        let source = def.source(db)?;
        let root = base_db::parse(db, source.file).syntax_node();
        let declaration = root
            .covering_element(source.full_range)
            .ancestors()
            .find_map(ast::VariableDeclarator::cast)?;
        (source.file, declaration.initializer()?)
    };
    if require_static && local {
        let end = value.1.syntax().text_range().end();
        let use_at = reference.syntax().text_range().start();
        if end > use_at
            || ide_db::search::references_in_file(db, file, &def, &reference.text())
                .iter()
                .any(|write| {
                    write.kind.is_write()
                        && end <= write.range.start()
                        && write.range.start() < use_at
                })
        {
            return None;
        }
    }
    Some(value)
}

fn preceding_assignment(
    sema: &Semantics<'_>,
    file: SourceFile,
    reference: &SyntaxNode,
    definition: &Definition,
) -> Option<ast::Expr> {
    let mut ancestors = reference.ancestors();
    let mut statement = ancestors.next()?;
    for parent in ancestors {
        if ast::Block::can_cast(parent.kind()) {
            for sibling in parent
                .children()
                .take_while(|node| node != &statement)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                let Some(assign) = sibling.children().find_map(ast::AssignExpr::cast) else {
                    continue;
                };
                if assign
                    .op_token()
                    .is_none_or(|op| op.kind() != SyntaxKind::EQ)
                {
                    continue;
                }
                let Some(ast::Expr::NameExpr(lhs)) = assign.lhs() else {
                    continue;
                };
                if lhs
                    .name_ref()
                    .and_then(|name| sema.classify_name_ref(file, &name))
                    .as_ref()
                    == Some(definition)
                {
                    return assign.rhs();
                }
            }
        }
        statement = parent;
    }
    None
}
