// docs/src/skill.typ — the source of skills/linecop/SKILL.md, rendered by
// docs/generate-md.sh with typlite. An agent loads SKILL.md whole whenever the
// skill triggers, so it keeps what a user of linecop needs and nothing about
// this repository. The frontmatter stays a plain string: typlite cannot emit
// YAML, so the generator writes it with yq.
#import "lib.typ": doc-title

#metadata((
  output: "skills/linecop/SKILL.md",
  frontmatter: (
    name: "linecop",
    description: "Budget a file's size before writing to it, in any repo with a `"
      + ".linecop.yaml` or `.config/linecop.yaml`. linecop caps every file by "
      + "lines (or bytes) per language. Load this before growing an existing "
      + "file, and whenever size comes up without the tool's name: \"this file "
      + "is too long\", \"the size gate is failing\", \"split this module\", "
      + "\"what is near the limit\", \"how much room is left\". Covers the "
      + "`--baseline` headroom check, where a file's limit comes from, splitting "
      + "versus raising a limit, and `--format paths`/`json`/`-q` for scripts "
      + "and gates.",
  ),
)) <linecop-md>

#doc-title[linecop]

The gate fails any file over its limit. Learn the limit before you write, so
you spend the change on the work, not on squeezing a file back under.

= Before growing a file

```sh
linecop --baseline 85   # every file at 85%+ of its limit; default 100 = only violations
linecop --top 10        # the ten closest files, worst first
```

`--top N` ranks every capped file by its worst gauge and shows the N closest,
one row each, `---` over the limit, `~~~` at or above `--baseline` and no mark
below. It does not change the exit code.

If the file you are about to grow appears in the list, decide the split first and put
the new code in its new home from the start. Do not make room by deleting
comments, joining lines or compressing prose.

Trust linecop's numbers, not `wc -l`: `count` decides the file gauge, while
`comment-lines` counts comment lines independently. A violation already there
is not yours to fix in passing. Name it and move on.

= Limit resolution

`.linecop.yaml` (else `.config/linecop.yaml`), the nearest one walking up from
the scanned path to the repository root (the working directory outside a
repository). Read it before writing, not after the gate trips.

`linecop explain FILE` prints the count mode, the `default`, every matching
rule with the group selector that matched and the caps it applied, and the
effective caps. Reach for it when a file's limit is not the one you expected.
linecop leaves an ignored file uncapped, and the explanation still reports the
rule that stopped it.

- `version`: optional, defaults to `1`. Old keys are errors.
- `default`: the cap set every file starts from. Omitted keeps `{file: 500}`,
  `false` starts empty, a map replaces it. A cap is a line count or
  `{ lines, bytes, message }`. `false` disables one measure.
- `restrictions`: named partial cap sets a rule overlays field by field. A
  changed cap owns its `message`. An omitted one falls back to
  `scopes.<measure>.message`, then the built-in sentence. `scopes.file.message`
  is the file cap's fallback.
- `groups`: named lists of `{ path, language }` selectors. The two keys
  both have to match. Entries are alternatives. `path` is a `.gitignore`
  line from `root`.
- `rules`: ordered `{ where, apply }` entries. `where` is a boolean over group
  names and `languages.<name>` with `&&`, `||`, `!` and parentheses. `apply` is
  a restriction name, an array of them, or `ignore`, which stops the file.
- `scopes`: linecop builds in `comment-block` (one gauge per block, lines and
  bytes) and `comment-lines` (one per file, lines only). Tune `gap`,
  `contains` and `message`, or define a custom scope with `select` and a
  required `message`.
- `count`: `total` (default), `code`, or `code-comments`.
- `root`, `hidden`: the tree the selectors read from, and whether dot-paths are
  scanned. A config in `.config/` sets `root: ..`.

= Override from the command line

`--limit [LANG=]LINES` appends a rule after the config's: `--limit 300` caps
every file and `--limit Rust=300` one language, spaces and symbols included
(`Plain Text=300`, `C++=300`). A bare limit lands before named ones whatever
the flag order. A language cap wins, and a config `ignore` still stops the file.
`--ignore PATTERN` adds an ignore rule from the config's root. `--count`
overrides `count`, `--hidden` overrides `hidden`, and `--no-config` skips
discovery and starts at 500 without the warning. `--config -` reads the config
from stdin with the working directory as its root. Two bare limits or a
language named twice exit `2`.

= Split, or raise the limit

Split by default, along a real seam: a module, a section, a test file.

Raise only when splitting would hurt: generated code, a data table, a file a
tool requires whole. Use a narrow group and rule, never a broad restriction,
and record why in a comment so the number is not re-litigated:

```yaml
groups:
  generated: [{ path: "src/tables.rs" }]
rules:
  # Generated by scripts/gen_tables.py; edit the script, not this file.
  - { where: generated, apply: ignore }
```

Generated files get `ignore`. Hand-written files with a real reason get a higher
`file` cap in a restriction.

= Scripts and gates

- `-q`: exit code only. `0` when no file is at or above the baseline, `1`
  when at least one is. `2` means the check never ran (bad config, unknown
  language, bad glob), so the gate itself failed, not the file.
- `--format paths`: one path per line. `linecop --format paths | ejectest apply --files-from - src/` moves oversized inline Rust tests out with #link("https://github.com/mlavrinenko/ejectest")[ejectest]. It rejects `--top`.
- `--format json`: `path`, `language` and `status` (`over`, `near` or `ok`) per
  file, plus `lines`, `limit`, `baseline-limit` when a file line cap applies,
  and `bytes`, `max_bytes`, `baseline-max-bytes` when a byte cap applies. A
  scope-only breach has none of those file fields. `scopes` lists each scope
  with `scope`, `start`/`end` (1-based and inclusive, blocks only), `count`,
  `limit`, `baseline-limit`, `bytes`, `max_bytes`, `baseline-max-bytes`,
  `status` and `message`, each when it applies. Under `--top`, selected files
  carry every scope, ok ones included.

= GitHub actions

The composite action installs and verifies the release binary, then annotates
over rows as errors and near rows as warnings:

```yaml
- uses: mlavrinenko/linecop@v0.9.0
  with: { paths: src/, args: --top 10 }
```

The `paths` input is one path to scan, `violations` counts files over, `args`
passes flags through (never `--format`, `-q` or `--quiet`), `version` pins the
binary under `@main` or a SHA ref, and `working-directory` sets where it runs.

= Check a buffer

For a buffer that is not on disk, call
`linecop::check_content(path, source, &config, language, baseline)`. It returns
a `CheckReport` with the same gauges that `run` checks and prints, and never
reads the path, so an editor can check unsaved text. `language` overrides the
extension or shebang when the path names none.

Never parse the text output.
