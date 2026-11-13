#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Rework config around groups, restrictions and rules",
  kind: "milestone",
  difficulty: 7,
  tags: ("config", "stateless"),
  status: proposed(2026, 11, 13),
)

= AS-IS

+ Read `.linecop.yaml`: `limits`, `overrides` and `scopes` each answer a different part of "which files, what cap, how applied".
+ `limits` is both a cap map and a language filter, `overrides` carries aliases, and precedence is split across the config and checker.
+ 🔴 A project cannot name a policy once, reuse it, or read the order that decides a file's caps.


= TO-BE

- 🟢 Config v1 has five named pieces: `default`, `restrictions`, `groups`, `rules` and `scopes`.
- 🟢 A group names file selectors, a restriction names a partial cap set, and a rule matches with a boolean expression and applies restrictions or `ignore`.
- 🟢 Every matching rule overlays in order; a matching `ignore` stops the file.
- 🟢 No old keys, aliases or migration command; linecop 0.9.0 makes the break.
- 🟢 The core children land as one series; `migrate-the-suite-to-config-v1` closes it green.
- 🟢 The CLI appends synthesized rules, and `explain` prints the chain.

```yaml
version: 1
default: 500
restrictions:
  hardcore: { file: 100 }
groups:
  generated: [{ path: "src/generated_*.rs" }]
rules: [{ where: "languages.Rust && generated", apply: hardcore }]
```


= Changes

- `tasks/rework-config-around-groups-restrictions-and-rules.typ`: this milestone; no code changes.
- `tasks/replace-the-config-shape-with-groups-restrictions-and-rules.typ`: the config model.
- `tasks/evaluate-config-selectors-with-evalexpr.typ`: groups and `where`.
- `tasks/apply-config-rules-in-one-resolver.typ`: the ordered overlay resolver.
- `tasks/carry-config-v1-policy-through-checker-and-report.typ`: gauges and report.
- `tasks/migrate-the-suite-to-config-v1.typ`: port the old fixtures and call sites.
- `tasks/add-an-explain-command-for-effective-caps.typ`: provenance output.
- `tasks/regenerate-the-config-v1-schema-and-docs.typ`: schema, init and docs.
- `tasks/rewrite-linecops-own-config-for-config-v1.typ`: the repo's own config.
- `tasks/add-breach-messages-to-config-caps.typ`, `tasks/add-cli-limit-overrides.typ`, `tasks/let-config-define-custom-scopes.typ`: amended to the new shape.


= Out of scope

- The implementation itself; the children carry it.
- A migration command or any old-config support.
- Per-language `count`, `baseline` in config, nested configs or `extends`.
- Regex, AST query or function selectors beyond the comment measures.

