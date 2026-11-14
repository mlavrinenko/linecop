#![allow(clippy::indexing_slicing)]

use std::io::Write;
use std::path::PathBuf;

use super::{
    Apply, Cap, CapSet, CapValue, CompiledGroup, Config, Count, Gap, Group, Select, load, validate,
};

mod rejections;
mod resolve;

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
version: 1
count: code
default:
  file:
    lines: 500
    bytes: 20000
    message: split this file
  comment-block: 4
  comment-lines: 40
restrictions:
  hardcore:
    file: 100
    comment-block:
      lines: 2
      bytes: 200
groups:
  generated:
    - path: "src/generated_*.rs"
  rust_tests:
    - path: "tests/**"
      language: Rust
rules:
  - where: "languages.Rust && generated"
    apply: hardcore
  - where: "!generated"
    apply: [hardcore]
  - where: generated
    apply: ignore
scopes:
  todo:
    select: comment-block
    gap: 0
    message: too many TODO lines
"#;
    let config = parse(yaml);
    assert_eq!(config.version, 1);
    assert_eq!(config.count, Count::Code);
    assert_eq!(config.restrictions.len(), 1);
    assert_eq!(config.groups.len(), 2);
    assert_eq!(config.rules.len(), 3);
    assert_eq!(config.scopes.len(), 1);
    validate(&config).expect("valid");
}

#[test]
fn parse_minimal_config() {
    let config = parse("version: 1\n");
    assert_eq!(config.count, Count::Total);
    assert!(!config.hidden);
    assert_eq!(
        config.default.get("file"),
        Some(&CapValue::Limited(Cap::lines(super::DEFAULT_LIMIT)))
    );
    validate(&config).expect("valid");
}

#[test]
fn default_scalar_is_the_file_line_cap() {
    let config = parse("version: 1\ndefault: 300\n");
    assert_eq!(
        config.default.get("file"),
        Some(&CapValue::Limited(Cap::lines(300)))
    );
}

#[test]
fn default_map_names_each_measure() {
    let yaml = "\
version: 1
default:
  file:
    lines: 500
    bytes: 20000
  comment-block: 4
  comment-lines: 40
";
    let config = parse(yaml);
    assert_eq!(
        config.default.get("file"),
        Some(&CapValue::Limited(Cap::new(Some(500), Some(20000))))
    );
    assert_eq!(
        config.default.get("comment-block"),
        Some(&CapValue::Limited(Cap::lines(4)))
    );
    assert_eq!(
        config.default.get("comment-lines"),
        Some(&CapValue::Limited(Cap::lines(40)))
    );
    validate(&config).expect("valid");
}

#[test]
fn a_cap_map_carries_a_message() {
    let yaml = "\
version: 1
default:
  file:
    lines: 500
    message: split this file
";
    let config = parse(yaml);
    let Some(CapValue::Limited(cap)) = config.default.get("file") else {
        panic!("file is capped");
    };
    assert_eq!(cap.message.as_deref(), Some("split this file"));
}

#[test]
fn false_disables_a_cap() {
    let config = parse("version: 1\ndefault:\n  file: false\n");
    assert_eq!(config.default.get("file"), Some(&CapValue::Off));
    validate(&config).expect("false is a valid cap");
}

#[test]
fn false_default_starts_empty() {
    let config = parse("version: 1\ndefault: false\n");
    assert!(config.default.is_empty());
    validate(&config).expect("an empty default is valid");
}

#[test]
fn a_default_map_replaces_the_builtin_base() {
    let config = parse("version: 1\ndefault:\n  comment-block: 4\n");
    assert_eq!(config.default.len(), 1);
    assert!(
        config.default.get("file").is_none(),
        "a map does not merge with the built-in file cap"
    );
}

#[test]
fn count_values_parse() {
    let cases = [
        ("total", Count::Total),
        ("code", Count::Code),
        ("code-comments", Count::CodeComments),
    ];
    for (value, expected) in cases {
        let config = parse(&format!("version: 1\ncount: {value}\n"));
        assert_eq!(config.count, expected);
    }
}

#[test]
fn hidden_defaults_to_false() {
    assert!(!parse("version: 1\n").hidden);
}

#[test]
fn hidden_parses() {
    let config = parse("version: 1\nhidden: true\n");
    assert!(config.hidden);
    validate(&config).expect("valid");
}

#[test]
fn groups_parse_selectors() {
    let yaml = "\
version: 1
groups:
  generated:
    - path: \"src/*.rs\"
    - language: Rust
";
    let config = parse(yaml);
    let group = config.groups.get("generated").expect("group");
    assert_eq!(group.len(), 2);
    assert_eq!(group[0].path.as_deref(), Some("src/*.rs"));
    assert_eq!(group[1].language.as_deref(), Some("Rust"));
    validate(&config).expect("valid");
}

#[test]
fn restrictions_parse() {
    let config = parse("version: 1\nrestrictions:\n  hardcore:\n    file: 100\n");
    let restriction = config.restrictions.get("hardcore").expect("restriction");
    assert_eq!(
        restriction.get("file"),
        Some(&CapValue::Limited(Cap::lines(100)))
    );
}

#[test]
fn rule_apply_forms_parse() {
    let yaml = "\
version: 1
restrictions:
  one: {file: 1}
  two: {file: 2}
groups:
  a: [{path: \"a/*\"}]
  b: [{path: \"b/*\"}]
  c: [{path: \"c/*\"}]
rules:
  - where: a
    apply: one
  - where: b
    apply: [one, two]
  - where: c
    apply: ignore
";
    let config = parse(yaml);
    assert!(matches!(
        config.rules[0].apply,
        Apply::Restriction(ref name) if name == "one"
    ));
    assert_eq!(
        config.rules[1].apply,
        Apply::Restrictions(vec!["one".to_owned(), "two".to_owned()])
    );
    assert_eq!(config.rules[2].apply, Apply::Ignore);
    validate(&config).expect("valid");
}

#[test]
fn builtin_scopes_exist_without_a_scopes_key() {
    let config = parse("version: 1\n");
    let block = config.scope("comment-block").expect("comment-block");
    assert_eq!(block.select, Select::CommentBlock);
    assert_eq!(block.gap, Some(Gap::Any));
    assert!(!block.message.is_empty());
    let lines = config.scope("comment-lines").expect("comment-lines");
    assert_eq!(lines.select, Select::CommentLines);
    assert_eq!(lines.gap, None);
    assert!(!lines.message.is_empty());
    assert!(config.scope("todo").is_none());
}

#[test]
fn a_file_scope_sets_only_a_message() {
    let config = parse("version: 1\nscopes:\n  file:\n    message: keep it small\n");
    validate(&config).expect("valid");
    assert_eq!(config.file_message(), Some("keep it small"));
    assert!(config.scope("file").is_none(), "file is not a measure");
}

#[test]
fn scopes_customize_the_builtins() {
    let yaml = "\
version: 1
scopes:
  comment-block:
    gap: 2
    message: keep comments short
  comment-lines:
    message: fewer comments
";
    let config = parse(yaml);
    validate(&config).expect("valid");
    let block = config.scope("comment-block").expect("comment-block");
    assert_eq!(block.gap, Some(Gap::Max(2)));
    assert_eq!(block.message, "keep comments short");
    let lines = config.scope("comment-lines").expect("comment-lines");
    assert_eq!(lines.message, "fewer comments");
}

#[test]
fn custom_scopes_select_one_measure() {
    let yaml = "\
version: 1
scopes:
  todo:
    select: comment-block
    gap: 0
    message: too many TODOs
  todo_total:
    select: comment-lines
    contains: TODO
    message: too many TODOs
";
    let config = parse(yaml);
    validate(&config).expect("valid");
    let todo = config.scope("todo").expect("todo");
    assert_eq!(todo.select, Select::CommentBlock);
    assert_eq!(todo.gap, Some(Gap::Max(0)));
    assert!(todo.contains.is_none());
    let total = config.scope("todo_total").expect("todo_total");
    assert_eq!(total.select, Select::CommentLines);
    assert_eq!(total.gap, None);
    assert_eq!(total.contains.as_deref(), Some("TODO"));
    assert_eq!(total.message, "too many TODOs");
}

#[test]
fn cap_sets_accept_custom_scopes() {
    let yaml = "\
version: 1
default:
  file: 500
  todo: 2
scopes:
  todo:
    select: comment-lines
    message: too many TODOs
";
    load_yaml(yaml).expect("a custom scope is a valid cap-set key");
}

#[test]
fn fallback_config_has_the_builtin_base() {
    let cfg = Config::fallback();
    assert_eq!(cfg.version, 1);
    assert_eq!(cfg.count, Count::Total);
    assert_eq!(
        cfg.default.get("file"),
        Some(&CapValue::Limited(Cap::lines(super::DEFAULT_LIMIT)))
    );
    assert!(!cfg.hidden);
}

#[test]
fn load_from_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(".linecop.yaml");
    let mut file = std::fs::File::create(&path).expect("create");
    write!(file, "version: 1\ndefault: 300\n").expect("write");
    let config = load(&path).expect("load");
    assert_eq!(
        config.default.get("file"),
        Some(&CapValue::Limited(Cap::lines(300)))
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
    std::fs::write(&path, format!("{head}version: 1\n")).expect("write");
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
fn deny_unknown_fields() {
    let result = serde_yml::from_str::<Config>("version: 1\nunknown_field: true\n");
    assert!(result.is_err());
}

#[test]
fn a_missing_version_defaults_to_one() {
    let config = serde_yml::from_str::<Config>("").expect("parse empty config");
    assert_eq!(config.version, 1);
}

#[test]
fn an_unsupported_version_is_rejected() {
    let err = error("version: 2\n");
    assert!(err.contains("version"), "{err}");
}

#[test]
fn overlay_keeps_unset_fields_and_drops_an_unset_message() {
    let base = CapValue::Limited(Cap {
        lines: Some(500),
        bytes: Some(1000),
        message: Some("base".to_owned()),
    });
    let over = CapValue::Limited(Cap {
        lines: Some(100),
        bytes: None,
        message: None,
    });
    assert_eq!(
        over.overlay(base),
        CapValue::Limited(Cap {
            lines: Some(100),
            bytes: Some(1000),
            message: None,
        })
    );
}

#[test]
fn false_wins_an_overlay() {
    assert_eq!(
        CapValue::Off.overlay(CapValue::Limited(Cap::lines(5))),
        CapValue::Off
    );
    assert_eq!(
        CapValue::Limited(Cap::lines(5)).overlay(CapValue::Off),
        CapValue::Limited(Cap::lines(5))
    );
}

#[test]
fn cap_set_scalar_is_a_file_cap() {
    let set: CapSet = serde_yml::from_str("7\n").expect("scalar cap set");
    assert_eq!(set.get("file"), Some(&CapValue::Limited(Cap::lines(7))));
}

#[test]
fn cap_set_false_is_empty() {
    let set: CapSet = serde_yml::from_str("false\n").expect("false cap set");
    assert!(set.is_empty());
}

#[test]
fn compiled_group_matches_path_and_language() {
    let group: Group =
        serde_yml::from_str("- path: \"tests/**\"\n  language: Rust\n").expect("group");
    let compiled = CompiledGroup::compile(&group).expect("compile");
    assert!(compiled.matches(std::path::Path::new("tests/a.rs"), "Rust"));
    assert!(!compiled.matches(std::path::Path::new("tests/a.rs"), "Python"));
    assert!(!compiled.matches(std::path::Path::new("src/a.rs"), "Rust"));
}

#[test]
fn language_aliases_cover_special_names() {
    let cases = [
        ("Rust", "Rust"),
        ("CSharp", "C#"),
        ("CPlusPlus", "C++"),
        ("PlainText", "Plain Text"),
    ];
    for (alias, name) in cases {
        let language = super::expr::language_for_alias(alias).expect("alias");
        assert_eq!(language.name(), name);
    }
    assert!(super::expr::language_for_alias("Nope").is_none());
}
