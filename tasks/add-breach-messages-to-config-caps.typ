#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add breach messages to config caps",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 4,
  tags: ("report", "stateless"),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ"),
)

= AS-IS

+ Run `linecop src/` on a file over its limit.
+ The report shows `--- src/big.rs: 600 lines (limit: 500, +100 over)` with no hint why the cap exists.
+ 🔴 A default, a restriction and a custom scope all print the same line, and only `scopes.comment.message` can explain a breach.

= TO-BE

- 🟢 `message` lives on every cap; `Violation` carries the file-cap message and `ScopeGauge.message` the measure messages.
- 🟢 Precedence is the cap message, then `scopes.<measure>.message`, then the built-in default.
- 🟢 A later rule that changes a cap owns its message; omitting it falls back to the scope default, never to a broader cap.
- 🟢 The report prints one message per effective measure per file; lines and bytes share it, different measures print their own.
- 🟢 Validation rejects an empty or multi-line message and a message-only cap; `ignore` has no message.

```yaml
default:
  file: { lines: 500, message: "split this module" }
restrictions:
  generated: { file: { lines: 1000, message: "regenerate" } }
scopes:
  comment-block:
    message: "split that comment"
```

```text
--- src/big.rs: 600 lines (limit: 500, +100 over; split this module)
```

= Changes

- `tests/it/messages.rs`: the red test first, for precedence, rule ownership, `scopes.file.message`, validation, a file plus comment-block breach, and the printed row.
- `tests/it/main.rs`: register the new test module.
- `src/config.rs`: validate message text and reject message-only caps.
- `src/report.rs`: print each effective message on its measure rows, once per file cap.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the field and precedence.

= Alternatives

- A top-level fallback: repeats one sentence on every breach, while a scope default carries shared advice once.
- A restriction-level `message`: applies to all caps in the restriction and duplicates the cap field.
- Print only on hard breaches: hides the hint at 95%, when the split decision is made.

= Out of scope

- Localized messages and multi-line messages.
- A global footer or message templates with placeholders.
- Messages on `ignore`.
