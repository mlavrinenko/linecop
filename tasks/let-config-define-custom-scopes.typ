#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Let config define custom scopes",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 4,
  tags: ("config", "stateless"),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    )
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ"),
)

= AS-IS

+ Add a `todo` scope under `scopes` in `.linecop.yaml`.
+ The old section only tunes the built-in `comment` and `comments`, and a `todo` cap under `limits.Rust` is a config error.
+ 🔴 A project cannot cap TODO comments without a new built-in, and `select: comment` plus `per` makes the name and selector disagree.

= TO-BE

- 🟢 `scopes.<name>` defines a measure with `select: comment-block|comment-lines`, optional `contains`, `gap` for blocks, and required `message`.
- 🟢 A restriction, `default` and a rule accept the name; an unknown name is a config error.
- 🟢 `contains` filters comment nodes for both select kinds; for `comment-lines`, only matching lines count per file.
- 🟢 `contains` runs before gap merging; a non-matching node keeps blocks separate.
- 🟢 A `comment-block` scope reports one gauge per block with lines, bytes and message; a `comment-lines` scope one per file with lines only.
- 🟢 It uses the built-in resolver, checker and report path.

```yaml
scopes:
  todo:
    select: comment-block
    contains: TODO
    gap: 0
    message: "too many TODOs"
  todo_total:
    select: comment-lines
    contains: TODO
    message: "too many TODOs"
restrictions:
  source:
    todo: 2
rules: [{ where: languages.Rust, apply: source }]
```

= Changes

- `tests/it/config_scopes.rs`: the red test first, for parsing, a missing message, case-sensitive `contains`, a non-matching node between matches, `comment-lines` with `contains`, per-file aggregation, gap, byte rejection and an unknown name.
- `tests/it/main.rs`: keep the module registered.
- `src/config/scope.rs`: parse custom scopes, resolve `select` and `contains`, and validate the name and metrics.
- `src/config.rs`: accept custom names in `default` and `restrictions`, and reject an unknown one.
- `src/checker/comment_blocks.rs`: filter nodes by `contains` before gap merging; emit one gauge per block or per file.
- `src/checker/comments.rs`: aggregate `comment-lines` scopes per file.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the section and the example.

= Alternatives

- `select: comment` plus `per: block|file`: the name and selector disagree; the built-in kinds already encode the grouping.
- Regex selectors: a literal substring is enough, and regex invites accidental matches.
- A built-in `todo` scope: every project's marker differs, so a config-defined measure stays general.

= Out of scope

- AST query selectors, regex, function or test scopes.
- Embedded languages and docstrings.
- Byte caps for `comment-lines` scopes.
