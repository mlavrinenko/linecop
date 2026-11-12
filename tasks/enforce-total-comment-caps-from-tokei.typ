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

`FileStats.comments` already counts comment lines, including nested blobs, for every language tokei knows. Use it for the `comments` scope, so total comment limits need no parser and work even where ast-grep has no grammar.

= Scope

- The checker reads the effective `comments` cap for a file and compares it with `FileStats.comments`.
- A violation can carry a file gauge and one or more scope gauges. Text output names the scope and count; JSON adds a `scopes` array while keeping the file fields, a deliberate pre-1.0 break.
- Each scope gauge carries the scope's `message`, defaulting to a short built-in sentence.
- `--baseline` applies to `comments` as it does to `file`.
- Tests cover under and over the total, a scope override, baseline behaviour, JSON, and `--format paths` printing one path per file.

= Out of scope

- Per-block comment caps; the ast-grep leaf.
- Byte caps for `comments`; tokei exposes lines only.
- Docstrings, which tokei leaves out by default.
