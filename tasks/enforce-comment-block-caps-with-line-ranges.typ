#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Enforce comment block caps with line ranges",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 5,
  links: parent("cap-comment-blocks-and-total-comments.typ")
    + depends-on("enforce-total-comment-caps-from-tokei.typ")
    + depends-on("extract-comment-blocks-with-ast-grep.typ"),
)

= Summary

Wire the extracted comment blocks into the checker for the `comment` scope. Every block is compared with its effective line and byte caps, and a breach reports the block's line range and message.

= Scope

- The checker calls the extractor only for files whose effective caps include `comment`.
- A `comment` cap accepts `lines` and/or `bytes`; a block breaches when either is over.
- A scope gauge carries `start` and `end`. Text output names the range; JSON adds them to the `scopes` array introduced by the total-comments leaf.
- One gauge is reported per breaching block, and `--format paths` prints the file once even when several blocks breach. Text output repeats the path for each block; test a file with two breaching blocks.
- `--baseline` applies to block line and byte caps, and each scope gauge carries its own `baseline-limit`.
- A `comment` cap on a language outside the comment-cap table fails the run as an operational error with exit 2, whether the cap came from `limits` or an override. Extend the `Result<Vec<Violation>>` path introduced by the total leaf through `lib::run` and `main`; add binary tests with an override on `*.json` and `*.md`.
- End-to-end tests through the binary cover a long block, a long single-line comment caught by bytes, a block under the cap, a block merged across a blank line, two breaching blocks in one file, a block comment continuing after code, override precedence, JSON line numbers, and exit 2.
- `src/checker.rs` is 488 lines and `tests/it/cli.rs` is 444 lines, both under the repo's 500-line cap. Split the checker into `src/checker/` modules and add `tests/it/comments.rs` registered in `tests/it/main.rs` rather than growing either file past its limit.

= Out of scope

- Total comment caps; the previous leaf.
- Custom scopes and docstrings.
- Rewriting the JSON envelope beyond adding scope ranges.
