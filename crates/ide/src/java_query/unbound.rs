use std::collections::BTreeSet;

use base_db::{Db, SourceFile};
use hir::{Constant, Definition, Semantics, Ty};
use syntax::{
    ast::{self, AstNode},
    SyntaxNode,
};

use super::{
    bindings::{
        is_map_factory, jdbc_positional_binding_warning, query_parameters, receiver_has_type,
        Parameter, DATABASE_CLIENT, JDBC_CLIENT, NAMED_JDBC, SQL_PARAMS,
    },
    diagnostics::static_sql_text,
    source::{call_dialect, constant, variable_value},
    sql_parse::sql_problem,
    Dialect,
};
use crate::{Diagnostic, DiagnosticCode, Severity};

pub(super) fn diagnostics(
    db: &dyn Db,
    file: SourceFile,
    root: &SyntaxNode,
    sema: &Semantics<'_>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for call in root.descendants().filter_map(ast::MethodCall::cast) {
        db.unwind_if_revision_cancelled();
        let Some(name_ref) = call.name_ref() else {
            continue;
        };
        let name = name_ref.text();
        if name == "param" {
            diagnostics.extend(jdbc_positional_binding_warning(db, sema, file, &call));
            continue;
        }
        if !matches!(
            name.as_str(),
            "update"
                | "execute"
                | "executeUpdate"
                | "executeQuery"
                | "executeLargeUpdate"
                | "query"
                | "queryForObject"
                | "queryForList"
                | "queryForMap"
                | "queryForRowSet"
                | "queryForStream"
                | "getResultList"
                | "getSingleResult"
                | "getSingleResultOrNull"
                | "getResultStream"
                | "list"
                | "stream"
                | "uniqueResult"
                | "uniqueResultOptional"
                | "rowsUpdated"
                | "optional"
                | "single"
                | "one"
                | "first"
                | "all"
                | "rowSet"
                | "listOfRows"
                | "singleRow"
                | "singleColumn"
                | "singleValue"
                | "optionalValue"
                | "set"
                | "then"
        ) {
            continue;
        }
        let Some((dialect, sql, bound, zero_based)) = execution(db, sema, file, &call, &name)
        else {
            continue;
        };
        if sql.contains("#{") || sql.contains("${") {
            continue;
        }
        let Some(parameters) = query_parameters(&sql) else {
            continue;
        };
        if parameters.is_empty()
            || match dialect {
                Dialect::Sql => sql_problem(&sql).is_some(),
                Dialect::Jpql => hql_syntax::validate(&sql).is_err(),
            }
        {
            continue;
        }
        for parameter in parameters {
            let (key, label) = match parameter {
                Parameter::Named(name) => (Binding::Named(name.clone()), format!(":{name}")),
                Parameter::Indexed(index, marker) => {
                    let Some(position) = index.checked_sub(u32::from(zero_based)) else {
                        continue;
                    };
                    let label = match marker {
                        ' ' => format!("? at position {index}"),
                        marker => format!("{marker}{index}"),
                    };
                    (Binding::Indexed(position), label)
                }
            };
            if !bound.contains(&key) {
                let language = if dialect == Dialect::Sql {
                    "SQL"
                } else {
                    "JPQL"
                };
                diagnostics.push(Diagnostic {
                    range: name_ref.syntax().text_range(),
                    message: format!("{language}: Unbound query parameter `{label}`"),
                    severity: Severity::Warning,
                    code: DiagnosticCode::UnboundQueryParameter,
                    unused: false,
                });
            }
        }
    }
    diagnostics
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Binding {
    Named(String),
    Indexed(u32),
}

fn execution(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
    terminal: &str,
) -> Option<(Dialect, String, BTreeSet<Binding>, bool)> {
    let mut bound = BTreeSet::new();
    let mut args = call.arg_list()?.args();
    if let Some(dialect) = call_dialect(db, sema, file, call) {
        let sql = static_sql_text(db, sema, file, &args.next()?)?;
        if receiver_has_type(db, sema, file, call, NAMED_JDBC) {
            if let Some(params) = args.next() {
                collect_container(db, sema, file, params, &mut bound, 0)?;
            }
        } else if receiver_has_type(
            db,
            sema,
            file,
            call,
            "org/springframework/jdbc/core/JdbcOperations",
        ) {
            if args.next().is_some() {
                let Definition::Method(method) = sema.classify_name_ref(file, &call.name_ref()?)?
                else {
                    return None;
                };
                let sig = hir::method_sig(db, method);
                if !sig.varargs {
                    return None;
                }
                let values: Vec<_> = call
                    .arg_list()?
                    .args()
                    .skip(sig.params.len().checked_sub(1)?)
                    .collect();
                // An array passed in fixed-arity mode may contain any number of values.
                if values.len() == 1
                    && matches!(
                        sema.type_of_expr(file, &values[0])?,
                        Ty::Array(_) | Ty::Null | Ty::Unknown
                    )
                {
                    return None;
                }
                bound.extend((1..=u32::try_from(values.len()).ok()?).map(Binding::Indexed));
            }
        } else if !receiver_has_type(db, sema, file, call, "java/sql/Statement") {
            return None;
        }
        return Some((dialect, sql, bound, false));
    }

    let mut receiver = call.receiver()?;
    let mut links = Vec::new();
    for _ in 0..32 {
        let link = match receiver {
            ast::Expr::MethodCall(link) => link,
            ast::Expr::ParenExpr(paren) => {
                receiver = paren.expr()?;
                continue;
            }
            ast::Expr::NameExpr(name) => {
                receiver = local_query(db, sema, file, &name, call, &mut links)?;
                continue;
            }
            _ => return None,
        };
        let name = link.name_ref()?.text();
        match name.as_str() {
            "sql"
            | "createQuery"
            | "createNativeQuery"
            | "createSelectionQuery"
            | "createMutationQuery"
            | "createNativeMutationQuery" => {
                let dialect = call_dialect(db, sema, file, &link)?;
                let sql = static_sql_text(db, sema, file, &link.arg_list()?.args().next()?)?;
                let query_step = links
                    .iter()
                    .any(|link| link.name_ref().is_some_and(|name| name.text() == "query"));
                collect_links(db, sema, file, links, &mut bound)?;
                if name == "sql" {
                    let reactive = receiver_has_type(db, sema, file, &link, DATABASE_CLIENT);
                    if reactive
                        && matches!(terminal, "rowsUpdated" | "one" | "all" | "first" | "then")
                    {
                        return Some((dialect, sql, bound, true));
                    }
                    if receiver_has_type(db, sema, file, &link, JDBC_CLIENT)
                        && ((!query_step
                            && (terminal == "update"
                                || (terminal == "query"
                                    && immediate_jdbc_query(db, sema, file, call))))
                            || (query_step
                                && matches!(
                                    terminal,
                                    "list"
                                        | "stream"
                                        | "single"
                                        | "optional"
                                        | "set"
                                        | "rowSet"
                                        | "listOfRows"
                                        | "singleRow"
                                        | "singleColumn"
                                        | "singleValue"
                                        | "optionalValue"
                                )))
                    {
                        return Some((dialect, sql, bound, false));
                    }
                    return None;
                }
                return matches!(
                    terminal,
                    "getResultList"
                        | "getSingleResult"
                        | "getSingleResultOrNull"
                        | "getResultStream"
                        | "list"
                        | "stream"
                        | "uniqueResult"
                        | "uniqueResultOptional"
                        | "executeUpdate"
                )
                .then_some((dialect, sql, bound, false));
            }
            _ => {
                receiver = link.receiver()?;
                links.push(link);
            }
        }
    }
    None
}

fn immediate_jdbc_query(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    call: &ast::MethodCall,
) -> bool {
    let Some(Definition::Method(method)) = call
        .name_ref()
        .and_then(|name| sema.classify_name_ref(file, &name))
    else {
        return false;
    };
    let sig = hir::method_sig(db, method);
    sig.params
        .first()
        .and_then(Ty::as_class)
        .is_some_and(|class| {
            matches!(
                class.binary_name(db).as_str(),
                "org/springframework/jdbc/core/RowCallbackHandler"
                    | "org/springframework/jdbc/core/ResultSetExtractor"
            )
        })
}

// Follow a local initialized in the same block. Every intervening use must be a
// standalone binding call; passing it elsewhere or binding conditionally is opaque.
fn local_query(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    name: &ast::NameExpr,
    terminal: &ast::MethodCall,
    links: &mut Vec<ast::MethodCall>,
) -> Option<ast::Expr> {
    let reference = name.name_ref()?;
    let def @ Definition::Local(_) = sema.classify_name_ref(file, &reference)? else {
        return None;
    };
    let (_, initializer) =
        variable_value(db, sema, file, &ast::Expr::NameExpr(name.clone()), true)?;
    let declaration = initializer
        .syntax()
        .parent()
        .and_then(ast::VariableDeclarator::cast)?;
    let block = declaration
        .syntax()
        .ancestors()
        .find_map(ast::Block::cast)?;
    let terminal_block = terminal.syntax().ancestors().find_map(ast::Block::cast)?;
    if block != terminal_block
        || terminal
            .syntax()
            .ancestors()
            .take_while(|node| node != block.syntax())
            .any(|node| ast::LambdaExpr::can_cast(node.kind()))
    {
        return None;
    }
    let start = initializer.syntax().text_range().end();
    let end = terminal.syntax().text_range().end();
    let mut uses = ide_db::search::references_in_file(db, file, &def, &reference.text());
    uses.sort_by_key(|usage| std::cmp::Reverse(usage.range.start()));
    for usage in uses {
        if usage.range.start() < start
            || usage.range.start() >= end
            || usage.range == reference.syntax().text_range()
        {
            continue;
        }
        let call = block
            .syntax()
            .covering_element(usage.range)
            .ancestors()
            .find_map(ast::MethodCall::cast)?;
        let statement = call.syntax().parent().and_then(ast::ExprStmt::cast)?;
        if statement.syntax().parent().as_ref() != Some(block.syntax())
            || call.receiver()?.syntax().text_range() != usage.range
            || statement.syntax().text_range().end() > terminal.syntax().text_range().start()
            || !matches!(
                call.name_ref()?.text().as_str(),
                "param" | "params" | "paramSource" | "setParameter" | "setParameterList"
            )
        {
            return None;
        }
        links.push(call);
    }
    Some(initializer)
}

fn collect_links(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    links: Vec<ast::MethodCall>,
    bound: &mut BTreeSet<Binding>,
) -> Option<()> {
    let mut jdbc_count = 0;
    for link in links.into_iter().rev() {
        let name = link.name_ref()?.text();
        let mut args = link.arg_list()?.args();
        match name.as_str() {
            "param" | "bind" | "bindNull" | "setParameter" | "setParameterList" => {
                let key = args.next()?;
                if args.next().is_none() {
                    if name != "param" {
                        return None;
                    }
                    jdbc_count += 1;
                    continue;
                }
                match constant(db, sema, file, &key) {
                    Some(Constant::Str(name)) => {
                        bound.insert(Binding::Named(name));
                    }
                    Some(Constant::Int(index)) => {
                        let index = u32::try_from(index).ok()?;
                        if name == "param" {
                            // JdbcClient fills gaps before an explicit index with nulls.
                            jdbc_count = jdbc_count.max(index);
                        } else {
                            bound.insert(Binding::Indexed(index));
                        }
                    }
                    _ => return None,
                }
            }
            "params" | "paramSource" | "bindValues" => {
                collect_container(db, sema, file, args.next()?, bound, 0)?
            }
            "query" | "fetch" | "map" => {}
            "setMaxResults" | "setFirstResult" | "setHint" | "setFlushMode" | "setLockMode"
            | "setFetchSize" | "setTimeout" => {}
            _ => return None,
        }
    }
    bound.extend((1..=jdbc_count.min(32 * 1024)).map(Binding::Indexed));
    Some(())
}

fn collect_container(
    db: &dyn Db,
    sema: &Semantics<'_>,
    file: SourceFile,
    expr: ast::Expr,
    bound: &mut BTreeSet<Binding>,
    depth: usize,
) -> Option<()> {
    if depth == 32 {
        return None;
    }
    let mut add = |key: ast::Expr| {
        let Constant::Str(name) = constant(db, sema, file, &key)? else {
            return None;
        };
        bound.insert(Binding::Named(name));
        Some(())
    };
    match expr {
        ast::Expr::MethodCall(call) => {
            let name = call.name_ref()?.text();
            let mut args = call.arg_list()?.args();
            match name.as_str() {
                "of" if is_map_factory(db, sema, file, &call) => {
                    while let Some(key) = args.next() {
                        add(key)?;
                        args.next()?;
                    }
                }
                "ofEntries" if is_map_factory(db, sema, file, &call) => {
                    for entry in args {
                        let ast::Expr::MethodCall(entry) = entry else {
                            return None;
                        };
                        if entry.name_ref()?.text() != "entry"
                            || !is_map_factory(db, sema, file, &entry)
                        {
                            return None;
                        }
                        add(entry.arg_list()?.args().next()?)?;
                    }
                }
                "addValue" if receiver_has_type(db, sema, file, &call, SQL_PARAMS) => {
                    add(args.next()?)?;
                    collect_container(db, sema, file, call.receiver()?, bound, depth + 1)?;
                }
                _ => return None,
            }
        }
        ast::Expr::NewExpr(expr)
            if sema
                .resolve_type(file, &expr.ty()?)
                .as_class()?
                .binary_name(db)
                == SQL_PARAMS =>
        {
            let mut args = expr.arg_list()?.args();
            if let Some(key) = args.next() {
                args.next()?;
                add(key)?;
            }
        }
        ast::Expr::ParenExpr(paren) => {
            return collect_container(db, sema, file, paren.expr()?, bound, depth + 1)
        }
        _ => return None,
    }
    Some(())
}
