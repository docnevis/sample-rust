# AGENTS.md

Guidance for AI coding agents working in this repository. Sections between `docnevis`
markers are generated from the code by DocNevis and updated when the code changes; edit
the text outside them freely.

## Overview

<!-- docnevis:begin id=agents-overview source=37a89f1783243153 -->
logq is a Rust command-line tool (edition 2024, minimum Rust 1.85) for searching, counting and following structured log files. The CLI is built with clap and uses five subcommands, `search`, `count`, `levels`, `head` and `tail`, defined as variants of the `Command` enum. Output can be text, JSON, logfmt or CSV through the `OutputFormat` enum. `count --by` groups results by level, target or hour. Settings such as `LOGQ_FILE`, `LOGQ_FORMAT` and `LOGQ_MAX_LINE` can come from environment variables, and `NO_COLOR` is respected. Errors are variants of `LogqError`, and each one maps to its own process exit code. The release build produces the binary `target/release/logq`.
<!-- docnevis:end -->

## Commands

<!-- docnevis:begin id=agents-commands source=37a89f1783243153 -->
- `cargo build --release`: Build release binary
- `make build`: Build release binary
- `cargo test --all-targets`: Run tests
- `make test`: Run tests
- `cargo clippy --all-targets -- -D warnings`: Lint
- `make lint`: Lint
- `cargo fmt --all`: Format code
- `make fmt`: Format code
- `cargo fmt --all -- --check`: Check formatting
- `make check`: Lint, test and format check
- `make install`: Install binary to $(PREFIX)/bin
- `make clean`: Remove build artifacts
- `cargo doc --no-deps`: Build documentation
- `make doc`: Build documentation
- `cargo rel`: Build release binary (alias)
- `cargo t`: Run tests (alias)
- `cargo lint`: Lint (alias)
<!-- docnevis:end -->

## Layout

<!-- docnevis:begin id=agents-layout -->
- `./` (4 files, top level): logq is a Rust CLI (crate `logq` v0.3.0) for searching, counting and following structured log files. ([card](ai-docs/cards/root.md))
- `.cargo/` (1 file): Defines three short `cargo` aliases under `[alias]` in `.cargo/config.toml`: `lint` (clippy with warnings as errors), `t` (run tests for all targets), and... ([card](ai-docs/cards/cargo.md))
- `.github/` (2 files): Defines the GitHub Actions workflow "Docs" that runs the docnevis action to check docs on pull requests and open doc-fix pull requests on pushes to main. ([card](ai-docs/cards/github.md))
- `src/` (8 files): logq's src/ module: the library and binary behind the `logq` CLI, which searches, counts, tails and lists levels of structured log files. ([card](ai-docs/cards/src.md))
- `tests/` (2 files): Integration tests for the `logq` binary, run as a user would: they invoke the compiled CLI against a fixture log file and assert on stdout, stderr, and exit... ([card](ai-docs/cards/tests.md))
<!-- docnevis:end -->

## What the code defines

<!-- docnevis:begin id=agents-facts -->
- **cli_command** (5): Each subcommand of the logq CLI, i.e. each variant of the clap `Command` enum (derived with Subcommand), with its doc comment as description. Documented in `README.md`, `docs/development.md`, `docs/cli-reference.md`.
  `count`, `head`, `levels`, `search`, `tail`
- **cli_flag** (10): Each `#[arg(...)]` option on the `Cli` struct or a `Command` variant, with its short and long names, the subcommand it belongs to (or global), its default and its doc comment; leave out hidden arguments. Documented in `README.md`, `docs/development.md`, `docs/usage.md`, `docs/cli-reference.md`.
  `by`, `file`, `format`, `ignore-case`, `level`, `limit`, `lines`, `quiet`, `since`, `target`
- **env_var** (4): Each environment variable the program reads, from `env = "..."` in clap arguments or from `get("...")` / `std::env::var` calls; leave out variables only set or removed in tests. Documented in `README.md`, `docs/development.md`, `docs/usage.md`, `docs/configuration.md`, `docs/cli-reference.md`.
  `LOGQ_FILE`, `LOGQ_FORMAT`, `LOGQ_MAX_LINE`, `NO_COLOR`
- **output_format** (4): Each variant of the `OutputFormat` enum that `--format` accepts, with its doc comment and the shape of its output (e.g. CSV header, JSON Lines fields). Documented in `README.md`, `docs/usage.md`, `docs/cli-reference.md`.
  `csv`, `json`, `logfmt`, `text`
- **count_grouping** (3): Each variant of the `GroupBy` enum that `count --by` accepts, with its doc comment. Documented in `README.md`, `docs/usage.md`, `docs/cli-reference.md`.
  `hour`, `level`, `target`
- **log_level** (5): Each variant of the `Level` enum, in order from least to most serious, with any extra spellings `from_str` accepts (such as WARNING for WARN). Documented in `README.md`, `docs/usage.md`, `docs/cli-reference.md`.
  `debug`, `error`, `info`, `trace`, `warn`
- **exit_code** (5): Each variant of the `LogqError` enum with the process exit code `LogqError::exit_code` returns for it. Documented in `README.md`, `docs/usage.md`.
  `BadTimestamp`, `EmptyPattern`, `Io`, `NoRecords`, `Setting`
- **make_target** (9): Each target in the Makefile and the command it runs, plus variables a user may set such as PREFIX. Documented in `docs/development.md`.
  `build`, `check`, `clean`, `doc`, `fmt`, `install`, `lint`, `PREFIX`, `test`
- **cargo_alias** (3): Each alias in the [alias] table of the cargo config and the cargo command it expands to. Documented in `docs/development.md`.
  `lint`, `rel`, `t`
<!-- docnevis:end -->

## Documentation

<!-- docnevis:begin id=agents-docs -->
- [logq](README.md)
- [logq command-line reference](docs/cli-reference.md)
- [Configuration](docs/configuration.md)
- [Building, testing and contributing](docs/development.md)
- [Using logq](docs/usage.md)
<!-- docnevis:end -->

## Working with the docs

<!-- docnevis:begin id=agents-rules -->
- Sections between `docnevis:begin` and `docnevis:end` markers, in these docs and in
  this file, are generated. Change the code or `.docnevis.yml`, not the generated text.
- After changing code, run `docnevis check` to see which docs it made outdated, and
  `docnevis run --mode write` to update them.
- `.docnevis/decisions.json` records parts of the docs reviewed as "no change needed".
<!-- docnevis:end -->
