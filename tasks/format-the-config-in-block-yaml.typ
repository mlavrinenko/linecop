#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Format the config in block YAML",
  kind: "dev",
  difficulty: 1,
  tags: ("config", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ Open the repository's `.linecop.yaml`.
+ Read `restrictions`, `groups` and `rules`.
+ 🔴 Each mapping is a flow mapping (`{...}`) or a flow sequence of them, so a reader tracks braces and commas to find a key.
+ Run `just fmt` and `just check`; neither one reads a YAML file, so the style cannot regress visibly.

= TO-BE

- 🟢 `.linecop.yaml` and the skill fixture use block mappings, one key per line.
- 🟢 `yamllint` rejects a flow mapping in every tracked YAML file, so the style cannot come back.
- 🟢 `just check` runs the lint next to `cargo fmt --check`.
- 🟢 `linecop --quiet` still passes on the repository.

```yaml
restrictions:
  docs:
    file: 200
```

= Changes

- `tasks/format-the-config-in-block-yaml.typ`: this task.
- `.linecop.yaml`: expand `restrictions`, `groups`, `rules` and `scopes` to block style.
- `skills/linecop/evals/fixture/.linecop.yaml`: expand its flow mappings so the lint gate passes.
- `.yamllint.yml`: forbid flow mappings and keep the default rules that fit the repository.
- `Justfile`: add `lint-yaml`, call it from `fmt-check` and `check`.
- `flake.nix`: add `yamllint` to the dev shell.
- `.github/workflows/ci.yml`, `.github/workflows/release.yml`: install `yamllint` before the gate.
- `CONTRIBUTING.md`: name the block-mapping rule under Code Style.

= Out of scope

- The README's YAML examples. The file is at 199 of its 200-line cap, so a block example needs the configuration docs split into their own file first.
- Flow sequences such as `[main]`. The lint forbids `{}` only, so the workflow files stay unchanged.
- A YAML formatter. `yamlfmt`, `prettier` and `dprint` preserve flow style, so they cannot produce the shape this task wants.
- A schema or parser change. The block style is the same YAML data.
