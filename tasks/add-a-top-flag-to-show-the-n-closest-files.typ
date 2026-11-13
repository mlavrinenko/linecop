#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add a --top flag to show the N closest files",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 3,
  tags: ("cli", "stateless"),
  links: depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("add-breach-messages-to-config-caps.typ")
    + depends-on("add-cli-limit-overrides.typ"),
)

= AS-IS

+ Run `linecop --baseline 85` on a tree with thousands of files.
+ The report lists every file at or above the baseline, in path order, and nothing below it.
+ 🔴 The file that needs splitting is buried, and there is no way to ask for the ten closest files.

= TO-BE

- 🟢 `--top N` prints the N files with the least headroom, sorted by worst ratio, overage, path.
- 🟢 `--baseline` still decides failure, so `--top` exits 0 with no breach.
- 🟢 A gauge is `over` above the limit, `near` at or above the baseline, `ok` below; a file takes its worst, text marks `---`, `~~~` or nothing.
- 🟢 A near row carries the cap's message.
- 🟢 `--top` with `--format paths` is a usage error; paths stays the violating list.
- 🟢 JSON emits selected files under `--top`, only breaches otherwise, with `status` on every gauge.
- 🟢 `report` sorts and truncates the every-gauge report; `run` sets the exit code.

```text
--- src/big.rs: 600 lines (limit: 500, +100 over; split this module)
~~~ src/near.rs: 470 lines (limit: 500, 94%)
10 closest files; 1 over limit.
```

= Changes

- `tests/it/top.rs`: the red test first, for sorting, truncation, a 94% near row at baseline 90 and its message, the paths conflict, JSON status, multiple gauges and the baseline exit code.
- `tests/it/main.rs`: register the new test module.
- `src/report.rs`: compute each gauge's status, sort by the worst ratio, truncate, print the markers and the summary.
- `src/main.rs`: parse `--top`, reject it with `--format paths`, and thread it into the run.
- `src/lib.rs`: add `RunOptions.top`, derive the exit status from the report, and pass it to `report`.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the flag and its output.

= Alternatives

- Reorder only the files already reported: this cannot show a file under the baseline unless `--baseline 1` is set, which changes the exit code.
- Add `--near PCT`: `--baseline` already sets the band, and `--top` composes with it.
- Sort every report by default: that changes output for every run; ship it under `--top` first.

= Out of scope

- Changing the meaning of `--baseline` or the exit codes.
- A separate top-only output format; text and JSON carry it.
- Sorting `--format paths`; that output is consumed by other tools.
