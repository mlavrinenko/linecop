#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Test that a task carries the shape",
  ),
  kind: slot("kind", example: "test"),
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
  + Run `linecop src/` on a file over its cap.
  + 🔴 The report shows the count but not the file's purpose.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢, plus a fenced example of the shape",
  example: ````typ
  - 🟢 The report names the file and its cap.
  - 🟢 A file under the cap prints no marker.

  ```
  src/big.rs: 600 lines (limit: 500)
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
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - Other checks. Each gets its own task.
  ```,
)
