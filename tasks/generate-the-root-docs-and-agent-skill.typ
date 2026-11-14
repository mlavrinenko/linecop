#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Generate the root docs and agent skill",
  kind: "docs",
  difficulty: 4,
  tags: ("docs", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ `README.md`, `CONTRIBUTING.md`, `AGENTS.md` and `skills/linecop/SKILL.md` are edited by hand.
+ 🔴 They drift from the CLI, the action and the config.


= TO-BE

- 🟢 Their sources live in `docs/src/*.typ` and render with `just docs::md`.
- 🟢 Every generated file carries a banner naming its source.
- 🟢 `just docs::md-check` fails on drift.

```
<!-- Generated from docs/src/readme.typ by `just docs md`. Do not edit; edit the source. -->
```


= Source of truth

- `src/main.rs`, `src/config.rs`: the CLI surface and config behavior the prose names.
- `www/generated/*.json`, `www/generated/help.txt`: the captured facts the sources read.


= Changes

- `docs/src/lib.typ`, `readme.typ`, `contributing.typ`, `agents.typ`, `skill.typ`: the sources.
- `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `skills/linecop/SKILL.md`: the rendered outputs.
- `.linecop.yaml`: cap the docs sources.


= Out of scope

- The site pages and theme; the site task owns them.
- `CHANGELOG.md`: stays curated.

