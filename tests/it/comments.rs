//! Per-block comment caps (`comment-block`) and their line ranges.

#![allow(clippy::indexing_slicing)]

use crate::common::{linecop, write_config};
use assert_cmd::assert::Assert;

/// Runs linecop over a temp tree holding `files`, one `(path, contents)` pair
/// each, with `config` as `.linecop.yaml` and `args` on the command line.
fn run_args(config: &str, files: &[(&str, &str)], args: &[&str]) -> Assert {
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

fn run(config: &str, files: &[(&str, &str)]) -> Assert {
    run_args(config, files, &[])
}

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

/// A v1 config applying `caps` to files matching `pattern`, with no base caps.
fn policy(pattern: &str, caps: &str) -> String {
    format!(
        "version: 1\ndefault: false\nrestrictions:\n  policy:\n    {caps}\ngroups:\n  files:\n    - path: {pattern:?}\nrules:\n  - where: files\n    apply: policy\n"
    )
}

/// A v1 config applying `caps` to Rust files.
fn rust(caps: &str) -> String {
    policy("*.rs", caps)
}

const FOUR_LINE_BLOCK: &str = "// one\n// two\n// three\n// four\nfn main() {}\n";

#[test]
fn a_long_block_reports_its_range_and_message() {
    let output = run(&rust("comment-block: 2"), &[("main.rs", FOUR_LINE_BLOCK)]).code(1);
    let out = stdout(&output);
    assert!(out.contains("main.rs:1-4"), "{out}");
    assert!(
        out.contains("comment-block 4 lines (limit: 2, +2 over; comment block is too long)"),
        "{out}"
    );
    assert!(
        out.contains("+2 lines over the comment-block limit"),
        "{out}"
    );
}

#[test]
fn a_long_single_line_comment_breaches_a_byte_cap() {
    let output = run(
        &rust("comment-block: {bytes: 10}"),
        &[(
            "main.rs",
            "// a very long single line comment\nfn main() {}\n",
        )],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("main.rs:1-1"), "{out}");
    assert!(
        out.contains("comment-block 34 bytes (max_bytes: 10, +24 over"),
        "{out}"
    );
    assert!(out.contains("comment block is too long"), "{out}");
    assert!(
        out.contains("+24 bytes over the comment-block limit"),
        "{out}"
    );
}

#[test]
fn a_block_under_the_cap_passes() {
    let output = run(&rust("comment-block: 4"), &[("main.rs", FOUR_LINE_BLOCK)]).success();
    assert!(
        stdout(&output).contains("All files within size limits"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_block_merges_across_a_blank_line_by_default() {
    let output = run(
        &rust("comment-block: 1"),
        &[("main.rs", "// one\n\n// two\nfn main() {}\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("main.rs:1-3"), "{out}");
    assert!(
        out.contains("comment-block 2 lines (limit: 1, +1 over"),
        "{out}"
    );
}

#[test]
fn gap_zero_splits_a_block_at_a_blank_line() {
    let config = format!(
        "{}scopes:\n  comment-block:\n    gap: 0\n",
        rust("comment-block: 0")
    );
    let output = run(&config, &[("main.rs", "// one\n\n// two\nfn main() {}\n")]).code(1);
    let out = stdout(&output);
    assert!(out.contains("main.rs:1-1"), "{out}");
    assert!(out.contains("main.rs:3-3"), "{out}");
    assert_eq!(out.matches("main.rs:").count(), 2, "{out}");
}

#[test]
fn two_breaching_blocks_report_one_file_twice_in_text() {
    let output = run(
        &rust("comment-block: 1"),
        &[(
            "main.rs",
            "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
        )],
    )
    .code(1);
    let out = stdout(&output);
    assert_eq!(out.matches("main.rs:").count(), 2, "{out}");
    assert!(out.contains("main.rs:1-2"), "{out}");
    assert!(out.contains("main.rs:4-5"), "{out}");
}

#[test]
fn paths_prints_a_file_once_for_two_breaching_blocks() {
    let output = run_args(
        &rust("comment-block: 1"),
        &[(
            "main.rs",
            "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
        )],
        &["--format", "paths"],
    )
    .code(1);
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.trim_end().ends_with("main.rs"), "{out}");
}

#[test]
fn a_block_comment_continuing_after_code_counts_its_later_lines() {
    let output = run(
        &policy("*.c", "comment-block: 0"),
        &[("notes.c", "int x; /* note\nmore */\nint y;\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("notes.c:2-2"), "{out}");
    assert!(
        out.contains("comment-block 1 lines (limit: 0, +1 over"),
        "{out}"
    );
}

#[test]
fn an_override_comment_cap_wins_over_the_language_cap() {
    let output = run_args(
        &layered(),
        &[
            ("gen.rs", "// one\n// two\nfn gen() {}\n"),
            ("main.rs", "// one\n// two\nfn main() {}\n"),
        ],
        &["--format", "paths"],
    )
    .code(1);
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.trim_end().ends_with("main.rs"), "{out}");
    assert!(!out.contains("gen.rs"), "{out}");
}

#[test]
fn a_comment_override_reaches_an_unlisted_language() {
    let output = run(
        &policy("*.py", "comment-block: 1"),
        &[("script.py", "# one\n# two\nprint('hi')\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("script.py:1-2"), "{out}");
    assert!(out.contains("comment-block 2 lines (limit: 1"), "{out}");
}

#[test]
fn json_carries_the_block_line_numbers() {
    let output = run_args(
        &rust("{file: 500, comment-block: 2}"),
        &[("main.rs", FOUR_LINE_BLOCK)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let file = &parsed[0];
    assert_eq!(file["lines"], 5);
    assert_eq!(file["limit"], 500);
    let scope = &file["scopes"][0];
    assert_eq!(scope["scope"], "comment-block");
    assert_eq!(scope["start"], 1);
    assert_eq!(scope["end"], 4);
    assert_eq!(scope["count"], 4);
    assert_eq!(scope["limit"], 2);
    assert_eq!(scope["baseline-limit"], 2);
    assert_eq!(scope["message"], "comment block is too long");
}

#[test]
fn baseline_applies_to_block_line_caps() {
    let output = run_args(
        &rust("comment-block: 5"),
        &[("near.rs", FOUR_LINE_BLOCK)],
        &["--baseline", "80"],
    )
    .code(1);
    let out = stdout(&output);
    assert!(
        out.contains("comment-block 4 lines (limit: 5, 80% of limit"),
        "{out}"
    );
}

#[test]
fn baseline_applies_to_block_byte_caps() {
    let files = [("near.rs", "// 0123456789\nfn main() {}\n")];
    let output = run_args(
        &rust("comment-block: {bytes: 16}"),
        &files,
        &["--baseline", "80"],
    )
    .code(1);
    let out = stdout(&output);
    assert!(
        out.contains("comment-block 13 bytes (max_bytes: 16, 81% of limit"),
        "{out}"
    );

    let output = run_args(
        &rust("comment-block: {bytes: 16}"),
        &files,
        &["--baseline", "80", "--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert!(scope.get("count").is_none(), "{scope}");
    assert!(scope.get("limit").is_none(), "{scope}");
    assert!(scope.get("baseline-limit").is_none(), "{scope}");
    assert_eq!(scope["bytes"], 13);
    assert_eq!(scope["max_bytes"], 16);
    assert_eq!(scope["baseline-max-bytes"], 12);
    assert_eq!(scope["start"], 1);
    assert_eq!(scope["end"], 1);
}

#[test]
fn json_carries_every_breaching_block() {
    let output = run_args(
        &rust("comment-block: 1"),
        &[(
            "main.rs",
            "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
        )],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 2, "{parsed}");
    assert_eq!(scopes[0]["start"], 1);
    assert_eq!(scopes[0]["end"], 2);
    assert_eq!(scopes[0]["count"], 2);
    assert_eq!(scopes[0]["limit"], 1);
    assert_eq!(scopes[1]["start"], 4);
    assert_eq!(scopes[1]["end"], 5);
    assert_eq!(scopes[1]["count"], 2);
    assert_eq!(scopes[1]["limit"], 1);
}

#[test]
fn a_block_can_breach_lines_and_bytes_at_once() {
    let config = rust("comment-block: {lines: 2, bytes: 10}");
    let output = run(&config, &[("main.rs", FOUR_LINE_BLOCK)]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("main.rs:1-4: comment-block 4 lines (limit: 2, +2 over"),
        "{out}"
    );
    assert!(
        out.contains("main.rs:1-4: comment-block 27 bytes (max_bytes: 10, +17 over"),
        "{out}"
    );
    assert_eq!(
        out.matches("main.rs:1-4").count(),
        2,
        "one text line per breached metric: {out}"
    );
    assert!(
        out.contains("+2 lines over the comment-block limit"),
        "{out}"
    );
    assert!(
        out.contains("+17 bytes over the comment-block limit"),
        "{out}"
    );

    let output = run_args(
        &config,
        &[("main.rs", FOUR_LINE_BLOCK)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["start"], 1);
    assert_eq!(scope["end"], 4);
    assert_eq!(scope["count"], 4);
    assert_eq!(scope["limit"], 2);
    assert_eq!(scope["baseline-limit"], 2);
    assert_eq!(scope["bytes"], 27);
    assert_eq!(scope["max_bytes"], 10);
    assert_eq!(scope["baseline-max-bytes"], 10);
}

#[test]
fn a_per_file_comment_scope_reports_no_range() {
    let config = rust("comment-lines: 2");
    let files = [("main.rs", FOUR_LINE_BLOCK)];
    let output = run(&config, &files).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("main.rs: comment-lines 4 lines (limit: 2, +2 over; too many comment lines)"),
        "{out}"
    );
    assert!(!out.contains("main.rs:1-4"), "{out}");
    assert!(
        out.contains("+2 lines over the comment-lines limit"),
        "{out}"
    );
    assert!(!out.contains("over the comment-block limit"), "{out}");

    let output = run_args(&config, &files, &["--format", "json"]).code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert!(scope.get("start").is_none(), "{scope}");
    assert!(scope.get("end").is_none(), "{scope}");
    assert_eq!(scope["count"], 4);
    assert_eq!(scope["limit"], 2);
    assert_eq!(scope["baseline-limit"], 2);
    assert_eq!(scope["message"], "too many comment lines");
}

/// A file under its `comments` cap but over its `comment` block cap reports
/// only the block: `scopes` lists each breaching scope, nothing else.
#[test]
fn json_lists_only_the_breaching_scope() {
    let output = run_args(
        &rust("{comment-lines: 100, comment-block: 2}"),
        &[("main.rs", FOUR_LINE_BLOCK)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 1, "only the block breaches: {parsed}");
    assert_eq!(scopes[0]["scope"], "comment-block");
}

/// An override's `comment` cap replaces only the fields it sets, as `file`
/// does: the language's byte cap stays in force.
#[test]
fn an_override_comment_lines_cap_keeps_the_language_bytes() {
    let long = format!("// {}\nfn main() {{}}\n", "x".repeat(120));
    let output = run(&overlaid(), &[("main.rs", long.as_str())]).code(1);
    let out = stdout(&output);
    assert!(out.contains("main.rs:1-1"), "{out}");
    assert!(
        out.contains("comment-block 123 bytes (max_bytes: 100"),
        "{out}"
    );
}

#[test]
fn block_and_total_scopes_summarize_separately() {
    let output = run(
        &rust("{comment-block: 1, comment-lines: 2}"),
        &[("main.rs", "// one\n// two\n// three\nfn main() {}\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(
        out.contains("comment-block 3 lines (limit: 1, +2 over; comment block is too long)"),
        "{out}"
    );
    assert!(
        out.contains("comment-lines 3 lines (limit: 2, +1 over; too many comment lines)"),
        "{out}"
    );
    assert!(
        out.contains("+2 lines over the comment-block limit"),
        "{out}"
    );
    assert!(
        out.contains("+1 line over the comment-lines limit"),
        "{out}"
    );
    assert!(!out.contains("+3 "), "{out}");
}

#[test]
fn a_block_cap_outside_the_table_exits_two() {
    let cases = [
        ("*.json", "data.json", "{\n  \"a\": 1\n}\n", "JSON"),
        ("*.md", "guide.md", "# Guide\nprose\n", "Markdown"),
    ];
    for (pattern, file, contents, language) in cases {
        let output = run(&policy(pattern, "comment-block: 2"), &[(file, contents)]).code(2);
        let err = String::from_utf8_lossy(&output.get_output().stderr);
        assert!(err.contains(language), "{err}");
        assert!(err.contains("comment-block"), "{err}");
        assert!(err.contains(file), "{err}");
        assert!(err.contains("not in the comment-cap table"), "{err}");
    }
}

/// A Rust block cap of 1, raised to 5 for `gen.rs`.
fn layered() -> String {
    "\
version: 1
default: false
restrictions:
  base:
    comment-block: 1
  generated:
    comment-block: 5
groups:
  rust:
    - path: \"*.rs\"
  generated:
    - path: \"gen.rs\"
rules:
  - where: rust
    apply: base
  - where: generated
    apply: generated
"
    .to_owned()
}

/// A Rust block cap of 10 lines and 100 bytes, tightened to 5 lines on
/// `main.rs`.
fn overlaid() -> String {
    "\
version: 1
default: false
restrictions:
  base:
    comment-block:
      lines: 10
      bytes: 100
  tight:
    comment-block:
      lines: 5
groups:
  rust:
    - path: \"*.rs\"
  main:
    - path: \"main.rs\"
rules:
  - where: rust
    apply: base
  - where: main
    apply: tight
"
    .to_owned()
}
