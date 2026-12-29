set lazy
set default-list
set ignore-comments

# Run web recipes from the workspace root with `just web <recipe>`.
mod web 'crates/es3-web/justfile'

# Run the workspace CI checks.
ci: fmt clippy test doc build audit deny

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
