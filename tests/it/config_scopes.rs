//! Cap-set map forms in `default` and `restrictions`, how a restriction's
//! `file` cap combines field by field with the default, and custom `scopes`
//! measures: `select`, `contains`, `gap`, `message` and their metrics.

#![allow(clippy::indexing_slicing)]

use crate::common::{linecop, write_config};
use assert_cmd::assert::Assert;

/// Runs linecop with `args` over a temp tree holding `files`, one
/// `(path, contents)` pair each, with `config` as `.linecop.yaml`.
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

/// Runs linecop over a temp tree holding `files`.
fn run(config: &str, files: &[(&str, &str)]) -> Assert {
    run_args(config, files, &[])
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

#[test]
fn default_map_form_caps_by_lines() {
    let output = run(
        "version: 1\ndefault:\n  file: 2\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("big.rs: 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn default_file_bytes_caps_a_file() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "version: 1\ndefault:\n  file:\n    bytes: 20\n",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// A restriction's `file` cap replaces only the fields it sets: `lines` leaves
/// the default `file.bytes` in force.
#[test]
fn a_restriction_line_cap_keeps_the_default_bytes() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "\
version: 1
default:
  file:
    lines: 200
    bytes: 20
restrictions:
  essay:
    file:
      lines: 100
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// `file.bytes` on a restriction leaves the default `file.lines` in force.
#[test]
fn a_restriction_byte_cap_keeps_the_default_lines() {
    let output = run(
        "\
version: 1
default:
  file:
    lines: 2
    bytes: 10000
restrictions:
  essay:
    file:
      bytes: 10000
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("ESSAY.md: 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

/// A config defining a `todo` custom scope, with `body` as its `scopes.todo`
/// keys and `cap` as the restriction applied to Rust files.
fn todo_config(body: &str, cap: &str) -> String {
    format!(
        "version: 1\ndefault: false\nscopes:\n  todo:\n{body}\nrestrictions:\n  source:\n    todo: {cap}\ngroups:\n  rust:\n    - path: \"*.rs\"\nrules:\n  - where: rust\n    apply: source\n"
    )
}

/// One restriction can set both fields of `file`, and both caps apply.
#[test]
fn a_restriction_can_set_lines_and_bytes() {
    let output = run(
        "\
version: 1
default: 200
restrictions:
  essay:
    file: {lines: 2, bytes: 10}
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("3 lines (limit: 2"), "{out}");
    assert!(out.contains("bytes (max_bytes: 10"), "{out}");
}

/// `default` accepts a custom scope name and the checker measures it.
#[test]
fn a_custom_scope_in_default_caps_the_file() {
    let config = "\
version: 1
default:
  todo: 0
scopes:
  todo:
    select: comment-block
    contains: TODO
    message: too many TODOs
";
    let output = run_args(
        config,
        &[("main.rs", "// TODO one\n// TODO two\nfn main() {}\n")],
        &["--format", "json"],
    )
    .code(1);
    let parsed = json(&output);
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "todo");
    assert_eq!(scope["count"], 2);
    assert_eq!(scope["limit"], 0);
    assert_eq!(scope["message"], "too many TODOs");
}

/// A restriction applied by a rule accepts the custom name and reports the
/// block's range.
#[test]
fn a_custom_block_scope_reports_its_matching_blocks() {
    let config = todo_config(
        "    select: comment-block\n    contains: TODO\n    gap: 0\n    message: too many TODOs\n",
        "0",
    );
    let output = run_args(
        &config,
        &[("main.rs", "// TODO one\n// TODO two\nfn main() {}\n")],
        &["--format", "json"],
    )
    .code(1);
    let parsed = json(&output);
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "todo");
    assert_eq!(scope["start"], 1);
    assert_eq!(scope["end"], 2);
    assert_eq!(scope["count"], 2);
}

/// A custom measure must name itself in the report.
#[test]
fn a_custom_scope_without_message_is_rejected() {
    let config = "\
version: 1
scopes:
  todo:
    select: comment-block
    contains: TODO
";
    let output = run(config, &[("main.rs", "// TODO\nfn main() {}\n")]).code(2);
    let err = stderr(&output);
    assert!(err.contains("needs a `message`"), "{err}");
}

/// `contains` is a literal, case-sensitive substring.
#[test]
fn contains_is_case_sensitive() {
    let config = todo_config(
        "    select: comment-block\n    contains: TODO\n    message: too many TODOs\n",
        "0",
    );
    let output = run_args(
        &config,
        &[("main.rs", "// todo\nfn main() {}\n// TODO\n")],
        &["--format", "json"],
    )
    .code(1);
    let parsed = json(&output);
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 1, "only the uppercase line counts: {parsed}");
    assert_eq!(scopes[0]["start"], 3);
    assert_eq!(scopes[0]["count"], 1);
}

/// A filtered-out comment node is not blank: it keeps the matching blocks on
/// either side apart even with the default `gap: any`.
#[test]
fn a_non_matching_node_keeps_blocks_separate() {
    let config = todo_config(
        "    select: comment-block\n    contains: TODO\n    message: too many TODOs\n",
        "0",
    );
    let output = run_args(
        &config,
        &[(
            "main.rs",
            "// TODO one\n// plain\n// TODO two\nfn main() {}\n",
        )],
        &["--format", "json"],
    )
    .code(1);
    let parsed = json(&output);
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 2, "{parsed}");
    assert_eq!(
        (scopes[0]["start"].as_u64(), scopes[0]["end"].as_u64()),
        (Some(1), Some(1))
    );
    assert_eq!(
        (scopes[1]["start"].as_u64(), scopes[1]["end"].as_u64()),
        (Some(3), Some(3))
    );
}

/// A `comment-lines` custom scope counts matching lines across the whole file
/// and reports one range-less gauge.
#[test]
fn comment_lines_with_contains_aggregates_per_file() {
    let config = todo_config(
        "    select: comment-lines\n    contains: TODO\n    message: too many TODOs\n",
        "1",
    );
    let output = run_args(
        &config,
        &[(
            "main.rs",
            "// TODO one\nfn a() {}\n\n// plain\nfn b() {}\n\n// TODO two\n",
        )],
        &["--format", "json"],
    )
    .code(1);
    let parsed = json(&output);
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 1, "one gauge per file: {parsed}");
    let scope = &scopes[0];
    assert_eq!(scope["count"], 2);
    assert_eq!(scope["limit"], 1);
    assert!(scope.get("start").is_none(), "{scope}");
    assert!(scope.get("end").is_none(), "{scope}");
    assert_eq!(scope["message"], "too many TODOs");
}

/// `gap` joins matching nodes across blank lines, and splits them at zero.
#[test]
fn a_custom_block_scope_uses_its_gap() {
    let file = "// TODO one\n\n// TODO two\nfn main() {}\n";
    let merged = todo_config(
        "    select: comment-block\n    contains: TODO\n    message: too many TODOs\n",
        "0",
    );
    let output = run_args(&merged, &[("main.rs", file)], &["--format", "json"]).code(1);
    let parsed = json(&output);
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 1, "the default gap joins them: {parsed}");
    assert_eq!(scopes[0]["count"], 2);

    let split = todo_config(
        "    select: comment-block\n    contains: TODO\n    gap: 0\n    message: too many TODOs\n",
        "0",
    );
    let output = run_args(&split, &[("main.rs", file)], &["--format", "json"]).code(1);
    let parsed = json(&output);
    let scopes = parsed[0]["scopes"].as_array().expect("scopes array");
    assert_eq!(scopes.len(), 2, "gap 0 splits at the blank line: {parsed}");
    assert_eq!(scopes[0]["start"], 1);
    assert_eq!(scopes[1]["start"], 3);
}

/// A per-file measure takes lines only.
#[test]
fn a_comment_lines_custom_scope_rejects_bytes() {
    let config = todo_config(
        "    select: comment-lines\n    message: too many TODOs\n",
        "{bytes: 10}",
    );
    let output = run(&config, &[("main.rs", "// TODO\nfn main() {}\n")]).code(2);
    let err = stderr(&output);
    assert!(err.contains("lines only"), "{err}");
}

/// A cap set may not name a scope the config never defines.
#[test]
fn an_unknown_scope_name_is_rejected() {
    let config = "\
version: 1
restrictions:
  source:
    todo: 2
groups:
  rust:
    - path: \"*.rs\"
rules:
  - where: rust
    apply: source
";
    let output = run(config, &[("main.rs", "// TODO\nfn main() {}\n")]).code(2);
    let err = stderr(&output);
    assert!(err.contains("unknown scope"), "{err}");
}
