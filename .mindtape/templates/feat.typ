#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Add the example flag",
  ),
  kind: "feat",
  difficulty: slot("difficulty", kind: "int", default: 3),
  tags: slot(
    "tags",
    kind: "list",
    default: ("stateless",),
    example: ("stateless",),
  ),
)

= AS-IS

#slot(
  "as-is",
  kind: "raw",
  prompt: "Numbered steps anyone can follow; open the step that shows the defect with 🔴",
  example: ```typ
  + Run `linecop --example src/`.
  + 🔴 The flag is rejected, so the policy cannot be set from CI.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢, plus a fenced example of the shape",
  example: ````typ
  - 🟢 `--example` prints the new field.
  - 🟢 The flag composes with `--top`.

  ```
  $ linecop --example src/
  example: on
  ```
  ````,
)

= Changes

#slot(
  "changes",
  kind: "raw",
  prompt: "One bullet per file: `path`, then what changes there; the red test first",
  example: ```typ
  - `tests/it/example.rs`: the red test first.
  - `src/example.rs`: implement the change.
  - `README.md`: document the flag.
  ```,
)

= Alternatives

#slot(
  "alternatives",
  kind: "raw",
  prompt: "Bullets: each design considered, and why it lost",
  example: ```typ
  - A config-only field: CI still cannot set a one-off policy.
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - Other flags. Each gets its own task.
  ```,
)
