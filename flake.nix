{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    portable-rust = {
      url = "github:sagikazarmark/portable-rust.nix/v0.2.0";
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

  outputs =
    {
      nixpkgs,
      rust-overlay,
      portable-rust,
      dioxus,
      ...
    }:
    let
      inherit (nixpkgs) lib;
      inherit ((lib.importTOML ./Cargo.toml).workspace.package) version;

      hosts = with portable-rust.lib.targets; {
        inherit aarch64-darwin;
        aarch64-linux = aarch64-linux-glibc;
        x86_64-linux = x86_64-linux-glibc;
      };
    in
    {
      packages = lib.mapAttrs (
        system: host:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          rust = {
            inherit pkgs;
            rustToolchain = (rust-overlay.lib.mkRustBin { } pkgs).stable.latest.minimal;
          };
          portableRustPlatform = portable-rust.lib.makePortableRustPlatform rust;
          dioxusPlatform = dioxus.lib.platformFromCargoLock (rust // { lockFile = ./Cargo.lock; });
        in
        rec {
          default = es3;

          es3 = pkgs.callPackage ./crates/es3-cli {
            inherit version;
            inherit (portableRustPlatform) buildRustPackage;
            target = host;
          };

          web = pkgs.callPackage ./crates/es3-web {
            inherit (dioxus.lib) projectArgs;
            inherit (dioxusPlatform) buildDioxusBundle;
          };
        }
      ) hosts;
    };
}
