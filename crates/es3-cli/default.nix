{
  lib,
  rustPlatform,
  stdenv,
  target ? null,
  version,
}:

rustPlatform.buildRustPackage (
  {
    inherit version;
    pname = "es3-cli";
    src = import ../../nix/source.nix {
      inherit lib;
      files = [ ./src ];
    };
    cargoLock.lockFile = ../../Cargo.lock;
    buildAndTestSubdir = "crates/es3-cli";
    env.CARGO_PROFILE_RELEASE_LTO = "thin";
    meta.mainProgram = "es3";
  }
  // lib.optionalAttrs (target != null) {
    inherit target;
    bin = "es3";
    # Cargo fingerprints the vendor path, which varies per build on Darwin.
    cacheDependencies = stdenv.buildPlatform.isLinux;
  }
)
