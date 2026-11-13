//! Cap messages: precedence, rule ownership, `scopes.file`, validation, and
//! one printed message per measure per file.

#![allow(clippy::indexing_slicing)]

use crate::common::{linecop, write_config};
use assert_cmd::assert::Assert;

/// Runs linecop with `args` over a temp tree holding `files`, one
/// `(path, contents)` pair each, with `config` as `.linecop.yaml`.
fn run_args(config: &str, files: &[(&str, &str)], args: &[&str]) -> Assert {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), config);
    for (path, contents) in files {
        let full = dir.path().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(full, contents).expect("write file");
    }
    linecop()
        .arg(dir.path())
        .arg("--config")
        .arg(&cfg)
        .args(args)
        .assert()
}

/// Runs linecop over a temp tree holding `files`.
fn run(config: &str, files: &[(&str, &str)]) -> Assert {
    run_args(config, files, &[])
}

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

fn stderr(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stderr).into_owned()
}

fn json(assertion: &Assert) -> serde_json::Value {
    serde_json::from_slice(&assertion.get_output().stdout).expect("valid json")
}

const FOUR_LINE_BLOCK: &str = "// one\n// two\n// three\n// four\nfn main() {}\n";

#[test]
fn a_cap_message_prints_with_the_file_row() {
    let config = "\
version: 1
default:
  file:
    lines: 500
    message: split this module
";
    let body = "fn main() {}\n".repeat(600);
    let output = run(config, &[("big.rs", &body)]).code(1);
    assert!(
        stdout(&output).contains("big.rs: 600 lines (limit: 500, +100 over; split this module)"),
        "{}",
        stdout(&output)
    );
}

/// A cap's own message wins over `scopes.<measure>.message`; an absent cap
/// message falls back to the scope, then to the built-in default.
#[test]
fn file_messages_follow_cap_then_file_scope_then_silence() {
    let body = "fn a() {}\nfn b() {}\nfn c() {}\n";
    let cap_wins = "\
version: 1
default:
  file:
    lines: 2
    message: cap hint
scopes:
  file:
    message: scope hint
";
    let out = stdout(&run(cap_wins, &[("big.rs", body)]).code(1));
    assert!(out.contains("(limit: 2, +1 over; cap hint)"), "{out}");
    assert!(!out.contains("scope hint"), "{out}");

    let scope_wins = "\
version: 1
default:
  file:
    lines: 2
scopes:
  file:
    message: scope hint
";
    let output = run_args(scope_wins, &[("big.rs", body)], &["--format", "json"]).code(1);
    assert_eq!(json(&output)[0]["message"], "scope hint");

    let silent = "version: 1\ndefault:\n  file:\n    lines: 2\n";
    let out = stdout(&run(silent, &[("big.rs", body)]).code(1));
    assert!(out.contains("(limit: 2, +1 over)"), "{out}");
    assert!(!out.contains(';'), "no note without a message: {out}");
}

/// A scope's cap message wins over its configured message, which wins over
/// the built-in sentence.
#[test]
fn block_messages_follow_cap_then_scope_then_builtin() {
    let cases = [
        (
            "\
version: 1
default:
  comment-block:
    lines: 1
    message: cap hint
scopes:
  comment-block:
    message: scope hint
",
            "cap hint",
        ),
        (
            "\
version: 1
default:
  comment-block: 1
scopes:
  comment-block:
    message: scope hint
",
            "scope hint",
        ),
        (
            "version: 1\ndefault:\n  comment-block: 1\n",
            "comment block is too long",
        ),
    ];
    for (config, expected) in cases {
        let out = stdout(&run(config, &[("main.rs", FOUR_LINE_BLOCK)]).code(1));
        assert!(out.contains(expected), "{config}\n{out}");
    }
}

/// A later rule that changes a cap owns its message: omitting one falls back
/// to the scope default, never to the broader cap.
#[test]
fn a_later_rule_does_not_inherit_the_broader_message() {
    let config = "\
version: 1
default:
  file:
    lines: 500
    message: broad file hint
  comment-block:
    lines: 4
    message: broad block hint
scopes:
  file:
    message: file default
  comment-block:
    message: block default
restrictions:
  tight:
    file: 2
    comment-block: 1
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: tight
";
    let out = stdout(&run(config, &[("main.rs", FOUR_LINE_BLOCK)]).code(1));
    assert!(out.contains("(limit: 2, +3 over; file default)"), "{out}");
    assert!(
        out.contains("comment-block 4 lines (limit: 1, +3 over; block default)"),
        "{out}"
    );
    assert!(!out.contains("broad"), "{out}");
}

/// A restriction that sets a message owns the printed row.
#[test]
fn a_rule_message_beats_the_scope_message() {
    let config = "\
version: 1
default:
  file:
    lines: 500
    message: broad file hint
  comment-block:
    lines: 4
    message: broad block hint
scopes:
  file:
    message: file default
  comment-block:
    message: block default
restrictions:
  tight:
    file:
      lines: 2
      message: rule file hint
    comment-block:
      lines: 1
      message: rule block hint
groups:
  all:
    - path: \"*.rs\"
rules:
  - where: all
    apply: tight
";
    let out = stdout(&run(config, &[("main.rs", FOUR_LINE_BLOCK)]).code(1));
    assert!(out.contains("; rule file hint)"), "{out}");
    assert!(out.contains("; rule block hint)"), "{out}");
}

/// A file cap and a scope cap print different messages, each once, even when
/// the scope has several breaching gauges.
#[test]
fn each_measure_prints_its_message_once_per_file() {
    let config = "\
version: 1
default:
  file:
    lines: 2
    message: split this module
  comment-block:
    lines: 1
    message: split that comment
scopes:
  comment-block:
    gap: 0
";
    let body = "// one\n// two\n\nfn main() {}\n\n// three\n// four\n";
    let out = stdout(&run(config, &[("main.rs", body)]).code(1));
    assert!(
        out.contains("main.rs: 7 lines (limit: 2, +5 over; split this module)"),
        "{out}"
    );
    assert!(
        out.contains("main.rs:1-2: comment-block 2 lines (limit: 1, +1 over; split that comment)"),
        "{out}"
    );
    assert!(
        out.contains("main.rs:6-7: comment-block 2 lines (limit: 1, +1 over)"),
        "{out}"
    );
    assert_eq!(out.matches("split this module").count(), 1, "{out}");
    assert_eq!(out.matches("split that comment").count(), 1, "{out}");
}

/// Near rows carry the measure's message too.
#[test]
fn near_rows_carry_their_measure_message() {
    let config = "\
version: 1
default:
  file:
    lines: 10
    message: file hint
  comment-block:
    lines: 10
    message: block hint
";
    let body = "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\n// nine\nfn main() {}\n";
    let out = stdout(&run_args(config, &[("main.rs", body)], &["--baseline", "80"]).code(1));

    let file_row = out
        .lines()
        .find(|line| line.contains("~~~") && !line.contains("comment-block"))
        .unwrap_or_else(|| panic!("file near row missing: {out}"));
    assert!(file_row.contains("100% of limit"), "{file_row}");
    assert!(file_row.contains("file hint"), "{file_row}");

    let block_row = out
        .lines()
        .find(|line| line.contains("~~~") && line.contains("comment-block"))
        .unwrap_or_else(|| panic!("block near row missing: {out}"));
    assert!(block_row.contains("90% of limit"), "{block_row}");
    assert!(block_row.contains("block hint"), "{block_row}");
}

/// A message is one non-blank line, a cap needs a count, and `ignore` takes
/// no message.
#[test]
fn invalid_messages_are_rejected() {
    let cases = [
        (
            "empty cap message",
            "version: 1\ndefault:\n  file: {lines: 2, message: \"\"}\n",
            "`message` is empty",
        ),
        (
            "blank cap message",
            "version: 1\ndefault:\n  file: {lines: 2, message: \"   \"}\n",
            "`message` is empty",
        ),
        (
            "multi-line cap message",
            "version: 1\ndefault:\n  file:\n    lines: 2\n    message: \"one\\ntwo\"\n",
            "one line",
        ),
        (
            "message-only cap",
            "version: 1\ndefault:\n  file:\n    message: split\n",
            "only `message`",
        ),
        (
            "empty scope message",
            "version: 1\nscopes:\n  comment-block:\n    message: \"\"\n",
            "`message` is empty",
        ),
        (
            "multi-line scope message",
            "version: 1\nscopes:\n  comment-block:\n    message: \"one\\ntwo\"\n",
            "one line",
        ),
        (
            "file scope select",
            "version: 1\nscopes:\n  file:\n    select: comment-block\n",
            "takes only `message`",
        ),
        (
            "file scope contains",
            "version: 1\nscopes:\n  file:\n    contains: TODO\n",
            "takes only `message`",
        ),
        (
            "file scope gap",
            "version: 1\nscopes:\n  file:\n    gap: 0\n",
            "takes only `message`",
        ),
        (
            "message on ignore",
            "version: 1\nrules:\n  - where: x\n    apply: ignore\n    message: nope\n",
            "unknown field",
        ),
    ];
    for (label, config, needle) in cases {
        let output = run(config, &[("main.rs", "fn main() {}\n")]).code(2);
        let err = stderr(&output);
        assert!(err.contains(needle), "{label}: {err}");
    }
}
