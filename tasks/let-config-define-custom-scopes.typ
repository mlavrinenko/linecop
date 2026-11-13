#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Let config define custom scopes",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 4,
  tags: ("config", "stateless"),
  links: depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ")
    + depends-on("enforce-comment-block-caps-with-line-ranges.typ")
    + depends-on("add-breach-messages-to-file-caps-and-overrides.typ"),
)

= AS-IS

+ Add a `todo` scope under `scopes` in `.linecop.yaml`.
+ The section accepts only the built-in `comment` and `comments`.
+ 🔴 A `todo: 2` entry under `limits.Rust` is a config error, so a project cannot cap `TODO` comments without a new built-in.

= TO-BE

- 🟢 `scopes.<name>` defines a scope once with `select: comment`, `per: block|file`, optional literal `contains`, `gap` for blocks, and `message`.
- 🟢 `limits` and `overrides` accept the name; an unknown name is a config error.
- 🟢 `contains` filters comment nodes before gap merging; a non-matching node between matches keeps blocks separate.
- 🟢 Per-block scopes report one gauge per breaching block; per-file scopes one gauge per file, and a per-file scope rejects a byte cap.
- 🟢 The scope uses the same checker, report and message path as the built-ins; its `message` is the default.

```yaml
scopes:
  todo:
    select: comment
    per: block
    contains: TODO
    gap: 0
    message: "too many TODO lines"
limits:
  Rust:
    todo: 2
```

= Changes

- `tests/it/config_scopes.rs`: the red test first, for parsing, case-sensitive `contains`, a non-matching node between matches, per-file aggregation, gap, byte rejection and an unknown name.
- `tests/it/main.rs`: register the new test module.
- `src/config/scope.rs`: parse custom scopes, resolve `contains`, and validate the name and per-value.
- `src/config.rs`: accept custom names in `limits` and `overrides`, and reject an unknown one.
- `src/checker/comment_blocks.rs`: filter nodes by `contains` before gap merging; emit one gauge per block or per file.
- `src/schema.rs`, `linecop-schema.json`: allow a custom scope name and the new fields.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the section and the example.

= Alternatives

- Regex selectors: a literal substring is enough for the first need, and regex invites accidental matches.
- Function or test scopes: these need AST queries; later, if asked.
- A built-in `todo` scope: every project's marker differs, so a config-defined scope stays general.

= Out of scope

- AST query selectors, regex, function or test scopes.
- Embedded languages and docstrings.
- Byte caps for per-file custom scopes.
