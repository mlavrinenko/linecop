#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Rework the docs landing around the patrol logo",
  kind: "feat",
  difficulty: 6,
  tags: ("docs", "stateless"),
  status: done(
    2026,
    11,
    14,
  )[The landing shows checked captures, examples gate their snapshots, and the prose rules pass.],
)

= AS-IS

+ Open the landing page and the hero copy sits far from the stage on an ultra-wide screen.
+ The stage draws a docket no linecop command prints, and the page runs five screens.
+ "A gauge, not a guess." is prose the current Vale rules let through.
+ The old corn-baton logo is absent; the current mark is a generic bracket.
+ 🔴 The docs fixtures live under `www/fixtures`, are not asserted, and can drift silently.


= TO-BE

- 🟢 The landing fits two screens: a real `linecop` capture, the config that produced it, and wires from each rule to its row.
- 🟢 The hero stage is the terminal capture; no invented UI.
- 🟢 The corn-baton logo returns, tuned to a night-patrol palette.
- 🟢 `examples/` holds checked cases with committed expected output; `just check` fails on drift.
- 🟢 The mindtape prose rules run in `just docs::prose`, and every current page passes.

```
examples/patrol/.expect.toml
$ just check
examples/patrol: 5 cases passed
```

= Changes

- `tests/it/docs_site.rs`: the red test first, for the example manifests and their expected files.
- `examples/patrol`, `examples/clean`: checked fixtures and `.expect.toml`.
- `www/check-examples.py`: run each case, diff its committed snapshot, emit site captures.
- `www/generate.sh`: source captures from `examples/`, not `www/fixtures`.
- `www/content/index.typ`, `www/utils/site.typ`: the two-screen landing, ANSI terminal, trace board, compact manual index.
- `www/assets/styles/site.css`: night-patrol tokens, hero constraint, trace wires, compact manual.
- `www/assets/images/logo.svg`: the restored corn-baton mark.
- `DESIGN.md`: the palette, type, components and logo notes.
- `.config/vale.ini`, `.config/vale/styles/Prose/`: the prose rule set.
- `docs/src/*.typ`, `www/content/*.typ`, the generated root Markdown: the prose fixes the new gate reports.
- `.linecop.yaml`: ignore `examples/**`.


= Alternatives

- Keep the docket stage: it shows a UI linecop does not print, so a reader cannot match it to the CLI.
- Keep the landing long: five sections repeat facts the manual already owns.
- Keep the four-rule Vale set: it misses the explainer cadence that produced "A gauge, not a guess."
- A new vector mark: the corn-baton pun is the project's identity, so it is preserved and redrawn.


= Out of scope

- New CLI behavior; this task only presents what linecop prints today.
- A second colour theme; the site keeps one light manual and one dark landing.
- Rewriting the manual pages' structure; only their prose and shell are compacted.

