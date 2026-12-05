# Common tasks; each one wraps cargo.
PREFIX ?= $(HOME)/.local

.PHONY: build test lint fmt check doc install clean

build:
	cargo build --release

test:
	cargo test --all-targets

lint:
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

check: lint test
	cargo fmt --all -- --check

doc:
	cargo doc --no-deps

install: build
	install -Dm755 target/release/logq $(PREFIX)/bin/logq

clean:
	cargo clean
