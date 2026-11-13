# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- `explain FILE` prints the effective count mode, the `default`, every matching
  rule with the group selector that matched and the caps it applied, and the
  final caps; CLI `--limit` and `--ignore` rules show in the chain. An ignored
  or capless file says so, and a missing or unscannable path exits `2`
- `--top N` prints the N capped files with the least headroom, one row per
  file for its worst gauge, sorted by ratio, overage and path. `---` marks a
  gauge over its limit, `~~~` one at or above `--baseline`; a near row keeps
  the measure's message, the exit code follows `--baseline`, and JSON selects
  the top files with every gauge and a `status`
- CLI limit overrides. `--limit [LANG=]LINES` appends a rule after the
  config's, bare for every file and `LANG=` for one language; a bare limit
  lands before every named one whatever the flag order, and a config `ignore`
  still stops the file. `--ignore PATTERN` appends a gitignore-style ignore
  rule, `--count` overrides the count mode, `--no-config` skips discovery and
  starts at 500 without the missing-config warning, and `--config -` reads the
  config from stdin with the working directory as its root. Two bare values, a
  language named twice, a bad number or a bad pattern exit `2`
- Scoped caps in `limits` and `overrides`. `limits` takes a scalar (the `file`
  line cap) or a `{ file, comment, comments }` map, and each cap is a line
  count or `{ lines, bytes }`; `comments` takes lines only. `comment` caps one
  comment block and reports its 1-based range; `comments` caps all comment
  lines in the file from tokei's count, independent of `count_mode`. `scopes`
  tunes the built-in scopes and defines custom ones. An override's unset cap
  fields fall back to the language's cap for that scope, and `limit`/`max_bytes`
  remain aliases for `file.lines`/`file.bytes`
- Custom scopes. `scopes.<name>` defines a measure with `select: comment-block`
  or `comment-lines`, an optional case-sensitive `contains` substring, `gap` for
  blocks and a required `message`. A `default`, restriction or rule names it
  like a built-in; an unknown name is a config error. `contains` filters comment
  nodes before gap merging, and a `comment-lines` scope counts matching lines
  per file and takes lines only
- Cap messages. Every cap takes a one-line `message`, printed once per measure
  per file on over and near rows. The cap's message wins over
  `scopes.<measure>.message`, which wins over the built-in sentence; a later
  rule that changes a cap drops an unset message instead of inheriting the
  broader one, and `scopes.file.message` is the file cap's fallback
- `check_content`, a library entry point that checks an in-memory buffer with an
  explicit or detected language and no filesystem read. Groups, rules, count
  mode and every cap apply exactly as in `run`

### Changed

- **Breaking:** JSON output gains a `scopes` array on every violation. Each
  entry names a breaching `scope` and carries `start`/`end` for a comment block,
  `count`/`limit`/`baseline-limit` for lines, `bytes`/`max_bytes`/
  `baseline-max-bytes` for bytes, and `message`, each only when it applies

- **Breaking:** the minimum supported Rust version is 1.90, up from 1.85, for
  ast-grep's tree-sitter grammars

- A `comments` cap on a literate language (Markdown, MDX, Plain Text) is
  rejected, in `limits` at load and in an override when the file is reached,
  because tokei counts its prose as comments. A `comment` cap on a language
  outside the comment-cap table (`JSON`, `Markdown`) is rejected the same way.
  Both exit `2`
- Releases publish with a short-lived token from
  `rust-lang/crates-io-auth-action` through crates.io Trusted Publishing, so the
  workflow keeps no expiring `CARGO_REGISTRY_TOKEN`

## 0.8.1 - 2026-10-28

### Fixed

- A `limits` key caps its language under any spelling tokei parses. `Bash`
  passed validation but capped nothing, since tokei names the language `BASH`;
  now `Bash`, `bash` and `BASH` all cap it, and naming one language twice is a
  config error
- An override's `limit` and `max_bytes` stand without a `limits` entry for the
  file's language. linecop counted only the languages named in `limits`, so an
  override on any other language matched no file and did nothing; now, when an
  override sets a cap, every language is counted

## 0.8.0 - 2026-10-19

### Added

- `root` config key: the directory the config describes, as a path from the
  config file's directory. Override patterns resolve from it, and with no `PATH`
  argument linecop scans it, printing paths from the working directory (`./`
  when it is the working directory). So a `.config/linecop.yaml` with
  `root: ..` gives the same verdict as a `.linecop.yaml` at the top. A `root`
  that is no directory is a config error. Without `root`, nothing changes

- Discovery looks for `.config/linecop.yaml` too: each directory on the walk
  is checked for `.linecop.yaml`, then `.config/linecop.yaml`. A found file
  reads exactly as under `--config`, so it needs `root: ..`. The warning for a
  missing config names both places

## 0.7.0 - 2026-10-03

### Added

- Config discovery walks up from the scanned path (canonicalized) past the
  working directory and stops after the repository root: the first directory
  holding `.git`, `.jj`, `.hg` or `.svn`. Outside a repository it still stops at
  the working directory. `--config-search root` walks to the filesystem root
  instead, and `--config` skips the search. Running linecop inside a
  subdirectory no longer falls back to the 500-line default

- An agent skill, `skills/linecop`, that has an agent check headroom with
  `--baseline` before it grows a file, split or raise a limit on purpose, and
  pipe through `--format paths`. Its evals run on a fixture that
  `tests/it/skill_fixture.rs` pins

### Changed

- **Breaking:** an override pattern is a `.gitignore` line, matched by the
  `ignore` crate. `*` no longer crosses `/`, so `src/*.rs` stops at `src/`;
  write `src/**/*.rs` to reach subdirectories. A pattern without a slash, such
  as `RESEARCH.md`, matches at any depth. A `!` pattern is a config error, and
  no override reaches a file outside the config file's directory

### Fixed

- An override pattern is a path from the config file's directory. It used to be
  matched against the path as printed, which carries the scan argument, so
  `src/x.rs` matched nothing under a bare `linecop` (paths there start with
  `./`) or an absolute scan path. A leading `./` in a pattern still works

## 0.6.0 - 2026-10-03

### Added

- `max_bytes` on an override, beside `limit`: a file breaches when it exceeds
  either, and the report names which (`31204 bytes (max_bytes: 14000, +17204
  over)`). Bounds a file whose lines are paragraphs, which grows in bytes and
  not in lines. `--baseline` applies to it, and JSON output gains `bytes`,
  `max_bytes` and `baseline-max-bytes` for a file that has the key

## 0.5.0 - 2026-10-03

### Changed

- Operational errors (malformed or unreadable config, unknown language, invalid
  override glob, missing scan path, I/O failure, `init` refusing to overwrite)
  now exit `2` instead of `1`, so a broken gate no longer reads as violations.
  `1` still means violations found

## 0.4.0 - 2026-08-15

### Added

- `include_hidden` config key and `--hidden` flag: scan dot-prefixed files and
  directories (e.g. `.just/scripts`), which were previously invisible to every
  limit unless passed as an explicit scan root. Off by default; VCS metadata
  (`.git`, `.hg`, `.svn`, `.jj`) stays excluded and ignore files still apply

## 0.3.0 - 2026-06-04

### Added

- `--format=paths` output format: prints only violating file paths, one per line,
  for piping to other tools (e.g. `ejectest apply src/ --files-from -`)
- `--baseline=<PERCENT>` flag: reports files at or above the given percentage of
  their limit (1-100). Default is 100 (backward-compatible: only files strictly
  over the limit)
- JSON output now includes `baseline-limit` field for each violation

## 0.2.0 - 2026-04-13

### Added

- `init` now embeds a `yaml-language-server` schema comment pointing to the
  versioned JSON Schema on GitHub (e.g. `v0.2.0`)
- `init --schema <URL>` to specify a custom schema URL
- `init --no-schema` to omit the schema comment entirely

## 0.1.0 - 2026-03-10

### Added

- Language-aware file line counting powered by tokei
- Per-language line limits via `.linecop.yaml` configuration
- Per-path glob overrides with custom limits or exclusions
- Count modes: total, code-only, code+comments
- JSON and text output formats
- `init` subcommand to generate starter config
- `schema` subcommand to print JSON Schema for config validation
- `--quiet` mode for CI integration (exit code only)
- `--color` flag for explicit color control
- JSON Schema file with yaml-language-server support
- Configurable directory exclusions
- Configless mode: runs with 500-line default when no `.linecop.yaml` is found
- Upward config search: traverses from scan path to CWD to find `.linecop.yaml`
- `--no-config-warning` flag to suppress the missing-config warning
- Landing page (`www/index.html`) and logo (`www/logo.svg`)
- GitHub Pages deployment workflow (`.github/workflows/pages.yml`)
