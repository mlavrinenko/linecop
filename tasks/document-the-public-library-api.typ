#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Document the public library API",
  kind: "docs",
  difficulty: 3,
  tags: ("docs", "stateless"),
  status: proposed(2026, 11, 13),
  links: depends-on("add-a-top-flag-to-show-the-n-closest-files.typ")
    + depends-on("add-breach-messages-to-file-caps-and-overrides.typ")
    + depends-on("add-cli-limit-overrides.typ")
    + depends-on("let-config-define-custom-scopes.typ")
    + depends-on("add-a-check-content-entry-point.typ")
    + depends-on("decide-the-library-semver-policy.typ"),
)

= AS-IS

+ Run `cargo doc --no-deps`.
+ The crate has sparse crate-level docs, and several modules are public only because `lib.rs` declares `pub mod`.
+ 🔴 A user cannot tell which types are the stable API and which are internals.

= TO-BE

- 🟢 Crate-level rustdoc names `run`, `check_content`, `config`, `Violation`, `Gauge`, `ScopeGauge`, `Format` and `report::print`.
- 🟢 Every public item has a doc comment; `#![deny(missing_docs)]` keeps it true.
- 🟢 `comment`, `counter`, `discovery`, `init` and `schema` become `pub(crate)` unless a use case keeps them public.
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

- `src/lib.rs`: crate docs, `#![deny(missing_docs)]`, and the narrowed module list.
- `src/checker.rs`, `src/config.rs`, `src/config/cap.rs`, `src/report.rs`: rustdoc on every public item.
- `src/comment.rs`, `src/counter.rs`, `src/discovery.rs`, `src/init.rs`, `src/schema.rs`: `pub(crate)`, or a reason to stay public.
- `CONTRIBUTING.md`: the semver policy from the decision.
- `Justfile`, `.github/workflows/ci.yml`: the doc lint and doctests.
- `CHANGELOG.md`: note the documented surface.

= Out of scope

- Changing behavior or adding API.
- A docs site; `cargo doc` and the README carry the reference.
- Rewriting the README beyond the API page.
