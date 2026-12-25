# SpEL Framework Coverage

Offline SpEL support in `java-analyzer` (version 0.3.31), verified against the
Spring Framework 7.1.0, Spring Security 7.2.0, and Spring Boot 4.2.0 sources in
the local Maven repository. Coverage was determined by reading each annotation's
runtime processor (`RequestMappingHandlerMapping`,
`AbstractNamedValueMethodArgumentResolver`, `ScheduledAnnotationBeanPostProcessor`,
`EventListenerMethodProcessor`, `RetryAnnotationBeanPostProcessor`,
`CommonAnnotationBeanPostProcessor`, `OnExpressionCondition`,
`AbstractExpressionEvaluatingCondition`, `AuthenticationPrincipalArgumentResolver`,
`CurrentSecurityContextArgumentResolver`, …), not by guessing from javadoc.

All contexts below share one pipeline: semantic highlighting, completion,
diagnostics, hover, and navigation. Everything runs offline in Rust; no Java
bridge, no application startup.

## Covered annotations

| Framework | Annotation | Attributes | Evaluation |
| --- | --- | --- | --- |
| spring-beans | `@Value` | `value` | SpEL template (`#{…}`), bean refs, placeholders skipped |
| spring-context (cache) | `@Cacheable`, `@CachePut`, `@CacheEvict`, nested `@Caching` | `key`, `condition`, `unless` | Full expression; cache root (`#root.method`, …), `#result` per operation |
| spring-context (events) | `@EventListener`, `@TransactionalEventListener` | `condition` | Full expression; `#root.event`/`event`, `#root.args`/`args`, `#name`, `#p0`, `#a0`; event type from `classes`/`value` or the listener parameter |
| spring-context (scheduling) | `@Scheduled` | `cron`, `zone`, `fixedDelayString`, `fixedRateString`, `initialDelayString` | SpEL template |
| spring-context (resilience) | `@Retryable`, `@ConcurrencyLimit` | `maxRetriesString`, `timeoutString`, `delayString`, `jitterString`, `multiplierString`, `maxDelayString`, `limitString` | SpEL template |
| spring-context (lifecycle) | `jakarta.annotation.Resource` | `name` | SpEL template (resolved by `CommonAnnotationBeanPostProcessor`) |
| spring-security | `@PreAuthorize`, `@PostAuthorize`, `@PreFilter`, `@PostFilter` | `value` | Full expression; security root, `filterObject`, `returnObject` |
| spring-security (parameters) | `@AuthenticationPrincipal` | `expression` | Full expression; the principal object is the root, `#this` = principal |
| spring-security (parameters) | `@CurrentSecurityContext` | `expression` | Full expression; the `SecurityContext` is the root (`authentication`, …), `#this` = context |
| Spring Boot | `@ConditionalOnExpression` | `value` | Whole expression: Spring Boot wraps a bare value in `#{…}`; a `#{…}` value is a template; `${…}`-only values are skipped |
| spring-test | `@EnabledIf`, `@DisabledIf` | `value`, `expression` | SpEL template (resolved like `@Value` via `StandardBeanExpressionResolver`) |
| spring-data (queries) | `@Query` (JPA, JDBC, R2DBC), `@NamedQuery` | `value`, `countQuery` | `#{…}` regions are SpEL; the rest of the string is highlighted and checked as JPQL/SQL (query pipeline) |
| spring-data (projections) | `@Value` on projection interface methods | `value` | SpEL template (`SpelEvaluatingMethodInterceptor`); covered by the general `@Value` handling |
| spring-web (mappings) | `@RequestMapping`, `@GetMapping`, `@PostMapping`, `@PutMapping`, `@DeleteMapping`, `@PatchMapping` | `path`, `value` | SpEL template (paths resolve embedded values and expressions) |
| spring-web (HTTP interface) | `@HttpExchange`, `@GetExchange`, `@PostExchange`, `@PutExchange`, `@DeleteExchange`, `@PatchExchange` | `url`, `value` | SpEL template |
| spring-web (named values) | `@RequestParam`, `@RequestHeader`, `@CookieValue`, `@MatrixVariable` | `defaultValue` | SpEL template |
| spring-web (CORS) | `@CrossOrigin` | `value`/`origins`, `originPatterns`, `allowedHeaders`, `exposedHeaders`, `allowCredentials`, `allowPrivateNetwork` | SpEL template |
| SpEL API | `SpelExpressionParser.parseExpression` | first argument | Full expression, or template with an optional `TemplateParserContext` |

"SpEL template" follows `StandardBeanExpressionResolver`: `${…}` property
placeholders pass through untouched, `#{…}` regions are SpEL, and strings
without `#{` are plain values.

## Spring AOP pointcut expressions

AspectJ pointcut text in the six advice/pointcut annotations is a separate
expression language, covered by its own pipeline in the same editor features
(highlighting, completion, diagnostics, hover, navigation). Verified against
the spring-aop 7.1.0 sources (`AbstractAspectJAdvisorFactory` reads the text
from `EXPRESSION_ATTRIBUTES = {"pointcut", "value"}` on `@Pointcut`, `@Around`,
`@Before`, `@After`, `@AfterReturning`, `@AfterThrowing`; the supported
primitive set is `AspectJExpressionPointcut.SUPPORTED_PRIMITIVES`) and the
aspectjweaver 1.9.27 sources.

Editor behavior:

- Highlighting — designators (`execution`, `within`, `args`, `this`, `target`,
  `bean`, `@annotation`, `@within`, `@args`, `@this`, `@target`) as keywords,
  type patterns as classes, method names and named-pointcut references as
  methods, `bean(...)` names as properties, binding names in reference
  arguments as parameters, operators (`&&`, `||`, `!`, word aliases
  `and`/`or`/`not`) as operators.
- Completion — designators (plain and `@`-prefixed, filtered by what is
  already typed), named pointcuts of the current aspect (simple name) and other
  aspects (`Owner.name`), type patterns (package/class continuation from the
  declaring aspect's package and `java.lang`, matching the marker layer's
  scope rules), methods of a typed execution head, Spring bean names inside
  `bean(...)`, and advice-parameter names as binding arguments.
- Hover — designator semantics from the AspectJ javadoc, resolved types,
  methods, and named pointcuts.
- Navigation — named references jump to their `@Pointcut` method (single-segment
  references resolve within the declaring aspect, qualified ones by owner, same
  as the marker layer), types jump to the class, `bean(...)` names jump to the
  bean.
- Diagnostics — only provable failures: designators Spring rejects
  (`AspectJExpressionPointcut` throws for `call`, `get`, `set`, `handler`,
  `cflow`, `cflowbelow`, `if`, `withincode`, `@withincode`, `initialization`,
  `preinitialization`, `staticinitialization`, `adviceexecution`) and syntax
  errors from the shared pointcut parser. Unresolved references are
  deliberately not diagnosed: library aspects without sources have invisible
  `@Pointcut` methods, so an unresolvable reference cannot be proven wrong.
- Empty, blank and missing pointcut expressions — Spring's `AspectJAnnotation`
  constructor takes the first non-empty attribute from
  `EXPRESSION_ATTRIBUTES = {"pointcut", "value"}` and throws
  `IllegalArgumentException` when there is none;
  `BeanFactoryAspectJAdvisorsBuilder` catches it and **silently discards the
  entire aspect** (a debug log is the only trace — verified at runtime with
  spring-aop 7.1.0: one `@Before("")` in an aspect also kills the valid advice
  methods next to it). Reported for method-attached annotations: `@Before("")`
  ("empty pointcut expression"), whitespace-only literals ("blank pointcut
  expression; the advice never matches any join point" — Spring treats
  whitespace as non-empty, so the expression reaches AspectJ and fails to
  parse at match time), and bare annotations with no expression attribute at
  all ("no pointcut expression set"). Guarded, matching Spring exactly:
  an attribute is not diagnosed when a sibling attribute is non-empty or an
  unresolvable constant (Spring falls back to it), and lower-priority
  attributes are never diagnosed when a higher-priority non-empty attribute
  (`pointcut` before `value`) shadows them — Spring does not parse those.
  Empty literals on `@interface` declarations are not diagnosed: they are the
  legal `@AliasFor`-override default for composed annotations.
- Dynamic designators (`args`, `this`, `target`, `@args`, `@this`, `@target`,
  `bean`) parse but produce no static markers, matching the runtime check the
  marker layer already performs.

## Composed user-defined annotations

User-defined annotations that meta-declare a covered framework annotation get
the same editor support, following the `MergedAnnotations` merge rules verified
against the spring-core 7.1.0 sources (`AliasFor.java`,
`AbstractSecurityAnnotationScanner`/`ExpressionTemplateSecurityAnnotationScanner`
in Spring Security 7.2.0, `AnnotatedElementUtils.findMergedAnnotation` callers):

- Definition site — a covered annotation written on a user `@interface`
  (`@PreAuthorize("hasRole('ADMIN')") public @interface CanRead { … }`) is
  highlighted, completed, and checked like a use site, minus method parameters
  (they are only known where the composed annotation is applied). This works
  for every context above, including cache keys and event conditions.
- Use site — attributes of a workspace-defined annotation that reach a covered
  framework attribute through `@AliasFor` chains get that framework's context
  with the host method's parameters (`@CanRead("hasRole('X') and #user.name")`
  completes `hasRole`, `#user`, and `User` members). Chains follow
  `@AliasFor(annotation = F.class, attribute = "x")` (attribute defaults to the
  same name), same-annotation sibling aliases (`@AliasFor("key")`), and
  intermediate user annotations (each level must actually meta-declare the next,
  as Spring requires). Same-name attributes are deliberately NOT treated as
  overrides: without `@AliasFor` the composed annotation's attribute does not
  reach the framework annotation. Class-level use sites (supported by Spring
  Security since 5.6) get the same treatment minus method parameters.
- Definition-site-dependent inputs (`beforeInvocation`, `filterTarget`, event
  `classes`) are read from the framework annotation's declaration on the
  `@interface`; values that only reach them through a use-site `@AliasFor` are
  not chased.

Only annotations defined in workspace sources are composed: `@AliasFor`
arguments of library annotations live in class files, which the analyzer does
not model, so chains ending in a library annotation stop silently (same
no-false-positives policy as unresolved pointcut references).

## Web and messaging template-variable binding

Mapping paths and messaging destinations carry `{variable}` templates whose
consistency with the handler's parameters is provable offline. The
`web_binding` module checks both directions (`unbound-uri-variable` warnings):

- Unbound placeholder — a `{name}` in a mapping path or destination that no
  `@PathVariable` / `@DestinationVariable` parameter binds. Server-side this
  is a dead placeholder; on `@HttpExchange`/`@GetExchange`… client interfaces
  the runtime template expansion fails outright. When a same-name parameter
  carries `@RequestParam`, the message cross-hints the likely annotation mixup.
- Unmatched binder — a required `@PathVariable` / `@DestinationVariable`
  (non-`Optional`, not `@Nullable`, not `required = false`) with no matching
  `{name}` in any path variant warns with the concrete runtime failure
  (`MissingPathVariableException` / `MessageHandlingException`).

Covered mapping annotations and semantics (verified against the 7.1.0 sources
in the local Maven repository):

- MVC / WebFlux: `@RequestMapping` plus the verb mappings (`value`/`path`),
  with the class-level `@RequestMapping` prefix; `@PathVariable` follows
  `PathVariableMethodArgumentResolver` (an unnamed `Map` parameter collects
  all variables; `required` defaults to true; `Optional`/`@Nullable` relax
  it).
- HTTP interface clients: the `@HttpExchange` family (`value`/`url`), where
  interface methods are checked directly because the declared parameters are
  the binding.
- Messaging: `@MessageMapping` (STOMP and RSocket server side),
  `@SubscribeMapping`, `@ConnectMapping` (`value`), with the class-level
  `@MessageMapping` prefix combining into all three
  (`SimpAnnotationMethodMessageHandler.getMappingForMethod` /
  `MessageMappingMessageHandler.getMappingForMethod`). `@DestinationVariable`
  is always required with no `required` attribute
  (`DestinationVariableMethodArgumentResolver` → `MessageHandlingException`,
  relaxed only by `Optional`/`@Nullable` via `MethodParameter.isOptional`).
- Template syntax follows `UriTemplate.TemplateInfo.parse`, `AntPathMatcher`,
  and `PathPattern`: `{name}`, `{name:regex}` (braces inside the regex pair by
  level), and `{*name}`.
- Parameter annotations are inherited from overridden interface/superclass
  methods (`AnnotatedMethod.getParameterAnnotations` merges them), so a
  method's binding set unions the bindings of every same-name same-arity
  method in its supertype closure; an inherited annotation without an
  explicit name takes the implementing method's parameter name. Conversely,
  mappings inherited from supertypes contribute their prefix placeholders to
  the exclusion set.

No-false-positives policy (anything not provable is skipped):

- Constant references in paths, explicit names, or `required`
  (`@GetMapping(PATHS.DETAIL)`, `@PathVariable(NAMES.ID)`) hide the source
  text, so the method (or the reverse direction for a constant class prefix)
  is skipped; mixed arrays like `{"/a", PREFIX}` count as unknown too.
- Escaped literals, text blocks, and `${…}` property placeholders skip the
  method.
- Contract interfaces (MVC/messaging mappings without `@HttpExchange`) and
  abstract classes are skipped — the implementing method owns the effective
  bindings. Implementation methods without their own mapping are skipped
  likewise (the inherited mapping may differ).
- Unresolvable or binary supertypes outside `java`/`jakarta`/`javax` skip the
  whole type.
- Multiple path variants union: a binder matching any variant is satisfied.
- An empty-destination `@MessageMapping` (no `value`, no class prefix) is a
  marker usage — the method is never registered, so nothing is checked.
- `@RequestHeader` / `@CookieValue` defaults and `@RequestParam` requiredness
  are client-driven and not statically provable.
- `@MatrixVariable` binds segment-internal `;name=value` pairs, never a
  template variable, so it does not participate.
- `@RSocketExchange` client interfaces resolve `@DestinationVariable`
  positionally (the resolver never reads the annotation name), so they are
  excluded from name-based checks.
- Feign clients would need spring-cloud-openfeign sources, which are not in
  the local repository; they are skipped as contract interfaces.

## Scheduled annotation values

`@Scheduled` misconfigurations that fail at startup are provable offline and
reported as `scheduled-misconfiguration` warnings (spring-context 7.1.0
semantics):

- Invalid `cron` literals — a faithful port of `CronExpression.parse` /
  `CronField` / `BitsCronField` / `QuartzCronField`: six fields (seconds
  minutes hours day-of-month month day-of-week), `*`, `?` (day fields only),
  ranges `a-b`, steps `a/b` / `a-b/c` / `*/c`, comma lists, month/day names
  (`JAN`…`DEC`, `MON`…`SUN`, case-insensitive substring replacement),
  Quartz forms (`L`, `LW`, `L-3`, `nW` in day-of-month; `nL`, `n#ordinal` in
  day-of-week), macros (`@daily`, `@hourly`, …), both `0` and `7` as Sunday,
  the `SUN-SAT` → `7-6` → `0-6` range quirk, and space-only field splitting
  (a tab inside a field is invalid, matching `tokenizeToStringArray`).
- Missing trigger — none of `cron` / `fixedDelay` / `fixedRate` / the three
  `*String` variants set (`IllegalStateException` at startup).
- `'initialDelay' not supported for cron triggers` — including the
  `initialDelayString` form, and before the `CRON_DISABLED` check like
  Spring does it.
- `initialDelay` and `initialDelayString` together.

The validator is differentially verified: a 178-expression corpus
(`crates/ide/src/scheduled_corpus.txt`) whose verdicts were generated by
running the real spring-context 7.1.0 `CronExpression.parse`, plus unit
corpora of valid and invalid expressions — all agree with the port.

Skipped by policy: `cron = "${…}"` (embedded value resolution), constant
references, `cron = "-"` (`CRON_DISABLED`), escaped literals and text blocks;
`fixedDelayString`-style durations (`DurationFormatterUtils.detectAndParse`
grammar), `zone` (region names need the tzdb), `@Schedules` containers and
meta-annotated `@Scheduled` (false negatives only).

## Deliberate exclusions

- `@Profile` — its own rule-based expression syntax, not SpEL.
- `@Async` `value` — a bean-name qualifier, not evaluated as SpEL.
- `@RequestMapping` `params`, `headers`, `consumes`, `produces`, `name` — not
  resolved as embedded values by `RequestMappingHandlerMapping`.
- `@RequestPart`, `@RequestAttribute`, `@SessionAttribute` — no expression-bearing
  attributes.
- `@Scheduled` `scheduler`, cache `cacheNames`/`cacheManager` — bean names, not SpEL.
- `@Payload` `expression` — the attribute exists, but every resolver in
  spring-messaging 7.1.0 rejects it (`@Payload SpEL expressions not supported by
  this resolver`); nothing evaluates it.
- `@ConfigurationProperties` — explicitly documented as not evaluating SpEL.
- Spring's own composed annotations — covered by name (see the composed
  annotations section above for user-defined ones).
- Semantic checking of bare identifiers in Spring Security method-security
  expressions (e.g. `@PreAuthorize("hasRole(s)")`) — `hasRole(s)` is
  syntactically valid SpEL (a property read of `s` on the expression root)
  and fails only at method invocation with
  `SpelEvaluationException: EL1008E` (verified against spring-security-core
  7.2.0's `SecurityExpressionRoot`). It cannot be flagged without false
  positives: the root object is extensible — a custom
  `MethodSecurityExpressionHandler` can return a custom root exposing
  arbitrary properties — so an unknown identifier is not provably wrong.
  SpEL diagnostics stay parse-error-only for security expressions.

Modules without local sources (Spring Integration, AMQP, Kafka, Batch, Session,
Cloud, Pulsar, WS, spring-data-mongodb and the other store modules) could not
be verified offline and are out of scope for this pass; only BOMs or binary
jars are present in the local Maven repository. spring-ai was swept and
contains no SpEL-bearing annotation attributes (its prompt templating is
`{placeholder}` string substitution). Spring Data's sources were re-checked
once available locally: beyond `@Query` interpolation (already covered),
projections evaluate the standard `@Value` (already covered), so nothing new.

Maven scope is respected: test-scoped annotations such as spring-test's
`@EnabledIf`/`@DisabledIf` are only resolved in test sources, matching the
analyzer's module dependency model.

## Verification

- 1,670 workspace tests passed, 0 failed, 1 ignored (`cargo test --locked --offline --workspace`;
  baseline before the AOP pointcut work was 1,659 passed).
- Regression test `spring_web_and_core_spel_annotations_use_framework_contexts`
  covers semantic tokens (full and range requests), completion, hover,
  navigation, and diagnostics for the event context and the web/core template
  attributes, including excluded-attribute and unrelated-string controls.
- Regression test `spring_boot_test_and_security_param_spel_contexts` covers the
  same LSP features for `@ConditionalOnExpression` (bare, template, and
  placeholder-only values), `@EnabledIf`/`@DisabledIf`, `@AuthenticationPrincipal`,
  and `@CurrentSecurityContext`.
- Regression test `aop_pointcut_expressions_get_editor_support` covers pointcut
  semantic tokens (designators, types, methods, references, bean names, binding
  parameters), completion (designators, `@` designators, named pointcuts, type
  continuation, execution-head methods, bean names, binding arguments), hover
  (designator docs, types, references, methods), navigation (reference →
  `@Pointcut` method, type → class, bean → bean), and diagnostics (unsupported
  designator, unbalanced parentheses, no diagnostics for unresolved references
  or non-pointcut attributes like `returning`/`@RequestMapping name`).
- Regression test `empty_pointcut_annotations_get_diagnostics` covers the
  empty/blank/missing pointcut family: `@Before("")`, whitespace-only
  literals, bare `@Before`/`@Pointcut`, both expression attributes empty, and
  the Spring-exact guard model (sibling rescue for
  `@AfterReturning(pointcut = "", value = "…")`, shadowed attributes not
  diagnosed — including garbage in a shadowed `value` — constants skipped,
  and the `@AliasFor` default on an `@interface` declaration untouched).
  Runtime evidence for the Spring semantics is in
  `preauth-before-probe/rt/` (spring-aop 7.1.0:
  `AspectJAnnotation` throwing on an all-empty expression attribute set,
  `BeanFactoryAspectJAdvisorsBuilder` swallowing it, and a mixed-aspect probe
  showing one `@Before("")` disabling the valid advice in the same aspect).
  A headless Neovim probe with the real aspectjweaver/spring-context jars
  reproduces the user report (`preauth-before-probe/probe.lua`,
  7 checks: the empty-pointcut diagnostic fires on the exact
  `@Before("") @PreAuthorize("hasRole(s)")` method from the sample-app project,
  `hasRole(s)` stays silent by policy, and the pre-existing SQL
  named-parameter diagnostic is unchanged; the file on disk is never
  modified).
- Regression test `composed_annotations_get_editor_support` covers composed
  annotations: definition-site highlighting on the `@interface`, use-site
  highlighting/completion/hover/navigation for security (`@PreAuthorize`
  meta-annotation with a direct `@AliasFor`), a transitive chain through an
  intermediate annotation, a same-annotation sibling alias on a cache key, the
  host method's parameters in completion, SpEL diagnostics on an aliased
  attribute, a class-level use site, and a no-`@AliasFor` same-name attribute
  that must stay a plain string.
- Regression test `web_mapping_placeholders_get_binding_diagnostics` covers
  the binding diagnostics: unbound placeholders (method path, class prefix,
  `@HttpExchange` client interface), an unmatched `@PathVariable`, the
  `@RequestParam` cross-hint, explicit names, regex variables,
  `required = false`, `Optional`, the `Map` catch-all, unmapped methods,
  inherited interface bindings, contract interfaces, constant path/name/
  required skips, and the messaging family (`@MessageMapping`,
  `@SubscribeMapping` with class prefix, `@ConnectMapping`, marker usage,
  `@DestinationVariable` both directions).
- Regression test `scheduled_annotations_get_diagnostics` covers the
  `@Scheduled` warnings: five-field cron, out-of-range seconds, the three
  structural checks (missing trigger, cron plus `initialDelay`, both
  `initialDelay` forms), and the literal-only skips (valid expression,
  `CRON_DISABLED`, `${…}`, constants). The cron grammar itself is unit-tested
  in `crates/ide/src/scheduled.rs`, including a 178-expression corpus whose
  verdicts come from the real spring-context `CronExpression.parse`.
- Headless Neovim probes against the real sample-app project confirmed
  rendering and behavior for `@EventListener` conditions, mapping path
  templates, `@RequestHeader` defaults, unrelated plain strings
  (`sample-app-spel-framework-probe.lua`), Boot conditions and security
  parameter annotations in main sources
  (`sample-app-spel-boot-probe.lua`), and spring-test conditions in test
  sources (`sample-app-spel-test-probe.lua`).
- AOP pointcut editor support was probed headless in Neovim against a scratch
  Maven project with the real aspectjweaver 1.9.27 and spring-context 7.1.0
  jars from the local repository (`aop-probe/`, 25 checks:
  highlighting, hover, navigation, diagnostics, and completion with buffer
  edits); sample-app itself uses no AspectJ, and no other local real
  project does either. A follow-up probe on sample-app re-verified SpEL
  highlighting, semantic tokens, and pull diagnostics with the new binary
  (`aop-probe/regression.lua`, 5 checks).
- Composed-annotation editor support was probed headless in Neovim against a
  scratch Maven project with the real spring-security-core 7.2.0 and
  spring-context 7.1.0 jars (`composed-probe/`, 15 checks:
  definition-site and use-site highlighting, hover, navigation, diagnostics,
  completion with buffer edits, and an unaliased-attribute negative control);
  sample-app defines no meta-annotated annotations of its own, so the
  real-project probe for this feature is the scratch project plus the sample-app
  regression probe above (5 checks, no regressions).
- Web/messaging binding diagnostics were probed headless in Neovim against a
  scratch Maven project with the real spring-webmvc and spring-messaging
  7.1.0 jars (`web-binding-probe/`, 35 checks: both directions
  for MVC and messaging, the `@RequestParam` cross-hint, client interfaces,
  class prefixes, regex variables, the `Map` catch-all, inherited bindings,
  contract interfaces, constant path/name skips, marker usage, and the
  `@Scheduled` warnings with the real spring-context jar). The
  sample-app regression re-verified zero false positives on its real
  controllers and that the check is active there (an injected unbound
  placeholder in an unsaved buffer is reported; the file on disk is never
  modified).
