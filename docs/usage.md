# Using logq

How to search, count and tail structured log files with logq: the log line format, commands and flags, output formats, log levels and exit codes.

## Overview

logq searches, counts and follows structured log files from the command line. Each record is one line in this form:

```
<timestamp> <LEVEL> <target>: <message>
```

For example:

```
2026-11-30T09:15:10Z INFO http: GET /books 200 12ms
```

The timestamp is written in RFC 3339, in UTC. The level can be in any case, and `WARNING` is read as `WARN`. The target is the part of the program that wrote the record, such as `http` or `db`. The message is the rest of the line.

logq skips lines that don't have this shape, such as blank lines or plain text. Lines longer than the maximum line length are cut before they are parsed. The `LOGQ_MAX_LINE` environment variable sets this length.

logq reads the file given with `-f`/`--file`, or the `LOGQ_FILE` environment variable. If neither is set, it reads standard input. If the input has no log records at all, logq stops with an error.

To build logq, run `cargo build --release`. The binary is `target/release/logq`.

## Commands

logq has four subcommands. These global flags can go before or after the subcommand:

- `-f`/`--file`: the log file to read.
- `--format`: the output format, `text` (the default), `json`, `csv` or `logfmt`. You can also set it with `LOGQ_FORMAT`.
- `-q`/`--quiet`: print nothing. Only the exit code shows the result.

**search** prints the records whose message contains the given text. Its options are:

- `-l`/`--level`: a minimum level. Records at that level or a more serious one are kept.
- `-t`/`--target`: keep only records from that target.
- `-s`/`--since`: keep only records at or after this timestamp (RFC 3339, as the log writes it).
- `-i`/`--ignore-case`: match the text in any case.
- `-n`/`--limit`: print at most this many records. The default is 100.

The text is matched against the message only, not the target. An empty pattern is an error.

```bash
logq -f app.log search GET --level warn
```

**count** counts records per group, largest group first. Groups with the same count are sorted by name. Use `--by` to choose the group: `level` (the default), `target` or `hour`. `hour` groups records by the `YYYY-MM-DDTHH` part of the timestamp.

```bash
logq -f app.log --format json count --by target
```

**tail** prints the last records of the file, oldest first. Use `-n` to set how many; the default is 10.

```bash
logq -f app.log --format csv tail -n 1
```

**levels** lists the levels logq knows, from least to most serious: `TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`.

The output formats work like this:

- `text` prints each record as it appears in the file. On a terminal, the level is coloured.
- `json` writes one JSON object per line. Counts are written as `{"count":3,"key":"db"}`.
- `csv` starts with the header `line,timestamp,level,target,message`, or `key,count` for counts. Fields are quoted when needed.
- `logfmt` writes `key=value` pairs, one record per line.

## Output formats

<!-- docnevis:begin id=usage-output-format -->
| Format | Description | Default |
| --- | --- | --- |
| `csv` | Comma-separated values with a header row. | none |
| `json` | One JSON object per line (JSON Lines). | none |
| `logfmt` | `key=value` pairs, one record per line (logfmt). | false |
| `text` | The record as in the file, the level coloured on a terminal. | true |
<!-- docnevis:end -->

## Log levels

<!-- docnevis:begin id=usage-log-level -->
| Level | Order | Also accepted |
| --- | --- | --- |
| `debug` | 2 | none |
| `error` | 5 | none |
| `info` | 3 | none |
| `trace` | 1 | none |
| `warn` | 4 | WARNING |
<!-- docnevis:end -->

## Exit codes

logq exits with 0 when a command succeeds. It exits with 1 when `search` finds no matching records. This is not an error, and nothing is printed.

Other failures each have their own exit code (2 to 5, listed below). For these, logq writes a message starting with `logq:` to standard error. Examples are a file that can't be read, an empty search pattern, input with no records, or an invalid setting from the environment.

With `-q`/`--quiet`, logq prints nothing to standard output, so scripts can check the exit code alone:

```bash
logq -f app.log --quiet search pool && echo found
```

## Error exit codes

<!-- docnevis:begin id=usage-exit-code -->
| Error | Exit code | Meaning |
| --- | --- | --- |
| `BadTimestamp` | 6 | The program exits with code 6 when the --since value is not a timestamp. |
| `EmptyPattern` | 3 | The search pattern is empty, so the program exits with code 3. |
| `Io` | 2 | Reading the log file failed, so the program exits with code 2. |
| `NoRecords` | 4 | The file has no log records at all, so the program exits with code 4. |
| `Setting` | 5 | A setting from the environment is not valid, so the program exits with code 5. |
<!-- docnevis:end -->
