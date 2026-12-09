//! logq: search, count and follow structured log files.
//!
//! A record is one line `<timestamp> <LEVEL> <target>: <message>`; other lines are skipped.

pub mod cli;
pub mod config;
pub mod error;
pub mod format;
pub mod query;
pub mod record;

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;

pub use cli::{Cli, Command};
pub use config::Settings;
pub use error::LogqError;
pub use format::{Formatter, OutputFormat};
pub use query::{GroupBy, Query};
pub use record::{Level, Record, parse_line};

/// Reads every record of a file (or standard input when `path` is `None`). Lines longer than
/// `max_line` bytes are cut; lines that are not records are skipped.
pub fn read_records(path: Option<&Path>, max_line: usize) -> Result<Vec<Record>, LogqError> {
    let name = path.map_or("standard input".to_string(), |p| p.display().to_string());
    let io_error = |source: io::Error| LogqError::Io {
        path: name.clone(),
        source,
    };
    let input: Box<dyn Read> = match path {
        Some(p) => Box::new(File::open(p).map_err(io_error)?),
        None => Box::new(io::stdin()),
    };
    let mut records = Vec::new();
    for (n, line) in BufReader::new(input).lines().enumerate() {
        let mut line = line.map_err(io_error)?;
        if line.len() > max_line {
            let mut cut = max_line;
            while !line.is_char_boundary(cut) {
                cut -= 1;
            }
            line.truncate(cut);
        }
        if let Some(record) = parse_line(n + 1, &line) {
            records.push(record);
        }
    }
    if records.is_empty() {
        return Err(LogqError::NoRecords { path: name });
    }
    Ok(records)
}

/// Runs a parsed command line and returns the exit code: 0 when done, 1 when a search found
/// nothing.
pub fn run(cli: &Cli, settings: &Settings, out: &mut dyn Write) -> Result<i32, LogqError> {
    if let Command::Levels = cli.command {
        if !cli.quiet {
            for level in Level::ALL {
                writeln!(out, "{level}").map_err(stdout_error)?;
            }
        }
        return Ok(0);
    }
    let records = read_records(cli.file.as_deref(), settings.max_line)?;
    let formatter = cli.format.formatter(settings.color);
    let mut sink: Box<dyn Write> = if cli.quiet {
        Box::new(io::sink())
    } else {
        Box::new(&mut *out)
    };
    let sink = sink.as_mut();
    match &cli.command {
        Command::Search {
            pattern,
            level,
            target,
            since,
            ignore_case,
            limit,
        } => {
            let query = Query {
                pattern: pattern.clone(),
                min_level: *level,
                target: target.clone(),
                ignore_case: *ignore_case,
                since: since.clone(),
            };
            query.validate()?;
            let found: Vec<&Record> = records
                .iter()
                .filter(|r| query.matches(r))
                .take(*limit)
                .collect();
            formatter.begin(sink).map_err(stdout_error)?;
            for r in &found {
                formatter.record(sink, r).map_err(stdout_error)?;
            }
            formatter.end(sink).map_err(stdout_error)?;
            Ok(if found.is_empty() { 1 } else { 0 })
        }
        Command::Count { by } => {
            formatter
                .counts(sink, &query::count(&records, *by))
                .map_err(stdout_error)?;
            Ok(0)
        }
        Command::Head { lines } => {
            formatter.begin(sink).map_err(stdout_error)?;
            for r in query::head(&records, *lines) {
                formatter.record(sink, r).map_err(stdout_error)?;
            }
            formatter.end(sink).map_err(stdout_error)?;
            Ok(0)
        }
        Command::Tail { lines } => {
            formatter.begin(sink).map_err(stdout_error)?;
            for r in query::tail(&records, *lines) {
                formatter.record(sink, r).map_err(stdout_error)?;
            }
            formatter.end(sink).map_err(stdout_error)?;
            Ok(0)
        }
        Command::Levels => unreachable!("handled above"),
    }
}

fn stdout_error(source: io::Error) -> LogqError {
    LogqError::Io {
        path: "standard output".to_string(),
        source,
    }
}
