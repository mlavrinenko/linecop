#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": (
  action-inputs, docket, explain-capture, index-list, msrv, printout,
  scan-capture, version,
)

#show: page.with(
  title: "linecop",
  summary: "Patrols a code base against line budgets and reports every file that is over, near, or clear.",
  route: "index",
  layout: "landing",
)

#html.elem("section", attrs: (class: "hero"))[
  #html.elem("div", attrs: (class: "hero-copy"))[
    #html.elem("h1", attrs: (class: "hero-title"))[Every file has a limit.]
    #html.elem("p", attrs: (class: "hero-deck"))[
      linecop patrols a code base against line budgets and tells you which files are over, which are close, and which still have room. It runs in the terminal and in CI, and the library lets an editor check unsaved text.
    ]
    #html.elem("div", attrs: (class: "hero-actions"))[
      #html.elem("a", attrs: (
        class: "button",
        href: href("usage"),
      ))[Read the manual #html.elem("span", attrs: (class: "arrow"))[->]]
      #html.elem("a", attrs: (
        class: "button button--ghost",
        href: href("install"),
      ))[Install]
    ]
    #html.elem("div", attrs: (class: "install-slip"))[
      #html.elem("span", attrs: (class: "label"))[install]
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
    #docket()
  ]
]

#html.elem("section", attrs: (class: "section", id: "gauge"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("h2")[A gauge, not a guess.]
    #html.elem("p", attrs: (class: "lede"))[
      Every capped file gets a gauge: the count, the limit, and the headroom left. The default report names the files that need attention, not every file in the tree.
    ]
    #html.elem("div", attrs: (class: "split"))[
      #html.elem("div")[
        #html.elem("dl", attrs: (class: "definition-list"))[
          #html.elem("div")[
            #html.elem("dt")[over]
            #html.elem(
              "dd",
            )[The count is past the cap. The run exits with code 1.]
          ]
          #html.elem("div")[
            #html.elem("dt")[near]
            #html.elem(
              "dd",
            )[The count is at or past the baseline. With the default baseline of 100, only files over the cap report.]
          ]
          #html.elem("div")[
            #html.elem("dt")[headroom]
            #html.elem(
              "dd",
            )[The distance between the count and the cap. `--top` ranks files by the least headroom.]
          ]
          #html.elem("div")[
            #html.elem("dt")[marks]
            #html.elem(
              "dd",
            )[`---` is over, `~~~` is at or above the baseline, and a row below the baseline has no mark.]
          ]
        ]
      ]
      #html.elem("div")[
        #printout("linecop --top 5 --baseline 85", scan-capture)
      ]
    ]
  ]
]

#html.elem("section", attrs: (class: "section", id: "budget"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("div", attrs: (class: "split split--reverse"))[
      #html.elem("div")[
        #html.elem("h2")[Set the budget in the repo.]
        #html.elem("p")[
          A `.linecop.yaml` at the root is the budget. `default` gives every file a cap, `restrictions` name partial cap sets, and `rules` apply them in order. A group selects paths, languages, or both, so a generated tree, a test directory, or one language can carry a different line count.
        ]
        #html.elem("p")[
          A cap is a line count or a map with `lines`, `bytes`, and an optional `message`. `false` disables a measure. `count` decides what the file gauge counts: all lines, code only, or code and comments without blank lines.
        ]
        #html.elem("p")[
          The full shape, including comment scopes and the `.config/` form, is on the #link(href("configuration"))[configuration page].
        ]
      ]
      #html.elem("div")[
        ```yaml
        version: 1
        default: 500

        restrictions:
          source:
            comment-block:
              lines: 4
              bytes: 400
            comment-lines: 40
          docs:
            file: 200

        groups:
          web:
            - path: "www/**"
          generated:
            - path: "linecop-schema.json"

        rules:
          - where: web
            apply: ignore
          - where: generated
            apply: ignore
          - where: languages.Rust
            apply: source
          - where: languages.Markdown
            apply: docs
        ```
      ]
    ]
  ]
]

#html.elem("section", attrs: (class: "section", id: "patrol"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("h2")[Three ways to look.]
    #html.elem("p", attrs: (class: "lede"))[
      The default report lists breaches. The other two views answer the questions that come before a breach: which file is closest, and where does one file's limit come from.
    ]
    #html.elem("div", attrs: (class: "tools"))[
      #html.elem("div", attrs: (class: "tool"))[
        #html.elem("h3")[#raw("--top")]
        #html.elem(
          "p",
        )[Rank every capped file by its worst gauge and show the closest ones. Over rows are marked `---`; rows at or above the baseline are marked `~~~`. The exit code does not change.]
        #html.elem("span", attrs: (class: "command"))[#raw("linecop --top 10")]
      ]
      #html.elem("div", attrs: (class: "tool"))[
        #html.elem("h3")[#raw("--baseline")]
        #html.elem(
          "p",
        )[Move the reporting line down. `--baseline 85` reports files at 85% of a cap or more, and those rows set exit code 1. The cap itself stays where the config put it.]
        #html.elem("span", attrs: (class: "command"))[#raw(
          "linecop --baseline 85",
        )]
      ]
      #html.elem("div", attrs: (class: "tool"))[
        #html.elem("h3")[explain]
        #html.elem(
          "p",
        )[Print the count mode, every matching rule with its selector and caps, and the effective caps for one file. Use it when a file reports a limit you did not expect.]
        #html.elem("span", attrs: (class: "command"))[#raw(
          "linecop explain src/checkout.rs",
        )]
      ]
    ]
    #html.elem("div", attrs: (class: "split"))[
      #html.elem("div")[
        #html.elem("p")[
          A rule can also ignore a file. An ignored file gets no caps, so it does not appear in a report or in `--top`. The explanation still names the rule that stopped it.
        ]
        #html.elem("p")[
          Captured from the docs fixture, the explanation on the right shows a default cap, one matching language rule, and the effective set. The same command in your repository reads your config.
        ]
      ]
      #html.elem("div")[
        #printout("linecop explain src/checkout.rs", explain-capture)
      ]
    ]
  ]
]

#html.elem("section", attrs: (class: "section", id: "ci"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("div", attrs: (class: "split"))[
      #html.elem("div")[
        #html.elem("h2")[The same gauge in CI.]
        #html.elem("p")[
          The composite action installs the release binary for the runner, verifies its checksum, runs the scan with JSON output, and annotates the over and near rows. It writes a step summary and exposes the number of files over their limits as `violations`.
        ]
        #html.elem("p")[
          Exit code 1 fails the step when a file is over, when `--baseline` puts a file at the reporting line, or when the release binary cannot be installed. Exit code 2 means linecop could not run, so check the config and the path.
        ]
        #html.elem("p")[
          Inputs, outputs, and the summary shape are on the #link(href("action"))[action page].
        ]
      ]
      #html.elem("div")[
        #{
          let workflow = (
            "- uses: mlavrinenko/linecop@v"
              + version
              + "\n  with:\n    paths: src/\n    args: --top 10"
          )
          raw(workflow, block: true, lang: "yaml")
        }
      ]
    ]
  ]
]

#html.elem("section", attrs: (class: "section", id: "manual"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("h2")[The manual.]
    #html.elem("p", attrs: (class: "lede"))[
      Nine pages cover the install, the command, the config, the schema, the action, the library, the agent skill, and the project itself.
    ]
    #index-list((
      ("install", "Cargo, Nix, release binaries, and the action."),
      (
        "usage",
        "The command grammar, options, exit codes, formats, and captured examples.",
      ),
      (
        "configuration",
        "Config v1: defaults, restrictions, groups, rules, scopes, root, and hidden.",
      ),
      ("schema", "The generated JSON Schema and the editor loop."),
      ("action", "Inputs, outputs, annotations, and the step summary."),
      ("library", "Run, check content, explain, and the stable API."),
      ("skill", "The agent skill that budgets a file before it grows."),
      ("contributing", "Worktrees, gates, code style, and releases."),
      ("changelog", "The current release and the full history."),
    ))
  ]
]

#html.elem("section", attrs: (class: "section"))[
  #html.elem("div", attrs: (class: "wrap"))[
    #html.elem("h2")[Read the budget, then grow the file.]
    #html.elem("p", attrs: (class: "lede"))[
      The gate fails a file over its limit. A look before the edit costs seconds and keeps the change on the work.
    ]
    #html.elem("div", attrs: (class: "hero-actions"))[
      #html.elem("a", attrs: (
        class: "button",
        href: href("install"),
      ))[Install linecop]
      #html.elem("a", attrs: (
        class: "button button--ghost",
        href: href("skill"),
      ))[Load the agent skill]
    ]
  ]
]
