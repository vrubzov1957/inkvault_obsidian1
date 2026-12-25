#!/usr/bin/env bash
# Route a cargo invocation through the pinned rustup toolchain's exact binaries.
#
# `rustup run <toolchain> cargo ...` only rewrites PATH when rustup's proxy shims are
# reachable; on machines where another rust (e.g. Homebrew) shadows the shims, cargo/rustc can
# resolve to a compiler that does not carry the plugin targets (wasm32-wasip2 std), or that
# links with a rust-lld which cannot locate libLLVM.dylib. This wrapper always resolves the
# toolchain via `rustup which`, pins RUSTC, and on macOS points DYLD_LIBRARY_PATH at the
# toolchain lib dir so the toolchain rust-lld finds its LLVM runtime.
set -eu

TOOLCHAIN="${PLUGIN_TOOLCHAIN:-1.100.0}"

if ! command -v rustup >/dev/null 2>&1; then
  echo "ERROR: rustup is required to run plugin toolchain commands." >&2
  echo "macOS/Linux: curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
  echo 'Windows PowerShell: winget install --id Rustlang.Rustup -e' >&2
  exit 1
fi

cargo_bin="$(rustup which cargo --toolchain "$TOOLCHAIN" 2>/dev/null || true)"
rustc_bin="$(rustup which rustc --toolchain "$TOOLCHAIN" 2>/dev/null || true)"
if [ -z "$cargo_bin" ] || [ -z "$rustc_bin" ] || [ ! -x "$cargo_bin" ] || [ ! -x "$rustc_bin" ]; then
  echo "ERROR: rustup cannot resolve cargo/rustc for toolchain ${TOOLCHAIN}." >&2
  echo "Fix: rustup toolchain install ${TOOLCHAIN} --profile minimal" >&2
  exit 1
fi

export RUSTC="$rustc_bin"
export PATH="$(dirname "$cargo_bin"):$PATH"

case "$(uname -s 2>/dev/null || printf unknown)" in
  Darwin*)
    toolchain_dir="$(dirname "$(dirname "$rustc_bin")")"
    if [ -f "$toolchain_dir/lib/libLLVM.dylib" ]; then
      export DYLD_LIBRARY_PATH="$toolchain_dir/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    fi
    ;;
esac

exec "$cargo_bin" "$@"