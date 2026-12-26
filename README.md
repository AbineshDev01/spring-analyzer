<div align="center">

# spring-analyzer

**A Java language server for Spring Boot, written in Rust. No JVM inside.**

[![CI](https://github.com/AbineshDev01/spring-analyzer/actions/workflows/ci.yml/badge.svg)](https://github.com/AbineshDev01/spring-analyzer/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/AbineshDev01/spring-analyzer)](https://github.com/AbineshDev01/spring-analyzer/releases/latest)

</div>

> [!IMPORTANT]
> **This is a fork of [java-analyzer](https://github.com/l0ng-ai/java-analyzer) by l0ng-ai**, reworked
> for Spring Boot. The Java front end, the project import, the debugger and most of the code here are
> their work; please star and support the original.
>
> **Everything this fork adds is fully vibe coded**: written by AI agents from prompts. It has
> automated tests, but no human has reviewed it line by line. Use it with that in mind.

## What the fork adds

- **SpEL** in `@Value`, `@PreAuthorize`, `@Cacheable`, `@EventListener`, `@Scheduled` and more, including
  your own composed annotations: highlighting, completion, diagnostics, hover and navigation.
- **AOP pointcuts** in `@Around`, `@Before`, `@Pointcut` and friends, with the same editor features.
- **JPQL and SQL** in `@Query` and `@NamedQuery`: highlighting, completion and checks against your entities.
- **Native SQL**, in `@Query` and in `.sql` files: syntax errors, and tables and columns that do not exist,
  checked against your Flyway migrations or, through an editor client, the connected database.
- **Resolved Spring configuration**: hover a key to see the value that wins under the active profiles and
  what it overrides. Injected beans follow `@Profile` and `@ConditionalOnProperty`.
- **Web bindings and cron**: path variables and `@Scheduled` expressions are checked.
- **Requests for running apps and tests**: Spring Boot main classes, JUnit tests, and the build order of
  Maven modules, so an editor can offer IntelliJ-style run configurations.

All of it works offline, and only reports what it can prove wrong. The details are in
[docs/spel-framework-coverage.md](docs/spel-framework-coverage.md).

Everything java-analyzer does is still here: Java 8 through 25, Maven and Gradle import, Lombok,
Spring beans and endpoints, decompiled libraries, and a built-in debugger (`dap`). This fork is based on
java-analyzer 0.3.31.

## Quick start: Neovim

[**spring-boot-neovim**](https://github.com/AbineshDev01/spring-boot-neovim) is a complete Neovim setup
for this server, with run configurations, a test console and debugging. It downloads the server by itself.

## Install the server alone

A JDK must be installed; the server finds it on its own, or set `jdkHome`.

**Linux and Intel Macs** (on Apple Silicon, build from source; there is no download yet)

```sh
os=$(uname -s | sed 's/Darwin/macos/;s/Linux/linux/'); arch=$(uname -m)
mkdir -p ~/.local/bin
curl -fL "https://github.com/AbineshDev01/spring-analyzer/releases/latest/download/spring-analyzer-$os-$arch.gz" \
  | gunzip > ~/.local/bin/spring-analyzer && chmod +x ~/.local/bin/spring-analyzer
```

**Windows:** download `spring-analyzer-windows-x86_64.zip` (or `aarch64`) from the
[latest release](https://github.com/AbineshDev01/spring-analyzer/releases/latest) and put
`spring-analyzer.exe` on your `PATH`.

**From source** (current stable Rust)

```sh
git clone https://github.com/AbineshDev01/spring-analyzer && cd spring-analyzer
cargo build --release --locked --package java-analyzer
cp target/release/java-analyzer ~/.local/bin/spring-analyzer
```

The crate, the `java-analyzer/*` LSP requests and `java-analyzer.toml` keep their original names, so the
upstream documentation applies unchanged. The release binary is called `spring-analyzer` so that both can
be installed side by side.

## Other editors

Any LSP client works: start `spring-analyzer` for `java` files, with the project's top `pom.xml` or
`settings.gradle` as the root. [docs/editors.md](docs/editors.md) covers VS Code, Helix, Zed and
Claude Code for upstream; replace the `java-analyzer` command with `spring-analyzer`. The run windows and
test console are Neovim only.

## Configuration

Settings are passed as `initializationOptions` (or `java-analyzer.*` settings in VS Code); projects
the build files cannot describe can be configured with a `java-analyzer.toml`. See
[docs/configuration.md](docs/configuration.md).

## Documentation

| | |
|---|---|
| [SpEL and Spring expressions](docs/spel-framework-coverage.md) | What this fork adds to the analysis, annotation by annotation |
| [SQL and the database schema](docs/database.md) | What is checked in SQL, and against what |
| [Run configurations and tests](docs/run-configurations.md) | How the Neovim client runs, debugs and tests Spring Boot apps |
| [Features](docs/features.md) | Everything the upstream server does, by area |
| [Editors](docs/editors.md) | VS Code, Neovim, Helix, Zed, Claude Code and the debugger |
| [Configuration](docs/configuration.md) | Server options, `java-analyzer.toml`, language levels, code style |
| [Measurements](docs/measurements.md) | Speed and accuracy on the JDK and real projects |
| [Limitations](docs/limitations.md) | What is deliberately not checked, and why |
| [Architecture](docs/architecture.md) | How the analysis is put together |

## Contributing

A bug in general Java support most likely exists upstream too: please check with
[java-analyzer](https://github.com/l0ng-ai/java-analyzer) first. Spring-specific problems belong here;
a snippet that reproduces them helps most. For building and testing, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE), like java-analyzer. The HQL grammar in `crates/hql-syntax` comes from Hibernate ORM
(Apache-2.0); its licenses are in [`crates/hql-syntax/licenses`](crates/hql-syntax/licenses).
