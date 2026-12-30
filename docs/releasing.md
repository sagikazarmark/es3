# Building and releasing es3

## Reproducible builds

Run these commands from the repository root with Nix flakes enabled. Each
`nix build` updates the `result` symlink.

```bash
# CLI for the current system (also the default output).
nix build .#es3
./result/bin/es3 --version

# Static web app, including CSS. Serve result/public/.
nix build .#web

# Check the Cloudflare deployment using the web build above.
devenv shell -- just web deploy --dry-run

# Build all CLI release archives. devenv prints the output directory.
devenv build outputs.release

# Build a single CLI release archive.
devenv build outputs.release.targets.x86_64-unknown-linux-musl
```

`flake.lock` pins the CLI and web build inputs. The development environment
imports the local flake and uses its Rust and Dioxus inputs.
`dioxus.nix` selects `dx` and `wasm-bindgen` from `Cargo.lock`. The `web`
build uses a separate [asset derivation](../crates/es3-web/assets.nix) with
Tailwind CSS and daisyUI pinned by `crates/es3-web/package-lock.json`.
Tailwind scans `crates/es3-web/src/` for RSX classes. The build copies the
generated files into the crate's `assets/` directory before compilation.

For local development, `devenv up web:serve` installs the locked npm
dependencies, builds the stylesheet, and starts the CSS watcher and Dioxus
server. To build just the stylesheet, run `devenv shell -- just web build-assets`.

## Checks

Run `devenv shell -- just ci` for the workspace checks. The lint policy
forbids unsafe code, enables Clippy's `all` group, and denies broken rustdoc
links. The initial `es3` library audit on native and `wasm32` found 191 missing
documentation warnings per target and 59 additional pedantic warnings in the
library build. Document public types and methods and review return values and
error contracts before enabling `missing_docs` and `clippy::pedantic`.

## Previews and releases

`devenv.nix` packages the flake's CLI for each release target using `portable-rust.nix`.
CI builds the web app and CLI targets in parallel, uploading a `web` artifact
and one `cli-<target>` artifact per target. After CI passes, pushes to `main`
update the `main` Cloudflare preview. Non-bot pull requests from this repository
get a `pr-<number>` preview and a comment with the link.

The [manual release workflow](../.github/workflows/release.yaml) publishes
`es3` and `es3-cli` to crates.io and attaches the four CLI archives to the
GitHub Release. Only stable releases deploy the web app to `es3.skm.tools`.
