set lazy
set default-list
set ignore-comments

# Run web recipes from the workspace root with `just web <recipe>`.
mod web 'crates/es3-web/justfile'

# Run the workspace CI checks.
ci: check-workflows fmt clippy test doc build audit deny

# Build all workspace targets.
build: web::build-assets
    cargo build --locked --workspace --all-targets

# Run the workspace tests.
test: web::build-assets
    cargo test --locked --workspace --all-targets

# Build documentation and fail on warnings.
[env("RUSTDOCFLAGS", "-D warnings")]
doc: web::build-assets
    cargo doc --locked --workspace --no-deps

# Check formatting.
fmt:
    cargo fmt --all --check

# Lint all workspace targets.
clippy: web::build-assets
    cargo clippy --locked --workspace --all-targets

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check dependency policies.
deny:
    cargo deny check

# Validate GitHub Actions workflows.
check-workflows:
    actionlint .github/workflows/*.yaml

# Test with a temporary devenv process manager, or reuse the running stack.
e2e-lightpanda:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! devenv processes list >/dev/null 2>&1; then
        devenv up -d web:serve lightpanda
        trap 'devenv down' EXIT
    fi
    devenv processes wait --timeout 600
    devenv shell -- just smoke-browser

# Run inside the development shell with the app and Lightpanda running.
smoke-browser:
    test -f e2e/node_modules/@playwright/test/package.json || npm ci --prefix e2e --ignore-scripts --no-audit --no-fund
    node e2e/lightpanda.mjs
