{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    portable-rust = {
      url = "github:sagikazarmark/portable-rust.nix/v0.3.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
    };
    dioxus = {
      url = "github:sagikazarmark/dioxus.nix/v0.1.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
      inputs.portable-rust.follows = "portable-rust";
    };
  };

  nixConfig = {
    extra-substituters = [ "https://sagikazarmark.cachix.org" ];
    extra-trusted-public-keys = [
      "sagikazarmark.cachix.org-1:1glSvkErhHaIMS4TwsiBJEmRT7Agk4IECVhzdvn8Ltg="
    ];
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      dioxus,
      ...
    }:
    let
      inherit (nixpkgs) lib;
      inherit ((lib.importTOML ./Cargo.toml).workspace.package) version;

      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];

      forEachSystem = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      mkEs3 = pkgs: pkgs.callPackage ./crates/es3-cli { inherit version; };
    in
    {
      overlays.default = final: _prev: {
        es3 = mkEs3 final;
      };

      packages = forEachSystem (
        pkgs:
        let
          toolchain = (rust-overlay.lib.mkRustBin { } pkgs).fromRustupToolchainFile ./rust-toolchain.toml;
          dioxusPlatform = dioxus.lib.platformFromCargoLock {
            inherit pkgs;
            rustToolchain = toolchain.override { extensions = [ ]; };
            lockFile = ./Cargo.lock;
          };
        in
        rec {
          default = es3;
          es3 = mkEs3 pkgs;

          web = pkgs.callPackage ./crates/es3-web {
            inherit (dioxus.lib) projectArgs;
            inherit (dioxusPlatform) buildDioxusBundle;
          };
        }
      );
    };
}
