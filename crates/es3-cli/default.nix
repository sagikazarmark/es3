{
  lib,
  buildRustPackage,
  target,
  version,
}:

buildRustPackage {
  inherit version target;

  pname = "es3-cli";
  bin = "es3";
  src = import ../../nix/source.nix {
    inherit lib;
    files = [ ./src ];
  };
  cargoLock.lockFile = ../../Cargo.lock;
  env.CARGO_PROFILE_RELEASE_LTO = "thin";
  meta.mainProgram = "es3";
}
