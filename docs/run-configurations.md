# Spring Boot Run Configurations

IntelliJ-style run configurations for Spring Boot, built entirely on the offline
project model: no Maven run, no daemon, no network. The server answers two new
requests (`springBootMainClasses`, `junitTests`) and extends `projectClasspath`.
The Neovim client ([spring-boot-neovim](https://github.com/AbineshDev01/spring-boot-neovim)) builds with `javac`, runs the app in a job-control panel,
launches the debugger through the existing `java-analyzer dap` adapter, and runs
JUnit tests through neotest on the same build.

## Server side

### `java-analyzer/springBootMainClasses`

Documented in [editors.md](editors.md#java-analyserspringbootmainclasses).
Summary of what counts as a Spring Boot main class:

- the module's resolved dependencies contain `org.springframework.boot:spring-boot`
  in a non-test scope (starters count — the dependency list is the resolved
  transitive closure);
- the class is a top-level class in a **main** source root;
- it declares `public static void main(String[])` itself — `String...` and
  `java.lang.String[]` count; inherited mains, generic mains and static mains
  in interfaces do not (宁缺毋滥: everything reported is provably runnable).

Each entry carries `mainMethod`, the range of that method; the gutter icon goes
on its start line.

The request is deferred until the project import finishes, like
`projectClasspath`, so a client can send it immediately after `initialize`.

### `projectClasspath` gains `sourceRoots` and `buildOrder`

The response now lists the source roots compiled for the requested scope
(`runtime`: main + generated; `test`: those + test roots). The client uses them
as the input file set for `javac`.

`buildOrder` lists the steps that produce the scope's output: the workspace
modules it depends on, transitively, dependencies first, the requested module
last. Each step has `projectRoot` and `scope`; the client compiles them in order.

### `java-analyzer/junitTests`

The test classes and methods of the test source roots, with their module and
positions; the neotest adapter and the test gutter use them. Deferred until the
import finishes, like the other two.

Implementation: `crates/ide/src/boot_mains.rs` (main classes),
`crates/ide/src/junit_tests.rs` (tests),
`crates/java-analyzer/src/lsp_ext.rs` + `handlers.rs` (LSP plumbing),
`crates/java-analyzer/src/project_classpath.rs` (`sourceRoots`, `buildOrder`).

## Client side (Neovim / LazyVim)

Files: `~/.config/nvim/lua/config/java_root.lua`,
`~/.config/nvim/lua/config/spring_run/{init,lsp,store,env_file,dialog,prompts,build,process,panel,run_header,run_log,gutter,test_runner,test_process,test_session,test_positions,test_model,test_output,test_view,test_console,test_diff,test_gutter,test_bootstrap,neotest_adapter}.lua`
and `~/.config/nvim/lua/plugins/{java,spring-boot-run}.lua`.

| Command | Effect |
| --- | --- |
| `:SpringBootConfigs` | The run configurations dialog |
| `:SpringBootNew` | The same, adding a configuration |
| `:SpringBootRun [name]` | Build with javac, run in the run window (picker when there are several, dialog when there are none) |
| `:SpringBootDebug [name]` | Build with javac, launch under nvim-dap |
| `:SpringBootConsole` | Bring the run window back |
| `:SpringBootTestConsole` | Bring the test console back, or the last run recorded in the project |
| `<leader>jr` / `<leader>jd` | Run / debug the main class at the cursor (gutter line) |

- **Project root** (`java_root.lua`, shared by the LSP client and the runner):
  the topmost Maven reactor above the buffer, so sibling modules are visible.
  Library sources opened from the cache belong to the project of the buffer they
  were opened from.
- **Store**: `<root>/.java-analyzer/run-configs.json` —
  `{ name, mainClass, module, activeProfiles[], vmArgs, args, env{}, envFile, workingDirectory, useForTests }`.
  The main class's file location is re-resolved on every run, so moving files
  does not break configs. Entries the client does not understand are kept as
  they are. A file that cannot be parsed is never overwritten: the dialog offers
  to open it at the error. If the file changed outside the dialog, the dialog
  reloads it and drops the pending change. The folder gets a `.gitignore` with
  `*` on first save. Both files are written readable by the user only.
- `env` is prompted: one or more `KEY=VALUE` pairs, separated by `,` or `;`
  (`A=1,B=2;C=3`); a separator only starts a new pair when another `KEY=` follows
  it, so values containing commas or semicolons stay whole (a value that itself
  ends in `,KEY=…`, like some JDBC URLs, must be added alone or via the JSON).
  Values may be empty. A relative `workingDirectory` is meant from the project
  root. Env vars are merged over the editor's environment for both run and debug.
- **Env file**: `envFile` (dialog row "Env file", a path from the project root)
  is read at every run; the config's own `env` overrides it. Nothing is read
  unless a config names one. Lines are `KEY=VALUE`, with optional `export`, `#`
  comments and quotes. Multi-line values and `$VAR` expansion are not supported.
- **Secrets**: variables whose name or value looks like a credential (`password`,
  `token`, `key`… or `user:pass@` in a URL) are masked until `v`. `m` moves them
  into the env file (`.env` unless the config names another), replacing
  same-named variables there, and offers to add that file to the root
  `.gitignore` when git would pick it up.
- **Build**: `javac` with an argfile (classpath, output dir, encoding, `--release`
  and JDK all come from `projectClasspath`, the same numbers the debugger uses);
  the argfile lives in a scratch directory for the one compile. Builds, for runs
  and tests alike, run one at a time: a second one waits in a queue, and a build
  still running after 10 minutes is reported as failed. A run compiles the
  `buildOrder`, workspace dependencies first, each into its own output directory. Annotation processors
  on the class path run (`-proc:full` on JDK 23+, where javac disabled them by
  default), so Lombok sources compile. A module whose inputs and classes are
  unchanged is skipped (its stamp is `<module>-<hash>.json` in the same folder).
  A compile goes to a scratch directory and only success replaces the output: a
  failed compile keeps the old classes. Classes compiled from sources whose
  source is gone are removed. Errors land in the quickfix list; the run window
  shows them in its tab, and the test runner opens the list.
- **Resources**: `src/main/resources` (and `src/test/resources` for tests) are
  copied to the output directory when they changed. Resources copied earlier are
  removed when their source goes, unless someone else wrote the file since.
  Maven's `@placeholder@` filtering is not done: an `application*` file with
  placeholders keeps the copy Maven made; without one it is copied as it is.
- **Dialog** (`dialog.lua`): configurations left, fields right, saved on every
  change. Fields: Name, Main class, Module, Active profiles, VM options, Program
  arguments, Working directory, Used for tests, Env file, then the Environment
  variables. Keys: `a` add, `c` copy, `x` delete, `<Tab>` / `h` / `l` switch
  panes, `<CR>` edit a field (on Environment it adds variables; `x` on a variable
  removes it), `v` show secrets, `m` move secrets to the env file, `r` / `d` run /
  debug, `q` / `<Esc>` close. "Used for tests" marks the one configuration of
  its module whose env and profiles the module's tests inherit.
- **Run window** (`panel.lua`, `run_header.lua`, `run_log.lua`): one tab per
  configuration, sharing the bottom of the screen with the test console (only one
  is open at a time). The winbar shows the tabs, the filter, the state (building,
  starting, running on a port with its startup time, debugging, stopped, exit
  code or the failure) and clickable buttons: `r` rebuild and rerun, `s` stop, `d`
  debug, `o` open in the browser, `e` edit, `c` clear. Keys: `f` filter (all
  output, INFO and above, WARN and above, ERROR only, or a text; a text filter
  keeps whole log records), `a` send a line to the program's input, `<Tab>` /
  `<S-Tab>` next / previous tab, `<CR>` go to a stack frame or javac error
  (library frames open the library source through `java-analyzer/classFile`), `q`
  hide. The browser URL is `http(s)://localhost:<port><context path>`, https when
  the server says so. Launching a configuration that is still running stops the
  old process first. Hiding the window keeps processes running; wiping a tab's
  buffer kills its process.
- **Profiles**: `application-*.yml/.yaml/.properties` in the module's resources
  are offered by the "Active profiles" row (others can be entered by hand); the
  selection becomes `SPRING_PROFILES_ACTIVE` for runs and tests.
- **Debug**: the same launch path as the existing `nvim-dap` wiring, with the
  config's `mainClass`, `vmArgs`, `args`, `env` and profiles passed through; hot
  code replace works as before. The session's output goes to the config's tab,
  and restarts from nvim-dap reuse that tab. The debugger gives the program no
  stdin, so `a` is refused while debugging.
- **Gutter** (`gutter.lua`): `▶` / `🐞` signs on the `main()` method line of
  discovered main classes (IntelliJ-style; terminal signs cannot be clicked — use
  the keymaps); `<leader>jr` / `<leader>jd` on that line run or debug it, creating
  a default config (named after the class) when none exists. The signs refresh
  when a Java file is saved.
- **JUnit tests (neotest)**: the adapter in `neotest_adapter.lua` plugs into the
  LazyVim test extra; the standard keymaps apply — `<leader>tr` runs the test
  nearest the cursor, `<leader>tt` the file, `<leader>tT` a directory, `<leader>td`
  debugs the nearest test under nvim-dap, `<leader>tS` stops, `<leader>to` shows
  the output of a test, `<leader>ts` toggles the summary, and
  `:SpringBootTestConsole` reopens the test console. Tests get the env vars and
  active profiles of the module's "Used for tests" configuration, else its first
  one; a module without a configuration runs plain. Discovery comes from
  `java-analyzer/junitTests` (`@Test`, `@ParameterizedTest`, `@RepeatedTest`,
  `@TestFactory`, `@TestTemplate`, `@Nested` inner classes); `▶` signs mark test
  methods and test classes (`test_gutter.lua`). Running goes through the same
  javac/argfile infrastructure: main and test sources compile into
  `target/classes` and `target/test-classes`, then a small bootstrap class
  (`test_bootstrap.lua`) executes the selection and reports per-test results. It
  is compiled once per launcher, JDK and bootstrap source under
  `.java-analyzer/test/bootstrap/`, against the junit-platform-launcher from the
  test classpath or else `~/.m2` (the version matching the engine). `@Nested`
  classes run under their `Outer$Inner` binary names. Method selectors are
  double-quoted in the java `@argfile` because `#` starts a comment there; file
  runs select only top-level classes (Jupiter discovers `@Nested` classes through
  their outer class, so listing both would run them twice), and a
  `src/test/java` file without tests bows out with a notification instead of an
  error. Build failures land in the quickfix list, which the test run opens.
- **Test console** (`test_console.lua`, `test_view.lua`, `test_diff.lua`): IntelliJ's
  test runner window. It opens below the editor when a run starts, without taking
  the focus, and updates live. Left: the test tree (classes, `@Nested`,
  parameterized invocations; each overload is its own row) with status icons and
  durations. Right: the output of the selected node — a test's own, a class's
  including its Spring startup — under an "N failing, N passing" header, with ANSI
  colors, underlined stack frames and the "Process finished with exit code"
  trailer. When a run ends the first failed test gets selected. Keys, also as
  clickable header buttons for the first five: `r` rerun, `R` rerun failed, `s`
  stop, `p` / `i` show passed / ignored, `t` sort by duration, `h` / `l` / `za`
  fold, `<CR>` go to the test or stack frame (library frames open their source as
  in the run window), `D` compare expected and actual of a failed assertion (a vim
  diff in its own tab, `q` closes it), `[` / `]` the previous / next of the last
  10 runs, `q` close. `:SpringBootTestConsole` reopens it, or restores the
  project's last run from disk. LazyVim's output float and quickfix window on
  failures are turned off in its favor (the float for every language: neotest has
  no per-adapter switch).
- **How it works**: next to `console.log` (everything the process prints) the
  bootstrap writes `events.log` — tree nodes, start/finish with duration, byte
  offsets into `console.log` that make any node's output a slice of that file,
  and `DIFF` entries pointing at `<id>.expected` / `<id>.actual`. Each test method
  also gets its own log for `<leader>to`. All of it is in
  `.java-analyzer/test/logs/<start time>/<module>/`: one directory per run, and
  the last 10 runs are kept. A directory run is one console run with a row per
  Maven module; the modules still run one JVM after another. JUnit's parallel
  mode interleaves the output of concurrent tests.

## Known limitations

- No stdin while debugging: the debugger gives the program none (`a` says so).
- Overloads share one neotest position: neotest counts the worst of them and
  shows one row. The test console lists each overload, and `R` reruns the exact
  failed ones.
- After a restart only the last test run is restored (`:SpringBootTestConsole`);
  run-window tabs start empty.
- Env files: multi-line values and `$VAR` expansion are not supported.
- Secrets in `vmArgs` and `args` are not masked: they show in the run window's
  command line and are stored in plain text.
- A sibling module that plain javac cannot compile blocks the run.
- Java classes a Maven plugin unpacks into `target/classes` are removed when that
  module is recompiled.

## Scope and exclusions

Covered, and verified against real Spring Boot 3.4.5 jars:

- main-class discovery, javac build (including multi-module `buildOrder`), run
  panel, debug launch, profiles, env files, gutter icons — Spring Boot **Maven**
  projects.
- JUnit test running via neotest (discovery, gutter icons, run nearest / file /
  directory, debugging, per-test results, failure diagnostics) for the same Maven
  projects.

Explicitly excluded (documented decisions, not gaps):

- **Gradle** — the client turns the Gradle importer off (`lua/plugins/java.lua`):
  importing a Gradle project runs its own build scripts, so run configs are
  Maven-only.
- **Test-scope mains** — tests belong to the build tool.
- **JMX / actuator dashboard, devtools remote restart** — IntelliJ extras with
  no offline equivalent worth the complexity.
- **`shortenCommandLine`** — the `java` command uses a plain `-cp`; only the
  `javac` invocation needs an argfile (it always gets one).
- **TestNG / Spock / Kotest** — JUnit Platform annotations only.
- **JUnit 4 execution** — `@org.junit.Test` methods are discovered, but
  running them needs `junit-vintage-engine` on the test classpath (the
  JUnit Platform discovers nothing without an engine); the runner reports
  that as a run failure.
- **`spring-boot-test` slices / mock infrastructure** — plain JUnit execution
  only; `@SpringBootTest` works because it is just a test class, but no
  test-specific tooling (mockito extensions, test slices) is verified.

## Verification

- `crates/ide/src/boot_mains.rs` — 5 unit tests (detection shapes, scopes,
  starter transitivity, sorting, inherited mains).
- `crates/ide/src/junit_tests.rs` — 4 unit tests (annotation shapes, JUnit 4
  qualified names, `@Nested` `$` binary names, lifecycle-only classes
  excluded).
- `crates/java-analyzer/src/tests.rs` — `spring_boot_main_classes_of_maven_project`
  (hermetic local repository with an empty spring-boot jar; tests deferral,
  test-root exclusion, non-Boot-module exclusion), `sourceRoots` and `buildOrder`
  assertions in `project_classpath_of_maven_modules`, and
  `junit_tests_of_maven_project` (discovery fields, `@Nested`, test-root-only).
- Headless probes in `~/.config/nvim/tests/spring_run/`, run with `run.sh [name]`
  (no name runs all: seven suites, 337 checks). Each runs against a throwaway
  copy of `fixture/` with real jars from `~/.m2`, real javac and a real JVM:
  - `build` (33 checks) — a Maven multi-module project (app → core → api, tests
    through core's test-jar), build order, skipped modules, stale classes,
    resources, failed compiles.
  - `config` (63 checks) — the configuration store, the dialog's safety (external
    edits, unparsable files, secrets), env files and gutter icons.
  - `console` (68 checks) — the test console through real neotest runs: tree,
    live output, keys, jumps, rerun failed, stop, history, restore from disk.
  - `modules` (39 checks) — two Spring Boot modules with Lombok (app → core): run
    and rerun from the run window, and simultaneous builds (queued).
  - `run` (39 checks) — a real Spring Boot web app: stored config reuse from the
    gutter, header states, colors, port, rerun, stop, tabs, every dialog field,
    argument passing, resources, build errors.
  - `runwin` (67 checks) — the run window beyond plain runs: debugging, renames,
    filter, input, library frames, browser URLs.
  - `testdebug` (28 checks) — debugging tests, and one run over several Maven
    modules.
