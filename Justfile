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

# Target-only render profiling path. Telemetry is dormant in normal `just dev` and becomes active
# only when INKVAULT_RENDER_TELEMETRY is truthy. The reporter prints one aggregate to stderr every
# 3-5 seconds (4 seconds by default), including process CPU/RSS, render-stage timings, cache misses,
# materialized rows and InkVault-owned paint submissions.
debug-dev *args:
    INKVAULT_RENDER_TELEMETRY=1 INKVAULT_RENDER_TELEMETRY_INTERVAL_MS="${INKVAULT_RENDER_TELEMETRY_INTERVAL_MS:-4000}" cargo run -p inkvault-app --locked -- --diagnostics {{args}}

# Release-shaped diagnostics for meaningful CPU/FPS comparisons with packaged editors.
# `debug-dev` keeps debug assertions while using modest workspace/dependency optimization.
perf-dev *args:
    INKVAULT_RENDER_TELEMETRY=1 INKVAULT_RENDER_TELEMETRY_INTERVAL_MS="${INKVAULT_RENDER_TELEMETRY_INTERVAL_MS:-4000}" cargo run -p inkvault-app --profile profiling --locked -- --diagnostics {{args}}

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

audit-source:
    bash ./scripts/source-audit.sh

clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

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

# Remove the build artifacts of this workspace's own crates while keeping the dependency artifacts
# (gpui, wasmtime, objc2, tree-sitter, …). Rebuilding the dependencies costs far more than rebuilding
# the five members, so this is the everyday reset when only our own crates need to compile from
# scratch. It frees roughly 7 GiB of the 17 GiB target tree; cargo prints the exact summary. Use
# `clean-full` when the dependency artifacts have to go as well.
clean:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo clean --workspace --locked || {
        printf 'cargo clean failed. If the host refused to unlink a stale\n' >&2
        printf 'target/**/build-script-build (Operation not permitted), delete those first:\n' >&2
        printf '  find target -name build-script-build -type f -delete\n' >&2
        exit 1
    }

# Remove every cargo artifact this repository generated: the whole `target/` tree including all
# dependency artifacts, plus the standalone plugin and SDK build trees, which are separate cargo
# projects outside the workspace and therefore have their own `target`. A `target` directory that
# survives `cargo clean` is deleted afterwards, because a stale `build-script-build` the host refuses
# to unlink is a known cause of cargo clean not finishing the job. The packaged output in `dist/` is
# removed too: it sits outside `target/`, so `cargo clean` never touches it.
clean-full:
    #!/usr/bin/env bash
    set -euo pipefail
    test -f Cargo.toml || { printf 'clean-full must run from the repository root\n' >&2; exit 1; }
    cargo clean --locked
    for tree in target plugins/markdown-cleanup/target plugins/read-aloud/target sdk/rust/inkvault-plugin-sdk/target dist; do
        if [ -e "$tree" ]; then
            rm -rf "$tree"
            printf 'removed leftover %s\n' "$tree"
        fi
    done

bench-core:
    cargo run -p inkvault-core --release --locked --example bench_editor -- fixtures/benchmark-vault

bench-search:
    cargo run -p inkvault-search-index --release --locked --example bench_search -- fixtures/benchmark-vault

fixture:
    cargo run -p inkvault-core --release --locked --example generate_benchmark -- fixtures/benchmark-vault

# Build the macOS application bundle and the distribution disk image. Everything lands in
# dist/ at the repository root: {InkVault.app, InkVault-<version>-macos-<arch>.dmg,
# InkVault-macos-<arch>.zip}, their SHA-256 sidecars, the third-party notices and INSTALL.txt.
# That directory is the hand-off folder, so no artifact is written or copied a second time.
#
# The bundle is ad-hoc signed by default. Set INKVAULT_SIGNING_IDENTITY (or
# APPLE_SIGNING_IDENTITY) for a Developer ID signed build, and add notarization
# credentials (APPLE_KEYCHAIN_PROFILE, or APPLE_ID + APPLE_PASSWORD + APPLE_TEAM_ID) to
# have the DMG notarized and stapled as well. The signing identity cannot live in
# packager.json: cargo-packager 0.11.x never reads it from the environment, so
# scripts/packager_config.py folds it into the configuration that is passed to the packager.
package-macos *args:
    bash ./scripts/package_macos.sh {{args}}

# Rebuild the disk image from a freshly built, signed bundle. The bundle stays in dist/ as
# well, because the image is written from it with `hdiutil` rather than by cargo-packager --
# see docs/release/cross-platform-packaging.md for why.
dmg-macos *args:
    bash ./scripts/package_macos.sh --formats dmg {{args}}

# Build only the application bundle, without a disk image.
app-macos *args:
    bash ./scripts/package_macos.sh --formats app {{args}}

# Verify the artifacts already present in dist/.
verify-macos *args:
    bash ./scripts/package_macos.sh --verify-only {{args}}

package-linux:
    test "$(uname -s)" = "Linux" || { echo "package-linux must run on Linux" >&2; exit 1; }
    cargo build -p inkvault-app --release --locked
    bash ./scripts/run-python.sh ./scripts/package_portable.py --platform linux --binary target/release/inkvault

package-windows:
    cargo build -p inkvault-app --release --locked
    test -f target/release/inkvault.exe || { echo "package-windows requires a Windows host/target producing inkvault.exe" >&2; exit 1; }
    bash ./scripts/run-python.sh ./scripts/package_portable.py --platform windows --binary target/release/inkvault.exe

package-current:
    case "$(uname -s)" in Darwin) just package-macos ;; Linux) just package-linux ;; MINGW*|MSYS*|CYGWIN*) just package-windows ;; *) echo "Unsupported host: $(uname -s)" >&2; exit 1 ;; esac

release-check:
    just check
    just build-release
    just licenses

# Author-facing checks/build for the standalone experimental Rust plugin SDK and example.
plugin-sdk-test:
    cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml

plugin-sample-test:
    just --justfile plugins/markdown-cleanup/Justfile test

plugin-sample-preflight:
    just --justfile plugins/markdown-cleanup/Justfile preflight

plugin-sample-setup:
    just --justfile plugins/markdown-cleanup/Justfile setup

plugin-sample-build:
    just --justfile plugins/markdown-cleanup/Justfile build
