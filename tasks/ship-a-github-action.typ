#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Ship a GitHub Action",
  kind: "feat",
  status: proposed(2026, 11, 13),
  difficulty: 4,
  tags: ("ci", "stateless", "no-test"),
  links: depends-on("add-a-top-flag-to-show-the-n-closest-files.typ")
    + depends-on("publish-to-crates-io-through-trusted-publishing.typ"),
)

= AS-IS

+ A workflow that wants linecop downloads a release asset, picks the target triple, and runs `chmod` before the first check.
+ Nothing maps a finding to a pull-request annotation.
+ 🔴 There is no `action.yml`, so every consumer repeats the install and loses the report.

= TO-BE

- 🟢 `action.yml` is a composite action that installs the release asset for the runner.
- 🟢 The binary version comes from `github.action_ref`; an optional `version` input covers `@main` and SHA pins.
- 🟢 Inputs are `paths`, `args`, `version` and `working-directory`; the output is the violation count.
- 🟢 The action runs `--format json`, emits `::error` for over rows and `::warning` for near rows, and writes a step summary.
- 🟢 Release assets carry `sha256` files, and the action verifies the downloaded binary.
- 🟢 Linux and macOS are supported; Windows fails with a clear hint.

```yaml
uses: mlavrinenko/linecop@v0.9.0
with:
  paths: src/
  args: --top 10
```

= Changes

- `action.yml`: the composite action, inputs, outputs and annotation step.
- `scripts/install-linecop.sh`: resolve the tag and platform, verify the checksum and install the binary.
- `.github/workflows/release.yml`: write a `sha256` file for each release asset.
- `.github/workflows/action-smoke.yml`: run the local action on a fixture.
- `README.md`, `CHANGELOG.md`, `skills/linecop/SKILL.md`: usage and input reference.

= Alternatives

- A Docker action: slower on every run and unavailable on macOS runners.
- `cargo install linecop`: needs a toolchain and rebuilds the crate, which the release assets exist to avoid.
- A floating `@v1` tag: it needs maintenance and makes the binary version ambiguous; a full release tag is reproducible.
- A JavaScript action: adds a runtime and `node_modules`; a composite action needs neither.

= Out of scope

- Windows assets and Windows runners.
- Marketplace branding.
- SARIF output; the action consumes the JSON report.
