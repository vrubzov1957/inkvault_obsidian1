#!/usr/bin/env bash
#
# Run InkVault with a backtrace enabled and everything it prints captured to a log file.
#
# Two modes, because they answer two different questions, and only one of them can produce a
# readable stack:
#
#   --local (default)  build a symbolised profile and run it. `profiling` keeps symbols
#                      (`debug = 1`, `strip = "none"`, `lto = false`), so a panic prints our own
#                      function names. This is the one to reach for when there is a crash to explain.
#
#   --package          run the binary inside the packaged artifact for this host:
#                        macOS    dist/InkVault.app/Contents/MacOS/inkvault   (--app PATH for
#                                 /Applications/InkVault.app)
#                        Windows  dist/windows-<arch>/InkVault/inkvault.exe
#                        Linux    dist/InkVault/inkvault
#                      This answers "does the artifact the reader actually runs still do it", which
#                      a local build cannot answer. The release profile sets `strip = "symbols"`, so
#                      the stack names system frames and `??` for ours: the log carries the panic
#                      *message* and raw addresses, not the functions. `--local` is the next step,
#                      not a repeat of this one.
#
# Platform note, Windows only. A non-debug build is a GUI-subsystem program there
# (`main.rs` sets `windows_subsystem = "windows"`), so it keeps no console and its stderr goes
# nowhere — including a panic. `--profile dev` keeps the console (debug assertions are on), which is
# the only way to read a backtrace on Windows from a terminal; the packaged binary writes its
# tracing output to the rolling `inkvault.log` instead.
#
# Usage:
#   scripts/run_backtrace.sh [--local | --package] [--profile NAME] [--app PATH] [--log PATH]
#                            [--no-build] [--dry-run] [-- ARGS...]
#
# Environment:
#   RUST_BACKTRACE        defaults to `full` here (the panic message plus every frame).
#   INKVAULT_LOG_DIR      where logs go; defaults to `tmp/` at the repository root (gitignored).

set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

die() {
    printf 'run-backtrace: %s\n' "$*" >&2
    exit 1
}

usage() {
    cat <<'USAGE'
usage: run_backtrace.sh [--local | --package] [--profile NAME] [--app PATH] [--log PATH]
                        [--no-build] [--dry-run] [-- ARGS...]

  --local            build a symbolised profile and run it. Default.
  --package          run the packaged artifact for this host (dist/InkVault.app on macOS).
  --profile NAME     cargo profile for --local: profiling (default) or dev.
                     On Windows only dev keeps a console, so it is the one that prints a backtrace.
  --app PATH         run the bundle/executable at PATH instead of the default artifact.
  --log PATH         write the log here instead of tmp/inkvault-backtrace-<utc>.log.
  --no-build         run the existing binary without building it.
  --dry-run          print what would be run and exit.
  --                 everything after this is passed to InkVault.

RUST_BACKTRACE defaults to full. INKVAULT_LOG_DIR moves the default log directory.
USAGE
}

mode="local"
profile="profiling"
app_path=""
log=""
build=1
dry_run=0
app_args=()

while [ "$#" -gt 0 ]; do
    case "$1" in
        --local) mode="local"; shift ;;
        --package) mode="package"; shift ;;
        --profile)
            [ "$#" -ge 2 ] || die "--profile needs a name"
            profile="$2"
            shift 2
            ;;
        --app)
            [ "$#" -ge 2 ] || die "--app needs a path"
            app_path="$2"
            mode="package"
            shift 2
            ;;
        --log)
            [ "$#" -ge 2 ] || die "--log needs a path"
            log="$2"
            shift 2
            ;;
        --no-build) build=0; shift ;;
        --dry-run) dry_run=1; shift ;;
        -h|--help) usage; exit 0 ;;
        --) shift; app_args=("$@"); break ;;
        *) app_args+=("$1"); shift ;;
    esac
done

host="$(uname -s)"
case "$host" in
    Darwin) os="macos" ;;
    Linux) os="linux" ;;
    MINGW*|MSYS*|CYGWIN*) os="windows" ;;
    *) die "unsupported host $host" ;;
esac

export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"

# One glob, no architecture table: if the packager ever renames the folder, exactly one match keeps
# this working, and several matches refuse rather than guess.
sole_match() {
    local label="$1"
    shift
    local found=()
    local candidate
    for candidate in "$@"; do
        [ -e "$candidate" ] && found+=("$candidate")
    done
    if [ "${#found[@]}" -eq 0 ]; then
        die "no $label found; build one first (see 'just package-current') or pass --app PATH"
    fi
    if [ "${#found[@]}" -gt 1 ]; then
        die "several $label found (${found[*]}); pass --app PATH to pick one"
    fi
    printf '%s\n' "${found[0]}"
}

if [ "$mode" = "package" ]; then
    if [ -n "$app_path" ]; then
        binary="$app_path"
        if [ -d "$binary" ]; then
            case "$os" in
                macos) binary="$binary/Contents/MacOS/inkvault" ;;
                windows) binary="$binary/inkvault.exe" ;;
                linux) binary="$binary/inkvault" ;;
            esac
        fi
    else
        case "$os" in
            macos)
                [ -d "dist/InkVault.app" ] || die "no dist/InkVault.app (build one with 'just app-macos', or pass --app /Applications/InkVault.app)"
                binary="dist/InkVault.app/Contents/MacOS/inkvault"
                ;;
            windows)
                binary="$(sole_match "packaged Windows artifact" dist/windows-*/InkVault/inkvault.exe)"
                ;;
            linux)
                binary="$(sole_match packaged Linux artifact dist/InkVault/inkvault)"
                ;;
        esac
    fi
    [ -x "$binary" ] || die "no executable at $binary"
else
    suffix=""
    [ "$os" = "windows" ] && suffix=".exe"
    binary="target/$profile/inkvault$suffix"
    if [ "$build" = "1" ]; then
        # Profiles are separate artifact sets: the first run after a build of another profile
        # recompiles the dependency graph. Saying so up front is kinder than looking like a hang.
        printf 'building the %s profile (the first run after another profile recompiles dependencies)\n' "$profile" >&2
        "$(bash ./scripts/cargo_toolchain.sh)" build -p inkvault-app --profile "$profile" --locked
    fi
    [ -x "$binary" ] || die "no $binary (drop --no-build, or let the build run)"
fi

# On Windows a non-debug build has no console at all, so a backtrace would be written to a stream
# nobody reads. Refusing to pretend is the whole point of this warning.
if [ "$os" = "windows" ] && [ "$mode" = "local" ] && [ "$profile" != "dev" ]; then
    printf 'note: the %s profile is a GUI-subsystem program on Windows and keeps no console.\n' "$profile" >&2
    printf '      Use --profile dev to read a backtrace in this terminal; the packaged build writes\n' >&2
    printf '      its tracing output to the rolling inkvault.log in the app local data directory.\n' >&2
fi

# A second copy fighting over the vault lock is a confusing way to spend an afternoon, and the
# failure it produces looks nothing like a crash.
if pgrep -f "MacOS/inkvault" >/dev/null 2>&1 || pgrep -f "profiling/inkvault" >/dev/null 2>&1; then
    printf 'note: another InkVault is already running; quit it first if this run cannot open the vault\n' >&2
fi

# State the symbol situation instead of letting a log full of ?? be read as "no stack".
if [ "$mode" = "package" ] && command -v nm >/dev/null 2>&1 && ! nm "$binary" 2>/dev/null | grep -q "inkvault"; then
    printf 'note: %s is stripped (release profile), so our frames will read as ??.\n' "$binary" >&2
    printf '      Confirm the shipped artifact still crashes here, then reproduce with\n' >&2
    printf '      "just run-backtrace", which builds a symbolised binary.\n' >&2
fi

log_dir="${INKVAULT_LOG_DIR:-tmp}"
if [ -z "$log" ]; then
    log="$log_dir/inkvault-backtrace-$(date -u +%Y%m%dT%H%M%SZ).log"
fi

if [ "$dry_run" = "1" ]; then
    printf 'would run: %s %s\n  RUST_BACKTRACE=%s\n  log -> %s\n' \
        "$binary" "${app_args[*]:-}" "$RUST_BACKTRACE" "$log"
    exit 0
fi

mkdir -p "$log_dir"
mkdir -p "$(dirname -- "$log")"

printf 'running %s\n  RUST_BACKTRACE=%s\n  log -> %s\n' "$binary" "$RUST_BACKTRACE" "$log" >&2

set +e
"$binary" ${app_args[@]+"${app_args[@]}"} 2>&1 | tee "$log"
status="${PIPESTATUS[0]}"
set -e

printf '\nrun-backtrace: exited %s; log kept at %s\n' "$status" "$log" >&2
if grep -q "panicked at" "$log"; then
    printf 'the panic line:\n' >&2
    grep -n -m1 -A2 "panicked at" "$log" >&2 || true
fi
exit "$status"
