#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": (
  captured-line, manual-index, msrv, patrol-config, repository, scan-capture,
  scan-plain, terminal, trace-row, version,
)

#show: page.with(
  title: "linecop",
  summary: "Line budgets for a code base, checked in the terminal and in CI.",
  route: "index",
  layout: "landing",
)

// The trace board quotes the checked example. Every line it prints is asserted
// here against the capture and the config the site ships, so a change in the
// example fails the build instead of leaving a stale picture.
#let guide = captured-line(scan-capture, "docs/guide.md")
#let checkout = captured-line(scan-capture, "src/checkout.rs")
#let render = captured-line(scan-capture, "src/render.rs")

#assert(
  guide.plain.starts-with("---"),
  message: "docs/guide.md is no longer over its cap",
)
#assert(
  checkout.plain.starts-with("---"),
  message: "src/checkout.rs is no longer over its cap",
)
#assert(
  render.plain.starts-with("~~~"),
  message: "src/render.rs is no longer near its cap",
)
#assert(
  not scan-plain.contains("generated_client"),
  message: "the ignored generated file appears in the report",
)

#let docs-rule = (
  "groups:\n  docs:\n    - path: \"docs/**\"",
  "  docs:\n    file: 12",
  "  - where: docs\n    apply: docs",
)
#let rust-rule = (
  "restrictions:\n  source:\n    file:\n      lines: 20\n      message: split the module",
  "  - where: languages.Rust\n    apply: source",
)
#let ignore-rule = (
  "  generated:\n    - path: \"src/generated_*.rs\"",
  "rules:\n  - where: generated\n    apply: ignore",
)

#for fragment in docs-rule {
  assert(
    patrol-config.contains(fragment),
    message: "the docs rule changed: " + fragment,
  )
}
#for fragment in rust-rule {
  assert(
    patrol-config.contains(fragment),
    message: "the Rust rule changed: " + fragment,
  )
}
#for fragment in ignore-rule {
  assert(
    patrol-config.contains(fragment),
    message: "the generated rule changed: " + fragment,
  )
}

#html.elem("section", attrs: (class: "hero"))[
  #html.elem("div", attrs: (class: "hero-inner"))[
    #html.elem("div", attrs: (class: "hero-copy"))[
      #html.elem("img", attrs: (
        class: "hero-seal",
        src: "/assets/images/logo.svg",
        alt: "",
        width: "64",
        height: "64",
      ))
      #html.elem("h1", attrs: (
        class: "hero-title",
      ))[Every file has a line limit.]
      #html.elem("p", attrs: (class: "hero-deck"))[
        linecop counts a tree with tokei and checks every file against the caps in `.linecop.yaml`. The run exits 1 when a file is over.
      ]
      #html.elem("div", attrs: (class: "hero-actions"))[
        #html.elem("a", attrs: (
          class: "button",
          href: href("install"),
        ))[Install]
        #html.elem("a", attrs: (
          class: "button button--ghost",
          href: href("usage"),
        ))[Manual]
      ]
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
    #html.elem("div", attrs: (class: "hero-stage"))[
      #terminal(
        "linecop --top 5 --baseline 85",
        scan-capture,
        exit: "1",
        label: "examples/patrol",
      )
    ]
  ]
]

#html.elem("section", attrs: (class: "trace", id: "trace"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("div", attrs: (class: "trace-head"))[
      #html.elem("h2")[Where the limits come from.]
      #html.elem("p")[
        Each row is a line from the capture. The example is #link(repository + "/tree/main/examples/patrol")[examples/patrol], and `just check` asserts it before the site builds.
      ]
    ]
    #html.elem("div", attrs: (class: "trace-board"))[
      #trace-row(
        "A",
        "docs",
        "path group + file cap",
        docs-rule,
        outputs: (guide,),
      )
      #trace-row(
        "B",
        "Rust",
        "language + file cap",
        rust-rule,
        outputs: (checkout, render),
      )
      #trace-row(
        "C",
        "generated",
        "ignore rule",
        ignore-rule,
        ignored: "src/generated_client.rs",
      )
    ]
    #html.elem("details", attrs: (class: "config-full"))[
      #html.elem("summary")[
        #html.elem("span")[The whole config]
        #html.elem("code")[examples/patrol/.linecop.yaml]
      ]
      #html.elem("pre", attrs: (class: "config-yaml"))[#patrol-config]
    ]
    #manual-index()
  ]
]
