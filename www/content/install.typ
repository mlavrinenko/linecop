#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": msrv, release-targets, version

#show: page.with(
  title: "Install",
  summary: "Cargo, Nix, release binaries, and the GitHub Action.",
  route: "install",
)

linecop is a Rust binary. Install it with Cargo, run it from a Nix flake, download a release binary, or let the GitHub Action put it on a runner.

== From Cargo

```sh
cargo install linecop
linecop --version
```

The crate needs Rust #msrv or newer. `cargo install` builds from source and places the binary in `~/.cargo/bin`.

== With Nix

Run the current flake without installing it:

```sh
nix run github:mlavrinenko/linecop
```

Add the flake as an input when the repository already manages its tools with Nix:

```nix
linecop.url = "github:mlavrinenko/linecop";
```

The flake builds linecop from source. Pass arguments after `--` to scan a path:

```sh
nix run github:mlavrinenko/linecop -- . --top 10
```

== Release binaries

Each release publishes one bare binary and a checksum for every target. Download the pair from the [releases page](https://github.com/mlavrinenko/linecop/releases), verify the checksum, and put `linecop` on `PATH`.

#let release-rows = (
  release-targets
    .map(target => (
      [#raw(target.at("target"))],
      [#target.at("os")],
      [#raw("linecop-" + target.at("target"))],
    ))
    .flatten()
)

#table(
  columns: (auto, auto, auto),
  table.header([Target], [Build runner], [Release asset]),
  ..release-rows,
)

Linux and macOS are supported on x86_64 and aarch64. The GitHub Action installs the binary for the runner and verifies the checksum before it runs.

== In a workflow

#{
  let workflow = (
    "- uses: actions/checkout@v4\n- uses: mlavrinenko/linecop@v"
      + version
      + "\n  with:\n    paths: src/\n    args: --top 10"
  )
  raw(workflow, block: true, lang: "yaml")
}

The action reads `paths` as a whitespace-separated list, passes `args` through to linecop, and fails the step when the scan exits with code 1. The #link(href("action"))[action page] covers every input and output.

== Check the install

Run the binary in a repository with a `.linecop.yaml`:

```sh
linecop --top 10
```

Run it in a directory without a config:

```sh
linecop --no-config .
```

`--no-config` uses the built-in limit of 500 lines for every file. `linecop init` writes a starter config with that limit and a schema comment.

The #link(href("usage"))[usage page] has the command grammar, the options, and the exit codes. The #link(href("configuration"))[configuration page] has the config shape.
