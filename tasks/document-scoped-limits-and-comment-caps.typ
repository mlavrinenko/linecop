#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Document scoped limits and comment caps",
  kind: "docs",
  status: proposed(2026, 11, 12),
  difficulty: 2,
  links: parent("cap-comment-blocks-and-total-comments.typ")
    + depends-on("enforce-comment-block-caps-with-line-ranges.typ"),
)

= Summary

Document the new config surface and the pre-1.0 JSON change so a user can cap comment blocks without reading the implementation.

= Scope

- README config section: scalar shorthand, the scope map, `comment` versus `comments`, the bytes object, `gap`, `message`, override examples, the literate-language rejection, and the unsupported-language error.
- README JSON paragraph and the `skills/linecop/SKILL.md` JSON field list: add the `scopes` array and its fields.
- README `count_mode` paragraph: say it still governs only the file gauge; `comments` is an independent comment-line cap; trailing line comments and the code-sharing first line of a trailing block comment are not counted, while a block comment's full-line continuation lines are.
- `CHANGELOG.md`: an unreleased entry naming the JSON shape change, the MSRV bump, and the literate-language restriction.
- `linecop init` starter: no change unless a short commented example stays a starter. If it is added, append it after the `limits` block and update the `src/init.rs` and `tests/it/subcommands.rs` assertions that the file starts with `limits:`.
- `www/index.html`: no change. Its scalar and override snippet remains valid shorthand.
- `README.md` is 196 lines against the repo's 200-line cap. Tighten existing prose enough to add the new section, then run `cargo run -q -- --quiet` as part of the task.

= Out of scope

- Custom scopes.
- `linecop-schema.json` generation; the config leaf owns it, this task only confirms it is in sync.
- A docs site page beyond the README.
