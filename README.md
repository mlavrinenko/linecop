# linecop

[![CI](https://github.com/mlavrinenko/linecop/actions/workflows/ci.yml/badge.svg)](https://github.com/mlavrinenko/linecop/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/linecop.svg)](https://crates.io/crates/linecop)

Language-aware file size linter. It patrols your code base for per-language
line limits, counted by [tokei](https://github.com/XAMPPRocky/tokei).

## Installation

```bash
cargo install linecop
nix run github:mlavrinenko/linecop
```

Prebuilt Linux and macOS binaries are on the [releases page](https://github.com/mlavrinenko/linecop/releases).

## GitHub Actions

```yaml
- uses: mlavrinenko/linecop@v0.9.0
  with: { paths: src/, args: --top 10 }
```

The composite action installs and verifies the release binary, runs `--format
json`, annotates over rows as errors and near rows as warnings, and writes a
step summary. Inputs are `paths`, `args`, `version` and `working-directory`;
`violations` counts files over. It exits `1` on a violation, `2` on failure, and
fails on Windows with a WSL hint.

## Usage

```bash
linecop [PATH] [OPTIONS]  |  linecop [PATH] <COMMAND>
linecop explain <FILE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-c, --config <FILE>` | Config file path, or `-` for stdin (default: auto-detected) |
| `--config-search <repo\|root>` | How far up to look for the config. `repo` (default) stops at the repository root, `root` walks to the filesystem root |
| `--no-config` | Skip discovery and use the built-in 500-line default without the warning |
| `--limit <[LANG=]LINES>` | Append a rule. Bare caps every file, `LANG=` caps one language; repeatable |
| `--ignore <PATTERN>` | Append a `.gitignore` ignore rule from the config's root; repeatable |
| `--count <total\|code\|code-comments>` | Count mode, overriding `count` |
| `-q, --quiet` | Suppress output (exit code only) |
| `--format <text\|json\|paths>` | Output format (default: `text`) |
| `--baseline <PERCENT>` | Report files at or above this percentage of their limit, 1-100 (default: `100`) |
| `--top <N>` | Show the N files with the least headroom, worst first. `--baseline` still decides the exit code |
| `--hidden` | Scan dot-prefixed files and directories (overrides `hidden`) |
| `--color <auto\|always\|never>` | Control color output |
| `--no-config-warning` | Suppress the warning when no config file is found |

`init` writes `version: 1` and `default: 500`, `schema` prints the JSON Schema,
and `explain` prints the count mode, each matching rule and its group selector,
then the final caps. Ignored and capless files say so; a bad path exits `2`.

```text
src/generated/big.rs  Rust
  count: total
  default: file.lines = 500
  rule 2: where languages.Rust && generated -> hardcore
    matched generated: path "src/generated_*.rs"
    hardcore: file.lines = 100
  effective: file.lines = 100
```

`--limit` and `--ignore` append rules after the config's; a bare `--limit` lands
before named ones, a config `ignore` still stops the file, and bad values exit `2`.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | No file exceeds its limit |
| `1` | Violations found. The codebase needs attention |
| `2` | Operational error. The check never ran: malformed or unreadable config, unknown language, invalid pattern, missing scan path, I/O failure, bad CLI arguments |

### Examples

```bash
linecop --baseline 90                 # warn at 90% of every cap
linecop --baseline 90 --top 10        # the ten closest files, worst first
```

`--top` ranks capped files by worst gauge, overage and path; `---` marks over,
`~~~` near, `--baseline` sets the exit code, `--format paths` is rejected, and JSON adds a `status`.

## Library

`run` checks a path, `explain` renders one file's caps, and `check_content`
checks a buffer. The stable API is those, `config`, `CheckReport`, `FileReport`,
`Gauge`, `ScopeGauge`, `Format` and `report::print`; `cargo doc --open` has the rest.

```rust
let report = linecop::check_content(path, source, &config, None, 100)?;
```

## Configuration

linecop reads the nearest `.linecop.yaml` or `.config/linecop.yaml`, walking up
to the repository root. `--config-search root` goes to `/`, and `--config` skips the search.

```yaml
version: 1
count: total                    # total | code | code-comments
default:
  file: { lines: 500, bytes: 40000, message: split this file }
  comment-block: 4
  comment-lines: 40

restrictions:
  source: { comment-block: { lines: 4, bytes: 400 }, comment-lines: 40 }
  docs: { file: 200 }
  generated: { file: { lines: 1000, message: regenerate } }

groups:
  generated: [{ path: "src/generated_*.rs" }]
  markdown: [{ language: Markdown }]
  vendored: [{ path: "vendor/**" }]

rules:
  - { where: vendored, apply: ignore }
  - { where: generated, apply: [source, generated] }
  - { where: "languages.Rust && !generated", apply: source }
  - { where: markdown, apply: docs }

scopes:
  comment-block: { gap: 0, message: split that comment }
  todo: { select: comment-block, contains: TODO, gap: 0, message: too many TODOs }

hidden: false                   # scan dot-prefixed paths
```

```text
default -> rule 1 -> rule 2 -> ... -> effective caps
   each match overlays its restriction; `ignore` stops the file for good
```

`version: 1` is required and unknown keys are rejected. `default` is the base
every file starts from; omitted keeps `{file: 500}`, `false` starts empty, and a
map replaces it. A cap is a line count or `{ lines, bytes, message }`, and
`false` disables one measure. `count` decides the file gauge; `comment-lines`
counts the full-line comments tokei sees, independent of it.

A group is a list of selectors; `path` and `language` in one selector are AND,
and entries are OR. `path` is a positive `.gitignore` line from `root`, and
`language` is a [tokei name](https://github.com/XAMPPRocky/tokei#supported-languages)
in any case. Names match `[A-Za-z_][A-Za-z0-9_]*`; `languages`, `true` and `false` are reserved.

A rule's `where` is a boolean expression over group names and
`languages.<name>`, with `&&`, `||`, `!` and parentheses. Write symbols as
`CSharp`, `CPlusPlus` and `PlainText`. Rules run in order, each match overlays
its restriction field by field, the later value wins, and `ignore` stops.

A restriction is a partial cap set; unset fields keep the `default` or an
earlier rule's value. A changed cap owns its `message`, and an omitted one
falls back to `scopes.<measure>.message`, then the built-in sentence.
`scopes.file.message` is the file cap's fallback.

`scopes.<name>` tunes a built-in `comment-block` (one gauge per block, lines
and bytes) or `comment-lines` (one per file, lines only), or defines a custom
measure with `select`, an optional case-sensitive `contains`, `gap` for blocks
and a required `message`. `contains` filters nodes before gap merging, and an
unknown name is an error. A comment cap outside the comment-cap table exits `2`.

`root` names the tree the config describes, from the config's directory;
selectors match from it and a bare `linecop` scans it. Dot-paths need
`hidden: true` or `--hidden`, and VCS metadata stays excluded.

### Config in `.config/`

```yaml
# .config/linecop.yaml
root: ..
default: { file: 500 }
restrictions:
  docs: { file: 200 }
groups: { changelog: [{ path: "CHANGELOG.md" }] }
rules:
  - { where: languages.Markdown, apply: docs }
  - { where: changelog, apply: ignore }
```

Patterns and a bare `linecop` follow `root`.

## Agent skill

[`skills/linecop`](skills/linecop/SKILL.md) teaches an agent to check headroom with `--baseline` before growing a file.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for coding conventions and guidelines.

## License

[MIT](LICENSE)
