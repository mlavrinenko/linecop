#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Extract comment blocks with ast-grep",
  kind: "feat",
  status: done(2026, 11, 13),
  difficulty: 6,
  links: parent("cap-comment-blocks-and-total-comments.typ")
    + depends-on("add-scope-keyed-caps-to-limits-and-overrides.typ"),
)

= Summary

Per-block comment caps need comment node ranges, not the aggregate tokei count. Add `ast-grep-core` and `ast-grep-language`, parse the file's tree-sitter tree, and return comment blocks with line and byte ranges.

= Scope

- Add `ast-grep-core = "0.51"` and `ast-grep-language = "0.51"` with its default `builtin-parser` feature, bump `rust-version` to 1.90, and update the lockfile. The default feature pulls all 29 built-in parsers.
- A new module maps a tokei language to `SupportLang`, parses once, and collects the outermost comment nodes. A comment node is a node whose kind contains `comment`, following ast-grep's own predicate in `crates/config/src/combined.rs`; skip a node nested under another comment node and deduplicate overlapping ranges. Add a Rust doc-comment test that returns one block, not the marker children.
- Build the mapping from the public `SupportLang::from_str` for each tokei name, then add explicit entries for display names that do not round-trip (`C#` -> `CSharp`, `C Header` -> `C`, `C++ Header` -> `Cpp`) and for `Shell`, `Zsh`, and `Korn shell`, which share the Bash grammar. A unit test covers every table entry. Exclude a grammar with no comment node kind, such as JSON or Markdown, from the comment-cap table even when `SupportLang` parses it. A `comment` cap for it in `limits` is a config error naming the language and the scope; an override cap is rejected by the block leaf's effective-cap check, never a silent pass.
- Read with `fs::read_to_string` and parse with `StrDoc::try_new`, not `SupportLang::ast_grep`, which `expect`s a parse and aborts under `panic = "abort"`. A leading UTF-8 BOM is stripped before parsing. Invalid UTF-8 or a parser error is an operational error naming the file.
- A line inside a comment node counts as a comment line, including a blank line inside a block comment. A trailing comment after code does not join a block, and code after a block comment does not either. A block comment that starts after code and continues onto later lines contributes its later full-line continuation lines; the first, code-sharing line does not. Test `int x; /* note` followed by `more */`. This matches tokei's `comments` count.
- Two comment nodes merge when every line between them is blank and the number of those blank lines is at most `gap`. Consecutive lines have zero blank lines. `gap: any` is the default and has no upper bound; `gap: 0` splits at the first blank line; `gap: N` allows up to `N`.
- A block carries `start` and `end` as 1-based inclusive line numbers, `lines` as the count of comment lines inside its nodes (including blank lines inside block comments, excluding blank lines between nodes), and `bytes` as the comment text on those counted lines, delimiters included, with code-sharing portions, indentation outside comments, line terminators, and gap whitespace excluded.
- Unit tests cover line comments, block comments, nested and doc comments, trailing comments, strings holding comment markers, a blank line inside a block comment, a blank gap between nodes, and each `gap` value.

= Out of scope

- Checker integration and reporting; the next leaf.
- Python docstrings, Markdown HTML comments, and embedded languages.
- Custom scope selectors.
