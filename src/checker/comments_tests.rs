#![allow(clippy::indexing_slicing)]

use std::path::Path;

use super::{CheckReport, ScopeGauge, check};
use crate::config::{Cap, Resolution, Resolver};
use crate::counter::FileStats;
use crate::test_helpers::{config, make_file};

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
    report.files[0].scopes.first().expect("scope gauge")
}

#[test]
fn comments_under_the_cap_pass() {
    let files = [make_file("main.rs", "Rust", 10, 3, 0)];
    assert!(!run_check(&rust("comment-lines: 3"), &files, 100).has_breaches());
}

#[test]
fn comments_over_the_cap_report_a_scope_gauge() {
    let files = [make_file("main.rs", "Rust", 10, 4, 0)];
    let report = run_check(&rust("comment-lines: 3"), &files, 100);
    assert_eq!(report.files.len(), 1);
    assert!(report.files[0].lines.is_none(), "no file line cap applies");
    let gauge = scope_gauge(&report);
    assert_eq!(gauge.scope, "comment-lines");
    assert_eq!(gauge.message, "too many comment lines");
    let lines = gauge.lines.expect("line gauge");
    assert_eq!((lines.count, lines.limit), (4, 3));
    assert!(lines.breached);
}

#[test]
fn comments_are_independent_of_the_count_mode() {
    let files = [make_file("main.rs", "Rust", 10, 4, 0)];
    let yaml = format!("count: code\n{}", rust("comment-lines: 3"));
    assert!(run_check(&yaml, &files, 100).has_breaches());
}

#[test]
fn a_restriction_comment_cap_wins_over_an_earlier_one() {
    let files = [make_file("gen.rs", "Rust", 10, 4, 0)];
    let yaml = "\
version: 1
default: false
restrictions:
  base:
    comment-lines: 3
  generated:
    comment-lines: 10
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
    assert!(!run_check(yaml, &files, 100).has_breaches());
}

#[test]
fn a_comments_only_restriction_reaches_an_unlisted_language() {
    let files = [make_file("script.py", "Python", 10, 2, 0)];
    let report = run_check(&policy("*.py", "comment-lines: 1"), &files, 100);
    assert_eq!(scope_gauge(&report).lines.expect("line gauge").count, 2);
}

#[test]
fn literate_languages_with_a_comments_cap_are_errors() {
    let cases = [
        ("Markdown", "README.md"),
        ("MDX", "README.mdx"),
        ("Plain Text", "NOTES.txt"),
    ];
    for (language, path) in cases {
        let files = [make_file(path, language, 10, 10, 0)];
        let yaml = format!(
            "version: 1\ndefault: false\nrestrictions:\n  policy:\n    comment-lines: 5\ngroups:\n  files:\n    - language: {language:?}\nrules:\n  - where: files\n    apply: policy\n"
        );
        let config = config(&yaml);
        let resolver = Resolver::new(&config).expect("resolver");
        let err =
            check(&files, &resolver, 100).expect_err("a literate language rejects a comments cap");
        let message = format!("{err:#}");
        assert!(message.contains("literate"), "{language}: {message}");
        assert!(message.contains(language), "{language}: {message}");
        assert!(message.contains("comment-lines"), "{language}: {message}");
    }
}

#[test]
fn a_literate_restriction_is_an_error() {
    let files = [make_file("docs/guide.md", "Markdown", 10, 10, 0)];
    let config = config(&policy("docs/*.md", "comment-lines: 30"));
    let resolver = Resolver::new(&config).expect("resolver");
    let err = check(&files, &resolver, 100).expect_err("literate restriction");
    let message = format!("{err:#}");
    assert!(message.contains("literate"), "{message}");
    assert!(message.contains("Markdown"), "{message}");
    assert!(message.contains("docs/guide.md"), "{message}");
}

#[test]
fn baseline_applies_to_comments() {
    let files = [make_file("main.rs", "Rust", 10, 8, 0)];
    let report = run_check(&rust("comment-lines: 10"), &files, 80);
    let gauge = scope_gauge(&report);
    let lines = gauge.lines.expect("line gauge");
    assert_eq!(lines.baseline_limit, 8);
    assert!(lines.breached);
}

#[test]
fn baseline_100_needs_a_strict_breach() {
    let files = [make_file("main.rs", "Rust", 10, 8, 0)];
    assert!(!run_check(&rust("comment-lines: 8"), &files, 100).has_breaches());
}

#[test]
fn a_custom_comments_message_reaches_the_gauge() {
    let files = [make_file("main.rs", "Rust", 10, 4, 0)];
    let yaml = format!(
        "{}scopes:\n  comment-lines:\n    message: fewer comments\n",
        rust("comment-lines: 3")
    );
    let report = run_check(&yaml, &files, 100);
    assert_eq!(scope_gauge(&report).message, "fewer comments");
}

#[test]
fn effective_caps_carry_the_comment_lines_cap() {
    let config = config(&rust("comment-lines: 3"));
    let resolver = Resolver::new(&config).expect("resolver");
    let Resolution::Capped(caps) = resolver.resolve(Path::new("main.rs"), "Rust") else {
        panic!("expected effective caps");
    };
    assert_eq!(caps.cap("comment-lines"), Some(&Cap::lines(3)));
    assert!(caps.cap("comment-block").is_none());
}
