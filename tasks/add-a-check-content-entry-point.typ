#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add a check_content entry point",
  kind: "feat",
  difficulty: 5,
  tags: ("api", "stateless"),
  status: proposed(2026, 11, 13),
  links: depends-on("add-a-top-flag-to-show-the-n-closest-files.typ"),
)

= AS-IS

+ `run` calls `counter::count` on a path, then `checker::check` on the resulting file stats.
+ `counter::count` walks the filesystem and `comment::extract` reads each file.
+ 🔴 An editor or action with an unsaved buffer must write a temporary file before it can check the bytes.

= TO-BE

- 🟢 `check_content(path, source, config, baseline) -> Result<Vec<Violation>>` checks bytes without the filesystem.
- 🟢 It applies overrides by path, count mode, file caps, comment caps and messages exactly as `run` does.
- 🟢 An extensionless path detects the language from the source shebang; an explicit language argument covers a buffer with no usable path.
- 🟢 Non-UTF-8 input errors only when a comment cap needs text; line and byte caps still work.
- 🟢 `comment::extract_from_source` is shared by the file and content paths.
- 🟢 A parity test sends one fixture through `run` and `check_content`.

```rust
let violations = linecop::check_content(
    std::path::Path::new("src/lib.rs"),
    source.as_bytes(),
    &config,
    100,
)?;
```

= Changes

- `tests/it/library.rs`: the red test first, for parity and the no-filesystem path.
- `tests/it/main.rs`: register the new test module.
- `src/lib.rs`: export `check_content`.
- `src/checker.rs`: separate measurement from file reading and accept stats built from bytes.
- `src/counter.rs`: in-memory stats through tokei's `parse_from_slice`.
- `src/comment.rs`: expose `extract_from_source`.
- `src/config.rs`: the shebang and language helper.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the entry point.

= Alternatives

- Require callers to build `FileStats` and call `checker::check`: it leaks internals and duplicates the counting.
- A temp-file API: it defeats the no-filesystem goal and fails for unsaved buffers.
- A `&str`-only signature: it excludes files tokei can decode.

= Out of scope

- Async, streaming or incremental checking.
- A new config key for the language override.
- Changing `run`'s file path.
