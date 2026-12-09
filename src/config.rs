//! Settings read from the environment.

use crate::error::LogqError;

/// Longest line read, in bytes; longer lines are cut (`LOGQ_MAX_LINE`).
pub const DEFAULT_MAX_LINE: usize = 8192;

/// Settings that are not command-line flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Longest line read; longer lines are cut to this many bytes.
    pub max_line: usize,
    /// Colour the level in text output; off when `NO_COLOR` is set.
    pub color: bool,
}

impl Settings {
    /// Reads `LOGQ_MAX_LINE` (a positive number, default 8192) and `NO_COLOR` (any value turns
    /// colour off). `LOGQ_FILE` and `LOGQ_FORMAT` are read by the flags they set.
    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Settings, LogqError> {
        let max_line = match get("LOGQ_MAX_LINE") {
            None => DEFAULT_MAX_LINE,
            Some(raw) => match raw.trim().parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => {
                    return Err(LogqError::Setting {
                        name: "LOGQ_MAX_LINE",
                        reason: format!("must be a positive number, got {raw:?}"),
                    });
                }
            },
        };
        Ok(Settings {
            max_line,
            color: get("NO_COLOR").is_none(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let s = Settings::from_env(|_| None).unwrap();
        assert_eq!(
            s,
            Settings {
                max_line: DEFAULT_MAX_LINE,
                color: true
            }
        );
    }

    #[test]
    fn bad_max_line_names_the_variable() {
        let err = Settings::from_env(|k| (k == "LOGQ_MAX_LINE").then(|| "0".to_string()));
        assert!(err.unwrap_err().to_string().starts_with("LOGQ_MAX_LINE"));
    }

    #[test]
    fn no_color_turns_colour_off() {
        let s = Settings::from_env(|k| (k == "NO_COLOR").then(String::new)).unwrap();
        assert!(!s.color);
    }
}
