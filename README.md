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

Or grab a Linux/macOS binary from the
[releases page](https://github.com/mlavrinenko/linecop/releases).

## Quick start

```bash
linecop init        # creates .linecop.yaml with sensible defaults
linecop             # scan current directory
```

## Usage

```bash
linecop [PATH] [OPTIONS]
linecop [PATH] <COMMAND>
```

**Options:**

| Option | Description |
|--------|-------------|
| `-c, --config <FILE>` | Config file path (default: auto-detected) |
| `--config-search <repo\|root>` | How far up to look for the config: `repo` (default) stops at the repository root, `root` walks to the filesystem root |
| `-q, --quiet` | Suppress output (exit code only) |
| `--format <text\|json\|paths>` | Output format (default: `text`) |
| `--baseline <PERCENT>` | Report files at or above this percentage of their limit, 1-100 (default: `100`) |
| `--hidden` | Scan dot-prefixed files and directories (overrides `include_hidden`) |
| `--color <auto\|always\|never>` | Control color output |
| `--no-config-warning` | Suppress the warning when no config file is found |

`init` writes a starter config, and `schema` prints the JSON Schema.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | No file exceeds its limit |
| `1` | Violations found — the codebase needs attention |
| `2` | Operational error — the check never ran: malformed or unreadable config, unknown language, invalid override glob, missing scan path, I/O failure, bad CLI arguments |

In a gate recipe, treat `2` as a broken gate rather than as violations.

### Examples

```bash
linecop src/                          # scan a directory
linecop --baseline 90                 # warn at 90% of every cap
linecop --format json --quiet         # JSON for CI
linecop --baseline 90 --format paths | ejectest apply src/ --files-from -
linecop --hidden                      # include dot-directories
linecop schema > linecop-schema.json  # JSON Schema for editors
```

JSON output is one object per violating file with `path` and `language`, plus
`lines`, `limit` and `baseline-limit` when a file line cap applies, and `bytes`,
`max_bytes` and `baseline-max-bytes` when a byte cap applies. A scope-only
breach has none of those file fields. Its `scopes` array lists each breaching
scope with `scope`, `start`/`end` (1-based, inclusive; blocks only), `count`, `limit`,
`baseline-limit`, `bytes`, `max_bytes`, `baseline-max-bytes` and `message`,
each when it applies.

## Configuration

Create a `.linecop.yaml` in your project root. linecop walks up from the scanned
path to the nearest `.linecop.yaml`, else `.config/linecop.yaml`, and stops after
the repository root (`.git`, `.jj`, `.hg` or `.svn`), or at the working directory
outside one. `--config-search root` walks on to `/`; `--config` skips the search.

```yaml
limits:
  Rust: 500                    # scalar: the file line cap
  Python:
    file: 400
    comment: 12                # one comment block
    comments: 40               # comment lines in the file
  Markdown:
    file: { lines: 200, bytes: 14000 }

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

Language names follow [tokei](https://github.com/XAMPPRocky/tokei#supported-languages)
in any case, so `Bash` caps what tokei calls `BASH`; naming one language twice
is an error. tokei goes by file name, extension, then shebang: a hook with no
extension and `#!/usr/bin/env bash` counts as `BASH`.

A scalar `limits` value is the `file` line cap, so `Rust: 500` also means
`file: 500` or `file: { lines: 500 }`. A map caps each scope: `file` the whole
file, `comment` one comment block, `comments` every comment line in it. Every
cap is a line count or `{ lines, bytes }`; a file or block breaches when either
metric exceeds its cap. `comments` takes lines only; a `comment` byte cap
measures comment text itself (delimiters in, code out).

`comment` and `comments` exist without a `scopes` key; `scopes` tunes them.
`gap` allows that many blank lines inside one block (default `any`, so blank
lines never split it; `0` splits at a blank line), and `message` is reported with
a breach. A block breach names its range, as in `--- src/lib.rs:40-52: comment
13 lines (limit: 12, +1 over; split that comment)`. `comment` needs a language
in the comment-cap table, so `JSON` and `Markdown` are rejected at load (exit
`2`); `comments` on a literate language (Markdown, MDX, Plain Text) is rejected
as well, because tokei counts its prose as comments. An override that reaches
either kind of file fails the same way at check time (exit `2`).

`count_mode` governs only the file gauge. `comments` is independent and counts
the full-line comments tokei sees: a trailing `// note` after code and the
code-sharing first line of a trailing `/* ... */` do not count, while that
block's full-line continuation lines do.

An override pattern is a `.gitignore` line, read from the config's `root` (the
directory holding the config file, unless you set one), so it matches the same
files whatever you scan and wherever you run linecop:

| Pattern | Matches |
|---------|---------|
| `RESEARCH.md` | that name at any depth |
| `src/*.rs` | `.rs` files directly in `src/` |
| `src/**/*.rs` | `.rs` files anywhere under `src/` |
| `/build.rs` | `build.rs` at the top only |
| `vendor/` | every file under any `vendor` directory |

The first matching override wins. `!` negation is not supported; order the
overrides instead.

An override sets `file`, `comment` or `comments`. `limit` and `max_bytes` are
aliases for `file.lines` and `file.bytes`; setting both spellings of one field
is an error. A field the override leaves unset keeps the language's cap for
that scope.

A line limit does not bound a file whose lines are paragraphs, so `file.bytes`
caps its size too. The file breaches when either is over, and the report names
which: `--- CONTRIBUTING.md: 31204 bytes (max_bytes: 14000, +17204 over)`.
Override caps need no `limits` entry for the language: `docs/*.typ` with
`limit: 300` holds with no `Typst` key.

### Config in `.config/`

Keep tool configs in `.config/`? Point `root` back at the repo: a path from the
config file's own directory that override patterns and a bare `linecop` use.
Without it both stay at the config file's directory.

```yaml
# .config/linecop.yaml
root: ..  # the repo, one level up
limits:
  Markdown: 200
overrides:
  - pattern: "CHANGELOG.md"  # from root, reaches ./CHANGELOG.md
    exclude: true
```

A bare `linecop` finds it there and judges as a top-level `.linecop.yaml` would.
Under `-c` it reads the same, so it needs `root: ..` either way.

Dot-prefixed files and directories are skipped unless `include_hidden: true`
(or `--hidden`) is set. With it on, `.git`, `.hg`, `.svn` and `.jj` stay out of
the scan, and gitignored paths are still ignored — so a hidden build directory
gets limits without dragging repository metadata in.

## Agent skill

[`skills/linecop`](skills/linecop/SKILL.md) teaches an agent to check headroom
with `--baseline` before growing a file. Copy or link it into your agent's
skills directory, e.g. `~/.claude/skills/linecop`.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for coding conventions and guidelines.

## License

[MIT](LICENSE)
