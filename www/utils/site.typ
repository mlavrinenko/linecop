// Shared site data and the small pieces the pages compose: the manual rail,
// the ANSI terminal, the trace board and captured output panels. The route
// helpers stay in routes.typ; this module only reads and presents.

#import "routes.typ": href, prefix, routes

#let facts = json("../generated/facts.json")
#let scan = json("../generated/scan.json")
#let version = facts.at("version")
#let repository = facts.at("repository")
#let msrv = facts.at("msrv")
#let action-inputs = facts.at("action").at("inputs")
#let action-outputs = facts.at("action").at("outputs")
#let release-targets = facts.at("release").at("targets")

// Coloured captures for the terminal panels; the plain siblings are what the
// example gate compares, and the manual quotes the coloured bytes so every
// panel shows what a reader's terminal shows.
#let scan-capture = read("../generated/scan.ansi")
#let scan-plain = read("../generated/scan.txt")
#let baseline-capture = read("../generated/baseline.ansi")
#let paths-capture = read("../generated/paths.ansi")
#let explain-capture = read("../generated/explain.ansi")
#let clean-capture = read("../generated/clean.ansi")
#let help-capture = read("../generated/help.txt")
#let init-capture = read("../generated/init.yaml")
#let schema-excerpt = read("../generated/schema-excerpt.json")
#let json-excerpt = read("../generated/json-excerpt.json")
#let patrol-config = read("../generated/patrol.yaml")

#let labels = (
  index: "Overview",
  install: "Install",
  usage: "Usage",
  configuration: "Configuration",
  schema: "Schema",
  library: "Library",
  action: "GitHub Action",
  contributing: "Contributing",
  changelog: "Changelog",
  skill: "Agent skill",
)

#let groups = (
  (title: "Start", keys: ("install", "usage")),
  (title: "Configure", keys: ("configuration", "schema")),
  (title: "Integrate", keys: ("action", "library", "skill")),
  (title: "Project", keys: ("contributing", "changelog")),
)

#let flat-routes = (
  "install",
  "usage",
  "configuration",
  "schema",
  "action",
  "library",
  "skill",
  "contributing",
  "changelog",
)

#let label(key) = labels.at(key, default: key)

// ── ANSI colour ─────────────────────────────────────────────────────────────
// linecop prints SGR escapes when `--color always` is set. These helpers turn
// each run into an HTML span with an inline colour, as Typst's own raw output
// does, so the text stays selectable and the browser draws it. The palette is
// One Dark, tuned for the terminal's night ground.
#let _ansi-fg = (
  "30": "#5c6370",
  "31": "#e06c75",
  "32": "#98c379",
  "33": "#e5c07b",
  "34": "#61afef",
  "35": "#c678dd",
  "36": "#56b6c2",
  "37": "#dcdfe4",
  "90": "#7f848e",
  "91": "#e06c75",
  "92": "#98c379",
  "93": "#e5c07b",
  "94": "#61afef",
  "95": "#c678dd",
  "96": "#56b6c2",
  "97": "#ffffff",
)

#let _sgr-apply(state, codes) = {
  let (col, bold) = state
  for part in codes.split(";") {
    if part == "0" or part == "" {
      col = none
      bold = false
    } else if part == "1" {
      bold = true
    } else if part == "22" {
      bold = false
    } else if part == "39" {
      col = none
    } else if part in _ansi-fg {
      col = _ansi-fg.at(part)
    }
  }
  (col, bold)
}

#let _sgr-re = regex("\u{1b}\\[([0-9;]*)m")

#let ansi-spans(body) = {
  let out = ()
  let pos = 0
  let state = (none, false)
  let run(state, text) = {
    let (col, bold) = state
    let style = ()
    if col != none { style.push("color: " + col) }
    if bold { style.push("font-weight: bold") }
    if style == () { text } else {
      html.elem("span", attrs: (style: style.join("; ")), text)
    }
  }
  for m in body.matches(_sgr-re) {
    if m.start > pos { out.push(run(state, body.slice(pos, m.start))) }
    state = _sgr-apply(state, m.captures.at(0))
    pos = m.end
  }
  if pos < body.len() { out.push(run(state, body.slice(pos))) }
  out.join()
}

#let strip-ansi(body) = body.replace(_sgr-re, "")

// A terminal panel: the command in the bar, the captured bytes below. The
// command line is quoted from the same record the gate checked, so a panel
// cannot show a command that did not run.
#let terminal(command, output, exit: none, label: none) = {
  html.elem("figure", attrs: (class: "terminal"))[
    #html.elem("figcaption", attrs: (class: "terminal-bar"))[
      #html.elem("span", attrs: (
        class: "terminal-lamp",
        "aria-hidden": "true",
      ))[]
      #if label != none {
        html.elem("span", attrs: (class: "terminal-label"))[#label]
      }
      #html.elem("span", attrs: (class: "terminal-prompt"))[\$]
      #html.elem("code", attrs: (class: "terminal-command"))[#command]
      #if exit != none {
        let tone = if exit == "0" { "is-pass" } else { "is-fail" }
        html.elem("span", attrs: (class: "terminal-exit " + tone))[exit #exit]
      }
    ]
    #html.elem("pre", attrs: (class: "terminal-body"))[
      #html.elem("code")[#ansi-spans(output)]
    ]
  ]
}

// The manual's captured output uses the same panel as the landing.
#let printout(command, text) = terminal(command, text)

// The line of a capture that contains `needle`, as both the plain text the
// gate checked and the coloured text the page prints. The build fails when the
// needle is absent, so a quoted diagnostic cannot outlive the output.
#let captured-line(capture, needle) = {
  let plain = strip-ansi(capture).split("\n")
  let raw = capture.split("\n")
  let found = none
  for (index, line) in plain.enumerate() {
    if found == none and line.contains(needle) { found = index }
  }
  assert(
    found != none,
    message: "no capture line contains " + needle,
  )
  assert(found < raw.len(), message: "capture line is out of range")
  (plain: plain.at(found), ansi: raw.at(found))
}

#let trace-status(line) = if line.plain.starts-with("---") {
  "over"
} else if line.plain.starts-with("~~~") {
  "near"
} else {
  "ok"
}

// One row of the trace board. A rule sheet can span several report rows; the
// wires in the middle column connect the rule to each row it explains. An
// ignored rule has no report row, and the empty side says why.
#let trace-row(
  key,
  name,
  note,
  fragments,
  outputs: (),
  ignored: none,
) = {
  assert(
    outputs.len() > 0 or ignored != none,
    message: "trace row " + key + " explains nothing",
  )
  let rows = if ignored != none { 1 } else { outputs.len() }
  let yaml = fragments.join("\n…\n")
  html.elem("div", attrs: (class: "trace-row"))[
    #html.elem("div", attrs: (
      class: "rule-sheet",
      style: "grid-row: span " + str(rows),
    ))[
      #html.elem("div", attrs: (class: "rule-head"))[
        #html.elem("span", attrs: (class: "rule-key"))[#key]
        #html.elem("span", attrs: (class: "rule-name"))[#name]
        #html.elem("span", attrs: (class: "rule-note"))[#note]
      ]
      #html.elem("pre", attrs: (class: "rule-yaml"))[#yaml]
    ]
    #if ignored != none {
      html.elem("span", attrs: (
        class: "trace-wire is-ignored",
        "aria-hidden": "true",
      ))[]
      html.elem("div", attrs: (class: "trace-out is-ignored"))[
        #html.elem("span", attrs: (class: "ignore-path"))[#ignored]
        #html.elem("span", attrs: (class: "ignore-note"))[no cap, no row]
      ]
    } else {
      for output in outputs {
        let status = trace-status(output)
        html.elem("span", attrs: (
          class: "trace-wire is-" + status,
          "aria-hidden": "true",
        ))[]
        html.elem("div", attrs: (class: "trace-out is-" + status))[
          #html.elem("code")[#ansi-spans(output.ansi)]
        ]
      }
    }
  ]
}

// ── Manual navigation ───────────────────────────────────────────────────────

#let rail-link(key, current) = {
  let extra = if key == current { ("aria-current": "page") } else { (:) }
  html.elem("a", attrs: (href: href(key)) + extra)[#label(key)]
}

#let rail-nav(current) = {
  for group in groups {
    html.elem("div", attrs: (class: "rail-group"))[
      #html.elem("p", attrs: (class: "rail-group-title"))[#group.title]
      #for key in group.keys {
        rail-link(key, current)
      }
    ]
  }
}

#let rail(current) = html.elem("nav", attrs: (
  class: "rail",
  "aria-label": "Manual navigation",
))[
  #html.elem("p", attrs: (class: "rail-title"))[Manual]
  #rail-nav(current)
]

#let rail-toggle(current) = html.elem("details", attrs: (class: "rail-toggle"))[
  #html.elem("summary")[Manual contents]
  #html.elem("nav", attrs: ("aria-label": "Manual contents"))[
    #rail-nav(current)
  ]
]

#let page-nav(current) = {
  let found = flat-routes.enumerate().find(pair => pair.at(1) == current)
  if found == none {
    return []
  }
  let index = found.at(0)
  let previous = if index > 0 { flat-routes.at(index - 1) } else { none }
  let next = if index + 1 < flat-routes.len() {
    flat-routes.at(index + 1)
  } else { none }
  html.elem("nav", attrs: (class: "page-nav", "aria-label": "Manual pages"))[
    #if previous != none {
      html.elem("a", attrs: (class: "prev", href: href(previous)))[
        #html.elem("span", attrs: (class: "label"))[Previous]
        #html.elem("span", attrs: (class: "page-nav-title"))[#label(previous)]
      ]
    } else {
      html.elem("span")[]
    }
    #if next != none {
      html.elem("a", attrs: (class: "next", href: href(next)))[
        #html.elem("span", attrs: (class: "label"))[Next]
        #html.elem("span", attrs: (class: "page-nav-title"))[#label(next)]
      ]
    } else {
      html.elem("span")[]
    }
  ]
}

// The compact index that closes the landing. Names only: the manual pages own
// the descriptions, and the landing has already spent its prose.
#let manual-index() = html.elem("nav", attrs: (
  class: "index",
  "aria-label": "Manual",
))[
  #html.elem("p", attrs: (class: "index-title"))[The manual]
  #html.elem("ul", attrs: (class: "index-grid"))[
    #for key in flat-routes {
      html.elem("li")[
        #html.elem("a", attrs: (href: href(key)))[
          #html.elem("span", attrs: (class: "index-name"))[#label(key)]
          #html.elem("span", attrs: (class: "index-arrow"))[->]
        ]
      ]
    }
  ]
]

#let code(text, lang: "text", label: none) = {
  if label != none {
    html.elem("p", attrs: (class: "code-label"))[#label]
  }
  raw(text, block: true, lang: lang)
}
