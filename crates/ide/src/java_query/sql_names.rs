//! 不带限定的列名：语句里能看到的每张表都清楚时才说一个名字不存在。

use std::{collections::HashSet, ops::ControlFlow, ops::Range};

use sqlparser::{
    ast::{
        AccessExpr, Assignment, AssignmentTarget, BinaryOperator, ConflictTarget, Expr, FromTable,
        FunctionArg, FunctionArguments, Ident, ObjectName, OnConflictAction, OnInsert, Query,
        SelectItem, SetExpr, Statement, TableAlias, TableFactor, TableObject, TableWithJoins,
        UpdateTableFromKind, Visit, Visitor,
    },
    keywords::ALL_KEYWORDS,
};

use super::{
    live::{same, Table},
    live_check::{Checker, PSEUDO_COLUMNS},
    sql_parse::offset,
};

/// sqlparser 的关键字里也常用作列名的；其余关键字可能是它没认出来的语法，不查。
const COLUMN_KEYWORDS: &[&str] = &[
    "action",
    "code",
    "comment",
    "content",
    "description",
    "email",
    "id",
    "label",
    "language",
    "location",
    "message",
    "name",
    "owner",
    "password",
    "priority",
    "role",
    "source",
    "state",
    "status",
    "tag",
    "target",
    "title",
    "type",
    "url",
    "version",
];

#[derive(Default)]
struct Scope<'a> {
    tables: Vec<&'a Table>,
    /// 小写：表名、别名、窗口名
    names: HashSet<String>,
    /// 有派生表、CTE、函数或不认识的表
    unsure: bool,
    /// CTE 和派生表看不到所在的那一层，但看得到更外面的
    skips_parent: bool,
}

struct Names<'a> {
    checker: &'a Checker,
    text: &'a str,
    scopes: Vec<Scope<'a>>,
    ctes: HashSet<String>,
    /// 看不到所在那一层的子查询
    separate: HashSet<*const Query>,
    /// 不是列的标识符（参数名、日期单位）
    ignored: HashSet<*const Expr>,
    found: Vec<(Range<usize>, String, String)>,
}

/// 不存在的列：位置、列名、所在的表（几张时用逗号隔开）。
pub(super) fn unknown_columns(
    checker: &Checker,
    text: &str,
    statements: &[Statement],
) -> Vec<(Range<usize>, String, String)> {
    // `${…}`、`#{#entityName}` 里可以有任何东西
    if text.contains("${") || text.contains("#{#entityName") {
        return Vec::new();
    }
    let mut names = Names {
        checker,
        text,
        scopes: Vec::new(),
        ctes: HashSet::new(),
        separate: HashSet::new(),
        ignored: HashSet::new(),
        found: Vec::new(),
    };
    for statement in statements {
        if statement.visit(&mut names).is_break() {
            return Vec::new();
        }
    }
    names.found
}

impl<'a> Names<'a> {
    fn add_alias(scope: &mut Scope<'a>, alias: &Option<TableAlias>) {
        if let Some(alias) = alias {
            scope.names.insert(alias.name.value.to_lowercase());
            scope.unsure |= !alias.columns.is_empty();
        }
    }

    fn add_table(&self, scope: &mut Scope<'a>, name: &ObjectName) {
        let parts = name
            .0
            .iter()
            .map(|part| part.as_ident().map(|ident| ident.value.as_str()))
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
        let (schema, table) = match parts[..] {
            [table] => (None, table),
            [schema, table] => (Some(schema), table),
            _ => {
                scope.unsure = true;
                return;
            }
        };
        scope.names.insert(table.to_lowercase());
        let found = self.checker.live.find(schema, table);
        scope.unsure |= found.is_empty()
            || found.iter().any(|table| table.columns.is_empty())
            || schema.is_none() && self.ctes.contains(&table.to_lowercase());
        scope.tables.extend(found);
    }

    fn add_factor(&mut self, scope: &mut Scope<'a>, factor: &TableFactor) {
        match factor {
            TableFactor::Table {
                name,
                alias,
                args: None,
                with_hints,
                version: None,
                json_path: None,
                ..
            } if with_hints.is_empty() => {
                Self::add_alias(scope, alias);
                self.add_table(scope, name);
            }
            TableFactor::NestedJoin {
                table_with_joins,
                alias: None,
            } => self.add_from(scope, table_with_joins),
            TableFactor::Derived {
                lateral, subquery, ..
            } => {
                scope.unsure = true;
                if !lateral {
                    self.separate.insert(&**subquery);
                }
            }
            _ => scope.unsure = true,
        }
    }

    fn add_from(&mut self, scope: &mut Scope<'a>, from: &TableWithJoins) {
        self.add_factor(scope, &from.relation);
        for join in &from.joins {
            self.add_factor(scope, &join.relation);
        }
    }

    fn add_items(&mut self, scope: &mut Scope<'a>, items: &[SelectItem]) {
        for item in items {
            match item {
                SelectItem::ExprWithAlias { alias, .. } => {
                    scope.names.insert(alias.value.to_lowercase());
                }
                // T-SQL 的 `select 别名 = 表达式`
                SelectItem::UnnamedExpr(Expr::BinaryOp {
                    left,
                    op: BinaryOperator::Eq,
                    ..
                }) => {
                    if let Expr::Identifier(alias) = &**left {
                        scope.names.insert(alias.value.to_lowercase());
                    }
                }
                // PostgreSQL 用函数名作输出列的名字
                SelectItem::UnnamedExpr(Expr::Function(function)) => {
                    let name = function.name.0.last().and_then(|part| part.as_ident());
                    scope
                        .names
                        .extend(name.map(|name| name.value.to_lowercase()));
                }
                _ => {}
            }
        }
    }

    fn add_body(&mut self, scope: &mut Scope<'a>, body: &SetExpr) {
        match body {
            SetExpr::Select(select) => {
                for from in &select.from {
                    self.add_from(scope, from);
                }
                self.add_items(scope, &select.projection);
                scope.unsure |= !select.connect_by.is_empty() || !select.lateral_views.is_empty();
                let windows = select.named_window.iter();
                scope
                    .names
                    .extend(windows.map(|window| window.0.value.to_lowercase()));
            }
            SetExpr::SetOperation { left, right, .. } => {
                self.add_body(scope, left);
                self.add_body(scope, right);
            }
            // 括号里的查询有自己的一层；外面的 `order by` 用的是它的输出列
            SetExpr::Query(query) => {
                scope.unsure = true;
                self.separate.insert(&**query);
            }
            SetExpr::Values(_) | SetExpr::Insert(_) | SetExpr::Update(_) | SetExpr::Delete(_) => {}
            _ => scope.unsure = true,
        }
    }

    /// `insert` 的列和赋值的左边只能是目标表的列。
    fn check_targets<'i>(&mut self, tables: &[&'a Table], idents: impl Iterator<Item = &'i Ident>) {
        for ident in idents {
            self.check(tables, ident);
        }
    }

    fn check(&mut self, tables: &[&'a Table], ident: &Ident) {
        let name = ident.value.as_str();
        let lower = name.to_lowercase();
        let uncertain = match ident.quote_style {
            // MySQL 里双引号是字符串，SQLite 找不到列时也当作字符串
            Some('"') => !self.checker.quoted_names,
            Some(_) => false,
            None => {
                name.starts_with(['@', '#', '$', ':'])
                    || PSEUDO_COLUMNS.contains(&lower.as_str())
                    || ALL_KEYWORDS
                        .binary_search(&name.to_uppercase().as_str())
                        .is_ok()
                        && !COLUMN_KEYWORDS.contains(&lower.as_str())
            }
        };
        if uncertain
            || tables.is_empty()
            || tables.iter().any(|table| {
                table.columns.is_empty()
                    || table.columns.iter().any(|own| same(name, &own.name))
                    || self.checker.pending_column(&table.name, name)
            })
        {
            return;
        }
        let range = offset(self.text, ident.span.start).zip(offset(self.text, ident.span.end));
        let Some((start, end)) = range.filter(|(start, end)| start < end) else {
            return;
        };
        // 换进去的参数在原文里不是这个名字
        if self.text[start..end].trim_matches(['"', '`', '[', ']']) != name {
            return;
        }
        let mut owners = tables
            .iter()
            .map(|table| format!("`{}`", table.name))
            .collect::<Vec<_>>();
        owners.dedup();
        self.found
            .push((start..end, name.to_owned(), owners.join(", ")));
    }

    fn check_reference(&mut self, ident: &Ident) {
        let lower = ident.value.to_lowercase();
        let mut tables: Vec<&'a Table> = Vec::new();
        let mut level = self.scopes.len();
        while let Some(index) = level.checked_sub(1) {
            let scope = &self.scopes[index];
            if scope.unsure || scope.names.contains(&lower) {
                return;
            }
            tables.extend(&scope.tables);
            level = index - usize::from(scope.skips_parent && index > 0);
        }
        self.check(&tables, ident);
    }
}

fn targets(assignments: &[Assignment]) -> impl Iterator<Item = &Ident> {
    assignments
        .iter()
        .flat_map(|assignment| match &assignment.target {
            AssignmentTarget::ColumnName(name) => std::slice::from_ref(name),
            AssignmentTarget::Tuple(names) => names,
        })
        .filter_map(|name| match &name.0[..] {
            [part] => part.as_ident(),
            _ => None,
        })
}

impl Visitor for Names<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        let mut scope = Scope {
            skips_parent: self.separate.contains(&std::ptr::from_ref(query)),
            unsure: !query.pipe_operators.is_empty() || query.settings.is_some(),
            ..Scope::default()
        };
        for cte in query.with.iter().flat_map(|with| &with.cte_tables) {
            self.ctes.insert(cte.alias.name.value.to_lowercase());
            self.separate.insert(&*cte.query);
        }
        self.add_body(&mut scope, &query.body);
        self.scopes.push(scope);
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.scopes.pop();
        ControlFlow::Continue(())
    }

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        let mut scope = Scope::default();
        match statement {
            Statement::Query(_) => {}
            Statement::Insert(insert) => {
                let mut target = Scope::default();
                match &insert.table {
                    TableObject::TableName(name) => self.add_table(&mut target, name),
                    TableObject::TableFunction(_) => target.unsure = true,
                }
                if !target.unsure {
                    let tables = target.tables.clone();
                    self.check_targets(&tables, insert.columns.iter());
                    self.check_targets(&tables, targets(&insert.assignments));
                    match &insert.on {
                        Some(OnInsert::DuplicateKeyUpdate(assignments)) => {
                            self.check_targets(&tables, targets(assignments))
                        }
                        Some(OnInsert::OnConflict(conflict)) => {
                            if let Some(ConflictTarget::Columns(columns)) =
                                &conflict.conflict_target
                            {
                                self.check_targets(&tables, columns.iter());
                            }
                            if let OnConflictAction::DoUpdate(update) = &conflict.action {
                                self.check_targets(&tables, targets(&update.assignments));
                            }
                        }
                        _ => {}
                    }
                }
                scope = target;
                scope.names.insert("excluded".to_owned());
                let alias = insert.table_alias.iter();
                scope
                    .names
                    .extend(alias.map(|alias| alias.value.to_lowercase()));
                self.add_items(&mut scope, insert.returning.as_deref().unwrap_or_default());
                // `on duplicate key update` 里看得到 `select` 的表
                let selects = insert
                    .source
                    .as_ref()
                    .is_some_and(|source| !matches!(*source.body, SetExpr::Values(_)));
                scope.unsure |= insert.insert_alias.is_some()
                    || insert.partitioned.is_some()
                    || selects && matches!(insert.on, Some(OnInsert::DuplicateKeyUpdate(_)));
                self.separate
                    .extend(insert.source.iter().map(|source| &raw const **source));
            }
            Statement::Update(update) => {
                self.add_from(&mut scope, &update.table);
                if !scope.unsure {
                    let tables = scope.tables.clone();
                    self.check_targets(&tables, targets(&update.assignments));
                }
                match &update.from {
                    Some(
                        UpdateTableFromKind::BeforeSet(from) | UpdateTableFromKind::AfterSet(from),
                    ) => {
                        for from in from {
                            self.add_from(&mut scope, from);
                        }
                    }
                    None => {}
                }
                self.add_items(&mut scope, update.returning.as_deref().unwrap_or_default());
            }
            Statement::Delete(delete) => {
                let (FromTable::WithFromKeyword(from) | FromTable::WithoutKeyword(from)) =
                    &delete.from;
                for from in from.iter().chain(delete.using.iter().flatten()) {
                    self.add_from(&mut scope, from);
                }
                self.add_items(&mut scope, delete.returning.as_deref().unwrap_or_default());
            }
            _ => return ControlFlow::Break(()),
        }
        self.scopes.push(scope);
        ControlFlow::Continue(())
    }

    fn post_visit_statement(&mut self, _: &Statement) -> ControlFlow<()> {
        self.scopes.pop();
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        match expr {
            Expr::Identifier(ident) if !self.ignored.contains(&std::ptr::from_ref(expr)) => {
                self.check_reference(ident)
            }
            Expr::Function(function) => {
                let FunctionArguments::List(list) = &function.args else {
                    return ControlFlow::Continue(());
                };
                let name = function.name.to_string().to_lowercase();
                // `datediff(day, a, b)`、`convert(int, a)`
                let unit = name.starts_with("date")
                    || name.starts_with("time")
                    || name.contains("convert");
                for (index, arg) in list.args.iter().enumerate() {
                    match arg {
                        FunctionArg::ExprNamed { name, .. } => {
                            self.ignored.insert(name);
                        }
                        FunctionArg::Unnamed(sqlparser::ast::FunctionArgExpr::Expr(arg))
                            if unit && index == 0 =>
                        {
                            self.ignored.insert(arg);
                        }
                        _ => {}
                    }
                }
            }
            // PostgreSQL 的 `(组合类型).字段`
            Expr::CompoundFieldAccess { access_chain, .. } => {
                for access in access_chain {
                    if let AccessExpr::Dot(field) = access {
                        self.ignored.insert(field);
                    }
                }
            }
            // lambda 的参数、BigQuery 的结构体
            Expr::Lambda(_) | Expr::Named { .. } => return ControlFlow::Break(()),
            _ => {}
        }
        ControlFlow::Continue(())
    }
}
