{
  lib,
  runCommand,
  importNpmLock,
  nodejs,
  just,
}:

let
  modules = importNpmLock.buildNodeModules {
    inherit nodejs;
    npmRoot = ./.;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./src # Tailwind scans the RSX classes.
      ./index.html
      ./style.css
      ./justfile
      ./package.json
    ];
  };
in
runCommand "es3-web-assets" { } ''
  cp -R ${src}/. .
  ln -s ${modules}/node_modules node_modules
  ${lib.getExe just} css
  mv assets "$out"
''
