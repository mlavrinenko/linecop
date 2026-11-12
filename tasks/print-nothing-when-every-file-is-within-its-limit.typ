#import "@local/mindtape:0.2.0": *

#show: task.with(
  title: "Print nothing when every file is within its limit",
  status: cancelled(
    2026,
    11,
    12,
  )[premise stale: --quiet exists, and the gate wrapper's capture already hides the success line],
)

= Summary

A clean run prints `All files within size limits.` (`src/report.rs:112`). The
exit code already says so, and every gate runner that calls linecop has to
swallow the line. awesome-langnostic's `scripts/lint.sh` wraps each linter in
`out=$(… 2>&1) || print` just to hide it:

```
$ linecop; echo $?
All files within size limits.
0
```

typos and actionlint print nothing on a pass. linecop
should match, so a gate that passes stays silent. A `--verbose` flag brings the
line back for anyone who wants the confirmation.

= Scope

- Drop the success line in `src/report.rs` on a clean run. A violation or a
  near-limit warning still prints as now.
- Add `--verbose`, which prints the success line again. It affects text output
  only, and conflicts with `--quiet`; `--format json` and `--format paths`
  stay machine-readable either way.
- Flip `text_format_no_violations` in `src/report.rs` to assert empty output,
  and add a test that verbose prints the line.
- List `--verbose` in the README options table and use it in the website demos
  that show a clean run.
- Mention the silent pass and `--verbose` in the CHANGELOG as a behaviour
  change.
