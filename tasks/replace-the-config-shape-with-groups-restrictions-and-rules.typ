#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Replace the config shape with groups, restrictions and rules",
  kind: "feat",
  difficulty: 6,
  tags: ("config", "stateless"),
  status: proposed(2026, 11, 13),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ"),
)

= AS-IS

+ Read `.linecop.yaml`: `limits` maps a language to caps, `overrides` maps a path to caps, and `scopes` tunes comment measurements.
+ The three sections overlap, `limit`/`max_bytes`/`exclude` are aliases, and `limits:` is required even when unused.
+ 🔴 A file's policy cannot be read from one place, and an unlisted language silently escapes the default.


= TO-BE

- 🟢 `version: 1` is required; top-level keys are `count`, `default`, `restrictions`, `groups`, `rules`, `scopes`, `root`, `hidden`.
- 🟢 `count` is `total` (default), `code` or `code-comments`; `hidden` defaults false, `--hidden` overrides.
- 🟢 A cap is `lines` or `{lines, bytes, message}`; `false` disables. `default` replaces the built-in base; omitted keeps `{file: 500}`, `false` starts empty.
- 🟢 `comment-block` and `comment-lines` replace `comment` and `comments`; custom scopes select one, never `per`.
- 🟢 `exclude_dirs` and `include_hidden` are gone; `.gitignore` and ignore rules are the only exclusions.
- 🟢 Old keys and aliases are rejected.

```yaml
version: 1
default:
  file: { lines: 500, bytes: 20000, message: "split this file" }
  comment-block: 4
  comment-lines: 40
restrictions:
  hardcore:
    file: 100
    comment-block: { lines: 2, bytes: 200 }
scopes:
  todo:
    select: comment-block
    contains: TODO
    gap: 0
    message: "too many TODO lines"
```


= Changes

- `tests/it/config_rules.rs`: the red test first, for the new keys, cap shape, `false`, default replacement, `count`, `hidden` and old-key rejection.
- `tests/it/main.rs`: register the new test module.
- `src/config.rs`: the new top-level model and validation; remove the old shape.
- `src/config/cap.rs`: the scalar/map/`false` cap with an optional message.
- `src/config/scope.rs`: built-in measure names and custom `select: comment-block|comment-lines`.
- `src/config/group.rs`, `src/config/restriction.rs`, `src/config/rule.rs`: the new section types.
- `src/counter.rs`, `src/lib.rs`: read `count` and `hidden`; drop `exclude_dirs`.
- `src/config/tests.rs`, `src/config/tests/rejections.rs`: update the unit tests.


= Alternatives

- Keep `limits` and `overrides` and only remove aliases: two selectors remain and there is still no ordered chain.
- One ordered `rules` list only: the compact language map disappears and every policy repeats its selector.
- Keep `comment` and `comments`: the singular/plural trap survives the break.


= Out of scope

- Applying rules to files; the resolver task owns that.
- evalexpr selectors; the next task owns the expressions.
- Checker, report, CLI, schema and docs; their own tasks.

