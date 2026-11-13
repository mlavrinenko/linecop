#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Migrate the suite to config v1",
  kind: "dev",
  difficulty: 4,
  tags: ("config", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("evaluate-config-selectors-with-evalexpr.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("rewrite-linecops-own-config-for-config-v1.typ"),
)

= AS-IS

+ The config model changes, but `src/test_helpers.rs`, the checker tests, `src/init.rs`, `src/schema.rs` and the integration fixtures still build the old shape.
+ `tests/it/cli.rs`, `config_discovery.rs`, `config_root.rs`, `override_paths.rs`, `config_scopes.rs`, `subcommands.rs`, `skill_fixture.rs` and `common/mod.rs` write old YAML.
+ 🔴 The suite cannot compile or pass while the old fixtures, starter and schema remain.

= TO-BE

- 🟢 Every core call site and fixture builds the v1 shape; no old field or alias remains.
- 🟢 Integration fixtures write v1 YAML; `override_paths.rs` becomes group-selector coverage.
- 🟢 `init` writes a minimal v1 starter and `linecop-schema.json` matches the model.
- 🟢 The checker and report tests use effective caps and the new measure names.
- 🟢 `just check` is green; follow-up tasks add their own cases.

```text
$ just check
ok
```

= Changes

- `src/test_helpers.rs`, `src/counter.rs` tests, `src/lib.rs` tests: build the v1 `Config` and read `count`/`hidden`.
- `src/checker/tests.rs`, `src/checker/blocks_tests.rs`, `src/checker/comments_tests.rs`: v1 configs and effective caps.
- `src/init.rs`: write a minimal v1 starter and update its unit tests.
- `src/schema.rs`, `linecop-schema.json`: regenerate the schema and update its tests; the docs task refines descriptions.
- `tests/it/common/mod.rs`, `tests/it/cli.rs`, `tests/it/config_discovery.rs`, `tests/it/config_root.rs`, `tests/it/config_scopes.rs`, `tests/it/subcommands.rs`: v1 fixtures.
- `tests/it/override_paths.rs`: retire it into group-selector coverage.
- `tests/it/skill_fixture.rs`, `tests/it/main.rs`: move the fixture to v1 and update the module list.

= Out of scope

- New behavior; the model, selector, resolver and checker tasks own it.
- README and schema prose; the docs task owns them.
