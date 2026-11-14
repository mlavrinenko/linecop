#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Compact the landing config panels",
  kind: "docs",
  difficulty: 2,
  tags: ("stateless", "docs"),
  status: done(2026, 11, 15),
)

= AS-IS

+ Open the landing at `www/content/index.typ`.
+ 🔴 The config panel names `.linecop.yaml` in its bar while the report panel runs a command.
+ 🔴 The sheet shows a long block YAML with a comment and a version key.

= TO-BE

- 🟢 Both panels start with a linked `[examples/landing] $` and their command.
- 🟢 The config panel runs `cat .linecop.yaml` with the file linked.
- 🟢 The sheet shows the compact config without the comment or `version`.

```
[examples/landing] $ cat .linecop.yaml
count: total
default:
  file: { lines: 20, bytes: 3000 }
```

= Source of truth

- `examples/landing/.linecop.yaml`: the config the sheet reads.
- `src/config.rs`: the version default.
- `www/assets/styles/site.css`: the two bar layouts.

= Changes

- `examples/landing/.linecop.yaml`: compact the sheet.
- `src/config.rs`: default an omitted `version` to 1.
- `www/content/index.typ`, `www/assets/styles/site.css`: the two headers and marks.
- `tests/it/config_rules.rs`, `src/config/tests.rs`: the version default test.

= Out of scope

- The report capture and its notes. They stay as checked.
- Config syntax beyond the landing file.
