set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

default:
    @just --list

bootstrap:
    rustup show
    cargo generate-lockfile
    cargo fetch --locked
    cargo install --locked cargo-deny --version 0.20.2
    cargo install --locked cargo-about --version 0.9.2
    cargo install --locked cargo-packager --version 0.11.8

dev *args:
    cargo run -p inkvault-app --locked -- {{args}}

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

audit-source:
    bash ./scripts/source-audit.sh

clippy:
    cargo clippy --workspace --all-targets --locked -- -D warnings

test:
    cargo test --workspace --locked

test-core:
    cargo test -p inkvault-core --locked

test-search:
    cargo test -p inkvault-search-index --locked

deny:
    cargo deny check

licenses:
    cargo about generate about.hbs > THIRD_PARTY_NOTICES.html

check:
    just audit-source
    just fmt-check
    just clippy
    just test
    just deny

build-release:
    cargo build --workspace --release --locked

bench-core:
    cargo run -p inkvault-core --release --locked --example bench_editor -- fixtures/benchmark-vault

bench-search:
    cargo run -p inkvault-search-index --release --locked --example bench_search -- fixtures/benchmark-vault

fixture:
    cargo run -p inkvault-core --release --locked --example generate_benchmark -- fixtures/benchmark-vault

package-macos:
    MACOSX_DEPLOYMENT_TARGET=15.0 cargo packager --release

release-check:
    just check
    just build-release
    just licenses

# Author-facing checks/build for the standalone experimental Rust plugin SDK and example.
plugin-sdk-test:
    cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml

plugin-sample-test:
    just --justfile plugins/markdown-cleanup/Justfile test

plugin-sample-build:
    just --justfile plugins/markdown-cleanup/Justfile build
