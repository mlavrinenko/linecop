//! `groups` select files by path AND language; a rule's `where` is a boolean
//! expression over group names and `languages.<name>`.

use std::path::Path;

use linecop::config::{CompiledGroup, Group, load};

use crate::common::write_config;

/// A compiled group from a YAML selector list.
fn compile(yaml: &str) -> CompiledGroup {
    let group: Group = serde_yml::from_str(yaml).expect("parse group");
    CompiledGroup::compile(&group).expect("compile group")
}

fn matches(group: &CompiledGroup, path: &str, language: &str) -> bool {
    group.matches(Path::new(path), language)
}

/// The load error of `config`, with its context chain flattened.
fn error(config: &str) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = write_config(dir.path(), config);
    format!("{:#}", load(&path).expect_err("config should be rejected"))
}

#[test]
fn selector_path_and_language_are_and() {
    let group = compile("- path: \"tests/**\"\n  language: Rust\n");
    assert!(matches(&group, "tests/a.rs", "Rust"));
    assert!(!matches(&group, "tests/a.py", "Python"), "language differs");
    assert!(!matches(&group, "src/a.rs", "Rust"), "path differs");
}

#[test]
fn group_entries_are_or() {
    let group = compile("- path: \"src/generated_*.rs\"\n- language: Plain Text\n");
    assert!(matches(&group, "src/generated_x.rs", "Rust"));
    assert!(matches(&group, "notes.txt", "Plain Text"));
    assert!(!matches(&group, "src/main.rs", "Rust"));
}

#[test]
fn a_path_only_selector_matches_any_language() {
    let group = compile("- path: \"src/**\"\n");
    assert!(matches(&group, "src/main.rs", "Rust"));
    assert!(matches(&group, "src/script.py", "Python"));
    assert!(!matches(&group, "tests/main.rs", "Rust"));
}

#[test]
fn a_language_only_selector_matches_any_path() {
    let group = compile("- language: Rust\n");
    assert!(matches(&group, "deep/nested/main.rs", "Rust"));
    assert!(!matches(&group, "deep/nested/main.py", "Python"));
}

#[test]
fn selector_languages_are_canonicalized() {
    let cases = [("rust", "Rust"), ("c#", "C#"), ("C++", "C++")];
    for (written, canonical) in cases {
        let group = compile(&format!("- language: {written:?}\n"));
        assert!(
            matches(&group, "file", canonical),
            "{written:?} should mean {canonical:?}"
        );
    }
}

#[test]
fn a_language_selector_covers_special_languages() {
    let group = compile("- language: C#\n- language: C++\n- language: Plain Text\n");
    assert!(matches(&group, "Program.cs", "C#"));
    assert!(matches(&group, "main.cpp", "C++"));
    assert!(matches(&group, "README", "Plain Text"));
    assert!(!matches(&group, "main.rs", "Rust"));
}

#[test]
fn paths_keep_gitignore_semantics() {
    let group = compile("- path: \"*.rs\"\n");
    assert!(matches(&group, "deep/src/main.rs", "Rust"));
    let anchored = compile("- path: \"src/*.rs\"\n");
    assert!(!matches(&anchored, "src/deep/main.rs", "Rust"));
}

#[test]
fn valid_where_expressions_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = write_config(
        dir.path(),
        r#"
version: 1
groups:
  generated:
    - path: "src/generated_*.rs"
  rust_tests:
    - path: "tests/**"
      language: Rust
  plain_text:
    - language: Plain Text
rules:
  - where: "languages.Rust && generated"
    apply: ignore
  - where: "!generated && (languages.CSharp || rust_tests)"
    apply: ignore
  - where: "languages.PlainText && !plain_text"
    apply: ignore
"#,
    );
    load(&path).expect("expressions are valid");
}

#[test]
fn special_languages_have_identifier_aliases() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = write_config(
        dir.path(),
        "\
version: 1
rules:
  - where: \"languages.CSharp && languages.CPlusPlus && languages.PlainText\"
    apply: ignore
",
    );
    load(&path).expect("C#, C++ and Plain Text have identifier aliases");
}

#[test]
fn an_unknown_group_names_the_rule() {
    let err = error("version: 1\nrules:\n  - where: missing\n    apply: ignore\n");
    assert!(err.contains("rule #1"), "{err}");
    assert!(err.contains("unknown group"), "{err}");
    assert!(err.contains("missing"), "{err}");
}

#[test]
fn an_unknown_language_names_the_rule() {
    let err = error(
        "\
version: 1
groups:
  generated: [{path: \"src/*.rs\"}]
rules:
  - where: generated
    apply: ignore
  - where: languages.Nope
    apply: ignore
",
    );
    assert!(err.contains("rule #2"), "{err}");
    assert!(err.contains("unknown language"), "{err}");
    assert!(err.contains("Nope"), "{err}");
}

#[test]
fn reserved_group_names_are_rejected() {
    for name in ["languages", "true", "false"] {
        let err = error(&format!(
            "version: 1\ngroups:\n  {name}:\n    - path: \"src/*.rs\"\n"
        ));
        assert!(err.contains("reserved"), "{name}: {err}");
    }
}

#[test]
fn empty_groups_and_selectors_are_rejected() {
    let empty_group = error("version: 1\ngroups:\n  g: []\n");
    assert!(empty_group.contains("selects nothing"), "{empty_group}");
    let empty_selector = error("version: 1\ngroups:\n  g:\n    - {}\n");
    assert!(
        empty_selector.contains("needs `path` or `language`"),
        "{empty_selector}"
    );
}

#[test]
fn negative_and_comment_paths_are_rejected() {
    let negative = error("version: 1\ngroups:\n  g:\n    - path: \"!src/*.rs\"\n");
    assert!(negative.contains("negation"), "{negative}");
    for path in ["# nope", ""] {
        let err = error(&format!(
            "version: 1\ngroups:\n  g:\n    - path: {path:?}\n"
        ));
        assert!(err.contains("matches nothing"), "{path:?}: {err}");
    }
}

#[test]
fn invalid_where_forms_are_rejected() {
    let cases = [
        ("comparison", "a == b", "does not support"),
        ("arithmetic", "a + b", "does not support"),
        ("number literal", "1", "literal"),
        ("boolean literal", "true", "literal"),
        ("assignment", "a = b", "assign"),
        ("chain", "a; b", "chain"),
        ("call", "f()", "function"),
        ("tuple", "a, b", "tuple"),
        ("dot outside languages", "foo.bar", "dotted"),
        ("too many dots", "languages.Rust.More", "language reference"),
        ("escape in a language", "languages.C#", "language reference"),
        (
            "unknown language alias",
            "languages.rust",
            "unknown language",
        ),
        ("reserved namespace alone", "languages", "reserved"),
        ("dangling operator", "a &&", "invalid `where`"),
    ];
    for (label, source, needle) in cases {
        let err = error(&format!(
            "version: 1\nrules:\n  - where: {source:?}\n    apply: ignore\n"
        ));
        assert!(err.contains("rule #1"), "{label}: {err}");
        assert!(err.contains(needle), "{label}: {err}");
    }
}

#[test]
fn an_unknown_selector_language_is_rejected() {
    let err = error("version: 1\ngroups:\n  g:\n    - language: Nope\n");
    assert!(err.contains("unknown language"), "{err}");
}
