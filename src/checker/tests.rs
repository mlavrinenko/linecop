#![allow(clippy::indexing_slicing)]
use super::caps::{Caps, CompiledOverride, effective_caps};
use super::{Gauge, Violation, check, select_count};
use crate::config::{Cap, Config, CountMode, Override, ScopeCaps};
use crate::test_helpers::{make_config, make_file};

fn caps(file: &crate::counter::FileStats, config: &Config) -> Option<Caps> {
    effective_caps(file, config, &CompiledOverride::compile_all(config))
}

fn lines(violation: &Violation) -> Gauge {
    violation.lines.expect("line gauge")
}

fn override_rule(
    pattern: &str,
    limit: Option<u64>,
    max_bytes: Option<u64>,
    exclude: bool,
) -> Override {
    Override {
        pattern: pattern.into(),
        limit,
        max_bytes,
        file: None,
        comment: None,
        comments: None,
        exclude,
    }
}

fn override_with_file(pattern: &str, file: Cap) -> Override {
    Override {
        pattern: pattern.into(),
        limit: None,
        max_bytes: None,
        file: Some(file),
        comment: None,
        comments: None,
        exclude: false,
    }
}

#[test]
fn no_violations_when_within_limits() {
    let files = vec![make_file("src/main.rs", "Rust", 100, 10, 5)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn violation_when_exceeding_limit() {
    let files = vec![make_file("src/big.rs", "Rust", 400, 60, 50)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).count, 510);
    assert_eq!(lines(&violations[0]).limit, 500);
}

#[test]
fn exclude_override_skips_file() {
    let files = vec![make_file("RESEARCH.md", "Markdown", 300, 0, 10)];
    let overrides = vec![override_rule("RESEARCH.md", None, None, true)];
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn limit_override_replaces_language_limit() {
    let files = vec![make_file("src/generated.rs", "Rust", 900, 10, 10)];
    let overrides = vec![override_rule("src/generated.rs", Some(1000), None, false)];
    let config = make_config(&[("Rust", 500)], overrides, CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn code_only_mode() {
    let files = vec![make_file("src/main.rs", "Rust", 400, 60, 50)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Code);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn code_comments_mode() {
    let files = vec![make_file("src/main.rs", "Rust", 400, 60, 50)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::CodeComments);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn code_comments_mode_violation() {
    let files = vec![make_file("src/main.rs", "Rust", 450, 60, 50)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::CodeComments);
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).count, 510);
}

#[test]
fn file_without_matching_language_skipped() {
    let files = vec![make_file("script.py", "Python", 1000, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn override_order_matters() {
    let files = vec![make_file("src/gen.rs", "Rust", 800, 0, 0)];
    let overrides = vec![
        override_rule("src/gen.rs", Some(1000), None, false),
        override_rule("src/*.rs", None, None, true),
    ];
    let config = make_config(&[("Rust", 500)], overrides, CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn select_count_total() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(select_count(&file, CountMode::Total), 18);
}

#[test]
fn select_count_code() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(select_count(&file, CountMode::Code), 10);
}

#[test]
fn select_count_code_comments() {
    let file = make_file("a.rs", "Rust", 10, 5, 3);
    assert_eq!(select_count(&file, CountMode::CodeComments), 15);
}

#[test]
fn effective_caps_with_no_overrides() {
    let file = make_file("src/main.rs", "Rust", 10, 0, 0);
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: Some(500),
            bytes: None,
            comment: None,
            comments: None,
        })
    );
}

#[test]
fn effective_caps_exclude_returns_none() {
    let file = make_file("RESEARCH.md", "Markdown", 10, 0, 0);
    let overrides = vec![override_rule("RESEARCH.md", None, None, true)];
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    assert_eq!(caps(&file, &config), None);
}

#[test]
fn default_limit_applies_to_unlisted_languages() {
    let files = vec![make_file("script.py", "Python", 600, 0, 0)];
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.default_limit = Some(500);
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).limit, 500);
}

#[test]
fn default_limit_overridden_by_language_limit() {
    let files = vec![make_file("main.rs", "Rust", 350, 0, 0)];
    let mut config = make_config(&[("Rust", 300)], vec![], CountMode::Total);
    config.default_limit = Some(500);
    let violations = check(&files, &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).limit, 300);
}

#[test]
fn no_default_limit_skips_unlisted_languages() {
    let files = vec![make_file("script.py", "Python", 1000, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn glob_pattern_matching() {
    let files = vec![make_file("docs/RESEARCH.md", "Markdown", 300, 0, 0)];
    let overrides = vec![override_rule("docs/*.md", None, None, true)];
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn baseline_reports_near_limit_files() {
    let files = vec![make_file("src/near.rs", "Rust", 450, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 90).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).count, 450);
    assert_eq!(lines(&violations[0]).limit, 500);
    assert_eq!(lines(&violations[0]).baseline_limit, 450);
}

#[test]
fn baseline_below_threshold_no_violation() {
    let files = vec![make_file("src/ok.rs", "Rust", 440, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 90).expect("check");
    assert!(violations.is_empty());
}

#[test]
fn baseline_100_backward_compatible() {
    let files = vec![make_file("src/exact.rs", "Rust", 500, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 100).expect("check");
    assert!(violations.is_empty(), "exactly at limit should not violate");
}

#[test]
fn baseline_50_percent() {
    let files = vec![make_file("src/half.rs", "Rust", 250, 0, 0)];
    let config = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    let violations = check(&files, &config, 50).expect("check");
    assert_eq!(violations.len(), 1);
    assert_eq!(lines(&violations[0]).baseline_limit, 250);
}

fn byte_capped(pattern: &str, limit: Option<u64>, max_bytes: u64) -> Vec<Override> {
    vec![override_rule(pattern, limit, Some(max_bytes), false)]
}

#[test]
fn max_bytes_breach_under_line_limit() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 128, 0, 0);
    file.bytes = 30853;
    let overrides = byte_capped("CONTRIBUTING.md", Some(142), 14000);
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    let violations = check(&[file], &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert!(!lines(&violations[0]).breached);
    let bytes = violations[0].bytes.expect("byte gauge");
    assert!(bytes.breached);
    assert_eq!((bytes.count, bytes.limit), (30853, 14000));
}

#[test]
fn max_bytes_within_cap_no_violation() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 128, 0, 0);
    file.bytes = 14000;
    let overrides = byte_capped("CONTRIBUTING.md", None, 14000);
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    assert!(check(&[file], &config, 100).expect("check").is_empty());
}

#[test]
fn max_bytes_only_override_keeps_language_limit() {
    let file = make_file("CONTRIBUTING.md", "Markdown", 10, 0, 0);
    let overrides = byte_capped("CONTRIBUTING.md", None, 14000);
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: Some(200),
            bytes: Some(14000),
            comment: None,
            comments: None,
        })
    );
}

#[test]
fn baseline_applies_to_max_bytes() {
    let mut file = make_file("CONTRIBUTING.md", "Markdown", 10, 0, 0);
    file.bytes = 900;
    let overrides = byte_capped("CONTRIBUTING.md", None, 1000);
    let config = make_config(&[("Markdown", 200)], overrides, CountMode::Total);
    let violations = check(&[file], &config, 90).expect("check");
    assert_eq!(violations.len(), 1);
    let bytes = violations[0].bytes.expect("byte gauge");
    assert_eq!(bytes.baseline_limit, 900);
    assert!(bytes.breached);
}

#[test]
fn no_override_reaches_outside_the_config_directory() {
    let file = make_file("src/gen.rs", "Rust", 10, 0, 0);
    let overrides = vec![override_rule("src/gen.rs", None, None, true)];
    let mut config = make_config(&[("Rust", 5)], overrides, CountMode::Total);
    config.base_dir = Some("/nonexistent/repo".into());
    let lines = caps(&file, &config).and_then(|caps| caps.lines);
    assert_eq!(lines, Some(5));
}

#[test]
fn effective_caps_include_a_language_byte_cap() {
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.limits.insert(
        "Markdown".to_owned(),
        ScopeCaps {
            file: Some(Cap::bytes(100)),
            ..ScopeCaps::default()
        },
    );
    let file = make_file("README.md", "Markdown", 10, 0, 0);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: None,
            bytes: Some(100),
            comment: None,
            comments: None,
        })
    );
}

#[test]
fn override_file_lines_keeps_the_language_bytes() {
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.limits.insert(
        "Markdown".to_owned(),
        ScopeCaps {
            file: Some(Cap::new(Some(200), Some(100))),
            ..ScopeCaps::default()
        },
    );
    config.overrides = vec![override_with_file("ESSAY.md", Cap::lines(50))];
    let file = make_file("ESSAY.md", "Markdown", 10, 0, 0);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: Some(50),
            bytes: Some(100),
            comment: None,
            comments: None,
        })
    );
}

#[test]
fn override_file_bytes_keeps_the_language_lines() {
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.limits.insert(
        "Markdown".to_owned(),
        ScopeCaps {
            file: Some(Cap::new(Some(2), Some(10000))),
            ..ScopeCaps::default()
        },
    );
    config.overrides = vec![override_with_file("ESSAY.md", Cap::bytes(200))];
    let file = make_file("ESSAY.md", "Markdown", 10, 0, 0);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: Some(2),
            bytes: Some(200),
            comment: None,
            comments: None,
        })
    );
}

#[test]
fn default_limit_skips_a_language_that_names_another_scope() {
    let mut config = make_config(&[], vec![], CountMode::Total);
    config.default_limit = Some(500);
    config.limits.insert(
        "Rust".to_owned(),
        ScopeCaps {
            comment: Some(Cap::lines(3)),
            ..ScopeCaps::default()
        },
    );
    let file = make_file("main.rs", "Rust", 1000, 0, 0);
    assert_eq!(
        caps(&file, &config),
        Some(Caps {
            lines: None,
            bytes: None,
            comment: Some(Cap::lines(3)),
            comments: None,
        }),
        "a `comment`-only entry does not inherit the fallback file cap"
    );
}
