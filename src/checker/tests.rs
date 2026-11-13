#![allow(clippy::indexing_slicing)]

use std::path::Path;

use super::{CheckReport, FileReport, Gauge, check};
use crate::config::{CapSource, Count, Resolution, Resolver};
use crate::counter::FileStats;
use crate::test_helpers::{config, make_file};

/// Checks `files` under `yaml` at `baseline`.
fn run_check(yaml: &str, files: &[FileStats], baseline: u8) -> CheckReport {
    let config = config(yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    check(files, &resolver, baseline).expect("check")
}

/// The report entry whose file name is `name`.
fn file_entry<'a>(report: &'a CheckReport, name: &str) -> &'a FileReport {
    report
        .files
        .iter()
        .find(|file| file.path.file_name().is_some_and(|base| base == name))
        .unwrap_or_else(|| panic!("{name} missing from {:?}", report.files))
}

fn lines(file: &FileReport) -> Gauge {
    file.lines.expect("line gauge")
}

#[test]
fn a_file_within_its_limit_is_carried_without_a_breach() {
    let files = [make_file("src/main.rs", "Rust", 100, 10, 5)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 100);
    assert_eq!(report.files.len(), 1);
    assert!(!report.has_breaches());
    assert!(!lines(file_entry(&report, "main.rs")).breached);
}

#[test]
fn a_file_over_its_limit_breaches() {
    let files = [make_file("src/big.rs", "Rust", 400, 60, 50)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 100);
    assert!(report.has_breaches());
    let gauge = lines(file_entry(&report, "big.rs"));
    assert_eq!((gauge.count, gauge.limit), (510, 500));
}

#[test]
fn an_ignore_rule_skips_the_file() {
    let yaml = "\
version: 1
default: 2
groups:
  skip:
    - path: RESEARCH.md
rules:
  - where: skip
    apply: ignore
";
    let files = [make_file("RESEARCH.md", "Markdown", 300, 0, 10)];
    let report = run_check(yaml, &files, 100);
    assert!(report.files.is_empty());
}

#[test]
fn a_restriction_replaces_the_default_file_cap() {
    let yaml = "\
version: 1
default: 500
restrictions:
  wide:
    file: 1000
groups:
  generated:
    - path: src/generated.rs
rules:
  - where: generated
    apply: wide
";
    let files = [make_file("src/generated.rs", "Rust", 900, 10, 10)];
    let report = run_check(yaml, &files, 100);
    assert!(!report.has_breaches());
    assert_eq!(lines(file_entry(&report, "generated.rs")).limit, 1000);
}

#[test]
fn a_rule_caps_only_the_language_it_selects() {
    let yaml = "\
version: 1
default: false
restrictions:
  tight:
    file: 2
groups:
  python:
    - language: Python
rules:
  - where: python
    apply: tight
";
    let files = [
        make_file("script.py", "Python", 1000, 0, 0),
        make_file("main.rs", "Rust", 1000, 0, 0),
    ];
    let report = run_check(yaml, &files, 100);
    assert_eq!(report.files.len(), 1);
    assert_eq!(lines(file_entry(&report, "script.py")).limit, 2);
}

#[test]
fn rules_apply_in_order_and_ignore_is_terminal() {
    let yaml = "\
version: 1
default: 500
restrictions:
  wide:
    file: 1000
groups:
  generated:
    - path: src/gen.rs
  rust:
    - path: \"src/*.rs\"
rules:
  - where: generated
    apply: wide
  - where: rust
    apply: ignore
";
    let files = [make_file("src/gen.rs", "Rust", 800, 0, 0)];
    assert!(run_check(yaml, &files, 100).files.is_empty());
}

#[test]
fn count_code_skips_comments_and_blanks() {
    let files = [make_file("src/main.rs", "Rust", 400, 60, 50)];
    let config = "version: 1\ncount: code\ndefault: 500\n";
    assert!(!run_check(config, &files, 100).has_breaches());
}

#[test]
fn count_code_comments_skips_blanks() {
    let files = [make_file("src/main.rs", "Rust", 400, 60, 50)];
    let config = "version: 1\ncount: code-comments\ndefault: 500\n";
    assert!(!run_check(config, &files, 100).has_breaches());
}

#[test]
fn count_code_comments_can_breach() {
    let files = [make_file("src/main.rs", "Rust", 450, 60, 50)];
    let config = "version: 1\ncount: code-comments\ndefault: 500\n";
    let report = run_check(config, &files, 100);
    assert_eq!(lines(file_entry(&report, "main.rs")).count, 510);
}

#[test]
fn select_count_total() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(super::select_count(&file, Count::Total), 18);
}

#[test]
fn select_count_code() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(super::select_count(&file, Count::Code), 10);
}

#[test]
fn select_count_code_comments() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(super::select_count(&file, Count::CodeComments), 15);
}

#[test]
fn effective_caps_start_from_default() {
    let config = config("version: 1\ndefault: 500\n");
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("src/main.rs"), "Rust") else {
        panic!("expected effective caps");
    };
    assert_eq!(caps.cap("file").and_then(|cap| cap.lines), Some(500));
    assert_eq!(caps.source("file"), Some(&CapSource::Default));
    assert!(caps.get("comment-block").is_none());
}

#[test]
fn default_applies_to_every_language() {
    let files = [make_file("script.py", "Python", 600, 0, 0)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 100);
    assert_eq!(lines(file_entry(&report, "script.py")).limit, 500);
}

#[test]
fn a_restriction_overrides_the_default() {
    let yaml = "\
version: 1
default: 500
restrictions:
  tight:
    file: 300
groups:
  rust:
    - language: Rust
rules:
  - where: rust
    apply: tight
";
    let files = [make_file("main.rs", "Rust", 350, 0, 0)];
    let report = run_check(yaml, &files, 100);
    assert_eq!(lines(file_entry(&report, "main.rs")).limit, 300);
}

#[test]
fn a_false_default_leaves_unmatched_languages_uncapped() {
    let yaml = "\
version: 1
default: false
restrictions:
  tight:
    file: 500
groups:
  rust:
    - language: Rust
rules:
  - where: rust
    apply: tight
";
    let files = [
        make_file("main.rs", "Rust", 100, 0, 0),
        make_file("script.py", "Python", 1000, 0, 0),
    ];
    let report = run_check(yaml, &files, 100);
    assert_eq!(report.files.len(), 1);
    assert_eq!(
        file_entry(&report, "main.rs")
            .path
            .file_name()
            .expect("name"),
        "main.rs"
    );
}

#[test]
fn group_paths_match_globs() {
    let yaml = "\
version: 1
default: 2
groups:
  docs:
    - path: \"docs/*.md\"
rules:
  - where: docs
    apply: ignore
";
    let files = [make_file("docs/RESEARCH.md", "Markdown", 300, 0, 0)];
    assert!(run_check(yaml, &files, 100).files.is_empty());
}

#[test]
fn baseline_reports_near_limit_files() {
    let files = [make_file("src/near.rs", "Rust", 450, 0, 0)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 90);
    let gauge = lines(file_entry(&report, "near.rs"));
    assert_eq!((gauge.count, gauge.limit), (450, 500));
    assert_eq!(gauge.baseline_limit, 450);
    assert!(gauge.breached);
}

#[test]
fn baseline_below_the_threshold_is_quiet() {
    let files = [make_file("src/ok.rs", "Rust", 440, 0, 0)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 90);
    assert!(!lines(file_entry(&report, "ok.rs")).breached);
}

#[test]
fn baseline_100_needs_a_strict_breach() {
    let files = [make_file("src/exact.rs", "Rust", 500, 0, 0)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 100);
    assert!(!lines(file_entry(&report, "exact.rs")).breached);
}

#[test]
fn baseline_50_percent() {
    let files = [make_file("src/half.rs", "Rust", 250, 0, 0)];
    let report = run_check("version: 1\ndefault: 500\n", &files, 50);
    let gauge = lines(file_entry(&report, "half.rs"));
    assert_eq!(gauge.baseline_limit, 250);
    assert!(gauge.breached);
}

#[test]
fn a_byte_cap_breaches_under_the_line_cap() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 128, 0, 0);
    file.bytes = 30853;
    let yaml = "\
version: 1
default: false
restrictions:
  essay:
    file: {lines: 142, bytes: 14000}
groups:
  essay:
    - path: CONTRIBUTING.md
rules:
  - where: essay
    apply: essay
";
    let report = run_check(yaml, &[file], 100);
    let entry = file_entry(&report, "CONTRIBUTING.md");
    assert!(!lines(entry).breached);
    let bytes = entry.bytes.expect("byte gauge");
    assert!(bytes.breached);
    assert_eq!((bytes.count, bytes.limit), (30853, 14000));
}

#[test]
fn a_byte_cap_within_the_limit_does_not_breach() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 128, 0, 0);
    file.bytes = 14000;
    let yaml = "\
version: 1
default: false
restrictions:
  essay:
    file: {bytes: 14000}
groups:
  essay:
    - path: CONTRIBUTING.md
rules:
  - where: essay
    apply: essay
";
    assert!(!run_check(yaml, &[file], 100).has_breaches());
}

#[test]
fn a_byte_only_restriction_keeps_the_default_lines() {
    let yaml = "\
version: 1
default:
  file: 200
restrictions:
  essay:
    file:
      bytes: 14000
groups:
  essay:
    - path: CONTRIBUTING.md
rules:
  - where: essay
    apply: essay
";
    let config = config(yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("CONTRIBUTING.md"), "Markdown")
    else {
        panic!("expected effective caps");
    };
    let file = caps.cap("file").expect("file cap");
    assert_eq!(file.lines, Some(200));
    assert_eq!(file.bytes, Some(14000));
}

#[test]
fn a_line_only_restriction_keeps_the_default_bytes() {
    let yaml = "\
version: 1
default:
  file: {lines: 2, bytes: 10000}
restrictions:
  essay:
    file:
      lines: 50
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
";
    let config = config(yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("ESSAY.md"), "Markdown") else {
        panic!("expected effective caps");
    };
    let file = caps.cap("file").expect("file cap");
    assert_eq!(file.lines, Some(50));
    assert_eq!(file.bytes, Some(10000));
}

#[test]
fn baseline_applies_to_a_byte_cap() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 10, 0, 0);
    file.bytes = 900;
    let yaml = "\
version: 1
default: false
restrictions:
  essay:
    file: {bytes: 1000}
groups:
  essay:
    - path: CONTRIBUTING.md
rules:
  - where: essay
    apply: essay
";
    let report = run_check(yaml, &[file], 90);
    let bytes = file_entry(&report, "CONTRIBUTING.md")
        .bytes
        .expect("byte gauge");
    assert_eq!(bytes.baseline_limit, 900);
    assert!(bytes.breached);
}

#[test]
fn a_rule_reaches_an_unlisted_language_without_a_default() {
    let yaml = "\
version: 1
default: false
restrictions:
  docs:
    file:
      bytes: 5
groups:
  docs:
    - path: NOTES.md
rules:
  - where: docs
    apply: docs
";
    let mut file = make_file("NOTES.md", "Markdown", 1, 0, 0);
    file.bytes = 14;
    let report = run_check(yaml, &[file], 100);
    let entry = file_entry(&report, "NOTES.md");
    assert!(entry.lines.is_none());
    assert_eq!(entry.bytes.expect("byte gauge").limit, 5);
}
