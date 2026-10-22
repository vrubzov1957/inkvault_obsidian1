#!/usr/bin/env bash
#
# Answer "which cargo/rustc does this repository build with", and run it.
#
#   scripts/cargo_toolchain.sh            # the cargo executable to print/use
#   scripts/cargo_toolchain.sh --rustc    # the matching rustc
#   scripts/cargo_toolchain.sh --run ...  # run the pinned cargo with these arguments
#
# ## Why a script and not `cargo`
#
# Because "the cargo on PATH" and "the cargo this repository pins" are not always the same
# program, and the difference is silent:
#
# * A host with Homebrew's rust, or a second toolchain earlier on PATH, builds with a compiler that
#   does not carry the components `rust-toolchain.toml` names. The plugin pipeline hit this first
#   (`scripts/plugin-cargo.sh`): the wasm target was missing from the shadowing compiler, and the
#   build failed with an error about a component nobody had asked for.
# * A WSL shell reports Linux and ships no Rust of its own, while the Windows toolchain beside it
#   builds this project perfectly well through interop. The recipe would say "cargo is not
#   installed" on a machine where it is.
#
# So the answer is `rustup which cargo --toolchain <the pinned channel>`: the exact binary of the
# exact toolchain, immune to PATH order. `rustup` missing is not an error — a machine may have a
# bare toolchain — so the resolver falls through to the name `cargo` and lets that fail with its own
# message if it is genuinely absent.
#
# ## Why the recipes go through `--run`
#
# `RUSTC` and `PATH` have to be set for the *chosen* toolchain, not for whichever one a recipe
# happens to inherit: several build scripts probe `rustc -vV` (the shader-compiler lookup in
# `scripts/windows_fxc.sh` does), and a rustc that disagrees with the cargo that invoked it produces
# an error about the target that is very hard to read. `--run` sets both and then `exec`s, so one
# resolution serves the whole invocation.
#
# On macOS the toolchain's own directory is added to `DYLD_LIBRARY_PATH` when it holds
# `libLLVM.dylib`, for the same reason `scripts/plugin-cargo.sh` does: the toolchain's `rust-lld`
# cannot load its LLVM runtime from a library path that names a different toolchain.

set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

mode="cargo"
case "${1:-}" in
--rustc)
    mode="rustc"
    shift
    ;;
--run)
    mode="run"
    shift
    ;;
-*)
    printf 'cargo_toolchain: unknown option %s\n' "$1" >&2
    exit 2
    ;;
esac

# The pinned channel is the single source of truth. Reading it here rather than repeating the
# version in this script is what keeps `rust-toolchain.toml` authoritative.
pinned_channel() {
    sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml" | head -n 1
}

# `C:\Users\me\.rustup\...\cargo.exe` as a path this shell can execute and stat. The conversion
# belongs to the shell's own tool: `cygpath -u` in Git Bash/MSYS2 (`/c/Users/...`), `wslpath -u` in
# WSL (`/mnt/c/Users/...`). The hand-written `/mnt` branch is the fallback for a WSL without
# `wslpath`, and it is the one that must not be used on MSYS2, where `/mnt/c` is not a mount and the
# answer would name a file that does not exist.
to_shell_path() {
    local path="$1" drive rest
    case "$path" in
    [A-Za-z]:*)
        if command -v cygpath >/dev/null 2>&1; then
            cygpath -u -- "$path" 2>/dev/null && return 0
        fi
        if command -v wslpath >/dev/null 2>&1; then
            wslpath -u -- "$path" 2>/dev/null && return 0
        fi
        drive="${path:0:1}"
        rest="${path:2}"
        rest="${rest#[\\/]}"
        printf '/mnt/%s/%s\n' \
            "$(printf '%s' "$drive" | tr 'A-Z' 'a-z')" \
            "$(printf '%s' "$rest" | tr '\\' '/')"
        ;;
    *)
        printf '%s\n' "$path"
        ;;
    esac
}

# The exact binary of the pinned toolchain, or empty when that cannot be answered.
which_pinned() {
    local tool="$1" channel answer
    channel="$(pinned_channel)"
    [ -n "$channel" ] || return 0
    command -v rustup >/dev/null 2>&1 || return 0
    answer="$(rustup which "$tool" --toolchain "$channel" 2>/dev/null || true)"
    [ -n "$answer" ] || return 0
    answer="$(to_shell_path "$answer")"
    if [ -x "$answer" ]; then
        printf '%s\n' "$answer"
    fi
}

# The answer when rustup cannot name the pinned toolchain: the Windows rustup shims, which are what
# a WSL shell has instead of a cargo of its own. A chain of tests rather than a `uname` branch:
# what matters is which path this shell can stat, not which kernel it reports.
fallback_program() {
    local tool="$1"
    printf '%s\n' "$tool"
}

resolve() {
    local tool="$1" answer
    answer="$(which_pinned "$tool")"
    if [ -n "$answer" ]; then
        printf '%s\n' "$answer"
        return 0
    fi
    # A WSL shell has no cargo of its own; the Windows shim next to it does, and that shim resolves
    # the toolchain from rust-toolchain.toml exactly as it does from Git Bash.
    if ! command -v "$tool" >/dev/null 2>&1 && command -v cmd.exe >/dev/null 2>&1; then
        local profile cargo_home
        profile="$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r' | head -n 1)"
        cargo_home="$(to_shell_path "$profile")/.cargo/bin"
        if [ -f "$cargo_home/rustup-init.exe" ] || [ -f "$cargo_home/$tool.exe" ]; then
            printf '%s\n' "$cargo_home/$tool.exe"
            return 0
        fi
    fi
    fallback_program "$tool"
}

cargo_bin="$(resolve cargo)"
rustc_bin="$(resolve rustc)"

case "$mode" in
cargo)
    printf '%s\n' "$cargo_bin"
    ;;
rustc)
    printf '%s\n' "$rustc_bin"
    ;;
run)
    # The chosen toolchain's bin directory first, so a build script that calls `rustc` or `cargo`
    # by name gets the same pair this invocation was resolved to.
    case "$cargo_bin" in
    */*) export PATH="$(dirname "$cargo_bin"):$PATH" ;;
    esac
    export RUSTC="$rustc_bin"
    case "$(uname -s 2>/dev/null || printf unknown)" in
    Darwin*)
        case "$rustc_bin" in
        */*)
            toolchain_dir="$(dirname "$(dirname "$rustc_bin")")"
            if [ -f "$toolchain_dir/lib/libLLVM.dylib" ]; then
                export DYLD_LIBRARY_PATH="$toolchain_dir/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
            fi
            ;;
        esac
        ;;
    esac
    exec "$cargo_bin" "$@"
    ;;
esac
