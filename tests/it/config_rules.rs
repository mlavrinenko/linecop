//! The config v1 top-level shape: `version`, `default`, `count`, `hidden`,
//! the cap forms and the old keys that no longer load.

use assert_cmd::assert::Assert;

use crate::common::{linecop, write_config};

/// Runs linecop over a temp tree holding `files`, one `(path, contents)` pair
/// each, with `config` as `.linecop.yaml`.
fn run(config: &str, files: &[(&str, &str)]) -> Assert {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), config);
    for (path, contents) in files {
        let full = dir.path().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(full, contents).expect("write file");
    }
    linecop().arg(dir.path()).arg("--config").arg(&cfg).assert()
}

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

fn stderr(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stderr).into_owned()
}

#[test]
fn scalar_default_caps_the_file() {
    let output = run(
        "version: 1\ndefault: 2\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn map_default_caps_lines_and_bytes() {
    let body = "aaaaaaaaaaaaaaaaaaaa\n".repeat(3);
    let output = run(
        "version: 1\ndefault:\n  file:\n    lines: 2\n    bytes: 40\n",
        &[("big.rs", &body)],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("3 lines (limit: 2"), "{out}");
    assert!(out.contains("bytes (max_bytes: 40"), "{out}");
}

#[test]
fn false_default_starts_empty() {
    let output = run(
        "version: 1\ndefault: false\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(0);
    assert!(
        stdout(&output).contains("All files within size limits"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn false_cap_disables_the_file_measure() {
    run(
        "version: 1\ndefault:\n  file: false\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(0);
}

#[test]
fn omitted_default_keeps_the_500_line_base() {
    let body = "fn main() {}\n".repeat(501);
    let output = run("version: 1\n", &[("big.rs", &body)]).code(1);
    assert!(
        stdout(&output).contains("501 lines (limit: 500"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn count_code_skips_comments_and_blanks() {
    let body = "// one\n// two\n\nfn main() {}\nfn other() {}\n";
    run("version: 1\ncount: code\ndefault: 2\n", &[("ok.rs", body)]).code(0);
    run("version: 1\ndefault: 2\n", &[("big.rs", body)]).code(1);
}

#[test]
fn count_code_comments_skips_blanks() {
    let body = "// one\n// two\n\nfn main() {}\nfn other() {}\n";
    run(
        "version: 1\ncount: code-comments\ndefault: 4\n",
        &[("ok.rs", body)],
    )
    .code(0);
    run(
        "version: 1\ncount: code-comments\ndefault: 3\n",
        &[("big.rs", body)],
    )
    .code(1);
}

#[test]
fn hidden_true_scans_dot_directories() {
    let files = [(".just/big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")];
    run("version: 1\ndefault: 2\n", &files).code(0);
    run("version: 1\ndefault: 2\nhidden: true\n", &files).code(1);
}

#[test]
fn cap_message_parses() {
    run(
        "version: 1\ndefault:\n  file:\n    lines: 2\n    message: split this file\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(1);
}

#[test]
fn restrictions_groups_rules_and_custom_scopes_parse() {
    let config = "\
version: 1
default:
  file: 500
  todo: 3
restrictions:
  hardcore:
    file: 100
groups:
  generated:
    - path: \"src/generated_*.rs\"
rules:
  - where: generated
    apply: hardcore
  - where: \"!generated\"
    apply: [hardcore]
  - where: generated
    apply: ignore
scopes:
  todo:
    select: comment-block
    message: too many TODOs
";
    run(config, &[("ok.rs", "fn main() {}\n")]).code(0);
}

#[test]
fn old_top_level_keys_are_rejected() {
    let entries = [
        "limits: {}",
        "overrides: []",
        "exclude_dirs: []",
        "include_hidden: false",
        "count_mode: total",
        "default_limit: 500",
    ];
    for entry in entries {
        let output = run(
            &format!("version: 1\n{entry}\n"),
            &[("a.rs", "fn a() {}\n")],
        )
        .code(2);
        let err = stderr(&output);
        assert!(err.contains("unknown field"), "{entry}: {err}");
    }
}

#[test]
fn old_cap_aliases_are_rejected() {
    for config in [
        "version: 1\ndefault:\n  file:\n    max_bytes: 10\n",
        "version: 1\ndefault:\n  limit: 10\n",
    ] {
        run(config, &[("a.rs", "fn a() {}\n")]).code(2);
    }
}

#[test]
fn version_defaults_to_one_and_must_be_one() {
    let missing = run("", &[("a.rs", "fn a() {}\n")]).code(0);
    assert!(
        stdout(&missing).contains("All files within size limits"),
        "{}",
        stdout(&missing)
    );
    let unsupported = run("version: 2\n", &[("a.rs", "fn a() {}\n")]).code(2);
    assert!(
        stderr(&unsupported).contains("version"),
        "{}",
        stderr(&unsupported)
    );
}

#[test]
fn unknown_cap_set_scope_is_rejected() {
    let output = run(
        "version: 1\ndefault:\n  todo: 3\n",
        &[("a.rs", "fn a() {}\n")],
    )
    .code(2);
    assert!(
        stderr(&output).contains("unknown scope"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn byte_cap_on_comment_lines_is_rejected() {
    let output = run(
        "version: 1\ndefault:\n  comment-lines:\n    bytes: 10\n",
        &[("a.rs", "fn a() {}\n")],
    )
    .code(2);
    assert!(
        stderr(&output).contains("lines only"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_restriction_cannot_be_whole_false() {
    let output = run(
        "version: 1\nrestrictions:\n  none: false\n",
        &[("a.rs", "fn a() {}\n")],
    )
    .code(2);
    assert!(
        stderr(&output).contains("sets no cap"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn invalid_apply_forms_are_rejected() {
    for rule in ["apply: []", "apply: [ignore]", "apply: [a, a]"] {
        let config = format!("version: 1\nrules:\n  - where: x\n    {rule}\n");
        run(&config, &[("a.rs", "fn a() {}\n")]).code(2);
    }
}

#[test]
fn a_custom_scope_needs_a_select() {
    let output = run(
        "version: 1\nscopes:\n  todo:\n    message: too many\n",
        &[("a.rs", "fn a() {}\n")],
    )
    .code(2);
    assert!(stderr(&output).contains("select"), "{}", stderr(&output));
}

#[test]
fn per_is_gone() {
    let output = run(
        "version: 1\nscopes:\n  comment-block:\n    per: file\n",
        &[("a.rs", "fn a() {}\n")],
    )
    .code(2);
    assert!(
        stderr(&output).contains("unknown field"),
        "{}",
        stderr(&output)
    );
}
