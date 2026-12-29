{
  lib,
  projectArgs,
  importNpmLock,
  nodejs,
  just,
  buildDioxusBundle,
}:

buildDioxusBundle (projectArgs {
  root = ./.;
  workspace = ../..;
  src = import ../../nix/source.nix {
    inherit lib;
    files = [
      ./src
      ./style.css
      ./justfile
      ./package.json
    ];
  };
  cargoRoot = ".";
  buildAndTestSubdir = "crates/es3-web";
  fullstack = false;
  preBuild =
    let
      modules = importNpmLock.buildNodeModules {
        inherit nodejs;

        npmRoot = ./.;
        derivationArgs.npmFlags = [ "--ignore-scripts" ];
      };
    in
    ''
      (
        cd crates/es3-web
        ln -s ${modules}/node_modules node_modules
        ${lib.getExe just} css
      )
    '';
})
