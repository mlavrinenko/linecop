#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Extract comment blocks with ast-grep",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 6,
  links: parent("cap-comment-blocks-and-total-comments.typ")
    + depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ"),
)

= Summary

Per-block comment caps need comment node ranges, not the aggregate tokei count. Add `ast-grep-core` and `ast-grep-language`, parse the file's tree-sitter tree, and return comment blocks with line and byte ranges.

= Scope

- Add `ast-grep-core` and `ast-grep-language`, bump `rust-version` to 1.90, and update the lockfile.
- A new module maps a tokei language to `SupportLang`, parses once, and collects the outermost comment nodes, skipping nested comment children and deduplicating overlapping ranges.
- A full-line comment line is a line whose non-whitespace text lies inside a comment node. A trailing comment after code does not join a block, and code after a block comment does not either.
- Merge adjacent comment nodes when the source between them is whitespace only. `gap: any` is the default and ignores any number of blank lines; `gap: 0` splits at the first blank line; `gap: N` allows up to `N`.
- A block carries `start`, `end`, `lines`, and comment-text `bytes`. The byte count includes delimiters and excludes whitespace gaps.
- An unsupported language returns an error naming the language and the scope, never a silent skip.
- Unit tests cover line comments, block comments, nested comments, trailing comments, strings holding comment markers, blank gaps, and each `gap` value.

= Out of scope

- Checker integration and reporting; the next leaf.
- Python docstrings, Markdown HTML comments, and embedded languages.
- Custom scope selectors.
