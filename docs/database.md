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
- Warnings, only while the file defines at least one table:
  - `unknown-table`: a table in `FROM`/`JOIN`/`INTO`/`UPDATE` of a native query, or in
    `@Table(name = …)`. Tables created by migration or `schema*.sql` scripts count as known;
    tables that only an entity maps do not.
  - `unknown-column`: `alias.column` / `table.column` in a native query, or an explicit
    `@Column` / `@JoinColumn` name on an entity whose table is known.

Names compare case-insensitively, as written or in Spring's snake_case form.

## Limits

No warnings are given when any of these applies:

- the sources are test sources;
- more than one datasource URL is configured outside `src/test/` (this includes
  different URLs per profile);
- a custom physical naming strategy is configured (entity mappings only);
- the query is not constant, does not parse, contains DDL, `$$`, `\'` or a `#` comment;
- the name is a CTE, derived table, table function, system schema or table, `tmp_`/`temp_`
  table, pseudo column, placeholder, or in a schema the file does not contain;
- the entity is abstract, extends another entity, uses `@SecondaryTable`, or `@Table` has
  a `catalog`.

Unqualified columns are not checked. Liquibase XML/YAML changelogs and Java migrations are
not read, so tables they are about to create are reported. Views must appear in the schema
file as tables. A column is treated as pending when one migration statement names both it
and its table.
