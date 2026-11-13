#![allow(clippy::indexing_slicing)]

use std::path::Path;

use super::{CheckReport, ScopeGauge, check};
use crate::config::{Cap, Resolution, Resolver};
use crate::counter::FileStats;
use crate::test_helpers::{config, make_file};

/// Writes `source` into `dir` and returns a `FileStats` pointing at it.
/// Counts other than bytes are left at zero: these tests cap comment blocks,
/// which the extractor reads from the file itself.
fn file_with_source(dir: &Path, name: &str, language: &str, source: &str) -> FileStats {
    let path = dir.join(name);
    std::fs::write(&path, source).expect("write source");
    FileStats {
        path,
        language: language.to_owned(),
        total: 0,
        code: 0,
        comments: 0,
        blanks: 0,
        bytes: u64::try_from(source.len()).expect("source length"),
    }
}

/// A v1 config applying `caps` to files matching `pattern`.
fn policy(pattern: &str, caps: &str) -> String {
    format!(
        "version: 1\ndefault: false\nrestrictions:\n  policy:\n    {caps}\ngroups:\n  files:\n    - path: {pattern:?}\nrules:\n  - where: files\n    apply: policy\n"
    )
}

/// A v1 config applying `caps` to Rust files.
fn rust(caps: &str) -> String {
    policy("*.rs", caps)
}

fn run_check(yaml: &str, files: &[FileStats], baseline: u8) -> CheckReport {
    let config = config(yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    check(files, &resolver, baseline).expect("check")
}

fn scope_gauge(report: &CheckReport) -> &ScopeGauge {
    &report.files[0].scopes[0]
}

#[test]
fn a_block_under_the_cap_passes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\nfn main() {}\n",
    );
    assert!(!run_check(&rust("comment-block: 3"), &[file], 100).has_breaches());
}

#[test]
fn a_long_block_reports_its_line_range() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\n// three\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: 1"), &[file], 100);
    assert_eq!(report.files.len(), 1);
    assert!(report.files[0].lines.is_none(), "no file line cap applies");
    let scope = scope_gauge(&report);
    assert_eq!(scope.scope, "comment-block");
    assert_eq!(scope.message, "comment block is too long");
    assert_eq!((scope.start, scope.end), (Some(1), Some(3)));
    let gauge = scope.lines.expect("line gauge");
    assert_eq!((gauge.count, gauge.limit), (3, 1));
    assert!(gauge.breached);
    assert!(scope.bytes.is_none(), "no byte cap applies");
}

#[test]
fn a_byte_only_cap_reports_the_block_bytes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// 0123456789\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: {bytes: 5}"), &[file], 100);
    let scope = scope_gauge(&report);
    assert!(scope.lines.is_none(), "no line cap applies");
    assert_eq!((scope.start, scope.end), (Some(1), Some(1)));
    let gauge = scope.bytes.expect("byte gauge");
    assert_eq!((gauge.count, gauge.limit), (13, 5));
    assert!(gauge.breached);
}

#[test]
fn a_block_breaches_when_either_metric_is_over() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// 0123456789\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: {lines: 10, bytes: 5}"), &[file], 100);
    let scope = scope_gauge(&report);
    let lines = scope.lines.expect("line gauge");
    assert_eq!((lines.count, lines.breached), (1, false));
    let bytes = scope.bytes.expect("byte gauge");
    assert_eq!((bytes.count, bytes.breached), (13, true));
}

#[test]
fn both_metrics_can_breach_one_block() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// 0123456789\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: {lines: 0, bytes: 5}"), &[file], 100);
    let scopes = &report.files[0].scopes;
    assert_eq!(scopes.len(), 1, "one gauge for the block");
    let lines = scopes[0].lines.expect("line gauge");
    assert_eq!((lines.count, lines.limit), (1, 0));
    assert!(lines.breached);
    let bytes = scopes[0].bytes.expect("byte gauge");
    assert_eq!((bytes.count, bytes.limit), (13, 5));
    assert!(bytes.breached);
}

#[test]
fn two_breaching_blocks_report_two_gauges() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
    );
    let report = run_check(&rust("comment-block: 1"), &[file], 100);
    let scopes = &report.files[0].scopes;
    assert_eq!(scopes.len(), 2);
    assert_eq!(
        (scopes[0].start, scopes[0].end),
        (Some(1), Some(2)),
        "first block"
    );
    assert_eq!(
        (scopes[1].start, scopes[1].end),
        (Some(4), Some(5)),
        "second block"
    );
}

#[test]
fn the_scope_gap_merges_or_splits_blocks() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n\n// two\nfn main() {}\n",
    );

    let merged = rust("comment-block: 0");
    let report = run_check(&merged, std::slice::from_ref(&file), 100);
    let scopes = &report.files[0].scopes;
    assert_eq!(scopes.len(), 1);
    assert_eq!((scopes[0].start, scopes[0].end), (Some(1), Some(3)));

    let split = format!(
        "{}scopes:\n  comment-block:\n    gap: 0\n",
        rust("comment-block: 0")
    );
    let report = run_check(&split, &[file], 100);
    let scopes = &report.files[0].scopes;
    assert_eq!(scopes.len(), 2);
    assert_eq!((scopes[0].start, scopes[0].end), (Some(1), Some(1)));
    assert_eq!((scopes[1].start, scopes[1].end), (Some(3), Some(3)));
}

#[test]
fn baseline_applies_to_block_line_caps() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\n// three\n// four\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: 5"), &[file], 80);
    let gauge = scope_gauge(&report).lines.expect("line gauge");
    assert_eq!((gauge.count, gauge.limit), (4, 5));
    assert_eq!(gauge.baseline_limit, 4);
    assert!(gauge.breached);
}

#[test]
fn baseline_applies_to_block_byte_caps() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// 0123456789\nfn main() {}\n",
    );
    let report = run_check(&rust("comment-block: {bytes: 16}"), &[file], 80);
    let gauge = scope_gauge(&report).bytes.expect("byte gauge");
    assert_eq!((gauge.count, gauge.limit), (13, 16));
    assert_eq!(gauge.baseline_limit, 12);
    assert!(gauge.breached);
}

#[test]
fn a_restriction_comment_cap_wins_over_an_earlier_one() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "gen.rs",
        "Rust",
        "// one\n// two\nfn gen() {}\n",
    );
    let yaml = "\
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
    - path: gen.rs
rules:
  - where: rust
    apply: base
  - where: generated
    apply: generated
";
    assert!(!run_check(yaml, &[file], 100).has_breaches());
}

#[test]
fn a_restriction_keeps_the_earlier_byte_cap() {
    let yaml = "\
version: 1
default: false
restrictions:
  base:
    comment-block: {lines: 10, bytes: 100}
  tight:
    comment-block:
      lines: 5
groups:
  rust:
    - path: \"*.rs\"
  main:
    - path: main.rs
rules:
  - where: rust
    apply: base
  - where: main
    apply: tight
";
    let config = config(yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("main.rs"), "Rust") else {
        panic!("expected effective caps");
    };
    assert_eq!(
        caps.cap("comment-block"),
        Some(&Cap::new(Some(5), Some(100)))
    );
}

#[test]
fn a_file_wide_comment_scope_aggregates_the_blocks() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
    );
    file.comments = 4;
    let report = run_check(&rust("comment-lines: 3"), &[file], 100);
    let scope = scope_gauge(&report);
    assert_eq!((scope.start, scope.end), (None, None));
    assert_eq!(scope.message, "too many comment lines");
    let gauge = scope.lines.expect("line gauge");
    assert_eq!((gauge.count, gauge.limit), (4, 3));
    assert!(gauge.breached);
}

#[test]
fn a_custom_comment_message_reaches_the_gauge() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\nfn main() {}\n",
    );
    let yaml = format!(
        "{}scopes:\n  comment-block:\n    message: keep blocks short\n",
        rust("comment-block: 1")
    );
    let report = run_check(&yaml, &[file], 100);
    assert_eq!(scope_gauge(&report).message, "keep blocks short");
}

#[test]
fn a_comment_cap_on_an_unsupported_language_is_an_error() {
    let file = make_file("data.json", "JSON", 3, 0, 0);
    let yaml = policy("*.json", "comment-block: 2");
    let config = config(&yaml);
    let resolver = Resolver::new(&config).expect("resolver");
    let err = check(&[file], &resolver, 100).expect_err("JSON has no comment grammar");
    let message = format!("{err:#}");
    assert!(message.contains("JSON"), "{message}");
    assert!(message.contains("comment-block"), "{message}");
    assert!(message.contains("data.json"), "{message}");
    assert!(message.contains("comment-cap table"), "{message}");
}

#[test]
fn extraction_runs_only_when_a_comment_cap_applies() {
    let file = make_file("missing.rs", "Rust", 1, 0, 0);
    let file_only = "version: 1\ndefault: 500\n";
    assert!(
        !run_check(file_only, std::slice::from_ref(&file), 100).has_breaches(),
        "no extractor runs"
    );

    let with_block = rust("comment-block: 2");
    let config = config(&with_block);
    let resolver = Resolver::new(&config).expect("resolver");
    let err = check(&[file], &resolver, 100).expect_err("the extractor reads the file");
    assert!(format!("{err:#}").contains("failed to read"), "{err:#}");
}

#[test]
fn effective_caps_carry_the_comment_cap() {
    let config = config(&rust("comment-block: 3"));
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("main.rs"), "Rust") else {
        panic!("expected effective caps");
    };
    assert_eq!(caps.cap("comment-block"), Some(&Cap::lines(3)));
    assert!(caps.cap("comment-lines").is_none());
}
