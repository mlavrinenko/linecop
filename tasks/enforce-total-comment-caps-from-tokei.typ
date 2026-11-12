#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Enforce total comment caps from tokei",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 3,
  links: parent("cap-comment-blocks-and-total-comments.typ")
    + depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ"),
)

= Summary

`FileStats.comments` already counts comment lines, including nested blobs, for ordinary languages. Use it for the `comments` scope, so total comment limits need no parser and work even where ast-grep has no grammar. Literate languages (`Markdown`, `MDX`, `Plain Text`) are rejected by config validation and by the effective-cap check, because tokei counts their prose as comments.

= Scope

- The checker reads the effective `comments` cap for a file and compares it with `FileStats.comments`.
- Before measuring, reject an effective `comments` cap on a literate language with exit 2, whether the cap came from `limits` or an override. Change `checker::check` to return `Result<Vec<Violation>>` and thread the error through `lib::run` and `main`; add a test with `overrides: [{ pattern: "docs/*.md", comments: 30 }]`.
- `comments` follows tokei's definition: a blank line inside a block comment counts as comment; a trailing line comment after code counts as code; the code-sharing first line of a trailing block comment counts as code, while its full-line continuation lines count as comments. The block extractor must use the same rule.
- A violation can carry a file gauge and one or more scope gauges. Text output names the scope and count; JSON adds a `scopes` array while keeping the file fields. This is a pre-1.0 JSON shape change, not a removal of existing fields.
- Each scope gauge carries the scope's `message`, defaulting to a short built-in sentence, and its own `baseline-limit` when a baseline is active.
- The file summary must not print `+0` or a file-line overage when only a scope breaches. Count scope line overages separately or suppress the file-line summary; test both.
- `--baseline` applies to `comments` as it does to `file`. `count_mode` still governs only the file gauge; the `comments` cap is independent.
- Tests cover under and over the total, a scope-only override reaching the scanner, baseline behaviour, a Markdown rejection from both `limits` and an override with binary exit 2, JSON, the text summary, and `--format paths` printing one path per file.
- `src/checker.rs` is near its 500-line cap. Move scope gauges into `src/checker/` or a new module if the change would cross it.

= Out of scope

- Per-block comment caps; the ast-grep leaf.
- Byte caps for `comments`; tokei exposes lines only.
- Docstrings, which tokei leaves out by default.
