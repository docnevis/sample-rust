//! One line of a log file, parsed.

use std::fmt;
use std::str::FromStr;

use clap::ValueEnum;
use serde::Serialize;

/// How serious a record is, from least to most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Step-by-step detail, usually off.
    Trace,
    /// Detail for developers.
    Debug,
    /// Normal events.
    Info,
    /// Something unexpected that the program handled.
    Warn,
    /// A failure.
    Error,
}

impl Level {
    /// Every level, from least to most serious.
    pub const ALL: [Level; 5] = [
        Level::Trace,
        Level::Debug,
        Level::Info,
        Level::Warn,
        Level::Error,
    ];

    /// The level's name as log files write it (upper case).
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Trace => "TRACE",
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Level {
    type Err = String;

    /// Accepts any case, and `WARNING` for `WARN`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "TRACE" => Ok(Level::Trace),
            "DEBUG" => Ok(Level::Debug),
            "INFO" => Ok(Level::Info),
            "WARN" | "WARNING" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            other => Err(format!("unknown level {other:?}")),
        }
    }
}

/// A parsed log line: `<timestamp> <LEVEL> <target>: <message>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Record {
    /// Line number in the file, from 1.
    pub line: usize,
    /// The timestamp as written (RFC 3339, UTC).
    pub timestamp: String,
    pub level: Level,
    /// The part of the program that wrote the record, such as `http` or `db`.
    pub target: String,
    pub message: String,
}

impl Record {
    /// The hour the record was written, `YYYY-MM-DDTHH`, for grouping.
    pub fn hour(&self) -> &str {
        self.timestamp.get(..13).unwrap_or(&self.timestamp)
    }
}

/// Parses one line; `None` when it is not a log record (blank, or another shape).
pub fn parse_line(line: usize, text: &str) -> Option<Record> {
    let mut parts = text.split_whitespace();
    let timestamp = parts.next()?;
    if timestamp.len() < 13 || !timestamp.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    let level: Level = parts.next()?.parse().ok()?;
    let target = parts.next()?.strip_suffix(':')?;
    // The message is the rest of the line after the target, as written.
    let start = text.find(&format!("{target}:"))? + target.len() + 1;
    Some(Record {
        line,
        timestamp: timestamp.to_string(),
        level,
        target: target.to_string(),
        message: text[start..].trim().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_record() {
        let r = parse_line(3, "2026-11-30T09:15:10Z INFO  http: GET /books 200 12ms").unwrap();
        assert_eq!(r.level, Level::Info);
        assert_eq!(r.target, "http");
        assert_eq!(r.message, "GET /books 200 12ms");
        assert_eq!(r.hour(), "2026-11-30T09");
    }

    #[test]
    fn other_lines_are_not_records() {
        assert!(parse_line(1, "").is_none());
        assert!(parse_line(1, "this line is not a log record").is_none());
        assert!(parse_line(1, "2026-11-30T09:00:00Z LOUD x: y").is_none());
    }

    #[test]
    fn levels_parse_in_any_case() {
        assert_eq!("warning".parse::<Level>(), Ok(Level::Warn));
        assert_eq!("Error".parse::<Level>(), Ok(Level::Error));
        assert!("fatal".parse::<Level>().is_err());
    }
}
