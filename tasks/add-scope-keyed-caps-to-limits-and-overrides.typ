#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add scope-keyed caps to limits and overrides",
  kind: "feat",
  status: proposed(2026, 11, 12),
  difficulty: 5,
  links: parent("cap-comment-blocks-and-total-comments.typ"),
)

= Summary

`limits` currently maps one language to one `u64`, and an override sets `limit` or `max_bytes`. The design adds named scopes so the same maps can cap a whole file, one comment block, or all comments in a file.

= Scope

- `limits` accepts a scalar or a scope map. `Rust: 500` stays shorthand for `file: 500`; `Rust: { file: 500, comment: 3, comments: 30 }` adds scopes.
- A cap is a scalar line count or `{ lines, bytes }`; `{ bytes }` alone is valid for `file` and `comment`.
- In `limits`, the old scalar is the only alias. In `overrides`, `limit` and `max_bytes` remain aliases for `file.lines` and `file.bytes`; `exclude` stays file-wide. Reject only `limit` plus `file.lines` and `max_bytes` plus `file.bytes`; other combinations are legal.
- `limits.<lang>.file.bytes` is the language byte cap. An override's `file` scope replaces only the fields it sets: `file: { lines: 100 }` keeps the language's `file.bytes`, and `file: { bytes: 20000 }` keeps its lines. A missing `file` scope inherits the language `file` cap.
- `default_limit` applies only when the language key is absent. A language listed with only `comment` does not inherit the fallback file limit.
- `overrides` accepts the same scope keys. The first matching override wins, and a scope it leaves unset falls back to the language cap.
- `counter::count` must treat an override with any scope cap as a reason to count its language. Add `Override::has_any_cap` covering `file`, `comment`, and `comments`; test an override that sets only `comments` for a language absent from `limits`.
- The built-in `comment` scope (`select: comment`, `per: block`, `gap`, `message`) and `comments` scope (`select: comment`, `per: file`, `message`) exist with defaults even when `scopes` is omitted. `scopes` only customizes them or defines a future custom scope.
- Validation rejects an unknown scope or `select`, a `gap` on a per-file scope, an empty cap object, a byte cap on `comments` in v1, and an override that sets no cap and no `exclude`. It rejects a `comments` cap on a literate tokei language (`Markdown`, `MDX`, `Plain Text`) when the cap is in `limits`.
- An override is keyed by a path pattern, not a language, so config load cannot apply the language checks to it. The checker repeats them on every effective cap: a `comments` cap on a literate file, and a `comment` cap on a file whose language is not in the comment-cap table, both exit 2 naming the file, language, and scope. The total leaf owns the `comments` check; the block leaf owns the `comment` check.
- `linecop schema` and `linecop-schema.json` carry the new shape, and tests cover scalar and map forms, aliases, precedence, `default_limit`, `file.bytes`, scope-only overrides in the scanner, and every rejected combination.
- `src/config.rs` is near its 500-line cap. Put the new scope types and validation in `src/config/` modules if the change would cross it.

= Out of scope

- Enforcing `comment` or `comments` in the checker; the next leaves.
- The parser-capable language table and the unsupported-language error; the extraction and block leaves own them. Config load rejects literate `comments` because tokei already exposes `is_literate`.
- Custom scope definitions beyond the built-ins.
- Changing `count_mode`.
