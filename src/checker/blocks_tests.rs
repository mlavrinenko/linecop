#![allow(clippy::indexing_slicing)]

use std::path::Path;

use super::caps::CompiledOverride;
use super::{ScopeGauge, Violation, check, effective_caps};
use crate::config::{Cap, Config, CountMode, Gap, Override, Per, Scope};
use crate::counter::FileStats;
use crate::test_helpers::{make_config, make_file};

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

fn with_comment(mut config: Config, language: &str, cap: Cap) -> Config {
    config
        .limits
        .entry(language.to_owned())
        .or_default()
        .comment = Some(cap);
    config
}

fn comment_override(pattern: &str, cap: Cap) -> Override {
    Override {
        pattern: pattern.into(),
        limit: None,
        max_bytes: None,
        file: None,
        comment: Some(cap),
        comments: None,
        exclude: false,
    }
}

fn scope_gauges(violations: &[Violation]) -> &[ScopeGauge] {
    &violations[0].scopes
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(3),
    );
    assert!(check(&[file], &config, 100).expect("check").is_empty());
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(1),
    );
    let violations = check(&[file], &config, 100).expect("check");
    assert_eq!(violations.len(), 1);
    assert!(violations[0].lines.is_none(), "no file line cap applies");
    let scope = &scope_gauges(&violations)[0];
    assert_eq!(scope.scope, "comment");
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::bytes(5),
    );
    let violations = check(&[file], &config, 100).expect("check");
    let scope = &scope_gauges(&violations)[0];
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::new(Some(10), Some(5)),
    );
    let violations = check(&[file], &config, 100).expect("check");
    let scope = &scope_gauges(&violations)[0];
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::new(Some(0), Some(5)),
    );
    let violations = check(&[file], &config, 100).expect("check");
    let scopes = scope_gauges(&violations);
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(1),
    );
    let violations = check(&[file], &config, 100).expect("check");
    let scopes = scope_gauges(&violations);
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

    let merged = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(0),
    );
    let violations = check(std::slice::from_ref(&file), &merged, 100).expect("check");
    let scopes = scope_gauges(&violations);
    assert_eq!(scopes.len(), 1);
    assert_eq!((scopes[0].start, scopes[0].end), (Some(1), Some(3)));

    let mut split = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(0),
    );
    split.scopes.insert(
        "comment".to_owned(),
        Scope {
            gap: Some(Gap::Max(0)),
            ..Scope::default()
        },
    );
    let violations = check(&[file], &split, 100).expect("check");
    let scopes = scope_gauges(&violations);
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(5),
    );
    let violations = check(&[file], &config, 80).expect("check");
    let gauge = scope_gauges(&violations)[0].lines.expect("line gauge");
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
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::bytes(16),
    );
    let violations = check(&[file], &config, 80).expect("check");
    let gauge = scope_gauges(&violations)[0].bytes.expect("byte gauge");
    assert_eq!((gauge.count, gauge.limit), (13, 16));
    assert_eq!(gauge.baseline_limit, 12);
    assert!(gauge.breached);
}

#[test]
fn an_override_comment_cap_wins_over_the_language_cap() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "gen.rs",
        "Rust",
        "// one\n// two\nfn gen() {}\n",
    );
    let mut config = with_comment(
        make_config(
            &[],
            vec![comment_override("gen.rs", Cap::lines(5))],
            CountMode::Total,
        ),
        "Rust",
        Cap::lines(1),
    );
    config.base_dir = Some(dir.path().canonicalize().expect("canonical tempdir"));
    config.limits.entry("Rust".to_owned()).or_default().file = Some(Cap::lines(500));
    assert!(check(&[file], &config, 100).expect("check").is_empty());
}

#[test]
fn an_override_comment_cap_keeps_the_language_byte_cap() {
    let file = make_file("gen.rs", "Rust", 10, 0, 0);
    let config = with_comment(
        make_config(
            &[],
            vec![comment_override("gen.rs", Cap::lines(5))],
            CountMode::Total,
        ),
        "Rust",
        Cap::new(Some(10), Some(100)),
    );
    let caps =
        effective_caps(&file, &config, &CompiledOverride::compile_all(&config)).expect("caps");
    assert_eq!(caps.comment, Some(Cap::new(Some(5), Some(100))));
}

#[test]
fn a_file_wide_comment_scope_aggregates_the_blocks() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = file_with_source(
        dir.path(),
        "main.rs",
        "Rust",
        "// one\n// two\nfn a() {}\n// three\n// four\nfn b() {}\n",
    );
    let mut config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(3),
    );
    config.scopes.insert(
        "comment".to_owned(),
        Scope {
            per: Some(Per::File),
            ..Scope::default()
        },
    );
    let violations = check(&[file], &config, 100).expect("check");
    let scope = &scope_gauges(&violations)[0];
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
    let mut config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(1),
    );
    config.scopes.insert(
        "comment".to_owned(),
        Scope {
            message: Some("keep blocks short".to_owned()),
            ..Scope::default()
        },
    );
    let violations = check(&[file], &config, 100).expect("check");
    assert_eq!(scope_gauges(&violations)[0].message, "keep blocks short");
}

#[test]
fn a_comment_cap_on_an_unsupported_language_is_an_error() {
    let file = make_file("data.json", "JSON", 3, 0, 0);
    let config = make_config(
        &[("Rust", 500)],
        vec![comment_override("*.json", Cap::lines(2))],
        CountMode::Total,
    );
    let err = check(&[file], &config, 100).expect_err("JSON has no comment grammar");
    let message = format!("{err:#}");
    assert!(message.contains("JSON"), "{message}");
    assert!(message.contains("comment"), "{message}");
    assert!(message.contains("data.json"), "{message}");
    assert!(message.contains("comment-cap table"), "{message}");
}

#[test]
fn extraction_runs_only_when_a_comment_cap_applies() {
    let file = make_file("missing.rs", "Rust", 1, 0, 0);
    let file_only = make_config(&[("Rust", 500)], vec![], CountMode::Total);
    assert!(
        check(std::slice::from_ref(&file), &file_only, 100)
            .expect("no extractor runs")
            .is_empty()
    );

    let with_block = with_comment(file_only, "Rust", Cap::lines(2));
    let err = check(&[file], &with_block, 100).expect_err("the extractor reads the file");
    assert!(format!("{err:#}").contains("failed to read"), "{err:#}");
}

#[test]
fn effective_caps_carry_the_language_comment_cap() {
    let file = make_file("main.rs", "Rust", 10, 0, 0);
    let config = with_comment(
        make_config(&[], vec![], CountMode::Total),
        "Rust",
        Cap::lines(3),
    );
    let caps =
        effective_caps(&file, &config, &CompiledOverride::compile_all(&config)).expect("caps");
    assert_eq!(caps.comment, Some(Cap::lines(3)));
    assert_eq!(caps.comments, None);
}
