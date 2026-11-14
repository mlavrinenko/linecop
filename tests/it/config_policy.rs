//! The checker carries every gauge from the resolver's effective caps, and
//! the report names each measure.

#![allow(clippy::indexing_slicing)]

use assert_cmd::assert::Assert;
use linecop::check_content;
use linecop::checker::CheckReport;
use linecop::config::load;

use crate::common::{linecop, write_config};

/// Runs linecop over a temp tree holding `files`, one `(path, contents)` pair
/// each, with `config` as `.linecop.yaml` and `args` on the command line.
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

fn stdout(assertion: &Assert) -> String {
    String::from_utf8_lossy(&assertion.get_output().stdout).into_owned()
}

/// Checks `files` under a fresh temp tree through the in-memory entry point.
fn report(config: &str, files: &[(&str, &str)], baseline: u8) -> CheckReport {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = write_config(dir.path(), config);
    let config = load(&cfg).expect("load config");
    let mut report = CheckReport::default();
    for (path, contents) in files {
        let full = dir.path().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(&full, contents).expect("write file");
        let checked = check_content(&full, contents.as_bytes(), &config, None, baseline)
            .expect("check_content");
        report.files.extend(checked.files);
    }
    report
}

/// The report entry whose file name is `name`.
fn file<'a>(report: &'a CheckReport, name: &str) -> &'a linecop::checker::FileReport {
    report
        .files
        .iter()
        .find(|file| file.path.file_name().is_some_and(|base| base == name))
        .unwrap_or_else(|| panic!("{name} missing from {:?}", report.files))
}

const THREE_COMMENTS: &str = "// one\n// two\n// three\nfn main() {}\n";

#[test]
fn a_rule_driven_cap_reports_the_new_measure_names() {
    let config = "\
version: 1
default: 500
restrictions:
  tight:
    file: 2
    comment-block: 1
    comment-lines: 2
groups:
  rust:
    - path: \"*.rs\"
rules:
  - where: rust
    apply: tight
";
    let output = run_args(config, &[("main.rs", THREE_COMMENTS)], &[]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("main.rs: 4 lines (limit: 2, +2 over)"),
        "{out}"
    );
    assert!(
        out.contains(
            "main.rs:1-3: comment-block 3 lines (limit: 1, +2 over; comment block is too long)"
        ),
        "{out}"
    );
    assert!(
        out.contains("main.rs: comment-lines 3 lines (limit: 2, +1 over; too many comment lines)"),
        "{out}"
    );
    assert!(
        out.contains("+2 lines over the comment-block limit"),
        "{out}"
    );
    assert!(
        out.contains("+1 line over the comment-lines limit"),
        "{out}"
    );
}

#[test]
fn a_no_cap_file_and_an_ignored_file_are_absent() {
    let config = "\
version: 1
default: false
restrictions:
  tight:
    file: 1
groups:
  big:
    - path: \"big.rs\"
  skip:
    - path: \"skip.rs\"
rules:
  - where: skip
    apply: ignore
  - where: big
    apply: tight
";
    let files = [
        ("big.rs", "fn a() {}\nfn b() {}\n"),
        ("skip.rs", "fn a() {}\nfn b() {}\n"),
        ("plain.rs", "fn a() {}\nfn b() {}\n"),
    ];
    let report = report(config, &files, 100);
    assert_eq!(report.files.len(), 1, "{:?}", report.files);
    assert_eq!(
        file(&report, "big.rs").path.file_name().expect("file name"),
        "big.rs"
    );

    let output = run_args(config, &files, &[]).code(1);
    let out = stdout(&output);
    assert!(out.contains("big.rs"), "{out}");
    assert!(!out.contains("skip.rs"), "{out}");
    assert!(!out.contains("plain.rs"), "{out}");
}

#[test]
fn near_and_ok_gauges_are_carried() {
    let config = "version: 1\ndefault: 10\n";
    let files = [
        (
            "big.rs",
            "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\nfn g() {}\nfn h() {}\nfn i() {}\nfn j() {}\nfn k() {}\n",
        ),
        (
            "near.rs",
            "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\nfn g() {}\nfn h() {}\nfn i() {}\n",
        ),
        ("ok.rs", "fn a() {}\nfn b() {}\n"),
    ];
    let report = report(config, &files, 80);
    assert_eq!(report.files.len(), 3, "{:?}", report.files);
    let names: Vec<&str> = report
        .files
        .iter()
        .map(|file| {
            file.path
                .file_name()
                .expect("file name")
                .to_str()
                .expect("utf8")
        })
        .collect();
    assert_eq!(names, ["big.rs", "near.rs", "ok.rs"]);

    let big = file(&report, "big.rs").lines.expect("big line gauge");
    assert!(big.breached);
    assert_eq!((big.count, big.limit), (11, 10));

    let near = file(&report, "near.rs").lines.expect("near line gauge");
    assert!(near.breached, "9 reaches 80% of 10");
    assert_eq!((near.count, near.limit, near.baseline_limit), (9, 10, 8));

    let ok = file(&report, "ok.rs").lines.expect("ok line gauge");
    assert!(!ok.breached);
    assert_eq!((ok.count, ok.limit), (2, 10));

    let output = run_args(config, &files, &["--baseline", "80"]).code(1);
    let out = stdout(&output);
    assert!(out.contains("~~~ "), "{out}");
    assert!(
        out.contains("near.rs: 9 lines (limit: 10, 90% of limit)"),
        "{out}"
    );
    assert!(out.contains("--- "), "{out}");
    assert!(out.contains("big.rs: 11 lines"), "{out}");
    assert!(!out.contains("ok.rs"), "an ok file stays out: {out}");
}

#[test]
fn a_custom_scope_names_itself_in_text_and_json() {
    let config = "\
version: 1
default: false
scopes:
  todo:
    select: comment-lines
    message: cut the todo list
restrictions:
  todos:
    todo: 1
groups:
  notes:
    - path: \"*.rs\"
rules:
  - where: notes
    apply: todos
";
    let files = [("main.rs", "// one\n// two\nfn main() {}\n")];
    let output = run_args(config, &files, &[]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("main.rs: todo 2 lines (limit: 1, +1 over; cut the todo list)"),
        "{out}"
    );

    let output = run_args(config, &files, &["--format", "json"]).code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let scope = &parsed[0]["scopes"][0];
    assert_eq!(scope["scope"], "todo");
    assert_eq!(scope["count"], 2);
    assert_eq!(scope["limit"], 1);
    assert_eq!(scope["message"], "cut the todo list");
}

#[test]
fn a_file_cap_message_and_json_measure_names_are_reported() {
    let config = "\
version: 1
default:
  file:
    lines: 2
    message: split this module
  comment-block: 1
  comment-lines: 2
";
    let output = run_args(config, &[("main.rs", THREE_COMMENTS)], &[]).code(1);
    let out = stdout(&output);
    assert!(
        out.contains("main.rs: 4 lines (limit: 2, +2 over; split this module)"),
        "{out}"
    );
    assert!(
        out.contains("comment-block 3 lines (limit: 1, +2 over"),
        "{out}"
    );
    assert!(
        out.contains("comment-lines 3 lines (limit: 2, +1 over"),
        "{out}"
    );

    let output = run_args(
        config,
        &[("main.rs", THREE_COMMENTS)],
        &["--format", "json"],
    )
    .code(1);
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    let file = &parsed[0];
    assert_eq!(file["message"], "split this module");
    assert_eq!(file["scopes"][0]["scope"], "comment-block");
    assert_eq!(file["scopes"][1]["scope"], "comment-lines");
}

#[test]
fn a_capped_file_with_no_blocks_is_carried_but_quiet() {
    let config = "\
version: 1
default: false
restrictions:
  policy:
    comment-block: 4
groups:
  files:
    - path: \"*.rs\"
rules:
  - where: files
    apply: policy
";
    let files = [("main.rs", "fn main() {}\n")];
    let report = report(config, &files, 100);
    assert_eq!(report.files.len(), 1, "{:?}", report.files);
    assert!(report.files[0].scopes.is_empty());

    let output = run_args(config, &files, &[]).success();
    assert!(
        stdout(&output).contains("All files within size limits"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn an_ok_scope_gauge_is_carried_but_not_printed() {
    let config = "version: 1\ndefault:\n  file: 500\n  comment-lines: 100\n";
    let files = [("main.rs", THREE_COMMENTS)];
    let report = report(config, &files, 100);
    assert_eq!(report.files.len(), 1, "{:?}", report.files);
    let gauges = &report.files[0].scopes;
    assert_eq!(gauges.len(), 1, "{gauges:?}");
    assert_eq!(gauges[0].scope, "comment-lines");
    assert!(!gauges[0].breached());
    assert_eq!(gauges[0].lines.expect("comment-lines gauge").count, 3);

    let output = run_args(config, &files, &[]).success();
    assert!(
        stdout(&output).contains("All files within size limits"),
        "{}",
        stdout(&output)
    );

    let output = run_args(config, &files, &["--format", "json"]).success();
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.get_output().stdout).expect("valid json");
    assert_eq!(parsed, serde_json::json!([]));
}
