# Database schema

The server reads the connected database's schema from
`.java-analyzer/database/schema.sql` under a module root or the workspace root.
The editor client writes it; the server only reads it and watches it for changes.

```sql
-- live schema: <data source name>
create table public.users (
  id bigint not null,
  name varchar(255),
  primary key (id)
);
```

Other `.sql` files in that directory (consoles) are never loaded. The file is visible
to all modules.

## Features

- Completion in native queries offers its tables and columns (with column types).
- Hover on a table or column in a native query, or on the name in `@Table`, `@Column`
  and `@JoinColumn`.
- Go to definition on a table name: the `create table` of a migration or `schema*.sql`
  script, otherwise the line in the schema file. In a native query the entity is offered too.
- Syntax errors in `.sql` buffers (`java-analyzer/sqlDiagnostics` in [editors.md](editors.md)),
  at most one per statement. `SELECT`, `INSERT`, `UPDATE`, `DELETE` and `WITH` are checked, and
  `CREATE TABLE` for PostgreSQL, MySQL, H2 and SQLite. For other statements only a misspelled
  first word is reported. `:name`, `?`, `?1`, `#{…}` and `${…}` are accepted as parameters.
- Warnings in native queries and `.sql` buffers, only while the file defines at least one table:
  - `unknown-table`: a table in `FROM`/`JOIN`/`INTO`/`UPDATE` of a native query, or in
    `@Table(name = …)`. Tables created by migration or `schema*.sql` scripts count as known;
    tables that only an entity maps do not.
  - `unknown-column`: `alias.column` / `table.column`, an unqualified column when every table
    of the statement's scope is known, or an explicit `@Column` / `@JoinColumn` name on an
    entity whose table is known.

Names compare case-insensitively, as written or in Spring's snake_case form.

A `.sql` buffer knows the tables it creates itself.

## Without a connection

When there is no schema file, native queries and `.sql` buffers are checked against the
project: the tables created by Flyway scripts (`db/migration`, or `V*__*.sql` / `R__*.sql`
anywhere under the resources) and `schema*.sql`, plus the entities. A name is reported only
if no script and no entity mentions it. `@Table` and `@Column` are not checked this way.

This is off when the scripts may not tell the whole schema:

- no script creates a table;
- Java migrations, Liquibase changelogs, or scripts that create tables dynamically;
- a script changes or references a table that no script creates;
- `ddl-auto` is `create`, `create-drop` or `update`, or `baseline-on-migrate` is set;
- `spring.flyway.locations` names a place whose scripts were not found;
- more than one datasource URL is configured.

Tables that libraries create (Spring Session, Batch, Quartz, Envers …) are never reported.

## Limits

No warnings are given when any of these applies:

- the sources are test sources;
- more than one datasource URL is configured outside `src/test/` (this includes
  different URLs per profile); `.sql` buffers are still checked against a connected database;
- a custom physical naming strategy is configured (entity mappings only);
- the query is not constant, does not parse, contains DDL, `$$`, `\'` or a `#` comment;
- the name is a CTE, derived table, table function, system schema or table, `tmp_`/`temp_`
  table, pseudo column, placeholder, or in a schema the file does not contain;
- the entity is abstract, extends another entity, uses `@SecondaryTable`, or `@Table` has
  a `catalog`.

Unqualified columns are not checked in a scope with a CTE, derived table, table function or
unknown table. With a connection, Liquibase XML/YAML changelogs and Java migrations are
not read, so tables they are about to create are reported. Views must appear in the schema
file as tables. A column is treated as pending when one migration statement names both it
and its table.
