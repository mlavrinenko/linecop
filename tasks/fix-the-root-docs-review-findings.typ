#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Fix the root docs review findings",
  kind: "docs",
  difficulty: 3,
  tags: ("docs", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ The root docs render from `docs/src`.
+ 🔴 Exit-code and `check_content` wording is imprecise, the action accepts one path but the docs say several, and CONTRIBUTING claims no `expect()`.


= TO-BE

- 🟢 The docs match the binary and the action: baseline exit codes, `check_content`'s report, one path, `-q` rejection.
- 🟢 CONTRIBUTING explains the infallible schema `expect()`; the skill example is runnable.
- 🟢 `action.yml` accepts one path and names `-q` in its warning.

```
linecop --baseline 90
```


= Source of truth

- `src/lib.rs`, `src/main.rs`, `src/report.rs`: return types, CLI args and exit codes.
- `action.yml`, `scripts/install-linecop.sh`: action behavior and install exit code.


= Changes

- `docs/src/readme.typ`, `docs/src/contributing.typ`, `docs/src/skill.typ`: the prose.
- `README.md`, `CONTRIBUTING.md`, `skills/linecop/SKILL.md`: rerender.
- `action.yml`: one path and the `-q` warning.


= Out of scope

- The site pages; their own task.

