---
module: ./
files: 4
source: 053eb38e2c0991c3
generated_by: DocNevis (claude-haiku-5-5)
---

# ./

## Purpose

logq is a Rust CLI (crate `logq` v0.3.0) for searching, counting and following structured log files. This module is the root of the crate: its Cargo manifest, lockfile, Makefile wrapper and gitignore.

## Key files

- `Cargo.toml`: Package manifest: name `logq`, version 0.3.0, edition 2024, rust-version 1.85. Depends on clap (derive, env), serde (derive), serde_json. Release profile uses lto and strip.
- `Cargo.lock`: Generated lockfile (version 4) pinning all dependencies. Do not hand-edit.
- `Makefile`: Wraps cargo for build, test, lint, fmt, check, install and clean. PREFIX defaults to $(HOME)/.local.
- `.gitignore`: Ignores /target and .docnevis/cache/.

## Public surface

- make build (cargo build --release)
- make test (cargo test --all-targets)
- make lint (cargo clippy --all-targets -- -D warnings)
- make fmt (cargo fmt --all)
- make check (lint + test + cargo fmt --all -- --check)
- make install (installs target/release/logq to $(PREFIX)/bin/logq)
- make clean (cargo clean)
- make doc (cargo doc --no-deps)
- PREFIX make variable (default $(HOME)/.local)
- Binary name: logq

## How it works

The Makefile is a thin layer over cargo, with each target running one cargo command. `install` depends on `build` and copies the release binary to $(PREFIX)/bin/logq using install -Dm755. `check` runs clippy with warnings treated as errors, runs the tests, and then checks formatting. Cargo.toml defines the single binary crate and its three runtime dependencies; Cargo.lock pins their resolved versions. The source tree is not part of this module's files, so the entry points are not visible here.

## Watch out for

- `make check` runs `cargo fmt --all -- --check` last, after lint and test. Formatting drift only fails at the end, so run `make fmt` before committing.
- Clippy runs with `-D warnings`, so any new warning fails `make lint` and `make check`.
- Changing dependencies in Cargo.toml requires regenerating Cargo.lock. Do not edit Cargo.lock by hand.
- Edition 2024 needs a toolchain that supports it, and rust-version 1.85 is the MSRV that Cargo enforces.
- `make install` uses the release build (with LTO and stripping), so it is slower than a debug build.
- The `.docnevis/cache/` directory is gitignored. It is not part of the crate.
