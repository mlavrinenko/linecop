# Contributing to linecop

## Worktrees

Work in parallel in a sibling worktree. `just fork` makes one and `just land`
merges it back; both wrap [worktrunk](https://worktrunk.dev) (`wt`, from the
dev shell) with the flags this repo needs, because a bare `wt merge` squashes
away each commit's `Refs:` footer and commits a dirty tree.

```bash
just fork <slug>           # a sibling worktree on a new branch, .envrc allowed
just fork <slug> --base=@  # the same, from the current commit, not main
just land                  # in the worktree: gate, wip check, fast-forward, remove
```

A worktree only gets commits, never your working tree, so commit first. Do not
`git stash` in one: all worktrees share a single stash list.

[.config/wt.toml](.config/wt.toml) holds the hooks, so a clone with nix and
direnv needs no worktrunk config of its own. A new worktree runs `direnv allow`;
before the fast-forward `just check` and `mt check --commits main..HEAD` run,
and the second refuses a branch that names a task still `wip`.

## Versioning

SemVer applies with one pre-1.0 rule: a patch never breaks the public API, and
a minor may. Every break gets a `**Breaking:**` bullet in `CHANGELOG.md`, so a
user can route upgrades. 0.9.0 is the first such minor.

The stable API is `run`, `check_content`, `explain`, `config`, `CheckReport`,
`FileReport`, `Gauge`, `ScopeGauge`, `Format` and `report::print`; `init`,
`schema` and `discovery::ConfigSearch` stay public for the binary. `Config`,
`Cap`, `CheckReport`, `Gauge`, `ScopeGauge` and `RunOptions` are
`#[non_exhaustive]`, and `RunOptions::new` builds the defaults, so adding a
field is not a break. The `comment` and `counter` modules are internal.

At 1.0, `cargo-semver-checks` joins CI; before 1.0 this policy and the
changelog are the gate.

## Releasing

Bump `version` in `Cargo.toml` (and `Cargo.lock`), give the release a dated
`CHANGELOG.md` section (`## X.Y.Z - date`) and commit it on main; don't push.
Then:

```bash
just release X.Y.Z --dry-run   # every check, then what it would push
just release X.Y.Z             # push main, wait for its CI, tag, push the tag
```

The recipe pushes main, waits for the `ci.yml` run on that exact commit, and
tags only if the run is green. The tag push is the only publish path: never
`cargo publish`, push main or tag by hand. Each refusal prints `error:` and a
`hint:` with the way out. A release whose `release.yml` run failed is finished
on the same tag with `gh run rerun <run> --failed`; a pushed tag never moves.

### Trusted Publishing

`release.yml` authenticates the publish job with [Trusted
Publishing](https://crates.io/docs/trusted-publishing), so no registry token
outlives the job. The job requests a short-lived token from
`rust-lang/crates-io-auth-action`, and crates.io trusts it because the job runs
in the `crates-io` environment and holds `id-token: write`.

The crate owner sets this up once, before the workflow lands. On crates.io,
open `linecop`, then Settings → Trusted Publishing, and add a GitHub entry for
owner `mlavrinenko`, repository `linecop`, workflow `release.yml` and
environment `crates-io`. Land the change and cut a release, then delete the
`CARGO_REGISTRY_TOKEN` repository secret, since no workflow reads it any more.
A green publish job proves the entry matches, and a `403` means it does not.

## Code Style

All clippy lints are set to `deny` level — the project will not compile with violations.

Key restrictions:
- No `unwrap()` — use `?` operator or `anyhow`/`thiserror` error handling
- No `todo!()`, `unimplemented!()`, `unreachable!()` — handle all cases
- No `unsafe` code
- No wildcard imports (`use foo::*`)
- No single-character variable names (minimum 2 characters)
- Functions: max 70 lines, max 5 arguments, max cognitive complexity 20
- YAML mappings use block style; `just lint-yaml` rejects a flow `{}` mapping

## Error Handling

- Use `anyhow::Result` for application-level code (binaries, CLI)
- Use `thiserror::Error` for library error types that callers will match on
- Propagate errors with `?` — never `unwrap()` or `expect()`

## Project Structure

Keep `main.rs` as a thin entry point — argument parsing, logger init, and a call into
library code. All logic belongs in `lib.rs` (and its modules). `main.rs` is excluded from
coverage, so anything there is untested by default.

## Code Coverage

Minimum 70% coverage enforced via `cargo-tarpaulin`. Run `just cover` to check.
`main.rs` is excluded — keep it thin and move testable logic to `lib.rs`.

Settings live in `tarpaulin.toml`, including `engine = "Llvm"`: the default
ptrace engine aborts this suite mid-run (`ESRCH: No such process`) instead of
reporting a number. Keep the value capitalized exactly as tarpaulin spells the
variant — an unparseable `tarpaulin.toml` is only a warning, after which
tarpaulin runs with its defaults and no threshold at all. `just cover` fails on
that warning so the fallback cannot pass silently.

CI runs `just cover` as its own job; `just check` leaves it out, since coverage
builds use different rustflags and would rebuild the whole tree on every switch.

## File Size Limits

- Rust files: 500 lines max
- Markdown files: 200 lines max

When a file exceeds the limit, split it into modules or separate documents.

## Submitting Changes

1. Run `just check` before submitting — it runs clippy, tests, and file size checks
2. Run `just fmt` to format code
3. Ensure `just cover` meets the 70% threshold
