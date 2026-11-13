#![allow(clippy::indexing_slicing)]
use super::{Format, print};
use crate::checker::{CheckReport, FileReport, Gauge, ScopeGauge};
use std::path::PathBuf;

fn gauge(count: u64, limit: u64, baseline_limit: u64, breached: bool) -> Gauge {
    Gauge {
        count,
        limit,
        baseline_limit,
        breached,
    }
}

fn report(files: Vec<FileReport>) -> CheckReport {
    CheckReport { files }
}

fn rendered(report: &CheckReport, format: Format) -> String {
    let mut buf = Vec::new();
    print(&mut buf, report, format, None).expect("print");
    String::from_utf8(buf).expect("utf8")
}

fn text(report: &CheckReport) -> String {
    strip_ansi(&rendered(report, Format::Text))
}

fn json(report: &CheckReport) -> serde_json::Value {
    serde_json::from_str(&rendered(report, Format::Json)).expect("valid json")
}

fn make_file(path: &str, lang: &str, lines: u64, limit: u64) -> FileReport {
    make_baseline_file(path, lang, lines, limit, limit)
}

fn make_baseline_file(
    path: &str,
    lang: &str,
    lines: u64,
    limit: u64,
    baseline_limit: u64,
) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        language: lang.to_owned(),
        message: None,
        lines: Some(gauge(lines, limit, baseline_limit, true)),
        bytes: None,
        scopes: Vec::new(),
    }
}

fn make_ok_file(path: &str) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        language: "Rust".to_owned(),
        message: None,
        lines: Some(gauge(10, 500, 500, false)),
        bytes: None,
        scopes: Vec::new(),
    }
}

/// A file within its line limit that breaches its byte cap.
fn make_bytes_file(path: &str, bytes: u64, max_bytes: u64) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        language: "Markdown".to_owned(),
        message: None,
        lines: Some(gauge(128, 142, 142, false)),
        bytes: Some(gauge(bytes, max_bytes, max_bytes, true)),
        scopes: Vec::new(),
    }
}

fn scope(measure: &str, message: &str, count: u64, limit: u64) -> ScopeGauge {
    ScopeGauge {
        scope: measure.to_owned(),
        message: message.to_owned(),
        start: None,
        end: None,
        lines: Some(gauge(count, limit, limit, true)),
        bytes: None,
    }
}

fn quiet_scope() -> ScopeGauge {
    let mut quiet = scope("comment-lines", "too many comment lines", 3, 100);
    quiet.lines = Some(gauge(3, 100, 100, false));
    quiet
}

/// A file reported only by its `comment-lines` scope.
fn make_scope_file(path: &str, count: u64, limit: u64) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        language: "Rust".to_owned(),
        message: None,
        lines: None,
        bytes: None,
        scopes: vec![scope(
            "comment-lines",
            "too many comment lines",
            count,
            limit,
        )],
    }
}

/// Attaches a breaching `comment-lines` gauge to a file.
fn with_scope(mut file: FileReport, count: u64, limit: u64) -> FileReport {
    file.scopes.push(scope(
        "comment-lines",
        "too many comment lines",
        count,
        limit,
    ));
    file
}

/// Strip ANSI escape sequences so tests can check semantic content.
fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Skip until 'm' (end of SGR sequence)
            for inner in chars.by_ref() {
                if inner == 'm' {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn text_format_no_violations() {
    let output = text(&report(Vec::new()));
    assert!(output.contains("All files within size limits"));
}

#[test]
fn ok_gauges_stay_quiet() {
    let mut file = make_ok_file("src/small.rs");
    file.scopes.push(quiet_scope());
    let report = report(vec![file]);
    let output = text(&report);
    assert!(output.contains("All files within size limits"), "{output}");
    assert!(!output.contains("src/small.rs"), "{output}");
    assert!(!output.contains("comment-lines"), "{output}");
    assert_eq!(json(&report), serde_json::json!([]));
}

#[test]
fn text_format_with_violations() {
    let report = report(vec![
        make_file("src/big.rs", "Rust", 523, 500),
        make_file("README.md", "Markdown", 250, 200),
    ]);
    let raw = rendered(&report, Format::Text);
    assert!(raw.contains("\x1b["), "ANSI color codes stay on");
    let output = strip_ansi(&raw);
    assert!(output.contains("--- src/big.rs: 523 lines (limit: 500, +23 over)"));
    assert!(output.contains("--- README.md: 250 lines (limit: 200, +50 over)"));
    assert!(output.contains("2 file(s) reported"));
    assert!(output.contains("+73 lines over limit"));
}

#[test]
fn json_format_with_violations() {
    assert_eq!(json(&report(Vec::new())), serde_json::json!([]));
    let parsed = json(&report(vec![make_file("src/big.rs", "Rust", 523, 500)]));
    let arr = parsed.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["lines"], 523);
    assert_eq!(arr[0]["limit"], 500);
    assert_eq!(arr[0]["baseline-limit"], 500);
}

#[test]
fn paths_format_prints_each_reported_file_once() {
    assert_eq!(rendered(&report(Vec::new()), Format::Paths).trim(), "");
    let two = report(vec![
        make_file("src/query.rs", "Rust", 523, 500),
        make_file("src/cli/render.rs", "Rust", 250, 200),
    ]);
    assert_eq!(
        rendered(&two, Format::Paths),
        "src/query.rs\nsrc/cli/render.rs\n"
    );
    let scope_only = report(vec![make_scope_file("src/main.rs", 42, 30)]);
    assert_eq!(rendered(&scope_only, Format::Paths), "src/main.rs\n");
    let blocks = report(vec![block_file(
        "src/main.rs",
        vec![
            block_scope("comment-block", 1, 2, Some(gauge(2, 1, 1, true)), None),
            block_scope("comment-block", 4, 5, Some(gauge(2, 1, 1, true)), None),
        ],
    )]);
    assert_eq!(rendered(&blocks, Format::Paths), "src/main.rs\n");
}

#[test]
fn baseline_gauges_carry_their_threshold() {
    let report = report(vec![make_baseline_file(
        "src/near.rs",
        "Rust",
        480,
        500,
        450,
    )]);
    let output = text(&report);
    assert!(
        output.contains("~~~ src/near.rs: 480 lines (limit: 500, 96% of limit)"),
        "{output}"
    );
    assert_eq!(json(&report)[0]["baseline-limit"], 450);
}

#[test]
fn text_format_names_the_breached_byte_cap() {
    let report = report(vec![make_bytes_file("CONTRIBUTING.md", 31204, 14000)]);
    let output = text(&report);
    assert!(output.contains("--- CONTRIBUTING.md: 31204 bytes (max_bytes: 14000, +17204 over)"));
    assert!(
        !output.contains("128 lines"),
        "the unbreached line limit stays quiet"
    );
    assert!(output.contains("+17204 bytes over limit"));
    assert!(!output.contains("lines over limit"));
}

#[test]
fn json_format_carries_bytes_for_capped_file() {
    let report = report(vec![
        make_bytes_file("CONTRIBUTING.md", 31204, 14000),
        make_file("src/big.rs", "Rust", 523, 500),
    ]);
    let parsed = json(&report);
    assert_eq!(parsed[0]["lines"], 128);
    assert_eq!(parsed[0]["bytes"], 31204);
    assert_eq!(parsed[0]["max_bytes"], 14000);
    assert_eq!(parsed[0]["baseline-max-bytes"], 14000);
    assert!(parsed[1].get("bytes").is_none(), "no key, no bytes");
    assert!(parsed[1].get("max_bytes").is_none());
}

#[test]
fn file_cap_message_reaches_text_and_json() {
    let mut file = make_file("src/big.rs", "Rust", 600, 500);
    file.message = Some("split this module".to_owned());
    file.bytes = Some(gauge(60, 40, 40, true));
    let report = report(vec![file]);
    let output = text(&report);
    assert!(
        output.contains("--- src/big.rs: 600 lines (limit: 500, +100 over; split this module)"),
        "{output}"
    );
    assert!(
        output.contains("--- src/big.rs: 60 bytes (max_bytes: 40, +20 over)"),
        "{output}"
    );
    assert_eq!(output.matches("split this module").count(), 1, "{output}");
    assert_eq!(json(&report)[0]["message"], "split this module");
}

#[test]
fn text_format_names_the_scope_and_count() {
    let report = report(vec![make_scope_file("src/main.rs", 42, 30)]);
    let output = text(&report);
    assert!(
        output.contains("comment-lines 42 lines (limit: 30, +12 over; too many comment lines)"),
        "{output}"
    );
    assert!(
        output.contains("+12 lines over the comment-lines limit"),
        "{output}"
    );
    assert!(!output.contains("+0"), "{output}");
    assert!(!output.contains("+12 lines over limit"), "{output}");
}

#[test]
fn text_summary_keeps_file_and_scope_overages_apart() {
    let report = report(vec![with_scope(
        make_file("src/big.rs", "Rust", 523, 500),
        42,
        30,
    )]);
    let output = text(&report);
    assert!(output.contains("+23 lines over limit"), "{output}");
    assert!(
        output.contains("+12 lines over the comment-lines limit"),
        "{output}"
    );
}

#[test]
fn text_scope_breach_keeps_an_unbreached_file_gauge_quiet() {
    let mut file = with_scope(make_file("src/main.rs", "Rust", 128, 500), 42, 30);
    file.lines = Some(gauge(128, 500, 500, false));
    let output = text(&report(vec![file]));
    assert!(
        output.contains("comment-lines 42 lines (limit: 30"),
        "{output}"
    );
    assert!(!output.contains("128 lines"), "{output}");
    assert!(!output.contains("+0"), "{output}");
    assert!(!output.contains("+12 lines over limit"), "{output}");
}

#[test]
fn text_format_baseline_scope_shows_percentage() {
    let mut line = scope("comment-lines", "too many comment lines", 8, 10);
    line.lines = Some(gauge(8, 10, 8, true));
    let file = FileReport {
        path: PathBuf::from("src/near.rs"),
        language: "Rust".to_owned(),
        message: None,
        lines: None,
        bytes: None,
        scopes: vec![line],
    };
    let output = text(&report(vec![file]));
    assert!(
        output.contains("comment-lines 8 lines (limit: 10, 80% of limit; too many comment lines)"),
        "{output}"
    );
    assert!(!output.contains("+0"), "{output}");
}

#[test]
fn json_format_carries_scopes_beside_file_fields() {
    let parsed = json(&report(vec![with_scope(
        make_file("src/big.rs", "Rust", 523, 500),
        42,
        30,
    )]));
    assert_eq!(parsed[0]["lines"], 523);
    assert_eq!(parsed[0]["limit"], 500);
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "comment-lines");
    assert_eq!(scope["count"], 42);
    assert_eq!(scope["limit"], 30);
    assert_eq!(scope["baseline-limit"], 30);
    assert_eq!(scope["message"], "too many comment lines");
    assert!(scope.get("start").is_none(), "{scope}");
    assert!(scope.get("end").is_none(), "{scope}");
    assert!(scope.get("bytes").is_none(), "{scope}");
}

#[test]
fn json_lists_only_the_breaching_scope() {
    let mut file = make_scope_file("src/main.rs", 42, 30);
    file.scopes.push(quiet_scope());
    let parsed = json(&report(vec![file]));
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 1, "only the breach is serialized: {parsed}");
}

fn block_scope(
    measure: &str,
    start: u64,
    end: u64,
    lines: Option<Gauge>,
    bytes: Option<Gauge>,
) -> ScopeGauge {
    ScopeGauge {
        scope: measure.to_owned(),
        message: "comment block is too long".to_owned(),
        start: Some(start),
        end: Some(end),
        lines,
        bytes,
    }
}

fn block_file(path: &str, scopes: Vec<ScopeGauge>) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        language: "Rust".to_owned(),
        message: None,
        lines: None,
        bytes: None,
        scopes,
    }
}

#[test]
fn text_and_json_carry_a_block_range_and_both_metrics() {
    let report = report(vec![block_file(
        "src/lib.rs",
        vec![block_scope(
            "comment-block",
            10,
            20,
            Some(gauge(12, 5, 5, true)),
            Some(gauge(60, 40, 40, true)),
        )],
    )]);
    let output = text(&report);
    assert!(
        output.contains(
            "--- src/lib.rs:10-20: comment-block 12 lines (limit: 5, +7 over; comment block is too long)"
        ),
        "{output}"
    );
    assert!(
        output.contains("--- src/lib.rs:10-20: comment-block 60 bytes (max_bytes: 40, +20 over)"),
        "{output}"
    );
    assert_eq!(
        output.matches("comment block is too long").count(),
        1,
        "{output}"
    );
    assert!(
        output.contains("+7 lines over the comment-block limit"),
        "{output}"
    );
    assert!(
        output.contains("+20 bytes over the comment-block limit"),
        "{output}"
    );

    let parsed = json(&report);
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "comment-block");
    assert_eq!(scope["start"], 10);
    assert_eq!(scope["end"], 20);
    assert_eq!(scope["count"], 12);
    assert_eq!(scope["limit"], 5);
    assert_eq!(scope["baseline-limit"], 5);
    assert_eq!(scope["bytes"], 60);
    assert_eq!(scope["max_bytes"], 40);
    assert_eq!(scope["baseline-max-bytes"], 40);
    assert_eq!(scope["message"], "comment block is too long");
}

#[test]
fn text_and_json_carry_a_byte_only_block() {
    let report = report(vec![block_file(
        "src/main.rs",
        vec![block_scope(
            "comment-block",
            3,
            3,
            None,
            Some(gauge(60, 40, 40, true)),
        )],
    )]);
    let output = text(&report);
    assert!(
        output.contains(
            "--- src/main.rs:3-3: comment-block 60 bytes (max_bytes: 40, +20 over; comment block is too long)"
        ),
        "{output}"
    );
    assert!(
        output.contains("+20 bytes over the comment-block limit"),
        "{output}"
    );
    assert!(!output.contains("lines over"), "{output}");

    let parsed = json(&report);
    let scope = &parsed[0]["scopes"][0];
    assert!(scope.get("count").is_none(), "{scope}");
    assert!(scope.get("limit").is_none(), "{scope}");
    assert!(scope.get("baseline-limit").is_none(), "{scope}");
    assert_eq!(scope["bytes"], 60);
    assert_eq!(scope["max_bytes"], 40);
    assert_eq!(scope["baseline-max-bytes"], 40);
}
