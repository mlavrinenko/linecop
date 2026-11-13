#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Decide the library semver policy",
  kind: "decision",
  difficulty: 2,
  tags: ("api", "stateless"),
  status: done(2026, 11, 13),
)

= AS-IS

+ Read `Cargo.toml`: version 0.8.1, a public library, and no written compatibility promise.
+ `CHANGELOG.md` lists changes but not what a 0.x minor may break.
+ 🔴 A user cannot tell whether a patch may rename `Gauge` or add a field to `Violation`.

= TO-BE

- 🟢 SemVer pre-1.0: a patch never breaks the public API; a minor may, naming each break in `CHANGELOG.md` as `**Breaking:**`.
- 🟢 0.9.0 is the first test: the config v1 break, JSON `scopes` array, the MSRV bump and `comment`/`counter` becoming `pub(crate)` ship as named minor breaks.
- 🟢 API: `run`, `check_content`, `explain`, `config`, `CheckReport`, `Violation`, `Gauge`, `ScopeGauge`, `Format`, `report::print`; `init`, `schema`, `discovery::ConfigSearch` stay public for the binary; `#[non_exhaustive]` on `Config`, `Cap`, `CheckReport`, `Violation`, `Gauge`, `ScopeGauge`, `RunOptions`, which gains a constructor.
- 🟢 At 1.0 `cargo-semver-checks` joins CI; before 1.0 this policy and the changelog are the gate.

```text
0.x patch: no breaking changes
0.x minor: breaks allowed, named in CHANGELOG
1.0: cargo-semver-checks in CI
```

= Changes

- `tasks/decide-the-library-semver-policy.typ`: records the policy, the 0.9.0 application and the surface `document-the-public-library-api` implements; no code changes.

= Alternatives

- Promise 1.0 stability now: the CLI flags are still moving, so the promise would be false.
- No written policy until 1.0: users cannot route upgrades, which is the gap this task closes.
- `cargo-semver-checks` before 1.0: it reports breaks the 0.x policy allows, so every minor would fail.
- Patch-level breaks with a changelog note: `cargo` treats a patch as safe, so users cannot route around it.

= Out of scope

- Writing the policy into `CONTRIBUTING.md`; the docs task does that.
- A 1.0 release date.
- Backfilling old changelog entries.
