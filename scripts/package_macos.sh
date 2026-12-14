#!/usr/bin/env bash
#
# Build, sign, verify and stage the macOS distribution artifacts for InkVault.
#
# This is the single implementation behind the `package-macos`, `dmg-macos`, `app-macos`
# and `verify-macos` recipes. It always works from the repository root, so it can be
# invoked from any working directory, locally or from CI.
#
# Everything it produces lands in one directory, `dist/` at the repository root, and it is
# produced there directly rather than staged there from somewhere else:
#
#   dist/InkVault.app                          runnable application bundle; always built,
#                                              because the disk image and the portable
#                                              archive are both made from it
#   dist/InkVault-<v>-macos-<arch>.dmg         disk image, written with `hdiutil` from that
#                                              verified bundle
#   dist/InkVault-macos-<arch>.zip             portable archive
#   dist/*.sha256                              sibling checksums
#   dist/INSTALL.txt                           install steps and the checksum commands
#
# `dist/` is also what a recipient is handed, so there is no second, renamed copy of the
# same artifact anywhere: the checksums next to each file describe the file a recipient
# actually opens. Earlier revisions built into `target/packages` and copied the results
# into a `target/dist/macos-<arch>/` hand-off folder, which meant every deliverable existed
# twice and the two copies could drift.
#
# Signing is opt-in and always happens *before* the disk image is built, so the copy inside the
# image is the artifact that was verified a moment earlier:
#
#   * no identity configured -> the bundle is signed ad-hoc, so the copy inside the DMG is
#                               sealed as well and INSTALL.txt explains the Gatekeeper steps
#                               the recipient has to take;
#   * identity configured    -> Developer ID signed with the hardened runtime and the
#                               entitlements in packager.json, and the DMG is notarized and
#                               stapled when notarization credentials are present.
#
#   INKVAULT_SIGNING_IDENTITY / APPLE_SIGNING_IDENTITY                    codesigning identity
#   APPLE_KEYCHAIN_PROFILE, or APPLE_ID + APPLE_PASSWORD + APPLE_TEAM_ID  notarization
#   INKVAULT_REQUIRE_NOTARIZATION=1  fail instead of warn when notarization is missing

set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

die() {
    printf 'package-macos: %s\n' "$*" >&2
    exit 1
}

have() {
    command -v "$1" >/dev/null 2>&1
}

# Pinned to the version `just bootstrap` installs and both release workflows use. The packaging
# behaviour this script depends on is version-specific -- the mandatory `name` in packager.json,
# the DMG key spelling, and the fact that signing has to happen before the disk image is built all
# come from cargo-packager 0.11.x -- so a different version is refused rather than silently
# producing a differently shaped bundle.
packager_version="0.11.8"

# The repository ships a Python 3 shim because the interpreter name differs per host.
py() {
    bash "$root/scripts/run-python.sh" "$@"
}

# Reads one field of the resolved packager configuration; empty when unset.
config_field() {
    py "$root/scripts/packager_config.py" --field "$1" 2>/dev/null || true
}

usage() {
    cat <<'USAGE'
usage: bash scripts/package_macos.sh [options]

  --formats <list>   what to deliver: "app", "dmg" or "app,dmg" (the default).
                     The bundle is always built, because the disk image is created from it.
  --verify-only      verify and re-check the artifacts that already exist in dist/;
                     nothing is rebuilt, signed or notarized
  --no-portable      skip the portable .zip archive
  --no-handoff       skip INSTALL.txt and the third-party notices in dist/
  -h, --help         show this help

Examples:

  just package-macos                       # .app + .dmg + zip + INSTALL.txt, all in dist/
  just dmg-macos                           # rebuild the disk image from a fresh signed bundle
  bash scripts/package_macos.sh --verify-only   # re-verify what is already in dist/

  INKVAULT_SIGNING_IDENTITY='Developer ID Application: Example (ABCDE12345)' \
  APPLE_KEYCHAIN_PROFILE='inkvault-notary' \
    just package-macos
USAGE
}

formats=""
verify_only=0
portable=1
handoff=1

while [ $# -gt 0 ]; do
    case "$1" in
        --formats)
            [ $# -ge 2 ] || die "--formats requires a value"
            formats="$2"
            shift 2
            ;;
        --formats=*)
            formats="${1#*=}"
            shift
            ;;
        --verify-only)
            verify_only=1
            shift
            ;;
        --no-portable)
            portable=0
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

[ "$(uname -s)" = "Darwin" ] || die "macOS packaging must run on a macOS host (found $(uname -s))"

# `--formats` names what this pipeline *delivers*. cargo-packager is only ever asked for the
# bundle, because the disk image is built here from that exact bundle (see the disk-image section),
# which is what guarantees the image embeds the artifact that was signed and verified. Asking the
# packager for a DMG instead would build a second, separate bundle for it.
requested_formats="${formats:-app,dmg}"
# The bundle is built unconditionally, so `want_app` only records that it was asked for; the
# behaviour that actually varies is whether a disk image is written (`want_dmg`). Requesting
# "dmg" therefore delivers a bundle too -- the image is built out of it.
want_app=0
want_dmg=0
saved_ifs="$IFS"
IFS=','
for entry in $requested_formats; do
    case "$entry" in
        app) want_app=1 ;;
        dmg) want_dmg=1 ;;
        '') ;;
        *) die "unknown format: $entry (expected app or dmg)" ;;
    esac
done
IFS="$saved_ifs"
if [ "$want_app" -eq 0 ] && [ "$want_dmg" -eq 0 ]; then
    die "--formats did not name a format (expected app or dmg)"
fi
# Forced, not inherited: a stray INKVAULT_FORMATS in the environment must not be able to make the
# packager build a disk image of its own -- and a DMG-only run would delete the bundle this script
# needs for the image and the portable archive.
export INKVAULT_FORMATS=app

arch="$(uname -m)"
version="$(py "$root/scripts/packager_config.py" --print-version)"
product_name="$(config_field productName)"

out_dir="$(config_field outDir)"
case "$out_dir" in
    /*) ;;
    *) out_dir="$root/$out_dir" ;;
esac

# A configured identity comes from INKVAULT_SIGNING_IDENTITY / APPLE_SIGNING_IDENTITY;
# "-" is codesign's ad-hoc identity and is treated as "not a Developer ID".
requested_identity="$(config_field macos.signingIdentity)"
# Set by the build step, read by the verification and hand-off steps, so `--verify-only`
# also needs it defined.
developer_id=""

# GitHub Actions renders an unset secret as an *empty string*, and cargo-packager starts notarytool
# when the credential variables exist rather than when they are non-empty. An ad-hoc build then dies
# in notarytool with "Team ID must be at least 3 characters" after the whole build (iteration 119).
# Remove the empty ones so "not configured" is the same thing here and in CI.
for credential in APPLE_ID APPLE_PASSWORD APPLE_TEAM_ID APPLE_KEYCHAIN_PROFILE; do
    if [ -z "${!credential:-}" ]; then
        unset "$credential"
    fi
done

notarization_configured=0
if [ -n "${APPLE_KEYCHAIN_PROFILE:-}" ] ||
    { [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ]; }; then
    notarization_configured=1
fi

notarize_and_staple() {
    local target="$1"
    if [ -n "${APPLE_KEYCHAIN_PROFILE:-}" ]; then
        xcrun notarytool submit "$target" --keychain-profile "$APPLE_KEYCHAIN_PROFILE" --wait
    elif [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ]; then
        xcrun notarytool submit "$target" \
            --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID" --wait
    else
        return 1
    fi
    xcrun stapler staple -v "$target"
}

# Describes how a bundle is actually signed, by asking codesign rather than trusting the
# environment, so `--verify-only` reports the truth about the artifact on disk.
signature_kind() {
    local info
    info="$(codesign -dv "$1" 2>&1 || true)"
    case "$info" in
        *"code object is not signed at all"*) printf 'unsigned' ;;
        *"Signature=adhoc"*) printf 'adhoc' ;;
        *"Authority=Developer ID Application"*) printf 'developer-id' ;;
        *"Authority="*) printf 'signed' ;;
        *) printf 'unknown' ;;
    esac
}

is_stapled() {
    xcrun stapler validate "$1" >/dev/null 2>&1
}

# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------

if [ "$verify_only" -eq 0 ]; then
    have cargo || die "cargo is not on PATH; install the toolchain pinned in rust-toolchain.toml"

    # Ask cargo for the subcommand instead of probing for a `cargo-packager` binary on PATH.
    # cargo resolves external subcommands through `$CARGO_HOME/bin` as well as through PATH, so
    # this finds a `cargo install`-ed packager even when `~/.cargo/bin` was never added to PATH --
    # the normal layout when PATH points straight at a rustup toolchain directory, and exactly the
    # setup a bare `command -v cargo-packager` check used to reject.
    cargo packager --version >/dev/null 2>&1 ||
        die "cargo-packager is not installed; run \`just bootstrap\` (installs $packager_version)"
    installed_packager_version="$(cargo packager --version)"
    installed_packager_version="${installed_packager_version##* }"
    if [ "$installed_packager_version" != "$packager_version" ]; then
        die "cargo-packager $packager_version is required, found ${installed_packager_version:-an unknown version}; run \`just bootstrap\`"
    fi

    # Keep the executable where packager.json says it is. A globally configured CARGO_TARGET_DIR
    # would otherwise move `target/release/inkvault` out from under `binariesDir`, and the packager
    # would fail to find the binary it is supposed to bundle.
    export CARGO_TARGET_DIR="$root/target"

    # Drop this product's previous artifacts so a stale bundle or disk image can never be
    # mistaken for the one that is about to be produced. Both spellings of the image name are
    # cleared: `InkVault_<v>_<arch>.dmg` is what an older revision wrote, and a leftover copy
    # would otherwise sit next to the current image looking like a second deliverable.
    rm -rf "$out_dir/$product_name.app"
    rm -f "$out_dir/$product_name"_[0-9]*.dmg "$out_dir/$product_name"_[0-9]*.dmg.sha256
    rm -f "$out_dir/$product_name"-[0-9]*.dmg "$out_dir/$product_name"-[0-9]*.dmg.sha256
    # `rw.<name>.dmg` is the read-write scratch image the old create-dmg path left behind when it
    # was interrupted. This script no longer produces one, but a stale copy from an earlier run
    # would still be picked up by a directory listing, so keep clearing it. `.dmg-root` is this
    # script's own staging folder, left behind if `hdiutil create` was interrupted.
    rm -f "$out_dir/rw.$product_name"*.dmg
    rm -rf "$out_dir/.dmg-root"
    rm -f "$out_dir/$product_name-macos-"*.zip "$out_dir/$product_name-macos-"*.zip.sha256

    # Before this layout change the artifacts were written to target/packages and copied into
    # target/dist/macos-<arch>/. Either tree left over from such a run still holds a full set of
    # deliverables, so both are removed rather than left behind as a competing copy of dist/.
    # Both only ever held packaging output, so they go wholesale. The `!=` guard is defensive: if
    # INKVAULT_OUT_DIR is ever pointed back inside target/, the cleanup must not delete the very
    # directory the build is about to write to.
    for legacy_out in "$root/target/packages" "$root/target/dist"; do
        if [ -d "$legacy_out" ] && [ "$legacy_out" != "$out_dir" ]; then
            rm -rf "$legacy_out"
            printf 'Removed the pre-dist packaging output in %s\n' "$legacy_out"
        fi
    done

    # The deployment target has to be exported for the `cargo build` that the config's
    # beforePackagingCommand runs, not only for the packager process itself.
    minimum_macos="$(config_field macos.minimumSystemVersion)"
    export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-$minimum_macos}"

    if [ -z "$requested_identity" ]; then
        if [ "$notarization_configured" -eq 1 ]; then
            # cargo-packager notarizes the bundle whenever an identity is set, and an
            # ad-hoc signature can never be notarized, so injecting one here would turn a
            # usable local build into a hard failure.
            printf 'Warning: notarization credentials are configured without a signing identity.\n' >&2
            printf '         Notarization requires a Developer ID signature; set INKVAULT_SIGNING_IDENTITY.\n' >&2
            printf '         The bundle and the disk image will be left unsigned.\n' >&2
        else
            # Ad-hoc is enough to seal the bundle, and doing it through the packager means
            # the copy embedded in the DMG is signed too.
            export INKVAULT_SIGNING_IDENTITY="-"
        fi
    fi

    effective_identity="$(config_field macos.signingIdentity)"
    if [ -n "$effective_identity" ] && [ "$effective_identity" != "-" ]; then
        developer_id="$effective_identity"
    fi

    if [ -n "$developer_id" ]; then
        printf 'Signing identity: %s\n' "$developer_id"
        if [ "$notarization_configured" -eq 0 ]; then
            printf 'Note: no notarization credentials found, the build will be signed but not notarized.\n' >&2
        fi
    elif [ "$effective_identity" = "-" ]; then
        printf 'No signing identity configured, producing an ad-hoc signed bundle.\n'
    fi

    # Stamp the build metadata the About panel reports. Manual `just package-macos` and CI both
    # go through here, so neither can leave the commit `unknown` or reuse yesterday's date on an
    # incremental build; explicit CI values win (see scripts/build_metadata.py).
    eval "$(py "$root/scripts/build_metadata.py" --export)"

    # Resolved as a JSON string on purpose: see the header of scripts/packager_config.py.
    resolved_config="$(py "$root/scripts/packager_config.py")"
    printf 'Packaging %s %s for macOS %s (deployment target %s)\n' \
        "$product_name" "$version" "$arch" "$MACOSX_DEPLOYMENT_TARGET"

    cargo packager --config "$resolved_config"
fi

# ---------------------------------------------------------------------------
# Locate the produced artifacts
# ---------------------------------------------------------------------------

app_path="$out_dir/$product_name.app"
if [ ! -d "$app_path" ]; then
    app_path=""
fi

# The name this script writes. It is the name a recipient sees, and it is chosen here rather than
# derived from cargo-packager's `InkVault_<v>_<arch>.dmg` spelling: the image is written by this
# script, and the version in the file name keeps two releases from colliding in dist/ and in a
# release upload. It is set before the image exists, so the build step can write straight to it;
# `--verify-only` may also be pointed at an image produced elsewhere, so that path falls back to
# whatever is present. `rw.*` is the scratch image the old create-dmg path left behind when it was
# interrupted, so it is never a deliverable.
dmg_path="$out_dir/${product_name}-${version}-macos-${arch}.dmg"
if [ "$verify_only" -eq 1 ] && [ ! -f "$dmg_path" ]; then
    dmg_path="$(find "$out_dir" -maxdepth 1 -type f -name '*.dmg' ! -name 'rw.*' -print -quit 2>/dev/null || true)"
fi
# A run that was neither asked for an image nor able to find one reports none.
if [ "$want_dmg" -eq 0 ] && [ ! -f "$dmg_path" ]; then
    dmg_path=""
fi

if [ -z "$app_path" ] && [ -z "$dmg_path" ]; then
    die "no $product_name.app and no .dmg found in $out_dir; run the packaging step first"
fi

# ---------------------------------------------------------------------------
# Verify the bundle
# ---------------------------------------------------------------------------

if [ -n "$app_path" ]; then
    printf 'Verifying the code signature of %s\n' "$app_path"
    if ! codesign --verify --deep --strict --verbose=2 "$app_path"; then
        die "$app_path is not validly signed; rebuild it with \`just package-macos\`"
    fi

    # Read from the artifact rather than from the environment, so `--verify-only` describes
    # what is actually on disk.
    app_kind="$(signature_kind "$app_path")"
    if [ "${INKVAULT_REQUIRE_NOTARIZATION:-0}" = "1" ]; then
        # A release must be a notarized Developer ID build, never an ad-hoc one.
        if [ "$app_kind" != "developer-id" ] || ! is_stapled "$app_path"; then
            die "notarization is required but the bundle is not a stapled Developer ID build ($app_kind)"
        fi
    elif [ "$app_kind" = "developer-id" ] && ! is_stapled "$app_path"; then
        printf 'Warning: %s is Developer ID signed but carries no stapled notarization ticket.\n' "$app_path" >&2
    fi

    printf 'Gatekeeper assessment: '
    if spctl --assess --type execute --verbose "$app_path" 2>&1; then
        printf 'Gatekeeper accepts the bundle.\n'
    else
        printf 'Gatekeeper rejects the bundle (expected without a notarized Developer ID build).\n' >&2
    fi
fi

# ---------------------------------------------------------------------------
# Build the disk image
# ---------------------------------------------------------------------------

# Written here, from the bundle that was verified immediately above, rather than by cargo-packager.
# cargo-packager delegates to the upstream `create-dmg` script, which mounts the image, drives
# Finder over AppleScript to place the icons, and unmounts it again. That path needs a Finder
# automation grant, and -- worse -- it leaves the volume mounted whenever any step fails. Every
# later run then dies in `hdiutil: couldn't unmount "disk5" - Resource busy`, and the failure is
# sticky, because the stale mount is precisely what blocks the retry. `hdiutil create -srcfolder`
# writes the image without mounting anything, so there is no volume to leak and no Finder
# dependency; the only thing given up is the scripted icon layout, which this build does not need.
create_dmg() {
    local app="$1" output="$2"
    local staging="$out_dir/.dmg-root"
    rm -rf "$staging"
    mkdir -p "$staging"
    # `ditto` preserves the bundle's extended attributes, which the signature relies on.
    ditto "$app" "$staging/$(basename -- "$app")"
    ln -s /Applications "$staging/Applications"
    rm -f "$output"
    hdiutil create \
        -volname "$product_name" \
        -srcfolder "$staging" \
        -ov \
        -format UDZO \
        "$output"
    rm -rf "$staging"
    hdiutil verify "$output" >/dev/null
}

if [ "$want_dmg" -eq 1 ] && [ "$verify_only" -eq 0 ]; then
    [ -n "$app_path" ] || die "cannot build a disk image without $product_name.app"
    printf 'Building %s\n' "$dmg_path"
    create_dmg "$app_path" "$dmg_path"
fi

# ---------------------------------------------------------------------------
# Notarize and verify the disk image
# ---------------------------------------------------------------------------

# cargo-packager notarizes the .app only. The DMG is what actually gets handed to a user,
# so it needs its own notarization and staple for a clean first launch.
dmg_stapled=0
if [ -n "$dmg_path" ]; then
    if [ "$verify_only" -eq 0 ] && [ -n "$developer_id" ] && [ "$notarization_configured" -eq 1 ]; then
        printf 'Notarizing %s\n' "$dmg_path"
        notarize_and_staple "$dmg_path"
    fi

    printf 'Verifying %s\n' "$dmg_path"
    hdiutil verify "$dmg_path" >/dev/null
    printf 'Disk image checksum is valid.\n'

    if is_stapled "$dmg_path"; then
        dmg_stapled=1
        printf 'Notarization ticket stapled to the disk image.\n'
    elif [ "${INKVAULT_REQUIRE_NOTARIZATION:-0}" = "1" ]; then
        die "notarization is required but the disk image is not stapled"
    fi
fi

# ---------------------------------------------------------------------------
# Portable archive
# ---------------------------------------------------------------------------

if [ "$portable" -eq 1 ] && [ "$verify_only" -eq 0 ] && [ -n "$app_path" ]; then
    py "$root/scripts/package_portable.py" --platform macos --app "$app_path" --out-dir "$out_dir"
fi

zip_path="$out_dir/$product_name-macos-$arch.zip"
if [ ! -f "$zip_path" ]; then
    zip_path=""
fi

# ---------------------------------------------------------------------------
# Checksums
# ---------------------------------------------------------------------------

checksum() {
    local target="$1"
    (cd "$(dirname -- "$target")" && shasum -a 256 "$(basename -- "$target")" >"$(basename -- "$target").sha256")
    printf '  checksum %s.sha256\n' "$target"
}

if [ -n "$dmg_path" ]; then
    checksum "$dmg_path"
fi
if [ -n "$zip_path" ]; then
    checksum "$zip_path"
fi

# ---------------------------------------------------------------------------
# Hand-off extras
# ---------------------------------------------------------------------------

# Nothing is staged or copied here. The deliverables are already in dist/ under the exact names a
# recipient uses, so this step only adds the two files that are written rather than built: the
# notes for whoever receives the build, and the third-party notices. Re-creating the directory
# would delete the bundle, image and archive that were just verified, and copying them under a
# second name is what used to make every artifact exist twice.
if [ "$handoff" -eq 1 ]; then
    if [ -f "$root/THIRD_PARTY_NOTICES.html" ]; then
        cp -p "$root/THIRD_PARTY_NOTICES.html" "$out_dir/"
    fi
    # BUSL-1.1 requires the licence to be displayed on every copy of the Licensed Work.
    cp -p "$root/LICENSE" "$out_dir/LICENSE"

    inspected="$app_path"
    if [ -z "$inspected" ]; then
        inspected="$dmg_path"
    fi
    kind="$(signature_kind "$inspected")"

    case "$kind" in
        developer-id)
            signature_note="This build is Developer ID signed."
            if [ "$dmg_stapled" -eq 1 ]; then
                signature_note="$signature_note It is notarized by Apple, so it launches normally."
            else
                signature_note="$signature_note It is not notarized, so the first launch needs \"Open\" from the context menu in Finder."
            fi
            ;;
        adhoc)
            signature_note="This build is ad-hoc signed and not notarized by Apple. macOS Gatekeeper
will refuse the first launch, which is expected."
            ;;
        *)
            signature_note="This build is not code signed. macOS Gatekeeper will refuse the first
launch, and it may report the app as damaged."
            ;;
    esac

    cat >"$out_dir/INSTALL.txt" <<TXT
$product_name $version - macOS $arch
Built $(date -u '+%Y-%m-%d %H:%M UTC')

$signature_note

Install
  1. Open $product_name-$version-macos-$arch.dmg.
  2. Drag $product_name into the Applications shortcut next to it.
  3. Launch it from /Applications.

If macOS refuses the first launch (ad-hoc or non-notarized build)
  * In Finder, control-click $product_name and choose "Open", then confirm "Open".
    Double-clicking is not enough the first time.
  * Only if macOS still reports the app as damaged, clear the quarantine flag:

      xattr -dr com.apple.quarantine /Applications/$product_name.app

Verify the download before opening it
  * Disk image:

      shasum -a 256 -c $product_name-$version-macos-$arch.dmg.sha256

  * Portable archive:

      shasum -a 256 -c $product_name-macos-$arch.zip.sha256

The .zip is a portable archive: it contains $product_name.app and runs from any folder
without an installer. The .dmg is the recommended way to hand the app over.

Licence
  $product_name is source-available under the Business Source License 1.1, converting to
  GPL-3.0-or-later on 2030-10-19. The complete terms are in LICENSE; third-party notices
  are in THIRD_PARTY_NOTICES.html.
TXT
fi

printf '\nDone.\n'
if [ -n "$app_path" ]; then
    printf '  bundle     %s (%s)\n' "$app_path" "$(signature_kind "$app_path")"
fi
if [ -n "$dmg_path" ]; then
    printf '  disk image %s\n' "$dmg_path"
fi
if [ -n "$zip_path" ]; then
    printf '  archive    %s\n' "$zip_path"
fi
