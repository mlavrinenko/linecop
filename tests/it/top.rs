//! `--top`: selection, ordering, markers and JSON status for the closest files.

#![allow(clippy::indexing_slicing)]

use assert_cmd::assert::Assert;

use crate::common::{linecop, write_config};

const CAP_100: &str = "version: 1\ndefault: 100\n";

/// A file whose every line is code, `count` lines long.
fn lines(count: usize) -> String {
    "fn a() {}\n".repeat(count)
}

fn tree(config: &str, files: &[(&str, &str)], args: &[&str]) -> Assert {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), config);
    for (path, contents) in files {
        let full = dir.path().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(full, contents).expect("write file");
    }
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(args)
        .assert()
}

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

fn stderr(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stderr).into_owned()
}

fn json(assertion: &Assert) -> serde_json::Value {
    serde_json::from_slice(&assertion.get_output().stdout).expect("valid json")
}

fn position(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("{needle} missing from {text}"))
}

#[test]
fn top_sorts_by_worst_ratio_and_truncates_to_n_files() {
    let files = [
        ("a_ok.rs", lines(50)),
        ("b_over.rs", lines(150)),
        ("c_near.rs", lines(94)),
        ("d_over.rs", lines(120)),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (*path, body.as_str()))
        .collect();
    let output = tree(CAP_100, &files, &["--baseline", "90", "--top", "2"]).code(1);
    let out = stdout(&output);
    assert!(
        position(&out, "b_over.rs: 150 lines") < position(&out, "d_over.rs: 120 lines"),
        "{out}"
    );
    assert!(!out.contains("c_near.rs"), "{out}");
    assert!(!out.contains("a_ok.rs"), "{out}");
    assert!(out.contains("2 closest files; 2 over limit."), "{out}");
}

#[test]
fn top_breaks_ratio_ties_by_overage_then_path() {
    let config = "\
version: 1
default: 100
restrictions:
  tight: 50
groups:
  short: [{path: \"b.rs\"}]
rules:
  - where: short
    apply: tight
";
    let files = [
        ("a.rs", lines(120)),
        ("b.rs", lines(60)),
        ("c.rs", lines(120)),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (*path, body.as_str()))
        .collect();
    let out = stdout(&tree(config, &files, &["--top", "3"]).code(1));
    let first = position(&out, "a.rs: 120 lines");
    let second = position(&out, "c.rs: 120 lines");
    let third = position(&out, "b.rs: 60 lines");
    assert!(first < second && second < third, "{out}");
}

#[test]
fn top_marks_a_near_row_and_carries_its_message() {
    let config = "\
version: 1
default:
  file:
    lines: 100
    message: split this module
";
    let output = tree(
        config,
        &[("near.rs", &lines(94))],
        &["--baseline", "90", "--top", "5"],
    )
    .code(1);
    let out = stdout(&output);
    assert!(
        out.contains("near.rs: 94 lines (limit: 100, 94% of limit; split this module)"),
        "{out}"
    );
    assert!(!out.contains("---"), "{out}");
    assert!(out.contains("1 closest file; 0 over limit."), "{out}");
}

#[test]
fn top_shows_the_worst_gauge_of_a_file() {
    let config = "\
version: 1
count: code
default:
  file: 100
  comment-lines: 10
scopes:
  comment-lines:
    message: too many comment lines
";
    let body = format!("{}{}", "// c\n".repeat(10), lines(94));
    let out = stdout(
        &tree(
            config,
            &[("multi.rs", &body)],
            &["--baseline", "90", "--top", "5"],
        )
        .code(1),
    );
    assert!(
        out.contains(
            "multi.rs: comment-lines 10 lines (limit: 10, 100% of limit; too many comment lines)"
        ),
        "{out}"
    );
    assert!(!out.contains("94 lines"), "{out}");
}

#[test]
fn top_selects_ok_files_when_the_band_is_thin() {
    let out = stdout(
        &tree(
            CAP_100,
            &[("fine.rs", &lines(20))],
            &["--baseline", "90", "--top", "5"],
        )
        .success(),
    );
    assert!(
        out.contains("fine.rs: 20 lines (limit: 100, 20% of limit)"),
        "{out}"
    );
    assert!(!out.contains("---") && !out.contains("~~~"), "{out}");
    assert!(out.contains("1 closest file; 0 over limit."), "{out}");
}

#[test]
fn top_exit_follows_the_baseline() {
    let files = [("near.rs", lines(94))];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (*path, body.as_str()))
        .collect();

    let below = stdout(&tree(CAP_100, &files, &["--baseline", "95", "--top", "5"]).success());
    assert!(below.contains("near.rs: 94 lines"), "{below}");
    assert!(!below.contains("~~~"), "{below}");

    let inside = stdout(&tree(CAP_100, &files, &["--baseline", "90", "--top", "5"]).code(1));
    assert!(
        inside.contains("~~~ ") && inside.contains("near.rs: 94 lines (limit: 100, 94% of limit)"),
        "{inside}"
    );
}

#[test]
fn top_rejects_the_paths_format() {
    let output = tree(
        CAP_100,
        &[("a.rs", &lines(1))],
        &["--top", "3", "--format", "paths"],
    )
    .code(2);
    let err = stderr(&output);
    assert!(err.contains("--top"), "{err}");
    assert!(err.contains("paths"), "{err}");
}

#[test]
fn json_top_selects_files_and_marks_every_gauge() {
    let files = [
        ("over.rs", lines(150)),
        ("near.rs", lines(94)),
        ("fine.rs", lines(20)),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (*path, body.as_str()))
        .collect();
    let parsed = json(
        &tree(
            CAP_100,
            &files,
            &["--baseline", "90", "--top", "3", "--format", "json"],
        )
        .code(1),
    );
    let arr = parsed.as_array().expect("array");
    assert_eq!(arr.len(), 3, "{parsed}");
    assert_eq!(arr[0]["status"], "over");
    assert_eq!(arr[1]["status"], "near");
    assert_eq!(arr[2]["status"], "ok");
}

#[test]
fn json_status_reaches_a_near_scope() {
    let config = "\
version: 1
count: code
default:
  file: 100
  comment-lines: 10
scopes:
  comment-lines:
    message: too many comment lines
";
    let body = format!("{}{}", "// c\n".repeat(10), lines(94));
    let parsed = json(
        &tree(
            config,
            &[("multi.rs", &body)],
            &["--baseline", "90", "--top", "1", "--format", "json"],
        )
        .code(1),
    );
    assert_eq!(parsed[0]["status"], "near", "{parsed}");
    assert_eq!(parsed[0]["scopes"][0]["status"], "near", "{parsed}");
    assert_eq!(parsed[0]["scopes"][0]["message"], "too many comment lines");
}
