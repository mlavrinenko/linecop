//! Scope-keyed caps in `limits` and `overrides`: the map forms, the scalar
//! and alias shorthands, and how an override's `file` scope combines with the
//! language's `file` cap.

use crate::common::{linecop, write_config};
use assert_cmd::assert::Assert;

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

#[test]
fn limits_map_form_caps_by_lines() {
    let output = run(
        "limits:\n  Rust:\n    file: 2\n",
        &[("big.rs", "fn a() {}\nfn b() {}\nfn c() {}\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("big.rs: 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn limits_file_bytes_caps_a_file() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "limits:\n  Markdown:\n    file:\n      bytes: 20\n",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// An override's `file` scope replaces only the fields it sets: `lines` leaves
/// the language's `file.bytes` in force.
#[test]
fn override_file_lines_keeps_the_language_bytes() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "limits:\n  Markdown:\n    file:\n      lines: 200\n      bytes: 20\noverrides:\n  - pattern: \"ESSAY.md\"\n    file:\n      lines: 100\n",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// `file.bytes` on an override leaves the language's `file.lines` in force.
#[test]
fn override_file_bytes_keeps_the_language_lines() {
    let output = run(
        "limits:\n  Markdown:\n    file:\n      lines: 2\n      bytes: 10000\noverrides:\n  - pattern: \"ESSAY.md\"\n    file:\n      bytes: 10000\n",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("ESSAY.md: 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

/// The scalar aliases cover one field of `file`, so pairing `limit` with
/// `file.bytes` is legal and both caps apply.
#[test]
fn override_limit_and_file_bytes_combine() {
    let output = run(
        "limits:\n  Markdown: 200\noverrides:\n  - pattern: \"ESSAY.md\"\n    limit: 2\n    file:\n      bytes: 10\n",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("3 lines (limit: 2"), "{out}");
    assert!(out.contains("bytes (max_bytes: 10"), "{out}");
}
