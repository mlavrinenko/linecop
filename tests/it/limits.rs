//! CLI limit overrides: `--limit`, `--ignore`, `--count`, `--no-config` and
//! `--config -` append rules after the config's.

use std::path::PathBuf;

use assert_cmd::assert::Assert;

use crate::common::{linecop, write_config};

const BIG: &str = "fn a() {}\nfn b() {}\nfn c() {}\n";

/// A temp tree with `config` as `.linecop.yaml` and `files` written under it.
fn tree(config: &str, files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), config);
    for (path, contents) in files {
        let full = dir.path().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(full, contents).expect("write file");
    }
    (dir, cfg)
}

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

fn stderr(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stderr).into_owned()
}

#[test]
fn a_bare_limit_caps_every_file() {
    let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
    let output = linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--limit", "2"])
        .assert()
        .code(1);
    assert!(
        stdout(&output).contains("3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_named_limit_beats_a_bare_one_whatever_the_flag_order() {
    for limits in [["Rust=1", "5"], ["5", "Rust=1"]] {
        let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(["--limit", limits[0], "--limit", limits[1]])
            .assert()
            .code(1);
        assert!(
            stdout(&output).contains("limit: 1"),
            "{limits:?}: {}",
            stdout(&output)
        );
    }
}

#[test]
fn a_named_limit_caps_only_its_language() {
    let (dir, cfg) = tree(
        "version: 1\n",
        &[
            ("big.rs", BIG),
            ("big.py", "print('a')\nprint('b')\nprint('c')\n"),
        ],
    );
    let output = linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--limit", "Rust=1"])
        .assert()
        .code(1);
    let text = stdout(&output);
    assert!(text.contains("big.rs"), "{text}");
    assert!(!text.contains("big.py"), "{text}");
}

#[test]
fn a_named_limit_takes_special_language_names() {
    let cases = [
        ("Plain Text=1", "notes.txt", "one\ntwo\n"),
        ("C++=1", "main.cpp", "int a;\nint b;\n"),
    ];
    for (limit, file, body) in cases {
        let (dir, cfg) = tree("version: 1\n", &[(file, body)]);
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(["--limit", limit])
            .assert()
            .code(1);
        let text = stdout(&output);
        assert!(text.contains(file), "{limit}: {text}");
        assert!(text.contains("limit: 1"), "{limit}: {text}");
    }
}

#[test]
fn cli_limits_append_after_config_rules() {
    let config = "\
version: 1
restrictions:
  tight:
    file: 10
groups:
  rust: [{language: Rust}]
rules:
  - where: rust
    apply: tight
";
    let body = "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\n";
    let (dir, cfg) = tree(config, &[("big.rs", body)]);

    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .assert()
        .success();
    for limit in ["2", "Rust=2"] {
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(["--limit", limit])
            .assert()
            .code(1);
        assert!(
            stdout(&output).contains("limit: 2"),
            "{limit}: {}",
            stdout(&output)
        );
    }
}

#[test]
fn a_config_ignore_still_stops_the_file() {
    let config = "\
version: 1
default: 500
groups:
  skip: [{path: \"skip.rs\"}]
rules:
  - where: skip
    apply: ignore
";
    let (dir, cfg) = tree(config, &[("skip.rs", BIG), ("ok.rs", "fn a() {}\n")]);
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--limit", "1"])
        .assert()
        .success();
}

#[test]
fn an_ignore_pattern_appends_after_config_rules() {
    let (dir, cfg) = tree(
        "version: 1\ndefault: 2\n",
        &[("vendor/big.rs", BIG), ("src/small.rs", "fn a() {}\n")],
    );
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .assert()
        .code(1);
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--ignore", "vendor/**", "--limit", "Rust=10"])
        .assert()
        .success();
}

#[test]
fn bad_ignore_patterns_exit_two() {
    let cases = [("!vendor/**", "negation"), ("", "matches nothing")];
    for (pattern, needle) in cases {
        let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(["--ignore", pattern])
            .assert()
            .code(2);
        assert!(
            stderr(&output).contains(needle),
            "{pattern:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn count_overrides_the_config() {
    let mixed = "// one\n// two\n\nfn main() {}\nfn other() {}\n";

    let (dir, cfg) = tree("version: 1\ndefault: 2\n", &[("mixed.rs", mixed)]);
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .assert()
        .code(1);
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--count", "code"])
        .assert()
        .success();
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--count", "code-comments"])
        .assert()
        .code(1);

    let (dir, cfg) = tree(
        "version: 1\ncount: code\ndefault: 2\n",
        &[("mixed.rs", mixed)],
    );
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .assert()
        .success();
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(["--count", "total"])
        .assert()
        .code(1);
}

#[test]
fn no_config_skips_discovery_and_suppresses_the_warning() {
    let (dir, _cfg) = tree("version: 1\ndefault: 1\n", &[("big.rs", BIG)]);
    linecop()
        .arg(dir.path())
        .arg("--no-config")
        .assert()
        .success()
        .stderr("");
    linecop()
        .arg(dir.path())
        .arg("--no-config")
        .args(["--limit", "2"])
        .assert()
        .code(1);
}

#[test]
fn config_and_no_config_conflict_exit_two() {
    let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
    let output = linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .arg("--no-config")
        .assert()
        .code(2);
    assert!(
        stderr(&output).contains("cannot be used with"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn config_from_stdin_roots_at_the_working_directory() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_config(dir.path(), "version: 1\ndefault: 500\n");
    std::fs::create_dir_all(dir.path().join("src")).expect("mkdir");
    std::fs::create_dir_all(dir.path().join("vendor")).expect("mkdir");
    std::fs::write(dir.path().join("src/big.rs"), BIG).expect("write");
    std::fs::write(dir.path().join("vendor/big.rs"), BIG).expect("write");

    let config = "\
version: 1
default: 2
groups:
  vendor: [{path: \"vendor/**\"}]
rules:
  - where: vendor
    apply: ignore
";
    let output = linecop()
        .current_dir(dir.path())
        .args(["--config", "-"])
        .write_stdin(config)
        .assert()
        .code(1);
    let text = stdout(&output);
    assert!(text.contains("src/big.rs"), "{text}");
    assert!(!text.contains("vendor/big.rs"), "{text}");
}

#[test]
fn malformed_stdin_exits_two() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = linecop()
        .current_dir(dir.path())
        .args(["--config", "-"])
        .write_stdin("version: 2\n")
        .assert()
        .code(2);
    assert!(
        stderr(&output).contains("unsupported config version"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn bad_limit_values_exit_two() {
    let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
    for value in ["abc", "Rust=abc", "=5", "Rust=", "NotALanguage=5"] {
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(["--limit", value])
            .assert()
            .code(2);
        assert!(
            stderr(&output).contains("--limit"),
            "{value:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn duplicate_languages_and_bare_values_exit_two() {
    let cases = [
        (vec!["--limit", "Rust=1", "--limit", "rust=2"], "twice"),
        (vec!["--limit", "1", "--limit", "2"], "bare"),
    ];
    for (args, needle) in cases {
        let (dir, cfg) = tree("version: 1\n", &[("big.rs", BIG)]);
        let output = linecop()
            .arg(dir.path())
            .arg("--config")
            .arg(&cfg)
            .args(args)
            .assert()
            .code(2);
        assert!(
            stderr(&output).contains(needle),
            "{needle}: {}",
            stderr(&output)
        );
    }
}
