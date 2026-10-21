#!/usr/bin/env bash
#
# Print the `cargo` (or `rustc`) executable this repository should build with.
#
# Usually that is simply `cargo`. The case it exists for is WSL: a WSL shell reports Linux, ships no
# Rust toolchain of its own, and yet the Windows toolchain next to it builds this project perfectly
# well -- Windows interop can start `cargo.exe` directly, and that cargo resolves its own toolchain
# from rust-toolchain.toml exactly as it does from Git Bash. Without this, every recipe would have to
# be run from a Git Bash shell for no reason other than which `cargo` happened to be on PATH.
#
#   scripts/cargo_toolchain.sh           # the cargo executable
#   scripts/cargo_toolchain.sh --rustc   # the matching rustc, for host-triple questions
#
# It prints the plain name `cargo` when nothing better is available, so a caller that cannot use the
# answer fails with its own "cargo is not installed" message rather than with a confusing one here.

set -euo pipefail

want_rustc=0
[ "${1:-}" = "--rustc" ] && want_rustc=1

print() {
    if [ "$want_rustc" -eq 1 ]; then
        printf 'rustc\n'
    else
        printf 'cargo\n'
    fi
}

# `C:\Users\me\.cargo\bin` as a path this shell can stat. Windows answers in its own spelling and the
# shell has to be able to test the file. The conversion belongs to the shell's own tool: `cygpath -u`
# in Git Bash/MSYS2 (`/c/Users/...`), `wslpath -u` in WSL (`/mnt/c/Users/...`). The hand-written
# `/mnt` branch is the fallback for a WSL without `wslpath`, and it is the one that must not be used
# on MSYS2, where `/mnt/c` is not a mount and the answer would name a file that does not exist.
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

if command -v cargo >/dev/null 2>&1; then
    print
    exit 0
fi

if command -v cmd.exe >/dev/null 2>&1; then
    profile="$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r' | head -n 1)"
    cargo_home="$(to_shell_path "$profile")/.cargo/bin"
    if [ -f "$cargo_home/rustup-init.exe" ] || [ -f "$cargo_home/cargo.exe" ]; then
        if [ "$want_rustc" -eq 1 ]; then
            printf '%s\n' "$cargo_home/rustc.exe"
        else
            printf '%s\n' "$cargo_home/cargo.exe"
        fi
        exit 0
    fi
fi

print