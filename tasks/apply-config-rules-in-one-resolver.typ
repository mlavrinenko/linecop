#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Apply config rules in one resolver",
  kind: "feat",
  difficulty: 5,
  tags: ("config", "stateless"),
  status: done(2026, 11, 14),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("evaluate-config-selectors-with-evalexpr.typ"),
)

= AS-IS

+ Read the checker: `base_file_cap`, `effective_caps`, comment gauges and block gauges each interpret part of the config.
+ Precedence is spread across `src/config.rs`, `src/checker/caps.rs` and the checker.
+ 🔴 Two paths can judge the same file differently, and no single place explains the order.

= TO-BE

- 🟢 One resolver starts from `default`, walks `rules`, overlays each restriction, and stops on `apply: ignore`.
- 🟢 `default` is the whole base: omitted is `{file: 500}`, `false` none, a map replaces it. A restriction is a cap set, never `false`.
- 🟢 `apply` takes a name or a non-empty array of distinct names; restrictions overlay field by field and a cap value `false` disables. `ignore` is a single action, not in an array or a restriction name.
- 🟢 A changed cap owns its message; else the scope default applies. The resolver returns caps and sources; the checker reads no config.
- 🟢 No match keeps the default; no rule re-includes an ignored file.

```text
caps = default
for rule:
  if match:
    if ignore: return Ignored
    overlay(rule.apply)
return caps
```

= Changes

- `tests/it/config_apply.rs`: the red test first, for default replacement, overlay order, an apply array, `false`, terminal ignore, message ownership, provenance and invalid forms (`apply: []`, `[ignore]`, duplicates, unknown restriction, restriction `false`).
- `tests/it/main.rs`: register the new test module.
- `src/config/resolve.rs`: the resolver and effective caps with sources.
- `src/config.rs`: expose the resolver; remove the old cap lookup.
- `src/checker/caps.rs`: remove the old override matching; path matching moves into groups.
- `src/checker.rs`, `src/checker/comment_blocks.rs`, `src/checker/comments.rs`: consume effective caps.

= Alternatives

- First matching rule wins: every rule must repeat the complete policy, and a later tweak is impossible.
- Last matching rule replaces the whole cap set: a generated-file rule drops unrelated comment caps.
- Keep per-module lookups: the bug this task removes.

= Out of scope

- CLI rules; the CLI task owns them.
- Report printing; the checker/report task owns it.
- A priority or phase knob; CLI appends rules instead.
