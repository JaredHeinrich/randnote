[private]
default:
    @just --list

# Run all checks
check: build fmt-check clippy test doc todo
    @echo "Finished Successfully"

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

fmt-check:
    cargo fmt --check

fmt:
    cargo fmt

test:
    cargo test --workspace

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

todo:
    rg TODO . -g '!Justfile'; test $? -eq 1

build:
    cargo build --release
