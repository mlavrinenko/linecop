use super::{error, load_yaml};

const REJECTED: &[(&str, &str, &str)] = &[
    (
        "unknown scope in limits",
        "limits:\n  Rust:\n    files: 2\n",
        "unknown field",
    ),
    (
        "unknown scope in an override",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    blocks: 2\n",
        "unknown field",
    ),
    (
        "unknown select",
        "limits:\n  Rust: 500\nscopes:\n  comment:\n    select: prose\n",
        "unknown variant",
    ),
    (
        "unknown scope definition",
        "limits:\n  Rust: 500\nscopes:\n  todo:\n    message: keep it short\n",
        "unknown scope",
    ),
    (
        "gap on a per-file scope",
        "limits:\n  Rust: 500\nscopes:\n  comments:\n    gap: 2\n",
        "gap",
    ),
    (
        "gap on a comment scope moved to the file",
        "limits:\n  Rust: 500\nscopes:\n  comment:\n    per: file\n    gap: 2\n",
        "gap",
    ),
    (
        "empty file cap",
        "limits:\n  Rust:\n    file: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty comment cap",
        "limits:\n  Rust:\n    comment: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty comments cap",
        "limits:\n  Rust:\n    comments: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "empty limits entry",
        "limits:\n  Rust: {}\n",
        "sets no scope cap",
    ),
    (
        "empty override file cap",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    file: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "byte cap on comments in limits",
        "limits:\n  Rust:\n    comments:\n      lines: 2\n      bytes: 3\n",
        "lines only",
    ),
    (
        "byte cap on comments in an override",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    comments:\n      bytes: 3\n",
        "lines only",
    ),
    (
        "override with no cap",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n",
        "must set a cap",
    ),
    (
        "comments on a literate language",
        "limits:\n  Markdown:\n    comments: 30\n",
        "literate",
    ),
    (
        "comments on MDX",
        "limits:\n  MDX:\n    comments: 30\n",
        "literate",
    ),
    (
        "comments on Plain Text",
        "limits:\n  Plain Text:\n    comments: 30\n",
        "literate",
    ),
    (
        "limit with file.lines",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    limit: 1\n    file:\n      lines: 2\n",
        "alias",
    ),
    (
        "limit with a scalar file",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    limit: 1\n    file: 500\n",
        "alias",
    ),
    (
        "max_bytes with file.bytes",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    max_bytes: 1\n    file:\n      bytes: 2\n",
        "alias",
    ),
    (
        "byte cap on a per-file comment scope in an override",
        "limits:\n  Rust: 500\nscopes:\n  comment:\n    per: file\noverrides:\n  - pattern: \"*.rs\"\n    comment:\n      bytes: 3\n",
        "lines only",
    ),
];

#[test]
fn every_rejected_config_names_its_problem() {
    for &(label, yaml, needle) in REJECTED {
        let err = error(yaml);
        assert!(err.contains(needle), "{label}: {err}");
    }
}

#[test]
fn legal_cap_combinations_load() {
    let cases = [
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    limit: 1\n    file:\n      bytes: 2\n",
        "limits:\n  Rust: 500\noverrides:\n  - pattern: \"*.rs\"\n    max_bytes: 1\n    file:\n      lines: 2\n",
        "limits:\n  Rust:\n    comment:\n      bytes: 100\n",
        "limits:\n  Rust: 500\nscopes:\n  comments:\n    per: block\noverrides:\n  - pattern: \"*.rs\"\n    comments:\n      bytes: 3\n",
    ];
    for yaml in cases {
        load_yaml(yaml).expect("legal cap combination loads");
    }
}
