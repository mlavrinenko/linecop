#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Decide the library semver policy",
  kind: "decision",
  difficulty: 2,
  tags: ("api", "stateless"),
  status: proposed(2026, 11, 13),
  links: depends-on("add-a-check-content-entry-point.typ"),
)

= AS-IS

+ Read `Cargo.toml`: version 0.8.1, a public library, and no written compatibility promise.
+ `CHANGELOG.md` lists changes but not what a 0.x minor may break.
+ 🔴 A user cannot tell whether a patch may rename `Gauge` or add a field to `Violation`.

= TO-BE

- 🟢 A patch never breaks the public API; a 0.x minor may, and names the break in `CHANGELOG.md`.
- 🟢 The public items are the API; `#[non_exhaustive]` on public structs and enums lets them grow without a break.
- 🟢 At 1.0, `cargo-semver-checks` joins CI; before 1.0, this written policy is the gate.
- 🟢 The docs task writes the policy into `CONTRIBUTING.md` and the API reference.

```text
0.x patch: no breaking changes
0.x minor: breaking changes allowed, named in CHANGELOG
1.0: cargo-semver-checks in CI
```

= Changes

- `tasks/decide-the-library-semver-policy.typ`: records the decision; no code changes.

= Alternatives

- Promise 1.0 stability now: the CLI flags are still moving, so the promise would be false.
- No written policy until 1.0: users cannot route upgrades, which is the gap this task closes.
- `cargo-semver-checks` before 1.0: it reports breaks the 0.x policy allows, so every minor would fail.

= Out of scope

- Writing the policy into `CONTRIBUTING.md`; the docs task does that.
- A 1.0 release date.
- Backfilling old changelog entries.
