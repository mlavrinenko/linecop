//! `explain`: the count mode, the default, each matching rule with the group
//! selector that matched, and the effective caps.

use assert_cmd::assert::Assert;

use crate::common::{linecop, write_config};

fn lines(count: usize) -> String {
    "fn a() {}\n".repeat(count)
}

fn tree(config: &str, target: &str, files: &[(&str, &str)], args: &[&str]) -> Assert {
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
        .arg("explain")
        .arg(dir.path().join(target))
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

#[test]
fn the_default_cap_is_named() {
    let out = stdout(
        &tree(
            "version: 1\ndefault: 100\n",
            "big.rs",
            &[("big.rs", &lines(3))],
            &[],
        )
        .success(),
    );
    assert!(out.contains("big.rs  Rust"), "{out}");
    assert!(out.contains("count: total"), "{out}");
    assert!(out.contains("default: file.lines = 100"), "{out}");
    assert!(out.contains("effective: file.lines = 100"), "{out}");
    assert!(!out.contains("rule "), "{out}");
    assert!(out.ends_with("effective: file.lines = 100\n"), "{out}");
}

#[test]
fn a_rule_names_its_restriction_and_matched_selector() {
    let config = "\
version: 1
default: 500
restrictions:
  hardcore:
    file: 100
groups:
  generated:
    - path: \"src/generated_*.rs\"
rules:
  - where: languages.Rust && generated
    apply: hardcore
";
    let out = stdout(
        &tree(
            config,
            "src/generated_big.rs",
            &[("src/generated_big.rs", &lines(3))],
            &[],
        )
        .success(),
    );
    assert!(
        out.contains("rule 1: where languages.Rust && generated -> hardcore"),
        "{out}"
    );
    assert!(
        out.contains("matched generated: path \"src/generated_*.rs\""),
        "{out}"
    );
    assert!(out.contains("hardcore: file.lines = 100"), "{out}");
    assert!(out.contains("default: file.lines = 500"), "{out}");
    assert!(out.contains("effective: file.lines = 100"), "{out}");
}

#[test]
fn ignore_names_the_rule_and_selector_then_stops() {
    let config = "\
version: 1
default: 500
restrictions:
  tight:
    file: 1
groups:
  generated:
    - path: \"src/generated_*.rs\"
rules:
  - where: generated
    apply: ignore
  - where: generated
    apply: tight
";
    let out = stdout(
        &tree(
            config,
            "src/generated_big.rs",
            &[("src/generated_big.rs", &lines(3))],
            &[],
        )
        .success(),
    );
    assert!(out.contains("rule 1: where generated -> ignore"), "{out}");
    assert!(
        out.contains("matched generated: path \"src/generated_*.rs\""),
        "{out}"
    );
    assert!(out.contains("ignored by rule 1"), "{out}");
    assert!(!out.contains("rule 2"), "{out}");
    assert!(!out.contains("effective:"), "{out}");
}

#[test]
fn no_caps_says_so() {
    let out = stdout(
        &tree(
            "version: 1\ndefault: false\n",
            "big.rs",
            &[("big.rs", &lines(3))],
            &[],
        )
        .success(),
    );
    assert!(out.contains("default: none"), "{out}");
    assert!(out.contains("effective: none (no caps)"), "{out}");
}

#[test]
fn the_effective_count_overrides_the_config() {
    let out = stdout(
        &tree(
            "version: 1\ncount: code\ndefault: 100\n",
            "big.rs",
            &[("big.rs", &lines(3))],
            &["--count", "code-comments"],
        )
        .success(),
    );
    assert!(
        out.lines()
            .any(|line| line.trim() == "count: code-comments"),
        "{out}"
    );
}

#[test]
fn cli_limits_show_as_rules() {
    let out = stdout(
        &tree(
            "version: 1\ndefault: 500\n",
            "big.rs",
            &[("big.rs", &lines(3))],
            &["--limit", "Rust=10"],
        )
        .success(),
    );
    assert!(
        out.contains("rule 1: where _cli_limit_1 -> _cli_limit_1"),
        "{out}"
    );
    assert!(out.contains("matched _cli_limit_1: language Rust"), "{out}");
    assert!(out.contains("_cli_limit_1: file.lines = 10"), "{out}");
    assert!(out.contains("effective: file.lines = 10"), "{out}");
}

#[test]
fn an_unknown_file_explains_the_failure() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), "version: 1\n");
    let output = linecop()
        .arg("explain")
        .arg(dir.path().join("missing.rs"))
        .arg("--config")
        .arg(&cfg)
        .assert()
        .code(2);
    let err = stderr(&output);
    assert!(err.contains("does not exist"), "{err}");
}

#[test]
fn an_unscanned_file_says_why() {
    let output = tree(
        "version: 1\ndefault: 100\n",
        "notes.xyz",
        &[("notes.xyz", "hello\n")],
        &[],
    )
    .code(2);
    let err = stderr(&output);
    assert!(err.contains("not scanned"), "{err}");
    assert!(err.contains("no language"), "{err}");
}
