{
  config,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  cwd = "${config.git.root}/crates/es3-web";
  port = toString config.processes."web:serve".ports.http.value;

  inherit (inputs.es3.packages.${pkgs.stdenv.hostPlatform.system}) es3;
  portableRustPlatform = inputs.portable-rust.lib.makePortableRustPlatform {
    inherit pkgs;
    rustToolchain = config.languages.rust.toolchainPackage.override { extensions = [ ]; };
  };
  releaseTargets = with inputs.portable-rust.lib.targets; [
    aarch64-darwin
    aarch64-linux-glibc
    x86_64-linux-glibc
    x86_64-linux-musl
  ];
in
{
  imports = [
    inputs.dioxus.devenvModules.default
    (inputs.extras + "/modules/integrations/browsers.nix")
  ];

  env.PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${port}";
  env.WEBKIT_EGL_VENDOR = if pkgs.stdenv.isLinux then
    "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json" else "";

  enterTest = "just smoke-browser";

  browsers.lightpanda = {
    enable = true;
    serve.enable = true;
    serve.protocols = [ "cdp" ];
  };

  browsers.playwright = {
    enable = true;
    packageLock = ./e2e/package-lock.json;
    browsers = [
      "chromium"
      "chromium-headless-shell"
      "firefox"
      "webkit"
      "ffmpeg"
    ];
  };

  cachix.pull = [ "sagikazarmark-ci" ];

  packages = with pkgs; [
    just
    actionlint
    caddy
    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
    lld.enable = true;
  };

  languages.javascript = {
    enable = true;
    npm.enable = true;
  };

  dioxus = {
    enable = true;
    web.enable = true;
    lockFile = ./Cargo.lock;
  };

  tasks."web:assets" = {
    inherit cwd;
    description = "Install web dependencies and build the stylesheet";
    exec = "just build-assets";
  };

  processes."web:assets" = {
    inherit cwd;
    after = [ "web:assets" ];
    exec = "just watch-assets";
  };

  processes."web:serve" = {
    inherit cwd;
    after = [ "devenv:processes:web:assets@started" ];
    ports.http.allocate = 8080;
    exec = "just serve --port ${port}";
    # dx returns HTTP 200 with a placeholder while compiling the client.
    ready = {
      exec = "${pkgs.curl}/bin/curl -fsS -H 'Accept: text/html' http://127.0.0.1:${port}/ | grep -Fq 'es3-web.js'";
      period = 1;
    };
  };

  outputs.release = inputs.extras.lib.mkReleaseArtifacts pkgs {
    checksums = "individual";
    inherit (es3) version;
    name = es3.pname;
    binaries = lib.genAttrs' releaseTargets (target: {
      name = target.rustTarget;
      value = es3.override {
        rustPlatform = portableRustPlatform;
        inherit target;
      };
    });
    archive.extraFiles = {
      LICENSE-APACHE = ./LICENSE-APACHE;
      LICENSE-MIT = ./LICENSE-MIT;
      "README.md" = ./README.md;
    };
  };
}
