#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Decide the example policy",
  ),
  kind: "decision",
  difficulty: slot("difficulty", kind: "int", default: 2),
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
  + Read the policy that covers the field.
  + 🔴 It never says whether a patch may rename it, so two readers guess differently.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢: the call this task records, plus a fenced example",
  example: ````typ
  - 🟢 The policy says a patch never breaks the field.
  - 🟢 A breaking rename waits for a minor release and a changelog note.

  ```
  0.x patch: no breaking changes
  0.x minor: breaking changes allowed, with a changelog note
  1.0: semver checks in CI
  ```
  ````,
)

= Changes

#slot(
  "changes",
  kind: "raw",
  prompt: "One bullet per file: `path`, then what changes there; name this task file",
  example: ```typ
  - `tasks/example.typ`: records this decision; no code changes.
  ```,
)

= Alternatives

#slot(
  "alternatives",
  kind: "raw",
  prompt: "Bullets: each design considered, and why it lost",
  example: ```typ
  - Freeze the surface now: the flags are still moving, so the promise would be false.
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - The implementation. A separate task makes the decision real.
  ```,
)
