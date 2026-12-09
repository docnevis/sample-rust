# Building, testing and contributing

How to build, test, lint and install logq, with the Makefile targets and cargo aliases contributors use, and a map of the source code.

## Overview

logq is a command-line tool to search, count and follow structured log files. It reads lines shaped like `<timestamp> <LEVEL> <target>: <message>` from a file or standard input and skips any other lines.

To work on it you need a Rust toolchain that supports edition 2024. `Cargo.toml` sets `rust-version = "1.85"`. The crate has three dependencies:

- `clap` (with the `derive` and `env` features) for the command line
- `serde` (with `derive`) and `serde_json` for JSON output

## Common workflow

Each Makefile target wraps a cargo command. The usual steps are:

1. **Build:** `make build` runs `cargo build --release` and produces `target/release/logq`.
2. **Test:** `make test` runs `cargo test --all-targets`.
3. **Lint:** `make lint` runs `cargo clippy --all-targets -- -D warnings`, so any clippy warning fails the build.
4. **Format:** `make fmt` runs `cargo fmt --all`.
5. **Check before submitting:** `make check` runs `lint` and `test`, then `cargo fmt --all -- --check`. Run it before you submit a change.
6. **Docs:** `make doc` runs `cargo doc --no-deps`.
7. **Install:** `make install` builds first, then copies the binary to `$(PREFIX)/bin/logq` with mode 755. `PREFIX` defaults to `$(HOME)/.local`. Because it is set with `?=`, you can override it from the environment or on the make command line.
8. **Clean:** `make clean` runs `cargo clean`.

If you prefer cargo directly, `.cargo/config.toml` defines shorter aliases: `cargo lint`, `cargo t` and `cargo rel`.

The release profile turns on link-time optimisation (`lto = true`) and strips the binary (`strip = true`).

## Make targets

<!-- docnevis:begin id=development-make-target -->
| Target | Command | Depends on |
| --- | --- | --- |
| `build` | cargo build --release | none |
| `check` | cargo fmt --all -- --check | lint test |
| `clean` | cargo clean | none |
| `doc` | cargo doc --no-deps | none |
| `fmt` | cargo fmt --all | none |
| `install` | install -Dm755 target/release/logq $(PREFIX)/bin/logq | build |
| `lint` | cargo clippy --all-targets -- -D warnings | none |
| `PREFIX` | none | none |
| `test` | cargo test --all-targets | none |
<!-- docnevis:end -->

## Cargo aliases

<!-- docnevis:begin id=development-cargo-alias -->
| Alias | Expands to |
| --- | --- |
| `lint` | clippy --all-targets -- -D warnings |
| `rel` | build --release |
| `t` | test --all-targets |
<!-- docnevis:end -->

## Code layout

`src/lib.rs` declares the modules and re-exports their main types:

- **`cli`**: the clap command line, `Cli` and `Command`. It has the global options `-f`/`--file` (also `LOGQ_FILE`), `--format` (also `LOGQ_FORMAT`, default text) and `-q`/`--quiet`. The subcommands are `search`, `count`, `head`, `tail` and `levels`.
- **`config`**: `Settings::from_env` reads `LOGQ_MAX_LINE` (a positive number, default `DEFAULT_MAX_LINE` = 8192) and `NO_COLOR` (if set, colour is off).
- **`error`**: `LogqError` and `exit_code`. The codes are 2 for an I/O error, 3 for an empty pattern, 4 for no records and 5 for a bad setting.
- **`format`**: the `Formatter` trait and its implementations `TextFormatter`, `JsonFormatter` (JSON Lines) and `CsvFormatter`. `OutputFormat` selects which one to use.
- **`query`**: `Query` holds the matching logic (`validate` and `matches`). `count` groups records by `GroupBy` (level, target or hour), and `tail` returns the last records.
- **`record`**: `Level` and `Record`. `parse_line` turns a `<timestamp> <LEVEL> <target>: <message>` line into a `Record`.
- **`lib`**: `read_records` reads a file or standard input, cuts lines longer than `max_line` and skips lines that are not records. `run` carries out a parsed command and returns 0, or 1 when a search finds nothing.
- **`main`**: parses `Cli`, builds `Settings` from the environment and calls `run`. On error it prints `logq: <error>` to standard error and exits with the error's code.

### Adding an output format

1. Write a type that implements `Formatter`. You must provide `name`, `record` and `counts`. Override `begin` or `end` if the format needs a header or footer, as `CsvFormatter` does for its header row.
2. Add a variant to `OutputFormat`. Because it derives `ValueEnum`, `--format` accepts the new variant automatically.
3. Return your type from the new match arm in `OutputFormat::formatter`.

The unit test `every_format_has_a_formatter` checks that each variant's `--format` name matches its formatter's `name()`.

## Tests

Unit tests sit in a `#[cfg(test)]` module at the bottom of `config`, `format`, `query` and `record`. They cover:

- default settings and rejection of a bad `LOGQ_MAX_LINE`
- text, JSON and CSV output, including CSV quoting
- level filtering, case-insensitive matching, count ordering and `tail`
- line parsing and parsing levels in any case

End-to-end tests are in `tests/cli.rs`. They run the built binary (`CARGO_BIN_EXE_logq`) against `tests/data/app.log`. That file is a small log with ten lines, one of which is not a record. Each run removes `LOGQ_FILE`, `LOGQ_FORMAT` and `LOGQ_MAX_LINE` from the environment and sets `NO_COLOR`, so the results don't depend on the developer's environment. The tests check:

- a search filtered by level
- exit code 1 and empty output when a search finds nothing
- quiet mode (`-q`/`--quiet`) printing nothing while still setting the exit code
- `count --by target` output as JSON
- `tail` output as CSV
- the order of `levels`
- the separate exit codes: 2 for a missing file, 3 for a blank pattern, 4 for a file with no records, and 5 for an invalid `LOGQ_MAX_LINE`

Run everything with `make test` or `cargo t`.
