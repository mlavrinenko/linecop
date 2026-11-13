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
linecop --baseline 90 --format paths | ejectest apply src/ --files-from -
linecop --hidden                      # include dot-directories
linecop schema > linecop-schema.json  # JSON Schema for editors
```

JSON output is one object per violating file with `path` and `language`, plus
`lines`, `limit` and `baseline-limit` for a file line cap, and `bytes`,
`max_bytes` and `baseline-max-bytes` for a byte cap. A scope-only breach has
none of those. Its `scopes` array lists each breaching scope with `scope`,
`start`/`end` (1-based, blocks only), `count`, `limit`, `baseline-limit`, `bytes`,
`max_bytes`, `baseline-max-bytes` and `message`, each when it applies.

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

Language names follow [tokei](https://github.com/XAMPPRocky/tokei#supported-languages)
in any case, so `Bash` caps what tokei calls `BASH`, and naming one language
twice is an error. tokei goes by file name, extension, then shebang, so a hook
with `#!/usr/bin/env bash` counts as `BASH`.

A scalar `limits` value is the `file` line cap; a map caps each scope: `file`
the whole file, `comment` one block, `comments` every comment line in it. A cap
is a line count or `{ lines, bytes }`, and either metric can breach. `comments`
takes lines only; a `comment` byte cap measures comment text (delimiters in, code out).

A cap may also carry a one-line `message`, printed once per measure per file on
over and near rows. The cap's message wins, then `scopes.<measure>.message`,
then the built-in sentence. A later rule that changes a cap owns its message, so
an omitted one falls back to the scope, never to the broader cap.
`scopes.file.message` is the file cap's fallback, and `file` takes only that key.

`comment` and `comments` exist without a `scopes` key; `scopes` tunes them.
`gap` allows that many blank lines inside one block (default `any`, `0` splits
at a blank line). A block breach names its range: `--- src/lib.rs:40-52: comment
13 lines (limit: 12, +1 over; split that comment)`. `comment` needs a language
in the comment-cap table, so `JSON` and `Markdown` fail at load (exit `2`);
`comments` rejects a literate language, as tokei counts its prose as comments.
An override reaching either fails the same way at check time.

`scopes.<name>` defines a custom measure: `select: comment-block` (one gauge
per block, lines and bytes) or `select: comment-lines` (one per file, lines
only), an optional case-sensitive `contains`, `gap` for blocks, and a required
`message`. `default`, a restriction and a rule name it; an unknown name is an error.

```yaml
scopes:
  todo: { select: comment-block, contains: TODO, gap: 0, message: too many TODOs }
  todo_total: { select: comment-lines, contains: TODO, message: too many TODOs }
```

`count_mode` governs only the file gauge. `comments` is independent and counts
the full-line comments tokei sees: a trailing `// note` after code and the
code-sharing first line of a trailing `/* ... */` do not count; continuations do.

An override pattern is a `.gitignore` line read from `root`, so it matches wherever you scan:

| Pattern | Matches |
|---------|---------|
| `RESEARCH.md` | that name at any depth |
| `src/*.rs` | `.rs` files directly in `src/` |
| `src/**/*.rs` | `.rs` files anywhere under `src/` |
| `/build.rs` | `build.rs` at the top only |
| `vendor/` | every file under any `vendor` directory |

The first match wins; `!` negation is not supported, so order the overrides.

An override sets `file`, `comment` or `comments`; `limit` and `max_bytes` alias
`file.lines` and `file.bytes`, and setting both spellings of one field is an
error. A field the override leaves unset keeps the language's cap for that scope.

A line limit does not bound paragraphs, so `file.bytes` caps size too. The file
breaches when either is over: `--- CONTRIBUTING.md: 31204 bytes (max_bytes:
14000, +17204 over)`. Override caps need no `limits` entry: `docs/*.typ` with
`limit: 300` holds with no `Typst` key.

### Config in `.config/`

Keep tool configs in `.config/`? Point `root` at the repo with a path from the
config file's directory; override patterns and a bare `linecop` follow it.

```yaml
# .config/linecop.yaml
root: ..  # the repo, one level up
limits:
  Markdown: 200
overrides:
  - pattern: "CHANGELOG.md"  # from root, reaches ./CHANGELOG.md
    exclude: true
```

A bare `linecop` and `-c` both read it the same, so it needs `root: ..` either way.

Dot-prefixed paths are skipped unless `include_hidden: true` or `--hidden` is
set; then VCS metadata and gitignored paths still stay out.

## Agent skill

[`skills/linecop`](skills/linecop/SKILL.md) teaches an agent to check headroom
with `--baseline` before growing a file; link it into its skills directory.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for coding conventions and guidelines.

## License

[MIT](LICENSE)
