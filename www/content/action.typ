#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": action-inputs, action-outputs, scan, version

#show: page.with(
  title: "GitHub Action",
  summary: "Run linecop in a workflow and annotate the report.",
  route: "action",
)

The composite action installs the linecop release for the runner, verifies its checksum, runs the scan with JSON output, and puts the result where a review can see it. Over rows become error annotations, and near rows become warnings. The step summary carries a table.

== A workflow

#{
  let workflow = (
    "name: linecop\non: [pull_request]\n\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: mlavrinenko/linecop@v"
      + version
      + "\n        with:\n          paths: src/\n          args: --top 10\n"
  )
  raw(workflow, block: true, lang: "yaml")
}

The action runs after a checkout. It puts the binary on `PATH` for the rest of the job, so a later step can call `linecop` directly.

== Inputs

#let input-rows = (
  action-inputs
    .pairs()
    .map(((name, spec)) => {
      let required = if spec.at("required") { "yes" } else { "no" }
      let default = spec.at("default")
      let default-cell = if default == "" { [empty] } else { raw(default) }
      (
        [#raw(name)],
        [#required],
        default-cell,
        [#spec.at("description")],
      )
    })
    .flatten()
)

#table(
  columns: (auto, auto, auto, 1fr),
  table.header([Input], [Required], [Default], [What it does]),
  ..input-rows,
)

`paths` names one path, relative to the working directory. The action splits `args` on whitespace and passes it through to linecop. Do not pass `-q`, `--quiet`, or `--format` in `args`. The action already selects JSON output and rejects any of those flags with exit code 2.

`version` defaults to the ref that called the action. Set it when the workflow pins `@main` or a commit SHA, because those refs do not carry a release tag.

== Outputs

#let output-rows = (
  action-outputs
    .pairs()
    .map(((name, spec)) => (
      [#raw(name)],
      [#spec.at("description")],
    ))
    .flatten()
)

#table(
  columns: (auto, 1fr),
  table.header([Output], [What it contains]),
  ..output-rows,
)

Use the output after the action step:

#{
  let snippet = (
    "- uses: mlavrinenko/linecop@v"
      + version
      + "\n  id: patrol\n- run: echo \"${{ steps.patrol.outputs.violations }} files over\""
  )
  raw(snippet, block: true, lang: "yaml")
}

== Exit codes

The action maps the outcome to an exit code, so a job fails on a breach, an install failure, or a linecop error:

#table(
  columns: (auto, 1fr),
  table.header([Code], [Meaning]),
  [`0`], [Every file is below the reporting line.],
  [`1`],
  [At least one file is over, at the baseline when the workflow passes `--baseline`, or the action could not install the release binary.],

  [`2`],
  [linecop could not run: a bad config, a missing path, or an I/O error. The action also exits 2 when it refuses its own inputs.],
)

An install failure exits 1, the same code as a breach. A linecop operational failure exits 2.

== The step summary

With the `examples/patrol` example, the action writes a summary in this shape:

#{
  let over = scan.filter(file => file.at("status") == "over").len()
  let near = scan.filter(file => file.at("status") == "near").len()
  let rows = scan
    .map(file => {
      (
        "| `"
          + file.at("path")
          + "` | "
          + file.at("language")
          + " | "
          + file.at("status")
          + " | "
          + str(file.at("lines"))
          + "/"
          + str(file.at("limit"))
          + " lines |"
      )
    })
    .join("\n")
  let summary = (
    "## linecop\n\n**"
      + str(over)
      + " over**, "
      + str(near)
      + " near, "
      + str(scan.len())
      + " selected.\n\n| File | Language | Status | Detail |\n| --- | --- | --- | --- |\n"
      + rows
      + "\n"
  )
  raw(summary, block: true, lang: "markdown")
}

The real table also carries a scope name in the detail cell when a scope gauge breaches. The annotation title repeats the path, the count, the cap, and the overage or percentage, so a review comment is readable without opening the log.

== Runner support

The action installs on Linux and macOS runners, on x86_64 and aarch64. On Windows it stops with an error and points at `cargo`. Use WSL or install the binary with `cargo install linecop` in the job.

The #link(href("usage"))[usage page] covers the flags that `args` can pass. The #link(href("configuration"))[configuration page] covers the file the scan reads.
