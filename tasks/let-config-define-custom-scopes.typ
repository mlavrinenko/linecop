#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Let config define custom scopes",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 4,
  links: depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ"),
)

= Summary

The built-in `comment` and `comments` scopes cover the first need. The `scopes` section should also let a project define a named scope once and use it in `limits` and `overrides`.

= Scope

- `scopes.<name>` accepts `select: comment`, `per: block` or `per: file`, an optional literal `contains` filter, `gap` for block scopes, and `message`.
- A scope referenced in `limits` or `overrides` but neither built in nor defined is a config error.
- A custom scope uses the same checker and report path as the built-in comment scopes.
- Example: a `todo` scope matching `TODO` comments, capped at 2 lines, without adding a Rust-specific config key.
- Tests cover parsing, validation, per-file aggregation, gap, and reports.

= Out of scope

- AST query selectors, and function or test scopes; later, if asked.
- Regex in selectors.
