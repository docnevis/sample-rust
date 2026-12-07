---
module: src/
files: 8
source: d035ca1f6be09783
generated_by: DocNevis (claude-haiku-5-5)
---

# src/

## Purpose

logq's src/ module: the library and binary behind the `logq` CLI, which searches, counts, tails and lists levels of structured log files. It parses each line of `<timestamp> <LEVEL> <target>: <message>` into a Record, then applies a query or grouping and writes the result as text, JSON Lines or CSV.

## Key files

- `src/lib.rs`: read_records loads records from a file or stdin; run() dispatches commands and returns the exit code (0 done, 1 when a search finds nothing).
- `src/cli.rs`: clap definitions: global flags --file, --format, --quiet, and the subcommands search, count, head, tail, levels.
- `src/record.rs`: Level enum (trace, debug, info, warn, error), Record struct, parse_line, Record::hour.
- `src/query.rs`: Query (validate, matches), GroupBy, count, head and tail helpers.
- `src/format.rs`: Formatter trait with TextFormatter, JsonFormatter, CsvFormatter and LogfmtFormatter; OutputFormat picks one (text, json, csv, logfmt).
- `src/config.rs`: Settings::from_env: LOGQ_MAX_LINE (default 8192) and NO_COLOR.
- `src/error.rs`: LogqError variants and exit codes: Io 2, EmptyPattern 3, NoRecords 4, Setting 5, BadTimestamp 6.
- `src/main.rs`: Binary entry: parses args, builds Settings from the environment, calls run, maps errors to exit codes.

## Public surface

- Cli, Command (clap types)
- Settings::from_env, DEFAULT_MAX_LINE
- run(&Cli, &Settings, &mut dyn Write) -> Result<i32, LogqError>
- read_records(Option<&Path>, max_line) -> Result<Vec<Record>, LogqError>
- Record, Level, parse_line
- Query, GroupBy, query::count, query::head, query::tail
- Formatter trait, OutputFormat::formatter
- LogqError::exit_code()
- CLI commands: search, count, head, tail, levels; flags --file/-f, --format, --quiet/-q, --level/-l, --target/-t, --since/-s, --ignore-case/-i, --limit/-n, --by, --lines/-n; env LOGQ_FILE, LOGQ_FORMAT, LOGQ_MAX_LINE, NO_COLOR

## How it works

main.rs parses the Cli and builds Settings from the process environment, then calls run(). run() handles `levels` directly. For other commands it reads the whole input (file or stdin) with read_records, which skips non-record lines and fails with NoRecords if none parse. Search validates the Query (an empty pattern or a bad --since fails with EmptyPattern or BadTimestamp), filters with matches, and caps output at --limit. Count, head and tail delegate to query.rs. Output goes through the chosen Formatter, and --quiet swaps the writer for a sink so only the exit code remains.

## Watch out for

- A search with no matches returns Ok(1), not an error; main casts the code with `as u8`.
- read_records loads the entire input into memory before any command runs.
- Lines are cut to max_line bytes at a UTF-8 char boundary before parsing, so long messages are silently truncated.
- parse_line finds the message by searching for `<target>:` in the text, so a target string that appears earlier in the line can yield a wrong message start.
- Level colour applies only to text output, and only when NO_COLOR is unset; JSON and CSV are never coloured.
- Search --level is a minimum (that level or more serious). count sorts largest first, with ties in name order.
- The CSV format writes a header in begin(), and count output adds its own `key,count` header; --quiet suppresses all of it, including levels output.
