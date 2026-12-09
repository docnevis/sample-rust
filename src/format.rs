//! Output formats: one trait, one type per format.

use std::io::{self, Write};

use clap::ValueEnum;

use crate::record::{Level, Record};

/// Writes records and counts in one output format.
pub trait Formatter {
    /// The format's name, as `--format` takes it.
    fn name(&self) -> &'static str;

    /// Writes one record.
    fn record(&self, out: &mut dyn Write, record: &Record) -> io::Result<()>;

    /// Writes counts per group (a level, a target or an hour), largest first.
    fn counts(&self, out: &mut dyn Write, counts: &[(String, usize)]) -> io::Result<()>;

    /// Written once before the first record; nothing by default.
    fn begin(&self, _out: &mut dyn Write) -> io::Result<()> {
        Ok(())
    }

    /// Written once after the last record; nothing by default.
    fn end(&self, _out: &mut dyn Write) -> io::Result<()> {
        Ok(())
    }
}

/// The formats `--format` accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// The record as in the file, the level coloured on a terminal.
    #[default]
    Text,
    /// One JSON object per line (JSON Lines).
    Json,
    /// Comma-separated values with a header row.
    Csv,
    /// `key=value` pairs, one record per line (logfmt).
    Logfmt,
}

impl OutputFormat {
    /// The formatter for this format; `color` only affects text.
    pub fn formatter(self, color: bool) -> Box<dyn Formatter> {
        match self {
            OutputFormat::Text => Box::new(TextFormatter { color }),
            OutputFormat::Json => Box::new(JsonFormatter),
            OutputFormat::Csv => Box::new(CsvFormatter),
            OutputFormat::Logfmt => Box::new(LogfmtFormatter),
        }
    }
}

/// Plain text, close to the log file itself.
pub struct TextFormatter {
    /// Colour the level (ANSI escapes).
    pub color: bool,
}

fn paint(level: Level) -> &'static str {
    match level {
        Level::Trace | Level::Debug => "\x1b[2m",
        Level::Info => "\x1b[32m",
        Level::Warn => "\x1b[33m",
        Level::Error => "\x1b[31m",
    }
}

impl Formatter for TextFormatter {
    fn name(&self) -> &'static str {
        "text"
    }

    fn record(&self, out: &mut dyn Write, r: &Record) -> io::Result<()> {
        if self.color {
            let level = format!("{}{:<5}\x1b[0m", paint(r.level), r.level.as_str());
            writeln!(out, "{} {level} {}: {}", r.timestamp, r.target, r.message)
        } else {
            writeln!(
                out,
                "{} {:<5} {}: {}",
                r.timestamp,
                r.level.as_str(),
                r.target,
                r.message
            )
        }
    }

    fn counts(&self, out: &mut dyn Write, counts: &[(String, usize)]) -> io::Result<()> {
        let width = counts.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
        for (key, n) in counts {
            writeln!(out, "{key:<width$}  {n}")?;
        }
        Ok(())
    }
}

/// JSON Lines: `{"line":3,"timestamp":"...","level":"info","target":"http","message":"..."}`.
pub struct JsonFormatter;

impl Formatter for JsonFormatter {
    fn name(&self) -> &'static str {
        "json"
    }

    fn record(&self, out: &mut dyn Write, r: &Record) -> io::Result<()> {
        serde_json::to_writer(&mut *out, r)?;
        writeln!(out)
    }

    fn counts(&self, out: &mut dyn Write, counts: &[(String, usize)]) -> io::Result<()> {
        for (key, n) in counts {
            writeln!(out, "{}", serde_json::json!({ "key": key, "count": n }))?;
        }
        Ok(())
    }
}

/// CSV with the header `line,timestamp,level,target,message`; fields are quoted when needed.
pub struct CsvFormatter;

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

impl Formatter for CsvFormatter {
    fn name(&self) -> &'static str {
        "csv"
    }

    fn begin(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "line,timestamp,level,target,message")
    }

    fn record(&self, out: &mut dyn Write, r: &Record) -> io::Result<()> {
        writeln!(
            out,
            "{},{},{},{},{}",
            r.line,
            r.timestamp,
            r.level,
            csv_field(&r.target),
            csv_field(&r.message)
        )
    }

    fn counts(&self, out: &mut dyn Write, counts: &[(String, usize)]) -> io::Result<()> {
        writeln!(out, "key,count")?;
        for (key, n) in counts {
            writeln!(out, "{},{n}", csv_field(key))?;
        }
        Ok(())
    }
}

/// logfmt: `line=5 ts=... level=error target=db msg="connection reset"`; the message is
/// always quoted, with `"` and `\` escaped.
pub struct LogfmtFormatter;

fn logfmt_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Formatter for LogfmtFormatter {
    fn name(&self) -> &'static str {
        "logfmt"
    }

    fn record(&self, out: &mut dyn Write, r: &Record) -> io::Result<()> {
        writeln!(
            out,
            "line={} ts={} level={} target={} msg={}",
            r.line,
            r.timestamp,
            r.level.as_str().to_ascii_lowercase(),
            r.target,
            logfmt_quote(&r.message)
        )
    }

    fn counts(&self, out: &mut dyn Write, counts: &[(String, usize)]) -> io::Result<()> {
        for (key, n) in counts {
            writeln!(out, "key={} count={n}", logfmt_quote(key))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::parse_line;

    fn sample() -> Record {
        parse_line(
            5,
            "2026-11-30T10:02:45Z ERROR db: connection reset, \"peer\"",
        )
        .unwrap()
    }

    fn render(f: &dyn Formatter) -> String {
        let mut out = Vec::new();
        f.begin(&mut out).unwrap();
        f.record(&mut out, &sample()).unwrap();
        f.end(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn text_without_colour() {
        let text = render(&TextFormatter { color: false });
        assert_eq!(
            text,
            "2026-11-30T10:02:45Z ERROR db: connection reset, \"peer\"\n"
        );
    }

    #[test]
    fn json_lines() {
        let text = render(&JsonFormatter);
        assert!(text.starts_with("{\"line\":5,"));
        assert!(text.contains("\"level\":\"error\""));
    }

    #[test]
    fn csv_quotes_fields_with_commas_and_quotes() {
        let text = render(&CsvFormatter);
        assert_eq!(
            text,
            "line,timestamp,level,target,message\n5,2026-11-30T10:02:45Z,ERROR,db,\"connection reset, \"\"peer\"\"\"\n"
        );
    }

    #[test]
    fn logfmt_quotes_the_message() {
        let text = render(&LogfmtFormatter);
        assert_eq!(
            text,
            "line=5 ts=2026-11-30T10:02:45Z level=error target=db msg=\"connection reset, \\\"peer\\\"\"\n"
        );
    }

    #[test]
    fn every_format_has_a_formatter() {
        for format in OutputFormat::value_variants() {
            let name = format.formatter(false).name();
            assert_eq!(format.to_possible_value().unwrap().get_name(), name);
        }
    }
}
