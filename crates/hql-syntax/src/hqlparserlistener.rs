#![allow(nonstandard_style)]
// Generated from HqlParser.g4 by ANTLR 4.13.2

/*
 * SPDX-License-Identifier: Apache-2.0
 * Copyright Red Hat Inc. and Hibernate Authors
 * Modified for the Rust target: Java-specific code was removed.
 */

use antlr4rust::tree::ParseTreeListener;
use super::hqlparser::*;

pub trait HqlParserListener<'input> : ParseTreeListener<'input,HqlParserContextType>{
/**
 * Enter a parse tree produced by {@link HqlParser#statement}.
 * @param ctx the parse tree
 */
fn enter_statement(&mut self, _ctx: &StatementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#statement}.
 * @param ctx the parse tree
 */
fn exit_statement(&mut self, _ctx: &StatementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#selectStatement}.
 * @param ctx the parse tree
 */
fn enter_selectStatement(&mut self, _ctx: &SelectStatementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#selectStatement}.
 * @param ctx the parse tree
 */
fn exit_selectStatement(&mut self, _ctx: &SelectStatementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#subquery}.
 * @param ctx the parse tree
 */
fn enter_subquery(&mut self, _ctx: &SubqueryContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#subquery}.
 * @param ctx the parse tree
 */
fn exit_subquery(&mut self, _ctx: &SubqueryContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#targetEntity}.
 * @param ctx the parse tree
 */
fn enter_targetEntity(&mut self, _ctx: &TargetEntityContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#targetEntity}.
 * @param ctx the parse tree
 */
fn exit_targetEntity(&mut self, _ctx: &TargetEntityContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#deleteStatement}.
 * @param ctx the parse tree
 */
fn enter_deleteStatement(&mut self, _ctx: &DeleteStatementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#deleteStatement}.
 * @param ctx the parse tree
 */
fn exit_deleteStatement(&mut self, _ctx: &DeleteStatementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#updateStatement}.
 * @param ctx the parse tree
 */
fn enter_updateStatement(&mut self, _ctx: &UpdateStatementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#updateStatement}.
 * @param ctx the parse tree
 */
fn exit_updateStatement(&mut self, _ctx: &UpdateStatementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#setClause}.
 * @param ctx the parse tree
 */
fn enter_setClause(&mut self, _ctx: &SetClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#setClause}.
 * @param ctx the parse tree
 */
fn exit_setClause(&mut self, _ctx: &SetClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#assignment}.
 * @param ctx the parse tree
 */
fn enter_assignment(&mut self, _ctx: &AssignmentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#assignment}.
 * @param ctx the parse tree
 */
fn exit_assignment(&mut self, _ctx: &AssignmentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#insertStatement}.
 * @param ctx the parse tree
 */
fn enter_insertStatement(&mut self, _ctx: &InsertStatementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#insertStatement}.
 * @param ctx the parse tree
 */
fn exit_insertStatement(&mut self, _ctx: &InsertStatementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#targetFields}.
 * @param ctx the parse tree
 */
fn enter_targetFields(&mut self, _ctx: &TargetFieldsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#targetFields}.
 * @param ctx the parse tree
 */
fn exit_targetFields(&mut self, _ctx: &TargetFieldsContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#valuesList}.
 * @param ctx the parse tree
 */
fn enter_valuesList(&mut self, _ctx: &ValuesListContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#valuesList}.
 * @param ctx the parse tree
 */
fn exit_valuesList(&mut self, _ctx: &ValuesListContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code values}
 * labeled alternative in {@link HqlParser#orderedQueryorderedQueryorderedQueryfromRootfromRootfromRootjoinTargetjoinTargetjoinTargetpredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicateinListinListinListinListinListexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionparameterparametercollectionAggregateFunctioncollectionAggregateFunctionjsonTableColumnjsonTableColumnjsonTableColumnjsonTableColumnjsonTableColumnxmltableColumnxmltableColumnxmltableColumn}.
 * @param ctx the parse tree
 */
fn enter_values(&mut self, _ctx: &ValuesContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code values}
 * labeled alternative in {@link HqlParser#orderedQueryorderedQueryorderedQueryfromRootfromRootfromRootjoinTargetjoinTargetjoinTargetpredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicatepredicateinListinListinListinListinListexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionexpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionprimaryExpressionparameterparametercollectionAggregateFunctioncollectionAggregateFunctionjsonTableColumnjsonTableColumnjsonTableColumnjsonTableColumnjsonTableColumnxmltableColumnxmltableColumnxmltableColumn}.
 * @param ctx the parse tree
 */
fn exit_values(&mut self, _ctx: &ValuesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#conflictClause}.
 * @param ctx the parse tree
 */
fn enter_conflictClause(&mut self, _ctx: &ConflictClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#conflictClause}.
 * @param ctx the parse tree
 */
fn exit_conflictClause(&mut self, _ctx: &ConflictClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#conflictTarget}.
 * @param ctx the parse tree
 */
fn enter_conflictTarget(&mut self, _ctx: &ConflictTargetContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#conflictTarget}.
 * @param ctx the parse tree
 */
fn exit_conflictTarget(&mut self, _ctx: &ConflictTargetContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#conflictAction}.
 * @param ctx the parse tree
 */
fn enter_conflictAction(&mut self, _ctx: &ConflictActionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#conflictAction}.
 * @param ctx the parse tree
 */
fn exit_conflictAction(&mut self, _ctx: &ConflictActionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#withClause}.
 * @param ctx the parse tree
 */
fn enter_withClause(&mut self, _ctx: &WithClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#withClause}.
 * @param ctx the parse tree
 */
fn exit_withClause(&mut self, _ctx: &WithClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#cte}.
 * @param ctx the parse tree
 */
fn enter_cte(&mut self, _ctx: &CteContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#cte}.
 * @param ctx the parse tree
 */
fn exit_cte(&mut self, _ctx: &CteContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#cteAttributes}.
 * @param ctx the parse tree
 */
fn enter_cteAttributes(&mut self, _ctx: &CteAttributesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#cteAttributes}.
 * @param ctx the parse tree
 */
fn exit_cteAttributes(&mut self, _ctx: &CteAttributesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#searchClause}.
 * @param ctx the parse tree
 */
fn enter_searchClause(&mut self, _ctx: &SearchClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#searchClause}.
 * @param ctx the parse tree
 */
fn exit_searchClause(&mut self, _ctx: &SearchClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#searchSpecifications}.
 * @param ctx the parse tree
 */
fn enter_searchSpecifications(&mut self, _ctx: &SearchSpecificationsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#searchSpecifications}.
 * @param ctx the parse tree
 */
fn exit_searchSpecifications(&mut self, _ctx: &SearchSpecificationsContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#searchSpecification}.
 * @param ctx the parse tree
 */
fn enter_searchSpecification(&mut self, _ctx: &SearchSpecificationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#searchSpecification}.
 * @param ctx the parse tree
 */
fn exit_searchSpecification(&mut self, _ctx: &SearchSpecificationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#cycleClause}.
 * @param ctx the parse tree
 */
fn enter_cycleClause(&mut self, _ctx: &CycleClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#cycleClause}.
 * @param ctx the parse tree
 */
fn exit_cycleClause(&mut self, _ctx: &CycleClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#queryExpression}.
 * @param ctx the parse tree
 */
fn enter_queryExpression(&mut self, _ctx: &QueryExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#queryExpression}.
 * @param ctx the parse tree
 */
fn exit_queryExpression(&mut self, _ctx: &QueryExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code QuerySpecExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn enter_QuerySpecExpression(&mut self, _ctx: &QuerySpecExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code QuerySpecExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn exit_QuerySpecExpression(&mut self, _ctx: &QuerySpecExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NestedQueryExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn enter_NestedQueryExpression(&mut self, _ctx: &NestedQueryExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NestedQueryExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn exit_NestedQueryExpression(&mut self, _ctx: &NestedQueryExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code QueryOrderExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn enter_QueryOrderExpression(&mut self, _ctx: &QueryOrderExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code QueryOrderExpression}
 * labeled alternative in {@link HqlParser#orderedQuery}.
 * @param ctx the parse tree
 */
fn exit_QueryOrderExpression(&mut self, _ctx: &QueryOrderExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#setOperator}.
 * @param ctx the parse tree
 */
fn enter_setOperator(&mut self, _ctx: &SetOperatorContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#setOperator}.
 * @param ctx the parse tree
 */
fn exit_setOperator(&mut self, _ctx: &SetOperatorContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#limitOffset}.
 * @param ctx the parse tree
 */
fn enter_limitOffset(&mut self, _ctx: &LimitOffsetContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#limitOffset}.
 * @param ctx the parse tree
 */
fn exit_limitOffset(&mut self, _ctx: &LimitOffsetContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#query}.
 * @param ctx the parse tree
 */
fn enter_query(&mut self, _ctx: &QueryContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#query}.
 * @param ctx the parse tree
 */
fn exit_query(&mut self, _ctx: &QueryContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#fromClause}.
 * @param ctx the parse tree
 */
fn enter_fromClause(&mut self, _ctx: &FromClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#fromClause}.
 * @param ctx the parse tree
 */
fn exit_fromClause(&mut self, _ctx: &FromClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityWithJoins}.
 * @param ctx the parse tree
 */
fn enter_entityWithJoins(&mut self, _ctx: &EntityWithJoinsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityWithJoins}.
 * @param ctx the parse tree
 */
fn exit_entityWithJoins(&mut self, _ctx: &EntityWithJoinsContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code RootEntity}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn enter_RootEntity(&mut self, _ctx: &RootEntityContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code RootEntity}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn exit_RootEntity(&mut self, _ctx: &RootEntityContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code RootSubquery}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn enter_RootSubquery(&mut self, _ctx: &RootSubqueryContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code RootSubquery}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn exit_RootSubquery(&mut self, _ctx: &RootSubqueryContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code RootFunction}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn enter_RootFunction(&mut self, _ctx: &RootFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code RootFunction}
 * labeled alternative in {@link HqlParser#fromRoot}.
 * @param ctx the parse tree
 */
fn exit_RootFunction(&mut self, _ctx: &RootFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityName}.
 * @param ctx the parse tree
 */
fn enter_entityName(&mut self, _ctx: &EntityNameContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityName}.
 * @param ctx the parse tree
 */
fn exit_entityName(&mut self, _ctx: &EntityNameContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#variable}.
 * @param ctx the parse tree
 */
fn enter_variable(&mut self, _ctx: &VariableContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#variable}.
 * @param ctx the parse tree
 */
fn exit_variable(&mut self, _ctx: &VariableContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#crossJoin}.
 * @param ctx the parse tree
 */
fn enter_crossJoin(&mut self, _ctx: &CrossJoinContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#crossJoin}.
 * @param ctx the parse tree
 */
fn exit_crossJoin(&mut self, _ctx: &CrossJoinContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jpaCollectionJoin}.
 * @param ctx the parse tree
 */
fn enter_jpaCollectionJoin(&mut self, _ctx: &JpaCollectionJoinContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jpaCollectionJoin}.
 * @param ctx the parse tree
 */
fn exit_jpaCollectionJoin(&mut self, _ctx: &JpaCollectionJoinContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#join}.
 * @param ctx the parse tree
 */
fn enter_join(&mut self, _ctx: &JoinContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#join}.
 * @param ctx the parse tree
 */
fn exit_join(&mut self, _ctx: &JoinContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#joinType}.
 * @param ctx the parse tree
 */
fn enter_joinType(&mut self, _ctx: &JoinTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#joinType}.
 * @param ctx the parse tree
 */
fn exit_joinType(&mut self, _ctx: &JoinTypeContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JoinPath}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn enter_JoinPath(&mut self, _ctx: &JoinPathContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JoinPath}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn exit_JoinPath(&mut self, _ctx: &JoinPathContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JoinSubquery}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn enter_JoinSubquery(&mut self, _ctx: &JoinSubqueryContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JoinSubquery}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn exit_JoinSubquery(&mut self, _ctx: &JoinSubqueryContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JoinFunction}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn enter_JoinFunction(&mut self, _ctx: &JoinFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JoinFunction}
 * labeled alternative in {@link HqlParser#joinTarget}.
 * @param ctx the parse tree
 */
fn exit_JoinFunction(&mut self, _ctx: &JoinFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#joinRestriction}.
 * @param ctx the parse tree
 */
fn enter_joinRestriction(&mut self, _ctx: &JoinRestrictionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#joinRestriction}.
 * @param ctx the parse tree
 */
fn exit_joinRestriction(&mut self, _ctx: &JoinRestrictionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#selectClause}.
 * @param ctx the parse tree
 */
fn enter_selectClause(&mut self, _ctx: &SelectClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#selectClause}.
 * @param ctx the parse tree
 */
fn exit_selectClause(&mut self, _ctx: &SelectClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#selectionList}.
 * @param ctx the parse tree
 */
fn enter_selectionList(&mut self, _ctx: &SelectionListContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#selectionList}.
 * @param ctx the parse tree
 */
fn exit_selectionList(&mut self, _ctx: &SelectionListContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#selection}.
 * @param ctx the parse tree
 */
fn enter_selection(&mut self, _ctx: &SelectionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#selection}.
 * @param ctx the parse tree
 */
fn exit_selection(&mut self, _ctx: &SelectionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#selectExpression}.
 * @param ctx the parse tree
 */
fn enter_selectExpression(&mut self, _ctx: &SelectExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#selectExpression}.
 * @param ctx the parse tree
 */
fn exit_selectExpression(&mut self, _ctx: &SelectExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#mapEntrySelection}.
 * @param ctx the parse tree
 */
fn enter_mapEntrySelection(&mut self, _ctx: &MapEntrySelectionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#mapEntrySelection}.
 * @param ctx the parse tree
 */
fn exit_mapEntrySelection(&mut self, _ctx: &MapEntrySelectionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantiation}.
 * @param ctx the parse tree
 */
fn enter_instantiation(&mut self, _ctx: &InstantiationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantiation}.
 * @param ctx the parse tree
 */
fn exit_instantiation(&mut self, _ctx: &InstantiationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantiationTarget}.
 * @param ctx the parse tree
 */
fn enter_instantiationTarget(&mut self, _ctx: &InstantiationTargetContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantiationTarget}.
 * @param ctx the parse tree
 */
fn exit_instantiationTarget(&mut self, _ctx: &InstantiationTargetContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantiationArguments}.
 * @param ctx the parse tree
 */
fn enter_instantiationArguments(&mut self, _ctx: &InstantiationArgumentsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantiationArguments}.
 * @param ctx the parse tree
 */
fn exit_instantiationArguments(&mut self, _ctx: &InstantiationArgumentsContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantiationArgument}.
 * @param ctx the parse tree
 */
fn enter_instantiationArgument(&mut self, _ctx: &InstantiationArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantiationArgument}.
 * @param ctx the parse tree
 */
fn exit_instantiationArgument(&mut self, _ctx: &InstantiationArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantiationArgumentExpression}.
 * @param ctx the parse tree
 */
fn enter_instantiationArgumentExpression(&mut self, _ctx: &InstantiationArgumentExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantiationArgumentExpression}.
 * @param ctx the parse tree
 */
fn exit_instantiationArgumentExpression(&mut self, _ctx: &InstantiationArgumentExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jpaSelectObjectSyntax}.
 * @param ctx the parse tree
 */
fn enter_jpaSelectObjectSyntax(&mut self, _ctx: &JpaSelectObjectSyntaxContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jpaSelectObjectSyntax}.
 * @param ctx the parse tree
 */
fn exit_jpaSelectObjectSyntax(&mut self, _ctx: &JpaSelectObjectSyntaxContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#simplePath}.
 * @param ctx the parse tree
 */
fn enter_simplePath(&mut self, _ctx: &SimplePathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#simplePath}.
 * @param ctx the parse tree
 */
fn exit_simplePath(&mut self, _ctx: &SimplePathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#simplePathElement}.
 * @param ctx the parse tree
 */
fn enter_simplePathElement(&mut self, _ctx: &SimplePathElementContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#simplePathElement}.
 * @param ctx the parse tree
 */
fn exit_simplePathElement(&mut self, _ctx: &SimplePathElementContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#path}.
 * @param ctx the parse tree
 */
fn enter_path(&mut self, _ctx: &PathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#path}.
 * @param ctx the parse tree
 */
fn exit_path(&mut self, _ctx: &PathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#pathContinuation}.
 * @param ctx the parse tree
 */
fn enter_pathContinuation(&mut self, _ctx: &PathContinuationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#pathContinuation}.
 * @param ctx the parse tree
 */
fn exit_pathContinuation(&mut self, _ctx: &PathContinuationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#syntacticDomainPath}.
 * @param ctx the parse tree
 */
fn enter_syntacticDomainPath(&mut self, _ctx: &SyntacticDomainPathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#syntacticDomainPath}.
 * @param ctx the parse tree
 */
fn exit_syntacticDomainPath(&mut self, _ctx: &SyntacticDomainPathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#generalPathFragment}.
 * @param ctx the parse tree
 */
fn enter_generalPathFragment(&mut self, _ctx: &GeneralPathFragmentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#generalPathFragment}.
 * @param ctx the parse tree
 */
fn exit_generalPathFragment(&mut self, _ctx: &GeneralPathFragmentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#indexedPathAccessFragment}.
 * @param ctx the parse tree
 */
fn enter_indexedPathAccessFragment(&mut self, _ctx: &IndexedPathAccessFragmentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#indexedPathAccessFragment}.
 * @param ctx the parse tree
 */
fn exit_indexedPathAccessFragment(&mut self, _ctx: &IndexedPathAccessFragmentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#slicedPathAccessFragment}.
 * @param ctx the parse tree
 */
fn enter_slicedPathAccessFragment(&mut self, _ctx: &SlicedPathAccessFragmentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#slicedPathAccessFragment}.
 * @param ctx the parse tree
 */
fn exit_slicedPathAccessFragment(&mut self, _ctx: &SlicedPathAccessFragmentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#treatedNavigablePath}.
 * @param ctx the parse tree
 */
fn enter_treatedNavigablePath(&mut self, _ctx: &TreatedNavigablePathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#treatedNavigablePath}.
 * @param ctx the parse tree
 */
fn exit_treatedNavigablePath(&mut self, _ctx: &TreatedNavigablePathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collectionValueNavigablePath}.
 * @param ctx the parse tree
 */
fn enter_collectionValueNavigablePath(&mut self, _ctx: &CollectionValueNavigablePathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collectionValueNavigablePath}.
 * @param ctx the parse tree
 */
fn exit_collectionValueNavigablePath(&mut self, _ctx: &CollectionValueNavigablePathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#mapKeyNavigablePath}.
 * @param ctx the parse tree
 */
fn enter_mapKeyNavigablePath(&mut self, _ctx: &MapKeyNavigablePathContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#mapKeyNavigablePath}.
 * @param ctx the parse tree
 */
fn exit_mapKeyNavigablePath(&mut self, _ctx: &MapKeyNavigablePathContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#groupByClause}.
 * @param ctx the parse tree
 */
fn enter_groupByClause(&mut self, _ctx: &GroupByClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#groupByClause}.
 * @param ctx the parse tree
 */
fn exit_groupByClause(&mut self, _ctx: &GroupByClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#groupByExpression}.
 * @param ctx the parse tree
 */
fn enter_groupByExpression(&mut self, _ctx: &GroupByExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#groupByExpression}.
 * @param ctx the parse tree
 */
fn exit_groupByExpression(&mut self, _ctx: &GroupByExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#havingClause}.
 * @param ctx the parse tree
 */
fn enter_havingClause(&mut self, _ctx: &HavingClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#havingClause}.
 * @param ctx the parse tree
 */
fn exit_havingClause(&mut self, _ctx: &HavingClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#orderByClause}.
 * @param ctx the parse tree
 */
fn enter_orderByClause(&mut self, _ctx: &OrderByClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#orderByClause}.
 * @param ctx the parse tree
 */
fn exit_orderByClause(&mut self, _ctx: &OrderByClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#orderByFragment}.
 * @param ctx the parse tree
 */
fn enter_orderByFragment(&mut self, _ctx: &OrderByFragmentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#orderByFragment}.
 * @param ctx the parse tree
 */
fn exit_orderByFragment(&mut self, _ctx: &OrderByFragmentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#sortSpecification}.
 * @param ctx the parse tree
 */
fn enter_sortSpecification(&mut self, _ctx: &SortSpecificationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#sortSpecification}.
 * @param ctx the parse tree
 */
fn exit_sortSpecification(&mut self, _ctx: &SortSpecificationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#nullsPrecedence}.
 * @param ctx the parse tree
 */
fn enter_nullsPrecedence(&mut self, _ctx: &NullsPrecedenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#nullsPrecedence}.
 * @param ctx the parse tree
 */
fn exit_nullsPrecedence(&mut self, _ctx: &NullsPrecedenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#sortExpression}.
 * @param ctx the parse tree
 */
fn enter_sortExpression(&mut self, _ctx: &SortExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#sortExpression}.
 * @param ctx the parse tree
 */
fn exit_sortExpression(&mut self, _ctx: &SortExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#sortDirection}.
 * @param ctx the parse tree
 */
fn enter_sortDirection(&mut self, _ctx: &SortDirectionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#sortDirection}.
 * @param ctx the parse tree
 */
fn exit_sortDirection(&mut self, _ctx: &SortDirectionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collateFunction}.
 * @param ctx the parse tree
 */
fn enter_collateFunction(&mut self, _ctx: &CollateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collateFunction}.
 * @param ctx the parse tree
 */
fn exit_collateFunction(&mut self, _ctx: &CollateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collation}.
 * @param ctx the parse tree
 */
fn enter_collation(&mut self, _ctx: &CollationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collation}.
 * @param ctx the parse tree
 */
fn exit_collation(&mut self, _ctx: &CollationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#limitClause}.
 * @param ctx the parse tree
 */
fn enter_limitClause(&mut self, _ctx: &LimitClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#limitClause}.
 * @param ctx the parse tree
 */
fn exit_limitClause(&mut self, _ctx: &LimitClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetClause}.
 * @param ctx the parse tree
 */
fn enter_offsetClause(&mut self, _ctx: &OffsetClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetClause}.
 * @param ctx the parse tree
 */
fn exit_offsetClause(&mut self, _ctx: &OffsetClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#fetchClause}.
 * @param ctx the parse tree
 */
fn enter_fetchClause(&mut self, _ctx: &FetchClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#fetchClause}.
 * @param ctx the parse tree
 */
fn exit_fetchClause(&mut self, _ctx: &FetchClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#fetchCountOrPercent}.
 * @param ctx the parse tree
 */
fn enter_fetchCountOrPercent(&mut self, _ctx: &FetchCountOrPercentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#fetchCountOrPercent}.
 * @param ctx the parse tree
 */
fn exit_fetchCountOrPercent(&mut self, _ctx: &FetchCountOrPercentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#parameterOrIntegerLiteral}.
 * @param ctx the parse tree
 */
fn enter_parameterOrIntegerLiteral(&mut self, _ctx: &ParameterOrIntegerLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#parameterOrIntegerLiteral}.
 * @param ctx the parse tree
 */
fn exit_parameterOrIntegerLiteral(&mut self, _ctx: &ParameterOrIntegerLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#parameterOrNumberLiteral}.
 * @param ctx the parse tree
 */
fn enter_parameterOrNumberLiteral(&mut self, _ctx: &ParameterOrNumberLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#parameterOrNumberLiteral}.
 * @param ctx the parse tree
 */
fn exit_parameterOrNumberLiteral(&mut self, _ctx: &ParameterOrNumberLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#whereClause}.
 * @param ctx the parse tree
 */
fn enter_whereClause(&mut self, _ctx: &WhereClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#whereClause}.
 * @param ctx the parse tree
 */
fn exit_whereClause(&mut self, _ctx: &WhereClauseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BinaryExpressionPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_BinaryExpressionPredicate(&mut self, _ctx: &BinaryExpressionPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BinaryExpressionPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_BinaryExpressionPredicate(&mut self, _ctx: &BinaryExpressionPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code UnaryIsPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_UnaryIsPredicate(&mut self, _ctx: &UnaryIsPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code UnaryIsPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_UnaryIsPredicate(&mut self, _ctx: &UnaryIsPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BetweenPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_BetweenPredicate(&mut self, _ctx: &BetweenPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BetweenPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_BetweenPredicate(&mut self, _ctx: &BetweenPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ExistsPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_ExistsPredicate(&mut self, _ctx: &ExistsPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ExistsPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_ExistsPredicate(&mut self, _ctx: &ExistsPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code AndPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_AndPredicate(&mut self, _ctx: &AndPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code AndPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_AndPredicate(&mut self, _ctx: &AndPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code GroupedPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_GroupedPredicate(&mut self, _ctx: &GroupedPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code GroupedPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_GroupedPredicate(&mut self, _ctx: &GroupedPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code LikePredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_LikePredicate(&mut self, _ctx: &LikePredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code LikePredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_LikePredicate(&mut self, _ctx: &LikePredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code InPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_InPredicate(&mut self, _ctx: &InPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code InPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_InPredicate(&mut self, _ctx: &InPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ExistsCollectionPartPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_ExistsCollectionPartPredicate(&mut self, _ctx: &ExistsCollectionPartPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ExistsCollectionPartPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_ExistsCollectionPartPredicate(&mut self, _ctx: &ExistsCollectionPartPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NegatedPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_NegatedPredicate(&mut self, _ctx: &NegatedPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NegatedPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_NegatedPredicate(&mut self, _ctx: &NegatedPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BooleanExpressionPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_BooleanExpressionPredicate(&mut self, _ctx: &BooleanExpressionPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BooleanExpressionPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_BooleanExpressionPredicate(&mut self, _ctx: &BooleanExpressionPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code OrPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_OrPredicate(&mut self, _ctx: &OrPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code OrPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_OrPredicate(&mut self, _ctx: &OrPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code MemberOfPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn enter_MemberOfPredicate(&mut self, _ctx: &MemberOfPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code MemberOfPredicate}
 * labeled alternative in {@link HqlParser#predicate}.
 * @param ctx the parse tree
 */
fn exit_MemberOfPredicate(&mut self, _ctx: &MemberOfPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code PersistentCollectionReferenceInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn enter_PersistentCollectionReferenceInList(&mut self, _ctx: &PersistentCollectionReferenceInListContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code PersistentCollectionReferenceInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn exit_PersistentCollectionReferenceInList(&mut self, _ctx: &PersistentCollectionReferenceInListContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ExplicitTupleInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn enter_ExplicitTupleInList(&mut self, _ctx: &ExplicitTupleInListContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ExplicitTupleInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn exit_ExplicitTupleInList(&mut self, _ctx: &ExplicitTupleInListContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code SubqueryInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn enter_SubqueryInList(&mut self, _ctx: &SubqueryInListContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code SubqueryInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn exit_SubqueryInList(&mut self, _ctx: &SubqueryInListContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ParamInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn enter_ParamInList(&mut self, _ctx: &ParamInListContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ParamInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn exit_ParamInList(&mut self, _ctx: &ParamInListContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ArrayInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn enter_ArrayInList(&mut self, _ctx: &ArrayInListContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ArrayInList}
 * labeled alternative in {@link HqlParser#inList}.
 * @param ctx the parse tree
 */
fn exit_ArrayInList(&mut self, _ctx: &ArrayInListContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#likeEscape}.
 * @param ctx the parse tree
 */
fn enter_likeEscape(&mut self, _ctx: &LikeEscapeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#likeEscape}.
 * @param ctx the parse tree
 */
fn exit_likeEscape(&mut self, _ctx: &LikeEscapeContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code AdditionExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_AdditionExpression(&mut self, _ctx: &AdditionExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code AdditionExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_AdditionExpression(&mut self, _ctx: &AdditionExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FromDurationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_FromDurationExpression(&mut self, _ctx: &FromDurationExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FromDurationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_FromDurationExpression(&mut self, _ctx: &FromDurationExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BarePrimaryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_BarePrimaryExpression(&mut self, _ctx: &BarePrimaryExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BarePrimaryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_BarePrimaryExpression(&mut self, _ctx: &BarePrimaryExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code TupleExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_TupleExpression(&mut self, _ctx: &TupleExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code TupleExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_TupleExpression(&mut self, _ctx: &TupleExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code UnaryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_UnaryExpression(&mut self, _ctx: &UnaryExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code UnaryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_UnaryExpression(&mut self, _ctx: &UnaryExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code GroupedExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_GroupedExpression(&mut self, _ctx: &GroupedExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code GroupedExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_GroupedExpression(&mut self, _ctx: &GroupedExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ConcatenationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_ConcatenationExpression(&mut self, _ctx: &ConcatenationExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ConcatenationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_ConcatenationExpression(&mut self, _ctx: &ConcatenationExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code MultiplicationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_MultiplicationExpression(&mut self, _ctx: &MultiplicationExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code MultiplicationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_MultiplicationExpression(&mut self, _ctx: &MultiplicationExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ToDurationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_ToDurationExpression(&mut self, _ctx: &ToDurationExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ToDurationExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_ToDurationExpression(&mut self, _ctx: &ToDurationExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code SubqueryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_SubqueryExpression(&mut self, _ctx: &SubqueryExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code SubqueryExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_SubqueryExpression(&mut self, _ctx: &SubqueryExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code UnaryNumericLiteralExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn enter_UnaryNumericLiteralExpression(&mut self, _ctx: &UnaryNumericLiteralExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code UnaryNumericLiteralExpression}
 * labeled alternative in {@link HqlParser#expression}.
 * @param ctx the parse tree
 */
fn exit_UnaryNumericLiteralExpression(&mut self, _ctx: &UnaryNumericLiteralExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code CaseExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_CaseExpression(&mut self, _ctx: &CaseExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code CaseExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_CaseExpression(&mut self, _ctx: &CaseExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code LiteralExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_LiteralExpression(&mut self, _ctx: &LiteralExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code LiteralExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_LiteralExpression(&mut self, _ctx: &LiteralExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ParameterExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_ParameterExpression(&mut self, _ctx: &ParameterExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ParameterExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_ParameterExpression(&mut self, _ctx: &ParameterExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EntityTypeExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_EntityTypeExpression(&mut self, _ctx: &EntityTypeExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EntityTypeExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_EntityTypeExpression(&mut self, _ctx: &EntityTypeExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EntityIdExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_EntityIdExpression(&mut self, _ctx: &EntityIdExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EntityIdExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_EntityIdExpression(&mut self, _ctx: &EntityIdExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EntityVersionExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_EntityVersionExpression(&mut self, _ctx: &EntityVersionExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EntityVersionExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_EntityVersionExpression(&mut self, _ctx: &EntityVersionExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EntityNaturalIdExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_EntityNaturalIdExpression(&mut self, _ctx: &EntityNaturalIdExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EntityNaturalIdExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_EntityNaturalIdExpression(&mut self, _ctx: &EntityNaturalIdExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code SyntacticPathExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_SyntacticPathExpression(&mut self, _ctx: &SyntacticPathExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code SyntacticPathExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_SyntacticPathExpression(&mut self, _ctx: &SyntacticPathExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FunctionExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_FunctionExpression(&mut self, _ctx: &FunctionExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FunctionExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_FunctionExpression(&mut self, _ctx: &FunctionExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code GeneralPathExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn enter_GeneralPathExpression(&mut self, _ctx: &GeneralPathExpressionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code GeneralPathExpression}
 * labeled alternative in {@link HqlParser#primaryExpression}.
 * @param ctx the parse tree
 */
fn exit_GeneralPathExpression(&mut self, _ctx: &GeneralPathExpressionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#expressionOrPredicate}.
 * @param ctx the parse tree
 */
fn enter_expressionOrPredicate(&mut self, _ctx: &ExpressionOrPredicateContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#expressionOrPredicate}.
 * @param ctx the parse tree
 */
fn exit_expressionOrPredicate(&mut self, _ctx: &ExpressionOrPredicateContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collectionQuantifier}.
 * @param ctx the parse tree
 */
fn enter_collectionQuantifier(&mut self, _ctx: &CollectionQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collectionQuantifier}.
 * @param ctx the parse tree
 */
fn exit_collectionQuantifier(&mut self, _ctx: &CollectionQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#elementValueQuantifier}.
 * @param ctx the parse tree
 */
fn enter_elementValueQuantifier(&mut self, _ctx: &ElementValueQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#elementValueQuantifier}.
 * @param ctx the parse tree
 */
fn exit_elementValueQuantifier(&mut self, _ctx: &ElementValueQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#indexKeyQuantifier}.
 * @param ctx the parse tree
 */
fn enter_indexKeyQuantifier(&mut self, _ctx: &IndexKeyQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#indexKeyQuantifier}.
 * @param ctx the parse tree
 */
fn exit_indexKeyQuantifier(&mut self, _ctx: &IndexKeyQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#elementsValuesQuantifier}.
 * @param ctx the parse tree
 */
fn enter_elementsValuesQuantifier(&mut self, _ctx: &ElementsValuesQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#elementsValuesQuantifier}.
 * @param ctx the parse tree
 */
fn exit_elementsValuesQuantifier(&mut self, _ctx: &ElementsValuesQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#indicesKeysQuantifier}.
 * @param ctx the parse tree
 */
fn enter_indicesKeysQuantifier(&mut self, _ctx: &IndicesKeysQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#indicesKeysQuantifier}.
 * @param ctx the parse tree
 */
fn exit_indicesKeysQuantifier(&mut self, _ctx: &IndicesKeysQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#multiplicativeOperator}.
 * @param ctx the parse tree
 */
fn enter_multiplicativeOperator(&mut self, _ctx: &MultiplicativeOperatorContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#multiplicativeOperator}.
 * @param ctx the parse tree
 */
fn exit_multiplicativeOperator(&mut self, _ctx: &MultiplicativeOperatorContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#additiveOperator}.
 * @param ctx the parse tree
 */
fn enter_additiveOperator(&mut self, _ctx: &AdditiveOperatorContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#additiveOperator}.
 * @param ctx the parse tree
 */
fn exit_additiveOperator(&mut self, _ctx: &AdditiveOperatorContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#signOperator}.
 * @param ctx the parse tree
 */
fn enter_signOperator(&mut self, _ctx: &SignOperatorContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#signOperator}.
 * @param ctx the parse tree
 */
fn exit_signOperator(&mut self, _ctx: &SignOperatorContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityTypeReference}.
 * @param ctx the parse tree
 */
fn enter_entityTypeReference(&mut self, _ctx: &EntityTypeReferenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityTypeReference}.
 * @param ctx the parse tree
 */
fn exit_entityTypeReference(&mut self, _ctx: &EntityTypeReferenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityIdReference}.
 * @param ctx the parse tree
 */
fn enter_entityIdReference(&mut self, _ctx: &EntityIdReferenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityIdReference}.
 * @param ctx the parse tree
 */
fn exit_entityIdReference(&mut self, _ctx: &EntityIdReferenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityVersionReference}.
 * @param ctx the parse tree
 */
fn enter_entityVersionReference(&mut self, _ctx: &EntityVersionReferenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityVersionReference}.
 * @param ctx the parse tree
 */
fn exit_entityVersionReference(&mut self, _ctx: &EntityVersionReferenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#entityNaturalIdReference}.
 * @param ctx the parse tree
 */
fn enter_entityNaturalIdReference(&mut self, _ctx: &EntityNaturalIdReferenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#entityNaturalIdReference}.
 * @param ctx the parse tree
 */
fn exit_entityNaturalIdReference(&mut self, _ctx: &EntityNaturalIdReferenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#toOneFkReference}.
 * @param ctx the parse tree
 */
fn enter_toOneFkReference(&mut self, _ctx: &ToOneFkReferenceContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#toOneFkReference}.
 * @param ctx the parse tree
 */
fn exit_toOneFkReference(&mut self, _ctx: &ToOneFkReferenceContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#caseList}.
 * @param ctx the parse tree
 */
fn enter_caseList(&mut self, _ctx: &CaseListContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#caseList}.
 * @param ctx the parse tree
 */
fn exit_caseList(&mut self, _ctx: &CaseListContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#simpleCaseList}.
 * @param ctx the parse tree
 */
fn enter_simpleCaseList(&mut self, _ctx: &SimpleCaseListContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#simpleCaseList}.
 * @param ctx the parse tree
 */
fn exit_simpleCaseList(&mut self, _ctx: &SimpleCaseListContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#simpleCaseWhen}.
 * @param ctx the parse tree
 */
fn enter_simpleCaseWhen(&mut self, _ctx: &SimpleCaseWhenContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#simpleCaseWhen}.
 * @param ctx the parse tree
 */
fn exit_simpleCaseWhen(&mut self, _ctx: &SimpleCaseWhenContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#caseOtherwise}.
 * @param ctx the parse tree
 */
fn enter_caseOtherwise(&mut self, _ctx: &CaseOtherwiseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#caseOtherwise}.
 * @param ctx the parse tree
 */
fn exit_caseOtherwise(&mut self, _ctx: &CaseOtherwiseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#searchedCaseList}.
 * @param ctx the parse tree
 */
fn enter_searchedCaseList(&mut self, _ctx: &SearchedCaseListContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#searchedCaseList}.
 * @param ctx the parse tree
 */
fn exit_searchedCaseList(&mut self, _ctx: &SearchedCaseListContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#searchedCaseWhen}.
 * @param ctx the parse tree
 */
fn enter_searchedCaseWhen(&mut self, _ctx: &SearchedCaseWhenContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#searchedCaseWhen}.
 * @param ctx the parse tree
 */
fn exit_searchedCaseWhen(&mut self, _ctx: &SearchedCaseWhenContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#literal}.
 * @param ctx the parse tree
 */
fn enter_literal(&mut self, _ctx: &LiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#literal}.
 * @param ctx the parse tree
 */
fn exit_literal(&mut self, _ctx: &LiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#booleanLiteral}.
 * @param ctx the parse tree
 */
fn enter_booleanLiteral(&mut self, _ctx: &BooleanLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#booleanLiteral}.
 * @param ctx the parse tree
 */
fn exit_booleanLiteral(&mut self, _ctx: &BooleanLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#numericLiteral}.
 * @param ctx the parse tree
 */
fn enter_numericLiteral(&mut self, _ctx: &NumericLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#numericLiteral}.
 * @param ctx the parse tree
 */
fn exit_numericLiteral(&mut self, _ctx: &NumericLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#binaryLiteral}.
 * @param ctx the parse tree
 */
fn enter_binaryLiteral(&mut self, _ctx: &BinaryLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#binaryLiteral}.
 * @param ctx the parse tree
 */
fn exit_binaryLiteral(&mut self, _ctx: &BinaryLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#temporalLiteral}.
 * @param ctx the parse tree
 */
fn enter_temporalLiteral(&mut self, _ctx: &TemporalLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#temporalLiteral}.
 * @param ctx the parse tree
 */
fn exit_temporalLiteral(&mut self, _ctx: &TemporalLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#dateTimeLiteral}.
 * @param ctx the parse tree
 */
fn enter_dateTimeLiteral(&mut self, _ctx: &DateTimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#dateTimeLiteral}.
 * @param ctx the parse tree
 */
fn exit_dateTimeLiteral(&mut self, _ctx: &DateTimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#localDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn enter_localDateTimeLiteral(&mut self, _ctx: &LocalDateTimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#localDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn exit_localDateTimeLiteral(&mut self, _ctx: &LocalDateTimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#zonedDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn enter_zonedDateTimeLiteral(&mut self, _ctx: &ZonedDateTimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#zonedDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn exit_zonedDateTimeLiteral(&mut self, _ctx: &ZonedDateTimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn enter_offsetDateTimeLiteral(&mut self, _ctx: &OffsetDateTimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetDateTimeLiteral}.
 * @param ctx the parse tree
 */
fn exit_offsetDateTimeLiteral(&mut self, _ctx: &OffsetDateTimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#dateLiteral}.
 * @param ctx the parse tree
 */
fn enter_dateLiteral(&mut self, _ctx: &DateLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#dateLiteral}.
 * @param ctx the parse tree
 */
fn exit_dateLiteral(&mut self, _ctx: &DateLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#timeLiteral}.
 * @param ctx the parse tree
 */
fn enter_timeLiteral(&mut self, _ctx: &TimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#timeLiteral}.
 * @param ctx the parse tree
 */
fn exit_timeLiteral(&mut self, _ctx: &TimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#dateTime}.
 * @param ctx the parse tree
 */
fn enter_dateTime(&mut self, _ctx: &DateTimeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#dateTime}.
 * @param ctx the parse tree
 */
fn exit_dateTime(&mut self, _ctx: &DateTimeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#localDateTime}.
 * @param ctx the parse tree
 */
fn enter_localDateTime(&mut self, _ctx: &LocalDateTimeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#localDateTime}.
 * @param ctx the parse tree
 */
fn exit_localDateTime(&mut self, _ctx: &LocalDateTimeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#zonedDateTime}.
 * @param ctx the parse tree
 */
fn enter_zonedDateTime(&mut self, _ctx: &ZonedDateTimeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#zonedDateTime}.
 * @param ctx the parse tree
 */
fn exit_zonedDateTime(&mut self, _ctx: &ZonedDateTimeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetDateTime}.
 * @param ctx the parse tree
 */
fn enter_offsetDateTime(&mut self, _ctx: &OffsetDateTimeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetDateTime}.
 * @param ctx the parse tree
 */
fn exit_offsetDateTime(&mut self, _ctx: &OffsetDateTimeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetDateTimeWithMinutes}.
 * @param ctx the parse tree
 */
fn enter_offsetDateTimeWithMinutes(&mut self, _ctx: &OffsetDateTimeWithMinutesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetDateTimeWithMinutes}.
 * @param ctx the parse tree
 */
fn exit_offsetDateTimeWithMinutes(&mut self, _ctx: &OffsetDateTimeWithMinutesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#date}.
 * @param ctx the parse tree
 */
fn enter_date(&mut self, _ctx: &DateContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#date}.
 * @param ctx the parse tree
 */
fn exit_date(&mut self, _ctx: &DateContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#time}.
 * @param ctx the parse tree
 */
fn enter_time(&mut self, _ctx: &TimeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#time}.
 * @param ctx the parse tree
 */
fn exit_time(&mut self, _ctx: &TimeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offset}.
 * @param ctx the parse tree
 */
fn enter_offset(&mut self, _ctx: &OffsetContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offset}.
 * @param ctx the parse tree
 */
fn exit_offset(&mut self, _ctx: &OffsetContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetWithMinutes}.
 * @param ctx the parse tree
 */
fn enter_offsetWithMinutes(&mut self, _ctx: &OffsetWithMinutesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetWithMinutes}.
 * @param ctx the parse tree
 */
fn exit_offsetWithMinutes(&mut self, _ctx: &OffsetWithMinutesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#year}.
 * @param ctx the parse tree
 */
fn enter_year(&mut self, _ctx: &YearContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#year}.
 * @param ctx the parse tree
 */
fn exit_year(&mut self, _ctx: &YearContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#month}.
 * @param ctx the parse tree
 */
fn enter_month(&mut self, _ctx: &MonthContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#month}.
 * @param ctx the parse tree
 */
fn exit_month(&mut self, _ctx: &MonthContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#day}.
 * @param ctx the parse tree
 */
fn enter_day(&mut self, _ctx: &DayContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#day}.
 * @param ctx the parse tree
 */
fn exit_day(&mut self, _ctx: &DayContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#hour}.
 * @param ctx the parse tree
 */
fn enter_hour(&mut self, _ctx: &HourContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#hour}.
 * @param ctx the parse tree
 */
fn exit_hour(&mut self, _ctx: &HourContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#minute}.
 * @param ctx the parse tree
 */
fn enter_minute(&mut self, _ctx: &MinuteContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#minute}.
 * @param ctx the parse tree
 */
fn exit_minute(&mut self, _ctx: &MinuteContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#second}.
 * @param ctx the parse tree
 */
fn enter_second(&mut self, _ctx: &SecondContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#second}.
 * @param ctx the parse tree
 */
fn exit_second(&mut self, _ctx: &SecondContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#zoneId}.
 * @param ctx the parse tree
 */
fn enter_zoneId(&mut self, _ctx: &ZoneIdContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#zoneId}.
 * @param ctx the parse tree
 */
fn exit_zoneId(&mut self, _ctx: &ZoneIdContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jdbcTimestampLiteral}.
 * @param ctx the parse tree
 */
fn enter_jdbcTimestampLiteral(&mut self, _ctx: &JdbcTimestampLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jdbcTimestampLiteral}.
 * @param ctx the parse tree
 */
fn exit_jdbcTimestampLiteral(&mut self, _ctx: &JdbcTimestampLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jdbcDateLiteral}.
 * @param ctx the parse tree
 */
fn enter_jdbcDateLiteral(&mut self, _ctx: &JdbcDateLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jdbcDateLiteral}.
 * @param ctx the parse tree
 */
fn exit_jdbcDateLiteral(&mut self, _ctx: &JdbcDateLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jdbcTimeLiteral}.
 * @param ctx the parse tree
 */
fn enter_jdbcTimeLiteral(&mut self, _ctx: &JdbcTimeLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jdbcTimeLiteral}.
 * @param ctx the parse tree
 */
fn exit_jdbcTimeLiteral(&mut self, _ctx: &JdbcTimeLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#genericTemporalLiteralText}.
 * @param ctx the parse tree
 */
fn enter_genericTemporalLiteralText(&mut self, _ctx: &GenericTemporalLiteralTextContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#genericTemporalLiteralText}.
 * @param ctx the parse tree
 */
fn exit_genericTemporalLiteralText(&mut self, _ctx: &GenericTemporalLiteralTextContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#arrayLiteral}.
 * @param ctx the parse tree
 */
fn enter_arrayLiteral(&mut self, _ctx: &ArrayLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#arrayLiteral}.
 * @param ctx the parse tree
 */
fn exit_arrayLiteral(&mut self, _ctx: &ArrayLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#generalizedLiteral}.
 * @param ctx the parse tree
 */
fn enter_generalizedLiteral(&mut self, _ctx: &GeneralizedLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#generalizedLiteral}.
 * @param ctx the parse tree
 */
fn exit_generalizedLiteral(&mut self, _ctx: &GeneralizedLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#generalizedLiteralType}.
 * @param ctx the parse tree
 */
fn enter_generalizedLiteralType(&mut self, _ctx: &GeneralizedLiteralTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#generalizedLiteralType}.
 * @param ctx the parse tree
 */
fn exit_generalizedLiteralType(&mut self, _ctx: &GeneralizedLiteralTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#generalizedLiteralText}.
 * @param ctx the parse tree
 */
fn enter_generalizedLiteralText(&mut self, _ctx: &GeneralizedLiteralTextContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#generalizedLiteralText}.
 * @param ctx the parse tree
 */
fn exit_generalizedLiteralText(&mut self, _ctx: &GeneralizedLiteralTextContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NamedParameter}
 * labeled alternative in {@link HqlParser#parameter}.
 * @param ctx the parse tree
 */
fn enter_NamedParameter(&mut self, _ctx: &NamedParameterContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NamedParameter}
 * labeled alternative in {@link HqlParser#parameter}.
 * @param ctx the parse tree
 */
fn exit_NamedParameter(&mut self, _ctx: &NamedParameterContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code PositionalParameter}
 * labeled alternative in {@link HqlParser#parameter}.
 * @param ctx the parse tree
 */
fn enter_PositionalParameter(&mut self, _ctx: &PositionalParameterContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code PositionalParameter}
 * labeled alternative in {@link HqlParser#parameter}.
 * @param ctx the parse tree
 */
fn exit_PositionalParameter(&mut self, _ctx: &PositionalParameterContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#function}.
 * @param ctx the parse tree
 */
fn enter_function(&mut self, _ctx: &FunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#function}.
 * @param ctx the parse tree
 */
fn exit_function(&mut self, _ctx: &FunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#setReturningFunction}.
 * @param ctx the parse tree
 */
fn enter_setReturningFunction(&mut self, _ctx: &SetReturningFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#setReturningFunction}.
 * @param ctx the parse tree
 */
fn exit_setReturningFunction(&mut self, _ctx: &SetReturningFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#simpleSetReturningFunction}.
 * @param ctx the parse tree
 */
fn enter_simpleSetReturningFunction(&mut self, _ctx: &SimpleSetReturningFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#simpleSetReturningFunction}.
 * @param ctx the parse tree
 */
fn exit_simpleSetReturningFunction(&mut self, _ctx: &SimpleSetReturningFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jpaNonstandardFunction}.
 * @param ctx the parse tree
 */
fn enter_jpaNonstandardFunction(&mut self, _ctx: &JpaNonstandardFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jpaNonstandardFunction}.
 * @param ctx the parse tree
 */
fn exit_jpaNonstandardFunction(&mut self, _ctx: &JpaNonstandardFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jpaNonstandardFunctionName}.
 * @param ctx the parse tree
 */
fn enter_jpaNonstandardFunctionName(&mut self, _ctx: &JpaNonstandardFunctionNameContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jpaNonstandardFunctionName}.
 * @param ctx the parse tree
 */
fn exit_jpaNonstandardFunctionName(&mut self, _ctx: &JpaNonstandardFunctionNameContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#columnFunction}.
 * @param ctx the parse tree
 */
fn enter_columnFunction(&mut self, _ctx: &ColumnFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#columnFunction}.
 * @param ctx the parse tree
 */
fn exit_columnFunction(&mut self, _ctx: &ColumnFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#genericFunction}.
 * @param ctx the parse tree
 */
fn enter_genericFunction(&mut self, _ctx: &GenericFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#genericFunction}.
 * @param ctx the parse tree
 */
fn exit_genericFunction(&mut self, _ctx: &GenericFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#genericFunctionName}.
 * @param ctx the parse tree
 */
fn enter_genericFunctionName(&mut self, _ctx: &GenericFunctionNameContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#genericFunctionName}.
 * @param ctx the parse tree
 */
fn exit_genericFunctionName(&mut self, _ctx: &GenericFunctionNameContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#genericFunctionArguments}.
 * @param ctx the parse tree
 */
fn enter_genericFunctionArguments(&mut self, _ctx: &GenericFunctionArgumentsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#genericFunctionArguments}.
 * @param ctx the parse tree
 */
fn exit_genericFunctionArguments(&mut self, _ctx: &GenericFunctionArgumentsContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collectionSizeFunction}.
 * @param ctx the parse tree
 */
fn enter_collectionSizeFunction(&mut self, _ctx: &CollectionSizeFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collectionSizeFunction}.
 * @param ctx the parse tree
 */
fn exit_collectionSizeFunction(&mut self, _ctx: &CollectionSizeFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ElementAggregateFunction}
 * labeled alternative in {@link HqlParser#collectionAggregateFunction}.
 * @param ctx the parse tree
 */
fn enter_ElementAggregateFunction(&mut self, _ctx: &ElementAggregateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ElementAggregateFunction}
 * labeled alternative in {@link HqlParser#collectionAggregateFunction}.
 * @param ctx the parse tree
 */
fn exit_ElementAggregateFunction(&mut self, _ctx: &ElementAggregateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code IndexAggregateFunction}
 * labeled alternative in {@link HqlParser#collectionAggregateFunction}.
 * @param ctx the parse tree
 */
fn enter_IndexAggregateFunction(&mut self, _ctx: &IndexAggregateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code IndexAggregateFunction}
 * labeled alternative in {@link HqlParser#collectionAggregateFunction}.
 * @param ctx the parse tree
 */
fn exit_IndexAggregateFunction(&mut self, _ctx: &IndexAggregateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#collectionFunctionMisuse}.
 * @param ctx the parse tree
 */
fn enter_collectionFunctionMisuse(&mut self, _ctx: &CollectionFunctionMisuseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#collectionFunctionMisuse}.
 * @param ctx the parse tree
 */
fn exit_collectionFunctionMisuse(&mut self, _ctx: &CollectionFunctionMisuseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#aggregateFunction}.
 * @param ctx the parse tree
 */
fn enter_aggregateFunction(&mut self, _ctx: &AggregateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#aggregateFunction}.
 * @param ctx the parse tree
 */
fn exit_aggregateFunction(&mut self, _ctx: &AggregateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#everyFunction}.
 * @param ctx the parse tree
 */
fn enter_everyFunction(&mut self, _ctx: &EveryFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#everyFunction}.
 * @param ctx the parse tree
 */
fn exit_everyFunction(&mut self, _ctx: &EveryFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#anyFunction}.
 * @param ctx the parse tree
 */
fn enter_anyFunction(&mut self, _ctx: &AnyFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#anyFunction}.
 * @param ctx the parse tree
 */
fn exit_anyFunction(&mut self, _ctx: &AnyFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#everyAllQuantifier}.
 * @param ctx the parse tree
 */
fn enter_everyAllQuantifier(&mut self, _ctx: &EveryAllQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#everyAllQuantifier}.
 * @param ctx the parse tree
 */
fn exit_everyAllQuantifier(&mut self, _ctx: &EveryAllQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#anySomeQuantifier}.
 * @param ctx the parse tree
 */
fn enter_anySomeQuantifier(&mut self, _ctx: &AnySomeQuantifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#anySomeQuantifier}.
 * @param ctx the parse tree
 */
fn exit_anySomeQuantifier(&mut self, _ctx: &AnySomeQuantifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#listaggFunction}.
 * @param ctx the parse tree
 */
fn enter_listaggFunction(&mut self, _ctx: &ListaggFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#listaggFunction}.
 * @param ctx the parse tree
 */
fn exit_listaggFunction(&mut self, _ctx: &ListaggFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#onOverflowClause}.
 * @param ctx the parse tree
 */
fn enter_onOverflowClause(&mut self, _ctx: &OnOverflowClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#onOverflowClause}.
 * @param ctx the parse tree
 */
fn exit_onOverflowClause(&mut self, _ctx: &OnOverflowClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#withinGroupClause}.
 * @param ctx the parse tree
 */
fn enter_withinGroupClause(&mut self, _ctx: &WithinGroupClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#withinGroupClause}.
 * @param ctx the parse tree
 */
fn exit_withinGroupClause(&mut self, _ctx: &WithinGroupClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#filterClause}.
 * @param ctx the parse tree
 */
fn enter_filterClause(&mut self, _ctx: &FilterClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#filterClause}.
 * @param ctx the parse tree
 */
fn exit_filterClause(&mut self, _ctx: &FilterClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#nullsClause}.
 * @param ctx the parse tree
 */
fn enter_nullsClause(&mut self, _ctx: &NullsClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#nullsClause}.
 * @param ctx the parse tree
 */
fn exit_nullsClause(&mut self, _ctx: &NullsClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#nthSideClause}.
 * @param ctx the parse tree
 */
fn enter_nthSideClause(&mut self, _ctx: &NthSideClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#nthSideClause}.
 * @param ctx the parse tree
 */
fn exit_nthSideClause(&mut self, _ctx: &NthSideClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overClause}.
 * @param ctx the parse tree
 */
fn enter_overClause(&mut self, _ctx: &OverClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overClause}.
 * @param ctx the parse tree
 */
fn exit_overClause(&mut self, _ctx: &OverClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#partitionClause}.
 * @param ctx the parse tree
 */
fn enter_partitionClause(&mut self, _ctx: &PartitionClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#partitionClause}.
 * @param ctx the parse tree
 */
fn exit_partitionClause(&mut self, _ctx: &PartitionClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#frameClause}.
 * @param ctx the parse tree
 */
fn enter_frameClause(&mut self, _ctx: &FrameClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#frameClause}.
 * @param ctx the parse tree
 */
fn exit_frameClause(&mut self, _ctx: &FrameClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#frameStart}.
 * @param ctx the parse tree
 */
fn enter_frameStart(&mut self, _ctx: &FrameStartContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#frameStart}.
 * @param ctx the parse tree
 */
fn exit_frameStart(&mut self, _ctx: &FrameStartContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#frameEnd}.
 * @param ctx the parse tree
 */
fn enter_frameEnd(&mut self, _ctx: &FrameEndContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#frameEnd}.
 * @param ctx the parse tree
 */
fn exit_frameEnd(&mut self, _ctx: &FrameEndContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#frameExclusion}.
 * @param ctx the parse tree
 */
fn enter_frameExclusion(&mut self, _ctx: &FrameExclusionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#frameExclusion}.
 * @param ctx the parse tree
 */
fn exit_frameExclusion(&mut self, _ctx: &FrameExclusionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#standardFunction}.
 * @param ctx the parse tree
 */
fn enter_standardFunction(&mut self, _ctx: &StandardFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#standardFunction}.
 * @param ctx the parse tree
 */
fn exit_standardFunction(&mut self, _ctx: &StandardFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#castFunction}.
 * @param ctx the parse tree
 */
fn enter_castFunction(&mut self, _ctx: &CastFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#castFunction}.
 * @param ctx the parse tree
 */
fn exit_castFunction(&mut self, _ctx: &CastFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#castTarget}.
 * @param ctx the parse tree
 */
fn enter_castTarget(&mut self, _ctx: &CastTargetContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#castTarget}.
 * @param ctx the parse tree
 */
fn exit_castTarget(&mut self, _ctx: &CastTargetContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#castTargetType}.
 * @param ctx the parse tree
 */
fn enter_castTargetType(&mut self, _ctx: &CastTargetTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#castTargetType}.
 * @param ctx the parse tree
 */
fn exit_castTargetType(&mut self, _ctx: &CastTargetTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#substringFunction}.
 * @param ctx the parse tree
 */
fn enter_substringFunction(&mut self, _ctx: &SubstringFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#substringFunction}.
 * @param ctx the parse tree
 */
fn exit_substringFunction(&mut self, _ctx: &SubstringFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#substringFunctionStartArgument}.
 * @param ctx the parse tree
 */
fn enter_substringFunctionStartArgument(&mut self, _ctx: &SubstringFunctionStartArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#substringFunctionStartArgument}.
 * @param ctx the parse tree
 */
fn exit_substringFunctionStartArgument(&mut self, _ctx: &SubstringFunctionStartArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#substringFunctionLengthArgument}.
 * @param ctx the parse tree
 */
fn enter_substringFunctionLengthArgument(&mut self, _ctx: &SubstringFunctionLengthArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#substringFunctionLengthArgument}.
 * @param ctx the parse tree
 */
fn exit_substringFunctionLengthArgument(&mut self, _ctx: &SubstringFunctionLengthArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#trimFunction}.
 * @param ctx the parse tree
 */
fn enter_trimFunction(&mut self, _ctx: &TrimFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#trimFunction}.
 * @param ctx the parse tree
 */
fn exit_trimFunction(&mut self, _ctx: &TrimFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#trimSpecification}.
 * @param ctx the parse tree
 */
fn enter_trimSpecification(&mut self, _ctx: &TrimSpecificationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#trimSpecification}.
 * @param ctx the parse tree
 */
fn exit_trimSpecification(&mut self, _ctx: &TrimSpecificationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#trimCharacter}.
 * @param ctx the parse tree
 */
fn enter_trimCharacter(&mut self, _ctx: &TrimCharacterContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#trimCharacter}.
 * @param ctx the parse tree
 */
fn exit_trimCharacter(&mut self, _ctx: &TrimCharacterContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#padFunction}.
 * @param ctx the parse tree
 */
fn enter_padFunction(&mut self, _ctx: &PadFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#padFunction}.
 * @param ctx the parse tree
 */
fn exit_padFunction(&mut self, _ctx: &PadFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#padSpecification}.
 * @param ctx the parse tree
 */
fn enter_padSpecification(&mut self, _ctx: &PadSpecificationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#padSpecification}.
 * @param ctx the parse tree
 */
fn exit_padSpecification(&mut self, _ctx: &PadSpecificationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#padCharacter}.
 * @param ctx the parse tree
 */
fn enter_padCharacter(&mut self, _ctx: &PadCharacterContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#padCharacter}.
 * @param ctx the parse tree
 */
fn exit_padCharacter(&mut self, _ctx: &PadCharacterContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#padLength}.
 * @param ctx the parse tree
 */
fn enter_padLength(&mut self, _ctx: &PadLengthContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#padLength}.
 * @param ctx the parse tree
 */
fn exit_padLength(&mut self, _ctx: &PadLengthContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overlayFunction}.
 * @param ctx the parse tree
 */
fn enter_overlayFunction(&mut self, _ctx: &OverlayFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overlayFunction}.
 * @param ctx the parse tree
 */
fn exit_overlayFunction(&mut self, _ctx: &OverlayFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overlayFunctionStringArgument}.
 * @param ctx the parse tree
 */
fn enter_overlayFunctionStringArgument(&mut self, _ctx: &OverlayFunctionStringArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overlayFunctionStringArgument}.
 * @param ctx the parse tree
 */
fn exit_overlayFunctionStringArgument(&mut self, _ctx: &OverlayFunctionStringArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overlayFunctionReplacementArgument}.
 * @param ctx the parse tree
 */
fn enter_overlayFunctionReplacementArgument(&mut self, _ctx: &OverlayFunctionReplacementArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overlayFunctionReplacementArgument}.
 * @param ctx the parse tree
 */
fn exit_overlayFunctionReplacementArgument(&mut self, _ctx: &OverlayFunctionReplacementArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overlayFunctionStartArgument}.
 * @param ctx the parse tree
 */
fn enter_overlayFunctionStartArgument(&mut self, _ctx: &OverlayFunctionStartArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overlayFunctionStartArgument}.
 * @param ctx the parse tree
 */
fn exit_overlayFunctionStartArgument(&mut self, _ctx: &OverlayFunctionStartArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#overlayFunctionLengthArgument}.
 * @param ctx the parse tree
 */
fn enter_overlayFunctionLengthArgument(&mut self, _ctx: &OverlayFunctionLengthArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#overlayFunctionLengthArgument}.
 * @param ctx the parse tree
 */
fn exit_overlayFunctionLengthArgument(&mut self, _ctx: &OverlayFunctionLengthArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#currentDateFunction}.
 * @param ctx the parse tree
 */
fn enter_currentDateFunction(&mut self, _ctx: &CurrentDateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#currentDateFunction}.
 * @param ctx the parse tree
 */
fn exit_currentDateFunction(&mut self, _ctx: &CurrentDateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#currentTimeFunction}.
 * @param ctx the parse tree
 */
fn enter_currentTimeFunction(&mut self, _ctx: &CurrentTimeFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#currentTimeFunction}.
 * @param ctx the parse tree
 */
fn exit_currentTimeFunction(&mut self, _ctx: &CurrentTimeFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#currentTimestampFunction}.
 * @param ctx the parse tree
 */
fn enter_currentTimestampFunction(&mut self, _ctx: &CurrentTimestampFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#currentTimestampFunction}.
 * @param ctx the parse tree
 */
fn exit_currentTimestampFunction(&mut self, _ctx: &CurrentTimestampFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#instantFunction}.
 * @param ctx the parse tree
 */
fn enter_instantFunction(&mut self, _ctx: &InstantFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#instantFunction}.
 * @param ctx the parse tree
 */
fn exit_instantFunction(&mut self, _ctx: &InstantFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#localDateTimeFunction}.
 * @param ctx the parse tree
 */
fn enter_localDateTimeFunction(&mut self, _ctx: &LocalDateTimeFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#localDateTimeFunction}.
 * @param ctx the parse tree
 */
fn exit_localDateTimeFunction(&mut self, _ctx: &LocalDateTimeFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#offsetDateTimeFunction}.
 * @param ctx the parse tree
 */
fn enter_offsetDateTimeFunction(&mut self, _ctx: &OffsetDateTimeFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#offsetDateTimeFunction}.
 * @param ctx the parse tree
 */
fn exit_offsetDateTimeFunction(&mut self, _ctx: &OffsetDateTimeFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#localDateFunction}.
 * @param ctx the parse tree
 */
fn enter_localDateFunction(&mut self, _ctx: &LocalDateFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#localDateFunction}.
 * @param ctx the parse tree
 */
fn exit_localDateFunction(&mut self, _ctx: &LocalDateFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#localTimeFunction}.
 * @param ctx the parse tree
 */
fn enter_localTimeFunction(&mut self, _ctx: &LocalTimeFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#localTimeFunction}.
 * @param ctx the parse tree
 */
fn exit_localTimeFunction(&mut self, _ctx: &LocalTimeFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#formatFunction}.
 * @param ctx the parse tree
 */
fn enter_formatFunction(&mut self, _ctx: &FormatFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#formatFunction}.
 * @param ctx the parse tree
 */
fn exit_formatFunction(&mut self, _ctx: &FormatFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#format}.
 * @param ctx the parse tree
 */
fn enter_format(&mut self, _ctx: &FormatContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#format}.
 * @param ctx the parse tree
 */
fn exit_format(&mut self, _ctx: &FormatContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#extractFunction}.
 * @param ctx the parse tree
 */
fn enter_extractFunction(&mut self, _ctx: &ExtractFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#extractFunction}.
 * @param ctx the parse tree
 */
fn exit_extractFunction(&mut self, _ctx: &ExtractFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#truncFunction}.
 * @param ctx the parse tree
 */
fn enter_truncFunction(&mut self, _ctx: &TruncFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#truncFunction}.
 * @param ctx the parse tree
 */
fn exit_truncFunction(&mut self, _ctx: &TruncFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#extractField}.
 * @param ctx the parse tree
 */
fn enter_extractField(&mut self, _ctx: &ExtractFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#extractField}.
 * @param ctx the parse tree
 */
fn exit_extractField(&mut self, _ctx: &ExtractFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#datetimeField}.
 * @param ctx the parse tree
 */
fn enter_datetimeField(&mut self, _ctx: &DatetimeFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#datetimeField}.
 * @param ctx the parse tree
 */
fn exit_datetimeField(&mut self, _ctx: &DatetimeFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#dayField}.
 * @param ctx the parse tree
 */
fn enter_dayField(&mut self, _ctx: &DayFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#dayField}.
 * @param ctx the parse tree
 */
fn exit_dayField(&mut self, _ctx: &DayFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#weekField}.
 * @param ctx the parse tree
 */
fn enter_weekField(&mut self, _ctx: &WeekFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#weekField}.
 * @param ctx the parse tree
 */
fn exit_weekField(&mut self, _ctx: &WeekFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#timeZoneField}.
 * @param ctx the parse tree
 */
fn enter_timeZoneField(&mut self, _ctx: &TimeZoneFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#timeZoneField}.
 * @param ctx the parse tree
 */
fn exit_timeZoneField(&mut self, _ctx: &TimeZoneFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#dateOrTimeField}.
 * @param ctx the parse tree
 */
fn enter_dateOrTimeField(&mut self, _ctx: &DateOrTimeFieldContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#dateOrTimeField}.
 * @param ctx the parse tree
 */
fn exit_dateOrTimeField(&mut self, _ctx: &DateOrTimeFieldContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#positionFunction}.
 * @param ctx the parse tree
 */
fn enter_positionFunction(&mut self, _ctx: &PositionFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#positionFunction}.
 * @param ctx the parse tree
 */
fn exit_positionFunction(&mut self, _ctx: &PositionFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#positionFunctionPatternArgument}.
 * @param ctx the parse tree
 */
fn enter_positionFunctionPatternArgument(&mut self, _ctx: &PositionFunctionPatternArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#positionFunctionPatternArgument}.
 * @param ctx the parse tree
 */
fn exit_positionFunctionPatternArgument(&mut self, _ctx: &PositionFunctionPatternArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#positionFunctionStringArgument}.
 * @param ctx the parse tree
 */
fn enter_positionFunctionStringArgument(&mut self, _ctx: &PositionFunctionStringArgumentContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#positionFunctionStringArgument}.
 * @param ctx the parse tree
 */
fn exit_positionFunctionStringArgument(&mut self, _ctx: &PositionFunctionStringArgumentContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#cube}.
 * @param ctx the parse tree
 */
fn enter_cube(&mut self, _ctx: &CubeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#cube}.
 * @param ctx the parse tree
 */
fn exit_cube(&mut self, _ctx: &CubeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#rollup}.
 * @param ctx the parse tree
 */
fn enter_rollup(&mut self, _ctx: &RollupContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#rollup}.
 * @param ctx the parse tree
 */
fn exit_rollup(&mut self, _ctx: &RollupContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonFunction(&mut self, _ctx: &JsonFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonFunction(&mut self, _ctx: &JsonFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonValueFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonValueFunction(&mut self, _ctx: &JsonValueFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonValueFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonValueFunction(&mut self, _ctx: &JsonValueFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonPassingClause}.
 * @param ctx the parse tree
 */
fn enter_jsonPassingClause(&mut self, _ctx: &JsonPassingClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonPassingClause}.
 * @param ctx the parse tree
 */
fn exit_jsonPassingClause(&mut self, _ctx: &JsonPassingClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonValueReturningClause}.
 * @param ctx the parse tree
 */
fn enter_jsonValueReturningClause(&mut self, _ctx: &JsonValueReturningClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonValueReturningClause}.
 * @param ctx the parse tree
 */
fn exit_jsonValueReturningClause(&mut self, _ctx: &JsonValueReturningClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonValueOnErrorOrEmptyClause}.
 * @param ctx the parse tree
 */
fn enter_jsonValueOnErrorOrEmptyClause(&mut self, _ctx: &JsonValueOnErrorOrEmptyClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonValueOnErrorOrEmptyClause}.
 * @param ctx the parse tree
 */
fn exit_jsonValueOnErrorOrEmptyClause(&mut self, _ctx: &JsonValueOnErrorOrEmptyClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonQueryFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonQueryFunction(&mut self, _ctx: &JsonQueryFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonQueryFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonQueryFunction(&mut self, _ctx: &JsonQueryFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonQueryWrapperClause}.
 * @param ctx the parse tree
 */
fn enter_jsonQueryWrapperClause(&mut self, _ctx: &JsonQueryWrapperClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonQueryWrapperClause}.
 * @param ctx the parse tree
 */
fn exit_jsonQueryWrapperClause(&mut self, _ctx: &JsonQueryWrapperClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonQueryOnErrorOrEmptyClause}.
 * @param ctx the parse tree
 */
fn enter_jsonQueryOnErrorOrEmptyClause(&mut self, _ctx: &JsonQueryOnErrorOrEmptyClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonQueryOnErrorOrEmptyClause}.
 * @param ctx the parse tree
 */
fn exit_jsonQueryOnErrorOrEmptyClause(&mut self, _ctx: &JsonQueryOnErrorOrEmptyClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonExistsFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonExistsFunction(&mut self, _ctx: &JsonExistsFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonExistsFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonExistsFunction(&mut self, _ctx: &JsonExistsFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonExistsOnErrorClause}.
 * @param ctx the parse tree
 */
fn enter_jsonExistsOnErrorClause(&mut self, _ctx: &JsonExistsOnErrorClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonExistsOnErrorClause}.
 * @param ctx the parse tree
 */
fn exit_jsonExistsOnErrorClause(&mut self, _ctx: &JsonExistsOnErrorClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonArrayFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonArrayFunction(&mut self, _ctx: &JsonArrayFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonArrayFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonArrayFunction(&mut self, _ctx: &JsonArrayFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonObjectFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonObjectFunction(&mut self, _ctx: &JsonObjectFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonObjectFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonObjectFunction(&mut self, _ctx: &JsonObjectFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonObjectFunctionEntries}.
 * @param ctx the parse tree
 */
fn enter_jsonObjectFunctionEntries(&mut self, _ctx: &JsonObjectFunctionEntriesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonObjectFunctionEntries}.
 * @param ctx the parse tree
 */
fn exit_jsonObjectFunctionEntries(&mut self, _ctx: &JsonObjectFunctionEntriesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonNullClause}.
 * @param ctx the parse tree
 */
fn enter_jsonNullClause(&mut self, _ctx: &JsonNullClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonNullClause}.
 * @param ctx the parse tree
 */
fn exit_jsonNullClause(&mut self, _ctx: &JsonNullClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonArrayAggFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonArrayAggFunction(&mut self, _ctx: &JsonArrayAggFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonArrayAggFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonArrayAggFunction(&mut self, _ctx: &JsonArrayAggFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonObjectAggFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonObjectAggFunction(&mut self, _ctx: &JsonObjectAggFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonObjectAggFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonObjectAggFunction(&mut self, _ctx: &JsonObjectAggFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonUniqueKeysClause}.
 * @param ctx the parse tree
 */
fn enter_jsonUniqueKeysClause(&mut self, _ctx: &JsonUniqueKeysClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonUniqueKeysClause}.
 * @param ctx the parse tree
 */
fn exit_jsonUniqueKeysClause(&mut self, _ctx: &JsonUniqueKeysClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonTableFunction}.
 * @param ctx the parse tree
 */
fn enter_jsonTableFunction(&mut self, _ctx: &JsonTableFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonTableFunction}.
 * @param ctx the parse tree
 */
fn exit_jsonTableFunction(&mut self, _ctx: &JsonTableFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonTableErrorClause}.
 * @param ctx the parse tree
 */
fn enter_jsonTableErrorClause(&mut self, _ctx: &JsonTableErrorClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonTableErrorClause}.
 * @param ctx the parse tree
 */
fn exit_jsonTableErrorClause(&mut self, _ctx: &JsonTableErrorClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonTableColumnsClause}.
 * @param ctx the parse tree
 */
fn enter_jsonTableColumnsClause(&mut self, _ctx: &JsonTableColumnsClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonTableColumnsClause}.
 * @param ctx the parse tree
 */
fn exit_jsonTableColumnsClause(&mut self, _ctx: &JsonTableColumnsClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#jsonTableColumns}.
 * @param ctx the parse tree
 */
fn enter_jsonTableColumns(&mut self, _ctx: &JsonTableColumnsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#jsonTableColumns}.
 * @param ctx the parse tree
 */
fn exit_jsonTableColumns(&mut self, _ctx: &JsonTableColumnsContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JsonTableNestedColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn enter_JsonTableNestedColumn(&mut self, _ctx: &JsonTableNestedColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JsonTableNestedColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn exit_JsonTableNestedColumn(&mut self, _ctx: &JsonTableNestedColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JsonTableQueryColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn enter_JsonTableQueryColumn(&mut self, _ctx: &JsonTableQueryColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JsonTableQueryColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn exit_JsonTableQueryColumn(&mut self, _ctx: &JsonTableQueryColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JsonTableOrdinalityColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn enter_JsonTableOrdinalityColumn(&mut self, _ctx: &JsonTableOrdinalityColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JsonTableOrdinalityColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn exit_JsonTableOrdinalityColumn(&mut self, _ctx: &JsonTableOrdinalityColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JsonTableExistsColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn enter_JsonTableExistsColumn(&mut self, _ctx: &JsonTableExistsColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JsonTableExistsColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn exit_JsonTableExistsColumn(&mut self, _ctx: &JsonTableExistsColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code JsonTableValueColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn enter_JsonTableValueColumn(&mut self, _ctx: &JsonTableValueColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code JsonTableValueColumn}
 * labeled alternative in {@link HqlParser#jsonTableColumn}.
 * @param ctx the parse tree
 */
fn exit_JsonTableValueColumn(&mut self, _ctx: &JsonTableValueColumnContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlFunction(&mut self, _ctx: &XmlFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlFunction(&mut self, _ctx: &XmlFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlelementFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlelementFunction(&mut self, _ctx: &XmlelementFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlelementFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlelementFunction(&mut self, _ctx: &XmlelementFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlattributesFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlattributesFunction(&mut self, _ctx: &XmlattributesFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlattributesFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlattributesFunction(&mut self, _ctx: &XmlattributesFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlforestFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlforestFunction(&mut self, _ctx: &XmlforestFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlforestFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlforestFunction(&mut self, _ctx: &XmlforestFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlpiFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlpiFunction(&mut self, _ctx: &XmlpiFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlpiFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlpiFunction(&mut self, _ctx: &XmlpiFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlqueryFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlqueryFunction(&mut self, _ctx: &XmlqueryFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlqueryFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlqueryFunction(&mut self, _ctx: &XmlqueryFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlexistsFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlexistsFunction(&mut self, _ctx: &XmlexistsFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlexistsFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlexistsFunction(&mut self, _ctx: &XmlexistsFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmlaggFunction}.
 * @param ctx the parse tree
 */
fn enter_xmlaggFunction(&mut self, _ctx: &XmlaggFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmlaggFunction}.
 * @param ctx the parse tree
 */
fn exit_xmlaggFunction(&mut self, _ctx: &XmlaggFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmltableFunction}.
 * @param ctx the parse tree
 */
fn enter_xmltableFunction(&mut self, _ctx: &XmltableFunctionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmltableFunction}.
 * @param ctx the parse tree
 */
fn exit_xmltableFunction(&mut self, _ctx: &XmltableFunctionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmltableColumnsClause}.
 * @param ctx the parse tree
 */
fn enter_xmltableColumnsClause(&mut self, _ctx: &XmltableColumnsClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmltableColumnsClause}.
 * @param ctx the parse tree
 */
fn exit_xmltableColumnsClause(&mut self, _ctx: &XmltableColumnsClauseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code XmlTableQueryColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn enter_XmlTableQueryColumn(&mut self, _ctx: &XmlTableQueryColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code XmlTableQueryColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn exit_XmlTableQueryColumn(&mut self, _ctx: &XmlTableQueryColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code XmlTableOrdinalityColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn enter_XmlTableOrdinalityColumn(&mut self, _ctx: &XmlTableOrdinalityColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code XmlTableOrdinalityColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn exit_XmlTableOrdinalityColumn(&mut self, _ctx: &XmlTableOrdinalityColumnContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code XmlTableValueColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn enter_XmlTableValueColumn(&mut self, _ctx: &XmlTableValueColumnContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code XmlTableValueColumn}
 * labeled alternative in {@link HqlParser#xmltableColumn}.
 * @param ctx the parse tree
 */
fn exit_XmlTableValueColumn(&mut self, _ctx: &XmlTableValueColumnContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#xmltableDefaultClause}.
 * @param ctx the parse tree
 */
fn enter_xmltableDefaultClause(&mut self, _ctx: &XmltableDefaultClauseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#xmltableDefaultClause}.
 * @param ctx the parse tree
 */
fn exit_xmltableDefaultClause(&mut self, _ctx: &XmltableDefaultClauseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#nakedIdentifier}.
 * @param ctx the parse tree
 */
fn enter_nakedIdentifier(&mut self, _ctx: &NakedIdentifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#nakedIdentifier}.
 * @param ctx the parse tree
 */
fn exit_nakedIdentifier(&mut self, _ctx: &NakedIdentifierContext<'input>) { }
/**
 * Enter a parse tree produced by {@link HqlParser#identifier}.
 * @param ctx the parse tree
 */
fn enter_identifier(&mut self, _ctx: &IdentifierContext<'input>) { }
/**
 * Exit a parse tree produced by {@link HqlParser#identifier}.
 * @param ctx the parse tree
 */
fn exit_identifier(&mut self, _ctx: &IdentifierContext<'input>) { }

}

antlr4rust::coerce_from!{ 'input : HqlParserListener<'input> }


