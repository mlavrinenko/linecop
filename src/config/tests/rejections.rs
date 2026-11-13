use super::{error, load_yaml};

const REJECTED: &[(&str, &str, &str)] = &[
    ("missing version", "", "version"),
    ("unsupported version", "version: 2\n", "version"),
    (
        "old limits key",
        "version: 1\nlimits: {}\n",
        "unknown field",
    ),
    (
        "old overrides key",
        "version: 1\noverrides: []\n",
        "unknown field",
    ),
    (
        "old exclude_dirs key",
        "version: 1\nexclude_dirs: []\n",
        "unknown field",
    ),
    (
        "old include_hidden key",
        "version: 1\ninclude_hidden: true\n",
        "unknown field",
    ),
    (
        "old count_mode key",
        "version: 1\ncount_mode: total\n",
        "unknown field",
    ),
    (
        "old default_limit key",
        "version: 1\ndefault_limit: 500\n",
        "unknown field",
    ),
    (
        "old max_bytes alias",
        "version: 1\ndefault:\n  file:\n    max_bytes: 10\n",
        "unknown field",
    ),
    (
        "old limit alias",
        "version: 1\ndefault:\n  file:\n    limit: 10\n",
        "unknown field",
    ),
    (
        "true is not a cap",
        "version: 1\ndefault:\n  file: true\n",
        "true",
    ),
    (
        "empty cap",
        "version: 1\ndefault:\n  file: {}\n",
        "neither `lines` nor `bytes`",
    ),
    (
        "message-only cap",
        "version: 1\ndefault:\n  file:\n    message: split\n",
        "only `message`",
    ),
    (
        "empty cap message",
        "version: 1\ndefault:\n  file: {lines: 2, message: \"\"}\n",
        "`message` is empty",
    ),
    (
        "multi-line cap message",
        "version: 1\ndefault:\n  file:\n    lines: 2\n    message: \"one\\ntwo\"\n",
        "one line",
    ),
    (
        "empty scope message",
        "version: 1\nscopes:\n  comment-block:\n    message: \"\"\n",
        "`message` is empty",
    ),
    (
        "file scope with a select",
        "version: 1\nscopes:\n  file:\n    select: comment-block\n",
        "takes only `message`",
    ),
    (
        "file scope with a contains",
        "version: 1\nscopes:\n  file:\n    contains: TODO\n",
        "takes only `message`",
    ),
    (
        "file scope with a gap",
        "version: 1\nscopes:\n  file:\n    gap: 0\n",
        "takes only `message`",
    ),
    (
        "message on ignore",
        "version: 1\nrules:\n  - where: x\n    apply: ignore\n    message: nope\n",
        "unknown field",
    ),
    (
        "unknown scope in default",
        "version: 1\ndefault:\n  todo: 3\n",
        "unknown scope",
    ),
    (
        "unknown scope in a restriction",
        "version: 1\nrestrictions:\n  x:\n    todo: 3\n",
        "unknown scope",
    ),
    (
        "byte cap on comment-lines",
        "version: 1\ndefault:\n  comment-lines:\n    bytes: 10\n",
        "lines only",
    ),
    (
        "byte cap on comment-lines in a restriction",
        "version: 1\nrestrictions:\n  x:\n    comment-lines:\n      bytes: 10\n",
        "lines only",
    ),
    (
        "restriction whole false",
        "version: 1\nrestrictions:\n  none: false\n",
        "sets no cap",
    ),
    (
        "restriction empty map",
        "version: 1\nrestrictions:\n  none: {}\n",
        "sets no cap",
    ),
    (
        "restriction named ignore",
        "version: 1\nrestrictions:\n  ignore:\n    file: 1\n",
        "restriction name",
    ),
    (
        "blank restriction name",
        "version: 1\nrestrictions:\n  \"  \":\n    file: 1\n",
        "empty",
    ),
    (
        "group with no selectors",
        "version: 1\ngroups:\n  g: []\n",
        "selects nothing",
    ),
    (
        "empty selector",
        "version: 1\ngroups:\n  g:\n    - {}\n",
        "needs `path` or `language`",
    ),
    (
        "empty language",
        "version: 1\ngroups:\n  g:\n    - language: \"  \"\n",
        "`language` is empty",
    ),
    (
        "negated path",
        "version: 1\ngroups:\n  g:\n    - path: \"!src/*.rs\"\n",
        "negation",
    ),
    (
        "comment path",
        "version: 1\ngroups:\n  g:\n    - path: \"# nope\"\n",
        "matches nothing",
    ),
    (
        "empty path",
        "version: 1\ngroups:\n  g:\n    - path: \"\"\n",
        "matches nothing",
    ),
    (
        "group name with a hyphen",
        "version: 1\ngroups:\n  gen-erated:\n    - path: \"src/*.rs\"\n",
        "must match",
    ),
    (
        "reserved group name",
        "version: 1\ngroups:\n  languages:\n    - path: \"src/*.rs\"\n",
        "reserved",
    ),
    (
        "empty where",
        "version: 1\nrules:\n  - where: \"  \"\n    apply: ignore\n",
        "`where` is empty",
    ),
    (
        "unknown group in where",
        "version: 1\nrules:\n  - where: missing\n    apply: ignore\n",
        "unknown group",
    ),
    (
        "unknown language in where",
        "version: 1\nrules:\n  - where: languages.Nope\n    apply: ignore\n",
        "unknown language",
    ),
    (
        "comparison in where",
        "version: 1\nrules:\n  - where: a == b\n    apply: ignore\n",
        "does not support",
    ),
    (
        "literal in where",
        "version: 1\nrules:\n  - where: \"1\"\n    apply: ignore\n",
        "literal",
    ),
    (
        "assignment in where",
        "version: 1\nrules:\n  - where: a = b\n    apply: ignore\n",
        "assignments",
    ),
    (
        "chain in where",
        "version: 1\nrules:\n  - where: a; b\n    apply: ignore\n",
        "chain",
    ),
    (
        "call in where",
        "version: 1\nrules:\n  - where: f()\n    apply: ignore\n",
        "function",
    ),
    (
        "tuple in where",
        "version: 1\nrules:\n  - where: a, b\n    apply: ignore\n",
        "tuples",
    ),
    (
        "dotted name outside languages",
        "version: 1\nrules:\n  - where: a.b\n    apply: ignore\n",
        "dotted",
    ),
    (
        "escape in a language reference",
        "version: 1\nrules:\n  - where: languages.C#\n    apply: ignore\n",
        "language reference",
    ),
    (
        "reserved true group name",
        "version: 1\ngroups:\n  true:\n    - path: \"*.rs\"\n",
        "reserved",
    ),
    (
        "reserved false group name",
        "version: 1\ngroups:\n  false:\n    - path: \"*.rs\"\n",
        "reserved",
    ),
    (
        "empty apply array",
        "version: 1\nrules:\n  - where: x\n    apply: []\n",
        "empty array",
    ),
    (
        "ignore in an apply array",
        "version: 1\nrules:\n  - where: x\n    apply: [ignore]\n",
        "`ignore`",
    ),
    (
        "duplicate apply names",
        "version: 1\nrules:\n  - where: x\n    apply: [a, a]\n",
        "twice",
    ),
    (
        "custom scope without select",
        "version: 1\nscopes:\n  todo:\n    message: x\n",
        "select",
    ),
    (
        "scope per is gone",
        "version: 1\nscopes:\n  comment-block:\n    per: file\n",
        "unknown field",
    ),
    (
        "custom scope without message",
        "version: 1\nscopes:\n  todo:\n    select: comment-block\n    contains: TODO\n",
        "message",
    ),
    (
        "built-in scope cannot change its select",
        "version: 1\nscopes:\n  comment-block:\n    select: comment-lines\n",
        "cannot select",
    ),
    (
        "gap on comment-lines",
        "version: 1\nscopes:\n  comment-lines:\n    gap: 2\n",
        "`gap`",
    ),
    (
        "gap on a custom comment-lines scope",
        "version: 1\nscopes:\n  todo:\n    select: comment-lines\n    gap: 2\n    message: x\n",
        "`gap`",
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
        "version: 1\n",
        "version: 1\ndefault: 500\n",
        "version: 1\ndefault: false\n",
        "version: 1\ndefault:\n  file: false\n  comment-block:\n    lines: 2\n    bytes: 200\n",
        "version: 1\ndefault:\n  comment-lines: 40\n",
        "version: 1\nrestrictions:\n  x: 100\n",
        "version: 1\ngroups:\n  x:\n    - path: \"*.rs\"\nrules:\n  - where: x\n    apply: ignore\n",
        "version: 1\ngroups:\n  x:\n    - path: \"*.rs\"\nrestrictions:\n  one: {file: 1}\n  two: {file: 2}\nrules:\n  - where: x\n    apply: [one, two]\n",
        "version: 1\nscopes:\n  todo:\n    select: comment-lines\n    message: x\n",
        "version: 1\nscopes:\n  file:\n    message: keep it small\n",
        "version: 1\nscopes:\n  todo:\n    select: comment-block\n    contains: TODO\n    gap: 0\n    message: x\n",
    ];
    for yaml in cases {
        load_yaml(yaml).expect("legal config loads");
    }
}
