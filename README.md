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

## Quick start

```bash
linecop init        # creates .linecop.yaml with sensible defaults
linecop             # scan current directory
```

## Usage

```bash
linecop [PATH] [OPTIONS]
linecop [PATH] <COMMAND>
linecop explain <FILE> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-c, --config <FILE>` | Config file path, or `-` for stdin (default: auto-detected) |
| `--config-search <repo\|root>` | How far up to look for the config: `repo` (default) stops at the repository root, `root` walks to the filesystem root |
| `--no-config` | Skip config discovery: use the built-in 500-line default and no missing-config warning |
| `--limit <[LANG=]LINES>` | Append a line limit: bare caps every file, `LANG=` caps one language; repeatable |
| `--ignore <PATTERN>` | Append a `.gitignore` pattern to ignore, from the config's root; repeatable |
| `--count <total\|code\|code-comments>` | Count mode, overriding the config |
| `-q, --quiet` | Suppress output (exit code only) |
| `--format <text\|json\|paths>` | Output format (default: `text`) |
| `--baseline <PERCENT>` | Report files at or above this percentage of their limit, 1-100 (default: `100`) |
| `--top <N>` | Show the N files with the least headroom, worst first; `--baseline` still decides the exit code |
| `--hidden` | Scan dot-prefixed files and directories (overrides `include_hidden`) |
| `--color <auto\|always\|never>` | Control color output |
| `--no-config-warning` | Suppress the warning when no config file is found |

`init` writes a starter config, and `schema` prints the JSON Schema.

`explain` prints the count mode, the `default`, each matching rule with the
restriction it applies and the group selector that matched, then the final caps.
Ignored and capless files say so; a missing or unscannable path exits `2`.

```text
src/generated/big.rs  Rust
  count: total
  default: file.lines = 500
  rule 2: where languages.Rust && generated -> hardcore
    matched generated: path "src/generated_*.rs"
  effective: file.lines = 100
```

`--limit` and `--ignore` append rules after the config's; a bare `--limit`
lands before named ones whatever the flag order, and a config `ignore` still
stops the file. Two bare limits, a language twice or a bad value exit `2`.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | No file exceeds its limit |
| `1` | Violations found — the codebase needs attention |
| `2` | Operational error — the check never ran: malformed or unreadable config, unknown language, invalid override glob, missing scan path, I/O failure, bad CLI arguments |

### Examples

```bash
linecop --baseline 90                 # warn at 90% of every cap
linecop --baseline 90 --top 10        # the ten closest files, worst first
linecop --limit 300 src/              # one-off cap over the config
linecop --limit 500 --limit Rust=300 src/
linecop --ignore 'vendor/**' --count code src/
linecop --baseline 90 --format paths | ejectest apply src/ --files-from -
linecop --hidden                      # include dot-directories
linecop schema > linecop-schema.json  # JSON Schema for editors
```

`--top` ranks capped files by worst gauge ratio, overage and path, one row
each. `---` marks over the limit and `~~~` near it; `--baseline` sets the exit
code, and `--format paths` is rejected.

JSON output carries `path`, `language`, each file gauge with its limit and baseline, the `scopes` array, and a `status` on the file and each scope.

## Library

`run` checks a path, `explain` renders one file's resolved caps, and
`check_content` checks a buffer that is not on disk; the path selects rules but
is never read, and `language` overrides extension or shebang detection. The
stable API is those three, the `config` model, `CheckReport`, `Gauge`,
`ScopeGauge`, `Format` and `report::print`; `cargo doc --open` has the full
reference. `comment` and `counter` are internal.

```rust
let report = linecop::check_content(path, source, &config, None, 100)?;
```

## Configuration

Create a `.linecop.yaml` in your project root; linecop walks up to the nearest
one, else `.config/linecop.yaml`, stopping at the repository root or outside one.
`--config-search root` walks on to `/`; `--config` skips the search.

```yaml
limits:
  Rust: 500                    # scalar: the file line cap
  Python:
    file: 400
    comment: 12                # one comment block
    comments: 40               # comment lines in the file
  Markdown:
    file: { lines: 200, bytes: 14000, message: split the guide }
scopes:
  comment: { gap: 0, message: split that comment }  # 0 splits at a blank line

count_mode: total              # total | code | code-comments
overrides:
  - pattern: "src/generated_*.rs"
    limit: 1000                # alias for file.lines
  - pattern: "CONTRIBUTING.md"
    max_bytes: 14000           # alias for file.bytes
  - pattern: "RESEARCH.md"
    exclude: true

exclude_dirs: [target]
include_hidden: false          # scan .just/scripts, .github/scripts, ...
```

Language names follow [tokei](https://github.com/XAMPPRocky/tokei#supported-languages) in any case, so `Bash` caps `BASH` and naming one twice is an error. Name, extension, then shebang decides, so a bash hook counts as `BASH`.

A scalar `limits` value caps `file`; a map caps `file`, `comment` (one block)
and `comments` (every comment line). Caps are lines or `{ lines, bytes }`.

A cap's one-line `message` prints once per measure per file on over and near rows; the cap wins, then `scopes.<measure>.message`, then the built-in sentence, and `scopes.file.message` is the file cap's fallback.

`comment` and `comments` exist without a `scopes` key, and `scopes` tunes them. `gap` allows blank lines inside one block (default `any`, `0` splits at a blank line), and a block breach names its range, e.g. `--- src/lib.rs:40-52: comment 13 lines (limit: 12, +1 over; split that comment)`.
`comment` needs a language in the comment-cap table (`JSON` and `Markdown` fail); `comments` rejects a literate language; both exit `2`.

`scopes.<name>` defines a custom measure with `select: comment-block` (one gauge per block) or `comment-lines` (one per file), an optional case-sensitive `contains`, `gap` for blocks and a required `message`; an unknown name is an error.

```yaml
scopes:
  todo: { select: comment-block, contains: TODO, gap: 0, message: too many TODOs }
  todo_total: { select: comment-lines, contains: TODO, message: too many TODOs }
```

`count_mode` governs only the file gauge; `comments` counts the full-line comments tokei sees, so trailing snippets and code-sharing block lines stay out.

An override pattern is a `.gitignore` line read from `root`, so it matches wherever you scan:

| Pattern | Matches |
|---------|---------|
| `RESEARCH.md` | that name at any depth |
| `src/*.rs` | `.rs` files directly in `src/` |
| `src/**/*.rs` | `.rs` files anywhere under `src/` |
| `/build.rs` | `build.rs` at the top only |
| `vendor/` | every file under any `vendor` directory |

The first match wins; `!` negation is not supported, so order the overrides.

An override sets `file`, `comment` or `comments`; `limit` and `max_bytes` alias `file.lines` and `file.bytes`, setting both spellings is an error, and unset fields keep the language's cap.

A line limit does not bound paragraphs, so `file.bytes` caps size too: `CONTRIBUTING.md: 31204 bytes (max_bytes: 14000, +17204 over)`.

### Config in `.config/`

Point `root` at the repo, a path from the config's directory; override patterns and a bare `linecop` follow it.

```yaml
# .config/linecop.yaml
root: ..
limits: { Markdown: 200 }
overrides: [{ pattern: "CHANGELOG.md", exclude: true }]
```

Dot-prefixed paths need `include_hidden: true` or `--hidden`; VCS and gitignored paths stay out.

## Agent skill

[`skills/linecop`](skills/linecop/SKILL.md) teaches an agent to check headroom with `--baseline` before growing a file.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for coding conventions and guidelines.

## License

[MIT](LICENSE)
