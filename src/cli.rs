//! The command line.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::format::OutputFormat;
use crate::query::GroupBy;
use crate::record::Level;

/// Search, count and follow structured log files.
#[derive(Debug, Parser)]
#[command(name = "logq", version, about)]
pub struct Cli {
    /// Log file to read; standard input when left out.
    #[arg(short = 'f', long, env = "LOGQ_FILE", global = true)]
    pub file: Option<PathBuf>,

    /// Output format.
    #[arg(long, value_enum, env = "LOGQ_FORMAT", default_value_t = OutputFormat::Text, global = true)]
    pub format: OutputFormat,

    /// Print nothing; only the exit code tells the result.
    #[arg(short, long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the records whose message contains a text.
    Search {
        /// Text to find in the message.
        pattern: String,
        /// Only records at this level or more serious.
        #[arg(short, long, value_enum)]
        level: Option<Level>,
        /// Only records from this target (the part before the colon).
        #[arg(short, long)]
        target: Option<String>,
        /// Only records at or after this timestamp (RFC 3339, as the log writes it).
        #[arg(short, long)]
        since: Option<String>,
        /// Match the text in any case.
        #[arg(short, long)]
        ignore_case: bool,
        /// Print at most this many records.
        #[arg(short = 'n', long, default_value_t = 100)]
        limit: usize,
    },
    /// Count records per level, target or hour.
    Count {
        /// What to group by.
        #[arg(long, value_enum, default_value_t = GroupBy::Level)]
        by: GroupBy,
    },
    /// Print the first records of the file.
    Head {
        /// How many records.
        #[arg(short = 'n', long, default_value_t = 10)]
        lines: usize,
    },
    /// Print the last records of the file.
    Tail {
        /// How many records.
        #[arg(short = 'n', long, default_value_t = 10)]
        lines: usize,
    },
    /// List the levels logq knows, least serious first.
    Levels,
}
