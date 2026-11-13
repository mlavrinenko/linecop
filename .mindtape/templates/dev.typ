#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Wire the example check into CI",
  ),
  kind: "dev",
  difficulty: slot("difficulty", kind: "int", default: 3),
  tags: slot(
    "tags",
    kind: "list",
    default: ("ci", "stateless"),
    example: ("ci", "stateless"),
  ),
)

= AS-IS

#slot(
  "as-is",
  kind: "raw",
  prompt: "Numbered steps anyone can follow; open the step that shows the defect with 🔴",
  example: ```typ
  + Open the workflow that runs the gate.
  + 🔴 It never runs the new check, so a broken tree still merges.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢, plus a fenced example of the shape",
  example: ````typ
  - 🟢 The workflow runs the check on every pull request.
  - 🟢 A failure prints the command that fixes it.

  ```
  $ just check
  ok
  ```
  ````,
)

= Changes

#slot(
  "changes",
  kind: "raw",
  prompt: "One bullet per file: `path`, then what changes there",
  example: ```typ
  - `.github/workflows/ci.yml`: add the check step.
  - `Justfile`: expose the check.
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - The release workflow. This gate runs on pull requests only.
  ```,
)
