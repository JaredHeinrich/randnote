[private]
default:
    @just --list

# Run all checks
check: build fmt-check clippy test doc todo
    @echo "Finished Successfully"

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

fmt-check:
    cargo +nightly fmt --check

# Requires nightly: rustup toolchain install nightly --component rustfmt
fmt:
    cargo +nightly fmt

test:
    cargo test --workspace

update-completions:
    cargo run --example update_completions

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

todo:
    rg TODO . -g '!Justfile'; test $? -eq 1

build:
    cargo build --release

# Tag and push a release, e.g. `just release 0.3.0`
release version: check
    test -z "$(git status --porcelain)" || (echo "working tree is dirty" >&2; exit 1)
    test "$(git branch --show-current)" = main || (echo "not on main" >&2; exit 1)
    git fetch origin main && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" || (echo "main is not in sync with origin/main" >&2; exit 1)
    test "$(cargo pkgid | sed 's/.*[#@]//')" = "{{version}}" || (echo "Cargo.toml version does not match {{version}}" >&2; exit 1)
    grep -q "^# {{version}} " CHANGELOG.md || (echo "no CHANGELOG.md entry for {{version}}" >&2; exit 1)
    cargo publish --dry-run --locked --target-dir target/publish
    git tag -a {{version}} -m {{version}}
    git push origin {{version}}
