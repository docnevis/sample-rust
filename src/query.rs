//! Searching and counting records.

use std::collections::HashMap;

use clap::ValueEnum;

use crate::error::LogqError;
use crate::record::{Level, Record};

/// What a search keeps.
#[derive(Clone, Debug, Default)]
pub struct Query {
    /// Text the message must contain.
    pub pattern: String,
    /// Keep only records at this level or above.
    pub min_level: Option<Level>,
    /// Keep only records from this target.
    pub target: Option<String>,
    /// Match the pattern in any case.
    pub ignore_case: bool,
    /// Keep only records at or after this timestamp.
    pub since: Option<String>,
}

impl Query {
    /// Checks the query: the pattern must not be empty.
    pub fn validate(&self) -> Result<(), LogqError> {
        if self.pattern.trim().is_empty() {
            return Err(LogqError::EmptyPattern);
        }
        if let Some(since) = &self.since {
            if since.len() < 13 || !since.as_bytes()[0].is_ascii_digit() {
                return Err(LogqError::BadTimestamp {
                    value: since.clone(),
                });
            }
        }
        Ok(())
    }

    /// Whether a record matches every part of the query.
    pub fn matches(&self, r: &Record) -> bool {
        if self.min_level.is_some_and(|min| r.level < min) {
            return false;
        }
        if self.target.as_deref().is_some_and(|t| t != r.target) {
            return false;
        }
        // RFC 3339 timestamps in UTC sort as text.
        if self
            .since
            .as_deref()
            .is_some_and(|s| r.timestamp.as_str() < s)
        {
            return false;
        }
        if self.ignore_case {
            r.message
                .to_lowercase()
                .contains(&self.pattern.to_lowercase())
        } else {
            r.message.contains(&self.pattern)
        }
    }
}

/// What `count` groups records by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GroupBy {
    /// One count per level.
    #[default]
    Level,
    /// One count per target (`http`, `db`, ...).
    Target,
    /// One count per hour of the timestamp.
    Hour,
}

/// Counts records per group, largest first; ties in name order.
pub fn count(records: &[Record], by: GroupBy) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for r in records {
        let key = match by {
            GroupBy::Level => r.level.to_string(),
            GroupBy::Target => r.target.clone(),
            GroupBy::Hour => r.hour().to_string(),
        };
        *counts.entry(key).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

/// The last `n` records, oldest first.
/// The first `n` records (all of them when there are fewer).
pub fn head(records: &[Record], n: usize) -> &[Record] {
    &records[..n.min(records.len())]
}

pub fn tail(records: &[Record], n: usize) -> &[Record] {
    &records[records.len().saturating_sub(n)..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::parse_line;

    fn records() -> Vec<Record> {
        [
            "2026-11-30T09:00:01Z INFO  server: listening",
            "2026-11-30T09:15:11Z WARN  http: GET /books/99 404",
            "2026-11-30T10:02:45Z ERROR db: connection reset",
            "2026-11-30T10:02:46Z INFO  db: reconnected",
        ]
        .iter()
        .enumerate()
        .filter_map(|(i, l)| parse_line(i + 1, l))
        .collect()
    }

    #[test]
    fn level_is_a_minimum() {
        let q = Query {
            pattern: "e".into(),
            min_level: Some(Level::Warn),
            ..Query::default()
        };
        let found: Vec<_> = records()
            .into_iter()
            .filter(|r| q.matches(r))
            .map(|r| r.line)
            .collect();
        assert_eq!(found, vec![3]);
    }

    #[test]
    fn ignore_case() {
        let q = Query {
            pattern: "GET".into(),
            ignore_case: true,
            ..Query::default()
        };
        assert!(records().iter().any(|r| q.matches(r)));
        let q = Query {
            pattern: "get".into(),
            ..Query::default()
        };
        assert!(!records().iter().any(|r| q.matches(r)));
    }

    #[test]
    fn since_keeps_later_records() {
        let q = Query {
            pattern: "e".into(),
            since: Some("2026-11-30T10:00:00Z".into()),
            ..Query::default()
        };
        let found: Vec<_> = records()
            .into_iter()
            .filter(|r| q.matches(r))
            .map(|r| r.line)
            .collect();
        assert_eq!(found, vec![3, 4]);
        let bad = Query {
            pattern: "e".into(),
            since: Some("yesterday".into()),
            ..Query::default()
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn empty_pattern_is_refused() {
        assert!(
            Query {
                pattern: " ".into(),
                ..Query::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn counts_largest_first() {
        assert_eq!(
            count(&records(), GroupBy::Target),
            vec![("db".into(), 2), ("http".into(), 1), ("server".into(), 1)]
        );
        assert_eq!(
            count(&records(), GroupBy::Hour)[0],
            ("2026-11-30T09".into(), 2)
        );
    }

    #[test]
    fn tail_keeps_the_last() {
        let r = records();
        assert_eq!(
            tail(&r, 2).iter().map(|r| r.line).collect::<Vec<_>>(),
            vec![3, 4]
        );
        assert_eq!(tail(&r, 10).len(), 4);
    }
}
