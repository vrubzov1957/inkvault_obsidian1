set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

# GPUI's Windows backend (gpui-pre 0.3.9) compiles its shaders with `fxc.exe` from the Windows SDK
# while building for Windows, and only looks for it in `$GPUI_FXC_PATH`, on `PATH` and at one
# hard-coded SDK version. Exporting
# the resolved path once, here, is what makes *every* recipe that compiles GPUI work on a host the
# dependency does not know: `just test` and `just clippy` compile it too, and a per-recipe prefix on
# the four recipes that happened to be edited is how that gap stayed invisible. The script prints
# nothing off Windows, so the export is harmless on macOS and Linux.
export GPUI_FXC_PATH := `bash ./scripts/windows_fxc.sh`

# One resolver for every recipe (iteration 92, item 5). `just test` compiles GPUI exactly as
# `just package-windows` does, so it needs the same two answers the packaging script needs: the
# exact cargo of the pinned toolchain (not whichever `cargo` PATH resolves first), and its rustc,
# which build scripts probe. Both come from one place, so a host with a second rust installed can
# no longer build the gates with one compiler and the package with another.
cargo := "bash ./scripts/cargo_toolchain.sh --run"
export INKVAULT_RUSTC_BIN := `bash ./scripts/cargo_toolchain.sh --rustc`

# The version is configuration, not source (ADR-0221, ADR-0278). `Cargo.toml`'s
# `[workspace.package] version` and `[workspace.metadata.inkvault] iteration` are the only two
# numbers in the repository, and the patch number is the iteration (`0.1.122` for 122).
# `scripts/project_version.py` is the one thing a recipe asks. `crates/app/build.rs` reads the same
# two keys for the binary, so `just version`, the About panel and the `.dmg` in `dist/` are the same
# string by construction rather than by discipline. No recipe below spells a number.
python := "bash ./scripts/run-python.sh"

default:
    @just --list

# The version this tree is: `0.1.122`.
version:
    @{{python}} ./scripts/project_version.py

# Fail when a copy of the version disagrees with the manifest. `packager.json` is the one copy that
# cannot be derived, so it is the one a drift check can catch; the packager is handed the same string
# at package time and never reads the committed file's number.
version-check:
    @{{python}} ./scripts/project_version.py --check

bootstrap:
    rustup show
    {{cargo}} generate-lockfile
    {{cargo}} fetch --locked
    {{cargo}} install --locked cargo-deny --version 0.20.2
    {{cargo}} install --locked cargo-about --version 0.9.2
    {{cargo}} install --locked cargo-packager --version 0.11.8

# `cargo` and INKVAULT_RUSTC_BIN are resolved once at the top of this file, for every recipe: the
# dev recipes used to be the only four that did it, which is the gap iteration 92 closed.
#
# The banner is not decoration: a dev run and a package run have to be able to prove they are the same
# build, and the number they print comes from the manifest rather than from this file (ADR-0221).
dev *args:
    @printf 'InkVault %s\n' "$({{python}} ./scripts/project_version.py)"
    {{cargo}} run -p inkvault-app --locked -- {{args}}

# Target-only render profiling path. Telemetry is dormant in normal `just dev` and becomes active
# only when INKVAULT_RENDER_TELEMETRY is truthy. The reporter prints one aggregate to stderr every
# 3-5 seconds (4 seconds by default), including process CPU/RSS, render-stage timings, cache misses,
# materialized rows and InkVault-owned paint submissions.
debug-dev *args:
    INKVAULT_RENDER_TELEMETRY=1 INKVAULT_RENDER_TELEMETRY_INTERVAL_MS="${INKVAULT_RENDER_TELEMETRY_INTERVAL_MS:-4000}" \
    {{cargo}} run -p inkvault-app --locked -- --diagnostics {{args}}

# Release-shaped diagnostics for meaningful CPU/FPS comparisons with packaged editors.
# `debug-dev` keeps debug assertions while using modest workspace/dependency optimization.
perf-dev *args:
    INKVAULT_RENDER_TELEMETRY=1 INKVAULT_RENDER_TELEMETRY_INTERVAL_MS="${INKVAULT_RENDER_TELEMETRY_INTERVAL_MS:-4000}" \
    {{cargo}} run -p inkvault-app --profile profiling --locked -- --diagnostics {{args}}

# The profiling profile keeps symbols, so a panic names our functions; `--package` runs the packaged
# artifact instead and only proves it still crashes (release strips symbols). On Windows a non-debug
# build has no console, so `--profile dev` is the one that prints a backtrace there.
#
# Run InkVault with a backtrace on, teed to a log in tmp/ (gitignored).
run-backtrace *args:
    bash ./scripts/run_backtrace.sh {{args}}

# The artifact a reader actually runs — on macOS dist/InkVault.app, or --app for the installed copy.
run-package-backtrace *args:
    bash ./scripts/run_backtrace.sh --package {{args}}

fmt:
    {{cargo}} fmt --all

fmt-check:
    {{cargo}} fmt --all --check

# The ~900 guards run in parallel; INKVAULT_AUDIT_SERIAL=1 runs them one at a time.
audit-source:
    bash ./scripts/source-audit.sh

clippy:
    {{cargo}} clippy --workspace --all-targets --all-features --locked -- -D warnings

test:
    {{cargo}} test --workspace --locked

test-core:
    {{cargo}} test -p inkvault-core --locked

test-search:
    {{cargo}} test -p inkvault-search-index --locked

# Storage contract, provider smoke tests and SQLCipher privacy checks are separate recipes so they
# can be run on every platform in the encrypted-vault release matrix.
test-vault-storage:
    {{cargo}} test -p inkvault-core --test storage_contract --locked

test-cryptomator-provider:
    {{cargo}} test -p inkvault-core --test cryptomator_provider --locked

test-encrypted-index:
    {{cargo}} test -p inkvault-search-index --test encrypted --locked

audit-encrypted-vault:
    bash ./scripts/audit-encrypted-vault.sh

deny:
    {{cargo}} deny check

licenses:
    {{cargo}} about generate about.hbs > THIRD_PARTY_NOTICES.html

# The spelling subsystem's four recipes (handbook §14.1). All of them are dev-only: none of them is
# part of `just check`, because `check` runs the *gates*, and the gates live in
# `crates/core/tests/spelling_eval_gate.rs`, which `just test` already runs.

# Print the eval metrics, and with `sweep` the threshold sweep of handbook §16.5.
spelling-eval sweep="":
    {{cargo}} run -p inkvault-core --locked --example spelling_eval -- {{ if sweep == "sweep" { "--sweep" } else { "" } }}

# The calibration run: the sweep on both splits, which is what `docs/working/spelling-calibration-*.md`
# is written from. It prints; it does not write the report, because the choice of threshold is a
# decision and not an output.
spelling-calibrate:
    {{cargo}} run -p inkvault-core --release --locked --example spelling_eval -- --sweep

# Prove the committed eval fixture is the one the generator produces, and that the dictionary hashes
# still match `SOURCES.toml`.
spelling-data-check:
    python3 scripts/spelling/build_eval_fixture.py --check
    {{cargo}} test -p inkvault-core --locked --test spelling_data

# The three budgets of handbook §17. Run it in release: a debug build measures the absence of
# optimisation. Dictionary RSS is measured externally — see the recipe's own output.
spelling-bench:
    {{cargo}} run -p inkvault-core --release --locked --example bench_spelling

check-compile:
    {{cargo}} check --workspace --all-targets --locked

check:
    just audit-source
    just audit-encrypted-vault
    just fmt-check
    just clippy
    just test
    just deny

build-release:
    {{cargo}} build --workspace --release --locked

# Remove the build artifacts of this workspace's own crates while keeping the dependency artifacts
# (gpui, wasmtime, objc2, tree-sitter, …). Rebuilding the dependencies costs far more than rebuilding
# the five members, so this is the everyday reset when only our own crates need to compile from
# scratch. It frees roughly 7 GiB of the 17 GiB target tree; cargo prints the exact summary. Use
# `clean-full` when the dependency artifacts have to go as well.
clean:
    #!/usr/bin/env bash
    set -euo pipefail
    {{cargo}} clean --workspace --locked || {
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
    {{cargo}} clean --locked
    for tree in target plugins/markdown-cleanup/target plugins/read-aloud/target sdk/rust/inkvault-plugin-sdk/target dist; do
        if [ -e "$tree" ]; then
            rm -rf "$tree"
            printf 'removed leftover %s\n' "$tree"
        fi
    done

bench-core:
    {{cargo}} run -p inkvault-core --release --locked --example bench_editor -- fixtures/benchmark-vault

bench-search:
    {{cargo}} run -p inkvault-search-index --release --locked --example bench_search -- fixtures/benchmark-vault

fixture:
    {{cargo}} run -p inkvault-core --release --locked --example generate_benchmark -- fixtures/benchmark-vault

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
    #!/usr/bin/env bash
    set -euo pipefail
    test "$(uname -s)" = "Linux" || { echo "package-linux must run on Linux" >&2; exit 1; }
    eval "$({{python}} ./scripts/build_metadata.py --export)"
    {{cargo}} build -p inkvault-app --release --locked
    bash ./scripts/run-python.sh ./scripts/package_portable.py --platform linux --binary target/release/inkvault

# Build the Windows portable package. Everything lands in one platform folder inside dist/:
#
#   dist/windows-<arch>/InkVault/                    the ready-to-run program folder
#   dist/windows-<arch>/InkVault-windows-<arch>.zip  the same folder, zipped
#   dist/windows-<arch>/InkVault-windows-<arch>.zip.sha256
#   dist/windows-<arch>/INSTALL.txt
#
# The executable is verified as a Windows PE image for the architecture the folder is named after
# before anything is written, and the archive is checked against the folder it was built from, so the
# two deliverables cannot drift. Pass `--no-folder` to deliver only the .zip.
package-windows *args:
    bash ./scripts/package_windows.sh {{args}}

# Verify the artifacts already present in dist/windows-<arch>/; nothing is rebuilt.
verify-windows *args:
    bash ./scripts/package_windows.sh --verify-only {{args}}

package-current:
    case "$(uname -s)" in Darwin) just package-macos ;; Linux) just package-linux ;; MINGW*|MSYS*|CYGWIN*) just package-windows ;; *) echo "Unsupported host: $(uname -s)" >&2; exit 1 ;; esac

release-check:
    just check
    just build-release
    just licenses

# Author-facing checks/build for the standalone experimental Rust plugin SDK and example.
plugin-sdk-test:
    {{cargo}} test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml

plugin-sample-test:
    just --justfile plugins/markdown-cleanup/Justfile test

plugin-sample-preflight:
    just --justfile plugins/markdown-cleanup/Justfile preflight

plugin-sample-setup:
    just --justfile plugins/markdown-cleanup/Justfile setup

plugin-sample-build:
    just --justfile plugins/markdown-cleanup/Justfile build
