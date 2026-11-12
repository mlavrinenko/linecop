#![allow(clippy::indexing_slicing)]
use super::{Format, print};
use crate::checker::{Gauge, ScopeGauge, Violation};
use std::path::PathBuf;

fn gauge(count: u64, limit: u64, baseline_limit: u64, breached: bool) -> Gauge {
    Gauge {
        count,
        limit,
        baseline_limit,
        breached,
    }
}

fn make_violation(path: &str, lang: &str, lines: u64, limit: u64) -> Violation {
    make_baseline_violation(path, lang, lines, limit, limit)
}

fn make_baseline_violation(
    path: &str,
    lang: &str,
    lines: u64,
    limit: u64,
    baseline_limit: u64,
) -> Violation {
    Violation {
        path: PathBuf::from(path),
        language: lang.to_owned(),
        lines: Some(gauge(lines, limit, baseline_limit, true)),
        bytes: None,
        scopes: Vec::new(),
    }
}

/// A file within its line limit that breaches its byte cap.
fn make_bytes_violation(path: &str, bytes: u64, max_bytes: u64) -> Violation {
    Violation {
        path: PathBuf::from(path),
        language: "Markdown".to_owned(),
        lines: Some(gauge(128, 142, 142, false)),
        bytes: Some(gauge(bytes, max_bytes, max_bytes, true)),
        scopes: Vec::new(),
    }
}

/// A file reported only by its `comments` scope.
fn make_scope_violation(path: &str, count: u64, limit: u64) -> Violation {
    Violation {
        path: PathBuf::from(path),
        language: "Rust".to_owned(),
        lines: None,
        bytes: None,
        scopes: vec![ScopeGauge {
            scope: "comments".to_owned(),
            message: "too many comment lines".to_owned(),
            start: None,
            end: None,
            lines: Some(gauge(count, limit, limit, true)),
            bytes: None,
        }],
    }
}

/// Attaches a breaching `comments` gauge to a violation.
fn with_scope(mut violation: Violation, count: u64, limit: u64) -> Violation {
    violation.scopes.push(ScopeGauge {
        scope: "comments".to_owned(),
        message: "too many comment lines".to_owned(),
        start: None,
        end: None,
        lines: Some(gauge(count, limit, limit, true)),
        bytes: None,
    });
    violation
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
    let mut buf = Vec::new();
    print(&mut buf, &[], Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(output.contains("All files within size limits"));
}

#[test]
fn text_format_with_violations() {
    let violations = vec![
        make_violation("src/big.rs", "Rust", 523, 500),
        make_violation("README.md", "Markdown", 250, 200),
    ];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(output.contains("--- src/big.rs: 523 lines (limit: 500, +23 over)"));
    assert!(output.contains("--- README.md: 250 lines (limit: 200, +50 over)"));
    assert!(output.contains("2 file(s) reported"));
    assert!(output.contains("+73 lines over limit"));
}

#[test]
fn text_format_includes_ansi_codes() {
    let violations = vec![make_violation("a.rs", "Rust", 10, 5)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let raw = String::from_utf8(buf).expect("utf8");
    // Raw output should contain ANSI escape sequences
    assert!(raw.contains("\x1b["));
}

#[test]
fn json_format_no_violations() {
    let mut buf = Vec::new();
    print(&mut buf, &[], Format::Json).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    assert_eq!(output.trim(), "[]");
}

#[test]
fn json_format_with_violations() {
    let violations = vec![make_violation("src/big.rs", "Rust", 523, 500)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("valid json");
    let arr = parsed.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["lines"], 523);
    assert_eq!(arr[0]["limit"], 500);
    assert_eq!(arr[0]["baseline-limit"], 500);
}

#[test]
fn json_format_baseline_violation() {
    let violations = vec![make_baseline_violation(
        "src/near.rs",
        "Rust",
        480,
        500,
        450,
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("valid json");
    let arr = parsed.as_array().expect("array");
    assert_eq!(arr[0]["baseline-limit"], 450);
}

#[test]
fn paths_format_no_violations() {
    let mut buf = Vec::new();
    print(&mut buf, &[], Format::Paths).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    assert_eq!(output.trim(), "");
}

#[test]
fn paths_format_with_violations() {
    let violations = vec![
        make_violation("src/query.rs", "Rust", 523, 500),
        make_violation("src/cli/render.rs", "Rust", 250, 200),
    ];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Paths).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    assert_eq!(output, "src/query.rs\nsrc/cli/render.rs\n");
}

#[test]
fn text_format_baseline_violation_shows_percentage() {
    let violations = vec![make_baseline_violation(
        "src/near.rs",
        "Rust",
        480,
        500,
        450,
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(output.contains("~~~ src/near.rs: 480 lines (limit: 500, 96% of limit)"));
}

#[test]
fn text_format_names_the_breached_byte_cap() {
    let violations = vec![make_bytes_violation("CONTRIBUTING.md", 31204, 14000)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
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
    let violations = vec![
        make_bytes_violation("CONTRIBUTING.md", 31204, 14000),
        make_violation("src/big.rs", "Rust", 523, 500),
    ];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let parsed: serde_json::Value = serde_json::from_slice(&buf).expect("valid json");
    assert_eq!(parsed[0]["lines"], 128);
    assert_eq!(parsed[0]["bytes"], 31204);
    assert_eq!(parsed[0]["max_bytes"], 14000);
    assert_eq!(parsed[0]["baseline-max-bytes"], 14000);
    assert!(parsed[1].get("bytes").is_none(), "no key, no bytes");
    assert!(parsed[1].get("max_bytes").is_none());
}

#[test]
fn text_format_names_the_scope_and_count() {
    let violations = vec![make_scope_violation("src/main.rs", 42, 30)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(
        output.contains("comments 42 lines (limit: 30, +12 over; too many comment lines)"),
        "{output}"
    );
    assert!(output.contains("+12 comment lines over limit"), "{output}");
    assert!(!output.contains("+0"), "{output}");
    assert!(!output.contains("+12 lines over limit"), "{output}");
}

#[test]
fn text_summary_keeps_file_and_scope_overages_apart() {
    let violations = vec![with_scope(
        make_violation("src/big.rs", "Rust", 523, 500),
        42,
        30,
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(output.contains("+23 lines over limit"), "{output}");
    assert!(output.contains("+12 comment lines over limit"), "{output}");
}

#[test]
fn text_scope_breach_keeps_an_unbreached_file_gauge_quiet() {
    let violations = vec![with_scope(
        Violation {
            path: PathBuf::from("src/main.rs"),
            language: "Rust".to_owned(),
            lines: Some(gauge(128, 500, 500, false)),
            bytes: None,
            scopes: Vec::new(),
        },
        42,
        30,
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(output.contains("comments 42 lines (limit: 30"), "{output}");
    assert!(!output.contains("128 lines"), "{output}");
    assert!(!output.contains("+0"), "{output}");
    assert!(!output.contains("+12 lines over limit"), "{output}");
}

#[test]
fn text_format_baseline_scope_shows_percentage() {
    let violations = vec![Violation {
        path: PathBuf::from("src/near.rs"),
        language: "Rust".to_owned(),
        lines: None,
        bytes: None,
        scopes: vec![ScopeGauge {
            scope: "comments".to_owned(),
            message: "too many comment lines".to_owned(),
            start: None,
            end: None,
            lines: Some(gauge(8, 10, 8, true)),
            bytes: None,
        }],
    }];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(
        output.contains("comments 8 lines (limit: 10, 80% of limit; too many comment lines)"),
        "{output}"
    );
    assert!(!output.contains("+0"), "{output}");
}

#[test]
fn json_format_carries_scopes_beside_file_fields() {
    let violations = vec![with_scope(
        make_violation("src/big.rs", "Rust", 523, 500),
        42,
        30,
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let parsed: serde_json::Value = serde_json::from_slice(&buf).expect("valid json");
    assert_eq!(parsed[0]["lines"], 523);
    assert_eq!(parsed[0]["limit"], 500);
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "comments");
    assert_eq!(scope["count"], 42);
    assert_eq!(scope["limit"], 30);
    assert_eq!(scope["baseline-limit"], 30);
    assert_eq!(scope["message"], "too many comment lines");
}

#[test]
fn paths_format_prints_a_scope_only_file_once() {
    let violations = vec![make_scope_violation("src/main.rs", 42, 30)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Paths).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    assert_eq!(output, "src/main.rs\n");
}

fn block_scope(start: u64, end: u64, lines: Option<Gauge>, bytes: Option<Gauge>) -> ScopeGauge {
    ScopeGauge {
        scope: "comment".to_owned(),
        message: "comment block is too long".to_owned(),
        start: Some(start),
        end: Some(end),
        lines,
        bytes,
    }
}

fn block_violation(path: &str, scopes: Vec<ScopeGauge>) -> Violation {
    Violation {
        path: PathBuf::from(path),
        language: "Rust".to_owned(),
        lines: None,
        bytes: None,
        scopes,
    }
}

#[test]
fn text_format_names_a_block_range_and_lines() {
    let violations = vec![block_violation(
        "src/main.rs",
        vec![block_scope(10, 20, Some(gauge(12, 5, 5, true)), None)],
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(
        output.contains(
            "--- src/main.rs:10-20: comment 12 lines (limit: 5, +7 over; comment block is too long)"
        ),
        "{output}"
    );
    assert!(
        output.contains("+7 comment-block lines over limit"),
        "{output}"
    );
}

#[test]
fn text_format_names_a_block_byte_cap() {
    let violations = vec![block_violation(
        "src/main.rs",
        vec![block_scope(3, 3, None, Some(gauge(60, 40, 40, true)))],
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Text).expect("print");
    let output = strip_ansi(&String::from_utf8(buf).expect("utf8"));
    assert!(
        output.contains(
            "--- src/main.rs:3-3: comment 60 bytes (max_bytes: 40, +20 over; comment block is too long)"
        ),
        "{output}"
    );
    assert!(output.contains("+20 comment bytes over limit"), "{output}");
    assert!(!output.contains("comment lines over limit"), "{output}");
}

#[test]
fn json_format_carries_the_block_range_and_both_metrics() {
    let violations = vec![block_violation(
        "src/main.rs",
        vec![block_scope(
            10,
            20,
            Some(gauge(12, 5, 5, true)),
            Some(gauge(60, 40, 40, true)),
        )],
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let parsed: serde_json::Value = serde_json::from_slice(&buf).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "comment");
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
fn json_format_keeps_a_file_scope_range_out() {
    let violations = vec![make_scope_violation("src/main.rs", 42, 30)];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let parsed: serde_json::Value = serde_json::from_slice(&buf).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert!(scope.get("start").is_none(), "{scope}");
    assert!(scope.get("end").is_none(), "{scope}");
    assert!(scope.get("bytes").is_none(), "{scope}");
}

#[test]
fn json_format_carries_a_byte_only_block_with_its_own_threshold() {
    let violations = vec![block_violation(
        "src/main.rs",
        vec![block_scope(3, 3, None, Some(gauge(60, 40, 40, true)))],
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Json).expect("print");
    let parsed: serde_json::Value = serde_json::from_slice(&buf).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert!(scope.get("count").is_none(), "{scope}");
    assert!(scope.get("limit").is_none(), "{scope}");
    assert!(scope.get("baseline-limit").is_none(), "{scope}");
    assert_eq!(scope["bytes"], 60);
    assert_eq!(scope["max_bytes"], 40);
    assert_eq!(scope["baseline-max-bytes"], 40);
}

#[test]
fn paths_format_prints_one_file_for_two_breaching_blocks() {
    let violations = vec![block_violation(
        "src/main.rs",
        vec![
            block_scope(1, 2, Some(gauge(2, 1, 1, true)), None),
            block_scope(4, 5, Some(gauge(2, 1, 1, true)), None),
        ],
    )];
    let mut buf = Vec::new();
    print(&mut buf, &violations, Format::Paths).expect("print");
    let output = String::from_utf8(buf).expect("utf8");
    assert_eq!(output, "src/main.rs\n");
}
