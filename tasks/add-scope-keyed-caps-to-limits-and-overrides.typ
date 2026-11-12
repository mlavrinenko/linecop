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
- A cap is a scalar line count or `{ lines, bytes }`. `file` keeps the old `limit` and `max_bytes` aliases.
- `overrides` accepts the same scope keys. The first matching override wins, and a scope it leaves unset falls back to the language cap. Existing `limit` and `max_bytes` remain aliases for `file.lines` and `file.bytes`; `exclude` stays file-wide.
- `scopes` adds the built-in `comment` scope (`select: comment`, `per: block`, `gap`, `message`) and `comments` scope (`select: comment`, `per: file`, `message`), plus the shape a future custom scope will fill.
- Validation rejects an unknown scope, a `gap` on a per-file scope, a byte cap on `comments` in v1, and an override that sets no cap and no `exclude`.
- `linecop schema` and `linecop-schema.json` carry the new shape, and tests cover scalar and map forms, aliases, precedence, and rejected combinations.

= Out of scope

- Enforcing `comment` or `comments` in the checker; the next leaves.
- Custom scope definitions beyond the built-ins.
- Changing `count_mode`.
