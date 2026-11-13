#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add a check_content entry point",
  kind: "feat",
  difficulty: 5,
  tags: ("api", "stateless"),
  status: proposed(2026, 11, 13),
  links: depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("carry-config-v1-policy-through-checker-and-report.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ"),
)

= AS-IS

+ `run` calls `counter::count` on a path, then `checker::check` on the resulting file stats.
+ `counter::count` walks the filesystem and `comment::extract` reads each file.
+ 🔴 An editor or action with an unsaved buffer must write a temporary file before it can check the bytes.

= TO-BE

- 🟢 `check_content(path, source, config, language, baseline) -> Result<CheckReport>` checks bytes without the filesystem.
- 🟢 It applies groups, rules, restrictions, count mode and every measure exactly as `run` does; path selectors match lexically, so a virtual path needs no file on disk.
- 🟢 An extensionless path detects the language from the source shebang; `language: Option<&str>` covers a buffer with no usable path.
- 🟢 Non-UTF-8 input errors only when a comment cap needs text; line and byte caps still work.
- 🟢 `comment::extract_from_source` is shared by the file and content paths.
- 🟢 A parity test sends one fixture through `run` and `check_content`.

```rust
let report = linecop::check_content(
    std::path::Path::new("src/lib.rs"),
    source.as_bytes(),
    &config,
    None,
    100,
)?;
```

= Changes

- `tests/it/library.rs`: the red test first, for parity, a non-existent virtual path, a shebang-only buffer and an explicit language.
- `tests/it/main.rs`: register the new test module.
- `src/lib.rs`: export `check_content`.
- `src/checker.rs`: separate measurement from file reading and accept stats built from bytes.
- `src/counter.rs`: in-memory stats through tokei's `parse_from_slice`.
- `src/comment.rs`: expose `extract_from_source`.
- `src/config.rs`: the shebang and language helper.
- `src/config/group.rs`: lexical path matching for a virtual path.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the entry point.

= Alternatives

- Require callers to build `FileStats` and call `checker::check`: it leaks internals and duplicates the counting.
- A temp-file API: it defeats the no-filesystem goal and fails for unsaved buffers.
- A `&str`-only signature: it excludes files tokei can decode.

= Out of scope

- Async, streaming or incremental checking.
- A new config key for the language override.
- Changing `run`'s file path.
