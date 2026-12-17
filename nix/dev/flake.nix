# The dev shell's own inputs. The root flake's `dev` partition reads them
# through flake-parts, so they live in this lock and never in the root one,
# which every flake that takes linecop as an input copies. Nothing here is
# built from this flake: update an input with
# `nix flake update --flake ./nix/dev <input>`.
{
  inputs = {
    # Typst-native static site generator that builds the docs under www/.
    tola.url = "github:tola-rs/tola-ssg/v0.7.1";
  };

  outputs = _: { };
}
