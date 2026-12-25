# Backlog

1. Finalize JPQL validation: verify editor behavior and parameter binding against
   Spring Data JPA and expand grammar and semantic parity with Hibernate beyond
   the currently checked constructs.
2. After JPQL verification, add project-wide offline Spring SpEL support. Inventory
   Spring Boot and Spring integrations' expression-bearing annotation attributes,
   including composed annotations and caching (`@Cacheable`, `@CachePut`,
   `@CacheEvict`, and `@Caching`). Model each evaluation context and verify
   completion, diagnostics, hover, and navigation without an app-side bridge.
   Status: Spring Web, Spring core/context, Spring Security (method and parameter
   annotations), Spring Boot (`@ConditionalOnExpression`), and spring-test
   (`@EnabledIf`/`@DisabledIf`) are done (see `docs/spel-framework-coverage.md`):
   `@Value`, caching, `@EventListener` / `@TransactionalEventListener`,
   `@Scheduled`, `@Retryable` / `@ConcurrencyLimit`, `@Resource`, security
   annotations (including `@AuthenticationPrincipal` / `@CurrentSecurityContext`),
   mapping paths and URLs, named-value defaults, `@CrossOrigin`, and Boot/test
   conditions. Composed user-defined (meta-annotated) annotations are done too
   (see item 4). Remaining: integrations without local sources (Integration,
   Messaging, AMQP, Kafka, Batch, Session, Cloud, Pulsar, WS — offline
   verification is not possible until their source jars are in the local Maven
   repository). Spring Data beyond queries was re-checked once its sources
   arrived locally: projections evaluate the standard `@Value` (already
   covered) and `@Query` interpolation was already covered, so nothing new.
   Spring AI 2.1.0 sources were also checked: it evaluates no SpEL at all
   (prompt templating is `{placeholder}` string substitution).
3. Done: Spring AOP pointcut expressions (the `pointcut`/`value` attributes of
   `@Pointcut`, `@Before`, `@After`, `@AfterReturning`, `@AfterThrowing`,
   `@Around`) now have highlighting, completion, diagnostics, hover, and
   navigation through the same offline pipeline — see the "Spring AOP pointcut
   expressions" section in `docs/spel-framework-coverage.md`. Evidence:
   spring-aop 7.1.0 and aspectjweaver 1.9.27 sources; LSP regression test
   `aop_pointcut_expressions_get_editor_support`; headless Neovim probe on a
   scratch Maven project with real jars (`aop-probe/`) plus an
   sample-app regression probe.
   Extended after the user's `@Before("")` report: empty, whitespace-only and
   missing pointcut expressions are diagnosed. Spring's `AspectJAnnotation`
   throws when no expression attribute is non-empty and the aspect scan
   silently drops the whole aspect (verified at runtime with spring-aop
   7.1.0: one `@Before("")` kills the valid advice in the same aspect,
   debug log only). The guards mirror Spring's
   `EXPRESSION_ATTRIBUTES = {"pointcut", "value"}` first-non-empty
   resolution: sibling rescue, shadowed attributes never diagnosed,
   `@AliasFor` defaults on `@interface` declarations untouched. LSP test
   `empty_pointcut_annotations_get_diagnostics`; runtime evidence and the
   user-case reproduction probe in `preauth-before-probe/`.
   Assessed and deliberately not diagnosed: `@PreAuthorize("hasRole(s)")` —
   syntactically valid SpEL, fails only at invocation (`EL1008E`), and the
   security expression root is extensible (custom
   `MethodSecurityExpressionHandler` roots), so unknown identifiers are not
   provably wrong.
4. Done: composed user-defined annotations (meta-annotations + `@AliasFor`).
   Definition-site attributes on the `@interface` and use-site attributes that
   reach a covered framework attribute through `@AliasFor` chains (direct,
   same-annotation sibling aliases, and intermediate user annotations) get the
   framework's context, with the use-site method's parameters; same-name
   attributes without `@AliasFor` stay plain strings, matching
   `MergedAnnotations`. See the "Composed user-defined annotations" section in
   `docs/spel-framework-coverage.md`. Evidence: spring-core 7.1.0
   (`AliasFor.java`) and Spring Security 7.2.0 scanner sources; LSP regression
   test `composed_annotations_get_editor_support`; headless Neovim probe on a
   scratch Maven project with real spring-security-core/spring-context jars
   (`composed-probe/`). Library-defined composed annotations are
   out of scope offline (`@AliasFor` arguments live in class files).

   With this, the offline-verifiable backlog of the original SpEL sweep is
   exhausted: every Spring framework whose sources are in the local Maven
   repository is covered. What remains needs source jars that are not present
   locally (see item 2's list).
5. Done: web and messaging template-variable binding diagnostics
   (`unbound-uri-variable`). Both directions between `{name}` placeholders and
   binder parameters: unbound placeholders in `@RequestMapping`/verb mappings,
   `@HttpExchange` client interfaces, and `@MessageMapping`/
   `@SubscribeMapping`/`@ConnectMapping` destinations (with class-level
   prefixes); unmatched required `@PathVariable`/`@DestinationVariable` with
   the concrete runtime failure named; same-name `@RequestParam` cross-hint.
   Covers the Spring parameter-annotation inheritance across overrides
   (including the implementing method's parameter name for unnamed inherited
   binders) and skips everything not statically provable (constant paths/
   names, contract interfaces, abstract classes, marker `@MessageMapping`,
   `@MatrixVariable`, positional `@RSocketExchange` clients, Feign without
   sources). See the "Web and messaging template-variable binding" section in
   `docs/spel-framework-coverage.md`. Evidence: spring-web/webmvc/messaging
   7.1.0 sources (`PathVariableMethodArgumentResolver`,
   `DestinationVariableMethodArgumentResolver`, `UriTemplate`,
   `SimpAnnotationMethodMessageHandler`, `AnnotatedMethod`); LSP regression
   test `web_mapping_placeholders_get_binding_diagnostics`; headless Neovim
   probe with real spring-webmvc + spring-messaging jars
   (`web-binding-probe/`, 24 checks) plus sample-app
   regression (no false positives; check proven active via an unsaved-buffer
   injection).

   Remaining candidates assessed and deliberately not implemented:
   - `@RequestHeader`/`@CookieValue`/`@RequestParam` requiredness —
     client-driven, not statically provable.
   - `@Value("${key}")` property-key existence — needs the full
     profile/hierarchy property model; false-positive risk too high offline.
6. Done: `@Scheduled` value validation (`scheduled-misconfiguration`).
   Invalid `cron` literals (a faithful port of spring-context 7.1.0
   `CronExpression.parse` — six fields, ranges, steps, lists, names, Quartz
   `L`/`W`/`#` forms, macros, the Sunday-7 and `SUN-SAT` quirks, space-only
   field splitting), missing trigger attributes, `initialDelay` combined
   with `cron`, and `initialDelay` + `initialDelayString` together — all
   startup failures. Literals only; `${…}`, constants, and `"-"` are
   skipped. The grammar port is differentially verified against the real
   Spring parser on a 237-expression corpus (178-entry committed fixture
   `crates/ide/src/scheduled_corpus.txt` plus unit corpora). See the
   "Scheduled annotation values" section in
   `docs/spel-framework-coverage.md`. Evidence: spring-context 7.1.0 sources
   (`CronExpression`, `CronField`, `BitsCronField`, `QuartzCronField`,
   `ScheduledAnnotationBeanPostProcessor`) and a differential run of the
   real jar's parser (`cron-verify/`); LSP regression test
   `scheduled_annotations_get_diagnostics`; headless Neovim probe with the
   real jars (`web-binding-probe/`, 13 scheduled checks of 35
   total).
7. Done: IntelliJ-style Spring Boot run configurations. New extension request
   `java-analyzer/springBootMainClasses` (Boot modules' main-source-root
   `public static void main(String[])` top-level classes; `@SpringBootApplication`
   first; deferred until import) and `sourceRoots` added to
   `projectClasspath`. Neovim client in `~/.config/nvim/lua/config/spring_run/`
   (`:SpringBootNew` / `:SpringBootRun` / `:SpringBootDebug` /
   `:SpringBootConfigs`, `<leader>jr` / `<leader>jd`): JSON config store in
   `.java-analyzer/run-configs.json` with an interactive environment-variable
   editor (one or more KEY=VALUE pairs per prompt, `,`/`;`-separated,
   separator-safe values, merged over the editor environment for run and
   debug), javac build via `@argfile` with quickfix
   errors, job-control run panel (restart / stop / clickable stack traces /
   "Started … in" highlight / exit code), nvim-dap launch, and ▶/🐞 gutter
   signs on the `main()` method line (the response gained a `mainMethod`
   range; terminal signs are not clickable — `<leader>jr`/`<leader>jd` are
   the keymap equivalents). Maven-only, fully offline; exclusions (JMX,
   shorten-command-line, actuator dashboard, devtools, Gradle, test-scope
   mains) documented in `docs/run-configurations.md`. Evidence: 6 new tests
   (suite 1,676 passed / 0 failed / 1 ignored) and headless probes with real
   `~/.m2` jars, now in `~/.config/nvim/tests/spring_run/` (`run.sh run`,
   `config`, `modules`, `testdebug`); `modules` covers Lombok sources compiling
   (`-proc:full` on JDK 23+).
8. Done: JUnit test running via neotest, IntelliJ-style. New extension
   request `java-analyzer/junitTests` (test-source-root classes with
   `@Test`/`@ParameterizedTest`/`@RepeatedTest`/`@TestFactory`/`@TestTemplate`
   methods — JUnit 4 `org.junit.Test` included — and `@Nested` inner classes
   under `Outer$Inner` binary names; deferred until import). Neovim side:
   a neotest adapter (`config.spring_run.neotest_adapter`, registered through
   the LazyVim test extra), ▶ test gutter signs (`test_gutter.lua`, refreshed
   on save), and a runner (`test_runner.lua`, `test_process.lua`) that builds
   the modules with the app runner's javac/argfile build (main →
   `target/classes`, test → `target/test-classes`, in the server's
   `buildOrder`) and runs the selection through a per-launcher
   `JavaAnalyzerTestBootstrap`, compiled against the junit-platform-launcher
   from the test classpath or `~/.m2` (matching `junit-platform-engine`),
   which reports `NEOTEST|status|class|method(types)|log|detail` lines. Tests
   use the env and `SPRING_PROFILES_ACTIVE` of the module's config marked
   "Used for tests" (else its first) — "same runner configurations".
   Standard keymaps apply (`<leader>tr` nearest, `<leader>tt` file,
   `<leader>tT` directory, `<leader>td` debug under nvim-dap, `<leader>tS`
   stop, `<leader>to` output); failure diagnostics land on the failing method's
   line. Overloads are separate rows in the console but share one neotest
   position. Excluded: TestNG/Spock and test slices; JUnit 4 execution needs
   vintage-engine on the classpath (reported as a run failure otherwise). See
   `docs/run-configurations.md`. Per-test logs: each test's stdout/stderr goes
   to its own file under `.java-analyzer/test/logs/<start time>/<module>/`
   (`<leader>to` shows only that test's output, failure stacks included); the
   run's `console.log` feeds a live IntelliJ-style test console
   (`test_console.lua`: tree + output, `t` duration sort, `D` expected/actual
   diff, `[` / `]` through the last 10 runs, `R` rerun failed). Results stream
   per test through the adapter's `spec.stream` (summary, signs and diagnostics
   update mid-run; JUnit parallel mode would interleave logs — sequential
   default only). A directory run is one console run with a row per module.
   Evidence: 5 new tests (suite 1,681 passed / 0 failed / 1 ignored) and
   headless probes in `~/.config/nvim/tests/spring_run/` (`run.sh console`,
   `run.sh testdebug`).
