#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Regenerate the config v1 schema and docs",
  kind: "docs",
  difficulty: 4,
  tags: ("docs", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("evaluate-config-selectors-with-evalexpr.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("add-an-explain-command-for-effective-caps.typ")
    + depends-on("add-breach-messages-to-config-caps.typ")
    + depends-on("add-cli-limit-overrides.typ")
    + depends-on("let-config-define-custom-scopes.typ")
    + depends-on("add-a-top-flag-to-show-the-n-closest-files.typ")
    + depends-on("add-a-check-content-entry-point.typ")
    + depends-on("document-the-public-library-api.typ")
    + depends-on("ship-a-github-action.typ")
    + depends-on("publish-to-crates-io-through-trusted-publishing.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ"),
)

= AS-IS

+ Run `linecop schema` and open `README.md`.
+ They describe `limits`, `overrides` and `scopes.comment`.
+ 🔴 Editors and users cannot see `groups`, `restrictions`, `rules`, the new measure names or the cap `message`.

= TO-BE

- 🟢 `linecop schema` and `linecop-schema.json` describe `version: 1`, every section, the cap shape, `false`, `message` and the evalexpr variables.
- 🟢 `linecop init` writes a minimal v1 starter.
- 🟢 README has one precedence diagram and a full example with groups, restrictions, rules, custom scopes and ignore.
- 🟢 CHANGELOG names the 0.9.0 break and lists the old-to-new names without a migration command.
- 🟢 SKILL.md and the website use v1.
- 🟢 README stays within the repo's 200-line Markdown cap.

```yaml
version: 1
default: 500
```

= Source of truth

+ `src/config.rs`, `src/config/`, `src/schema.rs`: the shape the prose and schema must match.
+ `tests/it/subcommands.rs`: the init and schema assertions.

= Changes

- `src/schema.rs`, `linecop-schema.json`: finalize the v1 schema descriptions and keep the tests in sync.
- `src/init.rs`: refine the minimal v1 starter and its unit tests.
- `tests/it/subcommands.rs`: update the starter and schema assertions.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`, `skills/linecop/evals/evals.json`, `www/index.html`: document the new shape and break, preserve the release, action and API sections, and tighten README prose to stay under 200 lines.

= Out of scope

- A migration command or old-key mapping code.
- A docs site.
- Behavior changes; the source tasks own them.
