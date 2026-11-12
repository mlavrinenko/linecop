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

- README config section: scalar shorthand, the scope map, `comment` versus `comments`, the bytes object, `gap`, `message`, override examples, and the unsupported-language error.
- `CHANGELOG.md`: an unreleased entry naming the JSON shape change and the MSRV bump.
- `linecop-schema.json`: regenerate with `just schema`.
- `skills/linecop/SKILL.md`: where a limit comes from, the comment caps, and the `comment` versus `comments` distinction.
- `linecop init` starter: add a short commented example only if it stays a starter, not a tutorial.
- `www/index.html`: update the config snippet if it names the old shape.

= Out of scope

- Custom scopes.
- A docs site page beyond the README.
