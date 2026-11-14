#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Gate the release workflow on the docs stack",
  kind: "dev",
  difficulty: 3,
  tags: ("ci", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ A `v*` tag runs `release.yml`'s Check job.
+ 🔴 The job installs only Rust, just and yamllint; `just check` now needs typstyle, tola, typlite and Vale.


= TO-BE

- 🟢 The Check job runs `nix develop --command just check`.
- 🟢 The tag reaches build, publish and release.

```
nix develop --command just check
```


= Changes

- `.github/workflows/release.yml`: install Nix and run the gate in the dev shell.


= Out of scope

- The CI and Pages workflows; they already use the shell.
- Cutting a release; this only unblocks one.

