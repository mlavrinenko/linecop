#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Rewrite linecop's own config for config v1",
  kind: "dev",
  difficulty: 2,
  tags: ("config", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("evaluate-config-selectors-with-evalexpr.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ"),
)

= AS-IS

+ Read the repo's `.linecop.yaml`.
+ It uses legacy `limits`, `scopes.comment` and an `overrides` exclude.
+ 🔴 The repository does not exercise groups, restrictions, rules or the ignore action.

= TO-BE

- 🟢 `.linecop.yaml` uses `version: 1`, `default`, `restrictions`, `groups`, `rules` and `scopes` with `comment-block`/`comment-lines`.
- 🟢 REVIEW.md stays an ignore rule for a local review file, so it may match nothing in CI; the Rust comment caps and Markdown cap are restrictions.
- 🟢 `linecop --quiet` passes on the repo.
- 🟢 No old config key remains in the repo.

```yaml
version: 1
default: 500
restrictions:
  source:
    comment-block: { lines: 4, bytes: 400 }
    comment-lines: 40
  docs: { file: 200 }
groups:
  review: [{ path: "REVIEW.md" }]
rules: [{ where: review, apply: ignore }, { where: languages.Rust, apply: source }, { where: languages.Markdown, apply: docs }]
scopes:
  comment-block:
    gap: 0
    message: "compact or move the comment"
```

= Changes

- `.linecop.yaml`: rewrite it to the v1 shape and keep the comment and Markdown caps.
- `src/config.rs`: no change unless dogfooding exposes a shape gap.

= Out of scope

- Tuning the caps; this task only moves them to v1.
- Other repositories that use linecop.
