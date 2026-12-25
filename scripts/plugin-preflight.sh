#!/usr/bin/env bash
set -eu

TOOLCHAIN="1.100.0"
TARGET="wasm32-wasip2"
FIX=0
if [ "${1:-}" = "--fix" ]; then
  FIX=1
elif [ "$#" -gt 0 ]; then
  echo "usage: $0 [--fix]" >&2
  exit 2
fi

platform_hint() {
  case "$(uname -s 2>/dev/null || printf unknown)" in
    Darwin*) printf '%s\n' 'macOS/Linux: curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh' ;;
    MINGW*|MSYS*|CYGWIN*) printf '%s\n' 'Windows PowerShell: winget install --id Rustlang.Rustup -e' ;;
    *) printf '%s\n' 'Linux/macOS: curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh' ;;
  esac
  printf '%s\n' 'Windows PowerShell alternative: winget install --id Rustlang.Rustup -e'
}

if ! command -v rustup >/dev/null 2>&1; then
  echo "ERROR: rustup is required to build InkVault WASM plugins." >&2
  platform_hint >&2
  exit 1
fi

if ! rustup toolchain list | awk '{print $1}' | grep -Eq "^${TOOLCHAIN}(-|$)"; then
  command="rustup toolchain install ${TOOLCHAIN} --profile minimal"
  if [ "$FIX" -eq 1 ]; then
    echo "+ $command"
    sh -c "$command"
  else
    echo "ERROR: Rust ${TOOLCHAIN} is not installed for this rustup home (${RUSTUP_HOME:-default})." >&2
    echo "Fix: $command" >&2
    exit 1
  fi
fi

if ! rustup target list --toolchain "$TOOLCHAIN" --installed | grep -Fxq "$TARGET"; then
  command="rustup target add ${TARGET} --toolchain ${TOOLCHAIN}"
  if [ "$FIX" -eq 1 ]; then
    echo "+ $command"
    sh -c "$command"
  else
    echo "ERROR: target ${TARGET} is not installed for Rust ${TOOLCHAIN}." >&2
    echo "Fix: $command" >&2
    exit 1
  fi
fi

cargo_path="$(rustup which cargo --toolchain "$TOOLCHAIN" 2>/dev/null || true)"
rustc_path="$(rustup which rustc --toolchain "$TOOLCHAIN" 2>/dev/null || true)"
if [ -z "$cargo_path" ] || [ -z "$rustc_path" ]; then
  echo "ERROR: rustup cannot resolve cargo/rustc for toolchain ${TOOLCHAIN}." >&2
  echo "Fix: rustup toolchain install ${TOOLCHAIN} --profile minimal" >&2
  exit 1
fi

if ! rustup run "$TOOLCHAIN" rustc --print target-list | grep -Fxq "$TARGET"; then
  echo "ERROR: rustc ${TOOLCHAIN} does not expose target ${TARGET}; the toolchain is corrupted or unexpected." >&2
  echo "Fix: rustup toolchain uninstall ${TOOLCHAIN} && rustup toolchain install ${TOOLCHAIN} --profile minimal" >&2
  exit 1
fi

printf 'Plugin toolchain OK: rustup=%s\n' "$(command -v rustup)"
printf '  cargo: %s\n' "$cargo_path"
printf '  rustc: %s\n' "$rustc_path"
printf '  target: %s (installed)\n' "$TARGET"
rustup run "$TOOLCHAIN" rustc --version
rustup run "$TOOLCHAIN" cargo --version
