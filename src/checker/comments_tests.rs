#![allow(clippy::indexing_slicing)]
use super::caps::{Caps, CompiledOverride, effective_caps};
use super::{ScopeGauge, Violation, check};
use crate::config::{Cap, Config, CountMode, Override, Per, Scope};
use crate::test_helpers::{make_config, make_file};

fn with_comments(mut config: Config, language: &str, limit: u64) -> Config {
    config
        .limits
        .entry(language.to_owned())
        .or_default()
        .comments = Some(Cap::lines(limit));
    config
}

fn comments_override(pattern: &str, limit: u64) -> Override {
    Override {
        pattern: pattern.into(),
        limit: None,
        max_bytes: None,
        file: None,
        comment: None,
        comments: Some(Cap::lines(limit)),
        exclude: false,
    }
}

fn scope_gauge(violation: &Violation) -> &ScopeGauge {
    violation.scopes.first().expect("scope gauge")
}

#[test]
fn comments_under_the_cap_pass() {
    let files = vec![make_file("main.rs", "Rust", 10, 3, 0)];
    let config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 3);
    assert!(check(&files, &config, 100).expect("check").is_empty());
}

#[test]
fn comments_over_the_cap_report_a_scope_gauge() {
    let files = vec![make_file("main.rs", "Rust", 10, 4, 0)];
    let config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 3);
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert!(violations[0].lines.is_none(), "no file line cap applies");
    let gauge = scope_gauge(&violations[0]);
    assert_eq!(gauge.scope, "comments");
    assert_eq!(gauge.message, "too many comment lines");
    let lines = gauge.lines.expect("line gauge");
    assert_eq!((lines.count, lines.limit), (4, 3));
    assert!(lines.breached);
}

#[test]
fn comments_are_independent_of_count_mode() {
    let files = vec![make_file("main.rs", "Rust", 10, 4, 0)];
    let config = with_comments(make_config(&[], vec![], CountMode::Code), "Rust", 3);
    assert_eq!(check(&files, &config, 100).expect("check").len(), 1);
}

#[test]
fn an_override_comments_cap_wins_over_the_language_cap() {
    let files = vec![make_file("gen.rs", "Rust", 10, 4, 0)];
    let mut config = with_comments(
        make_config(&[("Rust", 500)], vec![], CountMode::Total),
        "Rust",
        3,
    );
    config.overrides = vec![comments_override("gen.rs", 10)];
    assert!(check(&files, &config, 100).expect("check").is_empty());
}

#[test]
fn a_comments_only_override_reaches_an_unlisted_language() {
    let files = vec![make_file("script.py", "Python", 10, 2, 0)];
    let config = make_config(
        &[("Rust", 500)],
        vec![comments_override("*.py", 1)],
        CountMode::Total,
    );
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(
        scope_gauge(&violations[0]).lines.expect("line gauge").count,
        2
    );
}

#[test]
fn literate_languages_with_a_comments_cap_are_errors() {
    let cases = [
        ("Markdown", "README.md"),
        ("MDX", "README.mdx"),
        ("Plain Text", "NOTES.txt"),
    ];
    for (language, path) in cases {
        let files = vec![make_file(path, language, 10, 10, 0)];
        let config = with_comments(make_config(&[], vec![], CountMode::Total), language, 5);
        let err =
            check(&files, &config, 100).expect_err("a literate language rejects a comments cap");
        let message = format!("{err:#}");
        assert!(message.contains("literate"), "{language}: {message}");
        assert!(message.contains(language), "{language}: {message}");
        assert!(message.contains("comments"), "{language}: {message}");
    }
}

#[test]
fn a_literate_override_cap_is_an_error() {
    let files = vec![make_file("docs/guide.md", "Markdown", 10, 10, 0)];
    let config = make_config(
        &[("Rust", 500)],
        vec![comments_override("docs/*.md", 30)],
        CountMode::Total,
    );
    let err = check(&files, &config, 100).expect_err("literate override");
    let message = format!("{err:#}");
    assert!(message.contains("literate"), "{message}");
    assert!(message.contains("Markdown"), "{message}");
    assert!(message.contains("docs/guide.md"), "{message}");
}

#[test]
fn a_comments_cap_moved_to_blocks_is_rejected() {
    let files = vec![make_file("main.rs", "Rust", 10, 10, 0)];
    let mut config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 5);
    config.scopes.insert(
        "comments".to_owned(),
        Scope {
            per: Some(Per::Block),
            ..Scope::default()
        },
    );
    let err = check(&files, &config, 100).expect_err("block comments scope is rejected");
    let message = format!("{err:#}");
    assert!(message.contains("`comments`"), "{message}");
    assert!(message.contains("per: block"), "{message}");
    assert!(message.contains("Rust"), "{message}");
    assert!(
        message.contains("`comments` scope measures comment lines per file"),
        "{message}"
    );
    assert!(
        message.contains("`comment` scope measures blocks"),
        "{message}"
    );
}

#[test]
fn a_byte_only_comments_cap_moved_to_blocks_is_rejected() {
    let files = vec![make_file("main.rs", "Rust", 10, 10, 0)];
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.limits.entry("Rust".to_owned()).or_default().comments = Some(Cap::bytes(100));
    config.scopes.insert(
        "comments".to_owned(),
        Scope {
            per: Some(Per::Block),
            ..Scope::default()
        },
    );
    let err = check(&files, &config, 100).expect_err("a byte cap is still a comments cap");
    assert!(format!("{err:#}").contains("per: block"));
}

#[test]
fn baseline_applies_to_comments() {
    let files = vec![make_file("main.rs", "Rust", 10, 8, 0)];
    let config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 10);
    let violations = check(&files, &config, 80).expect("check");
    assert_eq!(violations.len(), 1);
    let gauge = scope_gauge(&violations[0]);
    let lines = gauge.lines.expect("line gauge");
    assert_eq!(lines.baseline_limit, 8);
    assert!(lines.breached);
}

#[test]
fn baseline_100_needs_a_strict_breach() {
    let files = vec![make_file("main.rs", "Rust", 10, 8, 0)];
    let config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 8);
    assert!(check(&files, &config, 100).expect("check").is_empty());
}

#[test]
fn a_custom_comments_message_reaches_the_gauge() {
    let files = vec![make_file("main.rs", "Rust", 10, 4, 0)];
    let mut config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 3);
    config.scopes.insert(
        "comments".to_owned(),
        Scope {
            message: Some("fewer comments".to_owned()),
            ..Scope::default()
        },
    );
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(scope_gauge(&violations[0]).message, "fewer comments");
}

#[test]
fn effective_caps_carry_the_language_comments_cap() {
    let file = make_file("main.rs", "Rust", 10, 4, 0);
    let config = with_comments(make_config(&[], vec![], CountMode::Total), "Rust", 3);
    assert_eq!(
        effective_caps(&file, &config, &CompiledOverride::compile_all(&config)),
        Some(Caps {
            lines: None,
            bytes: None,
            comment: None,
            comments: Some(Cap::lines(3)),
        })
    );
}
