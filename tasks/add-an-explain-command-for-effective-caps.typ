#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add an explain command for effective caps",
  kind: "feat",
  difficulty: 3,
  tags: ("cli", "config", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ")
    + depends-on("add-cli-limit-overrides.typ")
    + depends-on("add-a-top-flag-to-show-the-n-closest-files.typ"),
)

= AS-IS

+ Run `linecop src/big.rs` and see only the final breach.
+ Nothing shows which default, rule or restriction produced the cap.
+ 🔴 A rule chain that cannot be inspected is guesswork, especially when a later rule overlays an earlier one.


= TO-BE

- 🟢 `linecop explain <FILE>` prints the language, each matching rule in order, the restriction each applies, and the final cap per measure.
- 🟢 It names the default, the effective `count` and the group selector that matched.
- 🟢 An ignored file names the rule and group and stops.
- 🟢 A file with no caps says so; an unknown or unscanned path says why.
- 🟢 Text only in v1; no JSON.

```text
src/generated/big.rs  Rust
  default: file.lines = 500
  rule 2: where languages.Rust && generated -> hardcore
    file.lines = 100
  effective: file.lines = 100
```


= Changes

- `tests/it/explain.rs`: the red test first, for default, overlay, ignore, no caps, the effective `count`, the matched group selector and an unknown file.
- `tests/it/main.rs`: register the new test module.
- `src/main.rs`: parse the subcommand.
- `src/lib.rs`: expose the explain path.
- `src/explain.rs`: render the chain and the final caps.
- `src/config/resolve.rs`: return provenance for each cap and each matched rule.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the command.


= Alternatives

- `--verbose` on a normal run: mixes policy inspection with findings.
- Only a final cap list: loses the rule order, which is the thing to debug.


= Out of scope

- JSON output.
- Explaining files not on disk.
- A config linter.

