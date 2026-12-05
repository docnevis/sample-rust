---
module: .cargo/
files: 1
source: 43e416c076e8c1a6
generated_by: DocNevis (claude-haiku-5-5)
---

# .cargo/

## Purpose

Defines three short `cargo` aliases under `[alias]` in `.cargo/config.toml`: `lint` (clippy with warnings as errors), `t` (run tests for all targets), and `rel` (release build). It contains no Rust code of its own.

## Key files

- `.cargo/config.toml`: Only file in the module. Its `[alias]` table maps `lint`, `t`, and `rel` to the cargo subcommands they expand to.

## Public surface

- `cargo lint` expands to `clippy --all-targets -- -D warnings`
- `cargo t` expands to `test --all-targets`
- `cargo rel` expands to `build --release`

## How it works

Cargo reads the `[alias]` table from this config file and rewrites `cargo <name>` into the stored command, passing any extra arguments through. `lint` runs clippy over all targets and passes `-D warnings` after `--`, so any clippy warning fails the command. `t` and `rel` run tests and a release build over the same target set or profile, with no extra flags.

## Watch out for

- `lint` treats every clippy warning as an error because of `-D warnings`, so new warnings will fail it.
- `--all-targets` means `lint` and `t` also cover tests, benches, and examples, not only the library and binaries.
- `rel` only builds in release mode. It does not run the binary.
- Renaming or removing an alias breaks any scripts, docs, or habits that call `cargo lint`, `cargo t`, or `cargo rel`.
- The card only shows the alias definitions. It does not show whether clippy is installed or whether CI calls these aliases.
