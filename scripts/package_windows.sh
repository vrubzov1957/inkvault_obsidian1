#!/usr/bin/env bash
#
# Build, verify and stage the Windows distribution for InkVault.
#
# This is the single implementation behind `just package-windows` and `just verify-windows`. It always
# works from the repository root, so it can be invoked from any working directory, locally or from CI.
# It runs under any bash that can reach a Windows toolchain -- Git Bash and MSYS2 on the `windows-2025`
# CI runner, and WSL where the Windows `cargo` is on PATH through interop.
#
# Everything it produces lands in one platform folder inside `dist/`, and it is produced there
# directly rather than staged there from somewhere else:
#
#   dist/windows-<arch>/InkVault/                    runnable program folder
#   dist/windows-<arch>/InkVault-windows-<arch>.zip  the same folder, zipped
#   dist/windows-<arch>/*.sha256                     sibling checksums
#   dist/windows-<arch>/INSTALL.txt                  install steps and the verify commands
#
# The folder and the archive are the same payload: the archive is written from the staged tree, so a
# recipient can be handed either one and nothing has to be rebuilt for the other. `dist/` is the
# hand-off folder, so no artifact is written or copied a second time.
#
# Unlike macOS there is nothing to sign and nothing to notarize: Windows has no equivalent of
# Gatekeeper for an unsigned portable executable, so an unsigned build is the normal build. What this
# script does instead is verify that the binary really is a Windows PE for the architecture the folder
# is named after, which is the failure a cross-compiled or stale `target/release/inkvault.exe` would
# otherwise only reveal to the recipient.

set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

die() {
    printf 'package-windows: %s\n' "$*" >&2
    exit 1
}

have() {
    command -v "$1" >/dev/null 2>&1
}

# The repository ships a Python 3 shim because the interpreter name differs per host.
py() {
    bash "$root/scripts/run-python.sh" "$@"
}

# Reads one field of the resolved packager configuration; empty when unset.
config_field() {
    py "$root/scripts/packager_config.py" --field "$1" 2>/dev/null || true
}

# A path as the Windows programs on this host will understand it.
#
# Only needed when the shell is not one: from Git Bash every path already is a Windows one, but under
# WSL the repository is `/mnt/d/...` and a Windows program resolves that against the current drive, so
# `CARGO_TARGET_DIR=/mnt/d/...` would silently build into `\mnt\d\...` on it. `cygpath` and `wslpath`
# are the tools for each case; the `/mnt` rewrite is the fallback for a WSL without `wslpath`.
to_native_path() {
    local path="$1"
    case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*)
        cygpath -w "$path" 2>/dev/null || printf '%s\n' "$path"
        ;;
    *)
        if command -v wslpath >/dev/null 2>&1; then
            wslpath -w "$path"
        else
            case "$path" in
            /mnt/[a-zA-Z]/*)
                local rest="${path#/mnt/}"
                printf '%s:%s\n' "${rest%%/*}" "$(printf '%s' "${rest#*/}" | tr '/' '\\')"
                ;;
            *)
                printf '%s\n' "$path"
                ;;
            esac
        fi
        ;;
    esac
}

# The other direction, and the only place that needs it, lives in scripts/cargo_toolchain.sh: Windows
# answers with its own path spelling and the shell has to be able to stat the file.

usage() {
    cat <<'USAGE'
usage: bash scripts/package_windows.sh [options]

  --verify-only   verify the artifacts already present in dist/windows-<arch>/;
                  nothing is rebuilt
  --no-folder     skip the unpacked InkVault/ folder and deliver only the .zip
  --no-handoff    skip INSTALL.txt
  -h, --help      show this help

Examples:

  just package-windows                 # InkVault/ + .zip + .sha256 + INSTALL.txt
  bash scripts/package_windows.sh --no-folder
  bash scripts/package_windows.sh --verify-only
USAGE
}

verify_only=0
folder=1
handoff=1

while [ $# -gt 0 ]; do
    case "$1" in
        --verify-only)
            verify_only=1
            shift
            ;;
        --no-folder)
            folder=0
            shift
            ;;
        --no-handoff)
            handoff=0
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            die "unknown option: $1 (try --help)"
            ;;
    esac
done

# What matters is not which operating system this shell runs on, but which toolchain it drives.
# Git Bash, MSYS2 and WSL all report a different `uname -s` while the `cargo` on PATH is the same
# Windows toolchain -- WSL answers "Linux" and builds a perfectly good inkvault.exe -- and a Linux
# `rustc` cannot produce one at all. So the question is put to rustc, whose host triple is the answer
# the linker will actually act on.
# A WSL shell has no cargo of its own by default, so the Windows rustup shims are looked up through
# interop and used directly. `cargo.exe` resolves its own toolchain from rust-toolchain.toml exactly
# as it does from Git Bash, so nothing else has to change for the shell to be able to build.
cargo_bin="$(bash "$root/scripts/cargo_toolchain.sh")"
rustc_bin="$(bash "$root/scripts/cargo_toolchain.sh" --rustc)"
have "$cargo_bin" || die "cargo is not on PATH, and no Windows cargo was found through interop. Install the toolchain pinned in rust-toolchain.toml (rustup toolchain install $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml))."
# So the shader-compiler lookup asks the same rustc which architecture it targets, instead of
# guessing from `uname -m` (which describes the shell, not the toolchain).
export INKVAULT_RUSTC_BIN="$rustc_bin"

host_triple="$("$rustc_bin" -vV | sed -n 's/^host: //p')"
case "$host_triple" in
*-windows-*) ;;
*)
    die "Windows packaging needs a Windows Rust toolchain, but rustc -vV reports host $host_triple.
    Run it from Git Bash or MSYS2, or install the x86_64-pc-windows-msvc toolchain with:
    rustup toolchain install $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)"
    ;;
esac

# ---------------------------------------------------------------------------
# Paths
# ---------------------------------------------------------------------------

version="$(py "$root/scripts/packager_config.py" --print-version)"
product_name="$(config_field productName)"
[ -n "$product_name" ] || product_name="InkVault"

# Same override as the macOS pipeline, so both can be pointed at one directory.
out_dir="$(config_field outDir)"
case "$out_dir" in
/*) ;;
*) out_dir="$root/$out_dir" ;;
esac

# The architecture follows the binary that was built, not the shell: `uname -m` under MSYS reports the
# emulated environment, not the machine cargo targeted. The executable header is the only trustworthy
# source, and it is read anyway for the PE check below, so the folder is named from it.
arch="$(py "$root/scripts/windows_artifacts.py" arch "$root/target/release/inkvault.exe")"
platform_dir="$out_dir/windows-$arch"
archive="$platform_dir/$product_name-windows-$arch.zip"
program_dir="$platform_dir/$product_name"
install_txt="$platform_dir/INSTALL.txt"
# The instructions name the files by name, not by the path this build happened to write them to: the
# recipient reads INSTALL.txt next to the artifacts, and an absolute build-machine path is both noise
# and wrong once the folder has been moved.
archive_name="${archive##*/}"

# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------

if [ "$verify_only" -eq 0 ]; then
    # Keep the executable where the packaging step expects it. A globally configured CARGO_TARGET_DIR
    # would otherwise put it somewhere else and the step below would fail to find it. Converted
    # because cargo itself is a Windows program here, and under WSL that is not a no-op.
    export CARGO_TARGET_DIR="$(to_native_path "$root/target")"

    # GPUI 0.2.2 compiles its shaders with `fxc.exe` from the Windows SDK, and only looks for it in
    # three fixed places that a stock SDK installation matches none of. Resolved here so a host with
    # any installed SDK builds, rather than failing with "Failed to find fxc.exe" from inside a
    # dependency's build script. `just dev` and `just build-release` do the same thing.
    fxc="$(bash "$root/scripts/windows_fxc.sh")"
    [ -n "$fxc" ] || die "fxc.exe was not found. Install the Windows SDK (Visual Studio Build Tools includes it), or point GPUI_FXC_PATH at an existing fxc.exe."
    export GPUI_FXC_PATH="$fxc"

    # Remove this platform's previous deliverables so a stale artifact can never be mistaken for the
    # one that is about to be produced. Only InkVault's own outputs are touched, never the `dist/`
    # folder itself, so an artifact built for another platform survives.
    # Windows refuses to remove a directory a process is running from, and `rm -rf` reports that as
    # "Device or resource busy", which says nothing about the cause. Almost always it is a copy of
    # InkVault launched from the folder that is being replaced.
    if [ -e "$program_dir" ]; then
        rm -rf "$program_dir" ||
            die "could not replace $program_dir. If InkVault is running from that folder, close it and re-run."
    fi
    rm -f "$archive" "$archive.sha256" "$install_txt"

    printf 'Building %s %s for Windows %s\n' "$product_name" "$version" "$arch"
    # `--locked` keeps the release binary identical to the one CI builds.
    "$cargo_bin" build -p inkvault-app --release --locked
fi

# ---------------------------------------------------------------------------
# Verify the executable
# ---------------------------------------------------------------------------

binary="$root/target/release/inkvault.exe"
[ -f "$binary" ] || die "$binary not found; run \`just package-windows\` (or this script without --verify-only)"

# A wrong-architecture or non-Windows binary is the one packaging mistake that would otherwise reach a
# recipient as a "this app won't start" bug, so it is checked before anything is written.
pe_report="$(py "$root/scripts/windows_artifacts.py" pe "$binary")"
printf '%s\n' "$pe_report"
case "$pe_report" in
*"(console,"*)
    printf 'Warning: %s is a console-subsystem executable, so Explorer will open a terminal\n' "$binary" >&2
    printf '         window next to it. Check the windows_subsystem attribute in crates/app/src/main.rs.\n' >&2
    ;;
esac

if [ "$verify_only" -eq 1 ] && [ ! -f "$archive" ]; then
    die "$archive not found; run \`just package-windows\` first"
fi

# ---------------------------------------------------------------------------
# Archive and program folder
# ---------------------------------------------------------------------------

if [ "$verify_only" -eq 0 ]; then
    if [ "$folder" -eq 1 ]; then
        py "$root/scripts/package_portable.py" \
            --platform windows \
            --binary "$binary" \
            --arch "$arch" \
            --out-dir "$platform_dir" \
            --folder
    else
        py "$root/scripts/package_portable.py" \
            --platform windows \
            --binary "$binary" \
            --arch "$arch" \
            --out-dir "$platform_dir"
    fi

    if [ "$handoff" -eq 1 ]; then
        # Everything the archive contains is already written; this is the one file that is composed
        # rather than built, so it is the only thing this script writes itself.
        #
        # Deliberately free of backticks: the heredoc is unquoted so that $product_name, $version and
        # the timestamp expand, which also means a backtick would be a command substitution -- an
        # earlier revision of this text ran \`just dev\` while writing it.
        cat >"$install_txt" <<TXT
$product_name $version - Windows $arch
Built $(date -u '+%Y-%m-%d %H:%M UTC')

Install
  1. Unpack $archive_name anywhere you like (or use the $product_name folder next to it as is).
  2. Double-click $product_name.exe.

No installer, no administrator rights and no registry changes are required. $product_name is a
portable program: everything it needs is inside $product_name.exe, and everything it writes --
settings, session state, logs and the search index of each vault -- goes to the per-user
application data directory, not next to the executable. Moving or deleting the folder never
damages your vaults.

Verify the download before unpacking it (PowerShell)

  Get-FileHash -Algorithm SHA256 $archive_name
  # compare against $archive_name.sha256, which holds the same digest in "<hex>  <name>" form

Make Markdown files open in $product_name (optional)

  Right-click install-associations.ps1 > Run with PowerShell, or from this folder:

      powershell -NoProfile -ExecutionPolicy Bypass -File .\install-associations.ps1

  It registers .md and .markdown for the current user only, and is safe to run twice.

Troubleshooting
  * $product_name writes a daily log under its per-user data directory:
    %LOCALAPPDATA%\inkvault\InkVault\data\logs\inkvault.log
  * A release build started from Explorer shows no console window, so error output goes to that log
    rather than to a terminal. Build with just dev (or cargo run -p inkvault-app) to watch stderr.
  * SmartScreen may report the download as unrecognised. This build is unsigned; choose
    "More info" > "Run anyway" once.
TXT
    fi
fi

# ---------------------------------------------------------------------------
# Verify the deliverables
# ---------------------------------------------------------------------------

printf 'Verifying the SHA-256 sidecars in %s\n' "$platform_dir"
py "$root/scripts/windows_artifacts.py" checksums "$platform_dir"

for required in "$archive" "$archive.sha256"; do
    [ -f "$required" ] || die "missing $required"
done
if [ "$folder" -eq 1 ] && [ ! -f "$program_dir/$product_name.exe" ]; then
    die "missing $program_dir/$product_name.exe"
fi

# The archive is checked against the folder it was built from, so the two deliverables cannot have
# drifted apart between the build and the copy.
if [ "$folder" -eq 1 ] && [ "$verify_only" -eq 0 ]; then
    py "$root/scripts/windows_artifacts.py" archive "$archive" "$program_dir"
fi

printf '\nDone.\n'
printf '  platform    %s\n' "$platform_dir"
printf '  executable  %s\n' "$binary"
if [ -d "$program_dir" ]; then
    printf '  folder      %s\n' "$program_dir"
fi
printf '  archive     %s\n' "$archive"
printf '  checksum    %s\n' "$archive.sha256"
if [ -f "$install_txt" ]; then
    printf '  install     %s\n' "$install_txt"
fi