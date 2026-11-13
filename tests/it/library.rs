//! The in-memory entry point checks bytes through the same pipeline as `run`.

use linecop::config::{self, Config};
use linecop::discovery::ConfigSearch;
use linecop::report::Format;
use linecop::{RunOptions, check_content, run};
use std::path::Path;

fn parse(yaml: &str) -> Config {
    let config: Config = serde_yml::from_str(yaml).expect("parse config");
    config::validate(&config).expect("valid config");
    config
}

const BIG: &str = "fn a() {}\nfn b() {}\nfn c() {}\n";

#[test]
fn run_and_check_content_agree_on_one_fixture() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join(".linecop.yaml");
    std::fs::write(&cfg_path, "version: 1\ndefault: 2\n").expect("write");
    std::fs::create_dir(dir.path().join("src")).expect("mkdir");
    std::fs::write(dir.path().join("src/lib.rs"), BIG).expect("write");

    let opts = RunOptions {
        config_path: Some(&cfg_path),
        config_search: ConfigSearch::default(),
        quiet: true,
        format: Format::Text,
        no_config_warning: true,
        baseline: 100,
        hidden: false,
        limits: &[],
        ignores: &[],
        count: None,
        top: None,
        no_config: false,
    };
    assert!(run(Some(dir.path()), &opts).expect("run"));

    let config = config::load(&cfg_path).expect("load");
    let report = check_content(Path::new("src/lib.rs"), BIG.as_bytes(), &config, None, 100)
        .expect("check_content");
    assert!(report.has_breaches());
    let file = report.files.first().expect("one capped file");
    assert_eq!(file.path, Path::new("src/lib.rs"));
    assert_eq!(file.language, "Rust");
    assert_eq!(file.lines.map(|gauge| gauge.count), Some(3));
    assert_eq!(file.lines.map(|gauge| gauge.limit), Some(2));
}

const IGNORE: &str = "\
version: 1
default: 2
groups:
  skip:
    - path: \"src/generated.rs\"
    - path: \"src/lib.rs\"
rules:
  - where: skip
    apply: ignore
";

#[test]
fn a_group_matches_a_virtual_path_lexically() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join(".linecop.yaml");
    std::fs::write(&cfg_path, IGNORE).expect("write");
    let config = config::load(&cfg_path).expect("load");

    for path in ["src/generated.rs", "src/lib.rs"] {
        let report = check_content(Path::new(path), BIG.as_bytes(), &config, None, 100)
            .expect("check_content");
        assert!(report.files.is_empty(), "{path} matches the group");
    }
}

const SHELL: &str = "\
version: 1
default: 0
groups:
  shell:
    - language: Bash
rules:
  - where: shell
    apply: ignore
";

#[test]
fn an_extensionless_path_reads_the_shebang() {
    let config = parse(SHELL);
    let source = b"#!/usr/bin/env bash\nset -eu\necho ready\n";
    let report =
        check_content(Path::new("scripts/run"), source, &config, None, 100).expect("check_content");
    assert!(report.files.is_empty(), "the shebang names Bash");
}

#[test]
fn an_explicit_language_names_an_extensionless_buffer() {
    let config = parse(SHELL);
    let source = b"echo ready\necho done\n";
    let report = check_content(Path::new("buffer"), source, &config, Some("Bash"), 100)
        .expect("explicit language");
    assert!(report.files.is_empty(), "the explicit Bash is ignored");

    let error = check_content(Path::new("buffer"), source, &config, None, 100)
        .expect_err("no extension and no shebang");
    assert!(error.to_string().contains("language"), "{error}");
}

const INVALID: &[u8] = b"fn a() {}\n// \xff note\n";

#[test]
fn line_and_byte_caps_need_no_utf8() {
    let config = parse("version: 1\ndefault:\n  file: { lines: 10, bytes: 1 }\n");
    let report = check_content(Path::new("src/lib.rs"), INVALID, &config, None, 100)
        .expect("line and byte caps");
    assert!(report.has_breaches());
}

#[test]
fn a_comment_block_cap_needs_utf8() {
    let config = parse("version: 1\ndefault:\n  comment-block: 1\n");
    let error = check_content(Path::new("src/lib.rs"), INVALID, &config, None, 100)
        .expect_err("comment text is not UTF-8");
    assert!(error.to_string().contains("not UTF-8"), "{error}");
}

#[test]
fn a_comment_lines_cap_without_contains_needs_no_utf8() {
    let config = parse("version: 1\ndefault:\n  comment-lines: 1\n");
    let report = check_content(Path::new("src/lib.rs"), INVALID, &config, None, 100)
        .expect("tokei counts comment bytes");
    assert_eq!(report.files.len(), 1);
}
