#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Let config define custom scopes",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 4,
  links: depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ")
    + depends-on("enforce-comment-block-caps-with-line-ranges.typ"),
)

= Summary

The built-in `comment` and `comments` scopes cover the first need. The `scopes` section should also let a project define a named scope once and use it in `limits` and `overrides`.

= Scope

- `scopes.<name>` accepts `select: comment`, `per: block` or `per: file`, an optional literal `contains` filter, `gap` for block scopes, and `message`.
- `contains` is a case-sensitive literal substring of the comment node text. Filter comment nodes first, then merge the selected nodes by `gap`; a non-matching comment node between two matches keeps them in separate blocks. `lines` and `bytes` count only the selected nodes.
- A custom scope uses the same checker and report path as the built-in comment scopes: one gauge per breaching block for `per: block`, one gauge per file for `per: file`, and the scope `message`.
- A per-file custom scope rejects a byte cap in v1, as the built-in `comments` scope does.
- A scope referenced in `limits` or `overrides` but neither built in nor defined is a config error.
- Example: a `todo` scope matching `TODO` comments, capped at 2 lines, without adding a Rust-specific config key.
- Tests cover parsing, validation, case-sensitive `contains`, a non-matching node between matches, per-file aggregation, gap, byte rejection, and reports.

= Out of scope

- AST query selectors, and function or test scopes; later, if asked.
- Regex in selectors.
