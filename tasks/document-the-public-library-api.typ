#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Document the public library API",
  kind: "docs",
  difficulty: 3,
  tags: ("docs", "stateless"),
  status: done(2026, 11, 14),
  links: depends-on("add-a-top-flag-to-show-the-n-closest-files.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("add-breach-messages-to-config-caps.typ")
    + depends-on("add-cli-limit-overrides.typ")
    + depends-on("let-config-define-custom-scopes.typ")
    + depends-on("add-a-check-content-entry-point.typ")
    + depends-on("add-an-explain-command-for-effective-caps.typ")
    + depends-on("publish-to-crates-io-through-trusted-publishing.typ")
    + depends-on("decide-the-library-semver-policy.typ"),
)

= AS-IS

+ Run `cargo doc --no-deps`.
+ The crate has sparse crate-level docs, and several modules are public only because `lib.rs` declares `pub mod`.
+ 🔴 A user cannot tell which types are the stable API and which are internals.

= TO-BE

- 🟢 Crate-level rustdoc names `run`, `check_content`, `explain`, `config`, `CheckReport`, `Violation`, `Gauge`, `ScopeGauge`, `Format` and `report::print`.
- 🟢 Every public item has a doc comment; `#![deny(missing_docs)]` keeps it true.
- 🟢 `comment` and `counter` become `pub(crate)`; `init`, `schema` and `discovery::ConfigSearch` stay public for the binary.
- 🟢 `Config`, `Cap`, `CheckReport`, `Violation`, `Gauge`, `ScopeGauge` and `RunOptions` are `#[non_exhaustive]`; `RunOptions` gains a constructor.
- 🟢 `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` and the doctests join CI.
- 🟢 `CONTRIBUTING.md` carries the semver policy the decision task records.

```rust
/// Runs the check over `path`, else the config's `root`, else `.`.
///
/// # Errors
/// Fails if the path is missing, or counting or output fails.
pub fn run(path: Option<&Path>, opts: &RunOptions<'_>) -> Result<bool>
```

= Source of truth

+ `src/lib.rs`, `src/checker.rs`, `src/config.rs`, `src/report.rs`: the public surface.
+ `tasks/decide-the-library-semver-policy.typ`: the compatibility policy.
+ `README.md`, `skills/linecop/SKILL.md`: the described behavior.

= Changes

- `src/lib.rs`: crate docs, `#![deny(missing_docs)]`, the narrowed module list, a `RunOptions` constructor and the unit-test call sites.
- `src/main.rs`: build `RunOptions` through the constructor.
- `src/checker.rs`, `src/config.rs`, `src/config/cap.rs`, `src/report.rs`: rustdoc and `#[non_exhaustive]` on the public types.
- `src/comment.rs`, `src/counter.rs`: `pub(crate)`.
- `src/discovery.rs`, `src/init.rs`, `src/schema.rs`: keep `ConfigSearch`, `init` and `schema` public for the binary.
- `CONTRIBUTING.md`: the semver policy from the decision.
- `Justfile`, `.github/workflows/ci.yml`: the doc lint and doctests.
- `CHANGELOG.md`: note the documented surface.

= Out of scope

- Changing behavior or adding API.
- A docs site; `cargo doc` and the README carry the reference.
- Rewriting the README beyond the API page.
