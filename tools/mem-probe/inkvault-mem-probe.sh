#!/bin/bash
# InkVault memory probe — READ ONLY.
#
# Collects everything needed to classify a bloated InkVault process:
#   * RSS slope over time (is it still growing right now?)
#   * thread count (a leaked thread costs a stack + its allocations)
#   * vmmap region summary (MALLOC_* vs IOKit/IOSurface vs VM_ALLOCATE)
#   * malloc zone sizes (heap -s)
#   * file descriptor count
#   * app data layout (vault size, note count, cache dir sizes, crash logs)
#
# Nothing is written outside $OUT. The app is never signalled, never paused,
# never relaunched.
#
# Usage:
#   ./inkvault-mem-probe.sh                 # light half, ~5 min of sampling
#   ./inkvault-mem-probe.sh --samples 12 --interval 5
#   sudo ./inkvault-mem-probe.sh --deep     # adds vmmap/heap/leaks/sample
#   sudo ./inkvault-mem-probe.sh --deep --leaks   # also runs `leaks` (slow, freezes the app briefly)
#
# Output: ~/inkvault-mem-<timestamp>/ plus a .tar.gz of the same directory.

set -uo pipefail

BIN_PATH="/Applications/InkVault.app/Contents/MacOS/inkvault"
SAMPLES=30
INTERVAL=10
DEEP=0
RUN_LEAKS=0

while [ $# -gt 0 ]; do
  case "$1" in
    --deep) DEEP=1 ;;
    --deep-only) DEEP=1; SAMPLES=0 ;;
    --no-samples) SAMPLES=0 ;;
    --leaks) RUN_LEAKS=1 ;;
    --samples) SAMPLES="${2:-30}"; shift ;;
    --interval) INTERVAL="${2:-10}"; shift ;;
    --pid) FORCED_PID="${2:-}"; shift ;;
    -h|--help) sed -n '2,30p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

OUT="$HOME/inkvault-mem-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT"
SUMMARY="$OUT/00-summary.txt"

say() { printf '%s\n' "$*" | tee -a "$SUMMARY" >/dev/null; }
note() { printf '%s\n' "$*" | tee -a "$SUMMARY"; }

# ---------------------------------------------------------------- target ----
PID="${FORCED_PID:-}"
if [ -z "$PID" ]; then
  PID=$(pgrep -f "$BIN_PATH" 2>/dev/null | head -1)
fi
if [ -z "$PID" ]; then
  PID=$(ps -Ao pid,command 2>/dev/null | awk '/InkVault.app\/Contents\/MacOS\/inkvault/ && !/awk/ {print $1}' | head -1)
fi
if [ -z "$PID" ]; then
  note "InkVault is not running. Start it, wait for the bloat, then run this again."
  exit 1
fi

note "InkVault memory probe"
note "  date       : $(date)"
note "  host       : $(sw_vers -productVersion) $(uname -m)"
note "  pid        : $PID"
note "  euid       : $(id -u) ($(id -un))"
note "  output     : $OUT"
note ""

# ------------------------------------------------------------ ps / threads ---
{
  echo "## ps -p $PID"
  ps -o pid,ppid,rss,vsz,%cpu,%mem,etime,stat,comm -p "$PID"
  echo
  echo "## thread count"
  ps -M -p "$PID" 2>/dev/null | tail -n +2 | wc -l
  echo
  echo "## thread list (first 40)"
  ps -M -p "$PID" 2>/dev/null | head -40
} > "$OUT/01-process.txt" 2>&1
note "  rss        : $(ps -o rss= -p "$PID" | awk '{printf "%.1f MB", $1/1024}')"
note "  threads    : $(ps -M -p "$PID" 2>/dev/null | tail -n +2 | wc -l | tr -d ' ')"
note "  uptime     : $(ps -o etime= -p "$PID" | tr -d ' ')"

# ------------------------------------------------------------- fd / sockets --
{
  echo "## open file descriptor count"
  lsof -p "$PID" 2>/dev/null | wc -l
  echo
  echo "## fd types by kind"
  lsof -p "$PID" 2>/dev/null | awk 'NR>1 {print $5}' | sort | uniq -c | sort -rn
  echo
  echo "## listening sockets"
  lsof -a -p "$PID" -iTCP -sTCP:LISTEN 2>/dev/null
  echo
  echo "## biggest open files (by name, count of handles per directory)"
  lsof -p "$PID" 2>/dev/null | awk 'NR>1 && $5=="REG" {print $9}' | xargs -n1 dirname 2>/dev/null | sort | uniq -c | sort -rn | head -20
} > "$OUT/02-fds.txt" 2>&1
note "  fds        : $(lsof -p "$PID" 2>/dev/null | wc -l | tr -d ' ')"

# ------------------------------------------------------------ RSS sampling ---
if [ "$SAMPLES" -gt 0 ]; then
note ""
note "Sampling RSS ${SAMPLES}x${INTERVAL}s — leave the app alone while this runs."
printf 'iso_time\telapsed_s\trss_kb\tthreads\tfd_count\n' > "$OUT/03-rss-samples.tsv"
START_TS=$(date +%s)
i=1
while [ "$i" -le "$SAMPLES" ]; do
  NOW=$(date +%s)
  RSS=$(ps -o rss= -p "$PID" 2>/dev/null | tr -d ' ')
  if [ -z "$RSS" ]; then
    note "  process exited during sampling"
    break
  fi
  THR=$(ps -M -p "$PID" 2>/dev/null | tail -n +2 | wc -l | tr -d ' ')
  FDS=$(lsof -p "$PID" 2>/dev/null | wc -l | tr -d ' ')
  printf '%s\t%s\t%s\t%s\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$((NOW-START_TS))" "$RSS" "$THR" "$FDS" >> "$OUT/03-rss-samples.tsv"
  if [ "$i" -eq 1 ]; then FIRST_RSS=$RSS; fi
  LAST_RSS=$RSS
  LAST_THR=$THR
  i=$((i+1))
  [ "$i" -le "$SAMPLES" ] && sleep "$INTERVAL"
done

if [ -n "${FIRST_RSS:-}" ] && [ -n "${LAST_RSS:-}" ]; then
  note ""
  note "RSS slope:"
  note "  first      : $(awk -v v="$FIRST_RSS" 'BEGIN{printf "%.1f MB", v/1024}')"
  note "  last       : $(awk -v v="$LAST_RSS" 'BEGIN{printf "%.1f MB", v/1024}')"
  note "  delta      : $(awk -v a="$FIRST_RSS" -v b="$LAST_RSS" 'BEGIN{printf "%+.1f MB", (b-a)/1024}') over $((SAMPLES*INTERVAL))s"
  note "  projected  : $(awk -v a="$FIRST_RSS" -v b="$LAST_RSS" -v t=$((SAMPLES*INTERVAL)) 'BEGIN{ if (t>0) printf "%+.1f MB/hour", (b-a)/1024*3600/t; else print "n/a"}')"
fi
else
  echo "skipped (--samples 0)" > "$OUT/03-rss-samples.tsv"
  note ""
  note "RSS sampling skipped."
fi

# ------------------------------------------------------- deep: task ports ---
deep_try() {
  # deep_try <output-file> <label> <command...>
  local file="$1"; local label="$2"; shift 2
  {
    echo "## $label"
    echo "\$ $*"
    echo
  } >> "$file"
  # macOS ships no `timeout`; perl's alarm survives exec and is the portable stand-in.
  perl -e 'alarm shift; exec @ARGV' 300 "$@" >> "$file" 2>&1
  local rc=$?
  {
    echo
    echo "## exit status: $rc"
    [ "$rc" -ge 124 ] && echo "## (killed by the 300s alarm, or the tool is missing)"
    echo
  } >> "$file"
  return 0
}

if [ "$DEEP" -eq 1 ]; then
  if [ "$(id -u)" -ne 0 ]; then
    note ""
    note "Deep half needs root: re-run with sudo to get vmmap/heap/sample."
  fi

  note ""
  note "Collecting footprint / vmmap / heap / sample..."

  # footprint is the number Activity Monitor's "Memory" column shows: phys_footprint,
  # which counts GPU/IOSurface buffers and compressed pages that RSS hides.
  deep_try "$OUT/04-footprint.txt" "footprint" footprint -p "$PID"
  deep_try "$OUT/04b-vmmap-summary.txt" "vmmap --summary" vmmap -summary "$PID"
  deep_try "$OUT/05-heap-zones.txt" "heap -s" heap -s "$PID"
  deep_try "$OUT/06-sample.txt" "sample 2s" sample "$PID" 2 -file "$OUT/06-sample-raw.txt"

  if [ "$RUN_LEAKS" -eq 1 ]; then
    note "Running leaks (slow) — the app will freeze for up to a few minutes..."
    deep_try "$OUT/07-leaks.txt" "leaks" leaks "$PID"
  else
    echo "skipped (pass --leaks to enable; it freezes the app for minutes)" > "$OUT/07-leaks.txt"
  fi
else
  echo "skipped (pass --deep)" > "$OUT/04-footprint.txt"
  echo "skipped (pass --deep)" > "$OUT/04b-vmmap-summary.txt"
  echo "skipped (pass --deep)" > "$OUT/05-heap-zones.txt"
  echo "skipped (pass --deep)" > "$OUT/06-sample.txt"
  echo "skipped (pass --deep --leaks)" > "$OUT/07-leaks.txt"
fi

# ------------------------------------------------------------- vm / system --
{
  echo "## vm_stat"
  vm_stat
  echo
  echo "## swap"
  sysctl vm.swapusage
  echo
  echo "## physical memory"
  sysctl -n hw.memsize | awk '{printf "%.1f GB\n", $1/1024/1024/1024}'
  echo
  echo "## top 10 processes by RSS"
  ps -Ao pid,rss,comm -m 2>/dev/null | head -11
} > "$OUT/08-system.txt" 2>&1

# --------------------------------------------------------------- app data ---
APP_SUPPORT="$HOME/Library/Application Support/io.inkvault.InkVault"
APP_CACHE="$HOME/Library/Caches/io.inkvault.InkVault"
{
  echo "## bundle version"
  /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' \
    "/Applications/InkVault.app/Contents/Info.plist" 2>/dev/null
  /usr/libexec/PlistBuddy -c 'Print :CFBundleVersion' \
    "/Applications/InkVault.app/Contents/Info.plist" 2>/dev/null
  echo
  echo "## binary signature / entitlements (tells us if task_for_pid can ever work)"
  codesign -dv --entitlements - "$BIN_PATH" 2>&1 | head -40
  echo
  echo "## app support: $APP_SUPPORT"
  du -sh "$APP_SUPPORT" 2>/dev/null
  ls -la "$APP_SUPPORT" 2>/dev/null
  echo
  echo "## app cache: $APP_CACHE"
  du -sh "$APP_CACHE" 2>/dev/null
  ls -laR "$APP_CACHE" 2>/dev/null | head -60
  echo
  echo "## config dirs found"
  find "$HOME/Library" -maxdepth 4 -iname '*inkvault*' 2>/dev/null | head -40
  echo
  echo "## crash / hang reports"
  ls -la "$HOME/Library/Logs/DiagnosticReports" 2>/dev/null | grep -i inkvault | tail -20
  echo
  echo "## vaults + note volume (from session.json)"
  python3 - "$APP_SUPPORT" "$APP_CACHE" <<'PY' 2>&1
import json, os, sys, pathlib
roots = [pathlib.Path(p) for p in sys.argv[1:] if p]
found = False
for root in roots:
    for p in root.rglob("session.json"):
        found = True
        print(f"--- {p}")
        try:
            data = json.loads(p.read_text())
        except Exception as exc:
            print(f"    unreadable: {exc}")
            continue
        vaults = data.get("vaults") or data.get("recent_vaults") or []
        print(f"    keys: {sorted(data.keys())}")
        for v in vaults:
            path = v.get("path") if isinstance(v, dict) else v
            print(f"    vault: {path}")
            if isinstance(path, str) and os.path.isdir(path):
                total = 0
                count = 0
                biggest = []
                for dirpath, dirnames, filenames in os.walk(path):
                    dirnames[:] = [d for d in dirnames if d not in (".git", ".obsidian", "node_modules")]
                    for fn in filenames:
                        if fn.lower().endswith(".md"):
                            fp = os.path.join(dirpath, fn)
                            try:
                                size = os.path.getsize(fp)
                            except OSError:
                                continue
                            total += size
                            count += 1
                            biggest.append((size, fp))
                biggest.sort(reverse=True)
                print(f"      md files: {count}, total: {total/1024/1024:.1f} MB")
                for size, fp in biggest[:10]:
                    print(f"        {size/1024:8.1f} KB  {os.path.relpath(fp, path)}")
if not found:
    print("    no session.json found")
PY
} > "$OUT/09-app-data.txt" 2>&1

# ------------------------------------------------------------------ bundle --
tar -czf "$OUT.tar.gz" -C "$(dirname "$OUT")" "$(basename "$OUT")" 2>/dev/null

note ""
note "Done. Send me this archive:"
note "  $OUT.tar.gz"
note ""
note "Quick look right now:"
note "  cat \"$OUT/00-summary.txt\""
[ "$DEEP" -eq 1 ] && note "  cat \"$OUT/04-footprint.txt\""
[ "$DEEP" -eq 1 ] && note "  head -80 \"$OUT/04b-vmmap-summary.txt\""
[ "$DEEP" -eq 1 ] && note "  head -60 \"$OUT/05-heap-zones.txt\""
note "  cat \"$OUT/03-rss-samples.tsv\""
