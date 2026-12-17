{
  # Only what `packages.default` builds from. The dev shell's inputs sit in
  # nix/dev/flake.nix, so a flake that takes linecop as an input locks these
  # and nothing else.
  inputs = {
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
      # naersk's own toolchain option, unused here: the build takes nixpkgs'
      # rustc and cargo.
      inputs.fenix.follows = "";
    };
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ flake-parts.flakeModules.partitions ];

      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
        "x86_64-linux"
      ];

      # `nix develop` loads the dev partition, and with it nix/dev's inputs;
      # `nix build` and `nix run` never do.
      partitionedAttrs.devShells = "dev";
      partitions.dev = {
        extraInputsFlake = ./nix/dev;
        module = ./nix/dev/shell.nix;
      };

      perSystem =
        { lib, pkgs, ... }:
        let
          naersk' = pkgs.callPackage inputs.naersk { };
          # The Cargo build reads the manifests and the crate sources. Tests,
          # docs, the site, tasks and examples are not build inputs.
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.lock
              ./Cargo.toml
              ./src
            ];
          };
        in
        {
          # For `nix build` & `nix run`:
          packages.default = naersk'.buildPackage {
            inherit src;
          };
        };
    };
}
