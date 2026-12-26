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

release_targets := "x86_64-unknown-linux-musl aarch64-unknown-linux-musl"

# Assert the release tag names the version cargo would publish
check-version version:
    @pkgid="$(cargo pkgid -p clocr-cli)"; crate="v${pkgid##*#}"; \
    if [ "$crate" != "{{version}}" ]; then \
        echo "tag {{version}} does not match crate version $crate" >&2; exit 1; \
    fi

# Build the static release artifacts and their checksums into dist/
dist version: (check-version version)
    #!/usr/bin/env bash
    set -euo pipefail
    rm -rf dist && mkdir -p dist
    for target in {{release_targets}}; do
        cargo build --release --locked --target "$target" -p clocr-cli
        name="clocr-{{version}}-$target"
        tar -czf "dist/$name.tar.gz" -C "target/$target/release" clocr
        ( cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256" )
    done
    ls -1 dist

# Print the SRI hashes for a published release, if a binary Nix package is pinned later.
release-hashes version:
    @for target in {{release_targets}}; do \
        url="https://github.com/sshine/clocr/releases/download/{{version}}/clocr-{{version}}-$target.tar.gz"; \
        hash="$(nix store prefetch-file --json --hash-type sha256 "$url" | jq -r .hash)"; \
        printf '"%s" = "%s";\n' "${target%%-*}-linux" "$hash"; \
    done

# Everything CI runs
ci: fmt-check lint test doc build
    @echo "All CI checks passed"
