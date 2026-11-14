// docs/src/readme.typ — the source of README.md, rendered by
// docs/generate-md.sh with typlite. The version, the action inputs and
// outputs, the release targets and every site link come from
// www/generated/facts.json and www/utils/routes.typ, so the file cannot drift
// from the crate and the site.
#import "lib.typ": code, doc-title, fact, www-link

#metadata((
  output: "README.md",
)) <linecop-md>

#let name = fact("name")
#let version = fact("version")
#let repo = fact("repository")
#let slug = repo.split("github.com/").last()
#let targets = fact("release").targets.map(t => code(t.target))

#doc-title[#name]

#link(repo + "/actions/workflows/ci.yml")[
  #html.elem("img", attrs: (
    src: repo + "/actions/workflows/ci.yml/badge.svg",
    alt: "CI",
  ))
]
#link("https://crates.io/crates/" + name)[
  #html.elem("img", attrs: (
    src: "https://img.shields.io/crates/v/" + name + ".svg",
    alt: "crates.io",
  ))
]

Language-aware file size linter. It patrols your code base for per-language
line limits, counted by #link("https://github.com/XAMPPRocky/tokei")[tokei].

= Installation

#raw(
  "cargo install " + name + "\nnix run github:" + slug,
  lang: "bash",
  block: true,
)

Prebuilt binaries for #targets.slice(0, -1).join(", ") and #targets.last()
are on the #link(repo + "/releases")[releases page]. The
#www-link("install")[installation page] covers each path.

= GitHub actions

#raw(
  "- uses: "
    + slug
    + "@v"
    + version
    + "\n  with: { paths: src/, args: --top 10 }",
  lang: "yaml",
  block: true,
)

The composite action installs and verifies the release binary, runs
#code("--format json"), annotates over rows as errors and near rows as
warnings, and writes a step summary.

#let input-rows = ()
#for (input, spec) in fact("action").inputs {
  input-rows.push(code(input))
  input-rows.push(
    if spec.default == "" {
      spec.description
    } else {
      [#spec.description Default: #code(spec.default).]
    },
  )
}
#table(
  columns: (auto, 1fr),
  [Input], [Description], ..input-rows,
)

#let output-rows = ()
#for (output, spec) in fact("action").outputs {
  output-rows.push(code(output))
  output-rows.push(spec.description)
}
#table(
  columns: (auto, 1fr),
  [Output], [Description], ..output-rows,
)

The install step exits #code("1") for an unsupported platform or architecture,
a missing or invalid release tag, or a failed download or checksum. The check
step exits #code("2") when linecop cannot run, and otherwise passes linecop's
status through: #code("1") when a file is at or above the baseline,
#code("0") when none is. Windows runners fail with a WSL hint.

= Usage

#raw(
  "linecop [PATH] [OPTIONS]  |  linecop [PATH] <COMMAND>\nlinecop explain <FILE> [OPTIONS]",
  lang: "bash",
  block: true,
)

== Options

#table(
  columns: (auto, 1fr),
  [Option], [Description],
  [#code("-c, --config <FILE>")],
  [Config file path, or #code("-") for stdin (default: auto-detected).],

  [#code("--config-search <repo\\|root>")],
  [Where to stop looking for a config. #code("repo") (default) stops at the repository root. #code("root") walks to the filesystem root.],

  [#code("--no-config")],
  [Skip discovery and use the built-in 500-line default, without the warning.],

  [#code("--limit <[LANG=]LINES>")],
  [Append a rule. A bare value caps all files. #code("LANG=") caps one language.],

  [#code("--ignore <PATTERN>")],
  [Append a #code(".gitignore") rule from the config's root. Repeatable.],

  [#code("--count <total\\|code\\|code-comments>")],
  [Count mode, overriding #code("count").],

  [#code("-q, --quiet")], [Suppress output (exit code only).],
  [#code("--format <text\\|json\\|paths>")],
  [Output format (default: #code("text")).],

  [#code("--baseline <PERCENT>")],
  [Report files at or above this percentage of their limit, 1 to 100 (default: #code("100")).],

  [#code("--top <N>")],
  [Show the N files with the least headroom, worst first. #code("--baseline") still decides the exit code.],

  [#code("--hidden")],
  [Scan dot-prefixed files and directories, overriding #code("hidden").],

  [#code("--color <auto\\|always\\|never>")], [Control color output.],
  [#code("--no-config-warning")],
  [Suppress the warning when no config file exists.],
)

#code("init") writes #code("version: 1") and #code("default: 500"),
#code("schema") prints the JSON Schema, and #code("explain") prints the count
mode, each matching rule and its group selector, then the final caps. Ignored
and capless files say so. A bad path exits #code("2").

#code("--limit") and #code("--ignore") append rules after the config's. A bare
#code("--limit") lands before named ones, a config #code("ignore") still stops
the file, and bad values exit #code("2").

== Exit codes

#table(
  columns: (auto, 1fr),
  [Code], [Meaning],
  [#code("0")],
  [No file is at or above the baseline. With the default #code("100"), no file is over its cap],

  [#code("1")],
  [At least one file is at or above the baseline. With the default #code("100"), at least one file is over its cap],

  [#code("2")],
  [Operational error. The check never ran. Malformed or unreadable config, unknown language, invalid pattern, missing scan path, I/O failure or bad CLI arguments],
)

== Examples

#raw(
  "linecop --baseline 90                 # warn at 90% of every cap\nlinecop --baseline 90 --top 10        # the ten closest files, worst first",
  lang: "bash",
  block: true,
)

#code("--top") ranks capped files by worst gauge, overage and path.
#code("---") marks over, #code("~~~") near, and #code("--baseline") sets the exit
code. #code("--format paths") rejects the pair, and JSON adds a #code("status").

= Library

#code("run") checks a path and returns #code("Result<bool>"), #code("explain")
renders one file's caps, and #code("check_content") checks a buffer and returns
#code("Result<CheckReport>"). The stable API is those,
#code("config"), #code("CheckReport"), #code("FileReport"), #code("Gauge"),
#code("ScopeGauge"), #code("Format") and #code("report::print"). Run
#code("cargo doc --open") for the rest. The #www-link("library")[library page]
covers usage.

#raw(
  "let report = linecop::check_content(path, source, &config, None, 100)?;",
  lang: "rust",
  block: true,
)

= Configuration

linecop reads the nearest #code(".linecop.yaml") or
#code(".config/linecop.yaml"), walking up to the repository root.
#code("--config-search root") goes to the filesystem root, and
#code("--config") skips the search.

#raw(
  "version: 1\ncount: total\ndefault:\n  file: 500\nrestrictions:\n  source:\n    comment-block: 4\n    comment-lines: 40\n  docs:\n    file: 200\ngroups:\n  generated:\n    - path: \"src/generated_*.rs\"\nrules:\n  - where: generated\n    apply: ignore\n  - where: languages.Markdown\n    apply: docs",
  lang: "yaml",
  block: true,
)

#code("version") defaults to #code("1"), and linecop rejects unknown keys. A
cap is a line count or #code("{ lines, bytes, message }"), and #code("false")
disables a measure. Rules run in order. Each match overlays its restriction on
the #code("default"), and #code("ignore") stops the file. A group holds
#code("path") and #code("language") selectors. Both keys in one selector
have to match, and entries are alternatives. The #www-link("configuration")[configuration page] covers
scopes, #code("root"), #code("hidden") and every key. The
#www-link("schema")[schema page] has the JSON Schema.

= Agent skill

#link("skills/linecop/SKILL.md")[#code("skills/linecop")] tells an agent to
check headroom with #code("--baseline") before growing a file. The
#www-link("skill")[skill page] covers installation.

= Docs

The #www-link("index")[docs site] covers #www-link("install")[installation],
#www-link("usage")[usage], #www-link("configuration")[configuration],
#www-link("schema")[schema], the #www-link("library")[library API], the
#www-link("action")[GitHub Action], the #www-link("skill")[agent skill] and the
#www-link("changelog")[changelog].

= Contributing

See #link("CONTRIBUTING.md")[CONTRIBUTING.md] for conventions, the gates and
the release process.

= License

#link("LICENSE")[MIT].
