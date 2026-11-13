#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add CLI limit overrides",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 3,
  tags: ("cli", "stateless"),
)

= AS-IS

+ Run `linecop --limit 300 src/`.
+ The flag is rejected, so changing a cap means editing `.linecop.yaml` or running without a config.
+ 🔴 CI cannot enforce a one-off cap without writing a file into the repo.

= TO-BE

- 🟢 `--limit LANG=LINES` sets one language's file line cap and is repeatable.
- 🟢 A bare `--limit LINES` sets a global file line cap above configured language caps; a named entry beats it.
- 🟢 Precedence is override file cap, named `--limit`, bare `--limit`, config language cap, fallback; comment caps stay config-only.
- 🟢 `--no-config` skips discovery and starts from the 500-line fallback, so `--no-config --limit 500` is a config-free policy.
- 🟢 Language names canonicalize through tokei; two spellings of one language, two bare values, or a bad number exit 2.
- 🟢 Supplying limits suppresses the missing-config warning.

```bash
linecop --limit 300 src/
linecop --limit Rust=300 --limit 500 src/
linecop --no-config --limit 500 src/
```

= Changes

- `tests/it/limits.rs`: the red test first, for parsing, precedence, canonical names and the warning.
- `tests/it/main.rs`: register the new test module.
- `src/main.rs`: parse `--limit` and `--no-config`, and reject a malformed value.
- `src/lib.rs`: add the fields to `RunOptions` and apply the limits after config load.
- `src/config.rs`: add the overlay helper and validate the resolved caps.
- `src/checker/caps.rs`: read the effective file cap in the documented order.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document both flags and the precedence.

= Alternatives

- Replace config discovery: a flag would silently drop exclusions and overrides; an overlay keeps the repo's policy.
- Set `default_limit` only: it would not beat configured language caps, so "for all files" would be false.
- Generate a temporary config: harder to compose, and it leaves a file to clean up.

= Out of scope

- CLI overrides for `comment`, `comments`, bytes, `exclude`, `exclude_dirs` or `count_mode`.
- `init` and `schema` flags.
- Environment variables as a third source of limits.
