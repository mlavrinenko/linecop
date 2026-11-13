//! Total comment caps (`comment-lines`) enforced from tokei's comment-line count.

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

fn stderr(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stderr).into_owned()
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

const THREE_COMMENTS: &str = "// one\n// two\n// three\nfn main() {}\n";

#[test]
fn comments_under_the_cap_pass() {
    let output = run(&rust("comment-lines: 3"), &[("main.rs", THREE_COMMENTS)]).success();
    assert!(
        stdout(&output).contains("All files within size limits"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn comments_over_the_cap_fail() {
    let output = run(&rust("comment-lines: 2"), &[("main.rs", THREE_COMMENTS)]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("comment-lines 3 lines (limit: 2, +1 over; too many comment lines)"),
        "{out}"
    );
}

/// A scope-only breach reports no file-line gauge, so its summary must not
/// claim a file-line overage or print `+0`.
#[test]
fn a_scope_only_breach_has_no_file_line_summary() {
    let output = run(&rust("comment-lines: 2"), &[("main.rs", THREE_COMMENTS)]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("+1 line over the comment-lines limit"),
        "{out}"
    );
    assert!(!out.contains("+0"), "{out}");
    assert!(!out.contains("+1 lines over limit"), "{out}");
}

/// A file gauge that is present but under its cap stays out of the text
/// report and its summary when only the scope breaches.
#[test]
fn a_scope_breach_leaves_an_unbreached_file_gauge_quiet() {
    let output = run(
        &rust("{file: 500, comment-lines: 2}"),
        &[("main.rs", THREE_COMMENTS)],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("comment-lines 3 lines (limit: 2"), "{out}");
    assert!(!out.contains("+0"), "{out}");
    assert!(!out.contains("+1 lines over limit"), "{out}");
}

#[test]
fn file_and_scope_overages_are_summarized_separately() {
    let output = run(
        &rust("{file: 2, comment-lines: 2}"),
        &[(
            "main.rs",
            "// one\n// two\n// three\nfn a() {}\nfn b() {}\n",
        )],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("5 lines (limit: 2, +3 over)"), "{out}");
    assert!(
        out.contains("comment-lines 3 lines (limit: 2, +1 over"),
        "{out}"
    );
    assert!(out.contains("+3 lines over limit"), "{out}");
    assert!(
        out.contains("+1 line over the comment-lines limit"),
        "{out}"
    );
}

#[test]
fn count_mode_does_not_change_the_comments_cap() {
    let config = "\
version: 1
count: code
default: false
restrictions:
  policy:
    comment-lines: 2
groups:
  files:
    - path: \"*.rs\"
rules:
  - where: files
    apply: policy
";
    let output = run(config, &[("main.rs", THREE_COMMENTS)]).code(1);
    assert!(
        stdout(&output).contains("comment-lines 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

/// A `comments`-only override is enough for the scanner to count an unlisted
/// language and for the checker to enforce it.
#[test]
fn a_comments_override_reaches_an_unlisted_language() {
    let output = run(
        &policy("*.py", "comment-lines: 1"),
        &[("script.py", "# one\n# two\nprint('hi')\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("comment-lines 2 lines (limit: 1"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn baseline_applies_to_comments() {
    let output = run_args(
        &rust("comment-lines: 10"),
        &[(
            "near.rs",
            "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\nfn main() {}\n",
        )],
        &["--baseline", "80"],
    )
    .code(1);
    let out = stdout(&output);
    assert!(
        out.contains("comment-lines 8 lines (limit: 10, 80% of limit"),
        "{out}"
    );
}

#[test]
fn baseline_json_carries_the_scope_threshold() {
    let output = run_args(
        &rust("comment-lines: 10"),
        &[(
            "near.rs",
            "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\nfn main() {}\n",
        )],
        &["--baseline", "80", "--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    assert_eq!(parsed[0]["scopes"][0]["baseline-limit"], 8);
}

#[test]
fn json_keeps_file_fields_and_adds_scopes() {
    let output = run_args(
        &rust("{file: 500, comment-lines: 2}"),
        &[("main.rs", THREE_COMMENTS)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let file = &parsed[0];
    assert_eq!(file["lines"], 4);
    assert_eq!(file["limit"], 500);
    assert_eq!(file["baseline-limit"], 500);
    let scope = &file["scopes"][0];
    assert_eq!(scope["scope"], "comment-lines");
    assert_eq!(scope["count"], 3);
    assert_eq!(scope["limit"], 2);
    assert_eq!(scope["baseline-limit"], 2);
    assert_eq!(scope["message"], "too many comment lines");
}

/// A scope-only cap leaves the file gauge unset, so its JSON object carries
/// no file `lines`/`limit`/`baseline-limit`; the breach lives in `scopes`.
#[test]
fn json_scope_only_violation_has_no_file_fields() {
    let output = run_args(
        &rust("comment-lines: 2"),
        &[("main.rs", THREE_COMMENTS)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let file = &parsed[0];
    assert!(file.get("lines").is_none(), "{file}");
    assert!(file.get("limit").is_none(), "{file}");
    assert!(file.get("baseline-limit").is_none(), "{file}");
    assert!(file.get("bytes").is_none(), "{file}");
    let scope = &file["scopes"][0];
    assert_eq!(scope["scope"], "comment-lines");
    assert_eq!(scope["count"], 3);
    assert_eq!(scope["limit"], 2);
}

#[test]
fn a_custom_scope_message_is_reported() {
    let config = "\
version: 1
default: false
scopes:
  comment-lines:
    message: keep comments short
restrictions:
  policy:
    comment-lines: 2
groups:
  files:
    - path: \"*.rs\"
rules:
  - where: files
    apply: policy
";
    let output = run(config, &[("main.rs", THREE_COMMENTS)]).code(1);
    assert!(
        stdout(&output).contains("keep comments short"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn comments_in_limits_on_markdown_exit_two() {
    let output = run(
        &policy("*.md", "comment-lines: 30"),
        &[("guide.md", "# Guide\nprose\n")],
    )
    .code(2);
    let err = stderr(&output);
    assert!(err.contains("literate"), "{err}");
    assert!(err.contains("Markdown"), "{err}");
}

#[test]
fn comments_override_on_markdown_exits_two() {
    let output = run(
        &policy("*.md", "comment-lines: 30"),
        &[("docs/guide.md", "# Guide\nprose\n")],
    )
    .code(2);
    let err = stderr(&output);
    assert!(err.contains("literate"), "{err}");
    assert!(err.contains("Markdown"), "{err}");
    assert!(err.contains("comment-lines"), "{err}");
    assert!(err.contains("docs/guide.md"), "{err}");
}

#[test]
fn paths_prints_one_line_per_file_when_file_and_scope_breach() {
    let output = run_args(
        &rust("{file: 2, comment-lines: 2}"),
        &[(
            "main.rs",
            "// one\n// two\n// three\nfn a() {}\nfn b() {}\n",
        )],
        &["--format", "paths"],
    )
    .code(1);
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.trim_end().ends_with("main.rs"), "{out}");
}
