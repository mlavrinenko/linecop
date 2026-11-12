#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Cap comment blocks and total comments",
  kind: "milestone",
  status: proposed(2026, 11, 12),
  difficulty: 6,
)

= Summary

Add scope-keyed caps so a file can be capped as a whole and by content. `file` measures the whole file, `comment` measures one comment block, and `comments` measures all comment lines in a file. `comment` parses the file with ast-grep's tree-sitter grammars, while `comments` reuses tokei's existing `FileStats.comments`.

Global per-language defaults live in `limits`, path exceptions in `overrides`, and `scopes` carries the built-in comment selectors, `gap`, and `message`.

This task coordinates and does no work of its own. It stays open while its children land.

= Scope

Children:

- `add-scope-keyed-caps-to-limits-and-overrides` — the config model, schema, aliases, and validation.
- `enforce-total-comment-caps-from-tokei` — the `comments` scope, reports, and baseline.
- `extract-comment-blocks-with-ast-grep` — the parser dependency, language mapping, block ranges, and gap merging.
- `enforce-comment-block-caps-with-line-ranges` — wiring blocks into the checker and reporting their ranges.
- `document-scoped-limits-and-comment-caps` — README, schema, changelog, and skill.

The follow-up `let-config-define-custom-scopes` is outside this milestone; it extends the same config shape after the built-ins land.

= Out of scope

- Custom scopes beyond `comment` and `comments`.
- Python docstrings, Markdown HTML comments, and embedded languages.
- Per-function or other AST regions.
