//! The binary run as a user would.

use std::process::{Command, Output};

const LOG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/app.log");

fn logq(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logq"))
        .args(args)
        .env_remove("LOGQ_FILE")
        .env_remove("LOGQ_FORMAT")
        .env_remove("LOGQ_MAX_LINE")
        .env("NO_COLOR", "1")
        .output()
        .expect("logq runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn search_by_level() {
    let o = logq(&["-f", LOG, "search", "GET", "--level", "warn"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        stdout(&o),
        "2026-11-30T09:15:11Z WARN  http: GET /books/99 404 3ms\n"
    );
}

#[test]
fn search_since_a_timestamp_as_logfmt() {
    let o = logq(&[
        "-f",
        LOG,
        "--format",
        "logfmt",
        "search",
        "GET",
        "--since",
        "2026-11-30T09:15:11Z",
    ]);
    assert_eq!(
        stdout(&o),
        "line=4 ts=2026-11-30T09:15:11Z level=warn target=http msg=\"GET /books/99 404 3ms\"\n"
    );
    let bad = logq(&["-f", LOG, "search", "GET", "-s", "yesterday"]);
    assert_eq!(bad.status.code(), Some(6));
}

#[test]
fn search_that_finds_nothing_exits_1() {
    let o = logq(&["-f", LOG, "search", "nothing like this"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).is_empty());
}

#[test]
fn quiet_prints_nothing() {
    let o = logq(&["-f", LOG, "-q", "search", "db"]);
    assert_eq!(o.status.code(), Some(1)); // "db" is a target, not in a message
    let o = logq(&["-f", LOG, "--quiet", "search", "pool"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).is_empty());
}

#[test]
fn count_by_target_as_json() {
    let o = logq(&["-f", LOG, "--format", "json", "count", "--by", "target"]);
    let first = stdout(&o).lines().next().unwrap().to_string();
    assert_eq!(first, r#"{"count":3,"key":"db"}"#);
}

#[test]
fn tail_as_csv() {
    let o = logq(&["-f", LOG, "--format", "csv", "tail", "-n", "1"]);
    assert_eq!(
        stdout(&o),
        "line,timestamp,level,target,message\n10,2026-11-30T11:05:00Z,INFO,server,shutting down\n"
    );
}

#[test]
fn head_as_csv() {
    let o = logq(&["-f", LOG, "--format", "csv", "head", "-n", "1"]);
    assert_eq!(
        stdout(&o),
        "line,timestamp,level,target,message\n1,2026-11-30T09:00:01Z,INFO,server,listening on 0.0.0.0:8080\n"
    );
    // More than the file has: every record, the same as the whole tail.
    let all = logq(&["-f", LOG, "--format", "csv", "head", "-n", "500"]);
    let every = logq(&["-f", LOG, "--format", "csv", "tail", "-n", "500"]);
    assert_eq!(stdout(&all), stdout(&every));
}

#[test]
fn levels_least_serious_first() {
    assert_eq!(
        stdout(&logq(&["levels"])),
        "TRACE\nDEBUG\nINFO\nWARN\nERROR\n"
    );
}

#[test]
fn errors_have_their_own_exit_codes() {
    let missing = logq(&["-f", "/no/such/file.log", "tail"]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing.stderr).starts_with("logq: cannot read /no/such/file.log")
    );
    assert_eq!(logq(&["-f", LOG, "search", " "]).status.code(), Some(3));
    let empty = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    assert_eq!(logq(&["-f", empty, "tail"]).status.code(), Some(4));
    let bad = Command::new(env!("CARGO_BIN_EXE_logq"))
        .args(["-f", LOG, "tail"])
        .env("LOGQ_MAX_LINE", "none")
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(5));
}
