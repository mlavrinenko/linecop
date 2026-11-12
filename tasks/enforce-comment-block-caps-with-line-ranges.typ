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
- `--baseline` applies to block line and byte caps.
- A language with no ast-grep parser and a `comment` cap fails the run as an operational error with exit 2, naming the language.
- End-to-end tests through the binary cover a long block, a long single-line comment caught by bytes, a block under the cap, a block merged across a blank line, override precedence, and JSON.

= Out of scope

- Total comment caps; the previous leaf.
- Custom scopes and docstrings.
- Rewriting the JSON envelope beyond adding scope ranges.
