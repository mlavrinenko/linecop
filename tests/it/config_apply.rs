//! `apply`: one resolver walks the rules from `default`, overlays each
//! restriction field by field, and stops on `ignore`.

use std::path::Path;

use linecop::config::{CapSource, CapValue, EffectiveCaps, Resolution, Resolver, load};

use crate::common::{linecop, write_config};

/// Resolves `path` as `language` under `yaml` loaded from a temp config file.
fn resolve(yaml: &str, path: &str, language: &str) -> Resolution {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = write_config(dir.path(), yaml);
    let config = load(&config_path).expect("load config");
    let resolver = Resolver::new(&config).expect("resolver");
    resolver.resolve(Path::new(path), language)
}

fn capped(yaml: &str, path: &str, language: &str) -> EffectiveCaps {
    match resolve(yaml, path, language) {
        Resolution::Capped(caps) => caps,
        Resolution::Ignored => panic!("expected effective caps"),
    }
}

fn error(yaml: &str) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = write_config(dir.path(), yaml);
    format!("{:#}", load(&path).expect_err("config should be rejected"))
}

/// A group matching every Rust file.
const GROUP: &str = "\
groups:
  all:
    - path: \"*.rs\"
";

#[test]
fn default_replaces_the_builtin_base() {
    let caps = capped("version: 1\ndefault:\n  file: 10\n", "src/a.rs", "Rust");
    assert_eq!(caps.cap("file").and_then(|cap| cap.lines), Some(10));
    assert!(caps.cap("comment-block").is_none());
    assert_eq!(caps.source("file"), Some(&CapSource::Default));
}

#[test]
fn no_match_keeps_the_default() {
    let yaml = "\
version: 1
default: 10
groups:
  other:
    - path: \"*.py\"
rules:
  - where: other
    apply: ignore
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    assert_eq!(caps.cap("file").and_then(|cap| cap.lines), Some(10));
}

#[test]
fn rules_overlay_in_order_field_by_field() {
    let yaml = "\
version: 1
default: 500
restrictions:
  lines:
    file: 100
  bytes:
    file:
      bytes: 1000
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: [lines, bytes]
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    let file = caps.cap("file").expect("file cap");
    assert_eq!(file.lines, Some(100));
    assert_eq!(file.bytes, Some(1000));
    assert_eq!(
        caps.source("file"),
        Some(&CapSource::Restriction("bytes".to_owned()))
    );
    assert!(caps.get("comment-block").is_none());
}

#[test]
fn false_disables_a_measure() {
    let yaml = "\
version: 1
default:
  file: 500
  comment-lines: 40
restrictions:
  quiet:
    comment-lines: false
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: quiet
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    assert!(caps.cap("comment-lines").is_none());
    let entry = caps.get("comment-lines").expect("entry");
    assert_eq!(entry.value, CapValue::Off);
    assert_eq!(
        caps.source("comment-lines"),
        Some(&CapSource::Restriction("quiet".to_owned()))
    );
    assert_eq!(caps.cap("file").and_then(|cap| cap.lines), Some(500));
}

#[test]
fn ignore_is_terminal() {
    let yaml = "\
version: 1
default: 500
restrictions:
  tight:
    file: 1
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: ignore
  - where: all
    apply: tight
";
    assert_eq!(resolve(yaml, "src/a.rs", "Rust"), Resolution::Ignored);
}

#[test]
fn a_changed_cap_drops_the_broader_message() {
    let yaml = "\
version: 1
default:
  comment-lines:
    lines: 40
    message: default message
scopes:
  comment-lines:
    message: scope default
restrictions:
  silent:
    comment-lines: 10
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: silent
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    let entry = caps.get("comment-lines").expect("entry");
    assert_eq!(entry.message(), Some("scope default"));
}

#[test]
fn an_applied_message_wins_over_the_scope_default() {
    let yaml = "\
version: 1
default:
  comment-lines:
    lines: 40
    message: default message
scopes:
  comment-lines:
    message: scope default
restrictions:
  loud:
    comment-lines:
      lines: 5
      message: keep it short
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: loud
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    let entry = caps.get("comment-lines").expect("entry");
    assert_eq!(entry.message(), Some("keep it short"));
}

#[test]
fn sources_name_the_last_restriction() {
    let yaml = "\
version: 1
default:
  file: 500
  comment-lines: 40
restrictions:
  tight:
    file: 100
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: tight
";
    let caps = capped(yaml, "src/a.rs", "Rust");
    assert_eq!(
        caps.source("file"),
        Some(&CapSource::Restriction("tight".to_owned()))
    );
    assert_eq!(caps.source("comment-lines"), Some(&CapSource::Default));
}

#[test]
fn invalid_apply_forms_are_rejected() {
    let cases = [
        ("apply: []", "empty array"),
        ("apply: [ignore]", "`ignore`"),
        ("apply: [one, one]", "twice"),
        ("apply: missing", "unknown restriction"),
        ("apply: [missing]", "unknown restriction"),
    ];
    for (apply, needle) in cases {
        let yaml = format!(
            "version: 1\nrestrictions:\n  one: {{file: 1}}\n{GROUP}rules:\n  - where: all\n    {apply}\n"
        );
        let err = error(&yaml);
        assert!(err.contains(needle), "{apply}: {err}");
    }
}

#[test]
fn a_restriction_cannot_be_whole_false() {
    let err = error("version: 1\nrestrictions:\n  none: false\n");
    assert!(err.contains("sets no cap"), "{err}");
}

#[test]
fn the_checker_uses_the_resolved_caps() {
    let dir = tempfile::tempdir().expect("tempdir");
    let yaml = "\
version: 1
default: 500
restrictions:
  tight:
    file: 2
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: tight
";
    let config_path = write_config(dir.path(), yaml);
    std::fs::write(
        dir.path().join("big.rs"),
        "fn a() {}\nfn b() {}\nfn c() {}\n",
    )
    .expect("write file");
    let output = linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&config_path)
        .assert()
        .code(1);
    let stdout = String::from_utf8_lossy(&output.get_output().stdout);
    assert!(stdout.contains("3 lines (limit: 2"), "{stdout}");
}

#[test]
fn ignored_files_are_not_checked() {
    let dir = tempfile::tempdir().expect("tempdir");
    let yaml = "\
version: 1
default: 1
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: ignore
";
    let config_path = write_config(dir.path(), yaml);
    std::fs::write(dir.path().join("big.rs"), "fn a() {}\nfn b() {}\n").expect("write file");
    let output = linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&config_path)
        .assert()
        .code(0);
    let stdout = String::from_utf8_lossy(&output.get_output().stdout);
    assert!(stdout.contains("All files within size limits"), "{stdout}");
}
