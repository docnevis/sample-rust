# Configuration

Environment variables that configure logq and how they relate to command-line flags.

## How settings are read

logq reads its settings from the environment in two ways.

**Flag defaults.** `LOGQ_FILE` and `LOGQ_FORMAT` are tied to command-line flags in `Cli`. `LOGQ_FILE` gives the value of `-f`/`--file`, and `LOGQ_FORMAT` gives the value of `--format`. If you pass the flag on the command line, the flag is used and the variable is ignored. If neither is set, logq reads standard input, and the format falls back to `OutputFormat::Text`. Both flags are global, so they apply to every subcommand.

```sh
export LOGQ_FILE=/var/log/app.log
logq count # reads /var/log/app.log
logq -f other.log count # the flag wins
```

**Settings.** `LOGQ_MAX_LINE` and `NO_COLOR` are not flags. At startup, `main` parses the command line and then calls `Settings::from_env`, which reads these two variables into `Settings`:

- `LOGQ_MAX_LINE` sets `max_line`, the longest line read in bytes. Longer lines are cut to this length. Surrounding whitespace is trimmed, and the value must be a positive whole number. If it isn't set, `DEFAULT_MAX_LINE` (8192) is used.
- `NO_COLOR` sets `color`. Setting it to any value, including an empty one, turns off level colouring in text output.

If `LOGQ_MAX_LINE` is invalid (for example `0` or not a number), logq doesn't run the command. Instead, `from_env` returns a `LogqError::Setting` error that names the variable and shows the value it got. `main` prints the error to standard error with a `logq:` prefix and exits with the error's exit code:

```text
logq: LOGQ_MAX_LINE: must be a positive number, got "0"
```

## Environment variables

<!-- docnevis:begin id=configuration-env-var -->
| Variable | Default | Effect |
| --- | --- | --- |
| `LOGQ_FILE` | Standard input | Sets the log file to read when the -f option is not given. |
| `LOGQ_FORMAT` | text | Sets the output format when the --format option is not given. |
| `LOGQ_MAX_LINE` | 8192 | Sets the longest line read, in bytes; longer lines are cut to this length. It must be a positive number. |
| `NO_COLOR` | none | When set to any value, turns off colouring of the level in text output. |
<!-- docnevis:end -->
