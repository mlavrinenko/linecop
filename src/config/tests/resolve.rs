use std::path::Path;

use super::parse;
use crate::config::{CapSource, EffectiveCaps, Resolution, Resolver, validate};

/// Parses and validates `yaml`, then hands its resolver to `check`.
fn with_resolver(yaml: &str, check: impl FnOnce(&Resolver<'_>)) {
    let config = parse(yaml);
    validate(&config).expect("valid config");
    let resolver = Resolver::new(&config).expect("resolver");
    check(&resolver);
}

fn capped(resolver: &Resolver<'_>, path: &str, language: &str) -> EffectiveCaps {
    match resolver.resolve(Path::new(path), language) {
        Resolution::Capped(caps) => caps,
        Resolution::Ignored => panic!("expected effective caps"),
    }
}

#[test]
fn resolve_starts_from_default_and_records_it() {
    with_resolver("version: 1\ndefault: 7\n", |resolver| {
        let caps = capped(resolver, "a.rs", "Rust");
        assert_eq!(caps.cap("file").and_then(|cap| cap.lines), Some(7));
        assert_eq!(caps.source("file"), Some(&CapSource::Default));
    });
}

#[test]
fn a_false_default_starts_empty() {
    with_resolver("version: 1\ndefault: false\n", |resolver| {
        assert!(capped(resolver, "a.rs", "Rust").is_empty());
    });
}

#[test]
fn matching_rules_overlay_in_order() {
    let yaml = "\
version: 1
default: 500
restrictions:
  first:
    file: 100
    comment-lines: 40
  second:
    file:
      bytes: 1000
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: first
  - where: all
    apply: second
";
    with_resolver(yaml, |resolver| {
        let caps = capped(resolver, "src/a.rs", "Rust");
        let file = caps.cap("file").expect("file cap");
        assert_eq!(file.lines, Some(100));
        assert_eq!(file.bytes, Some(1000));
        assert_eq!(
            caps.source("file"),
            Some(&CapSource::Restriction("second".to_owned()))
        );
        assert_eq!(
            caps.cap("comment-lines").and_then(|cap| cap.lines),
            Some(40)
        );
        assert_eq!(
            caps.source("comment-lines"),
            Some(&CapSource::Restriction("first".to_owned()))
        );
    });
}

#[test]
fn expressions_select_by_group_and_language() {
    let yaml = "\
version: 1
default: 500
restrictions:
  tight:
    file: 5
groups:
  rust:
    - language: Rust
  scripts:
    - path: \"scripts/**\"
rules:
  - where: \"rust && !scripts\"
    apply: tight
";
    with_resolver(yaml, |resolver| {
        assert_eq!(
            capped(resolver, "src/a.rs", "Rust")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(5)
        );
        assert_eq!(
            capped(resolver, "scripts/a.rs", "Rust")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(500)
        );
        assert_eq!(
            capped(resolver, "src/a.py", "Python")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(500)
        );
    });
}

#[test]
fn language_aliases_select_special_languages() {
    let yaml = "\
version: 1
default: 500
restrictions:
  tight:
    file: 5
rules:
  - where: \"languages.CSharp || languages.CPlusPlus\"
    apply: tight
";
    with_resolver(yaml, |resolver| {
        assert_eq!(
            capped(resolver, "Program.cs", "C#")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(5)
        );
        assert_eq!(
            capped(resolver, "main.cpp", "C++")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(5)
        );
        assert_eq!(
            capped(resolver, "main.rs", "Rust")
                .cap("file")
                .and_then(|cap| cap.lines),
            Some(500)
        );
    });
}

#[test]
fn ignore_returns_before_later_rules() {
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
    with_resolver(yaml, |resolver| {
        assert_eq!(
            resolver.resolve(Path::new("src/a.rs"), "Rust"),
            Resolution::Ignored
        );
    });
}
