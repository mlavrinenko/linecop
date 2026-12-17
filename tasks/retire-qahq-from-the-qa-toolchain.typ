#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Retire qahq from the QA toolchain",
  kind: "dev",
  difficulty: 3,
  tags: ("ci", "stateless"),
  x-kind: "dev",
  status: proposed(2026, 12, 17),
)

= AS-IS

A direct consumer of the linecop flake copies its whole root input graph.

+ Add github:mlavrinenko/linecop as a downstream input.
+ 🔴 The lock copies tola from the root flake although only the dev shell uses it.
+ 🔴 The package build copies the whole tree instead of only the Cargo inputs.

= TO-BE

- 🟢 The root flake uses flake-parts with a dev partition, so consumers lock only flake-parts, naersk and nixpkgs.
- 🟢 nix/dev/flake.nix holds tola and the dev shell, away from the root lock.
- 🟢 packages.default builds from a fileset of Cargo.toml, Cargo.lock and src.
- 🟢 .github/workflows/nix-cache.yml publishes to mlavrinenko.cachix.org through the shared workflow at v1.

```
nix flake metadata github:mlavrinenko/linecop
```

= Changes

- `flake.nix`: use flake-parts partitions, move the dev shell out and narrow the package fileset.
- `flake.lock`: lock only the build inputs.
- `nix/dev/flake.nix`, `nix/dev/shell.nix`, `nix/dev/flake.lock`: give the dev shell its tola input and packages.
- `.github/workflows/nix-cache.yml`: call the shared cache workflow at v1.

= Out of scope

- Changing linecop behavior, the action or the release workflow.
- Archiving qahq itself; this only prepares the native flake for direct consumers.
