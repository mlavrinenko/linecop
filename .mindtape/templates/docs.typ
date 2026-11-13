#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Document the example field",
  ),
  kind: "docs",
  difficulty: slot("difficulty", kind: "int", default: 3),
  tags: slot(
    "tags",
    kind: "list",
    default: ("docs", "stateless"),
    example: ("docs", "stateless"),
  ),
)

= AS-IS

#slot(
  "as-is",
  kind: "raw",
  prompt: "Numbered steps anyone can follow; open the step that shows the defect with 🔴",
  example: ```typ
  + Read the page that explains the check.
  + 🔴 It never names the new field, so a reader cannot find it.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢, plus a fenced example of the documented shape",
  example: ````typ
  - 🟢 The page names the field and its default.
  - 🟢 A runnable example shows the output.

  ```
  $ linecop --example src/
  example: on
  ```
  ````,
)

= Source of truth

#slot(
  "source-of-truth",
  kind: "raw",
  prompt: "Bullets: the code, config or live output the prose must match",
  example: ```typ
  - `src/example.rs`: where the field is read.
  ```,
)

= Changes

#slot(
  "changes",
  kind: "raw",
  prompt: "One bullet per file: `path`, then what changes there",
  example: ```typ
  - `README.md`: the field reference.
  - `skills/linecop/SKILL.md`: the agent-facing note.
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - A docs site. The README carries the reference.
  ```,
)
