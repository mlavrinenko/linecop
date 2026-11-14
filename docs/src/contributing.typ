// docs/src/contributing.typ — the source of CONTRIBUTING.md, rendered by
// docs/generate-md.sh with typlite. It holds the rules and nothing else: the
// gate list lives in the Justfile, and the release mechanics live in the
// recipes this page names.
#import "lib.typ": doc-title

#metadata((
  output: "CONTRIBUTING.md",
)) <linecop-md>

#doc-title[Contributing to linecop]

= Worktrees

Work in parallel in a sibling worktree. `just fork` makes one and `just land`
merges it back. Both wrap #link("https://worktrunk.dev")[worktrunk] (`wt`,
from the dev shell) with the flags this repo needs, because a bare `wt merge`
squashes away each commit's `Refs:` footer and commits a dirty tree.

```bash
just fork <slug>           # a sibling worktree on a new branch, .envrc allowed
just fork <slug> --base=@  # the same, from the current commit, not main
just land                  # in the worktree: gate, wip check, fast-forward, remove
```

A worktree gets commits, never your working tree, so commit first. Do not
`git stash` in one: all worktrees share a single stash list.

#link(".config/wt.toml")[.config/wt.toml] holds the hooks, so a clone with nix
and direnv doesn't need worktrunk config of its own. A new worktree runs
`direnv allow`. Before the fast-forward `just check` and
`mt check --commits main..HEAD` run, and the second refuses a branch that
names a task still `wip`.

= Documentation

The root Markdown files come from `docs/src/*.typ` through typlite:
`README.md`, `CONTRIBUTING.md`, `AGENTS.md` and `skills/linecop/SKILL.md`.
Edit the source, then run `just docs::md`. Never edit a generated copy:
`just docs::md-check` re-renders into a temporary directory and fails on
drift.

The docs site lives in `www/content/` and builds with `just docs::build` into
`www/public/linecop`. `just docs::check` builds and validates the site, checks
Markdown drift and runs `just docs::prose`, so `just check` covers it.

= Versioning

SemVer applies with one pre-1.0 rule: a patch never breaks the public API,
and a minor may. Every break gets a `**Breaking:**` bullet in `CHANGELOG.md`,
so a user can route upgrades. 0.9.0 is the first such minor.

The stable API is `run`, `check_content`, `explain`, `config`, `CheckReport`,
`FileReport`, `Gauge`, `ScopeGauge`, `Format` and `report::print`. `init`,
`schema` and `discovery::ConfigSearch` stay public for the binary. `Config`,
`Cap`, `CheckReport`, `Gauge`, `ScopeGauge` and `RunOptions` are
`#[non_exhaustive]`, and `RunOptions::new` builds the defaults, so adding a
field is not a break. The `comment` and `counter` modules are internal.

At 1.0, `cargo-semver-checks` joins CI. Before 1.0 this policy and the
changelog are the gate.

= Releasing

Bump `version` in `Cargo.toml` (and `Cargo.lock`), give the release a dated
`CHANGELOG.md` section (`## X.Y.Z - date`) and commit it on main. Don't push.
Then:

```bash
just release X.Y.Z --dry-run   # every check, then what it would push
just release X.Y.Z             # push main, wait for its CI, tag, push the tag
```

The recipe pushes main, waits for the `ci.yml` run on that exact commit, and
tags only if the run is green. The tag push is the only publish path: never
`cargo publish`, push main or tag by hand. Each refusal prints `error:` and a
`hint:` with the way out. Finish a release whose `release.yml` run failed
on the same tag with `gh run rerun <run> --failed`. A pushed tag never moves.

== Trusted publishing

`release.yml` authenticates the publish job with
#link("https://crates.io/docs/trusted-publishing")[Trusted Publishing], so no
registry token outlives the job. The job requests a short-lived token from
`rust-lang/crates-io-auth-action`, and crates.io trusts it because the job
runs in the `crates-io` environment and holds `id-token: write`.

The crate owner sets this up once, before the workflow lands. On crates.io,
open `linecop`, then Settings → Trusted Publishing, and add a GitHub entry for
owner `mlavrinenko`, repository `linecop`, workflow `release.yml` and
environment `crates-io`. Land the change and cut a release, then delete the
`CARGO_REGISTRY_TOKEN` repository secret, since no workflow reads it. A green
publish job proves the entry matches, and a `403` means it does not.

= Code style

clippy lints sit at `deny` level, so the project does not compile
with violations.

Key restrictions:
- No `unwrap()` or `expect()` on a fallible path: use `?` or `anyhow`/`thiserror` error handling
- No `todo!()`, `unimplemented!()`, `unreachable!()`: handle all cases
- No `unsafe` code
- No wildcard imports (`use foo::*`)
- No single-character variable names (minimum 2 characters)
- Functions: max 70 lines, max 5 arguments, max cognitive complexity 20
- YAML mappings use block style. `just lint-yaml` rejects a flow `{}` mapping,
  except in `examples/landing/.linecop.yaml`, which the landing shows compact

= Error handling

- Use `anyhow::Result` for application-level code (binaries, CLI)
- Use `thiserror::Error` for library error types that callers will match on
- Propagate errors with `?`. Do not `unwrap()` or `expect()` a fallible path.
  A schema builder in `src/config/cap.rs`, `restriction.rs`, `rule.rs` or
  `scope.rs` may `expect()` an infallible conversion, with the reason in the
  message

= Project structure

Keep `main.rs` as a thin entry point: argument parsing, logger init, and a
call into library code. All logic belongs in `lib.rs` (and its modules).
Coverage excludes `main.rs`, so anything there stays untested by default.

= Code coverage

Minimum 70% coverage enforced via `cargo-tarpaulin`. Run `just cover` to check.
Coverage excludes `main.rs`: keep it thin and move testable logic to `lib.rs`.

Settings live in `tarpaulin.toml`, including `engine = "Llvm"`: the default
ptrace engine aborts this suite mid-run (`ESRCH: No such process`) instead of
reporting a number. Keep the value capitalized as tarpaulin spells the variant.
An unparseable `tarpaulin.toml` is only a warning, after which tarpaulin runs
with its defaults and no threshold at all. `just cover` fails on that warning,
so the fallback cannot pass silently.

CI runs `just cover` as its own job. `just check` leaves it out, since coverage
builds use different rustflags and would rebuild the whole tree on every
switch.

= File size limits

- Rust files: 500 lines max
- Markdown files: 200 lines max
- Typst sources and shell scripts under `docs/`: 400 lines max

When a file exceeds the limit, split it into modules or separate documents.

= Submitting changes

1. Run `just check` before submitting. It runs clippy, tests, the docs gate
  and the file size check
2. Run `just fmt` to format code
3. Ensure `just cover` meets the 70% threshold
