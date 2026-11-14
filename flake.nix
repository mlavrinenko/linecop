{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    # Typst-native static site generator that builds the docs under www/.
    tola.url = "github:tola-rs/tola-ssg/v0.7.1";
  };

  outputs =
    {
      flake-utils,
      naersk,
      nixpkgs,
      tola,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = (import nixpkgs) {
          inherit system;
        };

        naersk' = pkgs.callPackage naersk { };
      in
      {
        # For `nix build` & `nix run`:
        packages.default = naersk'.buildPackage {
          src = ./.;
        };

        # For `nix develop`:
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            rustc
            cargo
            cargo-tarpaulin
            clippy
            rustfmt
            just
            worktrunk
            nixd
            rust-analyzer
            tokei
            jq
            yq
            yamllint
            # typst builds the site through tola and renders the Markdown
            # copies through tinymist's bundled typlite; typstyle formats
            # the Typst sources.
            typst
            typstyle
            tinymist
            tola.packages.${system}.default
            # `docs::build` indexes the site with pagefind after tola;
            # www/templates/layout.typ loads the bundle at runtime.
            pagefind
            # The prose gate: Vale reads .typ through typst2vast. Neither
            # package is in the pinned nixpkgs, so the shell builds both.
            (pkgs.callPackage ./nix/vale.nix {
              buildGoModule = pkgs.buildGoModule.override { go = pkgs.go_1_26; };
            })
            (pkgs.callPackage ./nix/typst2vast.nix { })
          ];
        };
      }
    );
}
