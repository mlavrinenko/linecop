//! Cap-set map forms in `default` and `restrictions`, and how a restriction's
//! `file` cap combines field by field with the default.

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
fn default_map_form_caps_by_lines() {
    let output = run(
        "version: 1\ndefault:\n  file: 2\n",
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
fn default_file_bytes_caps_a_file() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "version: 1\ndefault:\n  file:\n    bytes: 20\n",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// A restriction's `file` cap replaces only the fields it sets: `lines` leaves
/// the default `file.bytes` in force.
#[test]
fn a_restriction_line_cap_keeps_the_default_bytes() {
    let body = "# Essay\none long paragraph that runs past a tiny byte cap\n";
    let output = run(
        "\
version: 1
default:
  file:
    lines: 200
    bytes: 20
restrictions:
  essay:
    file:
      lines: 100
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", body)],
    )
    .code(1);
    assert!(
        stdout(&output).contains("bytes (max_bytes: 20"),
        "{}",
        stdout(&output)
    );
}

/// `file.bytes` on a restriction leaves the default `file.lines` in force.
#[test]
fn a_restriction_byte_cap_keeps_the_default_lines() {
    let output = run(
        "\
version: 1
default:
  file:
    lines: 2
    bytes: 10000
restrictions:
  essay:
    file:
      bytes: 10000
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    assert!(
        stdout(&output).contains("ESSAY.md: 3 lines (limit: 2"),
        "{}",
        stdout(&output)
    );
}

/// One restriction can set both fields of `file`, and both caps apply.
#[test]
fn a_restriction_can_set_lines_and_bytes() {
    let output = run(
        "\
version: 1
default: 200
restrictions:
  essay:
    file: {lines: 2, bytes: 10}
groups:
  essay:
    - path: ESSAY.md
rules:
  - where: essay
    apply: essay
",
        &[("ESSAY.md", "# Essay\na\nb\n")],
    )
    .code(1);
    let out = stdout(&output);
    assert!(out.contains("3 lines (limit: 2"), "{out}");
    assert!(out.contains("bytes (max_bytes: 10"), "{out}");
}
