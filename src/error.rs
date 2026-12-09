//! What can go wrong, and the exit code for each.

use std::fmt;
use std::io;

/// An error that ends the program, with its own exit code.
#[derive(Debug)]
pub enum LogqError {
    /// Reading the log file failed (exit code 2).
    Io { path: String, source: io::Error },
    /// The search pattern is empty (exit code 3).
    EmptyPattern,
    /// The file has no log records at all (exit code 4).
    NoRecords { path: String },
    /// A setting from the environment is not valid (exit code 5).
    Setting { name: &'static str, reason: String },
    /// `--since` is not a timestamp (exit code 6).
    BadTimestamp { value: String },
}

impl LogqError {
    /// The process exit code: 2 for I/O, 3 for a bad pattern, 4 for no records, 5 for a bad
    /// setting, 6 for a bad `--since`. A search that finds nothing is not an error (exit code 1, see `main`).
    pub fn exit_code(&self) -> i32 {
        match self {
            LogqError::Io { .. } => 2,
            LogqError::EmptyPattern => 3,
            LogqError::NoRecords { .. } => 4,
            LogqError::Setting { .. } => 5,
            LogqError::BadTimestamp { .. } => 6,
        }
    }
}

impl fmt::Display for LogqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogqError::Io { path, source } => write!(f, "cannot read {path}: {source}"),
            LogqError::EmptyPattern => f.write_str("the search pattern is empty"),
            LogqError::NoRecords { path } => write!(f, "{path} has no log records"),
            LogqError::Setting { name, reason } => write!(f, "{name}: {reason}"),
            LogqError::BadTimestamp { value } => write!(f, "not a timestamp: {value:?}"),
        }
    }
}

impl std::error::Error for LogqError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LogqError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
