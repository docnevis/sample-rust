---
module: tests/
files: 2
source: ae8481bbcde61ac6
generated_by: DocNevis (claude-haiku-5-5)
---

# tests/

## Purpose

Integration tests for the `logq` binary, run as a user would: they invoke the compiled CLI against a fixture log file and assert on stdout, stderr, and exit codes. Nothing in this module is library code; it only exercises the binary's behavior.

## Key files

- `tests/cli.rs`: Test suite. Helper `logq` runs the binary via CARGO_BIN_EXE_logq with LOGQ_FILE, LOGQ_FORMAT, LOGQ_MAX_LINE cleared and NO_COLOR=1; `stdout` helper decodes output. Tests cover search, quiet, count, tail, head, levels, and error exit codes.
- `tests/data/app.log`: Fixture log (10 lines, one malformed line 'this line is not a log record'). Format: RFC3339 timestamp, LEVEL, target, message. Tests assert exact output against these lines.

## Public surface

- Binary `logq` (built from the crate; used via env!("CARGO_BIN_EXE_logq"))
- CLI flags exercised: -f/--file, --format (json, csv, logfmt), -q/--quiet, --level, --since/-s, --by, -n
- Subcommands exercised: search, count --by target, tail -n, head -n, levels
- Env vars read by the binary: LOGQ_FILE, LOGQ_FORMAT, LOGQ_MAX_LINE, NO_COLOR
- Exit codes asserted: 0 success, 1 no match, 2 unreadable file, 3 empty/blank search pattern, 4 non-log file, 5 invalid LOGQ_MAX_LINE, 6 unparseable --since timestamp

## How it works

Each test spawns the `logq` binary with a fixed argument list and clears LOGQ_* env vars so the developer's shell cannot change results. The fixture path LOG is built from CARGO_MANIFEST_DIR. Assertions compare full stdout strings (exact timestamps, padded level column, line numbers) or the first line for JSON output, and check exit codes. The error test also checks that stderr starts with a specific message for a missing file.

## Watch out for

- Assertions are exact string matches: changing output formatting (level padding, CSV header, JSON key order, line numbering) breaks tests even if behavior is otherwise correct.
- Tests depend on fixture contents in tests/data/app.log; editing that file (adding, removing, or reordering lines) changes expected line numbers and counts.
- The malformed line in the fixture must be skipped by the binary; tail's CSV line number (10) reflects that the file has ten lines including the bad one.
- Each test clears LOGQ_FILE, LOGQ_FORMAT and LOGQ_MAX_LINE, but the error-code test sets LOGQ_MAX_LINE=none manually; new env-dependent tests must follow the same clearing pattern.
- Exit code 1 is used both for 'no matches' and, in quiet_prints_nothing, for searching the target name 'db' (which is not in messages), so search matches only the message text, not the target.
- The `-q` test passes the flag before the subcommand; the `--quiet` case is after `-f`. Both positions are expected to work.
