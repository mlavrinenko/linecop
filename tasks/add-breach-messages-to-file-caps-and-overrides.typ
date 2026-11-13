#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add breach messages to file caps and overrides",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 4,
  tags: ("cli", "stateless"),
)

= AS-IS

+ Run `linecop src/` on a file over its limit.
+ The report shows `--- src/big.rs: 600 lines (limit: 500, +100 over)` with no hint why the cap exists.
+ 🔴 A language cap and an override print the same line, and `scopes.comment.message` is the only message a project can set.

= TO-BE

- 🟢 `message` lives on `Cap`, so every file, comment and override cap can explain itself.
- 🟢 Precedence is the cap message, then `scopes.<name>.message`, then the built-in default.
- 🟢 The message prints on every reported row, including baseline and `--top`; one per file, not per gauge.
- 🟢 An override spells the cap as `file: { lines: 1000, message: ... }`; no second message next to `limit`.
- 🟢 Validation rejects an empty or multi-line message, a message-only cap, and a message on `exclude`.

```yaml
limits:
  Rust:
    file: { lines: 500, message: "split this module" }
overrides: [{pattern: "src/generated_*.rs", file: {lines: 1000, message: "regenerate"}}]
scopes:
  comment:
    message: "split that comment"
```

```text
--- src/big.rs: 600 lines (limit: 500, +100 over; split this module)
```

= Changes

- `tests/it/reporting.rs`: the red test first, for precedence, overrides, validation and the printed row.
- `tests/it/main.rs`: register the new test module.
- `src/config/cap.rs`: add `message: Option<String>` to `Cap`, drop `Copy`, and serialize it.
- `src/config.rs`: validate messages and apply the precedence.
- `src/config/scope.rs`: keep the scope default and document the precedence.
- `src/checker.rs`: carry the effective message into file gauges.
- `src/checker/comment_blocks.rs`: carry it into block gauges.
- `src/checker/comments.rs`: carry it into total comment gauges.
- `src/report.rs`: print the message once per file, on every row.
- `src/schema.rs`, `linecop-schema.json`: regenerate the schema.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the field and precedence.

= Alternatives

- A top-level fallback: repeats the same sentence on every breach, while a scope default or a footer carries shared advice once.
- An override-level `message`: applies only to files and duplicates the cap field; the map form keeps one rule.
- Print only on hard breaches: hides the hint at 95%, when the split decision is made.

= Out of scope

- Localized messages and multi-line messages.
- A global footer or message templates with placeholders.
- Messages on `exclude` or on a cap with no `lines` or `bytes`.
