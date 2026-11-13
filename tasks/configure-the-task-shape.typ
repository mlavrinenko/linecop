#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Configure the task shape",
  kind: "dev",
  difficulty: 3,
  tags: ("tasks", "stateless"),
  status: done(2026, 11, 13),
)

= AS-IS

+ Open a task filed before today: it uses `Summary` and `Scope`, and its `TO-BE` has no fenced example.
+ `mt check` has no rule for the body sections.
+ 🔴 An agent can drop `TO-BE` or write a wall of prose and still pass.

= TO-BE

- 🟢 `.mindtape/config.toml` extends `mindtape:tasks` with `examples` and `statefulness`.
- 🟢 Local rules require AS-IS, TO-BE, Changes and Out of scope, and a fenced TO-BE.
- 🟢 A feat, fix or refactor names its test in Changes; a CI task can tag `no-test`.
- 🟢 `.mindtape/templates/` carries a compliant skeleton for each kind this repo uses.
- 🟢 Every open task uses AS-IS, TO-BE, Changes, Alternatives where required, and Out of scope.

```text
$ mt check
ok: 33 tasks
```

= Changes

- `.mindtape/config.toml`: the pack, the local require rules and the test-path rule.
- `.mindtape/templates/`: the generic, feat, fix, docs, dev and decision templates.
- `tasks/`: rewrite the open tasks and split the library API task into three.

= Out of scope

- Changing the status legend or the `just check` gate.
- Adding dogfood, ICE priority, WIP caps or commit-hook wiring.
- Rewriting closed tasks.
