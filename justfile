# Default recipe: list available commands
default:
    @just --list

# Format all code (Nix, Rust, Markdown)
fmt:
    treefmt

# Check formatting
fmt-check:
    treefmt --fail-on-change --no-cache

# Clippy over the workspace
lint:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run the test suite
test:
    cargo test --workspace --all-features

# Build the workspace in release mode
build:
    cargo build --release --workspace

# Build API documentation
doc:
    cargo doc --workspace --no-deps

# Build the Nix package
nix-build:
    nix build .#default --no-link --print-out-paths

# Compare clocr totals against the local cloc install for a directory
compare-cloc dir:
    scripts/compare-cloc.sh "{{dir}}"

# Everything CI runs
ci: fmt-check lint test doc
    @echo "All CI checks passed"
