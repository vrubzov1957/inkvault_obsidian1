#!/usr/bin/env bash
#
# Print the path to `fxc.exe`, the shader compiler GPUI's Windows backend (`gpui-pre-windows`
# 0.3.9) runs while building for Windows.
#
# GPUI's own build script only looks in three places: `$GPUI_FXC_PATH`, `where.exe fxc.exe`, and one
# hard-coded Windows SDK version. The middle one fails because no SDK `bin` directory is on `PATH` in
# a normal developer shell or on a CI runner, and the last one is a single pinned version, so a host
# with a different (or several) SDKs installed fails with "Failed to find fxc.exe" -- which reads
# like a broken dependency rather than a missing SDK tool.
#
# So this script does the search properly: `$GPUI_FXC_PATH`, then `PATH`, then every installed
# Windows SDK, newest first. Architecture matters because `fxc.exe` defaults to the shader model of
# the host it runs on, and GPUI passes no `/Vn` target, so the x64 directory is tried first for an
# x64 host.
#
# Two things are deliberate and load-bearing:
#
# * **The conversion is done by the host's own tool, never by hand.** `GPUI_FXC_PATH` is handed to a
#   Windows process, so the answer has to be in Windows spelling. `cygpath -w` (Git Bash/MSYS2) and
#   `wslpath -w` (WSL) are the authoritative converters; a hand-written `/mnt/c/...` conversion is
#   what made a WSL-launched `just package-windows` panic inside GPUI while the same recipe from Git
#   Bash worked: it produced `C:Program Files\...`, a drive-relative path Windows resolves
#   elsewhere, so GPUI's `Path::exists()` was false. Validation goes the other way -- the candidate
#   is converted *back* to this shell's spelling and tested here -- because `cmd.exe /c` cannot be
#   quoted reliably from WSL (`\"` reaches cmd as a literal backslash-quote).
# * **The search does not assume `C:`.** The SDK root comes from `$WindowsSdkDir`,
#   `$WindowsSdkVerBinPath`, the `KitsRoot10` registry value, and the standard Program Files
#   locations, in both Unix and Windows spellings, so a non-system drive works.
#
# Prints nothing when there is no such file, which leaves GPUI to its own lookup and its own error
# message. On macOS it is a no-op, so it can be called unconditionally:
#
#   GPUI_FXC_PATH="$(bash ./scripts/windows_fxc.sh)" cargo build -p inkvault-app --release

set -euo pipefail

usable() {
    [ -n "${1:-}" ] && [ -f "$1" ]
}

# The Microsoft kernel, WSL1 or WSL2. `/proc/version` is the source every distribution provides.
is_wsl() {
    [ -r /proc/version ] && grep -qi microsoft /proc/version 2>/dev/null
}

# Whether this shell can hand a path to a Windows program at all. macOS and Linux answer no, and the
# script stays a silent no-op there.
is_windows_host() {
    case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) return 0 ;;
    esac
    is_wsl && return 0
    command -v cmd.exe >/dev/null 2>&1
}

# A path in the spelling a Windows process understands. `cygpath` and `wslpath` are authoritative for
# their own shell; the manual branches exist only for a host that has neither, and they are the
# reason the drive separator is spelled out explicitly (`%s:\\%s`, not `%s:%s`).
to_windows_path() {
    local path="$1" after_root drive tail
    # Already the spelling the consumer needs. Converting it again is how `cygpath -w /mnt/c/...`
    # turns a WSL path into `C:\...\mnt\c\...` on a host where that prefix is not a mount.
    case "$path" in
    [A-Za-z]:[\\/]* | [A-Za-z]:\\)
        printf '%s\n' "$(printf '%s' "$path" | tr '/' '\\')"
        return 0
        ;;
    esac
    if command -v cygpath >/dev/null 2>&1; then
        cygpath -w -- "$path" 2>/dev/null && return 0
    fi
    if command -v wslpath >/dev/null 2>&1; then
        wslpath -w -- "$path" 2>/dev/null && return 0
    fi
    case "$path" in
    /mnt/[a-zA-Z]/* | /cygdrive/[a-zA-Z]/* | /[a-zA-Z]/Windows/* | /[a-zA-Z]/Program\ Files*)
        # `#/*/` strips `/mnt/` or `/cygdrive/`; what is left is the drive letter, then the rest.
        # The Git Bash spelling `/c/Windows/...` is only accepted for the two roots that cannot be a
        # Unix directory of the same name, so a Linux `/usr/...` is never mistaken for a drive.
        after_root="${path#/*/}"
        drive="${after_root%%/*}"
        tail="${after_root#*/}"
        printf '%s:\\%s\n' \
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

# A path in this shell's spelling, for checking that a candidate exists. A Windows path that came
# from `$GPUI_FXC_PATH` is converted too, so "the reader typed it the Windows way" is not mistaken
# for "the file is gone".
to_shell_path() {
    local path="$1" drive tail
    # Only a Windows-spelled path needs converting. `wslpath -u /mnt/c/...` is not the identity: it
    # reads its argument as a Windows path and prepends the current drive, producing
    # `/mnt/d/mnt/c/...` -- which exists nowhere, so every candidate was rejected.
    case "$path" in
    [A-Za-z]:[\\/]* | [A-Za-z]:\\) ;;
    *)
        printf '%s\n' "$path"
        return 0
        ;;
    esac
    if command -v cygpath >/dev/null 2>&1; then
        cygpath -u -- "$path" 2>/dev/null && return 0
    fi
    if command -v wslpath >/dev/null 2>&1; then
        wslpath -u -- "$path" 2>/dev/null && return 0
    fi
    drive="${path:0:1}"
    tail="${path:2}"
    printf '/mnt/%s/%s\n' \
        "$(printf '%s' "$drive" | tr 'A-Z' 'a-z')" \
        "$(printf '%s' "$tail" | tr '\\' '/' | sed 's|^/||')"
}

# Print `path` as a Windows path if it exists, and fail otherwise. Every candidate goes through
# this, including an explicit `$GPUI_FXC_PATH`, so a stale value cannot mask a working SDK.
accept() {
    local candidate="${1:-}" windows shell
    [ -n "$candidate" ] || return 1
    shell="$(to_shell_path "$candidate")"
    usable "$shell" || return 1
    windows="$(to_windows_path "$shell")"
    [ -n "$windows" ] || return 1
    printf '%s\n' "$windows"
}

is_windows_host || exit 0

# An explicit answer wins when it is usable -- but only then. A path a user typed, or one left over
# from another host, must not shadow a compiler that does exist.
if usable "${GPUI_FXC_PATH:-}" && accept "$GPUI_FXC_PATH"; then
    exit 0
fi

# `where.exe` is reachable from WSL through Windows interop and answers in Windows paths already.
if found="$(where.exe fxc.exe 2>/dev/null | tr -d '\r' | head -n 1)" && [ -n "$found" ]; then
    accept "$found" && exit 0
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
# `fxc` has no /Vn target, so any host-native compiler can compile the shaders; a machine with only
# an older SDK often has one architecture directory and not the other.
arches=("$target_arch")
for fallback in x64 x86 arm64; do
    [ "$fallback" = "$target_arch" ] || arches+=("$fallback")
done

# The SDK roots, in every spelling this host can see: the two environment variables the SDK and
# Visual Studio shells set, then the standard install locations, including their WSL spellings.
kits=()
add_kit() {
    [ -n "${1:-}" ] && kits+=("$1")
}
if [ -n "${WindowsSdkVerBinPath:-}" ]; then
    # Already `<root>/bin/<version>/<arch>/` -- the leaf is tried directly below.
    add_kit "${WindowsSdkVerBinPath%/}"
    add_kit "${WindowsSdkVerBinPath%\\}"
fi
if [ -n "${WindowsSdkDir:-}" ]; then
    add_kit "$(printf '%s' "${WindowsSdkDir}" | sed 's|[/\\]*$||')/bin"
fi
# `HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots` is where the SDK installer records its
# root; it is the only source that survives a non-default install drive.
for hive in 'HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots' 'HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots'; do
    if key="$(reg.exe query "$hive" /v KitsRoot10 2>/dev/null | tr -d '\r' | sed -n 's/.*REG_SZ[[:space:]]*//p' | head -n 1)" && [ -n "$key" ]; then
        add_kit "$(printf '%s' "$key" | sed 's|[/\\]*$||')/bin"
    fi
done
kits+=(
    "C:/Program Files (x86)/Windows Kits/10/bin"
    "C:/Program Files/Windows Kits/10/bin"
    "/mnt/c/Program Files (x86)/Windows Kits/10/bin"
    "/mnt/c/Program Files/Windows Kits/10/bin"
    "/cygdrive/c/Program Files (x86)/Windows Kits/10/bin"
    "/cygdrive/c/Program Files/Windows Kits/10/bin"
)

# `WindowsSdkVerBinPath` names the leaf directory, so it is tried as a complete answer first.
if [ -n "${WindowsSdkVerBinPath:-}" ]; then
    for arch in "${arches[@]}"; do
        for leaf in "${WindowsSdkVerBinPath%/}" "${WindowsSdkVerBinPath%\\}"; do
            accept "$leaf/$arch/fxc.exe" && exit 0
        done
    done
fi

for kits_root in "${kits[@]}"; do
    [ -d "$kits_root" ] || continue
    # Only the version directories: the same `bin` folder also holds `arm`, `arm64`, `x64` and `x86`
    # which are architectures and not SDK versions. Newest SDK first -- `sort -Vr` orders
    # `10.0.22621.0` after `10.0.26100.0`, which is what "latest installed" means here.
    versions="$(ls -1 "$kits_root" 2>/dev/null | grep -E '^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$' | sort -Vr || true)"
    for candidate in $versions; do
        for arch in "${arches[@]}"; do
            accept "$kits_root/$candidate/$arch/fxc.exe" && exit 0
        done
    done
done

exit 0
