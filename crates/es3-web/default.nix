{
  lib,
  projectArgs,
  callPackage,
  buildDioxusBundle,
}:

let
  assets = callPackage ./assets.nix { };
in
buildDioxusBundle (projectArgs {
  root = ./.;
  workspace = ../..;
  src = import ../../nix/source.nix {
    inherit lib;
    files = [ ./Dioxus.toml ./index.html ./src ];
  };
  cargoRoot = ".";
  buildAndTestSubdir = "crates/es3-web";
  fullstack = false;
  # asset! rejects symlinks that resolve outside the crate.
  preBuild = ''
    cp -R ${assets} crates/es3-web/assets
  '';
})
