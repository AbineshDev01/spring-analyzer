# Hibernate HQL syntax

Private Rust crate for recognizing Hibernate ORM 7.4.15 HQL. `validate(&str)`
returns the first lexer error, or the first parser error if lexing succeeded.
Spans are half-open UTF-8 byte ranges relative to the supplied query. At EOF
the range is empty. A `Limit` result means syntax checking was skipped.
Entity, type, and parameter resolution are outside this crate's scope.

The current limits are 32 KiB of UTF-8 input, 1,024 lexer tokens, and a
nesting budget of 8. The preflight conservatively counts `CASE` keywords
and bracket accesses across the whole query, since `END` can be an identifier
and consecutive bracket accesses can recurse.

## Regenerating the parser

The grammar files under `grammar/` are derived from
[Hibernate ORM 7.4.15](https://github.com/hibernate/hibernate-orm/tree/4d66f592cf52210264a18697c76b3936643d86b9/hibernate-core/src/main/antlr/org/hibernate/grammars/hql),
commit `4d66f592cf52210264a18697c76b3936643d86b9`. The adaptations remove the
Java package declarations and the Java string-building action in
`castTargetType`, retaining the same `identifier (DOT identifier)*` syntax.
The grammars and generated files retain Hibernate's copyright and modification
notices. See `licenses/` for the grammar, Rust runtime, and generator licenses.

Rust builds use the checked-in output and do not run Java. To reproduce the
generated files, run the following from `crates/hql-syntax` with a JDK installed:

```sh
jar_path="$(mktemp)"
output_dir="$(mktemp -d)"
trap 'rm -f "$jar_path" "$output_dir"/*; rmdir "$output_dir"' EXIT
curl --fail --location --output "$jar_path" \
  https://github.com/antlr4rust/antlr4/releases/download/v0.6.0/antlr4-4.13.3-SNAPSHOT-complete.jar &&
printf '%s  %s\n' 391e77311794f7c8fed2bc6d291f54b04725e37456d79e1981edfd3fc919b677 "$jar_path" |
  sha256sum --check &&
(cd grammar && java -jar "$jar_path" -Dlanguage=Rust -listener -no-visitor \
  -o "$output_dir" HqlLexer.g4 HqlParser.g4) &&
for file in hqllexer.rs hqlparser.rs hqlparserlistener.rs; do
  cmp "$output_dir/$file" "src/$file" || exit 1
done
```

When updating the grammar, copy those three files from the generator output
into `src/` in place of the `cmp` step. The Rust target requires `-listener`
for the generated parser to compile; the base listener and metadata files
are not used. The JAR's generated header reads `ANTLR 4.13.2`.

Keep `antlr4rust` at `=0.6.0` for this output. Preserve the workspace lockfile's
`uuid` pin (`cargo update -p uuid --precise 1.26.1` if rebuilding the lockfile).
