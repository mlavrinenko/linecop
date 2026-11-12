#![allow(clippy::indexing_slicing)]

use std::io::Write;
use std::path::PathBuf;

use super::{Cap, Config, CountMode, Gap, Override, Per, ScopeCaps, load, validate};

fn parse(yaml: &str) -> Config {
    serde_yml::from_str(yaml).expect("parse")
}

fn load_yaml(yaml: &str) -> anyhow::Result<Config> {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(".linecop.yaml");
    std::fs::write(&path, yaml).expect("write");
    load(&path)
}

fn error(yaml: &str) -> String {
    format!("{:#}", load_yaml(yaml).expect_err("should be rejected"))
}

#[test]
fn parse_valid_config() {
    let yaml = r#"
count_mode: code
limits:
  Rust: 500
  Markdown: 200
overrides:
  - pattern: "RESEARCH.md"
    exclude: true
  - pattern: "src/generated_*.rs"
    limit: 1000
"#;
    let config = parse(yaml);
    assert_eq!(config.count_mode, CountMode::Code);
    assert_eq!(config.limits.len(), 2);
    assert_eq!(config.overrides.len(), 2);
    validate(&config).expect("valid");
}

#[test]
fn parse_minimal_config() {
    let yaml = "limits:\n  Rust: 500\n";
    let config = parse(yaml);
    assert_eq!(config.count_mode, CountMode::Total);
    assert!(config.overrides.is_empty());
    validate(&config).expect("valid");
}

#[test]
fn limits_scalar_is_the_file_line_cap() {
    let config = parse("limits:\n  Rust: 500\n");
    let caps = config.limits.get("Rust").expect("Rust");
    assert_eq!(caps.file, Some(Cap::lines(500)));
    assert_eq!(caps.comment, None);
    assert_eq!(caps.comments, None);
}

#[test]
fn limits_scope_map_parses_each_scope() {
    let yaml = r"
limits:
  Rust:
    file:
      lines: 500
      bytes: 20000
    comment: 3
    comments:
      lines: 30
";
    let config = parse(yaml);
    let caps = config.limits.get("Rust").expect("Rust");
    assert_eq!(caps.file, Some(Cap::new(Some(500), Some(20000))));
    assert_eq!(caps.comment, Some(Cap::lines(3)));
    assert_eq!(caps.comments, Some(Cap::lines(30)));
    validate(&config).expect("valid");
}

#[test]
fn limits_file_bytes_is_the_language_byte_cap() {
    let config = parse("limits:\n  Markdown:\n    file:\n      bytes: 14000\n");
    assert_eq!(
        config.base_file_cap("Markdown"),
        Cap::bytes(14000),
        "a byte-only language cap survives with no line cap"
    );
}

#[test]
fn unknown_language_rejected() {
    let yaml = "limits:\n  FakeLang: 100\n";
    let config = parse(yaml);
    let err = validate(&config).expect_err("should reject unknown language");
    assert!(err.to_string().contains("unknown language"));
}

#[test]
fn override_without_cap_or_exclude_rejected() {
    let yaml = r#"
limits:
  Rust: 500
overrides:
  - pattern: "*.rs"
"#;
    let config = parse(yaml);
    let err = validate(&config).expect_err("should reject override without a cap");
    assert!(err.to_string().contains("must set a cap"));
}

#[test]
fn override_with_only_max_bytes_accepted() {
    let yaml = r#"
limits:
  Markdown: 200
overrides:
  - pattern: "./CONTRIBUTING.md"
    max_bytes: 14000
"#;
    let config = parse(yaml);
    let ovr = config.overrides.first().expect("override");
    assert_eq!(ovr.max_bytes, Some(14000));
    assert_eq!(ovr.file_cap(), Cap::bytes(14000));
    validate(&config).expect("valid");
}

#[test]
fn scalar_aliases_fold_into_the_file_cap() {
    let yaml = r#"
limits:
  Rust: 500
overrides:
  - pattern: "*.rs"
    limit: 10
    max_bytes: 20
"#;
    let config = parse(yaml);
    let ovr = config.overrides.first().expect("override");
    assert_eq!(ovr.file_cap(), Cap::new(Some(10), Some(20)));
    validate(&config).expect("valid");
}

#[test]
fn a_file_scope_keeps_the_fields_the_alias_does_not_set() {
    let yaml = r#"
limits:
  Rust: 500
overrides:
  - pattern: "*.rs"
    limit: 10
    file:
      bytes: 20
"#;
    let config = parse(yaml);
    let ovr = config.overrides.first().expect("override");
    assert_eq!(ovr.file_cap(), Cap::new(Some(10), Some(20)));
    validate(&config).expect("valid");
}

#[test]
fn has_any_cap_covers_each_scope() {
    let cases = [
        ("file: 3\n", Cap::lines(3)),
        ("comment: 3\n", Cap::default()),
        ("comments: 3\n", Cap::default()),
    ];
    for (field, file_cap) in cases {
        let yaml = format!("limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    {field}");
        let config = parse(&yaml);
        let ovr = config.overrides.first().expect("override");
        assert!(ovr.has_any_cap(), "{field}");
        assert_eq!(ovr.file_cap(), file_cap, "{field}");
    }
}

#[test]
fn exclude_only_override_has_no_cap() {
    let ovr = Override {
        pattern: "*.md".into(),
        limit: None,
        max_bytes: None,
        file: None,
        comment: None,
        comments: None,
        exclude: true,
    };
    assert!(!ovr.has_any_cap());
    assert!(ovr.exclude);
}

#[test]
fn invalid_glob_pattern_rejected() {
    let yaml = r#"
limits:
  Rust: 500
overrides:
  - pattern: "[z-a]"
    exclude: true
"#;
    let config = parse(yaml);
    let err = validate(&config).expect_err("should reject invalid glob");
    assert!(err.to_string().contains("invalid pattern"));
}

#[test]
fn deny_unknown_fields() {
    let yaml = "limits:\n  Rust: 500\nunknown_field: true\n";
    let result = serde_yml::from_str::<Config>(yaml);
    assert!(result.is_err());
}

#[test]
fn load_from_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(".linecop.yaml");
    let mut file = std::fs::File::create(&path).expect("create");
    write!(file, "limits:\n  Rust: 500\n").expect("write");
    let config = load(&path).expect("load");
    assert_eq!(
        config.limits.get("Rust").and_then(|caps| caps.file),
        Some(Cap::lines(500))
    );
}

#[test]
fn load_missing_file() {
    let result = load(std::path::Path::new("/nonexistent/.linecop.yaml"));
    assert!(result.is_err());
}

/// The `base_dir` of a `.config/linecop.yaml` holding `head`, and the
/// canonical repo directory above it.
fn base_dir_under_dot_config(head: &str) -> (Option<PathBuf>, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(".config/linecop.yaml");
    std::fs::create_dir(dir.path().join(".config")).expect("mkdir");
    std::fs::write(&path, format!("{head}limits:\n  Rust: 500\n")).expect("write");
    let config = load(&path).expect("load");
    (config.base_dir, dir.path().canonicalize().expect("canon"))
}

#[test]
fn load_without_root_anchors_at_the_config_directory() {
    let (base, repo) = base_dir_under_dot_config("");
    assert_eq!(base, Some(repo.join(".config")));
}

#[test]
fn load_resolves_root_from_the_config_directory() {
    let (base, repo) = base_dir_under_dot_config("root: ..\n");
    assert_eq!(base, Some(repo));
}

#[test]
fn fallback_config_has_default_limit() {
    let cfg = Config::fallback();
    assert!(cfg.limits.is_empty());
    assert!(cfg.scopes.is_empty());
    assert_eq!(cfg.default_limit, Some(super::DEFAULT_LIMIT));
}

#[test]
fn default_limit_applies_only_to_unlisted_languages() {
    let mut config = Config::fallback();
    config.limits.insert(
        "Rust".to_owned(),
        ScopeCaps {
            comment: Some(Cap::lines(3)),
            ..ScopeCaps::default()
        },
    );
    assert_eq!(config.base_file_cap("Rust"), Cap::default());
    assert_eq!(config.base_file_cap("Python"), Cap::lines(500));
}

#[test]
fn count_mode_default_is_total() {
    let yaml = "limits:\n  Rust: 500\n";
    let config = parse(yaml);
    assert_eq!(config.count_mode, CountMode::Total);
}

#[test]
fn count_mode_code_comments() {
    let yaml = "count_mode: code-comments\nlimits:\n  Rust: 500\n";
    let config = parse(yaml);
    assert_eq!(config.count_mode, CountMode::CodeComments);
}

#[test]
fn exclude_dirs_defaults_to_target() {
    let yaml = "limits:\n  Rust: 500\n";
    let config = parse(yaml);
    assert_eq!(config.exclude_dirs, vec!["target"]);
}

#[test]
fn exclude_dirs_custom() {
    let yaml = "limits:\n  Rust: 500\nexclude_dirs:\n  - vendor\n  - dist\n";
    let config = parse(yaml);
    assert_eq!(config.exclude_dirs, vec!["vendor", "dist"]);
}

#[test]
fn include_hidden_defaults_to_false() {
    let yaml = "limits:\n  Rust: 500\n";
    let config = parse(yaml);
    assert!(!config.include_hidden);
}

#[test]
fn include_hidden_parsed() {
    let yaml = "limits:\n  Rust: 500\ninclude_hidden: true\n";
    let config = parse(yaml);
    assert!(config.include_hidden);
    validate(&config).expect("valid");
}

#[test]
fn fallback_config_excludes_hidden() {
    assert!(!Config::fallback().include_hidden);
}

#[test]
fn builtin_comment_scopes_exist_without_a_scopes_key() {
    let config = parse("limits:\n  Rust: 500\n");
    let comment = config.scope("comment").expect("comment");
    assert_eq!(comment.per, Per::Block);
    assert_eq!(comment.gap, Some(Gap::Any));
    assert!(!comment.message.is_empty());
    let comments = config.scope("comments").expect("comments");
    assert_eq!(comments.per, Per::File);
    assert_eq!(comments.gap, None);
    assert!(!comments.message.is_empty());
    assert!(config.scope("todo").is_none());
}

#[test]
fn scopes_customize_the_builtins() {
    let yaml = r"
limits:
  Rust: 500
scopes:
  comment:
    gap: 2
    message: keep comments short
  comments:
    message: fewer comments
";
    let config = parse(yaml);
    validate(&config).expect("valid");
    let comment = config.scope("comment").expect("comment");
    assert_eq!(comment.gap, Some(Gap::Max(2)));
    assert_eq!(comment.message, "keep comments short");
    let comments = config.scope("comments").expect("comments");
    assert_eq!(comments.message, "fewer comments");
}

#[test]
fn a_scope_may_move_to_the_whole_file_without_a_gap() {
    let yaml = "limits:\n  Rust: 500\nscopes:\n  comment:\n    per: file\n";
    let config = parse(yaml);
    validate(&config).expect("valid");
    let comment = config.scope("comment").expect("comment");
    assert_eq!(comment.per, Per::File);
    assert_eq!(comment.gap, None);
}

const REJECTED: &[(&str, &str, &str)] = &[
    (
        "unknown scope in limits",
        "limits:\n  Rust:\n    files: 2\n",
        "unknown field",
    ),
    (
        "unknown scope in an override",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    blocks: 2\n",
        "unknown field",
    ),
    (
        "unknown select",
        "limits:\n  Rust: 500\nscopes:\n  comment:\n    select: prose\n",
        "unknown variant",
    ),
    (
        "unknown scope definition",
        "limits:\n  Rust: 500\nscopes:\n  todo:\n    message: keep it short\n",
        "unknown scope",
    ),
    (
        "gap on a per-file scope",
        "limits:\n  Rust: 500\nscopes:\n  comments:\n    gap: 2\n",
        "gap",
    ),
    (
        "gap on a comment scope moved to the file",
        "limits:\n  Rust: 500\nscopes:\n  comment:\n    per: file\n    gap: 2\n",
        "gap",
    ),
    (
        "empty file cap",
        "limits:\n  Rust:\n    file: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty comment cap",
        "limits:\n  Rust:\n    comment: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty comments cap",
        "limits:\n  Rust:\n    comments: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty limits entry",
        "limits:\n  Rust: {}\n",
        "sets no scope cap",
    ),
    (
        "empty override file cap",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    file: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "byte cap on comments in limits",
        "limits:\n  Rust:\n    comments:\n      lines: 2\n      bytes: 3\n",
        "lines only",
    ),
    (
        "byte cap on comments in an override",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    comments:\n      bytes: 3\n",
        "lines only",
    ),
    (
        "override with no cap",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n",
        "must set a cap",
    ),
    (
        "comments on a literate language",
        "limits:\n  Markdown:\n    comments: 30\n",
        "literate",
    ),
    (
        "limit with file.lines",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    limit: 1\n    file:\n      lines: 2\n",
        "alias",
    ),
    (
        "max_bytes with file.bytes",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    max_bytes: 1\n    file:\n      bytes: 2\n",
        "alias",
    ),
];

#[test]
fn every_rejected_config_names_its_problem() {
    for &(label, yaml, needle) in REJECTED {
        let err = error(yaml);
        assert!(err.contains(needle), "{label}: {err}");
    }
}

#[test]
fn alias_pairs_with_other_file_fields_are_legal() {
    let cases = [
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    limit: 1\n    file:\n      bytes: 2\n",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    max_bytes: 1\n    file:\n      lines: 2\n",
    ];
    for yaml in cases {
        load_yaml(yaml).expect("alias plus the other field is legal");
    }
}
