#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Publish to crates.io through Trusted Publishing",
  kind: "dev",
  status: proposed(2026, 10, 28),
  tags: ("release", "stateless"),
)

= AS-IS

+ The publish job in `.github/workflows/release.yml` reads `CARGO_REGISTRY_TOKEN` from a repo secret.
+ That token was set in June 2026 and expires.
+ 🔴 On 2026-10-28 mindtape's release failed with `403 Forbidden` after its stored token expired, and linecop has the same shape.

= TO-BE

- 🟢 The job gets a short-lived token from `rust-lang/crates-io-auth-action`; no stored token remains.
- 🟢 The job keeps `environment: crates-io` and adds `id-token: write`.
- 🟢 The owner registers `linecop` in Trusted Publishing before the workflow lands, then deletes the secret after the first green publish.
- 🟢 A release after the entry exists publishes green.

```yaml
environment: crates-io
permissions:
  contents: read
  id-token: write
```

= Changes

- `.github/workflows/release.yml`: replace the token step with the auth action, keep the environment and add `id-token: write`.
- `CONTRIBUTING.md`: the owner's Trusted Publishing setup and secret cleanup.
- `CHANGELOG.md`: note the release change.

= Out of scope

- Other crates; linecop is the only one this repo publishes.
- Changing the release trigger or versioning.
- Manual token rotation for other repositories.
