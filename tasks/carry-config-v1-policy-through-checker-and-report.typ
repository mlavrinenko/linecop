#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Carry config v1 policy through checker and report",
  kind: "feat",
  difficulty: 5,
  tags: ("config", "report", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ"),
)

= AS-IS

+ Run a file that breaches a file cap and a comment cap.
+ The checker builds gauges from `limits` and `overrides`, and the report hard-codes `comment` as the block scope.
+ 🔴 The new measures (`comment-block`, `comment-lines`, custom) have no single path to the gauges, and a capped file that is not over its limit is dropped.

= TO-BE

- 🟢 Every gauge is built from the resolver's effective caps, not from config sections.
- 🟢 `checker::check` returns a report with every capped file and every gauge, including near and ok; `run` derives the exit code from it.
- 🟢 Text and JSON name measures `file`, `comment-block`, `comment-lines` and custom names.
- 🟢 A cap's effective message reaches `Violation` for the file cap and `ScopeGauge` for each measure; a block keeps its range.
- 🟢 A file with no caps is absent, and an ignored file is absent.

```text
--- src/big.rs: 600 lines (limit: 500, +100 over; split this module)
--- src/lib.rs:40-52: comment-block 13 lines (limit: 12, +1 over)
```

= Changes

- `tests/it/config_policy.rs`: the red test first, for a rule-driven file cap, the new measure names, a no-cap file, an ignored file, near and ok gauges, and JSON measure names.
- `tests/it/main.rs`: register the new test module.
- `src/checker.rs`: return a `CheckReport` with every capped file and gauge; carry the file-cap message on `Violation`.
- `src/checker/comment_blocks.rs`, `src/checker/comments.rs`: read effective caps and emit measure names.
- `src/lib.rs`: derive the exit code from the report.
- `src/report.rs`: accept the report and serialize the new measure names.
- `src/report/tests.rs`: update the fixtures.
- `tests/it/comments.rs`, `tests/it/comment_totals.rs`: update the expectations.

= Alternatives

- Keep the old names in the report: two vocabularies and a permanent translation layer.
- Keep only breaching files in the checker: `--top` cannot show a file under the band.
- Print the restriction name: the report names the measure and its message; the rule chain belongs in `explain`.

= Out of scope

- Message validation and printed precedence; the messages task owns them.
- `explain`; its own task.
- `--top` selection and status; its own task.
