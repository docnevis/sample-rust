# logq command-line reference

Every logq subcommand, flag and count grouping, with the log line format, output formats and exit codes.

## Overview

logq is invoked as:

```
logq [global flags] <command> [command flags]
```

There are five commands: `search`, `count`, `head`, `tail` and `levels`. Three flags are global, so they can go before or after the command name:

- `-f`/`--file`: the log file to read. You can also set it with `LOGQ_FILE`.
- `--format`: the output format. You can also set it with `LOGQ_FORMAT`.
- `-q`/`--quiet`: print nothing.

If no file is given, logq reads standard input. `levels` never reads any input. It only prints the known level names.

logq reads input one line at a time. A line is a record when it has this shape:

```
<timestamp> <LEVEL> <target>: <message>
```

For example:

```
2026-11-30T09:15:10Z INFO http: GET /books 200 12ms
```

The timestamp must be at least 13 characters long and start with a digit. The level must be a known level. The target is the word just before the colon. The message is the rest of the line, with surrounding spaces trimmed. logq skips other lines, such as blank lines or lines with an unknown level. Each record keeps its line number in the input, counted from 1, and skipped lines are included in the count.

logq cuts lines longer than the maximum line length (in bytes) before parsing them. It never cuts in the middle of a UTF-8 character. The limit comes from the program's settings and can be set with `LOGQ_MAX_LINE`.

## Commands

<!-- docnevis:begin id=cli-reference-cli-command -->
| Command | Description | Arguments |
| --- | --- | --- |
| `count` | Count records per level, target or hour. | none |
| `head` | Print the first records of the file. | none |
| `levels` | List the levels logq knows, least serious first. | none |
| `search` | Print the records whose message contains a text. | pattern: String, the text to find in the message (positional). |
| `tail` | Print the last records of the file. | none |
<!-- docnevis:end -->

## Flags

<!-- docnevis:begin id=cli-reference-cli-flag -->
| Flag | Short | Command | Default | Environment | Description |
| --- | --- | --- | --- | --- | --- |
| `by` | none | count | level | none | What to group by. |
| `file` | -f | global | none | LOGQ_FILE | Log file to read; standard input when left out. |
| `format` | none | global | text | LOGQ_FORMAT | Output format. |
| `ignore-case` | -i | search | false | none | Match the text in any case. |
| `level` | -l | search | none | none | Only records at this level or more serious. |
| `limit` | -n | search | 100 | none | Print at most this many records. |
| `lines` | -n | head, tail | 10 | none | How many records. |
| `quiet` | -q | global | false | none | Print nothing; only the exit code tells the result. |
| `since` | -s | search | none | none | Only records at or after this timestamp (RFC 3339, as the log writes it). |
| `target` | -t | search | none | none | Only records from this target (the part before the colon). |
<!-- docnevis:end -->

## Count groupings

<!-- docnevis:begin id=cli-reference-count-grouping -->
| Value | Description | Default |
| --- | --- | --- |
| `hour` | One count per hour of the timestamp. | false |
| `level` | One count per level. | true |
| `target` | One count per target (`http`, `db`, ...). | false |
<!-- docnevis:end -->

## Levels and matching

From least to most serious, the levels are `TRACE`, `DEBUG`, `INFO`, `WARN` and `ERROR`. `logq levels` prints them in that order. Levels in log lines can be written in any case, and `WARNING` counts as `WARN`.

`search` keeps the records whose message contains the pattern. You can narrow the search with these flags:

- `-l`/`--level`: a minimum level. For example, `--level warn` keeps `WARN` and `ERROR` records.
- `-t`/`--target`: keep only records whose target (the part before the colon) is exactly the given name.
- `-s`/`--since`: keep only records at or after this timestamp (RFC 3339, as the log writes it).
- `-i`/`--ignore-case`: match the pattern in any case. Without it, matching is case-sensitive. The flag only affects the pattern, not `--target`.
- `-n`/`--limit`: print at most this many matching records, in file order (default 100).

The pattern is matched only against the message. Searching for `db` does not find records just because their target is `db`. logq refuses an empty pattern or one made only of spaces (exit code 3).

```
logq -f app.log search GET --level warn
logq -f app.log search timeout -t db -i
```

`count` groups all records by level (the default), by target or by hour (`--by level|target|hour`). An hour key is the first 13 characters of the timestamp, such as `2026-11-30T09`. Groups are listed largest first, and groups with the same count are listed in name order.

`tail` prints the last `-n`/`--lines` records (default 10), oldest first. If the input has fewer records, it prints them all.

## Output formats

`--format` (or `LOGQ_FORMAT`) chooses the output format: `text` (the default), `json`, `csv` or `logfmt`. The format applies to the records printed by `search`, `head` and `tail`, and to the groups printed by `count`.

**text** writes records much as they appear in the log file. The level is padded to five characters:

```
2026-11-30T09:15:11Z WARN http: GET /books/99 404 3ms
```

On a terminal, the level is coloured: dim for `TRACE` and `DEBUG`, green for `INFO`, yellow for `WARN` and red for `ERROR`. The test suite sets `NO_COLOR` and gets plain output. For `count`, each line holds a key padded to the width of the longest key, two spaces, then the count:

```
db 3
http 1
```

**json** writes JSON Lines, one object per line. A record has the fields `line`, `timestamp`, `level` (in lower case), `target` and `message`. A count has the fields `key` and `count`:

```
{"line":3,"timestamp":"2026-11-30T09:15:11Z","level":"warn","target":"http","message":"GET /books/99 404 3ms"}
{"count":3,"key":"db"}
```

**csv** starts with a header row: `line,timestamp,level,target,message` for records and `key,count` for counts. The level is written in upper case. A field that contains a comma, a double quote or a newline is put in double quotes, and any quotes inside it are doubled:

```
line,timestamp,level,target,message
5,2026-11-30T10:02:45Z,ERROR,db,"connection reset, ""peer"""
```

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | The command succeeded. For `search`, at least one record matched. |
| 1 | `search` found no matching records. This is not an error, and nothing is printed to standard error. |
| 2 | Reading failed, for example because the file is missing, or writing to standard output failed. |
| 3 | The search pattern is empty. |
| 4 | The input has no log records at all. |
| 5 | A setting from the environment is invalid, such as a non-numeric `LOGQ_MAX_LINE`. |

`count`, `head`, `tail` and `levels` exit with 0 when they succeed. Exit code 4 applies to every command that reads input, including `search`. An empty input is therefore an error (4), which is different from a search with no matches (1).

For errors (codes 2 to 5), logq prints one line to standard error starting with `logq: `, for example:

```
logq: cannot read /no/such/file.log: No such file or directory (os error 2)
```

`-q`/`--quiet` stops all normal output, but the exit code stays the same. This lets scripts use logq as a test:

```
if logq -f app.log -q search "connection reset" --level error; then
 echo "database errors found"
fi
```
