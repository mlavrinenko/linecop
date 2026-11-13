#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add a --top flag to show the N closest files",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 3,
  tags: ("cli", "stateless"),
)

= AS-IS

+ Run `linecop --baseline 85` on a tree with thousands of files.
+ The report lists every file at or above the baseline, in path order, and nothing below it.
+ 🔴 The file that needs splitting is buried, and there is no way to ask for the ten closest files.

= TO-BE

- 🟢 `--top N` prints the N files with the least headroom, sorted by worst ratio, overage, then path.
- 🟢 `--baseline` still decides failure, so `--top 10` exits 0 when no gauge breaches.
- 🟢 Text marks a breach `---`, a near gauge `~~~`, and a gauge under the band with no line.
- 🟢 `--top` with `--format paths` is a usage error; paths stays the violating list.
- 🟢 JSON adds a file `status` (worst gauge) and a `status` on every gauge.
- 🟢 `checker::check` returns every capped file and gauge, `run` sets the exit code, `report` selects, sorts and truncates.

```text
--- src/big.rs: 600 lines (limit: 500, +100 over)
~~~ src/near.rs: 470 lines (limit: 500, 94%)
10 closest files; 1 over limit.
```

= Changes

- `tests/it/top.rs`: the red test first, for sorting, truncation, markers, the paths conflict, and JSON status.
- `tests/it/main.rs`: register the new test module.
- `src/checker.rs`: return every capped file with every gauge; keep the breach predicate used by the exit code.
- `src/checker/comments.rs`, `src/checker/comment_blocks.rs`: return every capped scope gauge, not only the breaches.
- `src/report.rs`: compute each gauge's status, sort by the worst ratio, truncate, print the neutral marker and the summary.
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
