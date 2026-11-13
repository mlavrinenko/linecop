#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add CLI limit overrides",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 3,
  tags: ("cli", "stateless"),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on("apply-config-rules-in-one-resolver.typ")
    + depends-on("migrate-the-suite-to-config-v1.typ"),
)

= AS-IS

+ Run `linecop --limit 300 src/`.
+ The flag is rejected, so changing a cap means editing `.linecop.yaml` or running without a config.
+ 🔴 CI cannot enforce a one-off cap without writing a file into the repo.

= TO-BE

- 🟢 `--limit [LANG=]LINES` appends a rule; bare is global, `LANG=` uses a synthesized language group, so `Plain Text=300` and `C++=300` work.
- 🟢 CLI rules come after config; bare before named regardless of flag order, so named wins. A config `ignore` still stops the file.
- 🟢 `--ignore PATTERN` appends a gitignore-style ignore rule; `--count MODE` overrides `count`.
- 🟢 `--no-config` skips discovery, starts at 500 and suppresses the warning; `--config -` reads stdin with `root` at the working directory.
- 🟢 Two bare values, duplicate languages, a bad number or `--config` with `--no-config` exit 2.

```bash
linecop --limit 300 src/
linecop --limit 500 --limit Rust=300 src/
linecop --no-config --limit 500 src/
linecop --ignore 'vendor/**' --count code src/
linecop --config - src/
```

= Changes

- `tests/it/limits.rs`: the red test first, for parsing, bare-before-named order, a special language name, rule order, ignore, count, no-config, stdin and the exit codes.
- `tests/it/main.rs`: register the new test module.
- `src/main.rs`: parse `--limit`, `--ignore`, `--count`, `--no-config` and `--config -`.
- `src/lib.rs`: add the fields to `RunOptions` and append CLI rules after config rules.
- `src/config.rs`: build rules from CLI values and validate duplicates.
- `src/config/group.rs`: synthesize the language group for a named limit.
- `src/config/resolve.rs`: treat the CLI as more rules, not a second precedence.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: document the flags and their order.

= Alternatives

- Replace config discovery: a flag would drop groups, restrictions and ignores; appending rules keeps the repo's policy.
- Insert CLI before config rules: a one-off cap would never beat a language rule.
- Generate a temporary config: harder to compose and leaves a file to clean up.

= Out of scope

- CLI forms for `comment-block`, `comment-lines`, bytes or custom measures.
- `--ignore` for languages; use a config group.
- Environment variables as a third source of limits.
