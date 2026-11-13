#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: slot(
    "title",
    prompt: "Task title, imperative verb first",
    example: "Fix the example crash",
  ),
  kind: "fix",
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
  prompt: "Numbered steps anyone can follow, with a fenced repro; open the defect step with 🔴",
  example: ````typ
  + Run `linecop --example src/`.
  + 🔴 It exits 101 with the trace below.

  ```
  thread 'main' panicked at src/example.rs:42
  ```
  ````,
)

= Environment

#slot(
  "environment",
  kind: "raw",
  prompt: "Where the repro runs: linecop version, OS and platform",
  example: ```typ
  linecop 0.8.1, Linux x86_64, Rust 1.85.
  ```,
)

= TO-BE

#slot(
  "to-be",
  kind: "raw",
  prompt: "Bullets opening with 🟢, plus a fenced example of the fixed shape",
  example: ````typ
  - 🟢 The flag exits 0 and prints the field.
  - 🟢 A bad path exits 1 with a message, not a panic.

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
  - `tests/it/example.rs`: the red test first, the panic as a regression.
  - `src/example.rs`: guard the missing value.
  ```,
)

= Out of scope

#slot(
  "out-of-scope",
  kind: "raw",
  prompt: "Bullets: what not to touch, and why",
  example: ```typ
  - The flag's output format. This task only stops the panic.
  ```,
)
