# The dev shell. The root flake's `dev` partition loads this module with the
# inputs of nix/dev/flake.nix beside its own, so none of those inputs reach
# the lock of a flake that takes linecop as an input.
{ inputs, ... }:
{
  perSystem =
    { pkgs, system, ... }:
    {
      # For `nix develop`:
      devShells.default = pkgs.mkShell {
        nativeBuildInputs = [
          inputs.tola.packages.${system}.default
        ]
        ++ (with pkgs; [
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
          # `docs::build` indexes the site with pagefind after tola;
          # www/templates/layout.typ loads the bundle at runtime.
          pagefind
          # The prose gate: Vale reads .typ through typst2vast. Neither
          # package is in the pinned nixpkgs, so the shell builds both.
          (pkgs.callPackage ../vale.nix {
            buildGoModule = pkgs.buildGoModule.override { go = pkgs.go_1_26; };
          })
          (pkgs.callPackage ../typst2vast.nix { })
        ]);
      };
    };
}
