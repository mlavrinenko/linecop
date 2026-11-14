#import "../templates/layout.typ": page
#import "../utils/site.typ": (
  ansi-spans, landing-capture, landing-config, msrv, repository, strip-ansi,
  version,
)

#show: page.with(
  title: "linecop",
  summary: "Finds files over their line, byte and comment limits.",
  route: "index",
  layout: "landing",
)

// The landing is one checked workbench: the config on the left, the report on
// the right. Every marked line carries a step name. landing.js lights every
// line with a matching step in both panels and opens the note named by the
// line. The build asserts every fragment and report row before the page ships,
// so a stale picture fails the gate by name.
#let config-lines = landing-config.trim("\n", at: end).split("\n")
#let report-plain = strip-ansi(landing-capture).trim("\n", at: end).split("\n")
#let report-raw = landing-capture.trim("\n", at: end).split("\n")
#assert(
  report-plain.len() == report-raw.len(),
  message: "the colored report split lost a line",
)

#let has-all(line, needles) = needles.fold(
  true,
  (all, needle) => all and line.contains(needle),
)

#let find-indices(lines, needles, what, prefix: none) = {
  let found = ()
  for (index, line) in lines.enumerate() {
    let prefixed = if prefix == none { true } else { line.starts-with(prefix) }
    if prefixed and has-all(line, needles) { found.push(index) }
  }
  assert(
    found.len() > 0,
    message: what + ": no line matches " + needles.join(", "),
  )
  found
}

#let find-index(lines, needles, what) = {
  let found = find-indices(lines, needles, what)
  assert(
    found.len() == 1,
    message: what + ": expected one line, found " + str(found.len()),
  )
  found.at(0)
}

#let find-exact-index(lines, text, what) = {
  let found = ()
  for (index, line) in lines.enumerate() {
    if line == text { found.push(index) }
  }
  assert(
    found.len() == 1,
    message: what + ": expected one line, found " + str(found.len()),
  )
  found.at(0)
}

#let config-mark(needle, steps, tip) = {
  let index = find-exact-index(config-lines, needle, "config")
  (index: index, steps: steps, tip: tip)
}

#let report-mark(needles, steps, tip, marker: none) = {
  let index = find-index(report-plain, needles, "report")
  if marker != none {
    assert(
      report-plain.at(index).starts-with(marker),
      message: "report line is not " + marker + ": " + needles.join(", "),
    )
  }
  (index: index, steps: steps, tip: tip)
}

#let report-mark-each(needles, steps, tip, prefix: none) = {
  find-indices(report-plain, needles, "report", prefix: prefix).map(index => (
    index: index,
    steps: steps,
    tip: tip,
  ))
}

#let check-marks(marks, what) = {
  for (i, mark) in marks.enumerate() {
    for other in marks.slice(i + 1) {
      assert(
        mark.index != other.index,
        message: what + " has two marks on line " + str(mark.index),
      )
    }
  }
}

// Config marks. The step names are shared with the report so the script can
// light both sides of a relationship in one pass.
#let config-marks = (
  config-mark("count: total", ("lines",), "tip-count"),
  config-mark(
    "  file: { lines: 20, bytes: 3000 }",
    ("default",),
    "tip-default-cap",
  ),
  config-mark(
    "  docs: [{ path: \"docs/**\" }]",
    ("docs",),
    "tip-docs-group",
  ),
  config-mark("  docs: { file: 30 }", ("docs",), "tip-docs-cap"),
  config-mark("      lines: 40", ("lines", "near"), "tip-lines-cap"),
  config-mark("      bytes: 2200", ("bytes",), "tip-bytes-cap"),
  config-mark(
    "      message: split the module",
    ("lines", "bytes"),
    "tip-lines-message",
  ),
  config-mark("    comment-block: 6", ("comments",), "tip-comments-cap"),
  config-mark("    todo: 0", ("todo",), "tip-todo-cap"),
  config-mark(
    "  generated: [{ path: \"src/generated_*.rs\" }]",
    ("ignore",),
    "tip-ignore-group",
  ),
  config-mark(
    "  - { where: generated, apply: ignore }",
    ("ignore",),
    "tip-ignore-rule",
  ),
  config-mark("  - { where: docs, apply: docs }", ("docs",), "tip-docs-rule"),
  config-mark(
    "  - { where: languages.Rust, apply: source }",
    ("lines", "bytes", "comments", "todo"),
    "tip-source-rule",
  ),
  config-mark("  comment-block:", ("comments",), "tip-comments-scope"),
  config-mark(
    "    message: tighten this block",
    ("comments",),
    "tip-comments-scope",
  ),
  config-mark("  todo:", ("todo",), "tip-todo-scope"),
  config-mark("    select: comment-block", ("todo",), "tip-todo-scope"),
  config-mark("    contains: TODO", ("todo",), "tip-todo-scope"),
  config-mark(
    "    message: move the TODO into an issue",
    ("todo",),
    "tip-todo-scope",
  ),
)

// Report marks. Every row has to be there before the page can annotate it.
#let guide = report-mark(
  ("docs/guide.md",),
  ("docs",),
  "tip-docs-out",
  marker: "---",
)
#let release = report-mark(
  ("scripts/release.sh",),
  ("default", "near"),
  "tip-default-out",
  marker: "~~~",
)
#let checkout = report-mark(
  ("src/checkout.rs:", " lines (", "limit: 40"),
  ("lines", "near"),
  "tip-lines-out",
  marker: "---",
)
#let bytes = report-mark(
  ("src/checkout.rs:", " bytes (max_bytes: 2200"),
  ("bytes",),
  "tip-bytes-out",
  marker: "---",
)
#let comment = report-mark(
  ("src/checkout.rs:1-7:", "comment-block"),
  ("comments",),
  "tip-comments-out",
  marker: "---",
)
#let todo = report-mark(
  ("src/queue.rs:1-2:", "todo"),
  ("todo",),
  "tip-todo-out",
  marker: "---",
)
#let render = report-mark(
  ("src/render.rs",),
  ("lines", "near"),
  "tip-near-out",
  marker: "~~~",
)
#let summary = report-mark(
  ("file(s) reported",),
  ("summary",),
  "tip-summary",
)
#let report-marks = (
  (
    guide,
    release,
    checkout,
    bytes,
    comment,
    todo,
    render,
    summary,
  )
    + report-mark-each((" over",), ("summary",), "tip-summary", prefix: "+")
)

#check-marks(config-marks, "config")
#check-marks(report-marks, "report")

// The notes quote numbers from the example. Each assert ties one sentence to
// the capture, so a change in the example has to update the note.
#assert(
  report-plain.at(guide.index).contains("34 lines (limit: 30, +4 over)"),
  message: "the docs row changed",
)
#assert(
  report-plain.at(release.index).contains("18 lines (limit: 20, 90% of limit)"),
  message: "the default row changed",
)
#assert(
  report-plain.at(checkout.index).contains("45 lines (limit: 40, +5 over"),
  message: "the line row changed",
)
#assert(
  report-plain
    .at(bytes.index)
    .contains(
      "2230 bytes (max_bytes: 2200, +30 over)",
    ),
  message: "the byte row changed",
)
#assert(
  report-plain
    .at(comment.index)
    .contains(
      "1-7: comment-block 7 lines (limit: 6, +1 over",
    ),
  message: "the comment row changed",
)
#assert(
  report-plain.at(todo.index).contains("1-2: todo 2 lines (limit: 0, +2 over"),
  message: "the todo row changed",
)
#assert(
  report-plain.at(render.index).contains("37 lines (limit: 40, 92% of limit"),
  message: "the near row changed",
)
#assert(
  report-plain.at(summary.index).contains("5 file(s) reported"),
  message: "the summary changed",
)
#assert(
  report-plain.find(line => line.contains("generated_client")) == none,
  message: "the ignored generated file appears in the report",
)

#let tip(id, title, body) = html.elem("div", attrs: (id: id))[
  #html.elem("strong")[#title]
  #html.elem("p")[#body]
]

#html.elem("section", attrs: (class: "hero"))[
  #html.elem("div", attrs: (class: "hero-inner"))[
    #html.elem("h1", attrs: (class: "hero-deck"))[
      De-bloat whole files and comment blocks with your rules.
    ]
    #html.elem("div", attrs: (class: "hero-aside"))[
      #html.elem("div", attrs: (class: "install-slip"))[
        #html.elem("span", attrs: (class: "prompt"))[\$]
        #html.elem("code")[cargo install linecop]
        #html.elem("span", attrs: (class: "tag"))[v#version]
      ]
      #html.elem("p", attrs: (class: "hero-meta"))[
        #html.elem("span")[MIT]
        #html.elem("span")[Rust #msrv+]
        #html.elem("span")[Linux and macOS]
      ]
    ]
  ]

  #html.elem("div", attrs: (class: "patrol", "data-patrol": ""))[
    #html.elem("figure", attrs: (class: "sheet patrol-config"))[
      #html.elem("figcaption", attrs: (class: "sheet-bar"))[
        #html.elem("a", attrs: (
          class: "sheet-path",
          href: repository + "/tree/main/examples/landing",
        ))[\[examples/landing\]]
        #html.elem("span", attrs: (class: "sheet-prompt"))[\$]
        #html.elem("code", attrs: (class: "sheet-command"))[
          cat #html.elem("a", attrs: (
            class: "sheet-file",
            href: repository + "/blob/main/examples/landing/.linecop.yaml",
          ))[.linecop.yaml]
        ]
      ]
      #html.elem("pre", attrs: (class: "sheet-body"))[
        #html.elem("code")[
          #for (index, line) in config-lines.enumerate() {
            let mark = config-marks.find(mark => mark.index == index)
            let attrs = if mark == none {
              (class: "patrol-line")
            } else {
              (
                class: "patrol-line",
                "data-step": mark.steps.join(" "),
                "data-tip": mark.tip,
                "aria-describedby": mark.tip,
                tabindex: "0",
              )
            }
            html.elem("span", attrs: attrs, line)
          }
        ]
      ]
    ]

    #html.elem("figure", attrs: (class: "terminal patrol-output"))[
      #html.elem("figcaption", attrs: (class: "terminal-bar patrol-bar"))[
        #html.elem("span", attrs: (
          class: "terminal-lamp",
          "aria-hidden": "true",
        ))[]#html.elem("a", attrs: (
          class: "terminal-label terminal-path",
          href: repository + "/tree/main/examples/landing",
        ))[\[examples/landing\]]
        #html.elem("span", attrs: (class: "terminal-prompt"))[\$]
        #html.elem(
          "code",
          attrs: (
            class: "terminal-command patrol-command",
            "data-step": "near",
            "data-tip": "tip-command",
            "aria-describedby": "tip-command",
            tabindex: "0",
          ),
          "linecop --baseline 85 .",
        )
        #html.elem("span", attrs: (
          class: "terminal-exit is-fail",
        ))[exit 1]
      ]
      #html.elem("pre", attrs: (class: "terminal-body"))[
        #html.elem("code")[
          #for (index, line) in report-plain.enumerate() {
            let mark = report-marks.find(mark => mark.index == index)
            let attrs = if mark == none {
              (class: "patrol-line")
            } else {
              (
                class: "patrol-line",
                "data-step": mark.steps.join(" "),
                "data-tip": mark.tip,
                "aria-describedby": mark.tip,
                tabindex: "0",
              )
            }
            html.elem("span", attrs: attrs)[
              // A hand pointer on the first row, the first thing a reader can
              // hover. Bootstrap Icons hand-index (MIT).
              #if index == 0 {
                html.elem("span", attrs: (
                  class: "trace-hint",
                  "aria-hidden": "true",
                ))[
                  #html.elem("svg", attrs: (
                    viewBox: "0 0 16 16",
                    fill: "currentColor",
                  ))[
                    #html.elem("path", attrs: (
                      d: "M6.75 1a.75.75 0 0 1 .75.75V8a.5.5 0 0 0 1 0V5.467l.086-.004c.317-.012.637-.008.816.027.134.027.294.096.448.182.077.042.15.147.15.314V8a.5.5 0 1 0 1 0V6.435l.106-.01c.316-.024.584-.01.708.04.118.046.3.207.486.43.081.096.15.19.2.259V8.5a.5.5 0 0 0 1 0v-1h.342a1 1 0 0 1 .995 1.1l-.271 2.715a2.5 2.5 0 0 1-.317.991l-1.395 2.442a.5.5 0 0 1-.434.252H6.035a.5.5 0 0 1-.416-.223l-1.433-2.15a1.5 1.5 0 0 1-.243-.666l-.345-3.105a.5.5 0 0 1 .399-.546L5 8.11V9a.5.5 0 0 0 1 0V1.75A.75.75 0 0 1 6.75 1M8.5 4.466V1.75a1.75 1.75 0 1 0-3.5 0v5.34l-1.2.24a1.5 1.5 0 0 0-1.196 1.636l.345 3.106a2.5 2.5 0 0 0 .405 1.11l1.433 2.15A1.5 1.5 0 0 0 6.035 16h6.385a1.5 1.5 0 0 0 1.302-.756l1.395-2.441a3.5 3.5 0 0 0 .444-1.389l.271-2.715a2 2 0 0 0-1.99-2.199h-.581a5 5 0 0 0-.195-.248c-.191-.229-.51-.568-.88-.716-.364-.146-.846-.132-1.158-.108l-.132.012a1.26 1.26 0 0 0-.56-.642 2.6 2.6 0 0 0-.738-.288c-.31-.062-.739-.058-1.05-.046zm2.094 2.025",
                    ))[]
                  ]
                ]
              }
              #ansi-spans(report-raw.at(index))
            ]
          }
        ]
      ]
    ]
  ]

  #html.elem("div", attrs: (class: "patrol-notes", hidden: "hidden"))[
    #tip("tip-count", "Count mode")[
      `total` counts every line, including comments and blanks. `code` and
      `code-comments` change what the line cap measures.
    ]
    #tip("tip-default-cap", "Default caps")[
      Every file starts from the default caps. A rule can replace one field and
      keep the rest.
    ]
    #tip("tip-docs-group", "Path group")[
      `docs/**` matches every file under `docs/`. The rule below applies the
      `docs` restriction to that group.
    ]
    #tip("tip-docs-cap", "Docs cap")[
      The `docs` restriction allows 30 lines per file. The default byte cap
      still applies.
    ]
    #tip("tip-lines-cap", "Line cap")[
      The `source` restriction caps Rust files at 40 lines. The count mode
      decides what a line is.
    ]
    #tip("tip-lines-message", "Row message")[
      A cap can carry a message. linecop adds it once to the rows that cap
      produces.
    ]
    #tip("tip-bytes-cap", "Byte cap")[
      A file can pass its line cap and still carry too many bytes. This cap
      checks size in the same run.
    ]
    #tip("tip-comments-cap", "Comment block cap")[
      `comment-block` caps one comment block. The scope below sets where one
      block ends.
    ]
    #tip("tip-todo-cap", "Custom scope")[
      A custom scope can cap a subset of comments. `todo: 0` allows no lines in
      a matching block.
    ]
    #tip("tip-ignore-group", "Generated path")[
      `src/generated_*.rs` names the generated client without listing every
      generated file.
    ]
    #tip("tip-ignore-rule", "Ignore rule")[
      An ignore rule stops resolution. `src/generated_client.rs` is over both
      caps and still gets no row.
    ]
    #tip("tip-docs-rule", "Rule")[
      One rule pairs a `where` selector with a restriction. This one selects
      the path group and applies the docs cap.
    ]
    #tip("tip-source-rule", "Language selector")[
      `languages.Rust` matches every Rust file. One rule applies the whole
      `source` restriction at once.
    ]
    #tip("tip-comments-scope", "Block scope")[
      `gap: 0` keeps adjacent comment lines in one block. The message replaces
      the built-in sentence.
    ]
    #tip("tip-todo-scope", "Custom selector")[
      `select: comment-block` and `contains: TODO` pick the blocks. The scope
      sets its own message.
    ]
    #tip("tip-docs-out", "Over the docs cap")[
      `docs/guide.md` has 34 lines against 30. The row starts with `---`
      because the file is over.
    ]
    #tip("tip-default-out", "Near the default")[
      `scripts/release.sh` matches no rule, so the default 20-line cap applies.
      At 18 lines it passes the 85% baseline.
    ]
    #tip("tip-lines-out", "Over the line cap")[
      `checkout.rs` is 5 lines over its cap. The message comes from the
      restriction, not the rule.
    ]
    #tip("tip-near-out", "Near the same cap")[
      `render.rs` is at 92% of the same cap. `--baseline 85` reports it with
      `~~~` and still exits 1.
    ]
    #tip("tip-bytes-out", "Byte breach")[
      `checkout.rs` is 30 bytes over its 2200-byte cap. The row prints
      `max_bytes`, the key from the config.
    ]
    #tip("tip-comments-out", "Block range")[
      The block at `checkout.rs:1-7` has 7 lines against 6. A scope row prints
      its line range.
    ]
    #tip("tip-todo-out", "Custom row")[
      Both lines in the block contain `TODO`, so the custom scope reports a
      two-line breach.
    ]
    #tip("tip-command", "Baseline")[
      `--baseline 85` reports files at 85% of a cap or more. It changes the
      report and the exit code, not the caps.
    ]
    #tip("tip-summary", "Totals")[
      The summary counts files with a row, then adds the overage for each
      measure. Any over row exits 1.
    ]
  ]

  #html.elem("div", attrs: (
    id: "patrol-tooltip",
    class: "patrol-tooltip",
    role: "tooltip",
    hidden: "hidden",
  ))
]
