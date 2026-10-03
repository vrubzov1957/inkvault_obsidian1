#!/usr/bin/env bash
#
# Print the path to `fxc.exe`, the shader compiler GPUI 0.2.2 runs while building for Windows.
#
# GPUI's own build script only looks in three places: `$GPUI_FXC_PATH`, `where.exe fxc.exe`, and one
# hard-coded Windows SDK version. The middle one fails because no SDK `bin` directory is on `PATH` in
# a normal developer shell or on a CI runner, and the last one is a single pinned version, so a host
# with a different (or several) SDKs installed fails with "Failed to find fxc.exe" -- which reads
# like a broken dependency rather than a missing SDK tool.
#
# So this script does the search properly: `$GPUI_FXC_PATH`, then `PATH`, then every installed
# Windows SDK, newest first, in the architecture directory matching the target. Architecture matters
# because `fxc.exe` defaults to the shader model of the host it runs on, and GPUI passes no `/Vn`
# target: an x64 compiler would produce a binary an arm64 GPUI cannot use.
#
# The shell this runs in is not necessarily a Windows shell. Under WSL `uname -s` says Linux even
# though the `cargo` on `PATH` is the Windows one, and the SDK lives behind `/mnt/c`, so the SDK roots
# are searched in both spellings and any answer is converted back to a Windows path -- which is what
# the consumer needs, because `GPUI_FXC_PATH` is handed to a Windows process by GPUI's build script.
#
# Prints nothing when there is no such file, which leaves GPUI to its own lookup and its own error
# message. On macOS it is a no-op, so it can be called unconditionally:
#
#   GPUI_FXC_PATH="$(bash ./scripts/windows_fxc.sh)" cargo build -p inkvault-app --release

set -euo pipefail

usable() {
    [ -n "${1:-}" ] && [ -f "$1" ]
}

# `/mnt/c/Program Files/x` is how WSL spells `C:\Program Files\x`. fxc is a Windows program: it is
# handed this string verbatim, so handing it the WSL spelling would fail to find the file.
to_windows_path() {
    local path="$1"
    case "$path" in
    /mnt/[a-zA-Z]/* | /cygdrive/[a-zA-Z]/*)
        # `#/*/` strips `/mnt/` or `/cygdrive/`; what is left is the drive letter, then the rest.
        local after_root="${path#/*/}"
        local drive="${after_root%%/*}"
        local tail="${after_root#*/}"
        printf '%s:%s\n' \
            "$(printf '%s' "$drive" | tr 'a-z' 'A-Z')" \
            "$(printf '%s' "$tail" | tr '/' '\\')"
        ;;
    *)
        # Already a Windows path. The separators are normalized anyway: the answer is used as an
        # executable path, and `CreateProcess` is not universally happy with forward slashes there.
        printf '%s\n' "$(printf '%s' "$path" | tr '/' '\\')"
        ;;
    esac
}

# An explicit answer always wins, even when it is not a path this script would have picked.
if usable "${GPUI_FXC_PATH:-}"; then
    printf '%s\n' "$GPUI_FXC_PATH"
    exit 0
fi

# `where.exe` is reachable from WSL through Windows interop and answers in Windows paths already.
if found="$(where.exe fxc.exe 2>/dev/null | tr -d '\r' | head -n 1)" && usable "$found"; then
    printf '%s\n' "$found"
    exit 0
fi

# The SDK directory names the host architecture, and the host architecture is best read from the
# toolchain that is going to compile for it: `uname -m` describes the shell (an emulated MSYS or a
# WSL process), not necessarily the machine cargo targets. A caller that already resolved which
# rustc it is using says so through INKVAULT_RUSTC_BIN.
#
# `|| true` is load-bearing: a shell with no rustc at all (a bare WSL shell) would otherwise abort on
# the assignment under `set -e` and print nothing, which looks exactly like "no SDK installed".
rustc_bin="${INKVAULT_RUSTC_BIN:-rustc}"
host_triple="$("$rustc_bin" -vV 2>/dev/null | sed -n 's/^host: //p')" || host_triple=""
case "${host_triple:-$(uname -m)}" in
*windows*-gnu* | *windows*-msvc*) target_arch=x64 ;;
aarch64* | arm64*) target_arch=arm64 ;;
i[3-6]86*) target_arch=x86 ;;
*) target_arch=x64 ;;
esac

# Searched in every spelling this host can see, so the same script works from Git Bash, from MSYS2 and
# from WSL without a branch at the call site.
kits=()
if [ -n "${WindowsSdkDir:-}" ]; then
    kits+=("${WindowsSdkDir%/}/bin")
fi
kits+=(
    "C:/Program Files (x86)/Windows Kits/10/bin"
    "C:/Program Files/Windows Kits/10/bin"
    "/mnt/c/Program Files (x86)/Windows Kits/10/bin"
    "/mnt/c/Program Files/Windows Kits/10/bin"
    "/cygdrive/c/Program Files (x86)/Windows Kits/10/bin"
)

for kits_root in "${kits[@]}"; do
    [ -d "$kits_root" ] || continue
    # Only the version directories: the same `bin` folder also holds `arm`, `arm64`, `x64` and `x86`,
    # which are architectures and not SDK versions. Newest SDK first -- `sort -Vr` orders
    # `10.0.22621.0` after `10.0.26100.0`, which is what "latest installed" means here.
    for candidate in $(ls -1 "$kits_root" 2>/dev/null | grep -E '^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$' | sort -Vr); do
        fxc="$kits_root/$candidate/$target_arch/fxc.exe"
        if usable "$fxc"; then
            to_windows_path "$fxc"
            exit 0
        fi
    done
done

exit 0