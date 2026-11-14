// Shared site data and the small pieces the pages compose: the manual rail,
// the scan docket, the gauge, and captured output panels. The route helpers
// stay in routes.typ; this module only reads and presents.

#import "routes.typ": href, prefix, routes

#let facts = json("../generated/facts.json")
#let scan = json("../generated/scan.json")
#let version = facts.at("version")
#let repository = facts.at("repository")
#let msrv = facts.at("msrv")
#let action-inputs = facts.at("action").at("inputs")
#let action-outputs = facts.at("action").at("outputs")
#let release-targets = facts.at("release").at("targets")

#let scan-capture = read("../generated/scan.txt")
#let baseline-capture = read("../generated/baseline.txt")
#let paths-capture = read("../generated/paths.txt")
#let explain-capture = read("../generated/explain.txt")
#let help-capture = read("../generated/help.txt")
#let init-capture = read("../generated/init.yaml")
#let schema-excerpt = read("../generated/schema-excerpt.json")
#let json-excerpt = read("../generated/json-excerpt.json")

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

#let pct(count, limit) = if limit == 0 { 100 } else {
  calc.min(100, calc.round(count * 100 / limit))
}

#let status-class(status) = if status == "over" {
  "is-over"
} else if status == "near" {
  "is-near"
} else {
  "is-ok"
}

#let status-word(status) = if status == "over" {
  "over limit"
} else if status == "near" {
  "near limit"
} else {
  "within limit"
}

#let gauge(count, limit, status: "ok", unit: "lines") = {
  let over = if count > limit { count - limit } else { 0 }
  let aria = str(count) + " " + unit + ", limit " + str(limit)
  let aria = if over > 0 { aria + ", " + str(over) + " over" } else { aria }
  html.elem("div", attrs: (
    class: "gauge",
    role: "img",
    "aria-label": aria,
  ))[
    #html.elem("span", attrs: (
      class: "gauge-fill " + status-class(status),
      style: "width: " + str(pct(count, limit)) + "%",
    ))[]
  ]
}

#let docket-row(file) = {
  let count = file.at("lines")
  let limit = file.at("limit")
  let status = file.at("status")
  let over = if count > limit { count - limit } else { 0 }
  let note = if over > 0 { "+" + str(over) + " over" } else {
    str(pct(count, limit)) + "% of limit"
  }
  let count-text = str(count) + " / " + str(limit)
  html.elem("div", attrs: (class: "docket-row " + status-class(status)))[
    #html.elem("div", attrs: (class: "docket-row-head"))[
      #html.elem("span", attrs: (class: "docket-path"))[#file.at("path")]
      #html.elem("span", attrs: (class: "docket-lang"))[#file.at("language")]
      #html.elem("span", attrs: (class: "docket-count"))[#count-text]
    ]
    #gauge(count, limit, status: status)
    #html.elem("div", attrs: (class: "docket-row-foot"))[
      #html.elem("span", attrs: (class: "status"))[#status-word(status)]
      #html.elem("span", attrs: (class: "docket-over"))[#note]
    ]
  ]
}

#let docket() = {
  let over = scan.filter(file => file.at("status") == "over").len()
  let near = scan.filter(file => file.at("status") == "near").len()
  let exit-code = if over > 0 { "1" } else { "0" }
  let docket-id = "v" + version
  let summary-over = str(over) + " over"
  let summary-files = str(scan.len()) + " files / " + str(near) + " near"
  let stamp-text = str(over) + " over"
  html.elem("figure", attrs: (class: "docket"))[
    #html.elem("div", attrs: (class: "docket-head"))[
      #html.elem("span", attrs: (class: "docket-kicker"))[Scan docket]
      #html.elem("span", attrs: (class: "docket-id"))[#docket-id]
    ]
    #html.elem("div", attrs: (class: "docket-summary"))[
      #html.elem("strong")[#summary-over]
      #html.elem("span")[#summary-files]
    ]
    #if over > 0 {
      html.elem("span", attrs: (class: "stamp"))[#stamp-text]
    }
    #html.elem("div", attrs: (class: "docket-rows"))[
      #for file in scan {
        docket-row(file)
      }
    ]
    #html.elem("div", attrs: (class: "docket-foot"))[
      #html.elem("span")[#raw("linecop --top 5 --baseline 85")]
      #html.elem("span")[exit #exit-code]
    ]
  ]
}

#let code(text, lang: "text", label: none) = {
  if label != none {
    html.elem("p", attrs: (class: "code-label"))[#label]
  }
  raw(text, block: true, lang: lang)
}

#let printout(command, text) = html.elem("div", attrs: (class: "printout"))[
  #html.elem("div", attrs: (class: "printout-head"))[
    #html.elem("span")[Report]
    #html.elem("code")[#command]
  ]
  #raw(text, block: true, lang: "text")
]

#let index-list(entries) = html.elem("ul", attrs: (class: "index-list"))[
  #for (key, desc) in entries {
    html.elem("li")[
      #html.elem("a", attrs: (href: href(key)))[
        #html.elem("span", attrs: (class: "index-copy"))[
          #html.elem("span", attrs: (class: "title"))[#label(key)]
          #html.elem("span", attrs: (class: "desc"))[#desc]
        ]
        #html.elem("span", attrs: (class: "arrow"))[->]
      ]
    ]
  }
]
