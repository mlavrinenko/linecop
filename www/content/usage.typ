#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": (
  baseline-capture, clean-capture, explain-capture, help-capture, json-excerpt,
  paths-capture, printout, scan-capture, version,
)

#show: page.with(
  title: "Usage",
  summary: "Scan a code base and read the report.",
  route: "usage",
)

linecop takes a path, counts the files it recognizes, and checks each file against the caps in the nearest config. The default report lists the files that breach a cap. `--top` and `--baseline` change which rows appear without changing the cap.

== The command

```text
linecop [OPTIONS] [PATH] [COMMAND]
```

`PATH` is the directory to scan. It defaults to the config's `root` when the config sets one, else the current directory. `--config` names a config file, or `-` reads one from stdin. `--no-config` skips discovery and starts from the built-in 500-line default.

Discovery looks for `.linecop.yaml` or `.config/linecop.yaml`, starting at the scan path and walking up. It stops at the repository root by default. `--config-search root` walks to the filesystem root instead. `--no-config-warning` suppresses the warning printed when no config exists.

== Options

#table(
  columns: (auto, auto, 1fr),
  table.header([Option], [Value], [What it does]),
  [`-c, --config`], [`PATH`], [Config file, or `-` for stdin.],
  [`--config-search`],
  [`repo`, `root`],
  [How far discovery walks for a config.],

  [`--no-config`], [], [Skip discovery and use the built-in 500-line default.],
  [`--limit`],
  [`[LANG=]LINES`],
  [Append a line limit. A bare value caps every file, and `Rust=300` caps one language.],

  [`--ignore`],
  [`PATTERN`],
  [Append an ignore pattern, matched from the config's root. Negation is not supported.],

  [`--count`],
  [`total`, `code`, `code-comments`],
  [Count mode, overriding the config.],

  [`-q, --quiet`],
  [],
  [Suppress stdout. The exit code still reports the result.],

  [`--format`],
  [`text`, `json`, `paths`],
  [Output format. The default is `text`.],

  [`--color`],
  [`auto`, `always`, `never`],
  [Color output. The default is `auto`.],

  [`--no-config-warning`], [], [Suppress the warning when no config exists.],
  [`--hidden`],
  [],
  [Scan dot-prefixed paths, overriding the config. VCS metadata stays excluded.],

  [`--baseline`],
  [`1-100`],
  [Report files at or above this percentage of their cap. The default is 100.],

  [`--top`],
  [`N`],
  [Show the N files with the least headroom, worst gauge first.],

  [`-h, --help`], [], [Print help. `-h` prints the summary.],
  [`-V, --version`], [], [Print the version.],
)

linecop rejects `--top` with `--format paths`, and that pair exits with code 2. A bare `--limit` may appear once, and each language gets one limit.

== Exit codes

#table(
  columns: (auto, 1fr),
  table.header([Code], [Meaning]),
  [`0`], [Every capped file is below the reporting line.],
  [`1`],
  [At least one file is over its cap, or at the baseline when `--baseline` is below 100.],

  [`2`],
  [The run could not happen. A bad config, a missing path, an unsupported value, or an I/O failure.],
)

== Formats

The text format prints one row per reported file. `---` marks a file over its cap, `~~~` marks a file at or above the baseline, and a file below the baseline has no mark.

#printout("linecop --baseline 85", baseline-capture)

A clean tree prints the success line and exits 0. This capture comes from `examples/clean`:

#printout("linecop", clean-capture)

`--format json` prints an array of files. Each entry carries `path`, `language`, `status`, and a `scopes` array. A line cap adds `lines`, `limit`, and `baseline-limit`. A byte cap adds `bytes`, `max_bytes`, and `baseline-max-bytes`. A cap message adds `message`. The array holds the files that breach the reporting line, or the files selected by `--top`.

#let json-block = raw(json-excerpt, block: true, lang: "json")
#json-block

`--format paths` prints only the paths, one per line, for a pipe or a file list:

#printout("linecop --format paths", paths-capture)

== Examples

Rank the closest files and report the ones at 85% of a cap:

#printout("linecop --top 5 --baseline 85", scan-capture)

Explain one file without scanning the rest:

#printout("linecop explain src/checkout.rs", explain-capture)

Cap Rust at 300 lines and keep a vendor tree out of the scan:

```sh
linecop --limit Rust=300 --ignore "vendor/**" .
```

Count code lines only:

```sh
linecop --count code .
```

Read a config from stdin:

```sh
cat .linecop.yaml | linecop --config -
```

Include dot-prefixed directories:

```sh
linecop --hidden .
```

Start a config and print the schema:

```sh
linecop init
linecop schema
```

== Full help

#html.elem("details", attrs: (class: "note"))[
  #html.elem("summary")[Captured `linecop --help`]
  #raw(help-capture, block: true, lang: "text")
]

The #link(href("configuration"))[configuration page] covers the file these options read. The #link(href("schema"))[schema page] covers editor support.
