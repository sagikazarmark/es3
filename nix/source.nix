{
  lib,
  files,
}:
lib.fileset.toSource {
  root = ../.;
  fileset = lib.fileset.unions (
    [
      ../Cargo.toml
      ../Cargo.lock
      ../crates/es3/Cargo.toml
      ../crates/es3/src
      ../crates/es3-cli/Cargo.toml
      ../crates/es3-web/Cargo.toml
    ]
    ++ files
  );
}
