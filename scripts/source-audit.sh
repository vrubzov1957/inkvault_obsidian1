#!/usr/bin/env bash
set -euo pipefail

pass=0
fail=0

# --- Stripes: the guards run in parallel ------------------------------------
#
# The audit is ~900 guards and ~2700 searches. A search is one `git grep` process (~35 ms on this
# host, where the system `grep` is shimmed and costs 200 ms per call), so the run is dominated by
# process startup repeated serially: measured 115.8 s of checks for 119 s of wall clock, of which
# ~95 s is the searches themselves and the rest is one `bash -c` and two `date` forks per guard.
# Nothing in that profile gets faster by making any single guard smarter -- the cost is the
# *number* of processes -- so the guards are now spread over workers.
#
# Every guard only *reads* the repository (verified before this was written: the nine guards whose
# text mentions a write token mention it inside an assertion string), and the audit's own
# `GIT_OPTIONAL_LOCKS=0` guarantees it cannot even touch the index, so running them at once is
# safe. This process becomes the driver: it runs the preamble once, starts N copies of itself with
# INKVAULT_AUDIT_STRIPE set, and prints their results in the original guard order.
#
# A worker is the same script with a stripe: `check` skips every guard whose index is not in its
# stripe, and appends `index  status  ms  label` to a shared results file instead of printing.
# Nothing else changes, so a guard cannot behave differently under either mode -- and that is
# checked, not assumed: the parallel report is `diff`-identical to the serial one, 904 lines in the
# same order (iteration 84 §7).
#
# Measured here (8 cores, one run after another in a quiet window): 80.3 s at one worker, 28.2 s at
# four, 26.1 s at eight -- with 0.98, 3.41 and 4.50 cores busy and 1.00x, 1.22x and 1.48x the energy.
# Eight buys 8% over four because this host hands out ~4.2 cores; the earlier set taken at load
# average 53 was 119 / 51.5 / 44.8 s and the summed guard time rose 116 s -> 324 s, which is the
# workers queueing for CPU rather than serialising on a lock. Those numbers are load-dependent (the
# same `git grep` costs 13 ms quiet and 35 ms loaded), so compare runs taken in one sitting.
#
# Controls: INKVAULT_AUDIT_JOBS=N sets the worker count, INKVAULT_AUDIT_SERIAL=1 forces the old
# single-process behaviour (what to use when a guard is being debugged), INKVAULT_AUDIT_TIMING=0
# drops the two clock forks per guard.
audit_worker=0
audit_driver=0
audit_stripe_n=0
audit_stripe_k=0
if [[ -n "${INKVAULT_AUDIT_STRIPE:-}" ]]; then
  audit_worker=1
  audit_stripe_k="${INKVAULT_AUDIT_STRIPE%%/*}"
  audit_stripe_n="${INKVAULT_AUDIT_STRIPE##*/}"
  # A malformed stripe would make the modulo below a division by zero, which aborts the
  # worker and leaves the driver reporting missing guards. Refuse loudly instead.
  if [[ ! "$audit_stripe_k" =~ ^[0-9]+$ || ! "$audit_stripe_n" =~ ^[0-9]+$ ]] ||
    (( audit_stripe_n < 1 || audit_stripe_k >= audit_stripe_n )); then
    printf 'ERROR: INKVAULT_AUDIT_STRIPE must be <k>/<n> with 0 <= k < n, got %q\n' \
      "$INKVAULT_AUDIT_STRIPE" >&2
    exit 2
  fi
  if [[ -z "${INKVAULT_AUDIT_RESULTS:-}" ]]; then
    printf 'ERROR: INKVAULT_AUDIT_STRIPE needs INKVAULT_AUDIT_RESULTS to write into\n' >&2
    exit 2
  fi
fi
guard_seq=0
audit_results="${INKVAULT_AUDIT_RESULTS:-}"

# How many workers. `getconf _NPROCESSORS_ONLN` is the one CPU count that answers on both
# macOS and Linux without `nproc`/`sysctl` branching.
#
# The default is *half* the cores, capped at four, and that is a deliberate thermal choice rather
# than a throughput one. Eight workers on an eight-core laptop pin every core for the whole run: the
# wall clock drops, but the package temperature goes from ~70 °C to ~90 °C, because heat follows
# power and power follows the number of cores boosting at once. Four workers keep roughly 80% of the
# speedup and half the cores. `INKVAULT_AUDIT_JOBS=8` buys the rest back on a machine with headroom
# (a desktop, or a laptop on a desk with the fans audible); `INKVAULT_AUDIT_JOBS=1` is the coolest.
if [[ -n "${INKVAULT_AUDIT_JOBS:-}" ]]; then
  audit_jobs="$INKVAULT_AUDIT_JOBS"
else
  audit_jobs=$(getconf _NPROCESSORS_ONLN 2>/dev/null || printf '1')
  [[ "$audit_jobs" =~ ^[0-9]+$ ]] || audit_jobs=1
  audit_jobs=$(( (audit_jobs + 1) / 2 ))
  (( audit_jobs > 4 )) && audit_jobs=4
fi
# INKVAULT_AUDIT_SERIAL=1 is the escape hatch: one process, guards in file order, the way the
# audit behaved before stripes existed. It is what to reach for when a guard is being debugged.
if [[ -n "${INKVAULT_AUDIT_SERIAL:-}" ]]; then
  audit_jobs=1
fi
(( audit_jobs < 1 )) && audit_jobs=1
# The top-level process becomes the driver only when there is something to drive.
if (( ! audit_worker && audit_jobs > 1 )); then
  audit_driver=1
fi

# --- Stage timing -----------------------------------------------------------
#
# Why this exists: the audit used to take several minutes on a developer machine
# with idle CPU, which is the signature of I/O-bound work (walking a large tree)
# rather than of a slow CPU. There was no way to tell which guard was responsible,
# so every guard is now timed individually and the slowest ones are reported.
#
# The clock is `date +%s%N`. Bash's own `EPOCHREALTIME` is unavailable because the
# system bash on macOS is 3.2, and a single extra `date` fork per guard is noise
# next to the several greps each guard already spawns.
# Set INKVAULT_AUDIT_TIMING=0 to skip the per-guard clock reads entirely.
timing_enabled=${INKVAULT_AUDIT_TIMING:-1}
# A worker reports its own timings through the results file, so it must not leave a temp file
# behind: the driver removes only its own.
if (( audit_worker )); then
  timings_file=/dev/null
else
  timings_file=$(mktemp "${TMPDIR:-/tmp}/inkvault-audit-timings.XXXXXX")
fi
audit_start_ms=$(date +%s)
audit_start_ms=$((audit_start_ms * 1000))

now_ms() {
  local ns
  ns=$(date +%s%N)
  # Hosts without %N support return a literal trailing "N" instead of digits.
  if [[ "$ns" == *N ]]; then
    printf '%s' "$(( $(date +%s) * 1000 ))"
  else
    printf '%s' "$(( ns / 1000000 ))"
  fi
}

check() {
  local label="$1"
  shift
  # The driver runs no guard of its own: it starts the workers and merges what they report.
  if (( audit_driver )); then
    return 0
  fi
  guard_seq=$((guard_seq + 1))
  # Stripe membership is decided on the guard's position in the file, so the driver can put the
  # results back in that order and a guard keeps its identity whatever the stripe count.
  if (( audit_worker )) && (( (guard_seq - 1) % audit_stripe_n != audit_stripe_k )); then
    return 0
  fi
  local start_ms=0 end_ms=0 result=0
  # Two `date` forks per guard is ~1.5% of the run; skipped entirely when timing is off, in either
  # mode, so INKVAULT_AUDIT_TIMING=0 means what it says.
  if (( timing_enabled )); then
    start_ms=$(now_ms)
  fi
  "$@" || result=$?
  if (( timing_enabled )); then
    end_ms=$(now_ms)
  fi
  if (( audit_worker )); then
    # Buffered: the driver prints every result in file order once all workers are done, so the
    # report reads the same as a serial run.
    if (( result == 0 )); then
      printf '%d\tPASS\t%d\t%s\n' "$guard_seq" "$(( end_ms - start_ms ))" "$label" >>"$audit_results"
    else
      printf '%d\tFAIL\t%d\t%s\n' "$guard_seq" "$(( end_ms - start_ms ))" "$label" >>"$audit_results"
    fi
    return 0
  fi
  if (( result == 0 )); then
    printf 'PASS: %s\n' "$label"
    pass=$((pass + 1))
  else
    printf 'FAIL: %s\n' "$label"
    fail=$((fail + 1))
  fi
  if (( timing_enabled )); then
    printf '%s\t%s\n' "$(( end_ms - start_ms ))" "$label" >>"$timings_file"
  fi
}

not_grep() {
  local pattern="$1"
  shift
  ! search_q 0 "$pattern" "$@"
}

grep_q() {
  local pattern="$1"
  shift
  search_q 0 "$pattern" "$@"
}

# --- Git index lock hygiene --------------------------------------------------
#
# Every Git call in this audit is a read-only query, but Git still performs
# *optional* index refreshes for some of them, and an index refresh takes
# `.git/index.lock`. Where the process cannot unlink that lock again -- a
# restricted or brokered sandbox denies the unlink with EPERM -- the lock is left
# behind, and the next real write fails with:
#
#   fatal: Unable to create '.../.git/index.lock': File exists.
#   Another git process seems to be running in this repository, or the lock file
#   may be stale
#
# GIT_OPTIONAL_LOCKS=0 tells Git to skip those optional sub-operations entirely, so
# this audit cannot leave a lock behind no matter how it is sandboxed. Verified on a
# scratch repository: with the variable unset, `git status` rewrote `.git/index`
# (mtime changed, i.e. the lock was taken); with it set to 0 the index was untouched.
export GIT_OPTIONAL_LOCKS=0
export GIT_TERMINAL_PROMPT=0

# Every guard in this script asserts on the *text* of a source file, and those sources are UTF-8 (em
# dashes, typographic quotes, Cyrillic). Python opens a file with the locale's preferred encoding
# when no encoding is given, so on a Windows host -- where that is the active ANSI code page, cp1251
# on a Russian-locale machine -- `Path.read_text()` raises UnicodeDecodeError and the guard fails for
# a reason that has nothing to do with what it checks. UTF-8 mode makes the default encoding UTF-8
# process-wide, which is what every one of these guards already assumes, and it is a no-op on macOS.
export PYTHONUTF8=1

# The python guards were written against the single `window.rs` that iteration 68 split into a
# module directory, and they read its whole text before locating a function in it. Rather than
# rewrite 150-odd heredocs, `scripts/window_source.py` rebuilds that one text from the module's
# files, and this puts it on the import path. Only the audit's own heredocs set it.
export PYTHONPATH="scripts${PYTHONPATH:+:$PYTHONPATH}"

# Every one of the 219 python guards runs as `python3 -S -`, and that `-S` is worth more than it
# looks: on this host `python3 -c pass` costs 79 ms, of which 62 ms is `site` processing the
# interpreter's `.pth` files, and `python3 -S -c pass` costs 17 ms. Times 219 that is ~13 s of the
# run spent importing nothing. The guards import only the standard library (`pathlib`, `re`, `json`,
# `hashlib`, `tomllib`, `importlib.util`) and `window_source`, none of which needs `site`, and
# `PYTHONPATH` is on `sys.path` with or without it. Measured after the change: the report is
# byte-identical to the run before it.

# Surface a lock that is already there instead of letting a later staging/commit
# fail with a confusing message. Removal is opt-in, because deleting a lock while a
# real Git process holds it can corrupt the index.
git_index_lock=''
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git_index_lock=$(git rev-parse --git-path index.lock 2>/dev/null || true)
fi
if [[ -n "$git_index_lock" && -e "$git_index_lock" ]] && (( ! audit_worker )); then
  printf '\nWARNING: stale Git index lock present: %s\n' "$git_index_lock"
  printf '         Git writes (staging, commits) fail until it is gone.\n'
  printf '         This audit runs read-only queries with GIT_OPTIONAL_LOCKS=0 and does not create it.\n'
  printf '         If no Git process is running, remove it with:\n'
  printf '           rm -f %s\n' "$git_index_lock"
  if [[ -n "${INKVAULT_AUDIT_CLEAR_STALE_LOCK:-}" ]]; then
    rm -f "$git_index_lock" && printf '         Removed (INKVAULT_AUDIT_CLEAR_STALE_LOCK is set).\n'
  fi
  printf '\n'
fi


# --- Pick the faster file-search backend, once -------------------------------
#
# Reading a source file is not equally cheap everywhere. On this host a `grep` that
# goes through a brokered/shimmed binary measured ~270 ms per call on the largest
# source file, while `git grep` answered the same query in ~27 ms; on a host with a
# normal `grep` the order reverses, because `git grep` pays Git's own process
# startup. Hard-coding either choice would therefore make the audit slower for
# somebody.
#
# So both are timed once, on the window module, and the winner is used for the rest of the
# run. `git grep` also needs the path to be in the index, which is checked first so the fast
# path can never be selected for a tree where it cannot work.
#
# The path every guard searches is the window *directory*: iteration 68 split the 42k-line
# `window.rs` into a module of ~30 files and no guard names an individual one. The index
# check has to name a *file* though -- `git cat-file -e ':crates/app/src/ui/window'` answers
# `fatal: path '...' exists on disk, but not in the index` -- hence the two paths.
window_file='crates/app/src/ui/window'
window_probe_file='crates/app/src/ui/window/mod.rs'
git_grep_ok=0

bench_probe() {
  # bench_probe <iterations> <command...>  -> total milliseconds, exit status ignored
  local iterations="$1"
  shift
  local start end i=0
  start=$(date +%s%N)
  while (( i < iterations )); do
    "$@" >/dev/null 2>&1 || true
    i=$((i + 1))
  done
  end=$(date +%s%N)
  printf '%s' "$(( (end - start) / 1000000 ))"
}

if [[ -n "${INKVAULT_AUDIT_GIT_GREP:-}" ]]; then
  # A worker inherits the driver's verdict instead of paying for the benchmark again: the two
  # probes are three `grep -R` runs (~260 ms each here), which would cost more than a whole
  # stripe of guards.
  git_grep_ok="$INKVAULT_AUDIT_GIT_GREP"
elif git rev-parse --is-inside-work-tree >/dev/null 2>&1 &&
  git cat-file -e ":$window_probe_file" 2>/dev/null; then
  probes=3
  plain_probe_ms=$(bench_probe "$probes" grep -Rq "fn render_editor" "$window_file")
  git_probe_ms=$(bench_probe "$probes" git grep -q "fn render_editor" -- "$window_file")
  if (( git_probe_ms < plain_probe_ms )); then
    git_grep_ok=1
  fi
  printf 'SEARCH BACKEND: %s (grep=%dms git-grep=%dms over %d probes on %s)\n' \
    "$( (( git_grep_ok )) && printf 'git-grep' || printf 'grep' )" \
    "$plain_probe_ms" "$git_probe_ms" "$probes" "$window_file"
else
  printf 'SEARCH BACKEND: grep (not a Git work tree; index-backed search unavailable)\n'
fi

# --- Index-backed source search ----------------------------------------------
#
# Every search in this audit asserts something about tracked repository content, so
# it can be answered from the Git index instead of walking directories and
# re-reading files. Two costs disappear that way:
#
#   * `grep -R` opens every directory below the path. On this project's filesystem a
#     single directory read costs ~25 ms, so a recursive grep over `crates` spent
#     ~17 s merely enumerating directories.
#   * the window module is ~1.4 MB and is searched by ~670 guards, so re-reading it once
#     per guard dominated the whole run: ~270 ms per call against ~27 ms index-backed. The
#     guards name the module directory rather than any one file, so a guard keeps working
#     wherever the split put the item it asserts on.
#
# The backend itself is chosen once, by measurement, above; on a host where the
# system `grep` is the faster tool these helpers quietly use it instead. Exit code 1
# means "no match" and is passed through unchanged; anything above 1 means the
# backend failed (for example the path is not in the index) and only then does the
# helper fall back, so a guard can never fail merely because the fast path was
# unusable.
search_q() {
  # search_q <untracked:0|1> <ERE-pattern> <path>...
  local untracked="$1"
  shift
  local pattern="$1"
  shift
  # `\|` is a literal pipe in ERE and a BRE alternation in the guards that predate
  # this helper. Those few patterns keep using the exact tool they were written
  # against rather than being re-interpreted by a different regex engine.
  if [[ "$pattern" == *'\|'* ]]; then
    grep -RInE "$pattern" "$@" >/dev/null 2>&1
    return $?
  fi
  local rc=0
  if (( git_grep_ok )); then
    if (( untracked )); then
      git grep -qIE --untracked "$pattern" -- "$@" >/dev/null 2>&1
    else
      git grep -qIE "$pattern" -- "$@" >/dev/null 2>&1
    fi
    rc=$?
    if (( rc <= 1 )); then
      return $rc
    fi
  fi
  grep -RInE "$pattern" "$@" >/dev/null 2>&1
}

tree_grep_q() {
  local untracked=0
  if [[ "$1" == "-u" ]]; then
    untracked=1
    shift
  fi
  local pattern="$1"
  shift
  search_q "$untracked" "$pattern" "$@"
}

tree_not_grep_q() {
  local untracked=0
  if [[ "$1" == "-u" ]]; then
    untracked=1
    shift
  fi
  local pattern="$1"
  shift
  ! search_q "$untracked" "$pattern" "$@"
}

# Context-preserving search of one or more files, used by guards that pipe the result into a second
# grep. The shape is `gq [flags] <pattern> <path>...`: the pattern is the first argument that is not a
# flag, and every argument after it is a path.
#
# Splitting at the pattern — instead of assuming the *last* argument is the only path — is what lets a
# guard search two files at once. The single-path form this replaces handed the extra paths to `git
# grep` *before* the `--`, so git read them as revisions and printed
# `fatal: unable to resolve revision: <path>` for each of the 32 guards that search two files. Those
# guards still passed through the plain-grep fallback, which is why the noise never showed up in the
# pass/fail tally. For a one-path call this is byte-for-byte the same command as before.
gq() {
  local rc=0
  local args=("$@")
  local split=-1
  local i
  for (( i = 0; i < ${#args[@]}; i++ )); do
    if [[ "${args[$i]}" != -* ]]; then
      split=$i
      break
    fi
  done
  if (( split < 0 || split + 1 >= ${#args[@]} )); then
    return 2
  fi
  local pattern="${args[$split]}"
  local paths=("${args[@]:split+1}")
  if (( git_grep_ok )); then
    if (( split > 0 )); then
      git grep "${args[@]:0:split}" "$pattern" -- "${paths[@]}"
    else
      git grep "$pattern" -- "${paths[@]}"
    fi
    rc=$?
    # 141 is SIGPIPE: most callers pipe this into `grep -q`, which closes the pipe as soon
    # as it finds what it wanted. Against the old single 42k-line file the context output
    # always fit the pipe buffer, so this never surfaced; over the module directory the
    # consumer stops earlier and Git is killed mid-write. That is a *success* -- content was
    # produced and read -- not a backend failure, and treating it as one used to fall
    # through to a plain `grep` that only answers "Is a directory".
    if (( rc == 141 )); then
      return 0
    fi
    if (( rc <= 1 )); then
      return $rc
    fi
  fi
  # Recursive, because the paths may be the window module directory rather than one file.
  if (( split > 0 )); then
    grep -r "${args[@]:0:split}" "$pattern" "${paths[@]}"
  else
    grep -r "$pattern" "${paths[@]}"
  fi
}

# Number of matching lines under the given paths, summed across them. Guards were written
# against one file; against the window *module directory* `grep -c` prints `file:count` per
# file and the guard's arithmetic breaks, so the counts are added up instead.
#
# The regex dialect is a *basic* one, unlike `search_q`: these guards were written with a raw
# `grep -c`, where `(` is a literal and `\(` groups, and switching them to `-E` silently
# changes patterns like `\.h(rems(20.0 / 16.0))` (a group with no literal parens) and
# `sidebar_resize_owns_cursor()` (an empty group, counting call sites as well as the
# definition). Every converted guard reproduces its old count on the pre-split file exactly.
count_lines() {
  local pattern="$1"
  shift
  local lines
  if (( git_grep_ok )); then
    lines=$(git grep -hI "$pattern" -- "$@" 2>/dev/null | wc -l)
  else
    lines=$(grep -RhI "$pattern" "$@" 2>/dev/null | wc -l)
  fi
  printf '%s' "$(( lines ))"
}


# The checks below run inside `bash -c`, which starts a fresh shell. Exported
# functions are the one way to make these helpers reachable there without spawning
# an extra process or an auxiliary script, and `git_grep_ok` has to travel with them.
export -f search_q grep_q not_grep tree_grep_q tree_not_grep_q gq count_lines
export git_grep_ok

check "workspace manifest exists" test -f Cargo.toml
# The pin is a property, not a number: `rust-toolchain.toml` must name an exact `X.Y.Z`
# compiler (a floating `X.Y` is what let two machines build one commit with different
# compilers), and its `X.Y` must be the floor `Cargo.toml` declares (ADR-0179 decision 4).
# Asserting the literal instead is how this guard was left behind by the 1.99.1 bump.
check "toolchain pinned" bash -c '
  channel="$(sed -n "s/^channel = \"\(.*\)\"/\1/p" rust-toolchain.toml)"
  msrv="$(sed -n "s/^rust-version = \"\(.*\)\"/\1/p" Cargo.toml)"
  case "$channel" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "rust-toolchain.toml channel is not an exact X.Y.Z pin: ${channel:-<missing>}" >&2; exit 1 ;;
  esac
  test "${channel%.*}" = "$msrv" || {
    echo "toolchain $channel does not match the declared MSRV ${msrv:-<missing>}" >&2
    exit 1
  }
'
check "Cargo.lock committed (handbook Gate 0)" test -f Cargo.lock
check "generated target artifacts are ignored source, not repository content" bash -c '
  gq -Eq "^/?target/?$|^target/" .gitignore &&
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    ! git ls-files target | grep -q .
  else
    true
  fi
'
# `target/` holds tens of thousands of build artifacts and `.git/` holds the object
# database. Neither can contain a *nested* repository that this guard is about, and
# walking them made the whole audit I/O-bound: the unbounded form below measured
# 271 s on a warm tree, of which ~250 s was `target/` alone. They are pruned
# explicitly, the depth is bounded to the levels where a stray nested repo can
# actually appear, and `head -n 1` stops at the first hit instead of relying on the
# non-POSIX `-quit` primary.
check "no nested git directory" bash -c '
  ! find . -path ./target -prune -o -path ./.git -prune -o -maxdepth 4 -mindepth 2 -type d -name .git -print |
    head -n 1 | grep -q .
'
check "no source TODO/FIXME/unimplemented markers" tree_not_grep_q -u 'TODO|FIXME|todo!\(|unimplemented!\(' crates
check "vault operations re-exported" grep_q 'create_folder, create_note, move_to, move_to_trash, rename, validate_rename_stem' crates/core/src/vault/mod.rs
# The three reconcile entry points are one `pub use` statement, and rustfmt decides where its list
# wraps — a line-oriented grep here went red the first time the list crossed the width. The names are
# pinned one by one against whitespace-collapsed text instead, so the assertion survives a reflow and
# still fails if any of the three stops being re-exported.
check "reconcile APIs re-exported" bash -c 'python3 -S - <<"PYREC"
import re
from pathlib import Path

flat = re.sub(r"\s+", " ", Path("crates/core/src/vault/mod.rs").read_text(encoding="utf-8"))
for name in (
    "full_reconcile,",
    "full_reconcile_after_rename,",
    "reconcile_snapshot_after_known_rename,",
):
    assert name in flat, name + " is no longer re-exported from vault::mod"
PYREC'
check "watcher rename echo is normalized before external-delta handling" grep_q 'reconcile_snapshot_after_known_rename' crates/app/src/ui/window
check "Git rename preflight checks file history" bash -c 'gq -q "GitRequest::RenamePreflight" crates/app/src/ui/window && gq -q "pub enum RenameHistory" crates/app/src/git/command.rs && gq -q "fn preserves_history" crates/app/src/git/command.rs && gq -q "preserves_history()" crates/app/src/ui/window'
check "Git rename is serialized through git mv" grep_q 'move_command.args\(\["mv", "--"\]\)' crates/app/src/git/command.rs
check "Git history enables rename and copy detection" bash -c 'grep -q '"'"'"--find-renames"'"'"' crates/app/src/git/command.rs && grep -q '"'"'"--find-copies"'"'"' crates/app/src/git/command.rs'
check "search FTS schema carries relative path" grep_q 'file_name, title, rel_path, body' crates/search-index/src/schema.rs
check "search final-token body prefix is host generated and literal-safe" bash -c 'gq -q "literal_fts_query_with_options" crates/search-index/src/query.rs && gq -q "let prefix = format!" crates/search-index/src/query.rs && gq -q "branch in \`body\`" crates/search-index/src/query.rs'
check "query intelligence stays inside search-index" test -f crates/search-index/src/query_intelligence.rs
check "query correction uses FTS vocabulary instead of a second tokenizer" grep_q "fts5vocab\(main, 'notes_fts', 'col'\)" crates/search-index/src/vocab.rs
check "theme constants do not call non-const gpui::rgba" not_grep '^pub const .*gpui::rgba\(' crates/app/src/ui/shell.rs
check "shell colors are semantic theme handles" grep_q 'ThemeColorToken\(ThemeColorRole::Background\)' crates/app/src/ui/shell.rs
check "portable classic theme preserves reference editor color" grep_q '"background": "#1C2127FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference tab color" grep_q '"tab_bar.background": "#282C34FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference selection color" grep_q '"element.selected": "#272B2FFF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference pink accent" grep_q '"accent": "#FF82B2FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference blue accent" grep_q '"link": "#2F80F2FF"' crates/app/assets/themes/inkvault-classic.json
check "transparent custom titlebar enabled" grep_q 'appears_transparent: true' crates/app/src/bootstrap.rs
check "macOS traffic-light position explicit" grep_q 'traffic_light_position: Some\(' crates/app/src/bootstrap.rs
check "custom topbar is a native drag control area" grep_q 'window_control_area\(WindowControlArea::Drag\)' crates/app/src/ui/window
check "configured UI font is applied at window roots" grep_q 'font_family\(self\.settings\.ui_font_family\.clone\(\)\)|font_family\(ui_font_family\)' crates/app/src/ui/window
check "default UI font token is centralized" grep_q 'UI_FONT_FAMILY: &str = "PT Sans"' crates/app/src/ui/shell.rs
check "editor readable width uses an 83ch GPUI font metric" bash -c 'gq -q "EDITOR_READABLE_COLUMNS: f32 = 83.0" crates/app/src/ui/editor.rs && gq -q "ch_advance(editor_font_id" crates/app/src/ui/window && gq -q "readable_content_width(ch_advance)" crates/app/src/ui/window'
check "body text uses soft wrapping" grep_q '\.whitespace_normal\(\)' crates/app/src/ui/window
check "editor and fenced code use handbook soft-wrap semantics" bash -c 'test "$(count_lines "whitespace_normal()" crates/app/src/ui/window)" -ge 2'
check "editor uses GPUI ListState" grep_q 'editor_list: ListState' crates/app/src/ui/window
check "editor renders via GPUI list()" grep_q 'let editor_list = list\(' crates/app/src/ui/window
check "editor ListState remeasures changed rows" grep_q 'editor_list\.splice\(' crates/app/src/ui/window
check "event pump redraw is conditional" grep_q 'if workspace\.tick\(cx\)' crates/app/src/ui/window
check "visible new-note button uses direct entity listener" grep_q 'fn new_note_button' crates/app/src/ui/window
check "visible new-folder button uses direct entity listener" grep_q 'fn new_folder_button' crates/app/src/ui/window
check "new-note click invokes create flow directly" grep_q 'this\.spawn_create\(false\)' crates/app/src/ui/window
check "new-folder click invokes create flow directly" grep_q 'this\.spawn_create\(true\)' crates/app/src/ui/window
check "global create targets the vault root while context creation passes an explicit parent" bash -c 'gq -A8 "fn spawn_create" crates/app/src/ui/window | grep -q "spawn_create_with_parent(folder, None)" && gq -q "fn context_create_parent" crates/app/src/ui/window && gq -q "spawn_create_with_parent(false, note_parent.clone())" crates/app/src/ui/window && gq -q "spawn_create_with_parent(true, folder_parent.clone())" crates/app/src/ui/window'
check "context menu parent resolver exists without reviving global selected-folder creation" bash -c 'gq -q "fn context_create_parent" crates/app/src/ui/window && gq -A8 "fn spawn_create" crates/app/src/ui/window | grep -q "spawn_create_with_parent(folder, None)" && ! gq -q "pub fn create_parent" crates/app/src/models/vault_model.rs'
check "new item expands its parent folder" grep_q 'insert\(parent\.relative_path\.0\.to_string\(\)\)' crates/app/src/ui/window
check "create flow reconciles immediately after filesystem create" grep_q 'full_reconcile\(&root, &baseline\)' crates/app/src/ui/window
check "mock placeholder controls removed from workspace chrome" not_grep 'placeholder_(icon_)?button|not implemented yet|is deferred' crates/app/src/ui/window
check "initial index reports unreadable notes instead of silently returning zero" grep_q 'initial search indexing skipped unreadable note' crates/app/src/ui/window
check "external vault deltas drive incremental reindex" grep_q 'reindex_vault_deltas\(&deltas, hinted_paths, revalidate_loaded\)' crates/app/src/ui/window
check "inactive code-fence markers are hidden" grep_q 'inactive_code_fence_markers_are_hidden' crates/core/tests/display_map_golden.rs
check "focused code block reveals both fences" grep_q 'focusing_code_body_reveals_both_fences_without_unstyling_body' crates/core/tests/display_map_golden.rs
check "active heading keeps semantic block style" grep_q 'active_line_is_raw_source_without_losing_semantic_style' crates/core/tests/display_map_golden.rs
check "fenced code metadata reaches renderer" grep_q 'CodeBlockPart::OpeningFence' crates/app/src/ui/window
check "code block copy control writes clipboard" grep_q 'code-copy-' crates/app/src/ui/window
check "tab close controls use durable close contract" grep_q 'request_close_tab\(tab_id, cx\)' crates/app/src/ui/window
check "tab close waits for an in-flight save instead of queueing a conflicting duplicate" grep_q 'save_in_flight\.contains_key\(&document_id\)' crates/app/src/ui/window
check "tab close flushes edits made during an in-flight save" grep_q 'flush_latest = self\.pending_tab_close\.contains_key' crates/app/src/ui/window
check "conflict reload completes a pending close" grep_q 'close_pending_tabs_for_document\(document_id\)' crates/app/src/ui/window
check "stale pending close cannot close a flow that navigated elsewhere" grep_q 'still_points_to_document' crates/app/src/ui/window
check "rename command is keyboard-accessible" grep_q 'KeyBinding::new\("f2", RenameSelected' crates/app/src/keymap.rs
check "inline rename field renders a blinking caret" grep_q 'RenameSurface|clamp_char_boundary|caret = caret\.bg\(TEXT\)' crates/app/src/ui/window
check "rename caret is scoped to the initiating surface" grep_q 'edit\.surface == RenameSurface::(Tree|Header)' crates/app/src/ui/window
check "rename no longer uses focus outline geometry" not_grep 'tree-rename-|border_color\(LINK\).*rename' crates/app/src/ui/window
check "blur interactions commit rename instead of silently dropping it" grep_q 'rename_edit\.is_some\(\) && !.*commit_rename\(\)' crates/app/src/ui/window
check "unused set_editor_cursor helper removed" not_grep 'fn set_editor_cursor' crates/app/src/ui/window
check "known rename reconcile preserves file identity" grep_q 'full_reconcile_after_rename' crates/core/src/vault/reconcile.rs
check "note rename identity regression test exists" grep_q 'app_initiated_note_rename_preserves_file_identity_and_emits_rename_delta' crates/core/tests/vault_integration.rs
check "folder rename descendant identity regression test exists" grep_q 'app_initiated_folder_rename_preserves_descendant_identities' crates/core/tests/vault_integration.rs
check "search click preserves pending jump" bash -c 'gq -q "pub struct PendingSearchJump" crates/app/src/models/search_state.rs && gq -q "self.search.pending_jump = Some(PendingSearchJump {" crates/app/src/ui/window && gq -A4 "self.search.pending_jump = Some(PendingSearchJump {" crates/app/src/ui/window | grep -q "range_hint: hit.match_range"'
check "keyboard global-search activation preserves current match metadata" grep_q 'pending_jump = file_id\.map' crates/app/src/ui/window
check "search jump defers scrolling until list sync" grep_q 'pending_scroll_line' crates/app/src/models/editor_view_state.rs crates/app/src/ui/window
check "search jump chooses earliest current-source occurrence" grep_q 'locate_current_match_prefers_earliest_current_occurrence_across_terms' crates/search-index/tests/query_builder.rs
check "legacy glyph caret removed" not_grep 'CARET_GLYPH' crates/app/src/ui/editor_block.rs crates/app/src/ui/window
check "editor caret uses text layout position" grep_q 'position_for_index\(caret_byte\)' crates/app/src/ui/window
check "editor caret is one physical logical pixel wide" grep_q 'size\(px\(1\.0\), caret_layout\.line_height\(\)\)' crates/app/src/ui/window
check "inline code paragraph regression test exists" grep_q 'inline_code_does_not_turn_the_entire_paragraph_into_a_code_block' crates/app/src/ui/editor_block.rs
check "create note/folder reconcile regression test exists" grep_q 'create_note_and_folder_are_immediately_visible_after_reconcile_scan' crates/core/tests/vault_integration.rs
check "selected-folder create regression test exists" grep_q 'create_note_uses_the_selected_folder_as_parent' crates/core/tests/vault_integration.rs
check "Markdown note extension hidden in tab chrome" grep_q 'file_stem\(\)' crates/app/src/ui/tab_bar.rs
check "old full-document editor scroll container removed" not_grep 'editor-scroll.*overflow_y_scroll' crates/app/src/ui/window
check "boot-fix3 dead path warning is addressed" grep_q 'Failed to open \{\}: \{message\}' crates/app/src/ui/window
check "old unused VaultModel path_item helper removed" not_grep 'pub fn path_item' crates/app/src/models/vault_model.rs
check "embedded GPUI asset source is installed" bash -c 'gq -q "Application::new()" crates/app/src/main.rs && gq -q "with_assets(assets::Assets)" crates/app/src/main.rs'
check "SVG icon asset source exists" grep_q 'impl AssetSource for Assets' crates/app/src/assets.rs
# `Assets::load` is a whitelist match, and GPUI treats a miss as "draw nothing": `SvgRenderer::render`
# returns `Ok(None)` for an unregistered path and `paint_svg` returns early without painting or
# logging. Iteration 41 therefore shipped five icons whose constants and SVG files existed but whose
# arms were never added here, and every one of them rendered as a blank box in the UI. This guard is
# the structural half of the fix; `assets::tests::every_declared_icon_resolves_through_the_asset_source`
# is the fast in-process half.
check "every bundled icon asset is registered by the asset source" bash -c '
  missing=""
  for f in crates/app/assets/icons/*.svg; do
    n=${f##*/}
    gq -q "icons/$n" crates/app/src/assets.rs || missing="$missing $n"
  done
  if [[ -n "$missing" ]]; then
    printf "unregistered icon assets:%s\n" "$missing" >&2
    exit 1
  fi
'
check "top/tab/sidebar controls use SVG icon helper" grep_q 'icons::icon\(' crates/app/src/ui/window
check "tab labels are clipped with ellipsis" grep_q 'text_ellipsis\(\)' crates/app/src/ui/window
check "tabs synchronize the tree selection" grep_q 'self\.vault\.selected_node = self\.vault\.active_file\(\)' crates/app/src/ui/window
check "tree row style has one cached source of truth" bash -c 'gq -q "let active_file = self.vault.active_file();" crates/app/src/ui/window && gq -q "let active = active_file == Some(id);" crates/app/src/ui/window'
check "tree rows have explicit vertical centering" grep_q '\.items_center\(\)' crates/app/src/ui/window
check "tree chrome matches Obsidian-style disclosure-only rows" bash -c '! gq -q "kind_icon" crates/app/src/ui/window && gq -q "tree-disclosure-placeholder" crates/app/src/ui/window'
check "tree folder disclosure is independent from row click" grep_q 'tree-disclosure-' crates/app/src/ui/window
check "tree double click enters rename or expands folder" grep_q 'fn on_tree_double_click' crates/app/src/ui/window
check "tree left mouse dispatch separates single and double click without trailing on_click" bash -c 'gq -q "event.click_count >= 2" crates/app/src/ui/window && ! gq -q "on_click(cx.listener(move |this, _, window, cx| this.on_tree_click" crates/app/src/ui/window'
check "editor title enters header-scoped inline rename" grep_q 'begin_rename_on\(file_id, RenameSurface::Header\)' crates/app/src/ui/window
check "pointer hit test uses GPUI shaped layout" grep_q 'index_for_position\(position\)' crates/app/src/ui/window
check "pointer hit test maps visible text back to Markdown source" grep_q 'visible_byte_to_source\(block, visible\)' crates/app/src/ui/window
check "mouse drag selection has a source anchor" grep_q 'mouse_selection_anchor: Option<SourceOffset>' crates/app/src/ui/window
check "mouse move extends editor selection" grep_q 'extend_editor_selection' crates/app/src/ui/window
check "editor context menu exists" grep_q 'ContextMenuTarget::Editor' crates/app/src/ui/window
check "editor context menu exposes clipboard actions" grep_q 'context-(cut|copy|paste|select-all)' crates/app/src/ui/window
check "clipboard shortcuts remain cross-platform" grep_q 'KeyBinding::new\("ctrl-c", Copy' crates/app/src/keymap.rs
check "code copy gives transient feedback" grep_q 'show_notice\(tr\("Code copied"\)\)' crates/app/src/ui/window
check "fenced code blank-line regression test exists" grep_q 'fenced_code_keeps_blank_lines_in_one_block_and_propagates_language' crates/core/tests/display_map_golden.rs
check "fenced code close-marker regression test exists" grep_q 'fenced_code_only_closes_with_matching_marker_and_sufficient_width' crates/core/tests/display_map_golden.rs
check "fenced code accepts indented fences while rejecting invalid backtick info" grep_q 'fenced_code_accepts_indented_fences_but_rejects_backticks_in_info_string' crates/core/tests/display_map_golden.rs
check "global search has a back-to-tree control" grep_q 'search-back-to-tree' crates/app/src/ui/window
check "display map propagates code language metadata" grep_q 'code_language: Option<String>' crates/core/src/display_map/model.rs
check "syntax highlighter uses existing regex workspace dependency" grep_q 'regex\.workspace = true' crates/app/Cargo.toml
check "app lock entry contains regex" bash -c "awk '/name = \\\"inkvault-app\\\"/{f=1} f&&/name = /&&NR>1&&seen{exit} f{print; seen=1}' Cargo.lock | grep -q '\\\"regex\\\"'"
check "syntax highlight aliases are tested" grep_q 'language_aliases_are_normalized' crates/app/src/ui/syntax.rs
check "syntax highlight spans are non-overlapping" grep_q 'rust_highlights_keywords_strings_numbers_and_comments_without_overlap' crates/app/src/ui/syntax.rs
check "selection and syntax compose into non-overlapping GPUI highlights" grep_q 'syntax_highlights_form_a_non_overlapping_partition' crates/app/src/ui/editor_block.rs
check "reader decorations never change the shaped run set" bash -c 'gq -q "decorations_do_not_change_the_shaped_run_set" crates/app/src/ui/editor_block.rs && gq -q "decorated.highlights, bare.highlights" crates/app/src/ui/editor_block.rs'
check "collapsed replacement hit testing is source-addressable" grep_q 'replacement_hit_maps_to_nearest_replaced_source_edge' crates/core/src/display_map/hit_test.rs
check "hidden display runs do not consume hit-test width" grep_q 'hidden_run_does_not_consume_visible_bytes' crates/core/src/display_map/hit_test.rs

check "navigation tabs have stable flow IDs and per-flow history" grep_q 'struct NavigationTab|pub back: Vec<FileId>|pub forward: Vec<FileId>' crates/app/src/models/vault_model.rs
check "normal navigation replaces current flow instead of opening a tab" bash -c 'gq -q "NavigationDisposition::CurrentTab" crates/app/src/ui/window && gq -q "self.vault.navigate_active(file_id)" crates/app/src/ui/window'
check "explicit tree context action is the only new-tab entry point" grep_q 'context-open-new-tab|NavigationDisposition::NewTab' crates/app/src/ui/window
check "tab-strip plus/new-tab mock removed" not_grep 'tab-add|new-tab-button|icons::PLUS' crates/app/src/ui/window
check "back and forward editor controls route through flow history" bash -c 'gq -q "editor-back" crates/app/src/ui/window && gq -q "editor-forward" crates/app/src/ui/window && gq -q "navigate_history(back)" crates/app/src/ui/window'
check "session persists navigation flows by path" grep_q 'tab_flows: Vec<SessionTab>|active_tab_index' crates/core/src/session.rs
check "navigation histories are bounded" grep_q 'NAVIGATION_HISTORY_LIMIT: usize = 100' crates/app/src/models/vault_model.rs
check "unreferenced clean documents are pruned after bounded-history eviction" grep_q 'prune_unreferenced_clean_documents' crates/app/src/models/vault_model.rs crates/app/src/ui/window
check "session view-state LRU is bounded to 200" grep_q 'RECENT_FILE_VIEW_LIMIT: usize = 200' crates/core/src/session.rs
check "newer session schema is protected from overwrite" grep_q 'newer_session_schema_is_not_overwritten_by_an_older_binary' crates/core/src/session.rs
check "session writes coalesce for one second" grep_q 'SESSION_WRITE_DELAY: Duration = Duration::from_secs\(1\)' crates/app/src/ui/window
check "session writes skip unchanged snapshots" grep_q 'self\.vault\.session != self\.last_persisted_session' crates/app/src/ui/window
check "session writes run off the foreground thread" grep_q 'session_write_thread = Some\(thread::spawn' crates/app/src/ui/window
check "clean shutdown performs final session flush" grep_q 'impl Drop for WorkspaceWindow' crates/app/src/ui/window
check "scroll restore uses exact GPUI ListOffset" grep_q 'scroll_to\(ListOffset' crates/app/src/ui/window
# Iteration 57: the single floating scroll-to-top control became a page-up/page-down pair. An ordinary
# click turns one *animated* page (the PageUp/PageDown distance), Shift+click jumps to the very top or
# bottom, and each half dims when its own move is no longer possible. The guard extracts every function
# body involved -- the pair, the control, the step, the target, the overlap metric, the remembered page
# history and the enabled test -- so it pins the wiring and the page measurement, not the presence of a
# few names. A page is a *screen distance in pixels*, and it is measured as a content distance from the
# reader: the step is taken from the block the reader is scrolled to, and the frame supplies only the
# block tops. That is what makes a turn cover the same distance whether or not the frame is older than
# the reader position -- and it routinely is, because the rows are captured during one render and read on
# a later turn. It also refuses `scroll_by` in the step: that is the measured-height space, which cannot
# express a page while the virtual list has only laid out the viewport plus its overdraw.
check "the editor page controls turn one animated page and jump to the edge on shift" bash -c 'python3 -S - <<"PY57A"
from pathlib import Path
s = __import__("window_source").text()
def body(name):
    start = s.index("fn " + name + "(")
    rest = s[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = s[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
def toplevel(name):
    start = s.index("fn " + name + "(")
    return s[start:s.index("\n}\n", start) + 3]
pair = body("render_editor_page_controls")
assert pair.count("self.page_control(") == 2, pair
assert "let (up_enabled, down_enabled) = self.editor_page_controls_enabled();" in pair, pair
assert "self.page_control(\"editor-page-up\", true, up_enabled, cx)" in pair, pair
assert "self.page_control(\"editor-page-down\", false, down_enabled, cx)" in pair, pair
control = body("page_control")
assert "enabled: bool" in control, control
assert ".when(enabled," in control, control
assert "if enabled { ICON } else { ICON_MUTED }" in control, control
assert "event.modifiers().shift" in control, control
assert "this.scroll_editor_to_top(cx)" in control, control
assert "this.scroll_editor_to_bottom(cx)" in control, control
assert "this.page_editor_viewport(if up { -1.0 } else { 1.0 }, cx)" in control, control
step = body("page_editor_viewport")
assert "self.editor_page_target(direction, viewport)" in step, step
assert "self.record_editor_page_target(direction, target, viewport)" in step, step
assert "self.request_animated_editor_scroll_to_offset(target, path)" in step, step
assert "self.start_pending_editor_scroll_tween(cx)" in step, step
assert "self.editor_page_turn = EditorPageTurn::Travelling;" in step, step
# The path is built *before* the history is recorded, and the order is load-bearing: a page up reads
# both the position it is returning to and the span of the turn that left it, and recording this turn
# is what pops that position off the stack. Reading it afterwards builds the return path out of the
# wrong entry, which is a page up that starts somewhere other than where the reader is.
assert "let path = self.editor_page_path(direction, viewport);" in step, step
assert step.index("let path = self.editor_page_path(direction, viewport);") < step.index(
    "self.record_editor_page_target(direction, target, viewport);"
), step
# A page step is a distance the reader can see, and the only place that distance exists is the row
# geometry the frame painted. Asking the list to scroll *by* pixels asks a question whose answer
# depends on which items happen to have been measured, which is the defect this replaces.
assert "scroll_by" not in step, step
# The overlap is a named count of *lines*, and the step is one viewport less it. Lines, not items and
# not source lines: a block is a heading one moment and a four-line paragraph the next, so an overlap
# counted in blocks is a different distance on every page.
assert "const PAGE_SCROLL_OVERLAP_LINES: f32 = 2.0;" in s, "the page overlap is a named constant"
overlap = body("editor_page_overlap_px")
assert "PAGE_SCROLL_OVERLAP_LINES * self.editor_page_row_height()" in overlap, overlap
row_height = body("editor_page_row_height")
# The overlap is measured from the frame whenever there is one: in edit mode every textual row is laid
# out with body metrics, so the most common painted item height *is* one line of text, and two of them is
# two lines the reader can actually count. The constant metric is an estimate -- it has to guess the
# relationship between the configured font size, the font scale the rows are laid out with and the UI
# zoom -- and any disagreement between those three shows up as an overlap that is visibly not two lines.
assert "self.editor_measured_row_height()" in row_height, row_height
assert "self.editor_page_metric_row_height()" in row_height, row_height
metric_row = body("editor_page_metric_row_height")
assert "EDITOR_SCROLL_FALLBACK_ROW_HEIGHT * scale * self.app.settings.ui_zoom" in metric_row, metric_row
assert ".max(18.0)" in metric_row, metric_row
assert "editor_measured_row_height" not in metric_row, metric_row
measured = body("editor_measured_row_height")
# The mode, not the mean: a document mixes body rows with headings and code, and the mean of that mix is
# not a line height. Bucketed to half a pixel so sub-pixel differences cannot split the vote.
assert "row.bounds.size.height" in measured, measured
assert "max_by_key" in measured, measured
target_y = toplevel("editor_page_target_y")
# One viewport less the overlap, and no step at all when the overlap would swallow the viewport.
assert "viewport_height - overlap_px > 1.0" in target_y, target_y
assert "viewport_bottom - overlap_px" in target_y, target_y
target = body("editor_page_target")
# Down is measured from the frame; up is remembered, and only falls back to the line metric when the
# history no longer describes where the reader is.
assert "self.editor_page_down_target(viewport)" in target, target
assert "self.editor_page_metric_target(direction)" in target, target
assert "self.editor_page_remembered_target()" in target, target
# The document end is the one place a page down has nothing to do: the list answers a request past it
# by clamping rather than by moving, so the control has to go dim instead of pushing a page that goes
# nowhere.
assert "editor_scrollbar_observed_units(item_count)" in target, target
assert "|(_, _, at_bottom)| at_bottom" in target, target
down = body("editor_page_down_target")
assert "let target_y = editor_page_target_y(" in down, down
assert "self.editor_page_overlap_px()," in down, down
assert (
    "        let target = editor_page_offset_for_y(\n"
    "            &rows,\n"
    "            item_count,\n"
    "            viewport_top,\n"
    "            viewport_bottom,\n"
    "            target_y,\n"
    "            current,\n"
    "        )?;"
) in down, down
# The step is a *content* distance and it is measured from the reader, not from the frame. Every row top
# is rebased on the first painted row, which cancels the frame own scroll position out of the answer, and
# the reader position is then read off the row for the block the list is scrolled to. Comparing the
# target y against the row tops in window coordinates instead -- `if top <= target_y` with `target_y`
# used as given -- leaves `content(frame) + step`: a page measured from wherever the frame was captured.
# A frame one animated frame behind then lands short, and a frame a whole turn behind names the position
# the reader is already at, which is no move at all and sends the turn to the line metric instead.
offset_for_y = toplevel("editor_page_offset_for_y")
assert "target_y < viewport_top - 0.5 || target_y > viewport_bottom + 0.5" in offset_for_y, offset_for_y
assert "let rel = |row: &EditorPointerRowLayout| f32::from(row.bounds.origin.y) - base_top;" in offset_for_y, offset_for_y
assert "let reader = rel(witness) + f32::from(current.offset_in_item);" in offset_for_y, offset_for_y
assert "let target = reader + (target_y - viewport_top);" in offset_for_y, offset_for_y
assert "item_ix: anchor.block_index," in offset_for_y, offset_for_y
assert "offset_in_item: px((target - rel(anchor)).max(0.0))" in offset_for_y, offset_for_y
# The frame is asked about the block the list is scrolled to, and a frame that cannot answer is refused
# rather than approximated: the page is measured *from* the reader, so without that row there is nothing
# to measure from.
assert "row.block_index == current.item_ix && row.block_index < item_count" in offset_for_y, offset_for_y
# A page down never switches mechanism. Gating the measured path on the frame being current made a turn
# that arrived with the list already a block further on -- which is what an animated turn produces, since
# it scrolls every 14 ms while frames land every ~16.7 ms -- fall through to the block-boundary line
# metric. Two consecutive turns then moved by different distances, which is the reported drift.
assert "editor_page_pointer_rows_are_current" not in target, target
assert "editor_pointer_rows_are_current" not in target, target
# Reversibility is a *remembered position*, not a recomputed one: the page up target is above the
# viewport, so the list has never painted it and no arithmetic over the current frame can name it.
assert "editor_page_anchors: Vec<ListOffset>," in s, "the page history is a stack of positions"
remembered = body("editor_page_remembered_target")
assert "self.editor_page_anchor_is_current()" in remembered, remembered
assert ".checked_sub(2)" in remembered, remembered
record = body("record_editor_page_target")
# The down branch records where the reader was -- once, and only when the stack was empty -- and then
# where they are going. The *sequence* is the assertion, not the presence of a push: the else branch
# pushes a target too, so a bare `push(target)` check is satisfied by it and would not notice the down
# branch recording the position it is leaving, which is a page up that returns to nowhere.
assert (
    "                self.editor_page_anchors.push(current);\n"
    "            }\n"
    "            self.editor_page_anchors.push(target);"
) in record, record
assert "self.editor_page_anchors.pop();" in record, record
assert "self.editor_page_history_is_stale(geometry)" in record, record
# The staleness key is the *settings-derived* row height, never the measured one. A height read from
# the frame changes with which blocks happen to be painted, so a history keyed on it can decide it is
# stale while the reader sits perfectly still, throw the remembered page positions away, and send the
# next page up to a block boundary computed by the line metric -- a turn that moves by a different
# distance than the one before it, which is indistinguishable from drift.
assert "self.editor_page_metric_row_height()," in record, record
assert "self.editor_page_row_height()," not in record, record
# A turn in flight owns the position: the list is between the position the history records and the one
# it was asked for, so the two disagreeing mid-animation means the animation is mid-frame, not that the
# reader went somewhere. Clearing on it would rebuild the history out of a position the reader was never
# shown, and the page up that follows would return to it -- a jump to nowhere.
assert (
    "            if self.editor_page_turn == EditorPageTurn::Idle\n"
    "                && !self.editor_page_anchors.is_empty()\n"
    "                && !self.editor_page_anchor_is_current()"
) in record, record
# A scroll_to is a request: near the end of a document the list rewrites it to the last full
# screenful, so the history settles against the position the list actually laid out at.
settle = body("settle_editor_page_history")
assert "EditorPageTurn::Landed" in settle, settle
assert "*last = current;" in settle, settle
assert "self.settle_editor_page_history()" in body("tick"), "the pump settles the page history"
# The animation is the travel and the request is the arrival: the interpolated frames land on a line,
# the last frame lands on the pixel offset the page turn asked for.
tween = body("start_pending_editor_scroll_tween")
assert "if step == frames" in tween, tween
assert "&& let Some(landing) = request.landing" in tween, tween
assert "workspace.scroll_editor_to_list_offset(landing, cx)" in tween, tween
assert "workspace.editor_page_turn = EditorPageTurn::Landed;" in tween, tween
# A turn that has a measured path travels it on *every* frame, and the path branch is taken before the
# source-line one. Interpolating through source lines instead puts every frame but the last on a block
# boundary and leaves the final frame to make up the difference between that boundary and the landing --
# a jump of up to a whole block, arriving after frames that had already slowed to under a pixel, which
# is the reported "it animates and then slips back a couple of lines".
assert "if let Some(path) = request.path {" in tween, tween
assert "path.at(editor_scroll_eased(step, frames))" in tween, tween
assert "request.landing.unwrap_or_else(|| path.at(1.0))" in tween, tween
assert tween.index("if let Some(path) = request.path {") < tween.index(
    "let line = editor_scroll_tween_line("
), tween
request = body("request_animated_editor_scroll_to_offset")
assert ".source_line_range_for_block(target.item_ix)" in request, request
assert "request.landing = Some(target);" in request, request
assert "request.path = path;" in request, request
# Two offsets name the same position only within the sub-pixel slack a layout round trip can add.
match = toplevel("editor_list_offsets_match")
assert "left.item_ix == right.item_ix" in match, match
assert "< 0.5" in match, match
metric = body("editor_page_metric_target")
assert "self.editor_scrollbar_units(viewport_height, item_count)" in metric, metric
assert "self.editor_page_base_line(map)" in metric, metric
enabled = body("editor_page_controls_enabled")
# The pair state is the step own question, so a lit control always has a move.
assert "self.editor_page_target(-1.0, viewport)" in enabled, enabled
assert "self.editor_page_target(1.0, viewport)" in enabled, enabled
bottom = body("scroll_editor_to_bottom")
assert "self.editor_list.scroll_to(ListOffset" in bottom, bottom
assert "item_ix: item_count," in bottom, bottom
assert "self.disable_read_aloud_follow_for_manual_scroll()" in bottom, bottom
PY57A'
# Iteration 57, second pass: a page turn is one straight line in pixel space, not an interpolation
# followed by a correction. The list reads `(item, offset)` as the linear position
# `top_of(item) + offset`, so a scalar offset into a *single* item is a distance on the page -- and the
# anchor is always an item whose top is at or above the whole path, so that offset never has to go
# negative. It must not: the list paints its leading overdraw by walking *upward* from `offset_in_item`
# and only ever *measures* the items it finds, so a negative offset would leave the screen above the
# anchor unpainted while the viewport claimed to be there.
check "a page turn animates along one straight pixel line" bash -c 'python3 -S - <<"PY57C"
from pathlib import Path
w = __import__("window_source").text()
def body(name, s=w):
    start = s.index("fn " + name + "(")
    rest = s[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = s[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
def toplevel(name, s=w):
    start = s.index("fn " + name + "(")
    return s[start:s.index("\n}\n", start) + 3]
assert "struct EditorPagePath {" in w, "the path is a named type"
assert "    anchor: usize," in w, "the path is expressed in one item"
assert "    from: f32," in w and "    to: f32," in w, "the path is one scalar span"
path = w[w.index("impl EditorPagePath {"):]
path = path[: path.index("\n}\n")]
# A frame is a point on the line between the two ends and nothing else -- no rounding onto a block
# boundary, and no second mechanism reserved for the arrival.
assert "item_ix: self.anchor," in path, path
assert "offset_in_item: px(self.from + (self.to - self.from) * eased)" in path, path
assert "round()" not in path, path
# One curve for every animated scroll: the pixel path and the source-line path put the same number in,
# so the two animations agree frame for frame without either knowing about the other.
eased = toplevel("editor_scroll_eased")
assert "f32::from(step) / f32::from(frames.max(1))" in eased, eased
assert "1.0 - (1.0 - t).powi(3)" in eased, eased
line = toplevel("editor_scroll_tween_line")
assert "let eased = editor_scroll_eased(step, frames);" in line, line
assert "powi(3)" not in line, line
# Down anchors on the reader own item -- the top of the path -- and grows the offset by one page.
down = toplevel("editor_page_down_path")
assert "anchor: current.item_ix," in down, down
assert "let from = f32::from(current.offset_in_item);" in down, down
assert "to: from + step," in down, down
# Up anchors on the destination item, again the top of the path, and shrinks the offset down onto it.
# The span is the same page step, which is what makes the two turns inverses: the animation begins
# exactly where the reader is and ends exactly on the remembered position.
up = toplevel("editor_page_up_path")
assert "anchor: destination.item_ix," in up, up
assert "let to = f32::from(destination.offset_in_item);" in up, up
assert "from: to + step," in up, up
# The step is the same subtraction the target y makes, read back as a distance rather than as a y.
step_px = body("editor_page_step_px")
assert "f32::from(viewport.size.height) - self.editor_page_overlap_px()" in step_px, step_px
assert "step > 1.0" in step_px, step_px
path_for = body("editor_page_path")
assert "self.editor_page_step_px(viewport)?" in path_for, path_for
assert "editor_page_down_path(" in path_for, path_for
assert "self.editor_list.logical_scroll_top()," in path_for, path_for
assert "editor_page_up_path(destination, step)" in path_for, path_for
# A page up with nothing remembered has no measured travel to make, and the line metric is the honest
# fallback rather than a path invented from nothing.
assert "let destination = self.editor_page_remembered_target()?;" in path_for, path_for
PY57C'
# Iteration 57: a global read-only lock. It is the third thing that can refuse an editor change, beside
# the git-history preview and reading mode, and it is deliberately the odd one out. Unlike reading mode it
# changes nothing that is drawn -- the caret stays, the selection stays, the formatting stays -- so the
# toggle must not rebuild the projection or re-anchor the scroll, and it is global rather than per-note so
# navigating to another file does not lift it. The guard pins the predicate, the refusal message, the
# toggle, both surfaces (the document menu row and the breadcrumb lock) and the two mutation choke points
# that sat outside the lock entirely: the find bar replaces through one function for all four of its
# buttons, and a spelling suggestion rewrites the misspelled word in the editor.
check "the read-only lock refuses every editor change and shows the lock in the chrome" bash -c 'python3 -S - <<"PY57B"
import re

from pathlib import Path
w = __import__("window_source").text()
c = Path("crates/core/src/session.rs").read_text(encoding="utf-8")
def body(name, s=w):
    start = s.index("fn " + name + "(")
    rest = s[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = s[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
# The lock is a persisted, workspace-wide permission, not a per-note flag.
assert "pub read_only_mode: bool," in c, "the read-only lock is a persisted setting"
assert "read_only_mode: false," in c, "the lock starts off"
# One predicate, three locks: every mutation site asks this question, so a lock added here is added
# everywhere at once. That is why the two choke points below needed no predicate of their own.
ro = body("editor_is_read_only")
assert "self.editor_is_historical_preview()" in ro, ro
assert "self.app.settings.reading_mode" in ro, ro
assert "self.app.settings.read_only_mode" in ro, ro
notice = body("show_read_only_edit_notice")
# The whole message, not a prefix of it: the invariant is that the refusal tells the reader *which* lock is
# on and *where* to lift it, and an assertion on a leading fragment is satisfied by a truncated message that
# has lost the second half.
assert "Read-only mode is on. Editing is disabled; turn it off from the document menu." in notice, notice
toggle = body("toggle_read_only_mode")
assert "self.app.settings.read_only_mode = !self.app.settings.read_only_mode;" in toggle, toggle
assert "self.persist_app_settings();" in toggle, toggle
assert "self.show_notice(" in toggle, toggle
# The one thing read-only mode promises is that nothing on screen changes, so its toggle must not do what
# the presentation toggles do: rebuild the projection, drop the list document or re-anchor the scroll.
assert "invalidate_projection" not in toggle, toggle
assert "editor_list_document = None" not in toggle, toggle
assert "pending_scroll" not in toggle, toggle
# The document menu row, offered beside the two presentation toggles. The whole call is pinned, because the
# invariant is that the row *reports* the lock: an assertion on `checked_row("context-document-read-only"`
# alone is satisfied by a row whose checked state is hard-coded. The pin is taken over whitespace-flattened
# source rather than one line: iteration 94 moved the label through `tr(...)`, rustfmt split the call across
# five lines, and a single-line pin was then failing on a formatting change rather than on a broken row.
flat_w = re.sub(r"\s+", " ", w)
assert (
    "checked_row( \"context-document-read-only\", tr(\"Read-only\"), read_only_checked, )" in flat_w
), "the document menu reports the lock"
assert "this.toggle_read_only_mode(cx);" in w, "the menu row toggles the lock"
# The breadcrumb carries the same glyph a locked tab does, so the signal needs no words. Pinned inside the
# breadcrumb body rather than across the file: the toggle tests the same setting, so a file-wide check
# would be satisfied by the toggle alone.
trail = body("render_document_breadcrumbs")
assert "self.app.settings.read_only_mode" in trail, trail
assert "icons::icon(icons::LOCK, 12.0, ICON_MUTED)" in trail, trail
# The two mutation choke points that were outside the lock.
find_replace = body("apply_find_replacement")
assert "self.editor_is_read_only()" in find_replace, find_replace
assert "self.show_read_only_edit_notice();" in find_replace, find_replace
# Iteration 82 changed the shape of the spelling path: a correction is now a transaction that can be
# *refused*, and the refusal is what carries the lock out to the reader. The old single pin lived in
# `apply_spell_popup_result`, which no longer exists; the invariant is unchanged, so it is re-pinned
# across the three places it now lives — the predicate, the transaction input, and the sentence.
editable = body("spelling_editable")
assert "if self.editor_is_read_only() {" in editable, editable
assert "return false;" in editable, editable
accept = body("accept_spelling_proposal")
assert "let editable = self.spelling_editable();" in accept, accept
assert ".accept(Some(document_id), editable, &mut document.editor)" in accept, accept
spell = body("report_spelling_refusal")
assert "if self.editor_is_read_only() {" in spell, spell
assert "self.show_read_only_edit_notice();" in spell, spell
PY57B'
check "scroll-to-top SVG is embedded" bash -c 'test -f crates/app/assets/icons/arrow-up.svg && gq -q "arrow-up.svg" crates/app/src/assets.rs'
check "tree sort mode persists in session" grep_q 'tree_sort: TreeSortMode' crates/core/src/session.rs
check "tree default sort keeps folders first with deterministic lowercase name order" bash -c 'gq -q "default_with_folders_first" crates/app/src/ui/file_tree.rs && gq -q "to_lowercase" crates/app/src/ui/file_tree.rs && gq -q "a.name.cmp" crates/app/src/ui/file_tree.rs'
check "tree sort control cycles real sort state" grep_q 'this\.vault\.tree_sort = this\.vault\.tree_sort\.next\(\)' crates/app/src/ui/window
check "collapse-tree control clears expanded paths" grep_q 'this\.vault\.expanded\.clear\(\)' crates/app/src/ui/window
check "sidebar renderer owns the panel and the bottom bar owns the mode rail" bash -c 'gq -q "fn render_sidebar" crates/app/src/ui/window && gq -A190 "fn render_sidebar" crates/app/src/ui/window | grep -q "render_tree(cx)" && ! gq -A190 "fn render_sidebar" crates/app/src/ui/window | grep -q "render_activity_rail" && gq -q "!editor_focus_active && shell.sidebar_visible" crates/app/src/ui/window'
check "tree context exposes move trash and reveal" bash -c 'gq -q "context-move" crates/app/src/ui/window && gq -q "context-trash" crates/app/src/ui/window && gq -q "context-reveal" crates/app/src/ui/window'
check "dirty affected notes flush before file operations" grep_q 'Saving affected notes before file operation' crates/app/src/ui/window
# Both guards below read a *call*, and a call is what rustfmt reflows: `storage\n    .rename_or_move(`
# is the same statement as `storage.rename_or_move(` and a line-oriented grep cannot tell them apart
# from a missing call. Comparing whitespace-collapsed text keeps the receiver, the method and the
# arguments as one pinned construct while leaving the wrapping to the formatter.
check "move uses storage-aware identity-preserving reconcile" bash -c 'python3 -S - <<"PYMOVE"
import re
from pathlib import Path

source = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
squashed = re.sub(r"\s+", "", source)
assert "storage.rename_or_move(&from,&to)" in squashed, (
    "a move must go through the storage boundary, not through a native path"
)
assert "reconcile_snapshot_after_known_rename" in squashed, (
    "a move must reconcile by identity instead of rescanning the tree"
)
PYMOVE'
check "plain trash uses OS Trash and encrypted trash stays behind storage" bash -c 'python3 -S - <<"PYTRASH"
import re
from pathlib import Path


def squashed(rel):
    return re.sub(r"\s+", "", Path(rel).read_text(encoding="utf-8"))


assert "storage.move_to_trash(&from)" in squashed("crates/app/src/ui/window/mod.rs"), (
    "the window must ask the storage boundary to trash an entry"
)
assert "trash::delete(&native)" in squashed("crates/core/src/vault/storage/plain.rs"), (
    "a plain folder still uses the operating system Trash"
)
assert "move_to_trash" in squashed("crates/core/src/vault/storage/oxcrypt.rs"), (
    "an encrypted entry is trashed inside the container, never in the OS Trash"
)
PYTRASH'
check "move preserves note identity regression test exists" grep_q 'app_initiated_note_move_preserves_file_identity_and_emits_rename_delta' crates/core/tests/vault_integration.rs
check "folder move preserves descendant identity regression test exists" grep_q 'app_initiated_folder_move_preserves_descendant_identities' crates/core/tests/vault_integration.rs
check "global search rows are exactly two fixed visual lines" bash -c 'gq -q "SEARCH_RESULT_HEIGHT: f32 = 54.0" crates/app/src/ui/search_panel.rs && test "$(count_lines "\.h(rems(20.0 / 16.0))" crates/app/src/ui/window)" -ge 2'
check "global search first line uses presentation file name" grep_q 'display_name_for_search_path\(&hit\.relative_path\)' crates/app/src/ui/window
check "global search snippet is forced to one line" grep_q 'single_line_snippet\(&hit\.snippet\)' crates/app/src/ui/window
check "global search match background is rendered" grep_q 'background_color: Some\(Hsla::from\(SEARCH_MATCH_BG\)\)' crates/app/src/ui/window
check "search highlight ranges merge overlaps" grep_q 'overlapping_search_terms_merge_into_non_overlapping_highlights' crates/app/src/ui/search_panel.rs
check "tab-flow architecture deviation is documented" test -f docs/adr/0002-navigation-flow-tabs.md

check "iteration-5 settings are backward-compatible via serde defaults" grep_q '#\[serde\(default\)\][[:space:]]*pub struct AppSettings|#\[serde\(default\)\]' crates/core/src/session.rs
check "sidebar width handbook bounds are centralized" bash -c 'gq -q "SIDEBAR_MIN_WIDTH: f32 = 180.0" crates/core/src/session.rs && gq -q "SIDEBAR_MAX_WIDTH: f32 = 480.0" crates/core/src/session.rs && gq -q "SIDEBAR_DEFAULT_WIDTH: f32 = 280.0" crates/core/src/session.rs'
check "known vault list is deduplicated without forgetting older vaults" bash -c 'gq -q "pub fn remember_vault" crates/core/src/session.rs && gq -q "recent_vaults_are_deduplicated_newest_first_without_forgetting_known_vaults" crates/core/src/session.rs && ! gq -q "RECENT_VAULT_LIMIT" crates/core/src/session.rs'
check "successful workspace startup remembers vault" grep_q 'app\.settings\.remember_vault\(init\.root\.native\.clone\(\)\)' crates/app/src/ui/window
check "vault manager launches from footer gear/name workflow" bash -c 'gq -q "vault-switcher-trigger" crates/app/src/ui/window && gq -q "vault-manager-open" crates/app/src/ui/window && gq -q "open_vault_manager" crates/app/src/bootstrap.rs'
check "vault switcher lists persisted recent vaults" grep_q 'self\.app\.settings\.recent_vaults\.iter\(\)\.cloned\(\)' crates/app/src/ui/window
check "vault switch manager action has required Russian label" bash -c 'gq -q "tr(\"Open vault manager\")" crates/app/src/ui/window && gq -q "Открыть менеджер хранилищ" crates/app/assets/locales'
check "landing manager has recent-vault pane" grep_q 'landing-recent-vault-' crates/app/src/ui/window
check "landing manager exposes create/open/sync/language shell" bash -c 'gq -q "landing-create-vault" crates/app/src/ui/window && gq -q "landing-open-vault" crates/app/src/ui/window && gq -q "landing-sync" crates/app/src/ui/window && gq -q "landing-language" crates/app/src/ui/window'
check "landing replaces its own root after successful vault preparation" grep_q 'source_window\.update\(cx, move \|_, window, app\|' crates/app/src/ui/window
check "manager routes switching through live workspace" grep_q 'workspace\.request_vault_switch\(path, window\.window_handle\(\), cx\)' crates/app/src/ui/window
check "vault switching waits for durable saves" bash -c 'gq -q "struct PendingVaultSwitch" crates/app/src/ui/window && gq -q "Saving notes before switching vaults" crates/app/src/ui/window && gq -q "SaveIntent::CloseFlush" crates/app/src/ui/window'
check "vault switching replaces current workspace root rather than opening a second vault window" grep_q 'window\.replace_root\(app, move \|window, cx\|' crates/app/src/ui/window
check "vault switching rechecks durable state after target preparation" bash -c 'gq -q "let can_replace" crates/app/src/ui/window && gq -q "New edits arrived while opening the next vault" crates/app/src/ui/window'
check "folder rail button restores file-tree mode" bash -c 'gq -A55 "fn rail_open_vault_button" crates/app/src/ui/window | grep -q "show_file_tree"'
check "the top-left chrome is the vault selector alone and the folder button is gone" bash -c 'gq -q "fn top_vault_selector" crates/app/src/ui/window && ! gq -q "top_open_vault_button" crates/app/src/ui/window && ! gq -q "top-open-vault\"" crates/app/src/ui/window && gq -A30 "fn top_vault_selector" crates/app/src/ui/window | grep -q "vault-switcher-trigger" && gq -A30 "fn top_vault_selector" crates/app/src/ui/window | grep -q "toggle_vault_switcher" && python3 -S - <<"PY57B"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
topbar = body("render_topbar")
selector = topbar.index("self.top_vault_selector(cx)")
# Iteration 57 moved the sidebar toggle out of the topbar and into the bottom bar, so the selector is
# the whole left chrome now. The traffic-light pad stays a drag region in front of it.
assert "self.top_toggle_sidebar_button" not in topbar, "the sidebar toggle left the topbar"
assert topbar.index("drag_pad(") < selector, "the traffic-light pad is not a hitbox for the selector"
# The breadcrumb is the flexible child of the bar and now leads it; the history stack follows it.
assert "self.render_document_breadcrumbs(cx)" in topbar, topbar
assert topbar.index("self.render_document_breadcrumbs(cx)") < topbar.index("self.history_button("), topbar
# The history stack sits *to the right of* the page pair: the chevrons move the *document* (the
# coarse gesture a reader reaches for while reading), the arrows move the *flow* (the fine gesture
# for getting back to where you were), so the pair leads the cluster and history closes it.
assert topbar.index("self.render_editor_page_controls(cx)") < topbar.index("self.history_button("), "the history stack is right of the page pair"
assert topbar.index("self.history_button(") < topbar.index("self.render_git_navigation_controls(cx)"), topbar
assert "self.render_reading_mode_control" not in topbar, "reading mode left the topbar"
PY57B'
check "the vault selector is text-wide, capped, git-labelled and has no disclosure triangle" bash -c 'python3 -S - <<"PY57C"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
sel = body("top_vault_selector")
assert "TRIANGLE_RIGHT" not in sel, "the selector no longer carries a disclosure triangle"
assert "max_w(rems(TOP_CHROME_COLLAPSED_WIDTH / 16.0))" in sel, sel
assert ".flex_1()" not in sel, "the selector sizes to its text, not to the strip"
assert "git available" in sel, sel
assert "GitRepoState::Ready" in sel, sel
PY57C'
check "the bottom bar leads with the sidebar toggle and closes with the right-pane toggle" bash -c 'python3 -S - <<"PY57D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
status = body("render_status")
toggle = status.index("self.status_sidebar_toggle(cx)")
rail = status.index(".child(rail)")
pane = status.index("self.status_right_pane_toggle(cx)")
assert toggle < rail < pane, "the bar reads toggle, rail, pane toggle"
rail_body = body("render_activity_rail")
assert "status_sidebar_toggle" not in rail_body, "the rail does not own the sidebar toggle"
assert "status_right_pane_toggle" not in rail_body
sidebar = body("status_sidebar_toggle")
assert ".id(\"status-toggle-sidebar\")" in sidebar, sidebar
assert "this.toggle_sidebar(cx)" in sidebar, sidebar
assert "icons::PANEL_LEFT,\n                RAIL_ICON_SIZE,\n                if active { ACCENT } else { ICON_MUTED }," in sidebar, sidebar
pane_body = body("status_right_pane_toggle")
assert ".id(\"status-toggle-right-pane\")" in pane_body, pane_body
assert "this.toggle_right_pane(cx)" in pane_body, pane_body
assert "icons::PANEL_RIGHT,\n                RAIL_ICON_SIZE,\n                if active { ACCENT } else { ICON_MUTED }," in pane_body, pane_body
PY57D'
check "sidebar hidden state is enforced before rail/tree rendering" bash -c 'gq -q "!editor_focus_active && shell.sidebar_visible" crates/app/src/ui/window && gq -q "when_some(sidebar" crates/app/src/ui/window'
check "sidebar visibility is vault-owned with an app fallback" bash -c 'gq -q "pub sidebar_visible: bool" crates/core/src/session.rs && gq -q "pub sidebar_visible: bool" crates/core/src/vault/metadata.rs && gq -q "presentation.sidebar_visible = self.app.sidebar_visible" crates/app/src/ui/window && ! gq -q "normal_sidebar_visible" crates/app/src/ui/window'
check "sidebar resize handle uses horizontal resize cursor" bash -c 'gq -q "sidebar-resize-handle" crates/app/src/ui/window && gq -q "CursorStyle::ResizeLeftRight" crates/app/src/ui/window'
check "sidebar resize is clamped and persists on drag end" bash -c 'gq -q "clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH)" crates/app/src/ui/window && gq -A10 "fn end_sidebar_resize" crates/app/src/ui/window | grep -q "persist_app_settings"'
check "settings gear uses embedded svg" bash -c 'test -f crates/app/assets/icons/settings.svg && gq -q "icons/settings.svg" crates/app/src/assets.rs && gq -q "vault-settings-trigger" crates/app/src/ui/window'
check "settings overlay occludes workspace hit testing" bash -c 'gq -A90 "fn render_settings_overlay" crates/app/src/ui/window | grep -q "occlude()"'
check "settings interface page mutates real sidebar/status settings" bash -c 'gq -q "settings-sidebar-visible" crates/app/src/ui/window && gq -q "settings-status-visible" crates/app/src/ui/window'
check "settings editor page mutates persisted font size" bash -c 'gq -q "settings-font-smaller" crates/app/src/ui/window && gq -q "settings-font-larger" crates/app/src/ui/window && gq -q "editor_font_size" crates/app/src/ui/window'
check "settings files page mutates real tree sort" grep_q 'settings-tree-sort' crates/app/src/ui/window
check "the status-bar setting gates the readouts and never the rail or the panel toggles" bash -c 'python3 -S - <<"PY55B"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
status = body("render_status")
# The bar is the only home the mode rail has, and the rail is the only way to reach the flat-files
# and git-changes panels, so a preference about readouts may not take it off the screen. The setting
# is read once, into a local, and the gate is on the readouts child alone.
assert "let readouts = self.shell().status_readouts_visible;" in status, status
rail = status.index("let rail = self.render_activity_rail(cx);")
gate = status.index(".when(readouts, |bar| {")
assert rail < gate, "the rail is built outside the setting gate"
assert "show_status_bar" not in status[gate:], "nothing inside the gate reads the setting again"
# And the bar is not conditional at all: a renderer that returned an empty div when the setting was
# off is exactly the shape that made the rail unreachable.
assert "return div();" not in status, "the bar is never skipped"
# Iteration 57 added the two panel toggles to this bar, and they sit outside the gate as well: the
# sidebar toggle leads the rail and the pane toggle closes the bar, and each is the only way to reach
# its panel, so a preference about readouts may not take either off the screen.
assert "self.status_sidebar_toggle(cx)" in status[:gate], "the sidebar toggle is inside the setting gate"
assert "self.status_right_pane_toggle(cx)" in status[gate:], "the pane toggle is inside the setting gate"
PY55B'
check "context menu explicitly occludes underlying hitboxes" bash -c 'gq -A35 "fn render_context_menu" crates/app/src/ui/window | grep -q "occlude()"'
check "context menu has visible hover and active states" bash -c 'gq -A25 "let item_base" crates/app/src/ui/window | grep -q "hover" && gq -A25 "let item_base" crates/app/src/ui/window | grep -q "active"'
check "quick-open overlay also occludes underlying hitboxes" bash -c 'gq -B5 -A12 "\.occlude()" crates/app/src/ui/window | grep -q "MODAL_WIDTH"'
check "legacy app settings regression test covers additive workspace/font fields" grep_q 'legacy_settings_load_missing_font_and_workspace_fields_from_defaults' crates/core/src/session.rs
check "iteration-5 GPUI scroll surfaces are stateful before scroll behavior" bash -c 'for id in landing-recent-scroll landing-main-scroll vault-switcher-scroll settings-content-scroll; do gq -A12 "id(\"$id\")" crates/app/src/ui/window | grep -q "overflow_y_scroll()" || exit 1; done'
check "context-menu active styling is attached after a stable element id" bash -c 'gq -A20 "let item_base = |id:" crates/app/src/ui/window | grep -q "\.id(id)" && gq -A20 "let item_base = |id:" crates/app/src/ui/window | grep -q "\.active("'
check "settings overlay return type matches its stateful root" bash -c 'gq -A5 "fn render_settings_overlay" crates/app/src/ui/window | grep -q "gpui::Stateful<gpui::Div>"'
check "vault-manager action buttons render their labels" grep_q '\.child\(button_label\)' crates/app/src/ui/window
check "GPUI 0.2.2 live-resize chrome avoids truncating text-overflow path" not_grep '\.text_ellipsis\(\)' crates/app/src/ui/window
check "live-resize chrome uses one-line clipping workaround" bash -c 'test "$(count_lines "\.whitespace_nowrap()" crates/app/src/ui/window)" -ge 12'
check "redundant UI sidebar default constant removed" not_grep 'DEFAULT_TREE_WIDTH' crates/app/src/ui/sidebar.rs
check "Cyrillic search highlight regression guards UTF-8 byte boundaries" grep_q 'cyrillic_highlights_are_utf8_byte_boundaries' crates/app/src/ui/search_panel.rs

check "global search keeps a separate logical input-focus state" grep_q 'pub input_focused: bool' crates/app/src/models/search_state.rs
check "editor click releases global-search typing focus without destroying search mode" bash -c 'gq -A14 "fn begin_editor_selection" crates/app/src/ui/window | grep -q "search.input_focused = false" && gq -q "search_captures_keyboard" crates/app/src/ui/window'
check "global search input can explicitly reclaim typing focus" grep_q 'global-search-input' crates/app/src/ui/window
check "Markdown Enter routes through smart list continuation" grep_q 'insert_markdown_newline' crates/app/src/ui/window crates/core/src/document/editor_adapter.rs
check "smart list continuation has bullet task and ordered-list regressions" bash -c 'gq -q "markdown_enter_continues_non_empty_bullets_and_clears_empty_bullets" crates/core/tests/editor_properties.rs && gq -q "markdown_enter_continues_tasks_and_ordered_lists" crates/core/tests/editor_properties.rs'
check "inactive unordered list markers project as typographic bullets" bash -c 'gq -q "label: super::LIST_BULLET_LABEL.to_owned()" crates/core/src/display_map/builder.rs && gq -q "pub const LIST_BULLET_LABEL: &str = \"• \"" crates/core/src/display_map/model.rs'
check "inactive list marker stays source-addressable while substitution is off" bash -c 'gq -q "inactive_unordered_list_marker_keeps_its_source_range" crates/core/tests/display_map_golden.rs && gq -q "pub const LIST_BULLET_SUBSTITUTION: bool = false" crates/core/src/display_map/model.rs'
check "Markdown formatting commands are centralized as actions" bash -c 'gq -q "ToggleBold" crates/app/src/commands.rs && gq -q "ToggleItalic" crates/app/src/commands.rs && gq -q "ToggleHeading3" crates/app/src/commands.rs'
check "bold and italic shortcuts are cross-platform" bash -c 'gq -q "KeyBinding::new(\"cmd-b\", ToggleBold" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"ctrl-b\", ToggleBold" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"cmd-i\", ToggleItalic" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"ctrl-i\", ToggleItalic" crates/app/src/keymap.rs'
check "formatting mutations stay in EditorAdapter" bash -c 'gq -q "toggle_markdown_wrap" crates/core/src/document/editor_adapter.rs && gq -q "toggle_markdown_heading" crates/core/src/document/editor_adapter.rs'
check "formatting has UTF-8 and heading regressions" bash -c 'gq -q "markdown_wrap_toggles_selection_without_splitting_utf8" crates/core/tests/editor_properties.rs && gq -q "markdown_heading_toggle_targets_current_line" crates/core/tests/editor_properties.rs'
check "font catalog enumerates installed fonts off the GPUI thread" bash -c 'gq -q "FontCatalogWorker::spawn" crates/app/src/ui/window && gq -q "inkvault-font-catalog" crates/app/src/font_catalog.rs && ! gq -q "text_system().all_font_names()" crates/app/src/ui/window'
check "app settings persist separate interface tree and editor font families" bash -c 'gq -q "pub ui_font_family: String" crates/core/src/session.rs && gq -q "pub tree_font_family: String" crates/core/src/session.rs && gq -q "pub editor_font_family: String" crates/core/src/session.rs'
check "app settings persist separate interface tree and editor sizes" bash -c 'gq -q "pub ui_font_size: f32" crates/core/src/session.rs && gq -q "pub tree_font_size: f32" crates/core/src/session.rs && gq -q "Editor font size" crates/app/src/ui/window'
check "settings expose installed-font pickers for all three typography targets" bash -c 'gq -q "FontSettingTarget::Interface" crates/app/src/ui/window && gq -q "FontSettingTarget::Tree" crates/app/src/ui/window && gq -q "FontSettingTarget::Editor" crates/app/src/ui/window && gq -q "font-choice-" crates/app/src/ui/window'
check "tree rows use persisted tree typography" bash -c 'gq -q "font_family(tree_font_family.clone())" crates/app/src/ui/window && gq -q "text_size(rems(tree_font_size / 16.0))" crates/app/src/ui/window'
check "editor blocks select persisted editor/code family" bash -c 'gq -q "let text_font_family = if prepared.use_code_font" crates/app/src/ui/window && gq -q "font_family(text_font_family.to_owned())" crates/app/src/ui/window'
check "workspace chrome uses persisted interface font size" grep_q 'ui_text_px\(&self\.app\.settings' crates/app/src/ui/window
check "file tree uses a virtualized GPUI ListState" bash -c 'gq -q "tree_list: ListState" crates/app/src/ui/window && gq -q "list(self.tree_list.clone()" crates/app/src/ui/window && ! gq -q "tree_scroll: ScrollHandle" crates/app/src/ui/window'
check "tree and editor custom scroll thumbs use conditional logical metrics" bash -c 'gq -q "ScrollbarKind::Tree" crates/app/src/ui/window && gq -q "ScrollbarKind::Editor" crates/app/src/ui/window && gq -q "if visible_units >= total_units" crates/app/src/ui/window && gq -q "if frame.visible_units >= frame.total_units" crates/app/src/ui/window'
check "editor scrollbar uses stable whole-document source units independent from minimap" bash -c 'gq -q "editor_scrollbar_units" crates/app/src/ui/window && gq -q "source_line_count" crates/app/src/ui/window && gq -q "scrollbar_progress_from_units" crates/app/src/ui/window && gq -q "scrollbar_drag_started" crates/app/src/ui/window && gq -q "scrollbar_drag_ended" crates/app/src/ui/window'
check "tree projection is cached across editor scroll renders" bash -c 'gq -q "struct TreeProjectionCache" crates/app/src/ui/window && gq -q "tree_projection_cache" crates/app/src/ui/window'
check "plugin transform comparison uses one paired virtualized preview list" bash -c 'gq -q "transform_diff_list: ListState" crates/app/src/ui/window && gq -q "let diff = list(" crates/app/src/ui/window && gq -q "let row = rows.get(index);" crates/app/src/ui/window && gq -q "row.and_then(|row| row.before.as_ref())" crates/app/src/ui/window && gq -q "row.and_then(|row| row.after.as_ref())" crates/app/src/ui/window && ! gq -q "transform_before_list: ListState" crates/app/src/ui/window'
check "minimap code rows preserve code surface background" bash -c 'gq -q "MinimapRowBackground::Code" crates/app/src/minimap/worker.rs && gq -q "code_background" crates/app/src/minimap/rasterizer.rs && gq -q "fenced_code_rows_keep_continuous_code_surface_background" crates/app/src/minimap/rasterizer.rs'
check "minimap wheel uses accelerated editor ListState scrolling" bash -c 'gq -q "MINIMAP_WHEEL_SCROLL_MULTIPLIER" crates/app/src/ui/window && gq -q "scroll_editor_from_minimap_wheel" crates/app/src/ui/window && gq -q "self.editor_list.scroll_by" crates/app/src/ui/window'
check "workspace focus mode has an ADR and a transient block target" bash -c 'test -f docs/adr/0007-transient-workspace-block-focus-mode.md && gq -q "WorkspaceBlockTarget::Editor" crates/app/src/ui/window && gq -q "FOCUS_EXPAND" crates/app/src/ui/icons.rs'
check "custom scrollbar thumb is rounded and vertically draggable" bash -c 'gq -q "tree-scrollbar-thumb" crates/app/src/ui/window && gq -q "editor-scrollbar-thumb" crates/app/src/ui/window && gq -A20 "let thumb = div()" crates/app/src/ui/window | grep -q "rounded_full" && gq -A20 "let thumb = div()" crates/app/src/ui/window | grep -q "this.begin_scrollbar_drag(kind, pointer_y, cx);"'
check "iteration-6 Git integration research is bundled" test -f docs/architecture/inkvault-git-integration-research-v1.md
check "Git research keeps commands off the GPUI thread and uses porcelain v2" bash -c 'gq -q "serialized background worker" docs/architecture/inkvault-git-integration-research-v1.md && gq -q "porcelain=v2" docs/architecture/inkvault-git-integration-research-v1.md'
check "Git history preview research preserves live document state" grep_q 'ephemeral read-only projection' docs/architecture/inkvault-git-integration-research-v1.md
check "Git research treats vault paths literally" grep_q 'GIT_LITERAL_PATHSPECS=1' docs/architecture/inkvault-git-integration-research-v1.md
check "Git research records the command-line safety spike" grep_q 'Iteration 6 command spike' docs/architecture/inkvault-git-integration-research-v1.md


# Iteration 7: editor viewport stability, interaction polish, async search/font work, and Git MVP.
# Re-pinned by iteration 66 (ADR-0085): the rule is unchanged -- a newline edit must not move the
# view, and the reader's top row is preserved across it -- but *what names that row* changed from a
# list index to the source line under the top edge, re-resolved through the new map. The restore is
# now `scroll_to(restore)`, where `restore` is built from `block_index_for_source_line`. The window
# grew past the old `-A90`, so the read is widened to reach the restore.
check "newline edits preserve the editor logical top anchor" bash -c 'gq -A160 "fn sync_editor_list" crates/app/src/ui/window | grep -q "logical_scroll_top" && gq -A160 "fn sync_editor_list" crates/app/src/ui/window | grep -q "scroll_to(restore)"'
check "small line-count changes splice instead of resetting the whole virtual list" bash -c 'gq -A90 "fn sync_editor_list" crates/app/src/ui/window | grep -q "abs_diff(block_count) > 8" && gq -A90 "fn sync_editor_list" crates/app/src/ui/window | grep -q -e "editor_list.*splice" -e "\.splice"'
check "editor scrollbar avoids measure_all and uses the stable source-unit path that supersedes measured visible-row bounds" bash -c '! gq -Fq ".measure_all(" crates/app/src/ui/window && gq -A45 "fn editor_scrollbar_units" crates/app/src/ui/window | grep -q "logical_scroll_top" && ! gq -A45 "fn editor_scrollbar_units" crates/app/src/ui/window | grep -q "bounds_for_item"'
check "double click selects words and triple click selects logical lines" bash -c 'gq -q "click_count >= 3" crates/app/src/ui/window && gq -q "select_word_at" crates/core/src/document/editor_adapter.rs && gq -q "select_line_at" crates/core/src/document/editor_adapter.rs'
check "UTF-8 word and line selection regressions exist" bash -c 'gq -q "double_click_word_selection_is_utf8_safe" crates/core/tests/editor_properties.rs && gq -q "triple_click_line_selection_excludes_line_ending" crates/core/tests/editor_properties.rs'
check "code blocks have outer top and bottom breathing room" bash -c 'gq -q "is_code && round_top" crates/app/src/ui/window && gq -q "content = content.mt_1" crates/app/src/ui/window && gq -q "content = content.mb_1" crates/app/src/ui/window'
check "font picker is virtualized and does not shape every row in its own font" bash -c 'gq -A95 "fn render_font_picker" crates/app/src/ui/window | grep -q "let rows = list" && ! gq -A95 "fn render_font_picker" crates/app/src/ui/window | grep -q "font_family(family.clone())"'
check "global-search editor highlighting runs on a coalescing background worker" bash -c 'gq -q "inkvault-editor-search-highlight" crates/app/src/search_highlight.rs && gq -q "while let Ok(newer) = rx.try_recv" crates/app/src/search_highlight.rs && gq -q "maybe_dispatch_search_highlights" crates/app/src/ui/window'
check "search highlighting is revision and generation guarded" bash -c 'gq -A35 "fn apply_search_highlight_result" crates/app/src/ui/window | grep -q "generation" && gq -A35 "fn apply_search_highlight_result" crates/app/src/ui/window | grep -q "revision"'
check "search result navigation preserves global-search sidebar mode" bash -c 'gq -A130 "fn activate_search_selection" crates/app/src/ui/window | grep -q "SearchMode::Global =>" && gq -A130 "fn activate_search_selection" crates/app/src/ui/window | grep -q "self.search.input_focused = false" && gq -A65 "fn render_global_search" crates/app/src/ui/window >/dev/null'
check "Git process execution is isolated behind a background worker" bash -c 'gq -q "inkvault-git" crates/app/src/git/worker.rs && ! gq -q "Command::new" crates/app/src/ui/window'
check "Git commands use literal pathspecs and disable terminal prompts" bash -c 'gq -q "GIT_LITERAL_PATHSPECS" crates/app/src/git/command.rs && gq -q "GIT_TERMINAL_PROMPT" crates/app/src/git/command.rs'
check "Git commands have a bounded execution timeout" bash -c 'gq -q "GIT_COMMAND_TIMEOUT" crates/app/src/git/command.rs && gq -q "child.kill" crates/app/src/git/command.rs'
check "Git repo initialization is explicit and parent-repo safe" bash -c 'gq -q "InheritedRepository" crates/app/src/git/command.rs && gq -q "git-init-vault" crates/app/src/ui/window'
check "Git commit remains file-scoped including untracked intent-to-add" bash -c 'grep -q -- "--intent-to-add" crates/app/src/git/command.rs && grep -q -e "commit.*--only" -e "args(\[\"commit\", \"--only\"" crates/app/src/git/command.rs'
check "Git history preview is read-only and restore is one editor transaction" bash -c 'gq -q "PREVIEW" crates/app/src/ui/window && gq -q "replace_all_as_transaction" crates/app/src/ui/window && gq -q "replace_all_restore_is_a_single_undo_transaction" crates/core/tests/editor_properties.rs'
check "Git history exposes date line stats preview and restore controls" bash -c 'gq -q "git-history-popup" crates/app/src/ui/window && gq -q "entry.added" crates/app/src/ui/window && gq -q "entry.deleted" crates/app/src/ui/window && gq -q "icons::PLAY" crates/app/src/ui/window'
check "Git status work is skipped during historical preview" bash -c 'gq -A12 "fn maybe_dispatch_git_status" crates/app/src/ui/window | grep -q "editor_is_historical_preview"'
check "iteration-7 minimap research is bundled" test -f docs/architecture/inkvault-minimap-research-v1.md
check "minimap plan rejects a second text editor and full-list measurement" bash -c 'gq -q "source-derived block minimap" docs/architecture/inkvault-minimap-research-v1.md && gq -q "measure_all()" docs/architecture/inkvault-minimap-research-v1.md && gq -q "второй editor" docs/architecture/inkvault-minimap-research-v1.md'
check "minimap plan uses bounded async snapshots and source-line mapping" bash -c 'gq -q "coalescing worker" docs/architecture/inkvault-minimap-research-v1.md && gq -q "source-line viewport mapping" docs/architecture/inkvault-minimap-research-v1.md && grep -q -e "maximum 4096" -e "максимум 4096" docs/architecture/inkvault-minimap-research-v1.md'
check "minimap research records primary VS Code Zed and GPUI sources" bash -c 'gq -q "github.com/microsoft/vscode" docs/architecture/inkvault-minimap-research-v1.md && gq -q "github.com/zed-industries/zed" docs/architecture/inkvault-minimap-research-v1.md && gq -q "docs.rs/gpui/0.2.2" docs/architecture/inkvault-minimap-research-v1.md'

# Iteration 8: file-scoped Git hardening, global reading mode, low-priority minimap, and editor indentation.
check "Iteration-7 own dead-code warnings are consumed or removed" bash -c '! gq -q "pub fn projection(" crates/app/src/models/editor_view_state.rs && gq -A18 "GitResult::History" crates/app/src/ui/window | grep -q "path" && gq -A18 "fn active_git_file_changed" crates/app/src/ui/window | grep -q "document_revision" && gq -A12 "fn editor_is_historical_preview" crates/app/src/ui/window | grep -q "preview.path"'
check "Git restore validates active path and closes history only after successful restore" bash -c 'gq -A65 "fn restore_git_preview" crates/app/src/ui/window | grep -q "current_matches" && gq -A65 "fn restore_git_preview" crates/app/src/ui/window | grep -q "history_open = false" && gq -A65 "fn restore_git_preview" crates/app/src/ui/window | grep -q "Restored Git version from"'
check "Git commit message is the active filename only" bash -c 'gq -A25 "fn dispatch_git_commit" crates/app/src/ui/window | grep -q "rsplit" && gq -A25 "fn dispatch_git_commit" crates/app/src/ui/window | grep -q "message: file_name.to_owned"'
check "Git history follows back-forward and commit remains in history header" bash -c 'gq -q "render_git_navigation_controls(cx)" crates/app/src/ui/window && gq -q "git-history-commit-now" crates/app/src/ui/window && ! gq -q "git-commit-active-note" crates/app/src/ui/window'
# The window is 95 lines because iteration 93 gave the function two state returns ahead of the row
# (the Temporary-files workspace is never asked, and a missing Git speaks in its own callout). What
# is pinned is unchanged: an accent outline on the initialize button, never an accent fill.
check "Git init callout uses accent outline instead of accent fill" bash -c 'gq -A95 "fn render_git_sidebar_callout" crates/app/src/ui/window | grep -q "border_color(ACCENT)" && ! gq -A95 "fn render_git_sidebar_callout" crates/app/src/ui/window | grep -q "\.bg(ACCENT)"'
check "Git preview badge includes selected commit date" bash -c 'gq -A70 "fn render_git_navigation_controls" crates/app/src/ui/window | grep -q "PREVIEW ·" && gq -A70 "fn render_git_navigation_controls" crates/app/src/ui/window | grep -q "committed_at"'
check "Git navigation resets stale preview and history generations" bash -c 'gq -A30 "fn reset_git_view_for_navigation" crates/app/src/ui/window | grep -q "history_open = false" && gq -A30 "fn reset_git_view_for_navigation" crates/app/src/ui/window | grep -q "preview_generation"'
check "Git command regression preserves unrelated staged files" bash -c 'gq -q "commit_history_and_historical_read_are_strictly_file_scoped" crates/app/src/git/command.rs && gq -q "unrelated staged state must survive" crates/app/src/git/command.rs'
check "global reading mode is persisted and exposed by the document context menu" bash -c 'gq -q "pub reading_mode: bool" crates/core/src/session.rs && gq -q "context-document-reading" crates/app/src/ui/window && ! gq -q "reading-mode-control" crates/app/src/ui/window && gq -A16 "fn toggle_reading_mode" crates/app/src/ui/window | grep -q "persist_app_settings"'
check "reading mode suppresses source-marker reveal and editing" bash -c 'gq -A70 "fn render_editor" crates/app/src/ui/window | grep -q "reading_mode" && gq -A8 "fn editor_is_read_only" crates/app/src/ui/window | grep -q "reading_mode"'
check "minimap mode and width are persisted with safe bounds" bash -c 'gq -q "pub minimap_mode: MinimapMode" crates/core/src/session.rs && gq -q "MINIMAP_WIDTH_MIN: f32 = 40.0" crates/core/src/session.rs && gq -q "MINIMAP_WIDTH_MAX: f32 = 96.0" crates/core/src/session.rs && gq -q "clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX)" crates/core/src/session.rs'
check "minimap source scanning is coalesced on a dedicated worker" bash -c 'gq -q "inkvault-minimap" crates/app/src/minimap/worker.rs && gq -q "while let Ok(newer) = rx.try_recv" crates/app/src/minimap/worker.rs'
check "minimap snapshot is bounded and avoids text shaping" bash -c 'gq -q "MAX_MINIMAP_ROWS: usize = 4096" crates/app/src/minimap/model.rs && ! tree_grep_q "StyledText|TextLayout|measure_all" crates/app/src/minimap crates/app/src/ui/minimap.rs'
check "minimap paints one cached image plus a separate viewport highlight" bash -c 'gq -q "window.paint_image" crates/app/src/ui/minimap.rs && gq -q "MinimapTextureCache" crates/app/src/ui/minimap.rs && gq -q "window.paint_quad" crates/app/src/ui/minimap.rs && gq -q "editor-minimap" crates/app/src/ui/window && gq -q "minimap_width" crates/app/src/ui/window'
check "minimap updates remain delayed off the typing path" bash -c 'gq -q "MINIMAP_UPDATE_DELAY: Duration = Duration::from_millis(400)" crates/app/src/ui/window && gq -A90 "fn maybe_dispatch_minimap" crates/app/src/ui/window | grep -q "MINIMAP_UPDATE_DELAY"'
check "minimap settings expose off auto always and width controls" bash -c 'gq -q "settings-minimap-mode" crates/app/src/ui/window && gq -q "settings-minimap-narrower" crates/app/src/ui/window && gq -q "settings-minimap-wider" crates/app/src/ui/window'
check "Tab and Shift-Tab stay in EditorAdapter with regression coverage" bash -c 'gq -q "indent_selection_or_insert" crates/core/src/document/editor_adapter.rs && gq -q "unindent_selection_or_line" crates/core/src/document/editor_adapter.rs && gq -q "tab_indents_selected_lines_as_one_transaction" crates/core/tests/editor_properties.rs && gq -q "shift_tab_unindents_spaces_or_tab_without_normalizing_other_bytes" crates/core/tests/editor_properties.rs'

# Iteration 9: readable column, native menu/identity, whole-UI zoom, find, list wrapping,
# minimap fidelity correction, reading-position stability, and the next handbook editor slice.
check "native app identity and title are explicit" bash -c 'gq -q "app_id: Some(\"io.inkvault.app\".into())" crates/app/src/bootstrap.rs && gq -q "title: Some(\"InkVault\".into())" crates/app/src/bootstrap.rs && gq -q "set_window_title(\"InkVault\")" crates/app/src/ui/window'
check "native menu exposes settings vault manager find link and zoom" bash -c 'gq -q "Settings…" crates/app/src/platform/app_menu.rs && gq -q "Vault Manager…" crates/app/src/platform/app_menu.rs && gq -q "Find in Note" crates/app/src/platform/app_menu.rs && gq -q "Open Link" crates/app/src/platform/app_menu.rs && gq -q "Zoom In" crates/app/src/platform/app_menu.rs'
check "native application menu is installed before launch" bash -c 'gq -q "platform::app_menu::install(cx)" crates/app/src/main.rs && gq -q "cx.activate(true)" crates/app/src/main.rs'
check "application zoom is persisted bounded and uses GPUI rem scaling" bash -c 'gq -q "pub ui_zoom: f32" crates/core/src/session.rs && gq -q "UI_ZOOM_MIN" crates/core/src/session.rs && gq -q "window.set_rem_size" crates/app/src/ui/window && grep -q -e "Cmd/Ctrl+=" -e "cmd-=" crates/app/src/keymap.rs'
check "SVG icon sizing participates in rem zoom" grep_q 'rems\(size / 16\.0\)' crates/app/src/ui/icons.rs
check "reading mode preserves physical source-line anchor" bash -c 'gq -A24 "fn toggle_reading_mode" crates/app/src/ui/window | grep -q "source_line_for_block_index" && gq -A24 "fn toggle_reading_mode" crates/app/src/ui/window | grep -q "pending_scroll_source_line = Some(top_source_line)"'
check "file find has bounded worker and stale revision guards" bash -c 'gq -q "MAX_FIND_MATCHES: usize = 20_000" crates/app/src/find_in_file.rs && gq -q "inkvault-find-in-file" crates/app/src/find_in_file.rs && gq -A35 "fn apply_find_result" crates/app/src/ui/window | grep -q "revision"'
check "file find exposes case word regex next previous and close controls" bash -c 'gq -q "find-case" crates/app/src/ui/window && gq -q "find-word" crates/app/src/ui/window && gq -q "find-regex" crates/app/src/ui/window && gq -q "find-previous" crates/app/src/ui/window && gq -q "find-next" crates/app/src/ui/window && gq -q "find-close" crates/app/src/ui/window'
check "Cmd Ctrl F is bound to in-file find" bash -c 'gq -q "KeyBinding::new(\"cmd-f\", FindInFile" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"ctrl-f\", FindInFile" crates/app/src/keymap.rs'
check "list soft-wrap uses a source-derived hanging content anchor" bash -c 'gq -q "list_content_start" crates/core/src/display_map/model.rs && gq -q "hanging_prefix_byte" crates/app/src/ui/editor_block.rs && gq -q "body_text" crates/app/src/ui/window'
check "task checkbox click stays one editor transaction" bash -c 'gq -q "toggle_task_checkbox_at" crates/core/src/document/editor_adapter.rs && grep -q -e "task toggle is one undoable editor transaction" -e "task_checkbox_toggle" crates/core/tests/editor_properties.rs || gq -q "task_checkbox" crates/core/tests/editor_properties.rs'
check "internal link detection and navigation are keyboard and pointer accessible" bash -c 'gq -q "internal_link_at" crates/core/src/links.rs && gq -q "KeyBinding::new(\"cmd-enter\", OpenLink" crates/app/src/keymap.rs && gq -q "fn open_link_at" crates/app/src/ui/window && gq -q "LinkDestination::Vault" crates/app/src/ui/window'
check "minimap preserves projected whitespace texture without a paint-segment cap" bash -c 'gq -q "minimap_uses_rendered_projection_not_raw_markdown_classification" crates/app/src/minimap/worker.rs && ! gq -q "MAX_SEGMENTS_PER_ROW" crates/app/src/minimap/worker.rs && gq -q "whitespace_gaps_remain_background_pixels" crates/app/src/minimap/rasterizer.rs'
check "iteration-9 minimap follow-up records VS Code primary source" bash -c 'gq -q "github.com/microsoft/vscode" docs/architecture/inkvault-minimap-iteration-9-followup.md && gq -q "microsoft.github.io/monaco-editor" docs/architecture/inkvault-minimap-iteration-9-followup.md'
check "rem zoom architecture decision is recorded" test -f docs/adr/0003-rem-based-application-zoom.md

# Iteration 10: Git-history UX, vertical caret semantics, rich paste, indentation guides, and
# standalone settings. These are source-level structural guards; Cargo tests remain authoritative.
check "Git history cache preserves last loaded rows" bash -c 'gq -q "history_cache: HashMap" crates/app/src/models/git_state.rs && gq -A35 "GitResult::History" crates/app/src/ui/window | grep -q "history_cache.insert" && gq -A45 "fn request_git_history" crates/app/src/ui/window | grep -q "history_cache.get"'
check "Git history list is bounded to five visible rows" bash -c 'gq -A210 "fn render_git_history_popup" crates/app/src/ui/window | grep -q "max_visible_rows = 5usize" && gq -A210 "fn render_git_history_popup" crates/app/src/ui/window | grep -q "self.git_history_list.clone()"'
check "Git history has keyboard preview and read-only cancel" bash -c 'python3 -S - <<"PYGH1"
from pathlib import Path
source = __import__("window_source").text()

def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return source[start:start + 1 + end]

# Iteration 91 rewrote the byte windows these four guards were written with into function slices.
# `-A250` counted lines from the start of `render_git_history_popup`, and the filter field, the
# subject and the empty state pushed every later line past it -- the guard failed on a correct tree
# for a reason that had nothing to do with what it checks.
assert "fn step_git_history_preview" in source
assert "self.git.history_open" in body("on_key_down"), (
    "the history popup owns the arrows while it is open"
)
assert "git-history-cancel-preview" in body("render_git_history_popup"), (
    "a read-only snapshot offers a way back"
)
PYGH1'
check "Git history icon reflects clean changed and preview states" bash -c 'gq -A70 "fn render_git_navigation_controls" crates/app/src/ui/window | grep -q "WARNING" && gq -A70 "fn render_git_navigation_controls" crates/app/src/ui/window | grep -q "ACCENT" && gq -A70 "fn render_git_navigation_controls" crates/app/src/ui/window | grep -q "TEXT_MUTED"'
check "vertical editor movement preserves grapheme column" bash -c 'gq -q "pub fn move_vertical_line" crates/core/src/document/editor_adapter.rs && gq -q "vertical_line_movement_preserves_preferred_grapheme_column" crates/core/tests/editor_properties.rs && gq -q "vertical_line_movement_never_splits_emoji_graphemes" crates/core/tests/editor_properties.rs'
check "read-only typing attempts show a transient notice" bash -c 'gq -q "fn keystroke_attempts_edit" crates/app/src/ui/window && gq -q "show_read_only_edit_notice" crates/app/src/ui/window'
check "strong delimiters cannot degrade into single emphasis" bash -c 'gq -q "is_isolated_asterisk" crates/core/src/display_map/builder.rs && gq -q "strong_delimiters_are_never_reinterpreted_as_single_emphasis" crates/core/tests/display_map_golden.rs'
check "code-block spacing no longer depends on hidden fence state" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
start=s.index("fn render_editor_block")
# The window is the function itself, bounded by the next definition, rather than a byte count. The
# count was bumped once (iteration 64 lengthened the code-copy control) and then silently broke
# again when iteration 86 added the decoration layers and the table strip: the `else if
# is_hidden_only` arm had moved past the end of the slice, so the ordering assertion could no longer
# be evaluated at all. A bound that follows the function cannot drift out from under the claim.
end=s.index("\n    fn ", start+10)
chunk=s[start:end]
# The row dispatch is a chain of `} else if` arms, and the claim is about *that* chain: the code arm
# has to be decided before the hidden-line arm, or a code block whose fence is collapsed takes the
# hidden height instead of its own. The needle used to be a bare `if is_code`, and the function
# contains five other `if is_code` expressions that are not this dispatch -- the first of them sits
# 11 kB earlier, so the guard was satisfied by the wrong text and could not have failed.
hidden = chunk.index("} else if is_hidden_only {")
code = chunk.index("} else if is_code {")
assert code < hidden, "the code arm must be decided before the hidden-line arm"
# ... and the code arm takes its height from the code metrics, not from the hidden-line constant.
arm = chunk[code:chunk.index("} else if let Some(caret_layout)", code)]
assert "EDITOR_HIDDEN_LINE_HEIGHT" not in arm, "code spacing must not borrow the hidden-line height"
PY2'
check "tree and editor indentation guides are rendered" bash -c 'gq -q "indent_guide_count" crates/app/src/ui/editor_block.rs && gq -q "let mut indent_guides" crates/app/src/ui/window && gq -q "let mut guide_layer" crates/app/src/ui/window'
check "rich clipboard paste converts to Markdown in-process with a literal escape hatch" bash -c 'python3 -S - <<"PY3"
from pathlib import Path

converter = Path("crates/app/src/rich_clipboard.rs").read_text()
main = Path("crates/app/src/main.rs").read_text()
window = __import__("window_source").text()
commands = Path("crates/app/src/commands.rs").read_text()
keymap = Path("crates/app/src/keymap.rs").read_text()

# Iteration 41 demoted the converter to a test-only module so that no helper process could run on
# the foreground input path. It is a production module again; the cheapness now comes from the
# in-process read rather than from dropping the feature.
assert "mod rich_clipboard;" in main, "the rich clipboard module must be compiled into the binary"
assert "#[cfg(test)]\nmod rich_clipboard;" not in main, "the module must not be test-only"

# Conversion is gated on an in-process read, so a process-spawning bridge can never be reached
# from the synchronous handler -- including when one is added for Windows or Linux.
assert "pub const PASTE_READS_RICH_TEXT: bool = cfg!(target_os = \"macos\");" in converter
assert "pub fn markdown_for_paste" in converter, "the paste handler needs a gated entry point"
assert "if !PASTE_READS_RICH_TEXT {" in converter, "the gate must short-circuit the read"

# The editor paste path converts, and still falls back to the literal clipboard text.
paste = window[window.index("fn paste_editor_clipboard_inner"):]
paste = paste[:paste.index("\n    fn ")]
assert "markdown_for_paste" in paste, "the paste handler must attempt the conversion"
assert "normalize_editor_paste_text" in paste, "literal paste must remain the fallback"
assert "convert: bool" in paste and "if convert {" in paste, "the literal path must be selectable"

# The escape hatch: action, both bindings, handler, registration and context-menu entry.
assert "PastePlainText," in commands, "the plain-text paste action must be declared"
assert "KeyBinding::new(\"cmd-shift-v\", PastePlainText, None)" in keymap
assert "KeyBinding::new(\"ctrl-shift-v\", PastePlainText, None)" in keymap
assert "fn on_paste_plain_text(&mut self, _: &PastePlainText" in window
assert "on_action(cx.listener(Self::on_paste_plain_text))" in window
# The context-menu entry must both exist and route to the literal path -- asserting the id alone
# would still pass if "Paste as Plain Text" were wired to the converting handler.
menu = window.index("context-paste-plain-text")
assert "paste_editor_clipboard_literal" in window[menu : menu + 400], \
    "the context-menu escape hatch must paste literally"
PY3'
check "emphasis delimiters are written only once they have text to hug" bash -c 'python3 -S - <<"PY6"
from pathlib import Path

rich = Path("crates/app/src/rich_clipboard.rs").read_text()

# `<strong> bold </strong>` must not become `** bold **`. Markdown only reads a delimiter pair as
# emphasis while both delimiters touch the text, so `** bold **` renders as literal asterisks and
# leaves the reader unable to tell which end the emphasis was meant to cover. The converter
# therefore defers the opening delimiter until content arrives, and holds whitespace back until it
# knows which side of a delimiter it belongs on.
for helper in ("fn open_emphasis(", "fn write_emphasis_openers(", "fn close_emphasis(", "fn push_marker("):
    assert helper in rich, f"the deferred-delimiter helper {helper} is missing"
assert "\n    pending_space: bool," in rich, "whitespace must be held back, not written where it is read"
assert "fn flush_pending_space(" in rich
assert "self.pending_space = true;" in rich, "source whitespace must defer to the held-back field"
assert "self.flush_pending_space();\n        self.write_emphasis_openers();" in rich, \
    "the held-back space must be placed before the deferred delimiter, not after it"

# Every emphasis tag has to go through the deferred path instead of writing its delimiter inline.
# Iteration 85 moved the four tags onto the resolved-style model, so the pinned construct is now the
# whole arm -- a prefix pin would still pass if one tag were rewired to a different style.
for opening in ("\"mark\" => self.open_emphasis(InlineStyle::highlight()),",
                "\"strong\" | \"b\" => self.open_emphasis(InlineStyle::bold()),",
                "\"em\" | \"i\" => self.open_emphasis(InlineStyle::italic()),",
                "\"del\" | \"s\" | \"strike\" => self.open_emphasis(InlineStyle::strike()),"):
    assert opening in rich, f"this emphasis tag must defer its delimiter: {opening}"
for closing in ("\"mark\" => self.close_emphasis()",
                "\"strong\" | \"b\" => self.close_emphasis()",
                "\"em\" | \"i\" => self.close_emphasis()",
                "\"del\" | \"s\" | \"strike\" => self.close_emphasis()"):
    assert closing in rich, f"this emphasis close must pop the frame stack: {closing}"

# The whitespace regressions themselves.
for regression in ("whitespace_on_both_sides_of_an_emphasis_run_lands_outside_the_delimiters",
                   "leading_whitespace_inside_emphasis_stays_before_the_delimiter",
                   "trailing_whitespace_inside_emphasis_stays_after_the_delimiter",
                   "emphasis_that_never_receives_content_leaves_no_stray_delimiters"):
    assert regression in rich, f"the {regression} regression must stay covered"
PY6'
check "unsafe-code exceptions are confined to the three audited platform modules" bash -c 'python3 -S - <<"PY4"
from pathlib import Path

# The workspace denies unsafe code. Exactly three modules opt back in, and all are pinned by path, so
# a fourth exception anywhere else in the tree fails here rather than at review time. The pasteboard
# reader is the original (Iteration 38/41); the media session joined it in Iteration 50 because the
# `MediaPlayer` remote-command API is reachable only through Objective-C message sends, which
# `objc2` exposes as `unsafe fn`; the in-process spell checker joined in Iteration 84 because
# `NSSpellChecker` takes an out-parameter for the word count. ADR-0043 records the trade and the
# alternatives it rejected; ADR-0115 records the third exception and its bound.
pasteboard = "crates/app/src/rich_clipboard.rs"
media_session = "crates/app/src/platform/media_session.rs"
spellcheck = "crates/app/src/platform/macos_spellcheck.rs"
allowed = {pasteboard, media_session, spellcheck}

lint = Path("Cargo.toml").read_text()
assert "unsafe_code = \"deny\"" in lint, "the workspace must deny unsafe code by default"
assert "unsafe_code = \"forbid\"" not in lint, "forbid cannot be relaxed by the audited modules"

offenders = []
for path in sorted(Path(".").rglob("*.rs")):
    if {"target", "dist", ".git"} & set(path.parts):
        continue
    if "allow(unsafe_code)" in path.read_text(encoding="utf-8", errors="replace"):
        if path.as_posix() not in allowed:
            offenders.append(path.as_posix())
assert not offenders, f"unsafe_code may only be allowed in {sorted(allowed)}: {offenders}"

rich = Path(pasteboard).read_text()
assert rich.count("#![allow(unsafe_code)]") == 1, "exactly one module may opt in"
start = rich.index("mod macos_pasteboard {")
body = rich[start:rich.index("\n}\n", start)]
assert "#![allow(unsafe_code)]" in body, "the allowance must sit on the pasteboard module"
# Iteration 109 added the file-list read beside the flavour read: both are AppKit entry points in
# the same module, and both need an `unsafe` expression for the same reason (the pasteboard type is
# an `extern` static, and the property list is untyped). Pin both counts and both symbol sets so a
# third expression, or a move to another module, still fails here rather than at review time.
assert body.count("unsafe {") == 2, "the pasteboard exception must stay exactly two expressions"
assert "NSPasteboardTypeHTML" in body and "NSPasteboardTypeRTF" in body
assert "propertyListForType(NSFilenamesPboardType)" in body, (
    "the second expression exists for the Finder file list"
)
assert "NSPasteboardTypeFileURL" in body, (
    "the second expression covers the modern single-file fallback"
)

# The media session allowance is bounded the same way: one inner attribute, on the macOS module, and
# no unsafe code anywhere in the platform-neutral half of the file. Without this second half a
# future edit could move the allowance to the top of the module and quietly widen it to the whole
# file, which is exactly the drift pinning by path exists to prevent.
media = Path(media_session).read_text()
assert media.count("#![allow(unsafe_code)]") == 1, "exactly one module may opt in"
assert media.index("mod macos {") < media.index("#![allow(unsafe_code)]"), (
    "the allowance must sit on the macOS module, not on the file"
)
assert media[: media.index("mod macos {")].count("unsafe {") == 0, (
    "the platform-neutral half of the media session must not use unsafe"
)
# The exception has to buy what it claims: the two framework entry points the module exists for.
for symbol in ("MPRemoteCommandCenter", "addTargetWithHandler", "MPNowPlayingInfoCenter", "setPlaybackState"):
    assert symbol in media, f"the media-session exception exists for {symbol}"

# The spell-check allowance is a single FFI boundary too: one `unsafe {` in the whole file, and the
# call it guards must be the scan entry point of the checker. A second `unsafe` block appearing here
# means the exception grew past the one call ADR-0115 records.
spell = Path(spellcheck).read_text()
assert spell.count("#![allow(unsafe_code)]") == 1, "exactly one module may opt in"
assert spell.count("unsafe {") == 1, "the spell-check exception must stay a single expression"
assert "checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount" in spell, (
    "the spell-check exception exists for the checker scan entry point"
)
# And it must not have become a general escape hatch: no raw pointer plumbing beyond the one null
# out-parameter, no `transmute`, no `mem::forget`.
for forbidden in ("transmute", "mem::forget", "as *mut", "as *const", "from_raw_parts"):
    assert forbidden not in spell, f"the spell-check exception must not use {forbidden}"
PY4'
check "settings open in a standalone GPUI window" bash -c 'gq -q "pub struct SettingsWindow" crates/app/src/ui/window && gq -q "pub fn open_settings_window" crates/app/src/bootstrap.rs && gq -A35 "fn open_settings" crates/app/src/ui/window | grep -q "open_settings_window"'

# Iteration 11: Git-history polish, shaped visual-row caret movement, GPUI platform input/IME,
# source-only indentation guides, and persisted selection state.
check "Git history icon follows back and forward controls" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
start=s.index("fn render_topbar")
chunk=s[start:s.index("fn render_tabbar", start)]
assert chunk.index("editor-back") < chunk.index("editor-forward") < chunk.index("render_git_navigation_controls")
PY2'
check "Git history commit action is conditional on active-file changes" bash -c 'python3 -S - <<"PYGH2"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_git_history_popup(")
rest = source[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
popup = source[start:start + 1 + end]
assert "else if self.active_git_file_changed()" in popup, (
    "Commit now appears only when this note has something to commit"
)
PYGH2'
check "Git history active snapshot is visibly selected and stats are right-aligned" bash -c 'python3 -S - <<"PYGH3"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_git_history_popup(")
rest = source[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
popup = source[start:start + 1 + end]
assert "let active = selected || loading" in popup, "the previewed snapshot is visibly selected"
assert "justify_end" in popup, "and the stats sit at the right edge"
PYGH3'
check "Git history header collapses same-day range to one date" bash -c 'python3 -S - <<"PYGH4"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_git_history_popup(")
rest = source[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
popup = source[start:start + 1 + end]
assert "if oldest == newest" in popup, "one day is one date, not a range"
assert "fn git_history_day_label" in source
PYGH4'
check "visual vertical caret movement uses exact shaped TextLayout coordinates" bash -c 'gq -q "fn move_vertical_caret_visual" crates/app/src/ui/window && gq -A95 "fn move_vertical_caret_visual" crates/app/src/ui/window | grep -q "position_for_index" && gq -A95 "fn move_vertical_caret_visual" crates/app/src/ui/window | grep -q "index_for_position" && gq -q "editor_block_layouts" crates/app/src/ui/window'
check "GPUI platform input bridge implements UTF-16 IME contract" bash -c 'gq -q "impl EntityInputHandler for WorkspaceWindow" crates/app/src/ui/window && gq -q "ElementInputHandler::new" crates/app/src/ui/window && gq -q "UTF16Selection" crates/app/src/ui/window && gq -q "CoordinateMapper::new" crates/app/src/ui/window'
check "IME marked-text edits coalesce into one undo transaction" bash -c 'gq -q "replace_composing" crates/core/src/document/editor_adapter.rs && gq -q "composition_undo" crates/core/src/document/editor_adapter.rs && gq -q "ime_composition_updates_form_one_undo_transaction" crates/core/tests/editor_properties.rs'
check "Stage-2 Unicode fixtures cover ZWJ emoji and Japanese composition" bash -c 'gq -q "utf16_roundtrip_handles_zwj_emoji_and_japanese" crates/core/tests/coordinates.rs && gq -q "japanese_ime_composition_replaces_marked_text_without_splitting_utf8" crates/core/tests/editor_properties.rs'
check "editor command keys close transient IME marked state" bash -c 'gq -A28 "let Some(document_id) = self.vault.active_document else" crates/app/src/ui/window | grep -q "finish_ime_composition" || gq -q "A command key ends the current marked-text transaction" crates/app/src/ui/window'
check "IME intermediate text is excluded from autosave and session snapshots" bash -c 'gq -A25 "fn maybe_autosave" crates/app/src/ui/window | grep -q "self.ime_document != Some" && gq -A30 "fn capture_live_view_state_if_changed" crates/app/src/ui/window | grep -q "self.ime_document == Some"'
check "editor indentation guides stop at the real source row" bash -c 'gq -A1200 "fn render_editor_block" crates/app/src/ui/window | grep -q "source_line" && gq -A1200 "fn render_editor_block" crates/app/src/ui/window | grep -q "line_height_px_for_mode(style, reading_mode).*font_scale"'
check "session view state persists selection anchor with schema-1 compatibility" bash -c 'gq -q "selection_anchor_offset: Option<usize>" crates/core/src/session.rs && gq -q "legacy_view_state_without_selection_anchor_deserializes" crates/core/src/session.rs && gq -q "editor_selection_anchor_offset" crates/app/src/ui/window'
check "shaped TextLayout cache is published only after GPUI prepaint" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("impl Render for EditorSurface")
end = s.index("let editor_scrollbar =", start)
chunk = s[start:end]
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in chunk
assert "canvas(" in chunk
assert "EditorRowPrepaintCapture" not in s
paint = Path("crates/app/src/ui/editor_viewport_paint.rs").read_text()
assert "on_prepaint: Option<Rc<dyn Fn(Bounds<Pixels>)>>" not in paint
assert ".filter(|prefix| layout.len()" not in chunk
PY2'
check "all cached TextLayout consumers are downstream of paint-ready cache publication" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in s
consumer = s[s.index("fn bounds_for_range"):s.index("fn character_index_for_point", s.index("fn bounds_for_range"))]
assert ".editor_block_layouts" in consumer and ".borrow()" in consumer
assert "window.handle_input(" in s
start = s.index("if editor_accepts_platform_input")
paint = s[start:s.index("            .child(editor_scrollbar)", start)]
assert "canvas(" in paint and "move |bounds, _, window, app|" in paint and "window.handle_input(" in paint
PY2'
check "invalid IME ranges are inert before composition bookkeeping" bash -c 'gq -A30 "pub fn replace_composing" crates/core/src/document/editor_adapter.rs | grep -q "self.validate_offset(range.start)" && gq -q "rejected_ime_range_does_not_consume_redo_or_start_composition" crates/core/tests/editor_properties.rs'
check "platform UTF-16 adapter rejects stale out-of-document ranges" bash -c 'gq -A45 "fn editor_source_offset_from_utf16" crates/app/src/ui/window | grep -q "if utf16 > total" && gq -q "platform_utf16_boundary_adapter_only_repairs_surrogate_split" crates/app/src/ui/window'
check "keyboard caret navigation keeps shaped caret inside the editor viewport" bash -c 'python3 -S - <<"PYNAV"
from pathlib import Path
import re


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


window = __import__("window_source").text()
edit = fn_body(window, "ensure_active_caret_visible_after_edit")
reveal = fn_body(window, "reveal_active_caret")
assert "self.reveal_active_caret(true)" in edit, (
    "the edit path demands the current projection; the loose one is for plain navigation"
)
assert "self.editor_list.viewport_bounds()" in reveal
assert "caret_visibility_scroll_delta(" in reveal
assert "self.editor_list.scroll_by(" in reveal, (
    "the shaped pass is the one path that resolves a measured distance"
)
assert "caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge" in window
PYNAV'
check "code block outer geometry is stable when fence markers toggle" bash -c 'gq -A35 "fn code_block_rounding" crates/app/src/ui/window | grep -q "OpeningFence => true" && gq -A35 "fn code_block_rounding" crates/app/src/ui/window | grep -q "ClosingFence => true" && gq -q "code_block_rounding_is_stable_when_fence_markers_toggle" crates/app/src/ui/window'


# Iteration 12: code-block/indent fixes, image-backed minimap, and sectioned Spotlight.
check "code block language and copy controls have one opening-surface owner" bash -c 'gq -A35 "fn code_block_copy_range" crates/app/src/ui/window | grep -q "CodeBlockPart::OpeningFence" && gq -q "code_block_header_controls_are_owned_only_by_opening_fence" crates/app/src/ui/window'
check "editor indentation guides use measured editor-font space advance exactly once" bash -c 'gq -q "pub fn indent_guide_step(space_advance: f32)" crates/app/src/ui/editor_block.rs && gq -q "advance(editor_font_id" crates/app/src/ui/window && gq -q "indent_space_advance" crates/app/src/ui/window && gq -q "indent_guide_step(indent_space_advance)" crates/app/src/ui/window && gq -q "indent_guide_step_is_exactly_four_measured_space_cells" crates/app/src/ui/editor_block.rs'
check "minimap v2 research is bundled" bash -c 'test -f docs/architecture/inkvault-minimap-research-v2.md && gq -q "Window::paint_image" docs/architecture/inkvault-minimap-research-v2.md && gq -q "viewport thumb" docs/architecture/inkvault-minimap-research-v2.md'
check "minimap rasterizes a revision/device-keyed bounded atlas into one retained RenderImage" bash -c 'gq -q "pub struct MinimapBitmap" crates/app/src/minimap/rasterizer.rs && gq -q "rasterize_sampled_atlas" crates/app/src/minimap/rasterizer.rs crates/app/src/ui/minimap.rs && gq -q "struct TextureIdentity" crates/app/src/ui/minimap.rs && gq -q "RenderImage::new" crates/app/src/ui/minimap.rs && gq -q "window.drop_image" crates/app/src/ui/minimap.rs && gq -q "window.paint_image" crates/app/src/ui/minimap.rs'
check "minimap viewport highlight is not baked into cached pixels" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/minimap.rs").read_text()
assert s.index("window.paint_image") < s.rindex("window.paint_quad")
assert "separate overlay" in s
PY2'
check "Spotlight research and ADR are bundled" bash -c 'test -f docs/architecture/inkvault-spotlight-research-v1.md && test -f docs/adr/0004-spotlight-unifies-quick-open-sources.md && gq -q "Spotlight" docs/adr/0004-spotlight-unifies-quick-open-sources.md'
check "Cmd Ctrl P Spotlight has commands paths content and frecency recents" bash -c 'gq -q "SearchMode::Spotlight" crates/app/src/models/search_state.rs && gq -q "spotlight_commands" crates/app/src/models/search_state.rs && gq -q "spotlight_paths" crates/app/src/models/search_state.rs && gq -q "spotlight_content" crates/app/src/models/search_state.rs && gq -q "spotlight_recent_files" crates/app/src/models/search_state.rs && gq -q "touch_spotlight_file" crates/core/src/session.rs'
check "Spotlight top commands expose numeric activation and Tab narrowing" bash -c 'gq -A90 "fn handle_spotlight_key" crates/app/src/ui/window | grep -q "1.*2.*3.*4.*5" && gq -A90 "fn handle_spotlight_key" crates/app/src/ui/window | grep -q "\"tab\"" && gq -q "enter_spotlight_scope" crates/app/src/ui/window'
check "Spotlight content search reuses scoped generation-guarded FTS worker" bash -c 'gq -q "pub enum SearchScope" crates/search-index/src/model.rs && gq -q "search_scoped" crates/search-index/src/lib.rs && gq -A60 "fn pending_search_dispatch" crates/app/src/ui/window | grep -q "SearchScope::File" && gq -A60 "fn pending_search_dispatch" crates/app/src/ui/window | grep -q "SearchScope::Folder" && gq -A40 "fn apply_search_result" crates/app/src/ui/window | grep -q "generation == self.search.generation"'
check "late Spotlight content preserves selection by stable item key" bash -c 'gq -q "SpotlightItemKey" crates/app/src/spotlight/model.rs && gq -q "restore_spotlight_selection" crates/app/src/models/search_state.rs && gq -q "late_content_publish_can_restore_selection_by_stable_path_key" crates/app/src/models/search_state.rs'
check "Spotlight frecency is bounded persisted and rename-aware" bash -c 'gq -q "SPOTLIGHT_FRECENCY_LIMIT" crates/core/src/session.rs && gq -q "spotlight_files: Vec<FrecencyEntry>" crates/core/src/session.rs && gq -q "rename_rewrites_spotlight_file_history" crates/core/src/session.rs'
check "Spotlight empty state bootstraps pre-frecency sessions from view-state LRU" bash -c 'gq -A120 "fn refresh_spotlight_fast" crates/app/src/ui/window | grep -q "per_file_cursor_and_scroll_lru" && gq -A120 "fn refresh_spotlight_fast" crates/app/src/ui/window | grep -q "recent_files.len() < 5"'
check "iteration-12 integration decisions are recorded" bash -c 'test -f docs/architecture/inkvault-spotlight-minimap-iteration-12.md && gq -q "source-space geometry" docs/architecture/inkvault-spotlight-minimap-iteration-12.md && gq -q "image-backed" docs/architecture/inkvault-spotlight-minimap-iteration-12.md && gq -q "Explicit deferrals" docs/architecture/inkvault-spotlight-minimap-iteration-12.md'
check "scoped FTS escapes SQL LIKE wildcard path characters" bash -c 'gq -q "escape_like(path" crates/search-index/src/lib.rs && gq -q "ESCAPE" crates/search-index/src/lib.rs && gq -q "folder_scope_escapes_sql_like_wildcards_in_paths" crates/search-index/tests/ranking.rs'


# Iteration 13: Git-history width, minimap geometry, rich clipboard bridge, Spotlight platform input.
check "Git history rows occupy the full list width" bash -c 'python3 -S - <<"PYGH5"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_git_history_popup(")
rest = source[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
popup = source[start:start + 1 + end]
# The row itself: from its id to ten lines below it, which is where its own box is built.
row = "\n".join(popup[popup.index("git-history-row-"):].splitlines()[:10])
assert "w_full()" in row, "a history row spans the list"
assert "mx_1()" not in row, "and keeps no horizontal margin of its own"
PYGH5'
check "short minimap documents keep fixed visual-row pitch from the top" bash -c 'gq -q "MINIMAP_VISUAL_ROW_PITCH_PX" crates/app/src/minimap/rasterizer.rs && gq -q "short_documents_pack_visual_rows_at_the_top_without_vertical_stretch" crates/app/src/minimap/rasterizer.rs'
check "long minimap sampling uses projected visual geometry rather than semantic prominence" bash -c 'gq -q "long_document_sampling_uses_geometric_representatives_including_blank_lines" crates/app/src/minimap/worker.rs && gq -q "visual_row_start" crates/app/src/minimap/model.rs && ! gq -q "existing_priority" crates/app/src/minimap/worker.rs'
check "rich clipboard converter handles inline CSS and CF_HTML payload shapes in-process" bash -c 'python3 -S - <<"PY5"
from pathlib import Path
rich = Path("crates/app/src/rich_clipboard.rs").read_text()
for regression in ("converts_inline_css_rich_text_markers", "ignores_cf_html_prefix_and_script_contents"):
    assert regression in rich, f"the {regression} regression must stay covered"
assert "mod macos_pasteboard" in rich, "the macOS read must be the in-process pasteboard module"
assert "NSPasteboardTypeHTML" in rich and "NSPasteboardTypeRTF" in rich
# ADR-0038 replaced the AppleScript bridge: the «data HTML...» hex envelope only ever existed
# because osascript was in the middle, so both the decoder and the child process are gone.
assert "decode_applescript_html_data" not in rich, "the AppleScript decoder was removed by ADR-0038"
assert "Command::new(\"/usr/bin/osascript\")" not in rich, "the paste path must not spawn osascript"
PY5'
check "Spotlight placeholder is presentation-only and caret is zero-width" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("let placeholder = match scope.as_ref().map(|scope| scope.kind)")
end = s.index("fn render_vault_switcher", start)
chunk = s[start:end]
assert "Placeholder is presentation only" in chunk
# Iteration 101, item 3: the caret is the shared zero-width slot now (ADR-0208). The box takes no
# layout space and the bar is absolute inside it, which is what "zero-width" has meant since
# iteration 94 -- the glyph that used to stand here is what moved the text by a couple of pixels.
assert "caret_slot(" in chunk, "the palette caret is not the shared zero-width slot"
assert "CARET_SLOT_HEIGHT" in chunk, "the slot is not told the field height it annotates"
assert "prompt,\n                                        if self.caret_visible" not in chunk
PY2'
check "Spotlight uses GPUI platform UTF-16 input with marked-text state" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
model = Path("crates/app/src/models/search_state.rs").read_text()
window = __import__("window_source").text()
assert "input_selection_utf16" in model and "input_marked_range_utf16" in model
handler = window[window.index("fn replace_and_mark_text_in_range"):window.index("fn bounds_for_range", window.index("fn replace_and_mark_text_in_range"))]
assert "replace_search_input_text" in handler
render = window[window.index("fn render_spotlight"):window.index("fn render_vault_switcher", window.index("fn render_spotlight"))]
assert "ElementInputHandler::new" in render and "window.handle_input" in render
PY2'
check "Spotlight and global search standard edit actions stay inside the active input" bash -c 'gq -q "copy_search_input_selection" crates/app/src/ui/window && gq -q "paste_search_input_clipboard" crates/app/src/ui/window && gq -A45 "fn on_select_all" crates/app/src/ui/window | grep -q "select_all_search_input" && gq -q "fn search_accepts_platform_input" crates/app/src/ui/window'

check "Iteration 13 integration decisions are recorded" bash -c 'test -f docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && gq -q "stable two-device-pixel pitch" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && gq -q "EntityInputHandler" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && gq -q "data HTML" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md'
check "Iteration 13 report is bundled" test -f docs/iteration_reports/inkvault-iteration-13-report.md

# Iteration 14: projection-faithful minimap, independent viewport/scrollbar geometry, stable thumb.
check "minimap derives visible cells from DisplayMap and the editor 83ch budget" bash -c 'gq -q "build_display_map(source, revision, usize::MAX)" crates/app/src/minimap/worker.rs && gq -q "minimap_effective_max_columns" crates/app/src/ui/window && gq -q "EDITOR_READABLE_COLUMNS as usize" crates/app/src/ui/window'
check "minimap represents wrapped visual rows and tiny character-cell patterns" bash -c 'gq -q "visible_text_wraps_to_the_editor_readable_column_budget" crates/app/src/minimap/worker.rs && gq -q "wrapped_single_source_line_occupies_multiple_minimap_rows" crates/app/src/minimap/rasterizer.rs && gq -q "glyph_pattern" crates/app/src/minimap/worker.rs'
check "minimap viewport keeps stable source geometry while its viewport marker supports explicit dragging" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
view = s[s.index("fn minimap_viewport_rows"):s.index("fn minimap_pointer_ratio")]
assert "editor_scrollbar_units" in view and "visual_row_for_source_units" in view
assert ".bounds_for_item(" not in view
gesture = s[s.index("fn begin_minimap_gesture"):s.index("fn editor_is_historical_preview")]
assert "viewport_marker_fraction" in gesture and "MINIMAP_DRAG_THRESHOLD_PX" in gesture
assert "scrollbar_drag_started" in gesture and "scrollbar_drag_ended" in gesture
ui = Path("crates/app/src/ui/minimap.rs").read_text()
assert ".max(2.0)" in ui and ".max(18.0)" not in ui
PY2'
check "editor scrollbar thumb fraction is stable across measured-row churn" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
units = s[s.index("fn editor_scrollbar_units"):s.index("/// Returns `(origin_y", s.index("fn editor_scrollbar_units"))]
assert "editor_scroll_visible_items" not in units
# Iteration 81 (ADR-0104) superseded the wrap-aware extent of ADR-0084. The extent is now the measured
# capture, and the constraint the old rule protected -- that the thumb must not resize because a row
# was re-shaped -- is met by measuring a *source line*, whose painted height does not change when it is
# re-shaped. No model of wrapping may size it, and the estimate is only the pre-first-paint fallback.
assert "wrap_aware_visible_units" not in units
assert "minimap_snapshot" not in units and "visual_row_count" not in units
assert "viewport_visual_rows.min(total_units)" in units, "the estimate stays the fallback"
branch = s[s.index("ScrollbarKind::Editor => {", s.index("fn scrollbar_metrics")):s.index("fn begin_scrollbar_drag", s.index("fn scrollbar_metrics"))]
assert "editor_scrollbar_frame(" in branch, "the render resolves through the one resolver"
assert "editor_scrollbar_units(" not in branch, "the render may not reconcile the authorities itself"
PY2'
check "reported minimap unused imports are removed" bash -c '! gq -q "pub use model::{MinimapSegmentKind" crates/app/src/minimap/mod.rs && ! gq -q "RenderImage, Rgba, Window" crates/app/src/ui/minimap.rs'
check "Iteration 14 minimap and scroll ownership decisions are recorded" bash -c 'test -f docs/architecture/inkvault-iteration-14-minimap-scroll-model.md && gq -q "visible projection, not raw Markdown classification" docs/architecture/inkvault-iteration-14-minimap-scroll-model.md && gq -q "separate systems" docs/architecture/inkvault-iteration-14-minimap-scroll-model.md'
check "Iteration 14 report is bundled" test -f docs/iteration_reports/inkvault-iteration-14-report.md


# Iteration 15: exact source-range Live Preview, Obsidian-style rich paste, independent minimap
# viewport/follow model, stable scrollbar units, and bounded embedded data-image rendering.
check "inline Live Preview reveal is scoped to exact source ranges" bash -c 'gq -q "build_display_map_with_cursor" crates/core/src/display_map/builder.rs && gq -q "inline_reveal_spans_at" crates/core/src/display_map/builder.rs && gq -q "cursor_reveals_only_the_inline_construct_it_is_inside" crates/core/tests/display_map_golden.rs && gq -q "cursor_reveal_cache_signature_changes_only_at_inline_boundaries" crates/core/tests/display_map_golden.rs'
check "Markdown highlight survives collapsed delimiters as semantic boundaries" bash -c 'gq -q "HiddenHighlight" crates/core/src/display_map/model.rs && gq -q "project_highlight" crates/core/src/display_map/builder.rs && gq -q "MARKDOWN_HIGHLIGHT_BG" crates/app/src/ui/editor_block.rs && gq -q "highlight_delimiters_hide_without_destroying_nested_strong_projection" crates/core/tests/display_map_golden.rs'
check "rich clipboard preserves Obsidian-style marks brackets and list continuation" bash -c 'gq -q "preserves_browser_citation_brackets_and_literal_stars" crates/app/src/rich_clipboard.rs && gq -q "generic_block_css_does_not_invent_semantic_bold_but_span_css_does" crates/app/src/rich_clipboard.rs && gq -q "list_line_breaks_keep_obsidian_style_continuation_indent" crates/app/src/rich_clipboard.rs && gq -q "block_content_inside_list_stays_under_the_list_item" crates/app/src/rich_clipboard.rs && gq -q "mark_tag_maps_to_obsidian_highlight_syntax" crates/app/src/rich_clipboard.rs'
check "embedded image cache identity is computed during DisplayMap projection" bash -c 'gq -q "EmbeddedImageContentKey" crates/core/src/display_map/model.rs && gq -q "content_key: embedded_image_content_key(target)" crates/core/src/display_map/builder.rs && gq -q "let key = source_of_bytes.cache_key(image.content_key)" crates/app/src/ui/window && ! gq -q "fn inline_image_key" crates/app/src/inline_image.rs && gq -q "Self::DataUri(_) | Self::Formula { .. } =>" crates/app/src/inline_image.rs && gq -q "projected.unwrap_or_else(|| self.hash_identity())" crates/app/src/inline_image.rs'
check "embedded data-image decoding is bounded coalesced and non-networked" bash -c 'gq -q "inkvault-inline-image" crates/app/src/inline_image.rs && gq -q "MAX_IMAGE_DIMENSION: u32 = 8192" crates/app/src/inline_image.rs && gq -q "MAX_DECODED_IMAGE_BYTES: usize = 64 \* 1024 \* 1024" crates/app/src/inline_image.rs && gq -q "INLINE_IMAGE_CACHE_MAX_BYTES: usize = 128 \* 1024 \* 1024" crates/app/src/inline_image.rs && gq -q "last_access" crates/app/src/inline_image.rs && gq -q "evict_ready_to_fit" crates/app/src/inline_image.rs && gq -q "one_content_key_coalesces_waiters_across_document_revisions" crates/app/src/inline_image.rs && gq -q "https://example.com/image.png" crates/app/src/inline_image.rs && gq -q "window.drop_image" crates/app/src/ui/window'
check "minimap owns exact source-to-visual prefix and fixed-pitch sticky window" bash -c 'gq -q "source_visual_starts" crates/app/src/minimap/model.rs && gq -q "MINIMAP_VISUAL_ROW_PITCH_PX: u32 = 2" crates/app/src/minimap/model.rs && gq -q "minimap_scroll_geometry" crates/app/src/ui/minimap.rs && gq -q "minimap_map_offset" crates/app/src/ui/minimap.rs && gq -q "source_to_visual_mapping_remains_exact_when_raster_rows_are_sampled" crates/app/src/minimap/worker.rs'
check "scrollbar extent is measured from the painted rows and no wrap model sizes it" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
units = s[s.index("fn editor_scrollbar_units"):s.index("/// Returns `(origin_y", s.index("fn editor_scrollbar_units"))]
assert "source_line_count" in units
assert "visible_units" in units and "within_item" in units
# Iteration 81 (ADR-0104) superseded the wrap-aware extent of ADR-0084, and the "never read the minimap
# snapshot" clause of iteration 15 stands again: a model of wrapping may not size the thumb. The extent
# is the measured capture, so neither the snapshot nor the old scaling helper may appear here.
assert "minimap_snapshot" not in units and "visual_row_count" not in units
assert "wrap_aware_visible_units" not in units
scroll = Path("crates/app/src/ui/window/editor_scroll.rs").read_text()
frame = scroll[scroll.index("pub(super) fn editor_scrollbar_frame_units"):scroll.index("/// What one captured editor row contributes")]
assert "observed_visible_units" in frame, "the extent must come from the capture"
assert "stable_visible_units" in frame, "the estimate must remain the fallback"
contrib = scroll[scroll.index("pub(super) fn observed_line_contribution"):scroll.index("pub(super) fn editor_wrap_columns")]
assert "line_source + hidden_above" in contrib, "the top is the line, not the block span"
assert "span" not in contrib, "a block span may not multiply a line hidden fraction"
PY2'
check "the wrap model reads the width the editor shaped at" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
model = s[s.index("fn minimap_effective_max_columns"):s.index("fn minimap_should_reserve")]
assert "editor_wrap_columns.get()" in model, "the model must read the published width"
assert "minimap_max_columns" in model, "the setting survives only as the pre-first-frame answer"
assert model.index("editor_wrap_columns.get()") < model.index("minimap_max_columns"), "the published width answers first"
# The published number is the width the rows are shaped at, from the same two values: a model computed
# from anything else describes a different document than the one on screen.
assert "editor_wrap_columns(readable_width, ch_advance)" in s, "published from the shaped width"
assert "self.editor_wrap_columns" in s and ".set(" in s
PY2'
check "inline range reveal refinement is recorded by accepted ADR-0005" bash -c 'test -f docs/adr/0005-inline-live-preview-reveals-by-source-range.md && gq -q "Status:\*\* Accepted" docs/adr/0005-inline-live-preview-reveals-by-source-range.md && gq -q "supersedes the handbook" docs/adr/0005-inline-live-preview-reveals-by-source-range.md'
check "Iteration 15 architecture and report are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-15-minimap-rich-preview.md && test -f docs/iteration_reports/inkvault-iteration-15-report.md'


# Iteration 16: warning cleanup + narrow local WASM DocumentTransform plugin foundation.
check "Iteration 15 warning-only minimap/image leftovers are removed" bash -c '! grep -q -e "visual_start_ratio_for_source_line" -e "visual_end_ratio_for_source_line" -e "source_line_for_visual_ratio" crates/app/src/minimap/model.rs && gq -A8 "pub struct PreparedImage" crates/app/src/ui/editor_block.rs | grep -q "pub source:" && grep -q "image.source.start.0..image.source.end.0" crates/app/src/ui/window/editor_render.rs'
check "plugin runtime is an isolated crate with no app/core/GPUI dependency" bash -c 'test -f crates/plugin-runtime/src/lib.rs && gq -q "wasmtime.workspace = true" crates/plugin-runtime/Cargo.toml && ! gq -Eq "inkvault-core|inkvault-app|inkvault-search-index|gpui" crates/plugin-runtime/Cargo.toml'
check "DocumentTransform WIT is one-shot value-in value-out with no live document authority" bash -c 'gq -q "run: func(input: transform-input)" wit/document-transform.wit && ! grep -q -e "resource document" -e "apply-edits" -e "snapshot:" wit/document-transform.wit && cmp -s wit/document-transform.wit sdk/wit/document-transform.wit'
check "host owns transform identity revision validation and one-transaction mutation" bash -c 'gq -q "pub expected_revision: Revision" crates/app/src/plugins/transform.rs && gq -q "pub document_id: DocumentId" crates/app/src/plugins/transform.rs && gq -q "apply_batch_as_transaction" crates/core/src/document/editor_adapter.rs && gq -q "stale_or_overlapping_batch_is_inert" crates/core/src/document/editor_adapter.rs'
check "local plugin install is fail-closed app-owned and supports enable disable uninstall" bash -c 'gq -q "reject_symlink(selected)" crates/app/src/plugins/store.rs && gq -q "fs::rename(&staging, &final_dir)" crates/app/src/plugins/store.rs && gq -q "pub fn set_enabled" crates/app/src/plugins/store.rs && gq -q "pub fn uninstall" crates/app/src/plugins/store.rs && gq -q "installed_bytes_are_immutable_until_the_plugin_is_removed" crates/app/src/plugins/store.rs && gq -q "install_rejects_symlinked_selected_component" crates/app/src/plugins/store.rs'
check "plugin execution stays off GPUI foreground behind bounded per-plugin lanes" bash -c 'gq -q "async_channel::bounded::<PluginWorkerRequest>" crates/app/src/plugins/worker.rs && gq -q "inkvault-plugin-dispatch" crates/app/src/plugins/worker.rs && gq -q "inkvault-plugin-lane" crates/app/src/plugins/worker.rs && gq -q "sync_channel" crates/app/src/plugins/worker.rs && gq -q "PluginWorkerRequest::Run" crates/app/src/plugins/worker.rs'
check "Settings and activity rail expose the complete local plugin lifecycle" bash -c 'gq -q "Install local plugin" crates/app/src/ui/window && gq -q "set_plugin_enabled" crates/app/src/ui/window && gq -q "uninstall_plugin" crates/app/src/ui/window && gq -q "run_plugin_command_from_settings" crates/app/src/ui/window && gq -q "rail_commands" crates/app/src/ui/window && gq -q "result discarded" crates/app/src/ui/window'
check "Rust SDK is dogfooded by the buildable Markdown Cleanup example" bash -c 'gq -q "inkvault-plugin-sdk" plugins/markdown-cleanup/Cargo.toml && gq -q "impl DocumentTransform for MarkdownCleanupPlugin" plugins/markdown-cleanup/src/lib.rs && gq -q "example_plugin_logic_runs_through_the_public_sdk_contract" plugins/markdown-cleanup/src/lib.rs && gq -q "wasm32-wasip2" plugins/markdown-cleanup/Justfile && test -f plugins/markdown-cleanup/README.md'
check "Markdown Cleanup keeps protected ranges and explicit lossy data URI behavior" bash -c 'gq -q "fn is_protected_start" crates/markdown-cleanup/src/lib.rs && gq -q "looks_like_base64_img_html" crates/markdown-cleanup/src/lib.rs && gq -q "both_modes_preserve_fenced_code_and_physical_line_breaks" crates/markdown-cleanup/src/lib.rs && gq -q "raw_html_base64_image_is_removed_but_other_raw_html_is_preserved" crates/markdown-cleanup/src/lib.rs'
check "Iteration 16 plugin activation boundary and implementation note are recorded" bash -c 'test -f docs/adr/0006-experimental-document-transform-plugin-runtime.md && gq -q "production/community release activation remains gated" docs/adr/0006-experimental-document-transform-plugin-runtime.md && test -f docs/architecture/inkvault-iteration-16-plugin-platform.md && test -f docs/architecture/inkvault-plugins-markdown-cleanup-supplement-v2.md'
check "Iteration 16 report is bundled" test -f docs/iteration_reports/inkvault-iteration-16-report.md


# Iteration 18 correction pass: measured scroll hot paths, minimap hit ownership/code surfaces,
# and Editor block-focus discoverability after target-host testing.
check "Iteration 18 keeps one source snapshot allocation per document revision" bash -c 'gq -q "struct SourceSnapshotCache" crates/app/src/models/editor_view_state.rs && gq -q "source_snapshot(document_id, revision" crates/app/src/ui/window && gq -q "source_snapshot_is_loaded_once_per_revision" crates/app/src/models/editor_view_state.rs'
check "editor scroll root no longer rescans full document for status or source" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
prepare = s[s.index("    fn prepare_editor_surface("):s.index("    fn render_editor(", s.index("    fn prepare_editor_surface("))]
status = s[s.index("    fn render_status("):s.index("    fn render_spotlight_row(", s.index("    fn render_status("))]
assert ".source_snapshot(" in prepare
assert ".source_snapshot(" in status
assert "split_whitespace().count()" not in status
assert ".chars().count()" not in status
PY2'
check "editor and transform preview overdraw are bounded like viewport prefetch" bash -c 'gq -q "EDITOR_LIST_OVERDRAW_PX: f32 = 96.0" crates/app/src/ui/window && gq -q "TRANSFORM_PREVIEW_OVERDRAW_PX: f32 = 96.0" crates/app/src/ui/window && ! gq -q "px(720.0)" crates/app/src/ui/window'
check "32ms session capture does not request a second repaint for every crossed line" bash -c 'gq -A55 "fn capture_live_view_state_if_changed" crates/app/src/ui/window | grep -q "visual_state_changed" && ! gq -A55 "fn capture_live_view_state_if_changed" crates/app/src/ui/window | grep -q "return session_changed"'
check "editor list does not deep-clone VisualBlock for every materialized row" bash -c '! gq -Fq "map_for_list.blocks[index].clone()" crates/app/src/ui/window && gq -q "block_index: usize" crates/app/src/ui/window && gq -q "fn block(&self) -> &VisualBlock" crates/app/src/ui/window'
# Iteration 64 made the control two elements (a visual label and an invisible hit cover), so the
# click sits further below the range than it used to; the window is wide enough for the block and
# still ends well before the next branch, which owns no click of its own.
check "code-copy payload allocation is deferred until click" bash -c 'gq -q "fn code_block_copy_range" crates/app/src/ui/window && ! gq -q "fn code_block_copy_text" crates/app/src/ui/window && gq -A110 "if let Some(copy_range)" crates/app/src/ui/window | grep -q "on_click" && gq -A110 "if let Some(copy_range)" crates/app/src/ui/window | grep -q "to_owned()"'
check "the full-pane plugin preview skips the fully occluded workspace and transform stores pre-split cached lines" bash -c 'gq -q "rows: Arc<\[crate::plugins::transform::TransformPreviewRow\]>" crates/app/src/ui/window && gq -q "let transform_preview_open = self.pending_transform_preview.is_some()" crates/app/src/ui/window && gq -q "let shell = if transform_preview_open {" crates/app/src/ui/window && test "$(count_lines "let shell = if transform_preview_open {" crates/app/src/ui/window)" -eq 1 && ! gq -q "plugin_command_picker_open" crates/app/src/ui/window'
check "minimap has foreground wheel ownership and platform input is scoped to editor text surface" bash -c 'gq -q "editor-minimap-interaction" crates/app/src/ui/window && gq -A30 "editor-minimap-interaction" crates/app/src/ui/window | grep -q "stop_propagation" && gq -q "editor-scroll-surface" crates/app/src/ui/window && gq -A75 "if editor_accepts_platform_input" crates/app/src/ui/window | grep -q "window.handle_input"'
check "minimap code gray differs from editor background and paints fenced surfaces" bash -c 'gq -q "background: bgra(BG_EDITOR)" crates/app/src/ui/minimap.rs && gq -q "code_background: bgra(MINIMAP_CODE_BG)" crates/app/src/ui/minimap.rs && gq -q "code_surface_is_visually_distinct_from_minimap_background" crates/app/src/ui/minimap.rs && gq -q "fenced_code_rows_keep_continuous_code_surface_background" crates/app/src/minimap/rasterizer.rs'
check "Editor focus control is visible in the top command bar and has command/menu fallbacks" bash -c 'gq -A130 "fn render_topbar" crates/app/src/ui/window | grep -q "render_editor_focus_control" && ! gq -A130 "fn render_topbar" crates/app/src/ui/window | grep -q "render_reading_mode_control" && gq -q "ToggleEditorFocus" crates/app/src/commands.rs && gq -q "cmd-shift-enter.*ToggleEditorFocus" crates/app/src/keymap.rs && gq -q "Focus Editor.*ToggleEditorFocus" crates/app/src/platform/app_menu.rs && gq -q "editor.toggle_focus" crates/app/src/spotlight/commands.rs'
check "Editor focus icon asset is bundled and registered" bash -c 'test -s crates/app/assets/icons/focus-expand.svg && gq -q "focus-expand.svg" crates/app/src/assets.rs && gq -q "FOCUS_EXPAND" crates/app/src/ui/icons.rs'
check "Iteration 18 performance note records Nexus child-view and shaping findings" bash -c 'gq -q "Entity<PaneView>" docs/architecture/inkvault-render-performance-iteration-18.md && gq -q "ShapedLine" docs/architecture/inkvault-render-performance-iteration-18.md && gq -q "occluded" docs/architecture/inkvault-render-performance-iteration-18.md'
check "original build verification documentation remains in the result" test -f docs/build/verification.md
check "Iteration 18 report is bundled" test -f docs/iteration_reports/inkvault-iteration-18-report.md

# Iteration 19: focus-shell correction, document-authoritative scrollbar, compact minimap,
# lightweight fenced syntax families, and externalized Finder-style vault labels.
check "Iteration 19 focus accessor is consumed without dead-code warning" bash -c 'gq -A6 "fn editor_focus_mode_active" crates/app/src/ui/window | grep -q "is_active(WorkspaceBlockTarget::Editor)"'
check "Iteration 19 minimap raster test has an explicit pixel array type" bash -c 'gq -q "let pixel = |x: usize, y: usize| -> \[u8; 4\]" crates/app/src/minimap/rasterizer.rs'
check "focus shell keeps the top command bar while hiding tabs sidebar and hidden minimap work" bash -c 'gq -q "let topbar = self.render_topbar(window, cx)" crates/app/src/ui/window && gq -q "!editor_focus_active && shell.tabs_visible" crates/app/src/ui/window && gq -q "!editor_focus_active && shell.sidebar_visible" crates/app/src/ui/window && gq -A18 "fn minimap_should_reserve" crates/app/src/ui/window | grep -q "editor_focus_mode_active" && gq -A18 "fn maybe_dispatch_minimap" crates/app/src/ui/window | grep -q "editor_focus_mode_active"'
check "the editor page controls live in the top command bar instead of a floating overlay" bash -c 'gq -q "fn render_editor_page_controls" crates/app/src/ui/window && gq -q "self.render_editor_page_controls(cx)" crates/app/src/ui/window && ! gq -q "editor-scroll-to-top-floating" crates/app/src/ui/window'
# Iteration 89 narrowed the last clause: the scrollbar's extent and position stay whole-document
# source units (the pixel APIs are still banned outright), but `max_offset_for_scrollbar` is read in
# exactly one place — `editor_list_measured_scroll_px` — where it answers "is there scrollable
# distance at all?", which is a question about the same prepaint that no source unit can answer.
# ADR-0143.
check "editor scrollbar position and drag use whole-document source authority" bash -c 'gq -q "fn scrollbar_progress_from_units" crates/app/src/ui/window && gq -q "block_index_for_source_line" crates/app/src/ui/window && gq -q "document_scrollbar_progress_uses_stable_whole_document_units" crates/app/src/ui/window && ! gq -q "\.scroll_px_offset_for_scrollbar()" crates/app/src/ui/window && test "$(count_lines "\.max_offset_for_scrollbar()" crates/app/src/ui/window)" -eq 1 && gq -q "fn editor_list_measured_scroll_px" crates/app/src/ui/window'
check "reading mode applies CommonMark soft and hard line-break semantics" bash -c 'gq -q "build_reading_display_map" crates/core/src/display_map/builder.rs && gq -q "reading_hard_break_marker" crates/core/src/display_map/builder.rs && gq -q "reading_mode_collapses_commonmark_soft_line_breaks_to_spaces" crates/core/tests/display_map_golden.rs && gq -q "reading_mode_preserves_commonmark_hard_line_breaks_without_markers" crates/core/tests/display_map_golden.rs'
check "focus control uses a borderless two-diagonal-arrow icon" bash -c 'gq -q "M10 14 5.5 18.5" crates/app/assets/icons/focus-expand.svg && gq -q "M14 10 18.5 5.5" crates/app/assets/icons/focus-expand.svg && ! gq -A30 "fn render_editor_focus_control" crates/app/src/ui/window | grep -q "border_1"'
check "scroll-to-top uses a short cancellable animation" bash -c 'gq -q "SCROLL_TO_TOP_FRAMES" crates/app/src/ui/window && gq -q "SCROLL_TO_TOP_FRAME" crates/app/src/ui/window && gq -A80 "fn scroll_editor_to_top" crates/app/src/ui/window | grep -q "Timer::after" && gq -A80 "fn scroll_editor_to_top" crates/app/src/ui/window | grep -q "powi(3)"'
check "minimap defaults compact with readable-column gutters and distinct code blocks" bash -c 'gq -q "MINIMAP_DEFAULT_WIDTH: f32 = 48.0" crates/core/src/session.rs && gq -q "MINIMAP_WIDTH_MIN: f32 = 40.0" crates/core/src/session.rs && gq -q "MINIMAP_CODE_BG" crates/app/src/ui/minimap.rs && gq -q "text_texture_keeps_readable_column_gutters_instead_of_stretching_edge_to_edge" crates/app/src/minimap/rasterizer.rs'
check "fenced syntax covers Rust Java Python and other aliases without a new syntax dependency" bash -c 'gq -q "Some(\"java\")" crates/app/src/ui/syntax.rs && gq -q "Some(\"python\")" crates/app/src/ui/syntax.rs && gq -q "Some(\"rust\")" crates/app/src/ui/syntax.rs && gq -q "java_python_and_sql_fences_receive_language_specific_spans" crates/app/src/ui/syntax.rs && ! gq -Eq "syntect|tree-sitter-(rust|java|python)" Cargo.toml'
check "Finder-style labels persist outside vault and follow rename delete lifecycle" bash -c 'test -f crates/core/src/vault/decorations.rs && gq -q "ProjectDirs::from(\"io\", \"inkvault\", \"InkVault\")" crates/core/src/vault/decorations.rs && gq -q "AtomicWriteFile::open" crates/core/src/vault/decorations.rs && gq -q "rewrite_path_prefix" crates/app/src/ui/window && gq -q "remove_path_prefix" crates/app/src/ui/window && gq -q "context-tree-label-picker" crates/app/src/ui/window'
check "Iteration 19 decisions and architecture note are recorded" bash -c 'test -f docs/adr/0008-vault-ui-decorations-live-outside-the-vault.md && test -f docs/architecture/inkvault-iteration-19-focus-minimap-labels-syntax.md && gq -q "Iteration 19 shell-composition amendment" docs/adr/0007-transient-workspace-block-focus-mode.md'
check "Iteration 19 report is bundled" test -f docs/iteration_reports/inkvault-iteration-19-report.md

# Iteration 20: app-owned native Theme Family JSON, semantic GPUI tokens, safe local install/live
# preview, and focus-aware Git history anchoring.
check "Iteration 20 removes the stale lowercase point import" bash -c '! gq -Eq "canvas, div, fill, font, img, list, point," crates/app/src/ui/window'
check "theme settings separate appearance mode from light and dark identities with legacy migration" bash -c 'gq -q "pub struct ThemeSelection" crates/core/src/session.rs && gq -q "pub mode: ThemeModePreference" crates/core/src/session.rs && gq -q "Compat::Legacy" crates/core/src/session.rs && gq -q "InkVault Classic Dark" crates/core/src/session.rs'
check "theme runtime is app-owned and dependency-neutral" bash -c 'test -f crates/app/src/theme/mod.rs && test -f crates/app/src/theme/registry.rs && gq -q "pub struct GlobalTheme" crates/app/src/theme/mod.rs && gq -q "pub struct ThemeRegistry" crates/app/src/theme/registry.rs && ! gq -Eq "gpui-component|gpui-themes" crates/app/Cargo.toml Cargo.toml'
check "portable Classic and Aurora theme families are bundled JSON assets" bash -c 'test -s crates/app/assets/themes/inkvault-classic.json && test -s crates/app/assets/themes/inkvault-aurora.json && gq -q "InkVault Classic Dark" crates/app/assets/themes/inkvault-classic.json && gq -q "Aurora Night" crates/app/assets/themes/inkvault-aurora.json && gq -q "themes/inkvault-classic.json" crates/app/src/assets.rs'
check "theme files use versioned hex-only refinements and safe per-file diagnostics" bash -c 'gq -q "THEME_SCHEMA: &str = \"inkvault://schemas/themes/v1\"" crates/app/src/theme/loader.rs && gq -q "MAX_THEME_FILE_BYTES" crates/app/src/theme/loader.rs && gq -q "expected #RRGGBB or #RRGGBBAA" crates/app/src/theme/color.rs && gq -q "unknown color token" crates/app/src/theme/model.rs'
check "local themes live outside vault and install/reload from Settings" bash -c 'gq -q "config_dir().map(|path| path.join(\"themes\"))" crates/app/src/theme/loader.rs && gq -q "fn install_local_theme" crates/app/src/ui/window && gq -q "Install JSON" crates/app/src/ui/window && gq -q "Reload themes" crates/app/src/ui/window'
check "theme selector previews in memory and commits or rolls back explicitly" bash -c 'gq -q "fn preview_theme_variant" crates/app/src/ui/window && gq -q "theme::preview_selection" crates/app/src/ui/window && gq -q "fn commit_theme_preview" crates/app/src/ui/window && gq -q "fn cancel_theme_preview" crates/app/src/ui/window && gq -q "on_window_should_close" crates/app/src/bootstrap.rs'
check "semantic theme roles cover editor tab-bar syntax and icon surfaces" bash -c 'gq -q "ThemeColorRole::EditorBackground" crates/app/src/theme/mod.rs && gq -q "ThemeColorRole::TabBarBackground" crates/app/src/theme/mod.rs && gq -q "ThemeColorRole::IconMuted" crates/app/src/theme/mod.rs && gq -q "TextStyleId::Body => EDITOR_TEXT.into()" crates/app/src/ui/editor_block.rs'
check "minimap texture invalidates on theme generation without source reprojection" bash -c 'gq -q "theme_generation: u64" crates/app/src/ui/minimap.rs && gq -q "theme::generation(cx)" crates/app/src/ui/window && gq -q "background: bgra(BG_EDITOR)" crates/app/src/ui/minimap.rs'
check "Git-history popup anchor derives from top chrome and the current right document-control cluster" bash -c 'gq -q "let git_popup_right = EDITOR_TOOLBAR_HORIZONTAL_PADDING" crates/app/src/ui/window && gq -q "let popup_top = NORMAL_TOPBAR_HEIGHT" crates/app/src/ui/window && gq -q "TABBAR_HEIGHT" crates/app/src/ui/window && gq -q "right(rems(git_popup_right / 16.0))" crates/app/src/ui/window'
check "Iteration 20 theme decision supplement and implementation note are recorded" bash -c 'test -f docs/adr/0009-native-json-color-theme-registry.md && test -f docs/architecture/inkvault-color-themes-supplement-v1.md && test -f docs/architecture/inkvault-iteration-20-theme-implementation-note.md && gq -q "ThemeSelection" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 20 report is bundled" test -f docs/iteration_reports/inkvault-iteration-20-report.md


# Iteration 21: configurable fenced-code typography, virtualized line numbers, normal rename text
# operations, physical Git-history anchors, and host-owned edit-plan diff for WASM transforms.
check "Iteration 21 persists a separate fenced-code font and optional line numbers" bash -c 'gq -q "pub code_font_family: String" crates/core/src/session.rs && gq -q "pub show_line_numbers: bool" crates/core/src/session.rs && gq -q "FontSettingTarget::Code" crates/app/src/ui/window && gq -q "Line numbers" crates/app/src/ui/window'
check "fenced-code and whole-document code rows use code font while prose can keep editor font" bash -c 'gq -q "let text_font_family = if prepared.use_code_font" crates/app/src/ui/window && gq -q "font_family(code_font_family.to_owned())" crates/app/src/ui/window && gq -q "font_family(text_font_family.to_owned())" crates/app/src/ui/window'
check "line numbers keep physical file identity separate from fenced-code local numbering" bash -c 'gq -q "pub code_line_number: Option<usize>" crates/core/src/display_map/model.rs && ! gq -q "gutter_line_number" crates/core/src/display_map/model.rs && gq -q "line.code_line_number = Some(body_line)" crates/core/src/display_map/builder.rs && gq -q "let value = block.line_index.saturating_add(1)" crates/app/src/ui/window && gq -q "block.code_line_number.map" crates/app/src/ui/window && gq -q "left(px(0.0))" crates/app/src/ui/window && gq -q "border_b_1" crates/app/src/ui/window && ! gq -q "max_w(px(readable_width + line_number_gutter_width" crates/app/src/ui/window'
check "code-block toggle is a GPUI action with section-key and ANSI physical-key bindings" bash -c 'gq -q "ToggleCodeBlock" crates/app/src/commands.rs && gq -q "cmd-§.*ToggleCodeBlock" crates/app/src/keymap.rs && gq -q "cmd-\`.*ToggleCodeBlock" crates/app/src/keymap.rs && gq -q "toggle_markdown_code_block" crates/core/src/document/editor_adapter.rs && gq -q "markdown_code_block_toggle_expands_selection_to_physical_lines_as_one_undo" crates/core/tests/editor_properties.rs'
check "rename fields support UTF-8-safe selection clipboard and shaped mouse caret" bash -c 'gq -q "selection_anchor: Option<usize>" crates/app/src/ui/window && gq -q "copy_rename_selection" crates/app/src/ui/window && gq -q "paste_rename_clipboard" crates/app/src/ui/window && gq -q "index_for_position(event.position)" crates/app/src/ui/window && gq -q "rename_selection_replacement_is_utf8_safe" crates/app/src/ui/window'
check "Git history switches preserve a physical top-source-line anchor" bash -c 'gq -q "preview_source_line_anchor" crates/app/src/models/git_state.rs && gq -q "fn current_editor_top_source_line" crates/app/src/ui/window && gq -q "pending_scroll_source_line = source_line_anchor" crates/app/src/ui/window && gq -q "block_index_for_source_line(source_line)" crates/app/src/ui/window && gq -q "block_index_for_source_line(999)" crates/core/tests/display_map_golden.rs'
check "transform diff is host-derived once paired in one ListState and absent from guest ABI" bash -c 'gq -q "pub fn build_preview_diff" crates/app/src/plugins/transform.rs && gq -q "No frame replays edits" crates/app/src/plugins/transform.rs && gq -q "rows: Arc<\[crate::plugins::transform::TransformPreviewRow\]>" crates/app/src/ui/window && gq -q "transform_diff_list: ListState" crates/app/src/ui/window && gq -q "plugin-transform-diff-scroll" crates/app/src/ui/window && gq -q "ThemeColorRole::Success" crates/app/src/theme/mod.rs && ! tree_grep_q "diff" wit sdk/rust/inkvault-plugin-sdk/src'
check "Iteration 21 correction removes obsolete compact preview dead code" bash -c '! gq -q "fn compact_preview" crates/app/src/plugins/transform.rs'
# Iteration 93 item 9 moved the readable column from a pixel number to a layout constraint: the block
# is `w_full()` capped by `EditorColumnWidths::cap`, which taffy resolves inside the pass that is
# running, so a widening is obeyed by the frame that first sees it. The invariant is the same one the
# original guard stated: the gutter is drawn outside the column and never added to it.
check "line-number chrome never expands the authoritative readable editor width" bash -c 'gq -q "when_some(column_widths.cap, |content, cap| content.max_w(px(cap)))" crates/app/src/ui/window && gq -q "struct EditorColumnWidths" crates/app/src/ui/window && gq -q "resolved: readable_width," crates/app/src/ui/window && gq -q "code_local_gutter" crates/app/src/ui/window && ! gq -q "max_w(px(readable_width + line_number_gutter_width" crates/app/src/ui/window'
check "plugin rail opens a host-owned command picker for multi-command transforms" bash -c 'gq -q "struct PluginCommandPicker" crates/app/src/ui/window && gq -q "open_plugin_command_picker_or_run" crates/app/src/ui/window && gq -q "plugin-command-picker" crates/app/src/ui/window && gq -q "Choose a command. The note changes only after you review and press Apply." crates/app/src/ui/window'
check "plugin execution worker warms enabled components and reuses one WASI linker" bash -c 'gq -q "pub fn preload_component" crates/plugin-runtime/src/lib.rs && gq -q "linker: Linker<HostState>" crates/plugin-runtime/src/lib.rs && gq -q "plugin component warm-up finished" crates/app/src/plugins/worker.rs && gq -q "plugin_worker.warm_component" crates/app/src/ui/window'
check "editor font metrics are cached inside the isolated editor surface" bash -c 'gq -q "struct EditorFontMetricsCache" crates/app/src/ui/window && gq -q "struct EditorSurface" crates/app/src/ui/window && gq -q "fn editor_text_metrics" crates/app/src/ui/window && gq -q "self.editor_text_metrics(workspace, window, document_code_like)" crates/app/src/ui/window && ! gq -q "self.editor_text_metrics(window)" crates/app/src/ui/window'
check "editor ListState scroll invalidates a child entity instead of WorkspaceWindow" bash -c 'gq -q "editor_surface: Entity<EditorSurface>" crates/app/src/ui/window && gq -q "cx.observe(&workspace, |_, _, cx| cx.notify())" crates/app/src/ui/window && gq -A320 "impl Render for EditorSurface" crates/app/src/ui/window | grep -q "let editor_list = list(workspace.editor_list.clone()" && gq -A90 "fn render_editor(&mut self" crates/app/src/ui/window | grep -q "child(editor_surface)" && ! gq -A90 "fn render_editor(&mut self" crates/app/src/ui/window | grep -q "let editor_list = list"'
check "static editor row preparation uses a bounded generation-keyed cache" bash -c 'gq -q "EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize = 2048" crates/app/src/ui/window && gq -q "struct EditorPreparedBlockCache" crates/app/src/ui/window && gq -q "fn editor_block_has_dynamic_decorations" crates/app/src/ui/window && gq -q "projection_generation" crates/app/src/ui/window && gq -q "EDITOR_PREPARED_BLOCK_CACHE_LIMIT \* 4" crates/app/src/ui/window && gq -q "if self.entries.len() < EDITOR_PREPARED_BLOCK_CACHE_LIMIT" crates/app/src/ui/window'
check "static single-line rows reuse bounded GPUI shaped lines and direct paint" bash -c 'gq -q "EDITOR_SHAPED_LINE_CACHE_LIMIT: usize = 1024" crates/app/src/ui/window && gq -q "struct EditorShapedLineCache" crates/app/src/ui/window && gq -q "fn editor_block_is_shaped_line_eligible" crates/app/src/ui/window && gq -q "shape_editor_static_line" crates/app/src/ui/window && gq -q "text_system().shape_line" crates/app/src/ui/window && gq -q "paint_line.paint_background" crates/app/src/ui/window && gq -q "paint_line.paint(canvas_bounds.origin" crates/app/src/ui/window && gq -q "EditorTextLayout::Rich" crates/app/src/ui/window'
check "editor scroll prelude has no whole-projection sizing scan" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("impl Render for EditorSurface")
end = s.index("let editor_list = list(workspace.editor_list.clone()", start)
chunk = s[start:end]
assert ".blocks.iter()" not in chunk
assert "map.source_line_count.max(1).to_string().len()" in chunk
PY2'
check "line gutter preserves physical source numbers and reserves narrow-window clearance" bash -c 'gq -q "editor_gutter_uses_physical_source_lines_while_code_keeps_local_numbers" crates/core/tests/display_map_golden.rs && gq -q "reading_projection_keeps_code_local_numbers_separate_from_source_line_identity" crates/core/tests/display_map_golden.rs && gq -q "row_horizontal_padding = if show_line_numbers" crates/app/src/ui/window && gq -q "EDITOR_HORIZONTAL_PADDING.max(line_number_gutter_width / ui_zoom + 24.0)" crates/app/src/ui/window && ! gq -q "physical_line} · {code_line" crates/app/src/ui/window'
check "Markdown Cleanup exposes partial/full behavior with annotations and protected code" bash -c 'gq -q "partial cleanup" crates/markdown-cleanup/src/lib.rs && gq -q "full cleanup" crates/markdown-cleanup/src/lib.rs && gq -q "Links:" crates/markdown-cleanup/src/lib.rs && gq -q "canonical_list_marker_edit" crates/markdown-cleanup/src/lib.rs && gq -q "full_cleanup_removes_headings_emphasis_and_strike_but_keeps_code_quotes" crates/markdown-cleanup/src/lib.rs && gq -q "both_modes_preserve_fenced_code_and_physical_line_breaks" crates/markdown-cleanup/src/lib.rs && gq -q "Clean Markdown: Partial" plugins/markdown-cleanup/plugin.toml && gq -q "Clean Markdown: Full" plugins/markdown-cleanup/plugin.toml'
check "mdformat thematic-break decision is documented and regression guarded" bash -c 'test -f docs/architecture/inkvault-iteration-21-editor-transform-note.md && gq -q "70-character underscore" docs/architecture/inkvault-iteration-21-editor-transform-note.md && gq -q "thematic_breaks_are_left_byte_identical" crates/markdown-cleanup/src/lib.rs'
check "Iteration 21 ADR clarification and handbook amendment are recorded" bash -c 'gq -q "Iteration 21 clarification — host-owned derived diff" docs/adr/0006-experimental-document-transform-plugin-runtime.md && gq -q "35.1. Iteration 21 editor/transform implementation amendment" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 21 report is bundled" test -f docs/iteration_reports/inkvault-iteration-21-report.md


# Iteration 22: viewport interaction consolidation, complete transform previews, large cleanup
# batching, corrected dual line-number gutters, and persistent/default-aware font settings.
check "Iteration 22 editor rows expose geometry but viewport owns pointer listeners" bash -c 'gq -q "struct EditorPointerRowLayout" crates/app/src/ui/window && gq -q "editor_pointer_rows" crates/app/src/ui/window && python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("let editor_list = list(workspace.editor_list.clone()")
b=s.index("let editor_scrollbar = render_editor_surface_scrollbar", a)
chunk=s[a:b]
assert ".on_mouse_down(" not in chunk
assert ".on_mouse_move(" not in chunk
c=s.index("let mut editor_scroll_surface", b)
d=s.index(".child(editor_list.w_full().h_full())", c)
viewport=s[c:d]
assert viewport.count(".on_mouse_down(") >= 2
assert ".on_mouse_move(" in viewport
PY2'
check "Iteration 22 avoids empty guide nodes and caches direct-painted number glyphs" bash -c 'gq -q "if indent_guides > 0" crates/app/src/ui/window && gq -q "EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize = 8192" crates/app/src/ui/window && gq -q "struct EditorNumberShapeCache" crates/app/src/ui/window && gq -q "fn shape_editor_number" crates/app/src/ui/window && gq -q "fn editor_shaped_number_canvas" crates/app/src/ui/window'
check "Iteration 22 coalesces durable scroll-session bookkeeping away from the 32ms pump" bash -c 'gq -q "LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration = Duration::from_millis(250)" crates/app/src/ui/window && gq -q "last_live_view_state_capture: Option<Instant>" crates/app/src/ui/window && gq -A70 "fn capture_live_view_state_if_changed" crates/app/src/ui/window | grep -q "capture_active_view_state.*immediately" && gq -A70 "fn capture_live_view_state_if_changed" crates/app/src/ui/window | grep -q "last_live_view_state_capture"'
check "Iteration 22 transform preview is complete linear and background-built" bash -c 'gq -q "pub fn build_preview_diff(source: &str, edits: &\\[SourceTextEdit\\])" crates/app/src/plugins/transform.rs && ! tree_grep_q "6000|max_chars" crates/app/src/plugins && gq -q "preview_diff_keeps_complete_large_documents_without_character_cutoff" crates/app/src/plugins/transform.rs && gq -q "plugin_preview_build_in_flight" crates/app/src/ui/window && gq -q "background_executor().spawn" crates/app/src/ui/window && gq -q "complete transform preview prepared" crates/app/src/ui/window'
check "Iteration 22 cleanup merges protected ranges and batches nearby edits for WIT transport" bash -c 'gq -q "fn merge_ranges" crates/markdown-cleanup/src/lib.rs && gq -q "fn coalesce_edit_batches" crates/markdown-cleanup/src/lib.rs && gq -q "CLEANUP_BATCH_MAX_REPLACEMENT_BYTES" crates/markdown-cleanup/src/lib.rs && gq -q "large_cleanup_batches_many_tiny_edits_for_component_transport" crates/markdown-cleanup/src/lib.rs && gq -q "output.edits.len() < 100" crates/markdown-cleanup/src/lib.rs'
check "Iteration 22 keeps Pulley runtime boundary explicit instead of silently enabling Cranelift" bash -c 'gq -q "PluginRuntimeFactory::new(RuntimeEngine::Pulley)" crates/app/src/plugins/worker.rs && gq -q "Cranelift is not an automatically accepted fallback" docs/adr/0006-experimental-document-transform-plugin-runtime.md'
check "Iteration 22 font-catalog contract survives the Iteration 25 PT default restoration" bash -c 'gq -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && gq -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && gq -q "crate::assets::BUNDLED_FONT_FAMILIES" crates/app/src/font_catalog.rs && gq -q "schema_two_iteration24_defaults_migrate_to_pt_without_overwriting_custom_fonts" crates/core/src/session.rs'
check "Iteration 22 standalone Settings has clickable virtualized font selector and default resets" bash -c 'gq -q "fn render_standalone_font_picker" crates/app/src/ui/window && gq -q "settings-font-open-" crates/app/src/ui/window && gq -q "font_picker_list: ListState" crates/app/src/ui/window && gq -q "reset_font_family" crates/app/src/ui/window && gq -q "reset_font_size" crates/app/src/ui/window && gq -q "settings-font-reset-" crates/app/src/ui/window && gq -q "settings-size-reset-" crates/app/src/ui/window'
check "Iteration 22 Settings remembers its last category across windows" bash -c 'gq -q "pub last_settings_section: SettingsSectionPreference" crates/core/src/session.rs && gq -q "SettingsSection::from_preference(settings.last_settings_section)" crates/app/src/ui/window && gq -q "fn remember_section" crates/app/src/ui/window && gq -q "this.app.settings.last_settings_section = section.preference()" crates/app/src/ui/window'
check "Iteration 22 implementation note and report are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-22-performance-settings-note.md && test -f docs/iteration_reports/inkvault-iteration-22-report.md && gq -q "35.2. Iteration 22" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 22 compile correction preserves weak handle after row closure and stateful picker scrolling" bash -c 'gq -q "let row_workspace_weak = workspace_weak.clone();" crates/app/src/ui/window && gq -A300 "let row_workspace_weak = workspace_weak.clone();" crates/app/src/ui/window | grep -q "row_workspace_weak.clone()" && gq -q "render_editor_surface_scrollbar(workspace, workspace_weak.clone())" crates/app/src/ui/window && gq -A8 "let mut commands = div()" crates/app/src/ui/window | grep -q "id(\"plugin-command-picker-scroll\")"'

check "Iteration 25 bundled font payloads restore PT while retaining Inter/JetBrains alternatives" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
import hashlib, tomllib
root=Path("crates/app/assets/fonts")
manifest=tomllib.loads((root/"manifest.toml").read_text())
fonts=manifest.get("font", [])
assert len(fonts)==9, len(fonts)
for item in fonts:
    path=root/item["path"]
    data=path.read_bytes()
    assert len(data)==item["bytes"], path
    assert hashlib.sha256(data).hexdigest()==item["sha256"], path
    assert len(data)>100_000, path
assert len(list(root.rglob("*.ttf")))==9
for family in ["pt-sans", "pt-mono", "inter", "jetbrains-mono"]:
    assert (root/family/"OFL.txt").is_file()
PY2
 gq -q "pub fn register_bundled_fonts" crates/app/src/assets.rs && gq -q "text_system().add_fonts(fonts)" crates/app/src/assets.rs && gq -q "assets::register_bundled_fonts(cx);" crates/app/src/main.rs'
check "Iteration 25 bundled PT families are defaults and both editor presets are exposed" bash -c 'gq -q "BUNDLED_FONT_FAMILIES:.*PT Sans.*PT Mono.*Inter.*JetBrains Mono" crates/app/src/assets.rs && gq -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && gq -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && gq -q "Font presets" crates/app/src/ui/window && gq -q "apply_editor_font_preset" crates/app/src/ui/window'

check "Iteration 22 wrapped continuations preserve list and leading-indent paragraph alignment" bash -c 'gq -q "leading_indent_prefix_byte" crates/app/src/ui/editor_block.rs && gq -q "plain_leading_tabs_and_spaces_form_a_hanging_wrap_prefix" crates/app/src/ui/editor_block.rs && gq -q "or_else(|| leading_indent_prefix_byte(&text))" crates/app/src/ui/editor_block.rs && gq -q "let prefix_layout = EditorTextLayout::Rich(prefix.layout().clone())" crates/app/src/ui/window && gq -q "plain_indented_continuations_keep_the_rendered_indent" crates/app/src/minimap/worker.rs'
check "Iteration 22 small plugin command pickers fit complete cards without scrolling" bash -c 'gq -q "fn render_plugin_command_picker" crates/app/src/ui/window && python3 -S - <<"PY22A"
from pathlib import Path
source = __import__("window_source").text()
start = source.index(".id(\"plugin-command-picker-scroll\")")
# The viewport chain, ending where the first card begins. This was a 1600-character window, and
# Iteration 64 lengthened the chain with a comment until the window stopped reaching its own
# subject -- a windowed grep that no longer spans the construct it names is the failure mode this
# slice removes. The end anchor is the card element id, which the chain cannot contain.
body = source[start:source.index(".id(element_id)", start)]
# The pre-Iteration-48 form of this rule was `when(command_count > 4, …overflow_y_scroll())`: a
# count threshold decided whether the list scrolled. That threshold could not see the reported case
# -- the second card of a *two*-command plugin running past the dialog -- so ADR-0041 replaced it
# with a bound. The invariant this guard exists for is unchanged: a short command list must be
# exactly its content height, so there is nothing to scroll and no card is clipped.
assert ".flex_initial()" in body, "grow 0 keeps a short command list at its content height"
assert ".flex_1()" not in body, "a growing viewport adds empty scrollable space below a short list"
assert ".flex_grow()" not in body, "a growing viewport adds empty scrollable space below a short list"
# Iteration 64: the bound is a `ui_px` length, not a `rems` one, so it grows with the interface font
# size the way the text it bounds does. See the chooser unit guard below for the rule.
assert ".max_h(ui_px(&self.app.settings, 400.0))" in body, "a long list is bounded so the dialog never runs past the window"
PY22A'
check "Iteration 24 titlebar drag ownership stays on intentionally blank top-command/tab-bar regions" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("fn render_topbar")
b=s.index("fn render_tabbar", a)
chunk=s[a:b]
bc=s[s.index("fn render_document_breadcrumbs"):a]
assert "drag_pad(" in chunk
assert "drag_pad(" in bc
# Iteration 90, item 6: the header text is a drag region too, so the modified label the reader
# can see also moves the window. Control areas are built only in caption.rs.
assert "drag_text(" in bc
assert ".child(self.history_button(" in chunk
assert ".child(self.render_document_breadcrumbs(cx))" in chunk
assert ".child(self.render_document_more_control(cx))" in chunk
PY2'
check "Iteration 22 tree row hover spans full sidebar width" bash -c 'gq -A14 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window | grep -q "\.w_full()" && gq -A35 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window | grep -q "\.hover(move |style|" && gq -A35 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window | grep -q "bg(BG_HOVER)"'

# Iteration 23: virtual filename title, non-navigating current-file Spotlight, robust packaging,
# pinned plugin authoring preflight, local-link cleanup and managed external-file workspace.
check "Iteration 25 inline filename title never mutates long names and rename reconciliation remaps scan-local FileIds" bash -c 'gq -q "fn render_inline_title_block" crates/app/src/ui/window && ! gq -q "INLINE_TITLE_MAX_CHARS" crates/app/src/ui/window && ! gq -q "Filename was truncated" crates/app/src/ui/window && gq -q "pub fn remap_file_identity" crates/app/src/models/vault_model.rs && gq -A75 "fn apply_reconciled_vault" crates/app/src/ui/window | grep -q "remap_file_identity" && gq -q "begin_rename_on(file_id, RenameSurface::Header)" crates/app/src/ui/window && gq -A80 "AppEvent::ItemCreated" crates/app/src/ui/window | grep -q "focus_editor_body_start()" && ! gq -A80 "AppEvent::ItemCreated" crates/app/src/ui/window | grep -q "begin_rename_on(file_id, RenameSurface::Header)" && gq -A80 "AppEvent::ItemCreated" crates/app/src/ui/window | grep -q "created_note_is_on_screen"'
check "Iteration 23 Spotlight current-file scope highlights without selectable navigation rows" bash -c 'gq -q "SearchCurrentFile" crates/app/src/spotlight/commands.rs && gq -q "CurrentFile" crates/app/src/spotlight/model.rs && gq -q "fn enter_current_file_spotlight_scope" crates/app/src/ui/window && gq -q "Type text to highlight matches in yellow. Enter does not navigate." crates/app/src/ui/window && gq -q "current_file_spotlight_scope_is_highlight_only_and_has_no_selectable_rows" crates/app/src/models/search_state.rs'
check "Iteration 23 macOS packaging selects config explicitly and cross-platform release workflows stay manual" bash -c 'grep -q "scripts/package_macos.sh" Justfile .github/workflows/manual-packages.yml .github/workflows/release-macos.yml && grep -q "cargo packager --config" scripts/package_macos.sh && test -f scripts/package_portable.py && test -f scripts/install-portable.sh && test -f scripts/install-portable.ps1 && python3 -S - <<"PY2"
from pathlib import Path
import json
config = json.loads(Path("packager.json").read_text())
assert config.get("name"), "packager.json must declare name or cargo-packager fails with ENOTDIR"
# cargo resolves external subcommands through $CARGO_HOME/bin as well as PATH, so asking cargo for
# the subcommand finds a `cargo install`-ed packager on a host whose PATH points straight at a
# rustup toolchain directory. Probing for a `cargo-packager` binary rejects exactly that host.
packaging = Path("scripts/package_macos.sh").read_text()
# Comments are excluded: the prose above the probe names the rejected idiom on purpose, and only
# what the script actually executes decides whether the probe is correct.
code = "\n".join(line for line in packaging.splitlines() if not line.lstrip().startswith("#"))
assert "cargo packager --version" in code, "locate cargo-packager through the cargo subcommand"
assert "command -v cargo-packager" not in code, "a bare PATH probe rejects a cargo-installed packager"
assert "have cargo-packager" not in code, "a bare PATH probe rejects a cargo-installed packager"
for name in ("manual-packages.yml", "release-macos.yml"):
    path=Path(".github/workflows") / name
    text=path.read_text()
    assert "workflow_dispatch:" in text, path
    for trigger in ("push:", "pull_request:", "schedule:"):
        assert trigger not in text, (path, trigger)
PY2'
check "Iteration 51 package config declares the Markdown association while cargo-packager formats stay APP-only" bash -c 'python3 -S - <<"PY2"
import json
from pathlib import Path
c=json.loads(Path("packager.json").read_text())
assert "app" in c["formats"], c["formats"]
# Both formats are still delivered, but by two different tools. The image is written by
# scripts/package_macos.sh with `hdiutil create -srcfolder`, from the bundle the packager just
# produced. The cargo-packager DMG path shells out to create-dmg, which mounts the volume, needs a
# Finder automation grant and leaves the mount behind when it fails -- and it builds a second
# bundle for the image, so the bytes a recipient opens are not the bytes that were verified.
assert "dmg" not in c["formats"], "packager.json must not ask cargo-packager for a DMG"
packaging = Path("scripts/package_macos.sh").read_text()
assert "hdiutil create" in packaging, "the macOS script must write the disk image with hdiutil"
assert "export INKVAULT_FORMATS=app" in packaging, "the script must pin the packager to the app format"
# Iteration 51 registers the association that Iteration 23 deferred. The exact JSON shape matters:
# cargo-packager 0.11.8 derives its Config with `rename_all = "camelCase"` and
# `deny_unknown_fields`, and FileAssociation names the extension list `extensions` (not `ext`), with
# `role` required. Measured by running the packager against a scratch config and reading the emitted
# Info.plist, which contained CFBundleTypeExtensions ["md", "markdown"] and CFBundleTypeRole Editor.
associations = c["fileAssociations"]
assert len(associations) == 1, associations
assert associations[0]["extensions"] == ["md", "markdown"], associations[0]
assert associations[0]["role"] == "editor", associations[0]
# Assert against the payload the script would actually write, not its source text: the registry key
# is written inside a Python string literal, so the source carries an escaped `Software\\Classes`
# while the emitted script carries `Software\Classes`. Reading the constant removes that ambiguity.
import importlib.util
spec = importlib.util.spec_from_file_location("inkvault_package_portable", "scripts/package_portable.py")
portable = importlib.util.module_from_spec(spec)
spec.loader.exec_module(portable)
assert "MimeType=text/markdown;text/x-markdown;" in portable.LINUX_DESKTOP_ENTRY, "Linux archive must carry a desktop entry"
assert "Exec=inkvault %F" in portable.LINUX_DESKTOP_ENTRY, "the desktop entry must take file arguments"
assert "xdg-mime default inkvault.desktop text/markdown" in portable.LINUX_INSTALL_SCRIPT, "Linux install script must claim the mime type"
assert "Software\\Classes" in portable.WINDOWS_INSTALL_SCRIPT, "Windows archive must register the association under HKCU"
assert "HKCU:" in portable.WINDOWS_INSTALL_SCRIPT, "and it must be a per-user registration"
assert "shell\\open\\command" in portable.WINDOWS_INSTALL_SCRIPT, "and it must name the open verb"
release=Path("docs/release/cross-platform-packaging.md").read_text()
research=Path("docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md").read_text()
assert "Application::on_open_urls" in release
# The research doc is the record of the Iteration 23 deferral *and* of Iteration 51 resolving it, so
# it must carry both halves and must no longer claim the association is disabled.
assert "association was deferred" in research, "the research doc must record the Iteration 23 deferral"
assert "the deferral is resolved" in research, "and that Iteration 51 resolved it"
assert "association disabled" not in research, "the stale Iteration 23 claim must be gone"
PY2'
check "Iteration 23 plugin authoring preflight pins rustup toolchain and WASI target" bash -c 'gq -q "TOOLCHAIN=\"1.99.1\"" scripts/plugin-preflight.sh && gq -q "TARGET=\"wasm32-wasip2\"" scripts/plugin-preflight.sh && gq -q "PLUGIN_TOOLCHAIN={{toolchain}} bash.*scripts/plugin-cargo.sh" plugins/markdown-cleanup/Justfile && gq -q "just cargo build.*--target wasm32-wasip2" plugins/markdown-cleanup/Justfile && gq -q "plugin-sample-preflight" Justfile && gq -q "wasm32-wasip2" docs/plugins/quickstart.md'
check "Iteration 23 cleanup keeps localhost and non-routable HTTP links inline as code" bash -c 'gq -q "fn is_local_or_non_routable_url" crates/markdown-cleanup/src/lib.rs && gq -q "fn local_link_replacement" crates/markdown-cleanup/src/lib.rs && gq -q "localhost_and_private_links_stay_inline_as_code_instead_of_annotations" crates/markdown-cleanup/src/lib.rs && gq -q "special_non_routable_ranges_are_not_moved_to_links_appendix" crates/markdown-cleanup/src/lib.rs && gq -q "public_links_keep_existing_numbered_annotation_behavior" crates/markdown-cleanup/src/lib.rs'
check "Iteration 23 external workspace is marked private cached bounded and conflict checked" bash -c 'gq -q "EXTERNAL_FILE_MAX_BYTES: u64 = 64 \* 1024 \* 1024" crates/core/src/external_workspace.rs && gq -q "EXTERNAL_WORKSPACE_MARKER" crates/core/src/external_workspace.rs && gq -q "export_external_entry" crates/core/src/external_workspace.rs && gq -q "external file changed since it was imported; refusing to overwrite" crates/core/src/external_workspace.rs && gq -q "empty_dirty_cache_is_not_replaced_on_reimport" crates/core/src/external_workspace.rs && gq -q "is_external_workspace_root" crates/app/src/bootstrap.rs'
check "Iteration 23 external workspace autosaves mirrors and explicit save alone exports original" bash -c 'gq -q "mark_cache_saved" crates/app/src/ui/window && gq -q "pending_external_exports" crates/app/src/ui/window && gq -q "pending_external_save_targets" crates/app/src/ui/window && gq -q "fn spawn_external_export" crates/app/src/ui/window && gq -q "export_external_entry_to" crates/app/src/ui/window && gq -q "SaveIntent::Explicit" crates/app/src/ui/window && gq -q "create_unsourced_mirror" crates/app/src/ui/window && gq -q "FileOperationKind::Move" crates/app/src/ui/window'
check "Iteration 23 external bootstrap locks before shared-cache import and scans after import" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/bootstrap.rs").read_text()
a = s.index("pub fn prepare_external_and_open")
b = s.index("pub fn prepare_and_open", a)
chunk = s[a:b]
assert chunk.index("VaultInstanceLock::acquire(&root)") < chunk.index("prepare_external_workspace(&paths)") < chunk.index("prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)")
PY2'
check "Iteration 23 external cache enforces the 64 MiB guard again before outward export" bash -c 'gq -A14 "pub fn export_external_entry" crates/core/src/external_workspace.rs | grep -q "read_external_text(&cache_path)" && gq -q "oversized_cache_is_never_exported_to_the_original" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up exposes Temporary files without polluting remembered vaults" bash -c 'gq -q "vault-switcher-system-temporary" crates/app/src/ui/window && gq -q "landing-open-temporary-vault" crates/app/src/ui/window && gq -q "fn open_system_external_vault" crates/app/src/ui/window && gq -A14 "let external_workspace = init.external_session.clone" crates/app/src/ui/window | grep -q "if external_workspace.is_none()" && gq -A14 "let external_workspace = init.external_session.clone" crates/app/src/ui/window | grep -q "remember_vault"'
check "Iteration 23/25 external mirrors retain stable identity through schema-3 language metadata and move repair" bash -c 'gq -q "const SESSION_VERSION: u32 = 3" crates/core/src/external_workspace.rs && gq -q "pub entry_id: String" crates/core/src/external_workspace.rs && gq -q "pub mirror_file_name: String" crates/core/src/external_workspace.rs && gq -q "pub original_path: Option<PathBuf>" crates/core/src/external_workspace.rs && gq -q "pub language: DocumentLanguage" crates/core/src/external_workspace.rs && gq -q "rewrite_cache_path_prefix" crates/core/src/external_workspace.rs && gq -q "legacy_v1_session_migrates_without_losing_original_or_mirror" crates/core/src/external_workspace.rs && gq -q "moved_mirror_repairs_path_without_losing_external_identity" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up unsourced mirrors autosave locally and Save As attaches source" bash -c 'gq -q "create_unsourced_mirror_entry" crates/core/src/external_workspace.rs crates/app/src/ui/window && gq -q "display_name_from_source" crates/core/src/external_workspace.rs && gq -q "prompt_for_new_path" crates/app/src/ui/window && gq -q "unsourced_mirror_gets_title_from_content_and_can_attach_source" crates/core/src/external_workspace.rs && gq -q "unsourced_save_as_never_overwrites_existing_target" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up never removes the only unsourced durable copy as history" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=Path("crates/core/src/external_workspace.rs").read_text()
a=s.index("pub fn remove_external_entry_if_safe")
b=s.index("fn import_one", a)
chunk=s[a:b]
assert chunk.index("refresh_missing_entries(root, session)?") < chunk.index("status() != ExternalFileStatus::Synced")
assert "unsourced_mirror_cannot_be_removed_as_history_without_an_external_copy" in s
PY2'
check "Iteration 23 follow-up avoids stale background full-session overwrite" bash -c 'gq -q "ExternalWorkspaceEntryCreated" crates/app/src/app_events.rs crates/app/src/ui/window && ! gq -q "ExternalWorkspaceSessionUpdated" crates/app/src/app_events.rs crates/app/src/ui/window && gq -q "create_unsourced_mirror_entry" crates/app/src/ui/window && gq -q "save_external_session(&self.vault.root.native, session)" crates/app/src/ui/window'
check "Iteration 23 follow-up edit mode uses uniform text metrics while reading mode retains typography" bash -c 'gq -q "font_px_for_mode" crates/app/src/ui/editor_block.rs crates/app/src/ui/window && gq -q "line_height_px_for_mode" crates/app/src/ui/editor_block.rs crates/app/src/ui/window && gq -q "edit_mode_uses_one_text_metric_for_headings_code_and_body" crates/app/src/ui/editor_block.rs && gq -q "if reading_mode" crates/app/src/ui/window'
check "Iteration 23 follow-up physical line gutter is viewport-left with thin row separators" bash -c 'gq -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window | grep -q "left(px(0.0))" && gq -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window | grep -q "border_b_1" && gq -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window | grep -q "border_color(BORDER)"'
check "Iteration 23 architecture decisions and release guide are bundled" bash -c 'test -f docs/adr/0010-managed-external-file-workspace.md && test -f docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md && test -f docs/release/cross-platform-packaging.md && gq -q "35.3. Iteration 23" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "ADR-0010" docs/adr/README.md'
check "Iteration 23 report is bundled" test -f docs/iteration_reports/inkvault-iteration-23-report.md


# Iteration 24: integrated virtual title, presentation toggles, new defaults, optional tabs,
# unified left sidebar, metadata-owned managed-file search/display, and safe hover-X discard.
check "Iteration 24 presentation toggles survive the current settings schema" bash -c 'gq -q "pub limit_editor_width: bool" crates/core/src/session.rs && gq -q "pub show_markdown_source: bool" crates/core/src/session.rs && gq -q "pub show_tabs: bool" crates/core/src/session.rs && gq -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && gq -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && gq -q "APP_SETTINGS_SCHEMA: u32 = 14" crates/core/src/session.rs'
check "Iteration 24 Show source is a cached projection presentation mode" bash -c 'gq -q "build_display_map_with_source_mode" crates/core/src/display_map/builder.rs crates/core/src/display_map/mod.rs crates/app/src/models/editor_view_state.rs && gq -q "show_source" crates/app/src/models/editor_view_state.rs && gq -q "projection_cache_distinguishes_show_source_mode" crates/app/src/models/editor_view_state.rs && gq -q "show_source_projection_reuses_cache_across_caret_motion" crates/app/src/models/editor_view_state.rs && gq -q "show_source_mode_keeps_markdown_markers_and_fences_visible_without_caret_focus" crates/core/tests/display_map_golden.rs'
check "Iteration 24 width toggle reuses measured readable column and viewport" bash -c 'gq -q "limit_editor_width" crates/app/src/ui/window && gq -q "available_content_width" crates/app/src/ui/window && gq -q "readable_width_cap" crates/app/src/ui/window'
check "Iteration 24 title lives in first virtual row and uses shaped hit testing" bash -c 'gq -q "render_inline_title_block" crates/app/src/ui/window && gq -q "let inline_title = (index == 0)" crates/app/src/ui/window && gq -A220 "fn render_inline_title_block" crates/app/src/ui/window | grep -q "rename_cursor_for_position" && gq -A20 "fn rename_cursor_for_position" crates/app/src/ui/window | grep -q "index_for_position" && ! gq -q "root.child(inline_title).child(body)" crates/app/src/ui/window'
check "Iteration 25 keeps PT bundle metadata while retaining Inter and JetBrains Mono alternatives" bash -c 'gq -q "BUNDLED_FONT_FAMILIES:.*PT Sans.*PT Mono.*Inter.*JetBrains Mono" crates/app/src/assets.rs && gq -q "pt-sans/PTSans-Regular.ttf" crates/app/src/assets.rs crates/app/assets/fonts/manifest.toml && gq -q "pt-mono/PTMono-Regular.ttf" crates/app/src/assets.rs crates/app/assets/fonts/manifest.toml && test -f crates/app/assets/fonts/pt-sans/OFL.txt && test -f crates/app/assets/fonts/pt-mono/OFL.txt' 
check "Iteration 24/25 left activity rail and tree share one vault-owned sidebar visibility" bash -c 'gq -q "!editor_focus_active && shell.sidebar_visible" crates/app/src/ui/window && gq -q "presentation.sidebar_visible = self.app.sidebar_visible" crates/app/src/ui/window && ! gq -q "normal_sidebar_visible" crates/app/src/ui/window'
check "Iteration 24 tabs are optional and top command bar owns document controls" bash -c 'gq -q "show_tabs: false" crates/core/src/session.rs && gq -q "fn render_tabbar" crates/app/src/ui/window && gq -q "render_document_more_control" crates/app/src/ui/window && gq -q "ContextMenuTarget::Document" crates/app/src/ui/window && test -f docs/adr/0012-top-command-bar-optional-tab-strip.md'
check "Iteration 24 managed search uses metadata display names instead of opaque mirror names" bash -c 'gq -q "refresh_external_quick_open_items" crates/app/src/ui/window && gq -q "external_index_names" crates/app/src/ui/window && gq -q "display_name_for_search_path" crates/app/src/ui/window && gq -q "title_override_is_the_match_surface_when_present" crates/core/src/quick_open.rs'
check "Iteration 24 managed status dot is left of label and explicit discard never deletes original" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
# Re-pinned by ADR-0086: the mark is one shared control now. The tree still splices it into the row
# *before* the label, and the 6 px dot still lives inside the control 18 px slot.
row=s[s.index("let external_status_mark = external_status.map"):]
row=row[: row.index(".child(label.flex_1())")]
assert ".when_some(external_status_mark, |line, control| line.child(control))" in row, (
    "the status mark is drawn left of the label"
)
control=s[s.index("fn external_status_control("):]
control=control[: control.index("\n}\n")]
assert ".size(rems(6.0 / 16.0))" in control and ".size(rems(18.0 / 16.0))" in control, (
    "a 6 px mark in an 18 px slot"
)
assert "request_remove_external_entry" in s and "render_external_close_prompt" in s
core=Path("crates/core/src/external_workspace.rs").read_text()
assert "pub fn discard_external_entry" in core
assert "explicit_discard_removes_only_the_mirror_and_metadata" in core
PY2'
check "Iteration 24 architecture amendment and research are bundled" bash -c 'gq -q "35.4. Iteration 24" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-24-editor-shell-search-research.md && gq -q "ADR-0011" docs/adr/README.md && gq -q "ADR-0012" docs/adr/README.md'


# Iteration 25: rename identity repair, bounded menu placement, PT defaults/presets, system window
# state, per-document languages, vault-owned presentation state and manual tree ordering.
# Iteration 98 replaced the hand-written clamp with a measured anchor, which keeps the same promise
# without a height constant: the panel is measured and capped against the live viewport.
check "Iteration 25 document menu clamps to the live window viewport" bash -c 'gq -A70 "fn render_context_menu" crates/app/src/ui/window | grep -q "window.viewport_size()" && gq -A70 "fn render_context_menu" crates/app/src/ui/window | grep -q "anchored()" && gq -A70 "fn render_context_menu" crates/app/src/ui/window | grep -q "max_h(px(tallest))"'
check "Iteration 25 system window database restores native fullscreen before main-window creation" bash -c 'gq -q "struct MainWindowState" crates/core/src/session.rs && gq -q "system-state.sqlite" crates/core/src/session.rs && gq -q "WindowBounds::Fullscreen" crates/app/src/bootstrap.rs && gq -q "on_window_should_close" crates/app/src/bootstrap.rs && gq -q "persist_main_window_state" crates/app/src/bootstrap.rs'
check "Iteration 25 external language metadata survives opaque mirror extensions and drives projection" bash -c 'gq -q "pub enum DocumentLanguage" crates/core/src/external_workspace.rs && gq -q "pub language: DocumentLanguage" crates/core/src/external_workspace.rs && gq -q "pub documents: Vec<VaultDocumentMetadata>" crates/core/src/vault/metadata.rs && gq -q "sync_external_document_languages(&mut init, &prepared.session)" crates/app/src/bootstrap.rs && test "$(grep -c "sync_external_document_languages(&mut init, &prepared.session)" crates/app/src/bootstrap.rs)" -eq 2 && gq -q "projection_for_language" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && gq -q "build_plain_display_map" crates/core/src/display_map/builder.rs && gq -q "whole_document_code_uses_code_font_and_syntax_without_fenced_chrome" crates/app/src/ui/editor_block.rs'
check "Iteration 25 vault presentation is resolved before cold-open and in-window replacement" bash -c 'gq -q "pub struct VaultPresentationSettings" crates/core/src/vault/metadata.rs && gq -A40 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "presentation.apply_to_app_settings" && gq -A22 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "resolve_workspace_presentation" && gq -A22 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "theme::commit_selection" && gq -A80 "fn spawn_workspace_switch" crates/app/src/ui/window | grep -q "resolve_workspace_presentation" && gq -A80 "fn spawn_workspace_switch" crates/app/src/ui/window | grep -q "theme::commit_selection" && gq -q "fn persist_vault_presentation" crates/app/src/ui/window && gq -A45 "fn persist_vault_presentation" crates/app/src/ui/window | grep -q "editor_focus_path"'
check "Iteration 25 new vaults start from product presentation defaults and system sidebar is hidden" bash -c 'gq -A35 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "VaultPresentationSettings::default()" && gq -A35 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "!managed_external"'
check "Iteration 25 manual tree drag persists order and new items follow the active sibling" bash -c 'gq -q "Self::Manual" crates/core/src/session.rs && gq -q "manual_tree_order" crates/core/src/vault/metadata.rs crates/app/src/ui/file_tree.rs && gq -q "fn finish_tree_drag" crates/app/src/ui/window && gq -q "move_manual_path_before" crates/app/src/ui/window crates/app/src/ui/file_tree.rs && gq -q "Manual file order enabled" crates/app/src/ui/window && gq -q "fn reconcile_manual_created_paths" crates/app/src/ui/window && gq -q "visible_rows_with_manual_order" crates/app/src/ui/window'
check "Iteration 25 macOS temp-path tests compare canonical spellings" bash -c 'gq -q "original.canonicalize" crates/core/src/external_workspace.rs && gq -q "legacy_v1_session_migrates_without_losing_original_or_mirror" crates/core/src/external_workspace.rs && gq -q "moved_mirror_repairs_path_without_losing_external_identity" crates/core/src/external_workspace.rs'
check "Iteration 25 architecture decisions and research are bundled" bash -c 'gq -q "ADR-0013" docs/adr/README.md && gq -q "ADR-0014" docs/adr/README.md && gq -q "35.5. Iteration 25" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-25-state-language-tree-research.md'
check "Iteration 25 report is bundled" test -f docs/iteration_reports/inkvault-iteration-25-report.md

# Iteration 26: pre-reserved minimap geometry, stable scrollbar, empty-surface double-clicks,
# transactional Temporary close, opt-in multi-window vaults and non-blocking mirror switching.
check "Iteration 26 minimap reserves its width before async raster publication" bash -c 'gq -q "fn minimap_should_reserve" crates/app/src/ui/window && gq -q "fn editor_auto_minimap_line_count" crates/app/src/ui/window && gq -A12 "fn editor_auto_minimap_line_count" crates/app/src/ui/window | grep -q "current_projection" && gq -A12 "fn editor_auto_minimap_line_count" crates/app/src/ui/window | grep -q "source_line_count" && gq -A20 "fn minimap_should_reserve" crates/app/src/ui/window | grep -q "MINIMAP_AUTO_LINE_THRESHOLD" && gq -A20 "fn minimap_should_reserve" crates/app/src/ui/window | grep -q "editor_auto_minimap_line_count()"'
check "Iteration 26 editor scrollbar thumb geometry is independent from materialized row bounds" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("fn editor_scrollbar_units")
b=s.index("fn editor_scrollbar_target_offset", a)
chunk=s[a:b]
assert "estimated_row" in chunk and "logical_scroll_top" in chunk
assert "bounds_for_item" not in chunk
PY2'
check "Iteration 26 virtual filename title is bold across editing states" bash -c 'gq -q "fn inline_title_styled_text" crates/app/src/ui/window && gq -A55 "fn inline_title_styled_text" crates/app/src/ui/window | grep -q "FontWeight::BOLD" && test "$(count_lines "inline_title_styled_text" crates/app/src/ui/window)" -ge 4'
check "Iteration 26 empty tab strip and tree surfaces own double-click creation" bash -c 'gq -q "tab-strip-empty-area" crates/app/src/ui/window && gq -q "file-tree-empty-surface" crates/app/src/ui/window && gq -q "fn open_empty_tab" crates/app/src/models/vault_model.rs crates/app/src/ui/window && test "$(count_lines "click_count >= 2" crates/app/src/ui/window)" -ge 2'
check "Iteration 26 tree empty-surface renderer keeps GPUI stateful return type" grep -r -Fq 'fn render_tree(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>' crates/app/src/ui/window
check "Iteration 26 document menu is anchored below its topbar trigger" bash -c 'gq -A80 "fn render_context_menu" crates/app/src/ui/window | grep -q "NORMAL_TOPBAR_HEIGHT + EDITOR_TOOLBAR_CONTROL_GAP" && gq -A80 "fn render_context_menu" crates/app/src/ui/window | grep -q "anchor(Corner::TopRight)"'
check "Iteration 26 minimap viewport highlight keeps stable source-unit extent during selection repaint" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("fn minimap_viewport_rows")
b=s.index("fn minimap_pointer_ratio", a)
chunk=s[a:b]
# The extent is the viewport own row count, from the settings-derived body-text pitch, so a selection
# repaint cannot change it and no measured row bound is consulted (ADR-0070).
assert "self.editor_page_metric_row_height()" in chunk
assert "let span = visible_visual_rows;" in chunk
assert ".bounds_for_item(" not in chunk
ui=Path("crates/app/src/ui/minimap.rs").read_text()
assert "let slider = span.min(total).min(panel);" in ui
# The extent is a *count of rows*, never the difference between two rows: the viewport start row
# saturates at the document last row at the bottom of a note, and subtracting it collapsed the band to
# the editor bottom padding exactly there (ADR-0072).
assert "viewport_end_row" not in ui, (
    "the band extent must never be derived from the viewport end row"
)
PY2'
check "Iteration 26 editor selection uses a dedicated persisted-theme semantic color" bash -c 'grep -q '"'"'"editor.selection.background": "#313F5CFF"'"'"' crates/app/assets/themes/inkvault-classic.json && grep -q '"'"'"editor.selection.background": "#344A68FF"'"'"' crates/app/assets/themes/inkvault-aurora.json && gq -q "EditorSelectionBackground" crates/app/src/theme/mod.rs && gq -q "EDITOR_SELECTION_BG" crates/app/src/ui/shell.rs crates/app/src/ui/editor_block.rs && gq -q "pub theme: ThemeSelection" crates/core/src/vault/metadata.rs'
check "Iteration 26 context menus use an occluding backdrop so clicking a trigger again closes first" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("fn render_context_menu")
b=s.index("fn render_external_close_prompt", a)
chunk=s[a:b]
assert "context-menu-backdrop" in chunk
assert ".occlude()" in chunk
assert chunk.count("context_menu.take()") >= 2
assert ".on_mouse_down(MouseButton::Left, close_left)" in chunk
PY2'
check "Iteration 26 tree rows expose the same context menu from a left-click ellipsis" bash -c 'grep -r -q '"'"'"tree-more-{}"'"'"' crates/app/src/ui/window && test "$(count_lines "open_tree_context_menu(" crates/app/src/ui/window)" -ge 4 && gq -q "SidebarFileView::Tree" crates/app/src/ui/window && grep -r -A38 '"'"'"tree-more-{}"'"'"' crates/app/src/ui/window | grep -q "icons::MORE"'
check "Iteration 26 host-reported Rust 1.98 clippy sites are rewritten" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
bootstrap=Path("crates/app/src/bootstrap.rs").read_text()
window=__import__("window_source").text()
state=Path("crates/app/src/models/editor_view_state.rs").read_text()
assert "let mut presentation = VaultPresentationSettings::default();" not in bootstrap
assert "source_to_visible_byte(&current.block()" not in window
assert "visible_byte_to_source(&target.block()" not in window
assert "rems(16.0 / 16.0)" not in window
assert "bold.clone()" not in window
assert "projection_with_reveal" not in state
PY2'
check "Iteration 26 Temporary close is a three-way modal and removes only after save/export success" bash -c 'gq -q "struct ExternalClosePrompt" crates/app/src/ui/window && gq -q "fn render_external_close_prompt" crates/app/src/ui/window && gq -q "external-close-discard" crates/app/src/ui/window && gq -q "external-close-cancel" crates/app/src/ui/window && gq -q "external-close-save" crates/app/src/ui/window && gq -q "pending_external_remove_after_save" crates/app/src/ui/window && gq -q "pending_external_discard_after_save" crates/app/src/ui/window && gq -q "pending_external_remove_after_export" crates/app/src/ui/window && gq -q "effective_external_status" crates/app/src/ui/window && gq -q "begin_external_remove_export" crates/app/src/ui/window'
check "Iteration 26 Temporary vault switching flushes mirrors without unresolved-state blocking" bash -c 'gq -q "let managed_external = self.external_workspace.is_some()" crates/app/src/ui/window && gq -q "if !managed_external" crates/app/src/ui/window && gq -q "queue_managed_mirror_flush" crates/app/src/ui/window && gq -q "Saving Temporary mirrors before switching vaults" crates/app/src/ui/window'
check "Iteration 26 repeat vault switches use bounded warm tree snapshots with eager reconcile" bash -c 'gq -q "WARM_TREE_CACHE_LIMIT" crates/app/src/bootstrap.rs && gq -q "fn remember_warm_tree" crates/app/src/bootstrap.rs && gq -q "fn take_warm_tree" crates/app/src/bootstrap.rs && gq -q "warm_tree_reconcile" crates/app/src/bootstrap.rs crates/app/src/ui/window && gq -A20 "fn spawn_workspace_switch" crates/app/src/ui/window | grep -q "remember_warm_tree" && gq -A40 "fn start_watcher_service" crates/app/src/ui/window | grep -q "if reconcile_immediately"'
check "Iteration 26 vault manager has reveal remove-history and explicit new-window actions" bash -c 'gq -q "vault-context-open-window" crates/app/src/ui/window && gq -q "vault-context-reveal" crates/app/src/ui/window && gq -q "vault-context-remove" crates/app/src/ui/window && gq -q "fn open_path_in_new_window" crates/app/src/ui/window && gq -q "pub fn forget_vault" crates/core/src/session.rs'
check "Iteration 26 auxiliary vault windows do not own primary fullscreen state" bash -c 'gq -q "pub fn prepare_and_open_auxiliary" crates/app/src/bootstrap.rs && gq -q "owns_main_window_state: bool" crates/app/src/bootstrap.rs && gq -A35 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "if owns_main_window_state" && gq -A35 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "WindowBounds::Windowed(bounds)"'
check "Iteration 26 committed workspace colors resolve from each vault selection" bash -c 'gq -q "pub fn sync_selection_color_tokens" crates/app/src/theme/mod.rs && gq -A8 "impl Render for WorkspaceWindow" crates/app/src/ui/window | grep -q "sync_selection_color_tokens(cx, &self.app.settings.theme)" && gq -A6 "active_name_for_selection(" crates/app/src/ui/window | grep -q "&self.app.settings.theme"'
check "Iteration 26 architecture decisions and research are bundled" bash -c 'gq -q "ADR-0015" docs/adr/README.md && test -f docs/adr/0015-opt-in-multi-window-vaults.md && gq -q "35.6. Iteration 26" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-26-close-scroll-window-research.md'
check "Iteration 26 report is bundled" test -f docs/iteration_reports/inkvault-iteration-26-report.md
check "Iteration 26 follow-up removes host-reported dead scroll helper and selection test uses semantic token" bash -c '! tree_grep_q "editor_scroll_visible_items" crates/app/src && gq -A45 "fn decoration_background" crates/app/src/ui/editor_block.rs | grep -q "EDITOR_SELECTION_BG" && ! gq -A45 "fn decoration_background" crates/app/src/ui/editor_block.rs | grep -q "BG_SELECTED" && gq -q "a_search_match_and_a_selection_are_both_painted_in_that_order" crates/app/src/ui/editor_block.rs'
check "Iteration 26 tree row ellipsis is visible only through the row hover group" bash -c 'gq -q "tree-row-hover-" crates/app/src/ui/window && gq -A30 "let tree_more = div()" crates/app/src/ui/window | grep -q "\.invisible()" && gq -A30 "let tree_more = div()" crates/app/src/ui/window | grep -q "group_hover(hover_group.clone(), |style| style.visible())" && gq -A8 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window | grep -q "\.group(hover_group)"'
check "Iteration 26 status bar reports UTF-8-safe selected character count only for a non-empty selection" bash -c 'gq -q "fn selected_character_count" crates/app/src/ui/window && gq -A40 "fn render_status" crates/app/src/ui/window | grep -q "Selected: {count}" && gq -q "selected_character_count_is_utf8_safe_and_normalizes_reverse_selection" crates/app/src/ui/window'

# Iteration 27: stable rename echo reconciliation, Git-aware rename and lexical Smart Search v2.
check "Iteration 27 long tree rename keeps caret in a clipped horizontal viewport" bash -c 'gq -q "fn rename_scroll_offset" crates/app/src/ui/window && gq -q "long_tree_rename_scroll_keeps_caret_inside_viewport" crates/app/src/ui/window'
check "Iteration 27 Git rename decision modal and historical paths are wired" bash -c 'gq -q "fn render_git_rename_prompt" crates/app/src/ui/window && gq -q "Rename with Git" crates/app/src/ui/window && gq -q "historical_path" crates/app/src/git/worker.rs crates/app/src/git/parse.rs'
check "Iteration 27 Smart Search research evaluation and report are bundled" bash -c 'test -f docs/architecture/inkvault-smart-search-research-v2.md && gq -q "35.7. Iteration 27" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f fixtures/search-eval/queries.jsonl && test -f docs/iteration_reports/inkvault-iteration-27-report.md'

# Iteration 28 follow-up: persistent Loose search, Unicode fixture cleanup and scroll-cost guard.
check "Iteration 28 loose search is persisted in settings and exposed in both settings surfaces" bash -c 'gq -q "pub loose_search: bool" crates/core/src/session.rs && gq -q "settings-window-loose-search" crates/app/src/ui/window && gq -q "settings-loose-search" crates/app/src/ui/window && gq -q "workspace.search.loose_search = settings.loose_search" crates/app/src/ui/window'
check "Iteration 28 search fixture uses real Unicode paths and covers canonical gjhn layout recovery" bash -c 'test -f "fixtures/search-eval/corpus/русский/порт.md" && grep -q '"'"'"query": "gjhn"'"'"' fixtures/search-eval/queries.jsonl && ! find fixtures/search-eval/corpus -type f -name '"'"'*#U*'"'"' | grep -q .'
check "Iteration 28 minimap scrolling reuses retained raster content across small deltas" bash -c 'gq -q "fn image_for_snapshot" crates/app/src/ui/minimap.rs && gq -q "rasterize_sampled_atlas" crates/app/src/ui/minimap.rs && gq -q "the_map_drifts_monotonically_with_the_scroll" crates/app/src/ui/minimap.rs'

# Iteration 30: viewport paint boundary, typed TTS world, host-owned provider UI/transport and CI.
check "Iteration 30 editor static rows use one viewport paint boundary" bash -c 'test -f crates/app/src/ui/editor_viewport_paint.rs && gq -q "pub struct ViewportScene" crates/app/src/ui/editor_viewport_paint.rs && gq -q "editor_viewport_paint::line_placeholder" crates/app/src/ui/window && gq -q "editor_viewport_paint::number_placeholder" crates/app/src/ui/window && gq -q "editor_viewport_paint::overlay(viewport_scene)" crates/app/src/ui/window'
check "Iteration 30 keeps rich code/dynamic editor rows outside static viewport paint" bash -c 'gq -q "editor_block_has_dynamic_decorations" crates/app/src/ui/window && gq -q "editor_block_is_shaped_line_eligible" crates/app/src/ui/window && gq -A60 "fn editor_block_is_shaped_line_eligible" crates/app/src/ui/window | grep -q "!prepared.is_code"'
check "Iteration 30 plugin runtime binds document transform and TTS as separate WIT worlds" bash -c 'gq -q "mod document_transform_bindings" crates/plugin-runtime/src/lib.rs && gq -q "world: \"document-transform-plugin\"" crates/plugin-runtime/src/lib.rs && gq -q "mod tts_provider_bindings" crates/plugin-runtime/src/lib.rs && gq -q "world: \"tts-provider-plugin\"" crates/plugin-runtime/src/lib.rs && gq -q "pub fn validate_component_for_api" crates/plugin-runtime/src/lib.rs && gq -q "pub fn tts_prepare" crates/plugin-runtime/src/lib.rs && gq -q "pub fn tts_finish" crates/plugin-runtime/src/lib.rs'
check "Iteration 30 TTS manifest is bounded and cross-profile validated" bash -c 'gq -q "PluginNetworkOrigin" crates/app/src/plugins/manifest.rs && gq -q "PluginTtsProvider" crates/app/src/plugins/manifest.rs && gq -q "document-transform v0.1 cannot declare TTS capabilities" crates/app/src/plugins/manifest.rs && gq -q "a TTS provider plugin cannot declare document-transform commands" crates/app/src/plugins/manifest.rs'
check "Iteration 30 host owns bounded TTS transport credentials and ephemeral audio" bash -c 'test -f crates/app/src/plugins/tts_host.rs && gq -q "fn execute_http" crates/app/src/plugins/tts_host.rs && gq -q "fn execute_websocket" crates/app/src/plugins/tts_host.rs && gq -q "pub fn store_secret" crates/app/src/plugins/tts_host.rs && gq -q "pub fn prepare_audio" crates/app/src/plugins/tts_host.rs && gq -q "pub fn spawn_prepared_audio" crates/app/src/plugins/tts_host.rs && gq -q "impl Drop for PreparedAudio" crates/app/src/plugins/tts_host.rs && grep -q -- "--noproxy" crates/app/src/plugins/tts_host.rs'
check "Iteration 30 Read Aloud has host UI consent configuration and audible-start sync" bash -c 'gq -q "render_read_aloud_sidebar" crates/app/src/ui/window && gq -q "render_tts_consent_overlay" crates/app/src/ui/window && gq -q "Configure Read Aloud" crates/app/src/ui/window && gq -q "SpeakEventKind::Started" crates/app/src/plugins/read_aloud.rs && gq -q "read_aloud.is_audible" crates/app/src/ui/window'
check "Iteration 30 canonical TTS WIT is identical in SDK and sample plugin" bash -c 'cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit'
check "Iteration 30 compatibility review keeps Automation and search-provider gates intact" bash -c 'test -f docs/architecture/inkvault-iteration-30-plugin-api-review.md && gq -q "It was not a search plugin" docs/architecture/inkvault-iteration-30-plugin-api-review.md && gq -q "internal preview" docs/architecture/inkvault-iteration-30-plugin-api-review.md && test -f docs/adr/0020-bounded-tts-provider-transport-and-host-ui.md'
check "Iteration 30 CI validates lockfile standalone plugin components and manual packages" bash -c 'gq -q "cargo metadata --format-version 1 --locked" .github/workflows/ci.yml && gq -q "plugins/read-aloud/Cargo.toml" .github/workflows/ci.yml && gq -q "wasm32-wasip2" .github/workflows/ci.yml && test -f .github/workflows/manual-packages.yml && gq -q "workflow_dispatch:" .github/workflows/manual-packages.yml'
check "Iteration 30 foundation handbook records viewport paint and bounded TTS authority" bash -c 'gq -q "35.9. Iteration 30 viewport paint and bounded Read Aloud amendment" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "audible-start event" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "P2A Automation definitions.*remain preview-only" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 30 Read Aloud interactive settings are GPUI stateful elements" bash -c 'for id in read-aloud-provider-setting read-aloud-voice-setting read-aloud-model-setting read-aloud-follow-setting; do gq -q "id(\"$id\")" crates/app/src/ui/window || exit 1; done'
check "Iteration 30 Read Aloud scroll surface is stateful before scroll behavior" bash -c 'gq -A5 "id(\"read-aloud-settings-scroll\")" crates/app/src/ui/window | grep -q "overflow_y_scroll()"'
check "Iteration 30 viewport painter has no stale Window import" not_grep 'ShapedLine, Window' crates/app/src/ui/editor_viewport_paint.rs
check "Iteration 30 speech chunking uses clippy-clean let chain" bash -c 'gq -q "&& let Some(split)" crates/core/src/speech.rs && gq -q "&& split > chunk" crates/core/src/speech.rs'
check "Iteration 30 PCM alignment uses Rust is_multiple_of lint idiom" bash -c 'gq -q "is_multiple_of" crates/plugin-runtime/src/lib.rs && gq -A2 "is_multiple_of" crates/plugin-runtime/src/lib.rs | grep -q "usize::from(pcm.channels) \\* 2"'
check "Iteration 30 target-specific audio extension is explicitly consumed off Linux" bash -c 'gq -A5 "fn spawn_audio_player" crates/app/src/plugins/tts_host.rs | grep -q "cfg(not(target_os = \"linux\"))" && gq -A5 "fn spawn_audio_player" crates/app/src/plugins/tts_host.rs | grep -q "let _ = extension"'
check "Iteration 30 Read Aloud restart keeps private audible state and empty-plan failure transactional" bash -c 'gq -q "ReadAloudState::with_follow(read_aloud_follow)" crates/app/src/ui/window && gq -q "failed_start_does_not_leave_session_stuck_preparing" crates/app/src/plugins/read_aloud.rs && gq -q "caret_after_trailing_blank_lines_falls_back_to_last_readable_segment" crates/core/src/speech.rs'
check "Iteration 30 Read Aloud keeps bounded concurrent synthesis and a following prefetch path" bash -c 'gq -q "MAX_SYNTHESIS_IN_FLIGHT: usize = 3" crates/app/src/plugins/read_aloud.rs && gq -q "fn prefetch_read_aloud_following" crates/app/src/ui/window && gq -q "prefetch_read_aloud_following(self.read_aloud.generation)" crates/app/src/ui/window'
check "Iteration 30 speech projection reuses Reading semantics and strips TTS formatting noise" bash -c 'gq -q "build_reading_display_map" crates/core/src/speech.rs && gq -q "list_content_start" crates/core/src/speech.rs && gq -q "list_items_keep_structural_pauses_while_sharing_provider_chunks" crates/core/src/speech.rs && python3 -S - <<"PY30X"
from pathlib import Path
text = Path("crates/core/src/speech.rs").read_text()
q = chr(39)
quote_to_period = "normalized.ch = " + q + "." + q + ";"
# Iteration 77 re-pinned this. The check used to read `gq -q "normalized.ch = ."`, written with the
# quote characters spelled as bare apostrophes. Those apostrophes closed the enclosing single-quoted
# shell string, so the pattern the guard actually ran was the regex `normalized.ch = .`, where the
# final `.` matches the quote character -- a strictly weaker pattern than the one its message names.
# Pinned now as the whole two-branch construct, one assertion per branch, so removing either mapping
# fails: an occurrence-only assertion would stay green on the other branch.
semicolon_branch = (
    "if current.ch == " + q + chr(59) + q + " {\n"
    "            " + quote_to_period + "\n"
    "        } else if current.ch == " + q + chr(58) + q + " {\n"
)
assert semicolon_branch in text, "the semicolon-to-period branch is gone"
colon_branch = (
    "if !clock_separator && !uri_scheme {\n"
    "                " + quote_to_period + "\n"
)
assert colon_branch in text, "the colon-to-period branch is gone"
PY30X'
check "Iteration 30 activity rail persists separate system and Community Plugin orders" bash -c 'gq -q "pub activity_rail_system_order" crates/core/src/session.rs && gq -q "pub activity_rail_plugin_order" crates/core/src/session.rs && gq -q "enum ActivityRailSection" crates/app/src/ui/window && gq -q "System and Community Plugin rail sections stay separate" crates/app/src/ui/window && gq -q "reordered_activity_rail_preference" crates/app/src/ui/window'
check "Iteration 30 Community Plugin rail remains after a visible section separator" bash -c 'gq -q "const RAIL_SECTION_DIVIDER_ALPHA: f32 = 0.35;" crates/app/src/ui/window && gq -A50 "fn render_activity_rail" crates/app/src/ui/window | grep -q "rail_section_divider()" && gq -A55 "fn render_activity_rail" crates/app/src/ui/window | grep -q "rail_plugin_button" && python3 -S - <<"PY55C"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
rail = body("render_activity_rail")
# The rail reads left to right, so the section rule is a one-pixel *vertical* element between the
# system modes and the plugin commands, and the plugins come after it. Iteration 57 moved the shape of
# the rule into `rail_section_divider` so the bottom bar can draw the same one; the rail still emits it
# in the same place, before the plugin entries.
divider = rail.index("rail_section_divider()")
assert divider < rail.index("rail_plugin_button"), "the plugin entries follow the rule"
assert "if !inline_plugins.is_empty()" in rail, "a rule with nothing after it separates nothing"
PY55C'
check "Iteration 30 report is bundled" test -f docs/iteration_reports/inkvault-iteration-30-report.md

# Iteration 31: medium TTS batches, adaptive diagnostics/recording, plugin visuals, workflow repair
# plus same-iteration minimap/TTS/search corrections after target-host testing.
check "Iteration 31 speech projection keeps one centralized provider chunk policy and preserves caret start" bash -c 'gq -q "TARGET_SPEECH_SEGMENT_CHARS: usize = 1_000" crates/core/src/speech.rs && gq -q "MIN_SPEECH_SEGMENT_CHARS: usize = 800" crates/core/src/speech.rs && gq -q "MAX_SPEECH_SEGMENT_CHARS: usize = 1_200" crates/core/src/speech.rs && gq -q "configured_tts_chunk_policy_matches_iteration_target" crates/core/src/speech.rs && gq -q "short_sentences_are_coalesced_into_provider_sized_chunks" crates/core/src/speech.rs && gq -q "caret_sentence_starts_a_new_chunk_even_when_paragraph_is_batched" crates/core/src/speech.rs'
check "Iteration 31 Read Aloud keeps adaptive buffer health and bounded retry" bash -c 'gq -q "READ_ALOUD_BASE_PREFETCH_AHEAD: usize = 2" crates/app/src/plugins/read_aloud.rs && gq -q "READ_ALOUD_SLOW_PREFETCH_AHEAD: usize = 3" crates/app/src/plugins/read_aloud.rs && gq -q "slow_provider_unlocks_third_slot_only_after_next_chunk_is_ready" crates/app/src/plugins/read_aloud.rs && gq -q "TTS_MAX_ATTEMPTS: u8 = 5" crates/app/src/plugins/tts_host.rs && gq -q "synthesize_with_retry" crates/app/src/plugins/tts_host.rs && gq -q "BUFFER DEBUG" crates/app/src/ui/window && gq -q "read_aloud_buffer_state_color" crates/app/src/ui/window'
check "Iteration 31 Read Aloud waterfall starts current-only before admitting lookahead" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("    fn queue_read_aloud_window")
# The split left this method `pub(super)`, so its item is no longer `    fn name(`.
b=s.index("fn prefetch_read_aloud_following", a)
chunk=s[a:b]
assert "dispatch_read_aloud_segment" in chunk
assert "prefetch_read_aloud_following" not in chunk
PY2'
check "Iteration 31 background TTS recording remains a separate file-backed provider render lane" bash -c 'gq -q "pub struct ReadAloudRecorder" crates/app/src/plugins/read_aloud.rs && gq -q "inkvault-tts-recording" crates/app/src/plugins/read_aloud.rs && gq -q "pub struct RecordingAssembler" crates/app/src/plugins/tts_host.rs && gq -q "temp_path: Option<PathBuf>" crates/app/src/plugins/tts_host.rs && gq -q "finish_to_downloads" crates/app/src/plugins/tts_host.rs && gq -q "BACKGROUND RECORD" crates/app/src/ui/window && gq -q "read-aloud-player-render" crates/app/src/ui/window'
check "Iteration 31 plugin manifests carry bounded SVG visual metadata and dist packages copy it" bash -c 'gq -q "pub icon: Option<String>" crates/app/src/plugins/manifest.rs && gq -q "pub color: Option<String>" crates/app/src/plugins/manifest.rs && gq -q "fn validate_icon_file" crates/app/src/plugins/store.rs && gq -q "plugin-icons/" crates/app/src/assets.rs crates/app/src/ui/icons.rs && gq -q "cp .*icon.svg.*dist/icon.svg" plugins/markdown-cleanup/Justfile && gq -q "cp .*icon.svg.*dist/icon.svg" plugins/read-aloud/Justfile && test -f plugins/markdown-cleanup/icon.svg && test -f plugins/read-aloud/icon.svg'
check "Iteration 31 TTS transport assets remain bundled and health indicators stay intact" bash -c 'for f in tts-play tts-pause tts-retry tts-stop tts-previous tts-next tts-previous-paragraph tts-next-paragraph tts-follow tts-record; do test -f "crates/app/assets/icons/$f.svg" || exit 1; done && gq -q "for offset in 0..3" crates/app/src/ui/window'
check "Iteration 31 Activity Rail still separates persisted System and Community ordering" bash -c 'gq -q "System and Community Plugin rail sections stay separate" crates/app/src/ui/window && gq -A45 "fn render_activity_rail" crates/app/src/ui/window | grep -q "ordered_activity_rail_system_keys" && gq -A55 "fn render_activity_rail" crates/app/src/ui/window | grep -q "ordered_activity_rail_plugin_commands" && gq -q "activity_rail_system_order" crates/core/src/session.rs && gq -q "activity_rail_plugin_order" crates/core/src/session.rs'
check "Iteration 31 macOS release environment is job-scoped and normal CI has no push trigger" bash -c 'gq -A8 "^jobs:" .github/workflows/release-macos.yml | grep -q "environment: release" && ! gq -q "^environment:" .github/workflows/release-macos.yml && gq -q "workflow_dispatch:" .github/workflows/release-macos.yml && gq -q "pull_request:" .github/workflows/ci.yml && gq -q "workflow_dispatch:" .github/workflows/ci.yml && ! gq -q "^[[:space:]]*push:" .github/workflows/ci.yml'
check "Iteration 31 correction restores conservative row prepaint and keeps frame-local editor bookkeeping compact" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
paint = Path("crates/app/src/ui/editor_viewport_paint.rs").read_text()
assert "struct EditorRowPrepaintCapture" not in s
assert "on_prepaint: Option<Rc<dyn Fn(Bounds<Pixels>)>>" not in paint
assert "editor_pointer_rows: Rc<RefCell<Vec<EditorPointerRowLayout>>>" in s
assert "editor_block_layouts: Rc<RefCell<Vec<EditorBlockLayout>>>" in s
assert "let mut pointer_rows = capture_pointer_rows.borrow_mut()" in s
assert "pointer_rows.push(EditorPointerRowLayout" in s
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in s
assert ".id((\"editor-block\", block.line_index))" in s
assert "source_owner: &Arc<str>" in s
assert s.index("let dynamic_decorations = editor_block_has_dynamic_decorations(") < s.index("if dynamic_decorations {") < s.index("let decorations = editor_block::BlockDecorations {")
PY2'
check "Iteration 31 correction keeps minimap scroll off raster and virtual-row measurement hot paths" bash -c 'gq -q "fn image_for_snapshot" crates/app/src/ui/minimap.rs && gq -q "rasterize_sampled_atlas" crates/app/src/minimap/rasterizer.rs crates/app/src/ui/minimap.rs && gq -q "sampled_atlas_keeps_late_geometric_samples_without_virtual_height_allocation" crates/app/src/minimap/rasterizer.rs && python3 -S - <<"PY2"
from pathlib import Path
s = __import__("window_source").text()
view = s[s.index("fn minimap_viewport_rows"):s.index("fn minimap_pointer_ratio")]
assert "editor_scrollbar_units" in view and "visual_row_for_source_units" in view
assert ".bounds_for_item(" not in view
ui = Path("crates/app/src/ui/minimap.rs").read_text()
identity = ui[ui.index("struct TextureIdentity"):ui.index("pub struct MinimapTextureCache")]
assert "window_start_visual_row" not in identity
assert "MINIMAP_TEXTURE_WINDOW_STEP_ROWS" not in ui
assert "MINIMAP_TILE_VISUAL_ROWS" not in ui
assert "fill(bounds, BG_EDITOR)" not in ui
assert "the_map_drifts_monotonically_with_the_scroll" in ui
PY2'
check "Iteration 31 target telemetry gates dead minimap raster helper and adds opt-in render diagnostics" bash -c 'test -f crates/app/src/render_telemetry.rs && gq -q "INKVAULT_RENDER_TELEMETRY" crates/app/src/render_telemetry.rs Justfile && gq -q "debug-dev \*args:" Justfile && gq -q "render_telemetry::init_from_env" crates/app/src/main.rs && gq -q "Stage::EditorRowMaterialize" crates/app/src/ui/window && gq -q "Stage::EditorViewportPaint" crates/app/src/ui/editor_viewport_paint.rs && gq -q "Stage::MinimapPaint" crates/app/src/ui/minimap.rs && gq -q "known_paint_ops" crates/app/src/render_telemetry.rs && python3 -S - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/minimap/rasterizer.rs").read_text()
assert "#[cfg(test)]\n#[must_use]\nfn rasterize(" in s
assert "pub fn rasterize(" not in s
PY2'
check "Iteration 31 correction batches TTS across paragraphs while preserving hard exclusion boundaries" bash -c 'gq -q "source_ranges: Vec<Range<SourceOffset>>" crates/core/src/speech.rs && gq -q "paragraph_end: usize" crates/core/src/speech.rs && gq -Fq "let separator = if pending.paragraph_end == unit.paragraph {" crates/core/src/speech.rs && gq -Fq "pending.text.push_str(separator);" crates/core/src/speech.rs && gq -q "append_group" crates/core/src/speech.rs && gq -q "short_paragraphs_batch_across_block_boundaries_toward_provider_target" crates/core/src/speech.rs && gq -q "excluded_code_is_a_hard_batch_boundary_and_never_part_of_highlight_ranges" crates/core/src/speech.rs'
check "Iteration 31 correction gives floating TTS traffic-light health without verbose preparing text" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
color=s[s.index("fn read_aloud_buffer_state_color"):s.index("fn read_aloud_recording_debug_line", s.index("fn read_aloud_buffer_state_color"))]
assert "BufferItemState::Waiting | BufferItemState::Failed => ERROR" in color
assert "BufferItemState::Rendering => WARNING" in color
assert "BufferItemState::Ready | BufferItemState::Playing => SUCCESS" in color
# The next item after the panel in its own file is `render_tts_consent_overlay`; `render_settings_content`
# lives in `mod.rs`, which the combined text places before the read-aloud module.
panel=s[s.index("fn render_read_aloud_player"):s.index("fn render_tts_consent_overlay", s.index("fn render_read_aloud_player"))]
assert "read_aloud_buffer_state_color" in panel
assert "buffer_health" in panel
assert "Preparing…" not in panel
PY2'
check "Iteration 31 correction gives Spotlight and global search shared native selection input semantics" bash -c 'gq -q "fn begin_search_input_pointer" crates/app/src/ui/window && gq -q "fn update_search_input_drag" crates/app/src/ui/window && gq -q "fn apply_search_input_history" crates/app/src/ui/window && test "$(count_lines "background_color: Some(Hsla::from(EDITOR_SELECTION_BG))" crates/app/src/ui/window)" -ge 2 && gq -q "SearchInputSnapshot" crates/app/src/models/search_state.rs && gq -q "search_input_history_restores_query_and_utf16_selection" crates/app/src/models/search_state.rs'
check "Iteration 31 architecture spike ADRs and handbook amendment are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md && test -f docs/adr/0021-adaptive-read-aloud-recording-and-plugin-visuals.md && test -f docs/adr/0022-content-addressed-minimap-atlas-and-scroll-hot-path.md && gq -q "ADR-0021" docs/adr/README.md && gq -q "ADR-0022" docs/adr/README.md && gq -q "ADR-0022" docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md && gq -q "ADR-0022 supersedes the interim fixed-tile minimap attempt" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "35.10. Iteration 31" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 31 report is bundled" test -f docs/iteration_reports/inkvault-iteration-31-report.md

# Iteration 32: semantic Markdown tables, caret reveal, occurrence-aware Spotlight, playback-ready
# TTS preparation, title drag selection and corrected editor-scroll progress.
check "Iteration 32 renders inactive Markdown tables and keeps them rendered under the caret" bash -c 'gq -q "pub enum MarkdownTableRowKind" crates/core/src/display_map/model.rs && gq -q "classify_markdown_tables" crates/core/src/display_map/builder.rs && gq -q "inactive_markdown_table_projects_cells_and_alignment" crates/core/tests/display_map_golden.rs && gq -q "a_caret_inside_a_table_keeps_the_rendered_table" crates/core/tests/display_map_golden.rs && gq -q "every_gfm_delimiter_row_makes_a_table" crates/core/tests/display_map_golden.rs'
check "Iteration 32 defers Enter caret reveal until the updated projection/list is synchronized" bash -c 'gq -q "pending_caret_reveal_source_line" crates/app/src/models/editor_view_state.rs && gq -q "queue_active_caret_reveal_after_layout" crates/app/src/ui/window && gq -q "scroll_to_reveal_item" crates/app/src/ui/window'
check "Iteration 41 search is occurrence-granular while preserving exact jump ranges" bash -c 'gq -q "pub match_range: Option<Range<usize>>" crates/search-index/src/model.rs && gq -q "expand_literal_candidates" crates/search-index/src/lib.rs && gq -q "literal_match_ranges" crates/search-index/src/lib.rs && gq -q "global_search_is_occurrence_granular_beyond_old_fifty_row_limit" crates/search-index/src/lib.rs && gq -q "match_start: Option<usize>" crates/app/src/spotlight/model.rs'
# The field anchor and result-surface animation are Iteration-33 invariants (see below). This guard
# only keeps the Iteration-32 content-UI contract: compact, deduplicated and occurrence-counted rows.
check "Iteration 32 Spotlight content UI is compact, deduplicated and occurrence-counted" bash -c 'gq -q "justify_start()" crates/app/src/ui/window && gq -q "occurrence_badge" crates/app/src/ui/window && gq -q "single_line_snippet(&hit.snippet)" crates/app/src/ui/window'
check "Iteration 32 TTS guest contract accepts the centralized 1200-character hard cap" bash -c 'gq -q "MAX_SEGMENT_CHARS: usize = 1_200" sdk/rust/inkvault-plugin-sdk/src/tts.rs && gq -q "guest_tts_segment_limit_matches_host_hard_cap" sdk/rust/inkvault-plugin-sdk/src/tts.rs && gq -q "SDK contract" docs/adr/0023-playback-ready-tts-and-iteration-32-editor-corrections.md'
check "Iteration 32 prepares provider audio before the audible boundary and owns temp lifetime by RAII" bash -c 'gq -q "pub struct PreparedAudio" crates/app/src/plugins/tts_host.rs && gq -q "pub fn prepare_audio" crates/app/src/plugins/tts_host.rs && gq -q "pub fn spawn_prepared_audio" crates/app/src/plugins/tts_host.rs && gq -q "_prepared_audio: Option<tts_host::PreparedAudio>" crates/app/src/plugins/read_aloud.rs && gq -q "PreparedPayload::Audio" crates/app/src/plugins/read_aloud.rs'
check "Iteration 32 Read Aloud overlay is single-line, tooltip-enabled and follow snaps immediately" bash -c 'gq -q "compact_single_line_preview" crates/app/src/ui/window && gq -q "ControlTooltip" crates/app/src/ui/window && gq -q "icons::icon(path, 15.0" crates/app/src/ui/window && gq -q "ensure_current_read_aloud_visible" crates/app/src/ui/window && gq -q "read-aloud-player-follow" crates/app/src/ui/window'
check "Iteration 32 header rename supports pointer drag selection" bash -c 'gq -q "rename_finish_pointer_selection" crates/app/src/ui/window && gq -A220 "fn render_inline_title_block" crates/app/src/ui/window | grep -q "on_mouse_move" && gq -A30 "fn apply_rename_pointer_press" crates/app/src/ui/window | grep -q "selection_anchor = Some"'
check "Iteration 32 scrollbar keeps stable thumb extent but corrects progress from observed materialized geometry" bash -c 'gq -q "fn editor_scrollbar_observed_units" crates/app/src/ui/window && gq -q "stable_visible_units" crates/app/src/ui/window && gq -q "at_real_bottom" crates/app/src/ui/window && gq -q "target_progress >= 0.999" crates/app/src/ui/window'
check "Iteration 32 architecture decision and report are bundled" bash -c 'test -f docs/adr/0023-playback-ready-tts-and-iteration-32-editor-corrections.md && gq -q "ADR-0023" docs/adr/README.md && gq -q "35.11. Iteration 32" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-32-report.md'

# Iteration 33: UTF-8-safe title indexing, bundled speaker rail icon, Spotlight pinned by a
# fractional spacer with a measured/eased result surface, edit-driven precise caret reveal,
# current-frame scrollbar bottom detection and source/projection workload telemetry.
check "Iteration 33 title scan never slices inside a UTF-8 character" bash -c 'gq -q "is_char_boundary(prefix_end)" crates/search-index/src/lib.rs && gq -q "title_scan_budget_never_slices_inside_utf8_character" crates/search-index/src/lib.rs && gq -q "title_before_utf8_budget_is_still_found" crates/search-index/src/lib.rs'
check "Iteration 33 Read Aloud rail entry uses the bundled speaker icon" bash -c 'gq -q "TTS_SPEAKER" crates/app/src/ui/icons.rs && gq -q "icons::TTS_SPEAKER" crates/app/src/ui/window && gq -q "icons/tts-speaker.svg" crates/app/src/assets.rs && test -f crates/app/assets/icons/tts-speaker.svg'
check "Iteration 33 Spotlight pins the field with a fractional spacer and eases a measured result surface" bash -c 'gq -q "SPOTLIGHT_FIELD_ANCHOR" crates/app/src/models/search_state.rs && gq -q "DefiniteLength::Fraction(SPOTLIGHT_FIELD_ANCHOR)" crates/app/src/ui/window && gq -q "spotlight_results_surface_height" crates/app/src/ui/window && gq -q "on_children_prepainted" crates/app/src/ui/window && gq -q "spotlight_results_height" crates/app/src/models/search_state.rs'
check "Iteration 33 Spotlight height tween is time-injectable and retargets from the visible height" bash -c 'gq -q "fn advance_at" crates/app/src/models/search_state.rs && gq -q "spotlight_surface_height_eases_from_the_visible_height_and_settles" crates/app/src/models/search_state.rs && gq -q "spotlight_easing_matches_the_framework_curve" crates/app/src/models/search_state.rs'
# Iteration 90 replaced the frame countdown this guard was written against (ADR-0149): the
# follow-up pass is still bounded, but by a deadline rather than by a number of frames, because a
# fixed count expires in wall-clock time that has nothing to do with the frame that answers. The
# invariant is unchanged -- an edit-driven reveal is precise, revision-bound and bounded -- so the
# guard pins the deadline, the honest three-way answer and the rule that ends the request.
check "Iteration 33 finishes edit-driven caret reveal with a bounded precise follow-up pass" bash -c 'gq -q "CARET_REVEAL_BUDGET" crates/app/src/ui/window && gq -q "pending_caret_reveal_until" crates/app/src/models/editor_view_state.rs && gq -q "fn is_current_projection" crates/app/src/models/editor_view_state.rs && gq -q "fn reveal_active_caret" crates/app/src/ui/window && gq -q "caret_reveal_keeps_running" crates/app/src/ui/window'
check "Iteration 33 scrollbar trusts a document-end observation only from the current scroll position" bash -c 'gq -q "editor_pointer_rows_offset" crates/app/src/ui/window && gq -q "rows_are_current" crates/app/src/ui/window && gq -q "fn editor_scrollbar_observed_units" crates/app/src/ui/window'
check "Iteration 33 render telemetry reports source and projection workload volume" bash -c 'gq -q "EditorSourceBytes" crates/app/src/render_telemetry.rs && gq -q "EditorProjectionBlocks" crates/app/src/render_telemetry.rs'
check "Iteration 33 report is bundled" bash -c 'test -f docs/iteration_reports/inkvault-iteration-33-report.md'

# The Spotlight result surface drives its own tween, so the view must answer the model's
# "another frame needed" with `Window::request_animation_frame`. GPUI ignores a notification
# raised during a draw phase (`Window::draw` sets one before rendering views, and
# `WindowInvalidator::invalidate_view` refuses to dirty the window while it is active), so a
# `cx.notify()`-driven tween silently advances only when an unrelated event redraws the window and
# reads as a delayed snap instead of an animation. Pin the call, not the prose: the explanatory
# comment names `cx.notify()` deliberately, so only the statement form is rejected here.
check "Iteration 33 Spotlight surface tween requests animation frames instead of notifying mid-render" bash -c '
  gq -q "fn render_spotlight(&mut self, window: &mut Window, cx: &mut Context<Self>)" crates/app/src/ui/window &&
  gq -A20 "advance(target_results_height)" crates/app/src/ui/window | grep -q "window.request_animation_frame();" &&
  ! gq -A20 "advance(target_results_height)" crates/app/src/ui/window | grep -q "cx.notify();"
'
check "Iteration 33 Spotlight surface height resets between sessions and pins its frame budget" bash -c '
  gq -q "pub fn reset(&mut self)" crates/app/src/models/search_state.rs &&
  gq -q "spotlight_results_height.reset()" crates/app/src/ui/window &&
  gq -q "spotlight_results_content_height.set(0.0)" crates/app/src/ui/window &&
  gq -q "spotlight_surface_height_reset_returns_to_the_settled_opening_size" crates/app/src/models/search_state.rs &&
  gq -q "spotlight_surface_height_animates_across_many_frames_instead_of_snapping" crates/app/src/models/search_state.rs
'

# `just clean` must stay scoped to the workspace members, and `just clean-full` must be the one that
# takes the whole target tree plus the standalone plugin/SDK build trees. Both are easy to collapse
# into a single `cargo clean` by accident, which would silently turn the everyday reset into a
# 17 GiB dependency rebuild.
check "Iteration 33 repository clean recipes separate workspace artifacts from a full target wipe" bash -c '
  gq -q "^clean:" Justfile &&
  gq -q "clean --workspace --locked" Justfile &&
  gq -q "^clean-full:" Justfile &&
  gq -q "clean --locked" Justfile &&
  gq -q "plugins/read-aloud/target" Justfile &&
  gq -q "sdk/rust/inkvault-plugin-sdk/target" Justfile &&
  gq -q "build-script-build" Justfile
'

# Long table cells used to be clipped: every cell forced `whitespace_nowrap`, so text that did not
# fit simply disappeared, and every column was an equal-width `flex_1`, so a column holding a
# sentence was as wide as one holding a number. Column widths now come from the CSS automatic table
# layout over measured min-content/max-content widths, and alignment moved from `justify_*` — which
# can only move the whole text block and therefore leaves every wrapped line left-aligned — to
# `text_align`, which needs the cell to hand the text its full width (a column stack does, through
# the default `align-items: stretch`). The absence check is scoped with `-B20` to the cell's own
# style chain so the many unrelated `whitespace_nowrap` call sites in this file cannot mask a
# regression that re-adds it to the cell.
# `git grep` refuses a pattern whose escaped parentheses do not balance, and the cell's
# `.text_align(match …` line never closes its parenthesis on the same line, so the region is anchored
# on the paren-free `box_widths.get` and read forwards with `-A8`: that window is exactly the cell's
# own style chain, which is what makes the absence check below meaningful.
check "Iteration 33 rendered table cells wrap and columns use the automatic table layout" bash -c '
  gq -q "fn table_cell_box_widths" crates/app/src/ui/window &&
  gq -q "fn table_column_metrics_px" crates/app/src/ui/window &&
  gq -q "fn measure_table_text" crates/app/src/ui/window &&
  gq -q "distribute_table_column_widths(min, max, available_content)" crates/app/src/ui/window &&
  gq -q "box_widths\.get" crates/app/src/ui/window &&
  gq -A8 "box_widths\.get" crates/app/src/ui/window | grep -q "text_align" &&
  gq -A8 "box_widths\.get" crates/app/src/ui/window | grep -q "flex_col()" &&
  gq -A8 "box_widths\.get" crates/app/src/ui/window | grep -q "justify_center()" &&
  ! gq -A8 "box_widths\.get" crates/app/src/ui/window | grep -q "whitespace_nowrap"
'
# `table.rs` is the newest file in the tree, so it may still be untracked when this audit runs on a
# working copy: `git grep` silently reports "no match" for a path outside the index, which would make
# these guards fail on a correct tree. `tree_grep_q -u` searches untracked paths as well.
check "Iteration 33 table columns are resolved once per table and shared by every row" bash -c '
  tree_grep_q -u "pub fn distribute_table_column_widths" crates/core/src/display_map/table.rs &&
  tree_grep_q -u "pub fn longest_unbreakable_token" crates/core/src/display_map/table.rs &&
  tree_grep_q -u "pub fn display_width_proxy" crates/core/src/display_map/table.rs &&
  gq -q "pub struct MarkdownTableColumn" crates/core/src/display_map/model.rs &&
  gq -q "pub columns: Arc<MarkdownTableColumns>" crates/core/src/display_map/model.rs &&
  gq -q "fn attach_table_column_metrics" crates/core/src/display_map/builder.rs &&
  gq -q "attach_table_column_metrics(&mut blocks);" crates/core/src/display_map/builder.rs &&
  gq -q "rendered_table_carries_table_level_column_metrics_shared_by_every_row" crates/core/tests/display_map_golden.rs
'
check "Iteration 33 table layout arithmetic is pinned by tests" bash -c '
  gq -q "mod iteration33_table_layout_tests" crates/app/src/ui/window &&
  gq -q "table_row_box_widths_fill_the_readable_column_exactly" crates/app/src/ui/window &&
  gq -q "table_row_box_widths_never_squeeze_text_below_min_content" crates/app/src/ui/window &&
  gq -q "table_column_metrics_are_cached_per_table_and_typography" crates/app/src/ui/window &&
  tree_grep_q -u "distribution_fills_the_row_when_content_already_fits" crates/core/src/display_map/table.rs
'


# Iteration 34: independent flat Files projection, explicit sort/follow metadata, Source Control,
# active TTS boundary polling and deeper render telemetry.
check "Iteration 34 flat Files projection owns independent sort/manual state" bash -c 'gq -q "pub flat_file_sort: TreeSortMode" crates/core/src/session.rs && gq -q "pub sidebar_follow_active_file: bool" crates/core/src/session.rs && gq -q "pub manual_flat_file_order" crates/core/src/vault/metadata.rs && gq -q "fn render_flat_files" crates/app/src/ui/window && gq -q "ordered_flat_file_paths" crates/app/src/ui/file_tree.rs'
check "Iteration 34 file metadata exposes creation time and explicit sort menu/follow toggle" bash -c 'gq -q "pub created: Option<SystemTime>" crates/core/src/vault/model.rs && gq -q "CreatedNewest" crates/core/src/session.rs && gq -q "ContextMenuTarget::SidebarSort" crates/app/src/ui/window && gq -q "sidebar_follow_active_file" crates/app/src/ui/window && gq -q "FileTooltipOverlay" crates/app/src/ui/window && gq -q "utc_timestamp_label(node.created)" crates/app/src/ui/window'
check "Iteration 34 Git Source Control is status-derived and auto commit is opt-in" bash -c 'gq -q "pub fn status_all" crates/app/src/git/command.rs && gq -q "pub fn set_staged" crates/app/src/git/command.rs && gq -q "pub fn set_all_staged" crates/app/src/git/command.rs && gq -q "pub fn revert_change" crates/app/src/git/command.rs && gq -q "GitRequest::CommitAll" crates/app/src/git/worker.rs && gq -q "git_auto_commit_interval_minutes: 0" crates/core/src/session.rs && gq -q "fn render_git_changes_sidebar" crates/app/src/ui/window'
check "Iteration 34 Read Aloud removes the fixed active 20ms seam" bash -c 'gq -q "PLAYBACK_POLL_INTERVAL: Duration = Duration::from_millis(2)" crates/app/src/plugins/read_aloud.rs && gq -q "SYNTHESIS_POLL_INTERVAL: Duration = Duration::from_millis(5)" crates/app/src/plugins/read_aloud.rs && gq -q "IDLE_WORKER_WAIT: Duration = Duration::from_millis(20)" crates/app/src/plugins/read_aloud.rs && gq -q "worker_wait_timeout(&state)" crates/app/src/plugins/read_aloud.rs'
check "Iteration 34 render telemetry distinguishes file/search surfaces and interval gauges" bash -c 'gq -q "SidebarFlatRowMaterialize" crates/app/src/render_telemetry.rs && gq -q "GlobalSearchRowMaterialize" crates/app/src/render_telemetry.rs && gq -q "SpotlightRowMaterialize" crates/app/src/render_telemetry.rs && gq -q "pub fn set(counter: Counter, value: u64)" crates/app/src/render_telemetry.rs && gq -q "GlobalSearchScrollDistancePx" crates/app/src/render_telemetry.rs && gq -q "if printed >= 16" crates/app/src/render_telemetry.rs'

check "Iteration 34 preserves legacy Tree rail order and renders insertion feedback" bash -c 'gq -q "key.trim() == \"open-vault\"" crates/core/src/session.rs && gq -q "\*key = \"files-tree\".into()" crates/core/src/session.rs && gq -q "activity_rail_insertion_line_for" crates/app/src/ui/window && gq -q "style.border_t_1().border_color(TEXT)" crates/app/src/ui/window'
check "Iteration 34 architecture decision and report are bundled" bash -c 'test -f docs/adr/0025-iteration-34-sidebar-files-git-and-playback-seams.md && gq -q "ADR-0025" docs/adr/README.md && gq -q "35.12. Iteration 34" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-34-report.md'

# Iteration 35: target compile repair, drag-hover safety, floating TTS launcher, chunk policy UI,
# TTS seam diagnostics/retry hardening and realistic optimized render profiling.
check "Iteration 35 repairs target compile surfaces and keeps one hover style per draggable row" bash -c 'gq -q "StatefulInteractiveElement" crates/app/src/ui/window && ! gq -q "tooltip_show_delay" crates/app/src/ui/window && gq -q "label: impl Into<SharedString>" crates/app/src/ui/window && ! gq -q "fn schedule_git_changes_refresh" crates/app/src/ui/window && ! gq -q "row = row.hover" crates/app/src/ui/window && ! gq -q "line = line.hover" crates/app/src/ui/window'
check "Iteration 35 rail defaults are Tree Flat Search Git TTS with no create-note rail action" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
a=s.index("const ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER")
b=s.index("];", a)+2
block=s[a:b]
expected=["files-tree", "files-flat", "search", "git-changes", "read-aloud"]
pos=[block.index(f"\"{key}\"") for key in expected]
assert pos == sorted(pos)
assert "new-note" not in block
PY2'
check "Iteration 35 the Read Aloud player row owns provider start stop render and settings actions" bash -c 'python3 -S - <<"PY35"
from pathlib import Path
w = __import__("window_source").text()
def body(name, s=w):
    start = s.index("fn " + name + "(")
    rest = s[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = s[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
player = body("render_read_aloud_player")
# Iteration 82 replaced the floating launcher with a composition row, so the five controls are
# pinned where they now live. Start and stop are one control by design (the row has one transport
# button that means "carry on from here"), so the guard pins the *branch* that reaches both:
# an idle or finished session starts, anything else toggles. Asserting the two ids separately is
# what the old card could do and the row cannot, and a guard that named one id twice would be
# vacuous.
for needle in [
    "read-aloud-player-primary",
    "read-aloud-player-provider",
    "read-aloud-player-render",
    "read-aloud-player-settings",
]:
    assert needle in player, (needle, player[:300])
assert "PlaybackStatus::Idle | PlaybackStatus::Finished" in player, player
assert "this.start_read_aloud_from_ui(cx);" in player, player
assert "this.toggle_read_aloud(cx);" in player, player
PY35'
check "Iteration 35 configurable speech target is persisted and shared by playback and recording" bash -c 'gq -q "pub chunk_target_chars: usize" crates/core/src/session.rs && gq -q "SpeechChunkPolicy::from_target" crates/app/src/ui/window && gq -q "read-aloud-chunk-down" crates/app/src/ui/window && gq -q "read-aloud-chunk-up" crates/app/src/ui/window'
check "Iteration 35 TTS diagnostics expose boundary handoff tail silence and bounded five-attempt retry" bash -c 'gq -q "\[tts-telemetry\] segment-finished" crates/app/src/plugins/read_aloud.rs && gq -q "host_handoff_ms" crates/app/src/plugins/read_aloud.rs && gq -q "tail_silence_ms" crates/app/src/plugins/read_aloud.rs && gq -q "pub fn trailing_silence_seconds" crates/app/src/plugins/tts_host.rs && gq -q "TTS_MAX_ATTEMPTS: u8 = 5" crates/app/src/plugins/tts_host.rs && gq -q '"'"'"--connect-timeout"'"'"' crates/app/src/plugins/tts_host.rs'
check "Iteration 35 profiling has optimized dependencies and a release-shaped diagnostics profile" bash -c 'gq -q "\[profile.dev.package.\"\*\"\]" Cargo.toml && gq -q "\[profile.profiling\]" Cargo.toml && gq -q "perf-dev \*args" Justfile && gq -q "app_profile=" crates/app/src/render_telemetry.rs'
check "Iteration 35 flat rows retain the muted parent-folder secondary label" bash -c 'gq -q "folder_name" crates/app/src/ui/window && gq -q "TEXT_MUTED.with_alpha(0.72)" crates/app/src/ui/window'
check "Iteration 35 architecture decision and handbook amendment are bundled" bash -c 'test -f docs/adr/0026-iteration-35-profiled-ui-and-read-aloud-boundary-observability.md && gq -q "ADR-0026" docs/adr/README.md && gq -q "35.13. Iteration 35" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 35 report is bundled" test -f docs/iteration_reports/inkvault-iteration-35-report.md

# Iteration 36: target GPUI compile correction, single Read Aloud surface/system pre-render,
# committed FTS delta visibility and the requested breadcrumb/tree icon chrome.
check "Iteration 36 removes unsupported delayed-tooltip calls and stale TTS icon constants" bash -c '! gq -q "tooltip_show_delay" crates/app/src/ui/window && ! gq -q "pub const TTS_STOP" crates/app/src/ui/icons.rs && ! gq -q "pub const TTS_RECORD" crates/app/src/ui/icons.rs && gq -q "soft_wrap_filename" crates/app/src/ui/window'
check "Iteration 36 top chrome uses breadcrumbs and the shared Git branch SVG" bash -c 'test -f crates/app/assets/icons/git-branch.svg && gq -q "GIT_BRANCH" crates/app/src/ui/icons.rs && gq -q "fn render_document_breadcrumbs" crates/app/src/ui/window && gq -q "relative_modified_label" crates/app/src/ui/window && test "$(count_lines "icons::GIT_BRANCH" crates/app/src/ui/window)" -ge 2'
# Iteration 83 folded the player separate "To file" button (id read-aloud-player-to-file) into
# the follow toggle, so the pinned id is the surviving carrier of the same explicit-close surface.
check "Iteration 36 Read Aloud is one explicit-close lower surface and pre-renders macOS system speech" bash -c 'gq -q "fn close_read_aloud_panel" crates/app/src/ui/window && gq -q "read-aloud-player-follow" crates/app/src/ui/window && ! gq -q "fn render_read_aloud_overlay" crates/app/src/ui/window && gq -q "pub fn prepare_system_audio" crates/app/src/plugins/tts_host.rs && gq -q '"'"'"/usr/bin/say"'"'"' crates/app/src/plugins/tts_host.rs && gq -q "mode={}" crates/app/src/plugins/read_aloud.rs'
check "Iteration 36 watcher index deltas publish only after a writer flush barrier" bash -c 'gq -q "Flush(std::sync::mpsc::SyncSender" crates/search-index/src/model.rs && gq -q "pub fn flush(&self)" crates/search-index/src/writer.rs && gq -q "flush_makes_new_body_visible_to_a_fresh_reader" crates/search-index/src/writer.rs && gq -q "AppEvent::IndexChanged" crates/app/src/ui/window && gq -q "match index_writer.flush()" crates/app/src/ui/window'
check "Iteration 36 tree/flat chrome and source default match the target request" bash -c 'for f in files-flat tree-file tree-folder triangle-down triangle-right; do test -f "crates/app/assets/icons/$f.svg" || exit 1; done && gq -q "icons::TREE_FOLDER" crates/app/src/ui/window && gq -q "icons::TRIANGLE_DOWN" crates/app/src/ui/window && gq -A30 "fn on_tree_click" crates/app/src/ui/window | grep -q "toggle_tree_folder" && gq -q "show_markdown_source: true" crates/core/src/session.rs'
check "Iteration 36 architecture decision and report are bundled" bash -c 'test -f docs/adr/0027-iteration-36-continuity-search-and-workspace-chrome.md && gq -q "ADR-0027" docs/adr/README.md && gq -q "35.14. Iteration 36" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-36-report.md'

# Iteration 37: compile cleanup, compact file metadata surfaces, active-file following, durable TTS
# sessions/render queue and Edge WebSocket compatibility hardening.
check "Iteration 37 removes the target compile-warning icon constants and keeps breadcrumb text colors type-stable" bash -c '! gq -q "pub const CHEVRON_RIGHT" crates/app/src/ui/icons.rs && ! gq -q "pub const GIT_HISTORY" crates/app/src/ui/icons.rs && gq -A8 "text_color(if is_file" crates/app/src/ui/window | grep -q "Hsla::from(TEXT_CHROME)"'
check "Iteration 37 file tooltips are compact and folder hover reports immediate child counts" bash -c 'gq -q "struct FileTooltipOverlay" crates/app/src/ui/window && gq -q "folder_child_counts" crates/app/src/ui/window && gq -q "{files} files · {folders} folders" crates/app/src/ui/window && gq -A100 "fn render_file_tooltip_overlay" crates/app/src/ui/window | grep -q "w(rems(26.0))"'
check "Iteration 37 active files are highlighted independently from selection in tree and flat files" bash -c 'test "$(count_lines "let active = active_file == Some(id);" crates/app/src/ui/window)" -ge 2 && test "$(count_lines "if active {" crates/app/src/ui/window)" -ge 2 && gq -q "request_sidebar_reveal_for_active_file" crates/app/src/ui/window'
check "Iteration 37 Read Aloud survives navigation and the floating panel blocks editor pointer-through" bash -c 'gq -q "current_revision == plan.revision" crates/app/src/ui/window && gq -q "self.vault.active_document != Some(plan.document_id)" crates/app/src/ui/window && gq -A420 "fn render_read_aloud_player" crates/app/src/ui/window | grep -q "occlude()" && gq -q "spoken_doc_mismatch" crates/app/src/ui/window'
check "Iteration 37 queues background TTS renders and names Downloads output after file and provider" bash -c 'gq -q "read_aloud_render_queue: VecDeque<QueuedTtsRender>" crates/app/src/ui/window && gq -q "read_aloud_render_queue_lines" crates/app/src/ui/window && gq -q "output_stem" crates/app/src/plugins/read_aloud.rs && gq -q "provider_suffix" crates/app/src/plugins/read_aloud.rs && gq -q "finish_to_downloads_named" crates/app/src/plugins/tts_host.rs'
check "Iteration 37 Edge compatibility raises frame-count headroom while retaining the bounded byte cap" bash -c 'gq -q "MAX_TTS_WEBSOCKET_MESSAGES: usize = 8 \* 1024" crates/plugin-runtime/src/lib.rs && gq -q "MAX_TTS_WEBSOCKET_MESSAGES: usize = 8 \* 1024" crates/app/src/plugins/tts_host.rs && gq -q "bytes > MAX_TTS_RESPONSE_BYTES" crates/plugin-runtime/src/lib.rs && gq -q "total > plan.max_response_bytes" crates/app/src/plugins/tts_host.rs'
check "Iteration 37 TTS lookahead is deeper and render/To-file controls expose background state" bash -c 'gq -q "READ_ALOUD_BASE_PREFETCH_AHEAD: usize = 2" crates/app/src/plugins/read_aloud.rs && gq -q "READ_ALOUD_SLOW_PREFETCH_AHEAD: usize = 3" crates/app/src/plugins/read_aloud.rs && gq -q "MAX_SYNTHESIS_IN_FLIGHT: usize = 3" crates/app/src/plugins/read_aloud.rs && gq -q "Render queue" crates/app/src/ui/window && gq -q "TtsRenderQueueTooltip" crates/app/src/ui/window'
check "Iteration 37 Git popup is right-anchored and active Git control has no filled background" bash -c 'gq -q "git_popup_right" crates/app/src/ui/window && gq -A15 "git-history-popup" crates/app/src/ui/window | grep -q "right(rems(git_popup_right" && ! gq -A25 "git-history-toggle" crates/app/src/ui/window | grep -q "bg(if history_active"'
check "Iteration 37 architecture decision and report are bundled" bash -c 'test -f docs/adr/0028-iteration-37-tts-continuity-file-hover-and-active-file.md && gq -q "ADR-0028" docs/adr/README.md && gq -q "35.15. Iteration 37" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-37-report.md'

# Iteration 38: corrected target compile surfaces, editor/caret edge behavior, exclusive inline-title
# editing, native macOS spelling decoration, explicit creation scope and click-vs-drag minimap input.
# Iteration 46 reintroduced a Read Aloud `cancel`, but as live code rather than the dead
# unit-returning helper this guard originally pinned: it now returns the superseded generation and
# is called from the window. The guard therefore keeps asserting that the Iteration 38 removals
# stay removed -- `invalidate_if_stale`, and the old `cancel` whose body only bumped the generation
# and returned `()` -- and additionally pins the live replacement together with its caller, so the
# pair cannot drift apart unnoticed again. The fixed-string form is deliberate: `(&self)` is a
# literal in a BRE but a capture group in an ERE, and this audit falls back to an ERE engine.
check "Iteration 38 clears the supplied compile diagnostics and dead Read Aloud methods" bash -c 'gq -q "for node in self.vault.tree.nodes.iter()" crates/app/src/ui/window && gq -q "VaultNodeKind::Markdown | VaultNodeKind::Image" crates/app/src/ui/window && gq -q "into_any_element()" crates/app/src/ui/window && ! gq -q "pub fn invalidate_if_stale" crates/app/src/plugins/read_aloud.rs && ! gq -Fq "pub fn cancel(&self) {" crates/app/src/plugins/read_aloud.rs && gq -Fq "pub fn cancel(&self) -> Option<u64>" crates/app/src/plugins/read_aloud.rs && gq -Fq "read_aloud_recorder.cancel()" crates/app/src/ui/window'
check "Iteration 38 caret movement reaches document edges and edit reveal follows shaped post-layout geometry" bash -c 'gq -q "self.cursor.set_offset(self.rope.len(), modify, false)" crates/core/src/document/editor_adapter.rs && gq -q "self.cursor.set_offset(0, modify, false)" crates/core/src/document/editor_adapter.rs && gq -q "vertical_line_movement_uses_document_edges_when_there_is_no_adjacent_row" crates/core/tests/editor_properties.rs && gq -q "queue_active_caret_reveal_after_layout" crates/app/src/ui/window && gq -q "pending_caret_reveal_until" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && gq -q "caret_visibility_scroll_delta" crates/app/src/ui/window'
check "Iteration 38 vertical navigation does not swallow same-byte shaped moves or force reverse reveal snaps" bash -c 'python3 -S - <<"PYVNAV"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


window = __import__("window_source").text()
w = flat(window)
assert "fall through to the rope logical-line mover" in w
assert "keyboard navigation" in w
reveal = fn_body(window, "reveal_active_caret")
assert ".editor_pointer_rows" in reveal and ".borrow()" in reveal, (
    "the coarse pass reads the captured painted rows, not an estimate"
)
assert "self.editor_pointer_rows_are_current()" in reveal, (
    "a delta measured at another scroll offset is refused, not applied"
)
assert "self.editor_painted_window()" in reveal
assert "unpainted_row_landing(" in reveal
assert "EDITOR_SCROLL_FALLBACK_ROW_HEIGHT" not in reveal, (
    "the landing is a row index decided by the painted window; no row-height estimate remains"
)
PYVNAV'
check "Iteration 38 filename editing has one caret, normalized fallback empty names and native click selection semantics" bash -c 'gq -q "fn default_rename_stem" crates/app/src/ui/window && gq -q "normalize_rename_stem" crates/app/src/ui/window && gq -q "edit.value.is_empty()" crates/app/src/ui/window && gq -q "workspace.rename_edit.is_none()" crates/app/src/ui/window && gq -q "fn rename_cursor_for_position" crates/app/src/ui/window && gq -q "fn rename_word_range" crates/app/src/ui/window && gq -q "event.click_count >= 3" crates/app/src/ui/window && gq -q "event.click_count == 2" crates/app/src/ui/window && gq -q "rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte" crates/app/src/ui/window'
check "Iteration 38 metadata tooltips avoid the hovered file or breadcrumb with bounded custom placement" bash -c 'gq -q "fn begin_file_tooltip" crates/app/src/ui/window && gq -q "fn render_file_tooltip_overlay" crates/app/src/ui/window && gq -A110 "fn render_file_tooltip_overlay" crates/app/src/ui/window | grep -q "FileTooltipPlacement::Sidebar" && gq -A110 "fn render_file_tooltip_overlay" crates/app/src/ui/window | grep -q "FileTooltipPlacement::Breadcrumb" && gq -q "trail-{index}" crates/app/src/ui/window'
check "Iteration 38 macOS spelling is asynchronous revision-bound and uses wavy GPUI decoration" bash -c 'gq -q "APP_SETTINGS_SCHEMA: u32 = 14" crates/core/src/session.rs && gq -q "pub spellcheck: bool" crates/core/src/session.rs && test -f crates/app/src/spellcheck.rs && gq -q "MIN_PASS_INTERVAL" crates/app/src/spellcheck.rs && gq -q "NSSpellChecker" crates/app/src/platform/macos.rs && gq -q "spellcheck_revision == Some(revision)" crates/app/src/ui/window && gq -A12 "fn decoration_underline" crates/app/src/ui/editor_block.rs | grep -q "wavy: true" && gq -q "a_wave_and_a_selection_are_separate_layers" crates/app/src/ui/editor_block.rs'
check "Iteration 38 global create is root-scoped while folder context menus provide the parent" bash -c 'gq -A8 "fn spawn_create" crates/app/src/ui/window | grep -q "spawn_create_with_parent(folder, None)" && gq -q "fn context_create_parent" crates/app/src/ui/window && gq -q "spawn_create_with_parent(false, note_parent.clone())" crates/app/src/ui/window && gq -q "spawn_create_with_parent(true, folder_parent.clone())" crates/app/src/ui/window'
check "Iteration 38 tree toolbar toggles all folders and exposes action tooltips" bash -c 'gq -q "Collapse all folders" crates/app/src/ui/window && gq -q "Expand all folders" crates/app/src/ui/window && gq -A60 "fn collapse_tree_button" crates/app/src/ui/window | grep -q "this.vault.expanded.clear()" && gq -A60 "fn collapse_tree_button" crates/app/src/ui/window | grep -q "collect()" && gq -A30 "fn tree_sort_button" crates/app/src/ui/window | grep -q "tooltip" && gq -A35 "fn new_note_button" crates/app/src/ui/window | grep -q "tooltip" && gq -A35 "fn new_folder_button" crates/app/src/ui/window | grep -q "tooltip"'
# Iteration 62 replaced the content-space click mapping (`minimap_click_progress`, which named a row in
# the atlas picture) with the scrollbar-position rule (`scrollbar_track_progress`), and made the click
# travel through the editor own tween. The guard keeps its own invariant -- a click animates while a
# viewport-marker drag is a direct move -- so it now pins the shared progress rule and the tween request
# on the click path instead of the deleted mapping.
check "Iteration 38 minimap distinguishes click animation from viewport-marker drag" bash -c 'gq -q "MINIMAP_DRAG_THRESHOLD_PX" crates/app/src/ui/window && gq -q "fn scrollbar_track_progress" crates/app/src/ui/window && gq -q "fn begin_minimap_gesture" crates/app/src/ui/window && gq -A80 "fn begin_minimap_gesture" crates/app/src/ui/window | grep -q "animate_editor_scroll_to_progress" && gq -q "pressed_on_marker" crates/app/src/ui/window && gq -q "scrollbar_drag_started" crates/app/src/ui/window && gq -q "scrollbar_drag_ended" crates/app/src/ui/window && gq -q "viewport_marker_fraction" crates/app/src/ui/minimap.rs && gq -q "the_band_fraction_matches_the_painted_band" crates/app/src/ui/minimap.rs'
check "Iteration 38 architecture decision and report are bundled" bash -c 'test -f docs/adr/0029-iteration-38-editor-input-spellcheck-and-minimap-gesture.md && gq -q "ADR-0029" docs/adr/README.md && gq -q "35.16. Iteration 38" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-38-report.md'

# Iteration 39: caret/viewport ownership, exact minimap pointer geometry, cross-platform system
# spelling adapters and committed-search-index consistency/diagnostics.
check "Iteration 39 clears supplied dead-code warnings without restoring obsolete create-parent semantics" bash -c '! gq -q "pub fn create_parent" crates/app/src/models/vault_model.rs && gq -q "fn caret_visibility_scroll_delta" crates/app/src/ui/window'
check "Iteration 39 caret reveal is revision-bound cancellable and list-prefix aware" bash -c 'gq -q "pending_caret_reveal_document" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && gq -q "pending_caret_reveal_revision" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && gq -q "pending_caret_reveal_cursor" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && gq -q "fn cancel_pending_caret_reveal" crates/app/src/ui/window && gq -q "fn editor_body_layout_local_byte" crates/app/src/ui/window && gq -q "list_prefix_source_positions_map_to_body_visual_column_zero" crates/app/src/ui/window'
check "Iteration 39 editor pointer and bottom viewport geometry are explicitly owned by the editor surface" bash -c 'gq -q "cursor(CursorStyle::IBeam)" crates/app/src/ui/window && gq -q "ListState viewport stop above the status bar" crates/app/src/ui/window && gq -q "viewport_bottom - 4.0 \* self.app.settings.ui_zoom" crates/app/src/ui/window'
check "Iteration 39 minimap uses its painted bounds and same-surface mouse lifecycle" bash -c 'gq -q "minimap_interaction_bounds" crates/app/src/ui/window && gq -q "fn minimap_pointer_ratio" crates/app/src/ui/window && gq -A100 "editor-minimap-interaction" crates/app/src/ui/window | grep -q "on_mouse_move" && gq -A100 "editor-minimap-interaction" crates/app/src/ui/window | grep -q "on_mouse_up" && gq -A35 "fn begin_minimap_gesture" crates/app/src/ui/window | grep -q "cancel_pending_caret_reveal"'
check "Iteration 39 spell checking uses documented macOS and Windows system services with GPUI wavy decoration" bash -c 'gq -q "checkSpellingOfStringStartingAt" crates/app/src/platform/macos.rs && gq -q "automaticallyIdentifiesLanguages" crates/app/src/platform/macos.rs && gq -q "ISpellCheckerFactory" crates/app/src/platform/windows.rs && gq -q "checker.Check" crates/app/src/platform/windows.rs && gq -q "target_os = \"windows\"" crates/app/src/spellcheck.rs && gq -q "System spell checking" crates/app/src/ui/window && gq -q "wavy: true" crates/app/src/ui/editor_block.rs'
check "Iteration 39 search startup and delta indexing publish only committed reader-visible state" bash -c 'gq -A130 "fn start_initial_index" crates/app/src/ui/window | grep -q "match index_writer.flush()" && gq -A280 "fn reindex_vault_deltas" crates/app/src/ui/window | grep -q "match index_writer.flush()" && gq -A280 "fn reindex_vault_deltas" crates/app/src/ui/window | grep -q "attempt >= 4" && gq -q "ExternalWorkspaceEntryCreated" crates/app/src/ui/window && gq -q "flush_exposes_committed_document_cardinality_for_diagnostics" crates/search-index/src/writer.rs'
check "Iteration 39 diagnostic search logs expose vault/index cardinality and query lifecycle" bash -c 'gq -q "pub diagnostics: bool" crates/search-index/src/model.rs && gq -q "indexed_documents: usize" crates/search-index/src/model.rs && gq -q "pub fn document_count" crates/search-index/src/lib.rs && gq -q "search worker dispatch" crates/search-index/src/reader.rs && gq -q "search UI dispatch" crates/app/src/ui/window && gq -q "search UI result" crates/app/src/ui/window'
check "Iteration 39 architecture decision and report are bundled" bash -c 'test -f docs/adr/0030-iteration-39-editor-scroll-minimap-spellcheck-search-consistency.md && gq -q "ADR-0030" docs/adr/README.md && gq -q "35.17. Iteration 39" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-39-report.md'

# Iteration 40: stable edit scroll ownership, independent minimap click/drag/wheel semantics,
# system-language spelling, selection replacement, index-health repair/telemetry and sidebar state.
check "Iteration 40 edit reveal follows viewport edges without recentering or restoring the virtual title" bash -c 'gq -q "queue_active_caret_reveal_after_layout()" crates/app/src/ui/window && gq -q "edit_reveal_never_recenters_a_caret_that_is_already_visible" crates/app/src/ui/window && ! gq -q "pending_caret_reveal_center_when_low" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window && ! gq -q "caret_visibility_scroll_delta_with_policy" crates/app/src/ui/window && gq -q "preserve_scroll" crates/app/src/ui/window && gq -q "smallest coherent invalidation" crates/app/src/ui/window'
check "Iteration 40 native text input and paste replace the active editor selection" bash -c 'gq -q "fn editor_platform_replacement_range" crates/app/src/ui/window && gq -q "platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range" crates/app/src/ui/window && gq -A140 "fn paste_editor_clipboard" crates/app/src/ui/window | grep -q "document.editor.insert" && gq -A140 "fn paste_editor_clipboard" crates/app/src/ui/window | grep -q "platform_edit_applied"'
# A selection is an anchor and a head, and the head is not always the larger offset: a drag from
# right to left or `Shift+Left` leave the anchor past the head, and an unnormalized anchor..head is
# an inverted range `replace` refuses -- which a paste or an Enter then swallowed as a no-op. The
# insert path is the one operation every insertion goes through, so it normalizes the pair itself.
check "editor insert normalizes the selection so a paste and an Enter replace a backwards selection" bash -c 'gq -A14 "pub fn insert(&mut self, text: &str)" crates/core/src/document/editor_adapter.rs | grep -q "anchor.0.min(head.0)" && gq -A14 "pub fn insert(&mut self, text: &str)" crates/core/src/document/editor_adapter.rs | grep -q "anchor.0.max(head.0)" && gq -q "insert_replaces_a_backwards_selection_instead_of_being_refused" crates/core/tests/editor_properties.rs && gq -q "markdown_enter_replaces_a_backwards_selection" crates/core/tests/editor_properties.rs'
check "Iteration 40 minimap track click and marker drag are independent from accelerated wheel scrolling" bash -c 'gq -A70 "fn begin_minimap_gesture" crates/app/src/ui/window | grep -q "scrollbar_track_progress(visible_fraction, local_ratio)" && gq -A70 "fn begin_minimap_gesture" crates/app/src/ui/window | grep -q "animate_editor_scroll_to_progress(target, viewport_height, cx)" && gq -q "grab_offset_fraction" crates/app/src/ui/window && gq -A65 "fn update_minimap_drag" crates/app/src/ui/window | grep -q "grab_offset_fraction" && gq -A65 "fn update_minimap_drag" crates/app/src/ui/window | grep -q "let target = (top / travel).clamp(0.0, 1.0);" && gq -A30 "fn scroll_editor_from_minimap_wheel" crates/app/src/ui/window | grep -q "gesture.dragging"'
check "Iteration 40 spelling discovers and intersects user/system dictionaries on macOS and Windows" bash -c 'gq -q "userPreferredLanguages" crates/app/src/platform/macos.rs && gq -q "availableLanguages" crates/app/src/platform/macos.rs && gq -q "Get-WinUserLanguageList" crates/app/src/platform/windows.rs && gq -q "get_SupportedLanguages" crates/app/src/platform/windows.rs && gq -q "Cyrillic" crates/app/src/platform/macos.rs crates/app/src/platform/windows.rs && gq -q "common = common.filter" crates/app/src/platform/macos.rs && gq -q "common.IntersectWith(misses)" crates/app/src/platform/windows.rs'
check "Iteration 40 search health audit compares files, FTS and source metadata before targeted repair" bash -c 'gq -q "pub struct IndexExpectedDocument" crates/search-index/src/model.rs && gq -q "AuditDocuments" crates/search-index/src/model.rs crates/search-index/src/writer.rs && gq -q "document_audit_rows" crates/search-index/src/lib.rs && gq -q "fts_document_paths" crates/search-index/src/lib.rs && gq -q "outdated_paths" crates/search-index/src/model.rs crates/search-index/src/writer.rs && gq -q "health-audit expected=" crates/app/src/ui/window && gq -q "health-repair repaired=" crates/app/src/ui/window'
check "Iteration 40 search diagnostics are guaranteed visible when render diagnostics are enabled" bash -c 'gq -q "console_diagnostics = enabled || env_enabled(\"INKVAULT_RENDER_TELEMETRY\")" crates/app/src/diagnostics.rs && test "$(count_lines "\[search-telemetry\]" crates/app/src/ui/window)" -ge 6'
check "Iteration 40 sidebar follow has its own control and tree/flat top paths persist across sessions" bash -c 'gq -q "fn sidebar_follow_button" crates/app/src/ui/window && gq -q "pending_sidebar_reveal" crates/app/src/ui/window && gq -Fq "strategy: RevealStrategy::CentreIfOffscreen," crates/app/src/ui/window && gq -q "sidebar_tree_top_path" crates/core/src/session.rs crates/app/src/ui/window && gq -q "sidebar_flat_top_path" crates/core/src/session.rs crates/app/src/ui/window && gq -q "reveal_fixed_row_list_item" crates/app/src/ui/window && gq -q "center_fixed_row_list_item" crates/app/src/ui/window && gq -q "sidebar_tree_top_path, None" crates/core/src/session.rs && gq -q "archive/older.md" crates/core/src/session.rs'
check "Iteration 40 tree disclosure uses the shared row click handler only" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
s=__import__("window_source").text()
chunk=s[s.index("tree-disclosure-"):s.index("tree-disclosure-placeholder-")]
assert ".on_click" not in chunk and ".on_mouse_down" not in chunk
# The click handler belongs to the tree row renderer, which the split put in `mod.rs`.
# No `let mut row` sits before the disclosure any more, so the row is the renderer body itself.
start=s.index("fn render_tree")
row=s[start:s.index("\n    fn ", start)]
assert "on_mouse_down" in row or "on_click" in row
PY2'
# The two switcher actions are message ids (iteration 98, item 6): the source names them, the catalog
# holds the Russian. Pinning the Russian in the Rust source is what let the popup speak Russian in
# every language, so the guard now asks the two files the two questions they own.
check "Iteration 40 vault switcher is compact, path-free, searchable and uses the folder triangle" bash -c 'gq -q "icons::TRIANGLE_RIGHT" crates/app/src/ui/window && gq -q "vault-switcher-search" crates/app/src/ui/window && gq -q "tr(\"Open folder as Vault\")" crates/app/src/ui/window && gq -q "tr(\"Open vault manager\")" crates/app/src/ui/window && gq -q "file_name()" crates/app/src/ui/window && gq -q "vault-switcher-system-temporary" crates/app/src/ui/window'
check "Iteration 40 architecture decision and report are bundled" bash -c 'test -f docs/adr/0031-iteration-40-stable-scroll-index-health-and-system-language-input.md && gq -q "ADR-0031" docs/adr/README.md && gq -q "35.18. Iteration 40" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-40-report.md'

# Iteration 41: explicit search semantics, coherent editor geometry, foreground-light paste,
# watcher-hint content verification and state-preserving sidebar/Git/TTS transitions.
check "Iteration 41 search modes use bounded occurrence results and repaired Unicode fixtures" bash -c 'for f in search-regex search-match-case search-whole-word search-smart-match; do test -f "crates/app/assets/icons/$f.svg" || exit 1; gq -q "icons/$f.svg" crates/app/src/assets.rs || exit 1; gq -q "SEARCH_$(printf "%s" "${f#search-}" | tr "[:lower:]-" "[:upper:]_")" crates/app/src/ui/icons.rs || exit 1; done && gq -q "pub struct SearchOptions" crates/search-index/src/model.rs && gq -q "SEARCH_OCCURRENCE_LIMIT: usize = 500" crates/search-index/src/lib.rs && test -f "fixtures/search-eval/corpus/русский/порт.md" && ! find fixtures/search-eval/corpus -name "#U*" -print -quit | grep -q .'
check "Iteration 41 minimap and spelling edits preserve completed-frame and revision coherence" bash -c 'gq -q "fn minimap_viewport_rows" crates/app/src/ui/window && gq -q "editor_scrollbar_observed_units" crates/app/src/ui/window && ! gq -q "fn minimap_interaction_height" crates/app/src/ui/window && gq -q "fn rebase_source_ranges_after_edit" crates/app/src/ui/window'
check "Iteration 41 caret and input features include downstream wrap affinity" bash -c 'gq -q "fn caret_position_for_index" crates/app/src/ui/window && gq -q "animate_far_offscreen_enter_to_caret" crates/app/src/ui/window && gq -q "guessesForWordRange" crates/app/src/platform/macos.rs && gq -q "focus_editor_body_start" crates/app/src/ui/window && gq -q "apply_markdown_wrap(\"*\"" crates/app/src/ui/window'
check "Iteration 73 the caret-anchored suggestion popup is gone and only the pointer menu remains" bash -c '! gq -q "fn request_spell_suggestions" crates/app/src/ui/window && ! gq -q "suggestion_requests" crates/app/src/spellcheck.rs && ! gq -q "SuggestWord" crates/app/src/platform/windows.rs && ! gq -q "INKVAULT_SPELLCHECK_WORD" crates/app/src/platform/macos.rs && gq -q "fn request_context_menu_spelling" crates/app/src/ui/window && gq -q "INKVAULT_SPELLCHECK_PATH" crates/app/src/platform/macos.rs'
check "Iteration 41 architecture decision and handbook amendments are bundled" bash -c 'test -f docs/adr/0032-iteration-41-search-editor-geometry-and-runtime-coherence.md && gq -q "ADR-0032" docs/adr/README.md && gq -q "35.19. Iteration 41" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "35.20. Iteration 41" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 41 plain paste, trim and Flat rename preserve input/view ownership" bash -c 'gq -q "fn normalize_editor_paste_text" crates/app/src/ui/window && gq -A140 "fn paste_editor_clipboard" crates/app/src/ui/window | grep -q "normalize_editor_paste_text" && gq -q "normalize_rename_stem" crates/app/src/ui/window && gq -q "RenameSurface::Flat" crates/app/src/ui/window && gq -q "folder_max_width = (sidebar_width / 3.0)" crates/app/src/ui/window'
check "Iteration 41 watcher hints survive reconcile for loaded-document verification and reindex" bash -c 'gq -q "VaultWatcherReconciled" crates/app/src/app_events.rs && gq -q "revalidate_loaded_documents_from_hints" crates/app/src/ui/window && gq -A80 "fn start_watcher_service" crates/app/src/ui/window | grep -q "hinted_paths" && gq -q "fn reindex_vault_deltas" crates/app/src/ui/window'
check "Iteration 41 popup and Git-history controls keep pointer and list ownership explicit" bash -c 'gq -q "vault-switcher-backdrop" crates/app/src/ui/window && gq -q "fn close_vault_switcher" crates/app/src/ui/window && gq -q "ScrollbarKind::GitHistory" crates/app/src/ui/window && gq -q "live_position_for_historical_offset" crates/app/src/ui/window'
check "Iteration 41/43 Read Aloud minimize and navigation preserve live TTS state and prefetch" bash -c 'test -f crates/app/assets/icons/read-aloud-minimize.svg && gq -q "icons/read-aloud-minimize.svg" crates/app/src/assets.rs && gq -q "READ_ALOUD_MINIMIZE" crates/app/src/ui/icons.rs && gq -q "fn minimize_read_aloud_panel" crates/app/src/ui/window && gq -q "seek_preserving_buffer" crates/app/src/plugins/read_aloud.rs && gq -q "fn move_read_aloud" crates/app/src/ui/window && gq -q "WorkerRequest::SkipTo" crates/app/src/plugins/read_aloud.rs && gq -q "read-aloud-spoken-file" crates/app/src/ui/window'
check "Iteration 42 Read Aloud exposes stable provider instructions without changing the TTS ABI" bash -c 'gq -q "READ_ALOUD_STYLE_NARRATOR" crates/core/src/session.rs && gq -q "read-aloud-style-setting" crates/app/src/ui/window && gq -q "instructions" plugins/read-aloud/src/lib.rs && cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit'
check "Iteration 42 Vox continuity extensions are isolated from public and non-Vox OpenAI-compatible requests" bash -c 'gq -q "accepts_local_request_extensions" plugins/read-aloud/src/lib.rs && gq -q "loopback_continuity_seed" plugins/read-aloud/src/lib.rs && gq -q "public_openai_request_keeps_standard_schema_without_local_extensions" plugins/read-aloud/src/lib.rs && gq -q "non_voxcpm_loopback_request_keeps_generic_openai_compatible_schema" plugins/read-aloud/src/lib.rs'
check "Iteration 42 Read Aloud architecture decision and handbook amendment are bundled" bash -c 'test -f docs/adr/0033-iteration-42-read-aloud-instruction-and-voxcpm-continuity.md && gq -q "ADR-0033" docs/adr/README.md && gq -q "35.21. Iteration 42" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 43 Read Aloud retry is scheduler-owned and cancellable at the HTTP boundary" bash -c 'gq -q "pub struct TtsCancellation" crates/app/src/plugins/tts_host.rs && gq -q "synthesize_cancellable" crates/app/src/plugins/tts_host.rs crates/app/src/plugins/read_aloud.rs && gq -q "x-should-retry" crates/app/src/plugins/tts_host.rs && gq -q "retry-after-ms" crates/app/src/plugins/tts_host.rs && gq -q "PREFETCH_RETRY_ATTEMPTS" crates/app/src/plugins/read_aloud.rs && gq -q "preempt_future_synthesis" crates/app/src/plugins/read_aloud.rs && gq -q "foreground_only" crates/app/src/plugins/read_aloud.rs && gq -q "requests.send(WorkerRequest::SkipTo" crates/app/src/plugins/read_aloud.rs'
check "Iteration 43 Read Aloud keeps a bounded exact-identity session cache and seek map" bash -c 'gq -q "READ_ALOUD_CACHE_MAX_ITEMS: usize = 24" crates/app/src/plugins/read_aloud.rs && gq -q "READ_ALOUD_CACHE_MAX_BYTES: u64 = 64 \* 1024 \* 1024" crates/app/src/plugins/read_aloud.rs && gq -q "struct CachedPreparedAudio" crates/app/src/plugins/read_aloud.rs && gq -q "fn same_render_request" crates/app/src/plugins/read_aloud.rs && gq -q "session_audio_cache_is_exact_identity_and_lru_bounded" crates/app/src/plugins/read_aloud.rs && gq -q "read-aloud-player-bucket" crates/app/src/ui/window && gq -q "seek_preserving_buffer" crates/app/src/plugins/read_aloud.rs'
check "Iteration 43 Error retry targets the current plan and preserves the provider ABI" bash -c 'gq -q "retry_current_preserving_buffer" crates/app/src/plugins/read_aloud.rs crates/app/src/ui/window && gq -q "current_retry_preempts_speculative_network_work_and_requeues_it" crates/app/src/plugins/read_aloud.rs && cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit'
check "Iteration 43 Read Aloud retry diagnostics are consumed and obsolete navigation helpers stay removed" bash -c 'gq -q "pub struct RetryDebug" crates/app/src/plugins/read_aloud.rs && gq -q "retry.next_attempt" crates/app/src/ui/window && gq -q "retry.delay.as_millis" crates/app/src/ui/window && gq -q "retry.foreground_only" crates/app/src/ui/window && ! gq -q "fn move_sentence" crates/app/src/plugins/read_aloud.rs && ! gq -q "fn move_next_preserving_buffer" crates/app/src/plugins/read_aloud.rs && ! gq -q "fn move_paragraph" crates/app/src/plugins/read_aloud.rs && gq -q "fn seek_keeps_generation_and_buffer_entries" crates/app/src/plugins/read_aloud.rs'
check "Iteration 43 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0034-iteration-43-read-aloud-priority-retry-and-session-buffer.md && gq -q "ADR-0034" docs/adr/README.md && gq -q "35.22. Iteration 43" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-43-report.md'
check "Iteration 41 file metadata hover uses bounded custom placement and final report is bundled" bash -c 'gq -q "struct FileTooltipOverlay" crates/app/src/ui/window && gq -q "fn begin_file_tooltip" crates/app/src/ui/window && gq -q "FileTooltipPlacement::Sidebar" crates/app/src/ui/window && gq -q "FileTooltipPlacement::Breadcrumb" crates/app/src/ui/window && test -f docs/iteration_reports/inkvault-iteration-41-report.md'
# Iteration 44: provider-aware admission, slow-local HTTP windows, pause correctness and
# explicit document-edit continuity keep Read Aloud ordered without changing its provider ABI.
check "Iteration 44 Read Aloud serializes local OpenAI admission without changing cache identity" bash -c 'gq -q "pub enum TtsRequestMode" crates/core/src/session.rs && gq -q "fn request_concurrency_limit" crates/app/src/plugins/read_aloud.rs && gq -q "loopback-openai" crates/app/src/plugins/read_aloud.rs && gq -q "auto_serializes_local_openai_but_keeps_remote_lookahead_parallel" crates/app/src/plugins/read_aloud.rs && gq -A28 "fn same_render_request" crates/app/src/plugins/read_aloud.rs | grep -q "left.style != right.style" && ! gq -A28 "fn same_render_request" crates/app/src/plugins/read_aloud.rs | grep -q "request_mode"'
check "Iteration 46 local HTTP keeps a bounded budget under the host policy ceiling" bash -c 'gq -q "LOCAL_TTS_TIMEOUT_MS: u32 = 180_000" plugins/read-aloud/src/lib.rs && gq -q "MAX_TTS_HTTP_TIMEOUT_MS: u32 = 30 \* 60 \* 1_000" crates/plugin-runtime/src/lib.rs && gq -q "MAX_TTS_WEBSOCKET_TIMEOUT_MS: u32 = 180_000" crates/plugin-runtime/src/lib.rs && gq -q "MAX_WEBSOCKET_TIMEOUT_MS: u32 = 180_000" sdk/rust/inkvault-plugin-sdk/src/tts.rs && gq -q "http_allows_legacy_gpu_timeout_without_expanding_websocket_ceiling" sdk/rust/inkvault-plugin-sdk/src/tts.rs'
# Restated by Iterations 45 and 53 (ADR-0048): pausing takes the player away and remembers the chunk
# together with the position the audio had reached, so `resume_request` became `paused_chunk`. The two
# `tts_host` assertions this guard used to make named the control-file pause helpers, which nothing
# called once the pause became a kill on every platform -- the Windows half of that is now only the
# control-file cleanup, which is what the iteration-45 guard below pins.
check "Iteration 44 pause cannot advance a completed chunk until explicit resume" bash -c 'gq -q "deferred_finished: Option<SpeakEvent>" crates/app/src/plugins/read_aloud.rs && gq -A18 "fn poll_playback" crates/app/src/plugins/read_aloud.rs | grep -q "state.paused" && gq -A12 "fn launch_synthesis" crates/app/src/plugins/read_aloud.rs | grep -q "state.paused" && gq -q "paused_worker_does_not_admit_another_synthesis" crates/app/src/plugins/read_aloud.rs && gq -q "finished_race_during_pause_does_not_advance_until_resume" crates/app/src/plugins/read_aloud.rs && gq -q "state.paused_chunk = Some(PausedChunk" crates/app/src/plugins/read_aloud.rs && gq -q "cleanup_prepared_audio_control" crates/app/src/plugins/tts_host.rs && ! gq -q "pause_prepared_audio" crates/app/src/plugins/tts_host.rs'
check "Iteration 44 edited spoken documents require an explicit continuity choice" bash -c 'gq -q "PendingReadAloudDocumentChange" crates/app/src/ui/window && gq -q "render_read_aloud_document_change_prompt" crates/app/src/ui/window && gq -q "Update & Continue" crates/app/src/ui/window && gq -q "Keep Old Text" crates/app/src/ui/window && gq -q "refresh_read_aloud_after_document_change" crates/app/src/ui/window && gq -q "keep_read_aloud_plan_after_document_change" crates/app/src/ui/window'
check "Iteration 44 docs describe the local Vox handoff and preserve the TTS ABI" bash -c 'gq -q "Нативный заметочник на Rust" README.md && gq -q "Request Mode" plugins/read-aloud/README.md && cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit && test -f docs/adr/0035-iteration-44-provider-aware-read-aloud-and-edit-continuity.md && gq -q "ADR-0035" docs/adr/README.md && gq -q "35.23. Iteration 44" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-44-report.md'

# Iteration 45: reviewed OmniVoice ownership, provider-neutral spoken cleanup, explicit busy UI and
# a bounded post-download player process.
check "Iteration 45 keeps OmniVoice on the reviewed server anchor" bash -c 'gq -q "default_model: model.into" plugins/read-aloud/src/lib.rs && gq -q "input.model.eq_ignore_ascii_case(\"voxcpm2\")" plugins/read-aloud/src/lib.rs && gq -q "OmniVoice keeps the reviewed seed" plugins/read-aloud/src/lib.rs && gq -q "provider_instruction" plugins/read-aloud/src/lib.rs'
# Restated by Iteration 47 (ADR-0040): the terminator this guard pinned by name -- `ensure_tts_terminal`
# -- was replaced by `finalize_spoken_unit`, which keeps the invariant the guard exists for (spoken
# units end with a sentence-final mark) and widens it to every unit rather than only the last of a
# paragraph. The provider-neutral cleanup clauses are untouched.
check "Iteration 45 speech cleanup is provider-neutral and terminates spoken units" bash -c 'gq -q "fn finalize_spoken_unit" crates/core/src/speech.rs && gq -q "current.ch == '\'';'\''" crates/core/src/speech.rs && gq -q "speech_projection_terminates_lines_and_replaces_strong_clause_markers" crates/core/src/speech.rs'
check "Iteration 45 loading UI blocks duplicate Start and animates without provider events" bash -c 'gq -q "let preparing = self.read_aloud.status == PlaybackStatus::Preparing" crates/app/src/ui/window && gq -q "window.request_animation_frame()" crates/app/src/ui/window && gq -q "loading_spinner_glyph()" crates/app/src/ui/window && gq -q "PlaybackStatus::Idle | PlaybackStatus::Finished" crates/app/src/ui/window'
# Restated by Iteration 53 (ADR-0048): the pause still takes the player away and still remembers the
# chunk, but what it remembers is now the chunk *and the position the audio had reached*, so the
# field is `paused_chunk` rather than a bare `resume_request`.
check "Iteration 45 bounds external player liveness and a pause takes the player away" bash -c 'gq -q "deadline: Instant" crates/app/src/plugins/read_aloud.rs && gq -q "map_or(300.0" crates/app/src/plugins/read_aloud.rs && gq -q "audio player exceeded the bounded playback deadline" crates/app/src/plugins/read_aloud.rs && gq -q "state.paused_chunk = Some(PausedChunk" crates/app/src/plugins/read_aloud.rs && ! gq -q "pause_started" crates/app/src/plugins/read_aloud.rs && gq -q "Duration::from_secs_f64" crates/app/src/plugins/read_aloud.rs'
check "Iteration 45 architecture handbook and report are bundled" bash -c 'test -f docs/adr/0036-iteration-45-tts-input-liveness-and-reviewed-omnivoice.md && gq -q "ADR-0036" docs/adr/README.md && gq -q "35.24. Iteration 45" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-45-report.md'

# Iteration 46: a stalled UI frame must not be able to wedge the TTS worker, retry backoff must stay
# interruptible, and render-to-file needs a cancel that actually stops the render.
check "Iteration 46 TTS producer channels cannot block on a stalled consumer" bash -c 'gq -q "requests: Sender<WorkerRequest>" crates/app/src/plugins/read_aloud.rs && gq -q "results_tx: Sender<RecordingEvent>" crates/app/src/plugins/read_aloud.rs && gq -q "let (result_tx, result_rx) = mpsc::channel();" crates/app/src/plugins/read_aloud.rs && gq -q "let (results_tx, results) = mpsc::channel();" crates/app/src/plugins/read_aloud.rs && ! gq -q "WORKER_RESULT_CAPACITY" crates/app/src/plugins/read_aloud.rs && ! gq -q "RECORD_RESULT_CAPACITY" crates/app/src/plugins/read_aloud.rs && ! gq -q "WORKER_QUEUE_CAPACITY" crates/app/src/plugins/read_aloud.rs'
check "Iteration 46 TTS retry backoff re-checks cancellation instead of sleeping it whole" bash -c 'gq -q "fn sleep_cancellable" crates/app/src/plugins/tts_host.rs && gq -q "RETRY_BACKOFF_SLICE" crates/app/src/plugins/tts_host.rs && gq -q "sleep_cancellable(delay, cancellation)" crates/app/src/plugins/tts_host.rs && gq -q "retry_backoff_wait_is_interruptible" crates/app/src/plugins/tts_host.rs && ! gq -q "thread::sleep(delay)" crates/app/src/plugins/tts_host.rs'
check "Iteration 46 transport telemetry attributes a slow chunk to queue generation or encode" bash -c 'gq -q "transport-http status=" crates/app/src/plugins/tts_host.rs && gq -q "x-tts-generation-ms" crates/app/src/plugins/tts_host.rs && gq -q "x-tts-queue-wait-ms" crates/app/src/plugins/tts_host.rs && gq -q "fn header_value" crates/app/src/plugins/tts_host.rs'
check "Iteration 46 render-to-file cancel stops the render instead of only hiding it" bash -c 'gq -q "pub fn cancel(&self) -> Option<u64>" crates/app/src/plugins/read_aloud.rs && gq -q "pub fn cancel_at(&mut self, generation: u64)" crates/app/src/plugins/read_aloud.rs && gq -q "fn advance_generation" crates/app/src/plugins/read_aloud.rs && gq -q "cancel_read_aloud_render" crates/app/src/ui/window && gq -q "clear_read_aloud_render_queue" crates/app/src/ui/window && gq -q "read-aloud-render-cancel" crates/app/src/ui/window && gq -q "read-aloud-render-clear" crates/app/src/ui/window'
# Iteration 83 corrected the colour rule: accent means sound is being made, so "active" (which
# blurred playing and paused) no longer drives the transport glyph -- a paused session is grey.
check "Iteration 46 running Start keeps only the accent transport icon" bash -c 'gq -q "PlaybackStatus::Playing | PlaybackStatus::Preparing => ACCENT" crates/app/src/ui/window && gq -q "PlaybackStatus::Paused => TEXT_MUTED" crates/app/src/ui/window && gq -q "icons::icon(transport_icon.0, 16.0, transport_color)" crates/app/src/ui/window && ! gq -A10 "let primary = div()" crates/app/src/ui/window | grep -q "ACCENT.with_alpha"'
check "Iteration 46 architecture handbook and report are bundled" bash -c 'test -f docs/adr/0037-iteration-46-tts-transport-liveness-and-render-control.md && gq -q "ADR-0037" docs/adr/README.md && gq -q "35.25. Iteration 46" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-46-report.md'

# Iteration 47: a quantity computed from two sources flickers, and a quantity nobody owns is never
# recomputed. The editor's scrollbar thumb and minimap marker alternated between a stable estimate
# and a one-frame-stale measurement on nearly every wheel frame; a drag past the viewport edge had
# no scroll owner at all; the Read Aloud highlight gate rejected the plan the user explicitly chose
# to keep; and the sidebar resize border was narrow enough that a press landed on a tree row.
check "Iteration 47 editor scroll chrome resolves one authority per quantity" bash -c 'gq -q "struct EditorScrollbarFrameUnits" crates/app/src/ui/window && gq -q "fn editor_scrollbar_frame_units" crates/app/src/ui/window && gq -q "last_item_fully_visible && rows_are_current" crates/app/src/ui/window && ! gq -q "if !rows_are_current" crates/app/src/ui/window && gq -q "editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture" crates/app/src/ui/window && gq -q "editor_scrollbar_frame_units_withhold_a_stale_document_end_claim" crates/app/src/ui/window && python3 -S - <<"PY47"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

# Both scrollbar surfaces must resolve their units through the one authority. These clauses used to
# be a fixed window after each function name (`gq -A30` / `gq -A60`), which iteration 79 outgrew: the
# flat list got its own metrics arm, and that arm sits between the name and the call. A window
# measures the layout of the file, not the invariant, so each body is sliced instead. A third
# surface cannot be added by lengthening a function past a number that nobody re-reads.
for surface in ("minimap_viewport_rows", "scrollbar_metrics"):
    units = body(surface)
    assert "editor_scrollbar_frame(" in units, (
        f"{surface} no longer resolves its units through the one resolver"
    )
    assert "editor_scrollbar_units(" not in units, (
        f"{surface} reconciles the estimate and the measurement itself"
    )
PY47
'
check "Iteration 47 drag selection owns a bounded self-stopping edge autoscroll" bash -c 'gq -q "struct EditorDragAutoscroll" crates/app/src/ui/window && gq -q "EDITOR_DRAG_AUTOSCROLL_BAND" crates/app/src/ui/window && gq -q "fn editor_drag_autoscroll_step" crates/app/src/ui/window && gq -q "fn update_editor_drag_autoscroll" crates/app/src/ui/window && gq -q "fn tick_editor_drag_autoscroll" crates/app/src/ui/window && gq -q "fn stop_editor_drag_autoscroll" crates/app/src/ui/window && gq -q "fn editor_pointer_row_for_selection" crates/app/src/ui/window && gq -q "editor_drag_autoscroll_generation" crates/app/src/ui/window && gq -q "drag_selection_autoscroll_ramps_from_the_viewport_edges" crates/app/src/ui/window && gq -q "drag_selection_resolves_the_closest_row_outside_the_painted_band" crates/app/src/ui/window'
# Pinning symbol names is not pinning behaviour: `fn read_aloud_highlight_for_revision` is a
# substring of `fn read_aloud_highlight_for_revision_retired`, so a name-only guard stayed green
# while the predicate's accepted-stale clause was deleted. The clause is the invariant, so slice the
# predicate body and assert on the clause itself.
check "Iteration 47 Read Aloud highlights the plan or an explicitly accepted stale revision" bash -c 'python3 -S - <<"PY4"
from pathlib import Path
text = __import__("window_source").text()
def body(name):
    needle = f"fn {name}("
    assert needle in text, f"no definition for {name}"
    start = text.index(needle)
    ends = [text.index(marker, start + 1) for marker in ("\n    fn ", "\nfn ", "\n}\n") if marker in text[start + 1:]]
    return text[start : min(ends)]
predicate = body("read_aloud_highlight_for_revision")
assert "plan_document_id == document_id" in predicate, "highlight predicate no longer scopes the plan to the document"
assert "plan_revision == revision" in predicate, "highlight predicate no longer accepts the plan revision"
assert "accepted_stale == Some((document_id, revision))" in predicate, "highlight predicate no longer accepts an explicitly accepted stale revision"
caller = body("read_aloud_highlights")
assert "read_aloud_highlight_for_revision(" in caller, "read_aloud_highlights no longer delegates to the shared predicate"
assert "read_aloud_accepted_stale_revision" in caller, "read_aloud_highlights no longer passes the recorded acceptance"
assert "read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision" in text, "the predicate lost its regression test"
PY4'
check "Iteration 47 sidebar resize keeps a straddling dead zone outside the tree rows" bash -c 'gq -q "SIDEBAR_RESIZE_GRAB_WIDTH" crates/app/src/ui/window && gq -q "SIDEBAR_RESIZE_GRAB_OUTSIDE" crates/app/src/ui/window && gq -q "SIDEBAR_RESIZE_GRAB_GROUP" crates/app/src/ui/window && gq -q "sidebar-resize-handle" crates/app/src/ui/window && gq -q "sidebar-resize-indicator" crates/app/src/ui/window && gq -q "cx.stop_propagation()" crates/app/src/ui/window && test "$(count_lines "if this.sidebar_resize_active" crates/app/src/ui/window)" -ge 2'
# A hitbox-scoped `cursor()` is resolved from the last painted *hovered* request, and the editor is
# painted after the sidebar, so the band's own request loses on the half of the band that lies
# outside the sidebar. The window-level style is the only request that overrides a hitbox-scoped
# one, so the band must promote itself on hover as well as during the drag.
check "Iteration 47 sidebar resize promotes the resize cursor past the editor text cursor" bash -c 'gq -q "fn sidebar_resize_owns_cursor" crates/app/src/ui/window && gq -A3 "fn sidebar_resize_owns_cursor" crates/app/src/ui/window | grep -q "sidebar_resize_active" && gq -q "sidebar_resize_hovered" crates/app/src/ui/window && gq -q "on_hover(cx.listener(|this, hovered: &bool" crates/app/src/ui/window && gq -q "set_window_cursor_style(CursorStyle::ResizeLeftRight)" crates/app/src/ui/window && test "$(count_lines "sidebar_resize_owns_cursor()" crates/app/src/ui/window)" -ge 2'
# Blocking hover for everything behind the band also blocks the root, whose `on_mouse_move` used to
# drive the resize. The band has to drive it itself; the release needs no counterpart because the
# root's `on_mouse_up_out` is a capture-phase listener gated on the hitbox NOT being hovered.
check "Iteration 47 sidebar resize band is a hover dead zone for what it covers" bash -c 'python3 -S - <<"PY3"
from pathlib import Path
text = __import__("window_source").text()
# Slice the band element itself rather than a fixed number of lines after its id: the band carries
# the reasoning for its own behaviour as a comment, and a line window would silently stop covering
# the very call it is meant to pin the moment that comment grows.
start = text.index("sidebar-resize-handle")
band = text[start : text.index("\n    fn ", start + 1)]
assert "block_mouse_except_scroll()" in band, "resize band no longer blocks hover for what it covers"
assert "occlude()" not in band, "resize band occludes, which also cuts the wheel off from the list behind the seam"
assert "this.update_sidebar_resize(event, cx);" in band, "resize band no longer drives the gesture it blocks"
assert "on_mouse_up_out(" in text, "no capture-phase release path for a release over the band"
PY3'
# A press on a sidebar row used to leave the row highlighted until the next press, because the row
# background fell back to the functional `selected_node`. That selection is a rename/delete target,
# not a visual state: only the active tab's file may carry a fixed background.
check "Iteration 47 sidebar rows highlight only the active tab file" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
text = __import__("window_source").text()
def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]
for label, source, target in (("tree", body("render_tree"), "line"), ("flat", body("render_flat_files"), "row")):
    assert "let selected_node" not in source, f"{label} row render caches selected_node again"
    assert "selected_node ==" not in source, f"{label} row render compares selected_node again"
    assert f"{target} = {target}.bg(BG_SELECTED)" in source, f"{label} row lost its active background"
    assert "bg(BG_HOVER)" in source, f"{label} row lost its hover background"
PY2'
check "Iteration 47 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0039-iteration-47-scroll-geometry-drag-autoscroll-and-resize-dead-zone.md && gq -q "ADR-0039" docs/adr/README.md && gq -q "35.26. Iteration 47" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-47-report.md'

# Iteration 47 (spoken-text preparation): what a provider is asked to say is decided by the host and
# only by the host. Two layers used to decide where a sentence ends -- `inkvault-core::speech` and
# the read-aloud plugin's line-oriented pass, with different ideas of which marks terminate one -- so
# the same note was spoken differently depending on which provider happened to be selected, because
# only the OpenAI-compatible path ran the plugin's pass.
check "Iteration 47 spoken text is finalized by one authority" bash -c 'gq -Fq "fn finalize_spoken_unit(" crates/core/src/speech.rs && gq -Fq "fn is_spoken_sentence_final(" crates/core/src/speech.rs && gq -Fq "fn is_spoken_droppable_tail(" crates/core/src/speech.rs && gq -Fq "fn spoken_significant_end(" crates/core/src/speech.rs && gq -Fq "fn spoken_slice_would_grow(" crates/core/src/speech.rs && gq -A40 "fn push_unit_slices" crates/core/src/speech.rs | grep -q "finalize_spoken_unit" && ! gq -q "ensure_tts_terminal" crates/core/src/speech.rs'
# The old terminator only fired when the last character was alphanumeric, and it stepped over a
# closing quote without stepping over the whitespace in front of it. Every paragraph ending in a
# dash, comma, ellipsis, bullet or `… »` therefore reached the provider with no terminal mark at all,
# which is a paragraph the synthesizer runs straight into the next one.
check "Iteration 47 a paragraph ending in a non-word still gets its sentence-final mark" bash -c 'python3 -S - <<"PY5"
from pathlib import Path
text = Path("crates/core/src/speech.rs").read_text(encoding="utf-8")
start = text.index("fn finalize_spoken_unit(")
body = text[start : text.index("\n}\n", start)]
assert "is_spoken_sentence_final(significant.ch)" in body, "the finalizer no longer accepts an existing sentence-final mark"
assert "is_spoken_droppable_tail(significant.ch)" in body, "the finalizer no longer replaces a trailing clause mark"
assert "text.push(" + chr(39) + "." + chr(39) + ")" in body, "the finalizer no longer appends a sentence-final mark"
assert "spoken_significant_end(chars)" in body, "the finalizer no longer steps over closers and whitespace"
PY5'
# The reading projection hides what the reading view renders. What the reading view shows literally
# -- `##Heading`, `#tag`, `__strong__`, a thematic break, a setext underline -- used to be handed to
# the synthesizer as symbols.
check "Iteration 47 spoken text drops the markdown the reading projection shows literally" bash -c 'gq -q "fn strip_spoken_markdown" crates/core/src/speech.rs && gq -q "fn is_spoken_decoration" crates/core/src/speech.rs && gq -A3 "fn normalize_spoken_chars" crates/core/src/speech.rs | grep -q "strip_spoken_markdown(chars)" && python3 -S - <<"PY6"
from pathlib import Path
text = Path("crates/core/src/speech.rs").read_text(encoding="utf-8")
start = text.index("fn strip_spoken_markdown(")
body = text[start : text.index("\n}\n", start)]
# A run with text on both sides is not a symbol a synthesizer would read out: `snake_case` and
# `2*3` have to survive, and `C#` has to keep its hash.
assert "is_none_or(char::is_whitespace)" in body, "the marker rules no longer test the token boundary"
assert "before_space && after.is_some_and(|ch| !ch.is_whitespace())" in body, "the opening-marker rule is gone"
assert "after_space && before.is_some_and(|ch| !ch.is_whitespace())" in body, "the closing-marker rule is gone"
PY6'
# The paragraph counter used to advance only for blocks that produced characters, so a paragraph
# that speaks nothing (an image-only line) handed the next paragraph the same index as the previous
# one -- and the packer joins equal paragraphs with a single space. The break, and the pause, vanished.
check "Iteration 47 a block with nothing to say still advances the paragraph boundary" bash -c 'python3 -S - <<"PY7"
from pathlib import Path
text = Path("crates/core/src/speech.rs").read_text(encoding="utf-8")
start = text.index("if chars.is_empty() {")
block = text[start : text.index("\n        }", start)]
assert "paragraph += 1;" in block, "a silent block no longer advances the paragraph counter"
PY7'
# The plugin owns how text is sent, not what is said. Its line-oriented pass invented sentence
# boundaries with its own terminal-mark set (`…`, `:`, `;` counted there but not in the host), which
# is exactly the drift the single authority exists to prevent.
check "Iteration 47 the TTS plugin prepares transport only and re-derives no boundaries" bash -c 'gq -q "fn normalize_transport_text" plugins/read-aloud/src/lib.rs && gq -q "let spoken_text = normalize_transport_text(&input.text);" plugins/read-aloud/src/lib.rs && ! gq -q "prepare_openai_tts_text" plugins/read-aloud/src/lib.rs && ! gq -q "has_terminal_tts_punctuation" plugins/read-aloud/src/lib.rs && gq -q "transport_normalisation_never_invents_punctuation" plugins/read-aloud/src/lib.rs'
check "Iteration 47 spoken-text invariants carry regression tests" bash -c 'gq -Fq "fn every_paragraph_ends_with_a_pause_even_when_it_does_not_end_in_a_word(" crates/core/src/speech.rs && gq -Fq "fn every_provider_segment_ends_with_a_pause_so_a_chunk_boundary_never_cuts_a_clause(" crates/core/src/speech.rs && gq -Fq "fn spoken_text_never_carries_markdown_syntax_a_synthesizer_would_pronounce(" crates/core/src/speech.rs && gq -Fq "fn markdown_syntax_inside_a_word_is_left_alone(" crates/core/src/speech.rs && gq -Fq "fn a_block_with_nothing_to_say_still_separates_its_neighbours(" crates/core/src/speech.rs'
check "Iteration 47 TTS text preparation decision, handbook amendment and report are bundled" bash -c 'test -f docs/adr/0040-host-owned-spoken-text-preparation.md && gq -q "ADR-0040" docs/adr/README.md && gq -q "35.27. Iteration 47" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -q "Spoken-text preparation" docs/iteration_reports/inkvault-iteration-47-report.md'

# JXA bridges a missing `NSDictionary` entry as a truthy ObjC `nil` placeholder, so a truthiness
# test on `objectForKey` cannot distinguish "host set this variable" from "key is absent". The
# macOS spell-check bridge selects between the whole-document ranges mode and the on-demand
# suggestions mode through exactly that lookup; testing it by truthiness silently answers every
# document request with a `suggestions` reply and the editor loses all misspelling underlines.
check "macOS system spellcheck selects its bridge mode through a null-safe environment lookup" bash -c 'gq -q "function environmentString" crates/app/src/platform/macos.rs && gq -q "const path = environmentString" crates/app/src/platform/macos.rs && gq -q "missing spell-check input" crates/app/src/platform/macos.rs && ! gq -q "rawWord" crates/app/src/platform/macos.rs'
check "macOS system spellcheck answers a whole-document request with ranges and corrections" bash -c 'gq -q "system_spellcheck_answers_a_whole_document_request_with_ranges" crates/app/src/platform/macos.rs && gq -q "fn reply_keys" crates/app/src/platform/macos.rs'

# A BRE alternation (`\|`) is GNU- and BSD-grep syntax, but a POSIX-only engine -- the BusyBox or
# toybox `grep` that a sandbox may put first on PATH -- reads the backslash-pipe as a literal pipe.
# That difference is not cosmetic. A positive guard written that way merely fails, but a
# `! grep -q "a\|b"` guard *passes* on such a host whatever the source contains, because the pattern
# can never match anything: the negation is vacuous and the guard quietly stops guarding. Four
# guards in this file were failing only on the engine, and two more had gone vacuous exactly that
# way, so alternation is now written as repeated `-e` patterns -- which every engine reads
# identically -- and the rule is enforced here rather than left to review. Only lines that open a
# guard are scanned: the helpers above discuss `\|` in prose and match it as a literal on purpose,
# and `search_q` already normalises the idiom for guards written before this rule existed.
check "audit guards spell alternation with repeated -e rather than a BRE backslash pipe" bash -c 'python3 -S - <<"PY2"
from pathlib import Path
import re
helpers = ("tree_not_grep_q", "tree_grep_q", "grep_q", "gq", "not_grep", "search_q")
offenders = []
for number, line in enumerate(Path("scripts/source-audit.sh").read_text(encoding="utf-8").splitlines(), 1):
    if not line.startswith("check ") or "\\|" not in line:
        continue
    without_helpers = line
    for helper in helpers:
        without_helpers = without_helpers.replace(helper, "")
    if re.search(r"(?<![-\w])grep\b", without_helpers):
        offenders.append(number)
assert not offenders, f"raw grep with a BRE backslash pipe on line(s) {offenders}"
PY2'

# Packaging used to produce every deliverable twice: cargo-packager wrote the bundle, image and
# archive into `target/packages`, and the script then copied the image and the archive under
# hand-off names into `target/dist/macos-<arch>/`. Two copies of the same artifact means two
# checksum sidecars, two file names in the release upload, and no guarantee that the copy a
# recipient opens is the one that was signed and verified. The artifacts are now written once,
# under their final names, directly into `dist/` at the repository root, and `dist/` is itself the
# folder that gets handed over. This guard pins that shape: the assertions below are the ones that
# would have caught the duplication, and the negative ones stop a future revision from
# reintroducing a staging copy.
check "packaging writes one set of deliverables into the repository dist directory" bash -c 'python3 -S - <<"PY2"
import json
from pathlib import Path

config = json.loads(Path("packager.json").read_text())
out_dir = config["outDir"]
assert out_dir == "dist", f"packaging output must be the repository dist/, found {out_dir!r}"

packaging = Path("scripts/package_macos.sh").read_text()
# Comments are excluded: the prose in the script names the retired location on purpose to explain
# why it is retired, and only what the script executes decides where an artifact ends up.
code = "\n".join(line for line in packaging.splitlines() if not line.lstrip().startswith("#"))

# The disk image is written under the name a recipient uses. Renaming it on the way out is what
# forced the copy, so the final name is the name it is created with.
assert "dmg_path=\"$out_dir/${product_name}-${version}-macos-${arch}.dmg\"" in code, \
    "the disk image must be written under its final hand-off name"

# Neither artifact is copied a second time. This is the assertion that would have caught the
# duplication directly: a copy needs a source and a destination, and the old staging step copied
# exactly these two paths.
assert "cp -p \"$dmg_path\"" not in code, "the disk image must not be copied a second time"
assert "cp -p \"$zip_path\"" not in code, "the portable archive must not be copied a second time"

# The two retired locations are named once, in the cleanup list, and every use of the loop variable
# is an existence test or a removal -- never a destination. So a tree left behind by an older
# revision cannot survive next to dist/ looking like a second set of deliverables, and the cleanup
# cannot itself become the thing that writes into the retired tree.
legacy_lines = [line for line in code.splitlines() if "target/packages" in line or "target/dist" in line]
assert len(legacy_lines) == 1, f"the retired locations may only be named in the cleanup list: {legacy_lines}"
assert legacy_lines[0].strip().startswith("for legacy_out in "), legacy_lines[0]
assert "rm -rf \"$legacy_out\"" in code, "a leftover pre-dist tree must be removed"
for line in (line for line in code.splitlines() if "legacy_out" in line):
    for verb in ("cp ", "ditto ", "hdiutil ", "mkdir ", ">\"$legacy_out"):
        assert verb not in line, f"legacy_out must only be removed, never written to: {line}"

# INSTALL.txt lives next to the artifacts and names the files that are actually shipped. The
# portable archive keeps its unversioned release name because scripts/install-portable.sh fetches
# InkVault-<os>-<arch>.<ext> from a GitHub release by exactly that name.
assert "cat >\"$out_dir/INSTALL.txt\"" in code, "INSTALL.txt belongs beside the artifacts"
assert "shasum -a 256 -c $product_name-macos-$arch.zip.sha256" in packaging, \
    "INSTALL.txt must name the portable archive that is actually shipped"
assert "shasum -a 256 -c $product_name-$version-macos-$arch.dmg.sha256" in packaging

# The portable helper defaults to the same directory, so a Linux or Windows run cannot recreate the
# retired tree either.
portable = Path("scripts/package_portable.py").read_text()
assert "default=ROOT / \"dist\"" in portable, "package_portable.py must default to dist"

assert "/dist/" in [line.strip() for line in Path(".gitignore").read_text().splitlines()], \
    ".gitignore must ignore the generated /dist/ tree"

for name in ("manual-packages.yml", "release-macos.yml"):
    text = (Path(".github/workflows") / name).read_text()
    assert "target/packages" not in text, (name, "target/packages")
    assert "target/dist" not in text, (name, "target/dist")
    assert "dist/InkVault-" in text, (name, "must upload from dist/")
PY2'

# Iteration 48: in-note Find & Replace with platform-input routing, a virtualized sidebar result
# list with an incremental load window, editor-scoped zoom shortcuts, an external reload that
# advances the document revision, the published Markdown whitespace rule set, and a height-bounded
# plugin command chooser that names its target.
check "Iteration 48 in-note find owns a replace field and both fields take platform input" bash -c 'gq -q "pub enum FindField" crates/app/src/models/find_state.rs && gq -q "pub fn insert_into_focused" crates/app/src/models/find_state.rs && gq -q "pub fn replace_in_focused" crates/app/src/models/find_state.rs && gq -q "fn render_find_field" crates/app/src/ui/window && gq -q "fn focus_find_field" crates/app/src/ui/window && gq -q "fn open_find_replace" crates/app/src/ui/window && gq -q "fn toggle_find_replace_row" crates/app/src/ui/window && gq -q "fn on_toggle_find_replace" crates/app/src/ui/window && gq -q "fn replace_active_find_match" crates/app/src/ui/window && gq -q "fn replace_all_find_matches" crates/app/src/ui/window && gq -q "ToggleFindReplace" crates/app/src/keymap.rs && gq -Fq "fn insertion_and_deletion_follow_the_focused_field(" crates/app/src/models/find_state.rs'
check "Iteration 48 find paste is routed to the focused field instead of the editor" bash -c 'gq -q "fn find_accepts_platform_input" crates/app/src/ui/window && gq -q "fn paste_find_clipboard" crates/app/src/ui/window && python3 -S - <<"PY48A"
from pathlib import Path
source = __import__("window_source").text()
for name in ("fn on_paste(", "fn on_paste_plain_text("):
    start = source.index(name)
    # Slice to the end of the function, not to a byte budget: the handler grew a modal-dialog branch
    # in iteration 100, and a fixed 1200-character window silently stopped covering the find field.
    body = source[start:source.index("\n    fn ", start + 10)]
    assert "find_accepts_platform_input()" in body, (name, "must ask the find surface first")
    assert "paste_find_clipboard" in body, (name, "must hand the paste to the focused find field")
PY48A'
check "Iteration 48 sidebar search results are virtualized over a prepared row snapshot" bash -c 'gq -q "pub struct SearchResultRow" crates/app/src/models/search_state.rs && gq -q "pub enum SearchResultRowKind" crates/app/src/models/search_state.rs && gq -q "pub struct PreparedSearchRows" crates/app/src/models/search_state.rs && gq -q "fn prepare_search_result_rows" crates/app/src/ui/window && gq -q "fn sync_search_results_list" crates/app/src/ui/window && gq -Fq "let results = list(" crates/app/src/ui/window && gq -Fq "self.search_results_list.clone()," crates/app/src/ui/window && python3 -S - <<"PY48B"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_global_search(")
end = source.index("fn render_document_breadcrumbs(")
body = source[start:end]
assert "overflow_y_scroll" not in body, "the result list must not append every row to a scrolling div"
assert "for (index, item) in self.search.global_paths.iter().enumerate()" not in body
assert "snippet_highlights(" not in body, "highlights belong to the prepared page, not the frame"
assert "rows.get(index)" in body, "a row must degrade instead of panicking on a stale index"
PY48B'
check "Iteration 48 the sidebar search load window grows one page at a time" bash -c 'gq -q "pub const SEARCH_RESULTS_PAGE" crates/app/src/models/search_state.rs && gq -q "pub fn reveal_next_result_page" crates/app/src/models/search_state.rs && gq -q "pub fn ensure_global_search_row_loaded" crates/app/src/models/search_state.rs && gq -q "pub fn global_search_total_rows" crates/app/src/models/search_state.rs && gq -q "pub fn rows_key" crates/app/src/models/search_state.rs && gq -q "fn reveal_search_results_page_when_visible" crates/app/src/ui/window && gq -q "fn move_global_search_selection" crates/app/src/ui/window && gq -Fq "fn the_load_window_grows_one_page_at_a_time_and_stops_at_the_last_hit(" crates/app/src/models/search_state.rs && gq -Fq "fn selection_far_past_the_loaded_page_extends_the_window_to_cover_it(" crates/app/src/models/search_state.rs && gq -Fq "fn navigation_rows_are_never_part_of_the_content_load_window(" crates/app/src/models/search_state.rs'
check "Iteration 48 the zoom shortcuts resize the editor text rather than the interface" bash -c 'gq -q "const EDITOR_FONT_SIZE_STEP" crates/app/src/ui/window && gq -q "fn zoom_shortcut_targets_editor" crates/app/src/ui/window && gq -q "fn step_editor_font_size" crates/app/src/ui/window && gq -Fq "self.step_editor_font_size(EDITOR_FONT_SIZE_STEP, cx);" crates/app/src/ui/window && gq -Fq "self.step_editor_font_size(-EDITOR_FONT_SIZE_STEP, cx);" crates/app/src/ui/window && python3 -S - <<"PY48C"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn on_zoom_in(")
end = source.index("fn zoom_shortcut_targets_editor(")
body = source[start:end]
assert body.count("zoom_shortcut_targets_editor()") >= 2, "both zoom handlers must consult the target"
assert "set_ui_zoom" not in body, "the zoom shortcuts must not fall back to application zoom"
assert "set_rem_size" not in body, "the zoom shortcuts must not rescale the window rem size"
PY48C'
check "Iteration 48 an external reload advances the revision instead of reusing it" bash -c 'gq -q "pub fn reload_source" crates/core/src/document/editor_adapter.rs && gq -Fq "self.editor.reload_source(&decoded.text);" crates/core/src/document/model.rs && gq -Fq "fn reload_source_advances_the_revision_and_drops_history(" crates/core/src/document/editor_adapter.rs && gq -Fq "fn consecutive_reloads_keep_the_revision_monotonic(" crates/core/src/document/editor_adapter.rs'
check "Iteration 48 the open document is revalidated on activation and a missing editor row degrades" bash -c 'gq -q "fn revalidate_active_document_on_activation" crates/app/src/ui/window && gq -Fq "cx.observe_window_activation(window" crates/app/src/ui/window && gq -Fq "let Some(block) = map_for_list.blocks.get(index) else {" crates/app/src/ui/window'
check "Iteration 48 markdown cleanup implements the published whitespace rule set" bash -c 'gq -q "fn collect_trailing_whitespace_edits" crates/markdown-cleanup/src/lib.rs && gq -q "fn collect_blank_line_run_edits" crates/markdown-cleanup/src/lib.rs && gq -q "fn collect_empty_list_item_edits" crates/markdown-cleanup/src/lib.rs && gq -q "fn common_line_indentation" crates/markdown-cleanup/src/lib.rs && gq -q "fn last_content_line_end" crates/markdown-cleanup/src/lib.rs && gq -q "fn list_marker_padding_edit" crates/markdown-cleanup/src/lib.rs && gq -q "fn block_indentation" crates/markdown-cleanup/src/lib.rs && gq -q "fn bare_list_marker_len" crates/markdown-cleanup/src/lib.rs'
check "Iteration 48 markdown cleanup keeps indentation structural and one owner per trailing run" bash -c 'python3 -S - <<"PY48D"
from pathlib import Path
source = Path("crates/markdown-cleanup/src/lib.rs").read_text(encoding="utf-8")
assert "fn list_item_line_spans" in source, "the indentation rule must know which lines are lists"
assert source.count("list_spans.intersects(line.start, line.next)") == 1, "exactly one list check in the indentation rule"
assert source.count("hard_breaks.intersects(run.start, run.end)") == 1, "exactly one hard-break owner"
start = source.index("fn collect_trailing_whitespace_edits(")
end = source.index("fn collect_blank_line_run_edits(")
body = source[start:end]
# The needle is the four characters `"\\"` -- the Rust source of a hard break. It is built from
# chr() rather than written literally because this assertion lives inside a single-quoted `bash -c`
# argument, and a Python single-quoted string here would terminate that argument: the guard was a
# shell-quoting defect (`assert r\ in body`) that could never pass, so it reported nothing at all.
quote = chr(34)
backslash = chr(92)
assert (quote + backslash * 2 + quote) in body, "a real hard break is rewritten to the backslash form, never deleted"
assert "dropped.binary_search" in source, "the dropped-line set is searched, not scanned per line"
PY48D'
check "Iteration 48 markdown cleanup rules carry regression tests" bash -c 'gq -Fq "fn trailing_whitespace_goes_but_an_explicit_hard_break_survives(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn runs_of_blank_lines_collapse_to_one(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn a_line_holding_only_a_marker_is_dropped_unless_it_owns_nested_content(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn list_marker_padding_is_tightened_to_one_space(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn tightening_marker_padding_never_reparents_a_neighbouring_line(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn a_document_ends_with_exactly_one_newline(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn stripping_indentation_never_flattens_a_nested_list(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn a_setext_heading_underline_is_not_an_empty_list_item(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn the_links_appendix_owns_the_trailing_newline(" crates/markdown-cleanup/src/lib.rs && gq -Fq "fn an_already_clean_document_is_left_byte_identical(" crates/markdown-cleanup/src/lib.rs'
check "Iteration 48 the plugin command chooser names its target and is height bounded" bash -c 'gq -Fq "target_file_name: Option<String>," crates/app/src/ui/window && gq -q "fn active_document_file_name" crates/app/src/ui/window && gq -Fq "target_file_name: self.active_document_file_name()," crates/app/src/ui/window && gq -Fq ".max_h(relative(1.0))" crates/app/src/ui/window && gq -Fq ".max_h(ui_px(&self.app.settings, 400.0))" crates/app/src/ui/window && ! gq -q "when(command_count > 4" crates/app/src/ui/window'
check "Iteration 48 plugin readme documents the rule set it applies" bash -c 'gq -q "MD009" plugins/markdown-cleanup/README.md && gq -q "MD012" plugins/markdown-cleanup/README.md && gq -q "MD030" plugins/markdown-cleanup/README.md && gq -q "MD047" plugins/markdown-cleanup/README.md && gq -q "MD064" plugins/markdown-cleanup/README.md'
check "Iteration 48 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0041-iteration-48-find-replace-virtualized-search-and-markdown-rule-set.md && gq -q "ADR-0041" docs/adr/README.md && gq -q "35.28. Iteration 48" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-48-report.md'

# Iteration 49: viewport ownership in the find bar, a git-shaped cleanup diff, the separator
# command, underlined and launchable links, search progress plus a note preview, a neutral resize
# handle, editor-only zoom, animated editor scrolling, the new-note caret, the post-commit list
# crash, and search-field selection. These are source-level structural guards; the Cargo tests
# named in each guard remain authoritative.
# Rewritten in Iteration 54 by ADR-0050: the single flag this guard pinned was split in two. The
# Iteration 49 half is kept -- a result that arrives because the *document* changed moves nothing --
# and the amended half is added: a *query* edit anchors the active match without revealing it.
check "Iteration 54 a query edit anchors without revealing and only an explicit request scrolls" bash -c 'gq -q "pub anchor_on_result: bool" crates/app/src/models/find_state.rs && gq -q "pub reveal_on_result: bool" crates/app/src/models/find_state.rs && gq -q "anchor_on_result: false," crates/app/src/models/find_state.rs && gq -q "reveal_on_result: false," crates/app/src/models/find_state.rs && ! gq -q "navigate_on_result" crates/app/src/models/find_state.rs && ! gq -q "navigate_on_result" crates/app/src/ui/window && python3 -S - <<"PY54A"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
apply = body("apply_find_result")
assert "let anchor = std::mem::take(&mut self.find.anchor_on_result);" in apply, apply
assert "let reveal = std::mem::take(&mut self.find.reveal_on_result);" in apply, apply
assert apply.count("self.scroll_to_active_find_match();") == 1, "exactly one scroll site"
reveal_at = apply.index("if reveal {")
scroll_at = apply.index("self.scroll_to_active_find_match();")
assert reveal_at < scroll_at, "only the reveal branch scrolls"
assert "scroll_to" not in apply[:reveal_at], "anchoring must not move the viewport"
anchor_at = apply.index("} else if anchor {")
assert "scroll_to" not in apply[anchor_at:reveal_at], "a query edit anchors without revealing"
mutated = body("find_query_mutated")
assert "self.find.anchor_on_result = true;" in mutated, mutated
assert "self.find.reveal_on_result" not in mutated, "typing a query must not request a reveal"
PY54A'
check "Iteration 49 the cleanup preview pairs each change on one aligned row" bash -c 'gq -q "pub struct TransformPreviewRow" crates/app/src/plugins/transform.rs && gq -q "pub before: Option<TransformPreviewLine>," crates/app/src/plugins/transform.rs && gq -q "pub after: Option<TransformPreviewLine>," crates/app/src/plugins/transform.rs && gq -q "pub rows: Arc<\[TransformPreviewRow\]>" crates/app/src/plugins/transform.rs && gq -q "fn align_preview_rows" crates/app/src/plugins/transform.rs && gq -q "const PREVIEW_ALIGNMENT_CELL_LIMIT: usize = 250_000;" crates/app/src/plugins/transform.rs && ! gq -q "before_lines.get(index)" crates/app/src/ui/window && ! gq -q "after_lines.get(index)" crates/app/src/ui/window && gq -Fq "fn preview_diff_gives_a_deleted_line_its_own_row_instead_of_shifting_the_columns(" crates/app/src/plugins/transform.rs && gq -Fq "fn preview_diff_gives_an_inserted_block_rows_without_a_before_half(" crates/app/src/plugins/transform.rs && gq -Fq "fn preview_diff_alignment_is_bounded_on_a_document_wide_hunk(" crates/app/src/plugins/transform.rs'
check "Iteration 49 the plugin command chooser keeps its last card fully visible" bash -c 'python3 -S - <<"PY49C"
from pathlib import Path
source = __import__("window_source").text()
start = source.index(".id(\"plugin-command-picker-scroll\")")
# The viewport chain, not a character window: see the note on the Iteration 22 guard above.
body = source[start:source.index(".id(element_id)", start)]
assert ".flex_initial()" in body, "the viewport must be allowed to shrink below its content"
assert ".min_h(ui_px(&self.app.settings, 0.0))" in body, "a flex item refuses to shrink without an explicit min height"
assert ".max_h(ui_px(&self.app.settings, 400.0))" in body, "the bound keeps a long command list inside the dialog"
assert ".overflow_y_scroll()" in body, "a bound is only useful if the viewport scrolls"
PY49C'
check "Iteration 49 the separator command is bound and inserts a lone rule" bash -c 'gq -q "InsertSeparator," crates/app/src/commands.rs && gq -q "KeyBinding::new(\"cmd-alt-h\", InsertSeparator" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"ctrl-alt-h\", InsertSeparator" crates/app/src/keymap.rs && gq -q "fn on_insert_separator" crates/app/src/ui/window && gq -q "fn apply_markdown_separator" crates/app/src/ui/window && gq -q "on_action(cx.listener(Self::on_insert_separator))" crates/app/src/ui/window && gq -q "MenuItem::action(tr(\"Insert Separator\"), InsertSeparator)" crates/app/src/platform/app_menu.rs && gq -q "pub fn insert_markdown_separator" crates/core/src/document/editor_adapter.rs && gq -q "fn is_thematic_break_line" crates/core/src/document/editor_adapter.rs && gq -Fq "fn separator_lands_between_blank_lines_on_a_content_line(" crates/core/src/document/editor_adapter.rs && gq -Fq "fn separator_adds_no_blank_line_when_the_neighbourhood_already_has_one(" crates/core/src/document/editor_adapter.rs && gq -Fq "fn separator_is_inert_on_a_line_that_already_holds_a_break(" crates/core/src/document/editor_adapter.rs'
check "Iteration 49 links are underlined and web destinations open in the system browser" bash -c 'gq -q "pub fn external_link_at" crates/core/src/links.rs && gq -q "fn is_external_target" crates/core/src/links.rs && gq -q "TextStyleId::Link" crates/app/src/ui/editor_block.rs && gq -q "wavy: false" crates/app/src/ui/editor_block.rs && gq -q "enum LinkDestination" crates/app/src/ui/window && gq -q "LinkDestination::External" crates/app/src/ui/window && gq -q "cx.open_url(&url)" crates/app/src/ui/window && ! gq -q "open_internal_link_at" crates/app/src/ui/window && gq -Fq "fn external_link_at_is_the_complement_of_the_vault_link_lookup(" crates/core/tests/link_resolution.rs && gq -Fq "fn external_link_at_refuses_schemes_that_are_not_web_destinations(" crates/core/tests/link_resolution.rs'
check "Iteration 49 the sidebar search shows progress while a query is in flight" bash -c 'gq -q "pub search_in_flight: bool" crates/app/src/models/search_state.rs && gq -q "search_in_flight: false," crates/app/src/models/search_state.rs && gq -q "fn loading_spinner_glyph" crates/app/src/ui/window && gq -q "const SPINNER_GLYPH_STEP: Duration" crates/app/src/ui/window && gq -q "self.search.search_in_flight = true;" crates/app/src/ui/window && gq -q "self.search.search_in_flight = false;" crates/app/src/ui/window && gq -q "child(loading_spinner_glyph())" crates/app/src/ui/window && gq -A400 "fn render_global_search" crates/app/src/ui/window | grep -q "child(loading_spinner_glyph())" && gq -A4 "if self.search_is_busy()" crates/app/src/ui/window | grep -q "changed = true;"'
check "Iteration 49 a search row keeps its match on screen and its hover card carries the note" bash -c 'gq -q "fn excerpt_around_ranges_to_width" crates/app/src/ui/window && gq -q "fn match_centred_char_window" crates/app/src/ui/window && gq -q "pub fn search_preview_excerpt" crates/app/src/ui/search_panel.rs && gq -q "pub const SEARCH_PREVIEW_CONTEXT_CHARS: usize = 200;" crates/app/src/ui/search_panel.rs && gq -q "pub const SEARCH_PREVIEW_CONTEXT_LINES: usize = 5;" crates/app/src/ui/search_panel.rs && gq -q "fn begin_search_result_tooltip" crates/app/src/ui/window && gq -q "fn attach_file_tooltip_preview" crates/app/src/ui/window && gq -q "file_tooltip_pending_preview" crates/app/src/ui/window && gq -q "const TOOLTIP_PREVIEW_LINE_CHARS: usize" crates/app/src/ui/window && gq -q "fn search_result_tooltip_key" crates/app/src/ui/window && gq -Fq "fn match_centred_window_never_clips_the_front_of_a_long_match(" crates/app/src/ui/window && gq -Fq "fn preview_caps_context_by_characters_as_well_as_lines(" crates/app/src/ui/search_panel.rs && gq -Fq "fn preview_centres_on_the_hint_and_reports_the_match_inside_it(" crates/app/src/ui/search_panel.rs'
check "Iteration 49 both search fields use a UTF-16 selection model with word and line clicks" bash -c 'gq -q "pub query_anchor: usize" crates/app/src/models/find_state.rs && gq -q "pub replace_anchor: usize" crates/app/src/models/find_state.rs && gq -q "pub fn focused_selection" crates/app/src/models/find_state.rs && gq -q "pub fn focused_selection_text" crates/app/src/models/find_state.rs && gq -q "pub fn set_focused_selection" crates/app/src/models/find_state.rs && gq -q "pub fn select_all_focused" crates/app/src/models/find_state.rs && gq -q "fn search_input_word_utf16" crates/app/src/ui/window && gq -q "fn word_range_utf16" crates/app/src/ui/window && gq -Fq "fn select_all_copies_and_replaces_the_whole_field(" crates/app/src/models/find_state.rs && gq -Fq "fn the_two_fields_keep_independent_selections(" crates/app/src/models/find_state.rs && gq -Fq "fn word_range_utf16_counts_astral_characters_as_surrogate_pairs(" crates/app/src/ui/window && python3 -S - <<"PY49D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
sidebar = body("begin_search_input_pointer")
assert "event.click_count >= 3" in sidebar, "the third click selects the whole query"
assert "event.click_count == 2" in sidebar, "the second click selects the word under the pointer"
assert "search_input_word_utf16" in sidebar, "the word comes from the shared segmenter"
find = body("begin_find_field_pointer")
assert "self.find.select_all_focused();" in find, "the find field answers the third click too"
assert "rename_word_range(self.find_field_text(field), offset)" in find, "and shares the same segmenter"
PY49D'
check "Iteration 49 the sidebar resize handle hovers in a neutral chrome colour" bash -c 'gq -A12 "id(\"sidebar-resize-indicator\")" crates/app/src/ui/window | grep -q "bg(SCROLLBAR_THUMB)" && ! gq -A12 "id(\"sidebar-resize-indicator\")" crates/app/src/ui/window | grep -q "bg(ACCENT)" && gq -q "SIDEBAR_RESIZE_GRAB_GROUP" crates/app/src/ui/window && gq -q "CursorStyle::ResizeLeftRight" crates/app/src/ui/window'
check "Iteration 49 the zoom chords can never rescale the interface" bash -c '! gq -q "set_ui_zoom" crates/app/src/ui/window && python3 -S - <<"PY49E"
from pathlib import Path
source = __import__("window_source").text()
assert "set_ui_zoom" not in source, "the application-zoom fallback must be gone, not merely unused"
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
for name in ("on_zoom_in", "on_zoom_out", "on_zoom_reset"):
    handler = body(name)
    assert "zoom_shortcut_targets_editor()" in handler, name + " must consult the target"
    assert ("step_editor_font_size" in handler) or ("set_editor_font_size" in handler), name + " must resize the note text"
    assert "rem_size" not in handler, name + " must not touch the window scale"
target = body("zoom_shortcut_targets_editor")
assert "editor_focus_mode" not in target, "focus mode must not change what the chord means"
PY49E'
check "Iteration 49 every editor scroll is animated from the frame pump" bash -c 'gq -q "fn editor_scroll_tween_line" crates/app/src/ui/window && gq -q "const EDITOR_SCROLL_TWEEN_FRAMES" crates/app/src/ui/window && gq -q "fn request_animated_editor_scroll" crates/app/src/ui/window && gq -q "fn start_pending_editor_scroll_tween" crates/app/src/ui/window && gq -q "fn cancel_editor_scroll_tween" crates/app/src/ui/window && gq -q "editor_scroll_tween_request" crates/app/src/ui/window && python3 -S - <<"PY49F"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
prepare = body("prepare_editor_surface")
assert prepare.count("request_animated_editor_scroll") >= 3, "every pending-scroll kind must animate"
assert "start_pending_editor_scroll_tween" not in prepare, "a tween must not be started inside a render"
assert "start_pending_editor_scroll_tween(cx)" in body("tick"), "the frame pump is what starts the queued tween"
PY49F'
check "Iteration 49 a new note opens with the caret in the body rather than the title" bash -c 'gq -q "fn focus_editor_body_start" crates/app/src/ui/window && gq -A80 "AppEvent::ItemCreated" crates/app/src/ui/window | grep -q "focus_editor_body_start()" && gq -A80 "AppEvent::ItemCreated" crates/app/src/ui/window | grep -q "created_note_is_on_screen" && ! gq -q "focus_active_editor_start_after_rename" crates/app/src/ui/window'
check "Iteration 49 a git worker result can never index a list past its snapshot" bash -c '! gq -q "rows\[index\]" crates/app/src/ui/window && ! gq -q "entries\[index\]" crates/app/src/ui/window && python3 -S - <<"PY49G"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
assert "rows_for_list.get(index)" in body("render_git_changes_sidebar"), "the change list must degrade on a stale index"
# Iteration 91 put the filter projection in front of the entries, so the history row now degrades
# twice: through the visible-index list and then through the snapshot it indexes into. The rule this
# guard states -- no row indexes a list past its snapshot -- is what both `.get` calls keep.
assert "indices" in body("render_git_history_popup") and "entries.get(*entry_ix)" in body("render_git_history_popup"), (
    "the history list must degrade too"
)
PY49G'
check "Iteration 49 the standard editing chords follow the focused search field" bash -c 'gq -q "fn on_select_all" crates/app/src/ui/window && gq -q "fn select_all_search_input" crates/app/src/ui/window && gq -q "fn select_all_find" crates/app/src/ui/window && gq -q "fn copy_find_selection" crates/app/src/ui/window && gq -q "fn cut_find_selection" crates/app/src/ui/window && gq -q "fn paste_find_clipboard" crates/app/src/ui/window && gq -q "fn search_captures_keyboard" crates/app/src/ui/window && python3 -S - <<"PY49H"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
select_all = body("on_select_all")
editor_at = select_all.index("select_all_editor()")
assert select_all.index("select_all_search_input()") < editor_at, "a focused sidebar search field takes Cmd+A before the editor"
assert select_all.index("select_all_find()") < editor_at, "a focused find field takes Cmd+A before the editor"
PY49H'
check "Iteration 49 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0042-iteration-49-find-viewport-ownership-git-shaped-cleanup-diff-and-search-preview.md && gq -q "ADR-0042" docs/adr/README.md && gq -q "35.29. Iteration 49" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-49-report.md'

# Iteration 50: a host-owned OS media session that mirrors Read Aloud, tab locking with a
# right-click menu, and spelling corrections above Cut/Copy/Paste. These are source-level
# structural guards; the Cargo tests named in each guard remain authoritative.
check "Iteration 50 the media-session platform handler only enqueues an event" bash -c 'python3 -S - <<"PY50A"
from pathlib import Path
source = Path("crates/app/src/platform/media_session.rs").read_text(encoding="utf-8")
# The whole module is GPUI-free. The handler runs on a thread this crate does not own, so any
# reach into the UI from here would be a re-entrant mutation, not merely a layering slip.
assert "use gpui" not in source, "the media session must not import GPUI"
assert "gpui::" not in source, "the media session must not name GPUI types"
start = source.index("RcBlock::new(")
handler = source[start:source.index("MPRemoteCommandHandlerStatus::Success", start)]
assert "try_send" in handler, "the handler must hand the event to a channel"
for forbidden in ("cx.", "workspace.", "self.", "Context<", "Window"):
    assert forbidden not in handler, f"the handler must not touch UI state: {forbidden}"
assert "events.try_send(event)" in handler, "the enqueue must be the whole handler body"
PY50A'
check "Iteration 50 the media-session capability constant is honest about the platform" bash -c 'tree_grep_q -u "pub enum MediaSessionEvent" crates/app/src/platform/media_session.rs && tree_grep_q -u "Toggle," crates/app/src/platform/media_session.rs && tree_grep_q -u "pub fn bounded_label" crates/app/src/platform/media_session.rs && tree_grep_q -u "pub const METADATA_LABEL_CHARS" crates/app/src/platform/media_session.rs && gq -q "objc2-media-player" crates/app/Cargo.toml && gq -q "pub mod media_session;" crates/app/src/platform/mod.rs && ! gq -q "^souvlaki" crates/app/Cargo.toml && python3 -S - <<"PY50G"
from pathlib import Path
source = Path("crates/app/src/platform/media_session.rs").read_text(encoding="utf-8")
# The constant is the only thing the rest of the app may consult about whether a real platform
# session exists, so it has to be derived from the target rather than asserted.
assert "pub const MEDIA_SESSION_IS_WIRED: bool = cfg!(target_os = \"macos\")" in source, (
    "the capability constant must be derived from the platform, not hardcoded"
)
manifest = Path("crates/app/Cargo.toml").read_text(encoding="utf-8")
start = manifest.index("objc2-media-player")
entry = manifest[start:start + 400]
assert "default-features = false" in entry, "the artwork and bitflags paths stay out of the build"
for feature in ("MPRemoteCommandCenter", "MPRemoteCommandEvent", "MPNowPlayingInfoCenter", "block2"):
    assert feature in entry, f"the manifest must enable {feature}"
PY50G'
check "Iteration 50 the media session mirrors Read Aloud instead of owning a second copy" bash -c 'python3 -S - <<"PY50B"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    # Trim trailing documentation so the next method comment cannot satisfy an assertion here.
    return chunk[: chunk.rindex("}") + 1]
tick = body("tick")
assert "drain_media_session_events" in tick, "the pump must drain the session channel"
assert "sync_media_session()" in tick, "the pump must mirror the state back out"
assert tick.index("drain_media_session_events") < tick.index("sync_media_session()"), (
    "apply the inbound gesture before mirroring the resulting state"
)
drain = body("drain_media_session_events")
for entry in ("toggle_read_aloud", "move_read_aloud", "stop_read_aloud"):
    assert entry in drain, f"a transport event must reuse {entry}"
assert "MediaSessionEvent::Next" in drain and "MediaSessionEvent::Previous" in drain
sync = body("sync_media_session")
assert "MEDIA_SESSION_IS_WIRED" in sync, "an unwired platform must not publish anything"
assert "set_metadata" in sync and "set_playback" in sync, "both halves of the tile are derived"
PY50B'
check "Iteration 50 a tab lock constrains closing and content but never focus" bash -c 'python3 -S - <<"PY50C"
from pathlib import Path
source = Path("crates/app/src/models/vault_model.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    # Trim trailing documentation so the next method comment cannot satisfy an assertion here.
    return chunk[: chunk.rindex("}") + 1]
# What the lock stops: a locked tab refuses to close and refuses to change the file it shows.
assert "locked" in body("close_tab"), "closing a locked tab must be refused"
assert "return false" in body("close_tab")
for guarded in ("navigate_active", "go_back", "go_forward"):
    assert "active_tab_is_locked" in body(guarded), f"{guarded} must respect the lock"
# What the lock must NOT stop: reaching the tab, and moving it. A lock that hid its own tab from
# the keyboard would be a reachability bug wearing a safety badge.
assert "locked" not in body("activate_tab"), "focusing a locked tab stays allowed"
assert "locked" not in body("move_tab"), "a locked tab may still be reordered"
assert "locked" not in body("activate_next_tab"), "cycling must not skip a locked tab"
assert "pub fn tab_is_locked" in source and "pub fn set_tab_locked" in source
assert "pub fn tabs_for_close_others" in source
assert "pub fn tabs_for_close_to_the_right" in source
assert "fn closable_tab_ids" in source, "both bulk scopes share one definition"
PY50C'
# Iteration 73 removed the two Move rows from the menu in favour of dragging the tab, so the move
# rows are asserted *absent* rather than present: the invariant is that the menu has no reorder
# entry point, because reordering is the drag's job now.
check "Iteration 50 the tab menu closes and locks without bypassing the save path" bash -c 'gq -q "Tab(TabId)," crates/app/src/ui/window && gq -q "context-tab-close\"" crates/app/src/ui/window && gq -q "context-tab-close-others\"" crates/app/src/ui/window && gq -q "context-tab-close-right\"" crates/app/src/ui/window && gq -q "context-tab-lock\"" crates/app/src/ui/window && ! gq -q "context-tab-move-left\"" crates/app/src/ui/window && ! gq -q "context-tab-move-right\"" crates/app/src/ui/window && python3 -S - <<"PY50D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    # Trim trailing documentation so the next method comment cannot satisfy an assertion here.
    return chunk[: chunk.rindex("}") + 1]
# A bulk close is a loop over the single-close entry point, never a bulk mutation: a tab holding
# unsaved edits has to reach the same confirmation path a lone close uses.
bulk = body("request_close_tabs")
assert "self.request_close_tab(tab_id, cx)" in bulk, "each candidate goes through the single-close path"
assert "self.vault.close_tab" not in bulk, "the bulk helper must not mutate the model directly"
assert "pending_tab_close" not in bulk, "the deferral belongs to request_close_tab alone"
# The refusal has to explain itself; the model refusal is the backstop, not the message.
close = body("request_close_tab")
assert "tab_is_locked" in close and "show_notice" in close, "a refused close must say why"
nav = body("navigate_to_file")
assert "active_tab_is_locked" in nav and "show_notice" in nav, "a refused navigation must say why"
assert "NavigationDisposition::CurrentTab" in nav, "opening a new tab is not blocked by a lock"
PY50D'
check "Iteration 50 spelling corrections lead the editor context menu" bash -c 'gq -q "struct ContextMenuSpelling" crates/app/src/ui/window && gq -q "const CONTEXT_MENU_SPELLING_ROWS: usize = 3;" crates/app/src/ui/window && gq -q "fn editor_offset_for_pointer" crates/app/src/ui/window && gq -q "fn request_context_menu_spelling" crates/app/src/ui/window && gq -q "fn apply_context_menu_spelling" crates/app/src/ui/window && gq -q "fn replace_spelling" crates/app/src/ui/window && gq -q "fn spell_suggestion_request_at" crates/app/src/ui/window && python3 -S - <<"PY50E"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    # Trim trailing documentation so the next method comment cannot satisfy an assertion here.
    return chunk[: chunk.rindex("}") + 1]
arm = source[source.index("ContextMenuTarget::Editor => {"):]
arm = arm[:arm.index("ContextMenuTarget::Document => {")]
assert "CONTEXT_MENU_SPELLING_ROW_IDS" in arm, "the suggestion block belongs to the editor arm"
assert arm.index("CONTEXT_MENU_SPELLING_ROW_IDS") < arm.index("context-cut"), (
    "corrections sit above Cut/Copy/Paste, which is the whole point of the feature"
)
assert arm.index("context-cut") < arm.index("context-copy"), "the existing rows keep their order"
# No placeholder row. The corrections are resolved before the menu is built, so nothing is ever
# painted and then taken away. Iteration 75 widened the contract (worklog D2): the block exists
# whenever the menu carries a spelling answer at all, and it ends with the "Add to Dictionary" row
# and a separator **even when no correction is offered** -- a word the platform flags but cannot
# correct is exactly the word a reader wants to claim, and growing the row a frame after the menu
# opened is the jump the reader forbade. `spelling_block_height` counts that row from the first
# paint, with the corrections.
assert "Checking spelling" not in arm, "the menu never waits for an answer"
assert (
    "if let Some(spelling) = menu.spelling.as_ref() {" in arm
), "the block exists whenever the menu carries a spelling answer"
assert (
    "spelling.suggestions.is_empty()" not in arm
), "a flagged word with no correction still draws its Add to Dictionary row"
assert (
    "item_base(CONTEXT_MENU_ADD_TO_DICTIONARY_ID)" in arm
    and ".child(tr(\"Add to Dictionary\"))" in arm
    and "add_context_menu_word_to_dictionary" in arm
), "the add row belongs to the spelling block"
assert (
    arm.index("CONTEXT_MENU_ADD_TO_DICTIONARY_ID") < arm.index("context-cut")
), "the add row sits with the corrections, above Cut/Copy/Paste"
# The height is no longer *computed* anywhere: the panel is measured by the anchored element of gpui
# (iteration 98, item 3), so the add row is in the measurement because it is in the panel. What the
# guard keeps is the rule that nothing reserves room for a row that is not drawn yet — a hand-written
# height per arm is exactly what went stale when the tree menu grew two rows.
menu_start = source.index("fn render_context_menu(")
menu_end = source.index("\n    pub(super) fn ", menu_start)
assert "estimated_height" not in source[menu_start:menu_end], (
    "the menu must not estimate its own height: a constant beside a row count goes stale"
)
# Right-click must not move the caret, so the offset comes from the painted rows and is carried on
# the menu rather than read back from the selection. `request_context_menu_spelling` only *has* the
# parameter, so asserting on its body would be satisfied by the signature alone -- the call site is
# the thing that says where the offset came from.
assert (
    "if let Some(offset) =\n"
    "                            editor_offset_for_pointer(&rows.borrow(), &map, event.position)\n"
    "                        {\n"
    "                            workspace.request_context_menu_spelling(offset, cx);"
) in source, "the offset comes from the painted rows, not from the caret"
assert "cursor_offset" not in body("request_context_menu_spelling"), "the caret is not consulted"
# Iteration 73 (ADR-0090): the caret-anchored Alt+Enter popup is gone, so this menu is the only
# spelling-suggestion surface left. There is no second one to retire, and the two symbols that used
# to describe it must not come back -- a second surface would reintroduce "which one is showing".
assert "spell_suggestion_pending" not in source, "the caret-anchored popup is gone"
assert "request_spell_suggestions" not in source, "and so is the request that fed it"
# The remaining entry point shares the request builder and the replacement guard.
assert "spell_suggestion_request_at" in body("request_context_menu_spelling")
assert "replace_spelling" in body("apply_context_menu_spelling")
guard = body("replace_spelling")
assert "revision() != revision" in guard, "a stale revision must be refused"
assert "!= Some(word)" in guard, "a range that no longer holds its word must be refused"
# ...and the read-only lock, because this is now the only choke point a spelling rewrite goes
# through. It used to live in the answer handler of the caret popup, which no longer exists.
# NOTE: this prose sits inside a single-quoted shell string (the body of the enclosing check), so a
# literal apostrophe here closes that string early and turns the next line into a shell command.
# That is what aborted this audit from iteration 74 until iteration 77 ("assert: command not found",
# exit 127) and hid every guard below it. Keep these bodies free of apostrophes: write "the answer
# handler of the caret popup" rather than the possessive form.
assert "self.editor_is_read_only()" in guard, "a locked editor must refuse a spelling rewrite"
assert "self.show_read_only_edit_notice();" in guard, "and say why"
PY50E'
check "Iteration 50 the tab strip shows the lock and offers both reorder entry points" bash -c 'gq -q "pub const LOCK: &str = \"icons/lock.svg\";" crates/app/src/ui/icons.rs && gq -q "icons/lock.svg" crates/app/src/assets.rs && test -f crates/app/assets/icons/lock.svg && gq -q "LOCK," crates/app/src/ui/icons.rs && gq -q "icons::LOCK" crates/app/src/ui/window && gq -q "NextTab," crates/app/src/commands.rs && gq -q "PreviousTab," crates/app/src/commands.rs && gq -q "KeyBinding::new(\"ctrl-tab\", NextTab" crates/app/src/keymap.rs && gq -q "KeyBinding::new(\"ctrl-shift-tab\", PreviousTab" crates/app/src/keymap.rs && gq -q "on_action(cx.listener(Self::on_next_tab))" crates/app/src/ui/window && gq -q "fn cycle_tab" crates/app/src/ui/window && gq -Fq "fn cycling_wraps_in_both_directions(" crates/app/src/models/vault_model.rs && gq -Fq "fn cycling_has_nowhere_to_go_in_a_strip_shorter_than_two(" crates/app/src/models/vault_model.rs && python3 -S - <<"PY50F"
from pathlib import Path
source = __import__("window_source").text()
tabbar = source[source.index("fn render_tabbar("):]
tabbar = tabbar[:tabbar.index("\n    fn ")]
assert "MouseButton::Right" in tabbar, "the tab itself is the right-click target"
assert "ContextMenuTarget::Tab(tab_id)" in tabbar, "the menu is bound to the tab under the pointer"
assert "icons::LOCK" in tabbar, "the padlock has to be visible without opening the menu"
assert "request_close_tab(tab_id, cx)" in tabbar, "the close button stays clickable so it can explain"
PY50F'
check "Iteration 50 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0043-iteration-50-system-media-session-tab-locking-and-context-menu-spelling.md && gq -q "ADR-0043" docs/adr/README.md && gq -q "35.30. Iteration 50" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-50-report.md'


# Iteration 51: caret-scrolled inline title, scrollbar-locked minimap drift with page navigation,
# Read Aloud panel memory across editor fullscreen, the .md system association with external-open
# routing, Read Aloud follow owning the caret, and the heuristic "line being spoken" highlight.
check "Iteration 51 inline title scrolls with the caret and resets to the start of the name" bash -c 'gq -q "inline_title_bounds" crates/app/src/ui/window && gq -q "inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row" crates/app/src/ui/window && gq -q "short_inline_title_name_never_scrolls" crates/app/src/ui/window && python3 -S - <<"PY51A"
from pathlib import Path
s = __import__("window_source").text()
title = s[s.index("fn render_inline_title_block"):s.index("#[allow(clippy::too_many_arguments)]", s.index("fn render_inline_title_block"))]
# The editing branch must reuse the tree rename geometry and shift the text box, otherwise a long
# name still clips and the caret still runs off the right edge.
assert "rename_scroll_offset" in title, "the inline title must reuse the tree rename scroll geometry"
assert ".left(px(-rename_scroll))" in title, "the inline title text box must be shifted by the offset"
assert "inline_title_bounds" in title, "the offset must be computed against the painted row width"
assert "bounds_capture" in title, "the row must capture its painted width"
PY51A'
check "Iteration 51 minimap drift locks to the scrollbar and pages on a track click" bash -c 'gq -q "the_map_drifts_by_the_documented_fraction_of_the_panel" crates/app/src/ui/minimap.rs && gq -q "minimap_band_geometry" crates/app/src/ui/window && gq -q "scrollbar_track_progress" crates/app/src/ui/window && gq -q "apply_scrollbar_progress" crates/app/src/ui/window && python3 -S - <<"PY51B"
from pathlib import Path
ui = Path("crates/app/src/ui/minimap.rs").read_text()
# The marker keeps being painted from the viewport rows; the lock is a placement, not a second
# geometry path, so a short document is unchanged and the atlas stays a pure transform.
assert "pub fn minimap_scroll_geometry(" in ui
assert "pub fn minimap_map_offset(" in ui
window = __import__("window_source").text()
gesture = window[window.index("fn begin_minimap_gesture"):window.index("fn editor_is_historical_preview")]
assert "scrollbar_track_progress" in gesture, (
    "a track click names a scrollbar position, and the editor scrollbar is the source of truth"
)
assert "animate_editor_scroll_to_progress" in gesture, (
    "a click travels there through the editor own tween, the same ease a find hit or a page turn uses"
)
assert "animate_editor_to_minimap_ratio" not in gesture, (
    "the old ratio tween is gone: the click goes through the scrollbar progress"
)
assert "page_editor_viewport" not in gesture, (
    "no paging either: one gesture, one answer, derived from the scroll position"
)
PY51B'
check "Iteration 51 editor fullscreen remembers and restores the Read Aloud panel" bash -c 'gq -q "read_aloud_panel_was_open" crates/app/src/ui/window && gq -q "fn sync_editor_focus_mode_panels" crates/app/src/ui/window && gq -q "fn focus_mode_panel_transition" crates/app/src/ui/window && gq -q "editor_fullscreen_remembers_whether_read_aloud_was_visible" crates/app/src/ui/window && python3 -S - <<"PY51C"
from pathlib import Path
s = __import__("window_source").text()
# Focus mode can end without the toggle (last tab closed, empty-workspace repair), so every clear
# site has to route through the same helper or the remembered flag goes stale.
toggle = s[s.index("fn toggle_editor_focus_mode"):s.index("fn render_editor_page_controls")]
assert "sync_editor_focus_mode_panels" in toggle
tick = s[s.index("fn tick(&mut self"):s.index("fn drain_open_requests")]
assert "sync_editor_focus_mode_panels(false)" in tick
close = s[s.index("fn close_tab(&mut self"):]
close = close[:close.index("\n    fn ")]
assert "sync_editor_focus_mode_panels(false)" in close
PY51C'
check "Iteration 51 .md association registers on all three platforms and routes a repeated open" bash -c 'gq -q "open_requests" crates/app/src/platform/mod.rs && gq -q "queue_open_paths" crates/app/src/main.rs && gq -q "file_urls_to_paths" crates/app/src/main.rs && gq -q "fn drain_open_requests" crates/app/src/ui/window && gq -q "fn spawn_import_external_paths" crates/app/src/ui/window && gq -q "ExternalWorkspaceReplaced" crates/app/src/app_events.rs && grep -q "pub fn queue_open_paths" crates/app/src/platform/open_requests.rs && grep -q "fn file_url_to_path" crates/app/src/platform/open_requests.rs && grep -q "file_urls_become_local_paths_and_plain_paths_pass_through" crates/app/src/platform/open_requests.rs && grep -q "non_local_file_urls_and_empty_values_are_refused" crates/app/src/platform/open_requests.rs'
check "Iteration 51 Read Aloud follow owns the caret and any hand-made caret move ends it" bash -c 'gq -q "read_aloud_follow_caret" crates/app/src/ui/window && gq -q "fn disable_read_aloud_follow_for_manual_caret" crates/app/src/ui/window && python3 -S - <<"PY51D"
from pathlib import Path
s = __import__("window_source").text()
follow = s[s.index("fn ensure_current_read_aloud_visible"):s.index("fn read_aloud_targets_active_document")]
assert "self.read_aloud.follow" in follow, "the caret must only move while follow is on"
assert "set_cursor(placed, false)" in follow, "follow places a caret, not a selection"
assert "read_aloud_follow_caret = Some(placed)" in follow
pump = s[s.index("fn tick(&mut self"):s.index("fn drain_open_requests")]
assert "disable_read_aloud_follow_for_manual_caret" in pump, "the pump must own the comparison"
PY51D'
check "Iteration 52 spoken-line band is one visual row painted from the shaped layout" bash -c '
  gq -q "fn estimate_read_aloud_offset" crates/app/src/ui/window &&
  gq -q "fn update_read_aloud_offset" crates/app/src/ui/window &&
  gq -q "fn read_aloud_offset_in_chunk" crates/app/src/ui/window &&
  gq -q "fn spoken_row_extent" crates/app/src/ui/window &&
  gq -q "spoken_estimate_ignores_the_markup_the_synthesizer_never_sees" crates/app/src/ui/window &&
  tree_not_grep_q "fn source_line_range_at" crates/app/src/ui/window &&
  tree_grep_q -u "pub read_aloud_byte: Option<usize>" crates/app/src/ui/editor_block.rs &&
  tree_grep_q -u "read_aloud_estimate_maps_the_source_offset_onto_the_visible_row" crates/app/src/ui/editor_block.rs &&
  tree_not_grep_q -u "READ_ALOUD_LINE_ALPHA" crates/app/src/ui/editor_block.rs &&
  python3 -S - <<"PY52A"
from pathlib import Path

window = __import__("window_source").text()
band_start = window.index("let band = prepared.read_aloud_byte.map")
band_end = window.index("if let Some(caret_byte) = caret_byte", band_start)
band = window[band_start:band_end]
# The band is a quad over one wrapped row, computed from the shaped layout...
assert "spoken_row_extent(byte)" in band, "the band must come from the shaped layout"
assert "line_height()" in band, "the band must be exactly one visual row tall"
# ...sized by the text of the row itself, not by the w_full container the layout was given. There is
# no container-width fallback left: a row whose extent cannot be derived means no band, because a
# stripe across the whole column is a wrong answer rather than a degraded one.
assert "bounds.size.width" not in band, "the band must have no container-width fallback"
assert "let Some((top, width)) = band_layout.spoken_row_extent(byte) else {" in band, (
    "a missing row extent must paint nothing"
)
quad = band[band.index("window.paint_quad(fill(") : band.index("READ_ALOUD_LINE_BG.rgba()")]
assert "size(width, band_layout.line_height())" in quad, "the band must use the row extent width"
# The x of a wrapped row is the layout left edge and nothing else. Adding an offset -- the x of the
# first byte of the row *inside the unwrapped line*, which is the wrap point -- put the band on the
# right-hand half of a short continuation row, over the empty space past its text.
assert "gpui::Point::new(band_layout.bounds().left(), top)" in quad, (
    "the band must start at the layout left edge and use the row extent top"
)
assert "start_x" not in quad, "the wrap-point x must not come back"
assert "READ_ALOUD_LINE_BG.rgba()" in band, "the band must use the dedicated role"
# The band is added *after* the text child, so it composites over the opaque chunk highlight.
# A sibling placed before the text is covered by that highlight, which is what made the band
# invisible while the chunk was spoken.
assert "row = row.child(band)" in band, "the band must be added as its own child"
text_child = band.index("row = row.child(text);")
assert text_child < band.index("row = row.child(band)"), (
    "the band must be painted over the text, not under the chunk highlight"
)

extent = window[
    window.index("fn spoken_row_extent") : window.index("\n    fn ", window.index("fn spoken_row_extent") + 10)
]
# The row boundaries inside one source line exist only in the wrap boundaries of the shaped line; a
# regression that reads the layout width instead would band the whole column again.
assert "wrap_boundaries()" in extent, "the row extent must come from the wrap boundaries"
assert "x_for_index" in extent, "the row extent must come from the glyph x of the unwrapped layout"
# The row index is the number of wrap boundaries at or before the index. Deriving it from
# `position_for_index(index, line_height).y / line_height` instead divides an *absolute* y by a row
# height, so for every block whose origin is not the window origin the quotient runs past the last
# row, the boundary lookup returns `None`, and the band falls back to the whole column -- the defect
# this shape exists to prevent.
# The row index must not be divided out of a coordinate. `caret_position_for_index` is the *shared*
# rule and legitimately appears here -- it is where the boundary convention lives -- so the check
# names the raw call and the division rather than the substring, which the caret helper also carries.
assert "self.position_for_index" not in extent, "the row index must not come from an absolute y"
assert "/ line_height" not in extent, "the row index must not be divided out of a coordinate"
assert "wrap_boundaries().len()" in extent, "the row index must be counted over the boundaries"
assert "wrapped_row_index(" in extent, "the row index must be counted, not divided"
# The top of the row and its width come from that one row index. Taking the top from
# `position_for_index(byte).y` instead resolved a byte sitting exactly on a wrap boundary to the row
# *above*, while the boundary convention used for the width put it on the row below -- a band one
# row away from the width it was drawn with.
assert "caret_position_for_index(index)?.y" in extent, (
    "the row top must follow the same boundary convention as the row index"
)

block = Path("crates/app/src/ui/editor_block.rs").read_text()
# The band is no longer a highlight run: a byte range there is replayed on every visual row the
# block wraps into, which is the defect this shape exists to prevent.
assert "pub read_aloud_offset: Option<SourceOffset>" in block
assert "read_aloud_line: Option<Range<SourceOffset>>" not in block
# The band is not a `HighlightStyle` run: a byte range there is replayed on every visual row the
# block wraps into. Iteration 86 turned every reader decoration into a paint layer, which widened
# the region the claim has to cover -- there is no composition helper left to scope it to -- so the
# assertion now runs over the whole highlight-production region, from the first run builder to the
# test module, and pins that the syntax spans are what remains there.
highlight_start = block.index("fn base_highlight")
highlight_region = block[highlight_start:block.index("#[cfg(test)]", highlight_start)]
assert "read_aloud" not in highlight_region, "the band must not be a HighlightStyle run"
assert "fn push_syntax_highlights" in highlight_region, "syntax spans are the only runs left"

theme = Path("crates/app/src/theme/mod.rs").read_text()
model = Path("crates/app/src/theme/model.rs").read_text()
assert theme.count("ReadAloudLineBackground") >= 3, "role enum, color() arm and the role list"
assert "read_aloud_line_background: Rgba" in model
assert model.count("read_aloud_line_background: rgba(") >= 2, "both palettes must define it"
# The key is written twice -- once on the serde rename of the refinement field, once in the
# apply! call that binds it. Asserting only that the string appears *somewhere* in the file
# cannot fail when the apply! key alone is renamed, so each site is pinned by its own shape.
assert "#[serde(rename = \"read_aloud.line_background\")]" in model, "the JSON override key"
assert "apply!(read_aloud_line_background, \"read_aloud.line_background\");" in model, "the apply! key"
# The band composites *over* the opaque chunk highlight, so its alpha has to move an already-yellow
# background rather than merely tint the editor background.
assert "read_aloud_line_background: rgba(0xffe9a33c)" in model, "the dark band alpha"
assert "read_aloud_line_background: rgba(0xf2c94c4d)" in model, "the light band alpha"
assert "READ_ALOUD_LINE_BG" in Path("crates/app/src/ui/shell.rs").read_text()
PY52A'
check "Iteration 52 in-chunk position freezes on pause and resets at every chunk boundary" bash -c '
  gq -q "fn read_aloud_elapsed_in_chunk" crates/app/src/ui/window &&
  gq -q "fn pause_read_aloud_clock" crates/app/src/ui/window &&
  gq -q "fn reset_read_aloud_clock" crates/app/src/ui/window &&
  gq -q "paused_read_aloud_position_is_frozen_at_the_pause" crates/app/src/ui/window &&
  python3 -S - <<"PY52B"
from pathlib import Path

s = __import__("window_source").text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\n    fn ", start + 10)]


toggle = body("toggle_read_aloud(")
pause_arm = toggle.index("PlaybackStatus::Preparing | PlaybackStatus::Playing")
paused_arm = toggle.index("PlaybackStatus::Paused", pause_arm)
# Each assertion is scoped to its own arm. Searching the whole toggle instead would find the call in
# the *other* arm -- the `Error` arm resets the clock too -- and an ordering assertion satisfied by a
# different arm is an assertion that cannot fail.
playing_arm = toggle[pause_arm:paused_arm]
# The clock freezes before the worker is told, so the estimate and the media session stop
# advancing at the same instant the audio does.
assert playing_arm.index("pause_read_aloud_clock()") < playing_arm.index(
    "read_aloud_worker.pause()"
), "pause must freeze the clock before the worker is signalled"
paused_body = toggle[paused_arm : toggle.index("PlaybackStatus::Error", paused_arm)]
assert paused_body.index("read_aloud.resume()") < paused_body.index("reset_read_aloud_clock()"), (
    "resume must re-anchor only after the state machine has decided the chunk"
)

# Every boundary resets it. Stop, close and a fresh plan are the three the user named; a seek is the
# fourth place the chunk can change without a `Started` event.
for name in (
    "stop_read_aloud",
    "close_read_aloud_panel",
    "start_read_aloud_plan",
):
    assert "reset_read_aloud_clock()" in body(name), name + " must reset the in-chunk clock"

seek = body("seek_read_aloud_to")
seek_return = seek.index("return;")
assert "seek_preserving_buffer" in seek
assert seek.index("reset_read_aloud_clock()") > seek_return, (
    "a no-op seek onto the playing chunk must keep its position; only a real seek resets"
)

# The media session is told the real in-chunk elapsed instead of a constant zero.
media = body("sync_media_session")
assert "read_aloud_elapsed_in_chunk()" in media
assert "Duration::ZERO" not in media

# A resume restarts the chunk from its beginning, because the platform player cannot seek and the
# pause therefore took the player away rather than freezing it. There is no partial position to
# keep, so the rule is a reset -- and the function that used to keep one must be gone.
reset = body("reset_read_aloud_clock")
assert "read_aloud_chunk_started_at = None" in reset
assert "read_aloud_chunk_elapsed = Duration::ZERO" in reset
assert "read_aloud_pause_started_at = None" in reset
assert "read_aloud_started_index = None" in reset
assert "resume_read_aloud_clock" not in s, "a resume cannot keep a position the player lost"
assert "resume_keeps_the_chunk" not in s, "the partial-resume rule is gone with the player"
PY52B'
check "Iteration 53 a pause takes the player and a resume queues the same chunk again" bash -c '
  gq -q "fn pause_worker" crates/app/src/plugins/read_aloud.rs &&
  gq -q "fn resume_worker" crates/app/src/plugins/read_aloud.rs &&
  gq -q "a_pause_takes_the_chunk_and_a_resume_queues_it_again" crates/app/src/plugins/read_aloud.rs &&
  ! gq -q "fn playback_ended_early" crates/app/src/plugins/read_aloud.rs &&
  ! gq -q "fn audible_elapsed" crates/app/src/plugins/read_aloud.rs &&
  ! gq -q "a_clean_exit_short_of_the_chunk_is_not_a_finished_chunk" crates/app/src/plugins/read_aloud.rs &&
  python3 -S - <<"PY53A"
from pathlib import Path

s = Path("crates/app/src/plugins/read_aloud.rs").read_text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\nfn ", start + 10)]


# A chunk that finished is a chunk whose player we never killed. The duration heuristic is gone
# entirely: it inferred "the pause drained this player" from a measured length, fired on genuine
# completions, and replayed the same chunk forever. No duration, no tolerance, no inference.
poll = body("poll_playback")
assert "playback_ended_early" not in poll, "the duration inference must not come back"
assert "audio_seconds" not in poll, "completion must not consult the measured length"
assert "if status.success() {" in poll, "a clean exit is the whole completion rule"
assert "let next_index = request.segment_index.saturating_add(1);" in poll
assert "audible_elapsed" not in s, "the audible-time clock has no owner left"

# Pause takes the player away, so the audio really stops. A `SIGSTOP`ped platform player keeps
# draining the device queue, which is what made the highlight drift behind a sound the app believed
# was frozen -- and what left a successfully-exiting player behind, indistinguishable from a chunk
# that had finished.
pause = body("pause_worker")
assert "state.playing.take()" in pause, "a pause must take the player"
assert "active.child.kill()" in pause, "a pause must kill the player, not merely stop it"
assert "state.paused_chunk = Some(PausedChunk" in pause, "a pause must remember the chunk"
# What it remembers is a *position in the chunk*, not the running time of the player holding it.
# A player a previous resume trimmed already begins partway in, so measuring only the elapsed time
# would rewind the chunk by every offset the earlier pauses had already covered.
assert "active.started_offset + active.started_at.elapsed()" in pause, (
    "the paused position must include the offset this player was started at"
)

# Resume re-queues that exact chunk through the ordinary admission path, so a cached render is
# reused. It must not publish `Finished`: the UI keeps the chunk it is on, and a `Finished` here is
# precisely what advanced past it.
resume = body("resume_worker")
assert "state.paused_chunk.take()" in resume
assert "state.next_segment = Some(segment_index)" in resume
assert "WorkerRequest::Queue(Box::new(paused.request))" in resume
assert "send_finished" not in resume, "a resume must not publish Finished"
assert "segment_index.saturating_add(1)" not in resume, "a resume must not advance the chunk"
# The position is recorded after the admission path, which resets the worker when the generations
# differ. Recording it first would let that reset discard it.
assert resume.index("WorkerRequest::Queue") < resume.index("state.resume_offset = Some("), (
    "the resumed position must survive the admission path"
)

# The worker state no longer carries a clock that existed only to keep a stopped process honest.
assert "paused_total" not in s
assert "paused_at" not in s
PY53A'
check "Iteration 53 the in-chunk estimate counts spoken characters, not source bytes" bash -c '
  gq -q "spoken_source: Vec<SourceOffset>" crates/core/src/speech.rs &&
  gq -q "spoken_projection_covers_the_spoken_text_with_source_bytes" crates/core/src/speech.rs &&
  gq -q "fn read_aloud_offset_in_chunk" crates/app/src/ui/window &&
  python3 -S - <<"PY53B"
from pathlib import Path

speech = Path("crates/core/src/speech.rs").read_text()
window = __import__("window_source").text()

# The planner owns the projection, because only the planner knows which characters survived the
# Markdown strip. It is produced by the same function that produces the text, so the two cannot
# drift: one decision, one place.
#
# Three structures carry it -- the unit that builds it, the chunk that concatenates it, and the
# segment the app reads it from -- so a count cannot pin them: dropping one still leaves two. Each
# site is asserted by its own shape instead.
assert "pub spoken_source: Vec<SourceOffset>,\n    pub paragraph: usize," in speech, (
    "the segment must carry the projection"
)
assert "    /// Per-character source projection for `text`; see [`SpeechSegment::spoken_source`].\n    spoken_source: Vec<SourceOffset>," in speech, (
    "the unit must carry the projection"
)
assert "        spoken_source: Vec<SourceOffset>,\n        source_ranges: Vec<Range<SourceOffset>>," in speech, (
    "the chunk under construction must carry the projection"
)
assert "fn finalize_spoken_unit(chars: &[ProjectedChar]) -> (String, Vec<SourceOffset>) {" in speech, (
    "the text and its projection must be produced together"
)
assert "let (text, spoken_source) = finalize_spoken_unit(&chars[slice_start..slice_end]);" in speech

# The chunk packer concatenates the map exactly as it concatenates the text, including the
# separator the synthesizer pauses on. A missing separator entry would leave the map one entry
# shorter than the text per unit boundary, and every later position would drift.
append = speech[speech.index("fn append_unit(") : speech.index("fn append_group(")]
assert "pending.text.push_str(separator);" in append
assert "pending.spoken_source.push(unit.source.start);" in append, (
    "the spoken separator must take a place in the projection too"
)
assert "pending.spoken_source.extend_from_slice(&unit.spoken_source);" in append
flush = speech[speech.index("fn flush(output: &mut Vec<SpeechSegment>") : speech.index("fn pending_len(")]
assert "spoken_source: std::mem::take(&mut pending.spoken_source)" in flush
assert "pending.spoken_source.clear();" in flush, "the discarded-chunk path must clear it too"

# The estimate indexes the projection. Interpolating over the segment source span counted the
# Markdown the planner strips, which is never spoken, so the estimate ran ahead of the voice by
# exactly the markup in front of the current word.
estimate = window[
    window.index("fn estimate_read_aloud_offset") : window.index("fn update_read_aloud_offset")
]
assert "read_aloud_offset_in_chunk(&segment.spoken_source, fraction)" in estimate
assert "span_start" not in estimate and "span_end" not in estimate, (
    "the estimate must not interpolate over the raw source span"
)
mapping = window[
    window.index("fn read_aloud_offset_in_chunk") : window.index("fn read_aloud_position")
]
assert "let last = spoken_source.len().checked_sub(1)?;" in mapping, "an empty projection has no point"
assert "index.min(last)" in mapping, "the last spoken character, never one past it"
PY53B'
check "Iteration 53 a resume plays the paused position instead of the top of the chunk" bash -c '
  gq -q "struct PausedChunk" crates/app/src/plugins/read_aloud.rs &&
  gq -q "started_offset: Duration" crates/app/src/plugins/read_aloud.rs &&
  gq -q "resume_offset: Option<(usize, Duration)>" crates/app/src/plugins/read_aloud.rs &&
  gq -q "a_second_pause_keeps_the_position_the_first_resume_trimmed_to" crates/app/src/plugins/read_aloud.rs &&
  gq -q "a_resume_hands_the_player_a_file_trimmed_to_the_paused_position" crates/app/src/plugins/read_aloud.rs &&
  gq -q "SpeakEventKind::Started {" crates/app/src/ui/window &&
  python3 -S - <<"PY53C"
from pathlib import Path

s = Path("crates/app/src/plugins/read_aloud.rs").read_text()
window = __import__("window_source").text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\nfn ", start + 10)]


# The event says where the audio begins, because the worker is the only party that knows: a fresh
# chunk begins at zero, and a resume begins at the position it trimmed to. A UI that assumed zero
# would snap the band back to the top of a chunk that is being spoken from the middle.
assert "    Started {\n        offset: Duration,\n    }," in s, (
    "the start event must carry the position the audio begins at"
)
start = body("start_prepared")
# Asserted as two facts rather than one string, because rustfmt is free to wrap the call.
assert "SpeakEventKind::Started {" in start, "the chunk must become audible through the start event"
assert "offset: started_offset," in start, "the start event must carry the position the audio begins at"
# The position belongs to one segment: a seek landing between the pause and the resume must not
# apply a stale offset to whatever chunk is being started next.
assert "Some((index, offset)) if index == expected => offset" in start, (
    "the resumed position must be keyed by the segment it belongs to"
)
assert "state.resume_offset = None;" in start, "the position must be consumed once"
# The player cannot seek, so the only way to start a file at a position is to hand it a shorter
# file. The trim happens in the one arm that owns a file; the live-process arm has nothing to cut.
assert "audio.trimmed_from(resume_offset)" in start
# The offset the trim could not apply is reported as zero rather than as the intent, so the clock
# and the band follow the audio that is actually playing.
assert "None => (audio, Duration::ZERO)," in start, (
    "an untrimmable artifact must report the position it really starts at"
)
# A resumed player is bounded by the audio it has left, not by the whole chunk again.
assert "seconds - started_offset.as_secs_f64()" in start, (
    "the playback deadline must be the remaining audio"
)

# The UI seeds the in-chunk clock from the event instead of assuming a fresh chunk.
pump = window[
    window.index("SpeakEventKind::Started { offset } => {") :
    window.index("SpeakEventKind::Prepared(_) if observed")
]
assert "self.read_aloud_chunk_elapsed = *offset;" in pump, (
    "the in-chunk clock must be seeded from the position the worker reported"
)
assert "self.read_aloud_chunk_elapsed = Duration::ZERO;" not in pump, (
    "the clock must not assume the chunk restarted"
)
PY53C'
check "Iteration 53 the artifact slicer cuts both PCM containers the application produces" bash -c '
  gq -q "fn pcm_payload" crates/app/src/plugins/tts_host.rs &&
  gq -q "fn aiff_pcm_payload" crates/app/src/plugins/tts_host.rs &&
  gq -q "fn aiff_sample_rate" crates/app/src/plugins/tts_host.rs &&
  gq -q "fn pcm16_little_endian" crates/app/src/plugins/tts_host.rs &&
  gq -q "pub fn trimmed_from" crates/app/src/plugins/tts_host.rs &&
  gq -q "a_resume_trims_a_wav_to_the_paused_frame" crates/app/src/plugins/tts_host.rs &&
  gq -q "a_resume_trims_a_big_endian_aiff_into_a_little_endian_wav" crates/app/src/plugins/tts_host.rs &&
  gq -q "an_artifact_the_host_cannot_cut_is_refused_rather_than_guessed" crates/app/src/plugins/tts_host.rs &&
  python3 -S - <<"PY53D"
from pathlib import Path

s = Path("crates/app/src/plugins/tts_host.rs").read_text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\nfn ", start + 1)]


# The containers are recognised by their magic, not by the file extension the producer happened to
# set: the extension is a label the host writes, and a mislabelled payload would then be cut with
# the arithmetic of the wrong container.
payload = body("pcm_payload")
assert "b\"RIFF\" && &bytes[8..12] == b\"WAVE\"" in payload, "RIFF/WAVE must be recognised"
assert "b\"FORM\"" in payload and "b\"AIFF\" | b\"AIFC\"" in payload, "AIFF/AIFF-C must be recognised"
assert "extension" not in payload, "the container must be sniffed, not taken from the extension"

# The `say` render is AIFF-C: `COMM` is `channels`(2), `numSampleFrames`(4), `sampleSize`(2),
# `sampleRate`(10), `compressionType`(4). Reading the channel count two bytes late found the frame
# count instead and refused every real render, so each field is pinned by its own offset.
aiff = body("aiff_pcm_payload")
assert "bytes[format_start..format_start + 2]" in aiff, "the channel count is the first field"
assert "bytes[format_start + 6..format_start + 8]" in aiff, "the sample size is the third field"
assert "bytes[format_start + 8..format_start + 18]" in aiff, "the sample rate is the fourth field"
assert "bytes.get(format_start + 18..format_start + 22)" in aiff, "the compression type follows it"
# `SSND` pads the front of its own sound data, so the payload is not simply the rest of the chunk.
assert "sound_start\n        .checked_add(8)" in aiff, "the payload starts after the SSND header"
assert "len.checked_sub(offset)" in aiff, "the SSND offset shortens the payload"
# Byte order is a property of the compression type, and getting it wrong plays noise.
assert "Some(b\"NONE\" | b\"twos\") => true" in aiff, "twos/NONE are big-endian"
assert "Some(b\"sowt\") => false" in aiff, "sowt is little-endian"

# The sample rate is an 80-bit extended float. Verified against a real render: `say` writes 22050
# as `400dac44000000000000`, which this decodes to exactly 22050.
rate = body("aiff_sample_rate")
assert "16_383" in rate, "the exponent bias must be the extended-float one"
assert "0x7fff" in rate, "a non-finite rate must be refused, not truncated"

# Both containers are cut into one output format, so the player, the duration reader and the
# recorder keep seeing what they already understand.
assert "wav_header(payload.sample_rate, payload.channels, samples.len())" in s
assert "pcm16_little_endian(samples, payload.big_endian)" in s
swap = body("pcm16_little_endian")
assert "if big_endian {" in swap, "only a big-endian payload needs its samples exchanged"
PY53D'
check "Iteration 53 the artifact slicer also cuts an MPEG audio stream at a frame boundary" bash -c '
  gq -q "fn mp3_frame_at" crates/app/src/plugins/tts_host.rs &&
  gq -q "fn mp3_cut_offset" crates/app/src/plugins/tts_host.rs &&
  gq -q "fn cut_mp3_artifact" crates/app/src/plugins/tts_host.rs &&
  gq -q "a_resume_cuts_an_mp3_at_a_frame_boundary" crates/app/src/plugins/tts_host.rs &&
  gq -q "an_mp3_cut_measures_from_the_first_frame_past_the_id3_tag" crates/app/src/plugins/tts_host.rs &&
  gq -q "the_cut_follows_the_bytes_not_the_extension_the_render_was_filed_under" crates/app/src/plugins/tts_host.rs &&
  python3 -S - <<"PY53F"
from pathlib import Path

s = Path("crates/app/src/plugins/tts_host.rs").read_text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\nfn ", start + 1)]


# The container is still decided by the bytes. The plugin layer labels every OpenAI-compatible
# response `mp3` whatever the server actually sent, so a server that ignores the requested
# response_format must not have its audio mistaken for a container the host refuses to cut.
trim = body("trimmed_from")
assert "pcm_payload(&bytes)" in trim, "the PCM containers are tried first"
assert "cut_mp3_artifact(&bytes, offset)" in trim, "an MPEG stream is the other cuttable artifact"

# MPEG audio is a chain of self-contained frames, so the cut is a byte offset at a frame boundary.
cut = body("mp3_cut_offset")
assert "mp3_frame_at(stripped, cursor)" in cut, "the walk must use the shared frame parser"
assert "elapsed + frame.seconds > seconds" in cut, "the frame containing the position is the one kept"
assert "(cursor > 0).then_some(base + cursor)" in cut, (
    "a position before the first frame ends leaves nothing to cut"
)
assert "bytes.len().checked_sub(stripped.len())" in cut, (
    "an ID3v2 tag is metadata, so the returned offset still indexes the whole file"
)

# One parser, two readers. A second copy of the header decode is how the duration and the cut would
# silently disagree about the same bytes.
assert s.count("let sample_rates = match version {") == 1, (
    "the frame header must be decoded in exactly one place"
)
assert "mp3_frame_at(bytes, cursor)" in body("mp3_duration_seconds"), (
    "the duration reader must use the shared parser"
)
frame = body("mp3_frame_at")
# MPEG-2 (and 2.5) Layer III carries half the samples of MPEG-1 in a frame and reads a different
# bitrate table. Decoding an MPEG-2 header with the MPEG-1 numbers desynchronises the walk, and the
# provider this application talks to answers in exactly that: 24 kHz MPEG-2 Layer III.
assert "let samples_per_frame = if version == 0b11 { 1152usize } else { 576usize };" in frame
assert "let coefficient = if version == 0b11 { 144usize } else { 72usize };" in frame
assert "bitrates_mpeg2" in frame, "MPEG-2 bitrates are a separate table"
assert "bitrate_index == 0" in frame and "bitrate_index == 15" in frame, (
    "free-format and reserved bitrates declare no frame length"
)
PY53F'
check "Iteration 53 the band covers the row the character is painted on" bash -c '
  gq -q "fn wrapped_row_index" crates/app/src/ui/window &&
  gq -q "fn starts_a_wrapped_row" crates/app/src/ui/window &&
  gq -q "a_wrap_boundary_byte_opens_the_row_below_it" crates/app/src/ui/window &&
  python3 -S - <<"PY53E"
from pathlib import Path

s = __import__("window_source").text()


def body(name):
    start = s.index("fn " + name)
    return s[start : s.index("\n    fn ", start + 10)]


# One rule, one place. A byte sitting exactly on a wrap boundary is painted at the start of the row
# *below* it (gpui resets the glyph origin there), while `position_for_index` resolves it to the row
# above -- so the count is "at or before", and the caret and the band both ask for it rather than
# each deriving their own answer.
# The rule lives in `wrapped_row_index` itself. Bounding it by `enum EditorTextLayout` used to work
# because both were in the one file; the split put the enum in `mod.rs`, which comes first.
rule_start = s.index("fn wrapped_row_index")
rule = s[rule_start : s.index("\n}\n", rule_start) + 3]
assert "boundaries.filter(|&boundary| boundary <= byte).count()" in rule, (
    "a boundary byte must open the row below it"
)
caret = body("caret_position_for_index")
assert "self.starts_a_wrapped_row(index)" in caret, "the caret rule must be the shared one"
assert "wrap_boundaries" not in caret, "the caret must not re-derive the boundary test"
# The vertical extent of the band comes from that same rule, so its top and its width can never disagree
# by a row -- which is exactly what a `position_for_index(byte).y` top did at a boundary byte.
extent = body("spoken_row_extent")
assert "self.caret_position_for_index(index)?.y" in extent, (
    "the band top must use the downstream row convention"
)
assert "wrapped_row_index(" in extent, "the band width must use the same row index"
PY53E'
check "Iteration 52 tab lock menu names the state the tab is in" bash -c '
  gq -q "fn toggle_tab_lock" crates/app/src/ui/window &&
  python3 -S - <<"PY52C"
from pathlib import Path

s = __import__("window_source").text()
start = s.index("\"context-tab-lock\"")
# The call is sliced by paren balance, not to the next `)`. Iteration 94 put a `tr(...)` inside the
# label argument, and the first `)` after the row id is now the one that closes `tr(` -- a slice to it
# cuts the call in half and the guard then reports the *else* branch as missing.
def balanced(text, open_index):
    depth = 0
    for index in range(open_index, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                return text[open_index : index + 1]
    return text[open_index:]


call_start = s.rindex("checked_row_trailing(", 0, start)
call = balanced(s, s.index("(", call_start))
# The row carries a comment quoting the labels it replaced, and a comment is not the code. Assert on
# the code only, or the guard would fail on its own explanation.
code = "\n".join(line for line in call.splitlines() if not line.strip().startswith("//"))
assert "if locked { tr(\"Locked\") } else { tr(\"Unlocked\") }" in code, code
# The quoted literals, not the substring: "Locked" contains "Lock" and "Unlocked" contains "lock", so
# a bare-substring test would be confused by the state names themselves.
assert "\"Unlock\"" not in code, "the action label must be gone"
assert "\"Lock\"" not in code, "the action label must be gone"
PY52C'
check "Iteration 52 right pane is resizable, host-shaped and outline-first" bash -c '
  test -f crates/app/src/ui/right_pane.rs &&
  test -f crates/core/src/markdown/outline.rs &&
  tree_grep_q -u "pub fn width_after_drag" crates/app/src/ui/right_pane.rs &&
  tree_grep_q -u "pub enum RightPaneContent" crates/app/src/ui/right_pane.rs &&
  tree_grep_q -u "pub fn outline_headings" crates/core/src/markdown/outline.rs &&
  gq -q "fn render_right_pane" crates/app/src/ui/window &&
  gq -q "fn render_right_pane_body" crates/app/src/ui/window &&
  gq -q "fn render_right_pane_switcher" crates/app/src/ui/window &&
  gq -q "fn status_right_pane_toggle" crates/app/src/ui/window &&
  gq -q "fn begin_right_pane_resize" crates/app/src/ui/window &&
  gq -q "fn update_right_pane_resize" crates/app/src/ui/window &&
  gq -q "fn end_right_pane_resize" crates/app/src/ui/window &&
  gq -q "fn sync_outline_list_rows" crates/app/src/ui/window &&
  gq -q "fn activate_outline_heading" crates/app/src/ui/window &&
  gq -q "ScrollbarKind::RightPane" crates/app/src/ui/window &&
  gq -q "PANEL_RIGHT" crates/app/src/ui/icons.rs &&
  gq -q "OUTLINE" crates/app/src/ui/icons.rs &&
  gq -q "icons/panel-right.svg" crates/app/src/assets.rs &&
  gq -q "icons/outline.svg" crates/app/src/assets.rs &&
  test -f crates/app/assets/icons/panel-right.svg &&
  test -f crates/app/assets/icons/outline.svg &&
  python3 -S - <<"PY52D"
from pathlib import Path

window = __import__("window_source").text()
session = Path("crates/core/src/session.rs").read_text()
pane = Path("crates/app/src/ui/right_pane.rs").read_text()


def body(name):
    start = window.index("fn " + name)
    return window[start : window.index("\n    fn ", start + 10)]


# Settings: the pane is opt-in, keeps its own width, and normalise clamps it independently.
assert "pub right_pane_visible: bool" in session
assert "pub right_pane_width: f32" in session
assert "pub right_pane_mode: RightPaneMode" in session
assert "pub const RIGHT_PANE_MIN_WIDTH" in session
normalize = session[session.index("pub fn normalize") : session.index("\n    pub fn ", session.index("pub fn normalize"))]
assert "self.right_pane_width = self" in normalize
assert "RIGHT_PANE_MIN_WIDTH, RIGHT_PANE_MAX_WIDTH" in normalize
assert "right_pane_visible: false" in session, "the pane must default to hidden"

# The pane is a host: one mode dispatch table, one content enum, no per-mode pane.
assert "RightPaneMode::ALL" in window
assert "RightPaneContent::Outline { headings, active }" in window
assert "right_pane::mode_icon(mode)" in window
assert "right_pane::width_after_drag" in window

# The mode switcher marks the active mode with the accent and the rest muted.
switcher = body("right_pane_mode_button")
assert "if active { ACCENT } else { ICON_MUTED }" in switcher, switcher

# The pane toggle left the topbar for the bottom bar in iteration 57; the editor-fullscreen control
# stays the rightmost thing in the topbar cluster, so fullscreen does not move as the pane opens.
topbar = body("render_topbar")
assert "self.render_right_pane_control" not in topbar, "the pane toggle left the topbar"
assert ".child(self.render_editor_focus_control(cx));" in topbar, "fullscreen closes the topbar cluster"
assert "self.status_right_pane_toggle(cx)" in body("render_status"), "the pane toggle lives in the bottom bar"

# The pane is a sibling of the editor column, after it, and focus mode hides it like the sidebar.
shell = window[window.index("let sidebar ="):window.index("let quick_open =")]
assert "right_pane = (!editor_focus_active && shell.right_pane_visible)" in shell, shell
assert "self.render_right_pane(cx)" in shell
# The bar is a sibling of the body row at the root, so both side surfaces stop above it and it spans
# the window. It used to be the editor column last child, which is why it stopped at the sidebar.
# The slice is the tail of `render` alone: `render` is the last method in the impl, so it runs from
# the root expression to the impl closing brace. Slicing to the next top-level `fn` would reach the
# free functions and the test module, which is 2 500 lines of surface for a four-line rule.
tail = window[window.index("let quick_open ="):]
assembly = tail[: tail.index("\nfn ")]
assembly = assembly[: assembly.rindex("\n    }") + len("\n    }")]
assert "when_some(sidebar, |body, sidebar| body.child(sidebar))" in assembly, assembly
assert "when_some(right_pane, |body, pane| body.child(pane))" in assembly, assembly
assert assembly.index("when_some(right_pane, |body, pane| body.child(pane))") < assembly.index(
    "when_some(status, |root, status| root.child(status))"
)

# The resize drag is delta-based off the width captured at begin, because the pane is docked right
# and `MouseMoveEvent` carries no window size.
begin = body("begin_right_pane_resize")
assert "right_pane_resize_origin" in begin and "event.position.x" in begin
update = body("update_right_pane_resize")
assert "right_pane::width_after_drag(start_width, x - start_x)" in update

# Clicking a heading navigates: the offset is resolved to the *source line* it lives on, and that
# line is what the editor scrolls to. Resolving it to anything else (a constant, a row index)
# still compiles and still moves the caret, so the resolution is asserted rather than the call.
activate = body("activate_outline_heading")
assert "source_line_index_at(&source, offset)" in activate, activate
assert "self.editor.pending_scroll_source_line = Some(line)" in activate
assert "document.editor.set_cursor(offset, false)" in activate

# Geometry that must stay in the pane module rather than being re-inlined at the call sites.
for helper in (
    "pub const RIGHT_PANE_RESIZE_GRAB_GROUP",
    "pub const RIGHT_PANE_SWITCH_SIZE",
    "pub fn outline_row_indent",
    "pub fn mode_button_id",
):
    assert helper in pane, helper
PY52D'
check "Iteration 51 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0044-iteration-51-inline-title-scroll-minimap-drift-md-association-and-spoken-line.md && gq -q "ADR-0044" docs/adr/README.md && gq -q "35.31. Iteration 51" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-51-report.md'
check "Iteration 52 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0045-iteration-52-spoken-line-band-in-chunk-clock-and-right-pane.md && gq -q "ADR-0045" docs/adr/README.md && gq -q "35.32. Iteration 52" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-52-report.md'
check "Iteration 52 correction decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0046-iteration-52-corrections-spoken-band-over-the-chunk-and-drained-player.md && gq -q "ADR-0046" docs/adr/README.md && gq -q "35.33. Iteration 52 correction" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && tree_grep_q -u "Post-test corrections" docs/iteration_reports/inkvault-iteration-52-report.md'
check "Iteration 53 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0047-iteration-53-pause-takes-the-player-spoken-projection-and-row-band-extent.md && gq -q "ADR-0047" docs/adr/README.md && gq -q "35.34. Iteration 53" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/adr/0048-iteration-53-corrections-resume-at-position-and-the-row-the-band-covers.md && gq -q "ADR-0048" docs/adr/README.md && gq -q "35.35. Iteration 53 (second pass)" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/adr/0049-iteration-53-third-pass-an-mpeg-audio-stream-is-cut-at-a-frame-boundary.md && gq -q "ADR-0049" docs/adr/README.md && gq -q "35.36. Iteration 53 (third pass)" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-53-report.md'

# Iteration 54: a query edit highlights without moving the viewport, the steppers clamp with the
# `Find` control as the only wrapper, the bar has two widths off one column template, a regex
# replacement expands its captures, and the regex toggle carries the syntax-error state. These are
# source-level structural guards; the Cargo tests named in each guard remain authoritative.
check "Iteration 54 a regex error is a state of the toggle, never text in the bar" bash -c 'gq -Fq "pub reported_error: Option<String>," crates/app/src/models/find_state.rs && python3 -S - <<"PY54B"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
render = body("render_find_panel")
assert "Regex:" not in render, "a parser message must never be laid into the bar"
assert "regex_error" in render, "the toggle carries the error state"
assert "Hsla::from(ERROR)" in render, "an uncompilable pattern turns the regex toggle red"
apply = body("apply_find_result")
assert "format!(\"Regex: {}\"" in apply, "the message goes to the transient notice"
assert "self.find.reported_error" in apply, "and fires once per distinct message"
PY54B'
check "Iteration 54 a regex replacement expands its captures and literal mode does not" bash -c 'gq -Fq "pub fn build_find_regex(query: &str, options: FindOptions) -> Result<Regex, String>" crates/app/src/find_in_file.rs && gq -Fq "pub fn expand_replacement(" crates/app/src/find_in_file.rs && gq -Fq "pub fn replacement_edits(" crates/app/src/find_in_file.rs && gq -Fq "fn regex_replacement_substitutes_capture_groups()" crates/app/src/find_in_file.rs && gq -Fq "fn regex_replacement_handles_nested_and_named_groups()" crates/app/src/find_in_file.rs && gq -Fq "fn literal_replacement_keeps_the_dollar_signs_the_writer_typed()" crates/app/src/find_in_file.rs && gq -Fq "fn a_range_the_regex_does_not_reproduce_falls_back_to_the_literal_template()" crates/app/src/find_in_file.rs && gq -Fq "fn whole_word_filtering_does_not_shift_the_expansion()" crates/app/src/find_in_file.rs && python3 -S - <<"PY54C"
from pathlib import Path
source = Path("crates/app/src/find_in_file.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    ends = [source.find(sep, start + 1) for sep in ("\nfn ", "\npub fn ", "\n#[cfg(test)]")]
    return source[start:min(end for end in ends if end != -1)]
expand = body("expand_replacement")
assert "captures_at(source, range.start.0)" in expand, "the match is re-taken at the range start"
assert "captures.expand(template, &mut expanded)" in expand, "the template is expanded by the regex crate"
assert "found.start() != range.start.0" in expand and "found.end() != range.end.0" in expand, "expansion is gated on the re-taken match spanning exactly the range"
assert expand.count("return template.to_owned();") >= 3, "every refusal falls back to the literal template"
matcher = body("find_matches")
assert "build_find_regex(query, options)" in matcher, "the matcher and the replacer share one builder"
edits = body("replacement_edits")
assert "if !options.regex {" in edits, "literal mode must never touch the template"
PY54C'
check "Iteration 54 the steppers clamp, Find only re-finds, and Replace stays put" bash -c 'gq -Fq "const FIND_END_OF_MATCHES_NOTICE" crates/app/src/ui/window && gq -Fq "const FIND_START_OF_MATCHES_NOTICE" crates/app/src/ui/window && gq -Fq "const FIND_NO_MORE_BELOW" crates/app/src/ui/window && gq -Fq "const FIND_NO_MORE_ABOVE" crates/app/src/ui/window && python3 -S - <<"PY54D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
step = body("navigate_find_match")
# An edge is information about this search, so it is raised on the bar own strip and not as an
# error: the second argument is `false`.
assert "self.show_find_event(" in step, "the stepper must say it stopped"
assert "FIND_END_OF_MATCHES_NOTICE" in step and "FIND_START_OF_MATCHES_NOTICE" in step
assert "false," in step, "running out of matches is not an error"
assert "% len" not in step, "an unnamed stepper must never wrap"
reveal = body("reveal_find_match")
# Iteration 93 item 10 superseded "Find only re-finds": the control now means "the next match below
# where I am looking", which is the gesture a reader pressing a search button expects, and it wraps
# with a message rather than going silent. What must survive is that this control is not a stepper:
# the choice belongs to the pure, tested `find_next_below`, not to a step count, and the arrows keep
# their clamp (above).
assert "find_next_below(" in reveal, "the choice belongs to the pure helper, not to a step count"
assert "self.find.active_index = target.index;" in reveal, "and only its answer moves the index"
assert "target.wrapped" in reveal and "FIND_WRAPPED_NOTICE" in reveal, "a wrap is said out loud"
assert "self.show_find_event(" in reveal, "on the find readout, not as a window-wide toast"
assert "% len" not in reveal, "the wrap is the helper answer, never a modulo in the control"
assert "show_notice(" not in reveal
replace_step = body("replace_active_find_match_and_navigate")
assert "self.show_find_event(" in replace_step, "replace-and-step says it stopped too"
assert "FIND_NO_MORE_BELOW" in replace_step and "FIND_NO_MORE_ABOVE" in replace_step
assert "false," in replace_step, "and it is not an error either"
assert "% len" not in replace_step, "replace-and-step must never wrap"
replace_one = body("replace_active_find_match")
# Replace neither scrolls nor advances: the writer is looking at the match they are replacing, and
# the arrows are the only controls that step.
assert "anchor_on_result = false" in replace_one, "Replace leaves the viewport alone"
assert "reveal_on_result = false" in replace_one, "and does not scroll to what it just replaced"
assert "show_find_event(summary" in replace_one, "Replace reports the edit on the strip"
anchor = body("resolve_find_reveal_anchor")
assert "% len" not in anchor, "resolving an offset must not wrap either"
assert "unwrap_or(last)" in anchor and "unwrap_or(0)" in anchor, "each arm stays at the edge it ran into"
PY54D'
check "Iteration 54 the rows keep one column template for both, on the iteration-80 bottom panel" bash -c 'gq -Fq "const FIND_BAR_COLUMNS: [f32; 7] = [" crates/app/src/ui/window && gq -Fq "const FIND_BAR_FIELD_COLUMN: usize = 1;" crates/app/src/ui/window && gq -Fq "const FIND_BAR_ALL_WIDTH: f32 = FIND_BAR_COLUMNS[5] + FIND_BAR_GAP + FIND_BAR_COLUMNS[6];" crates/app/src/ui/window && gq -Fq "fn find_bar_columns_leave_a_usable_field_width_on_both_rows()" crates/app/src/ui/window && python3 -S - <<"PY54F"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
render = body("render_find_panel")
assert "FIND_BAR_COLUMNS[2]" in render, "the action column is read back from the template"
assert "FIND_BAR_OPTIONS_WIDTH * zoom" in render, "the option column is one fixed width on both rows"
assert "FIND_BAR_ALL_WIDTH * zoom" in render, "All spans the query row last two columns"
# Iteration 80 item 8 moved the bar into the window column as a bottom panel, which retired the
# two-width model: a panel that spans the window has no width left to toggle. What must survive is
# the column template the two rows share, and the panel being *composition* rather than overlay.
assert "width_strip" not in render and "find-width-toggle" not in render, "the width strip retired with the width model"
assert "FindBarWidth" not in render, "no width state is left to read"
# Iteration 93 item 11 moved the counter and the search messages to the status bar
# (`find_status_readout`), so the panel is the rows again and pays no column of its width for a
# readout. The template the two rows share is what this guard is about.
assert ".id(\"find-panel\")" in render, "the panel is the surface the two rows live on"
assert ".id(\"find-count\")" not in render, "the counter is no longer a block beside the rows"
readout = body("find_status_readout")
assert "FIND_COUNT_ALPHA" in readout and "FIND_EVENT_ALPHA" in readout, "the counter is a pale readout, not a control"
assert "self.find.open" in readout, "and the readout exists only while the bar is open"
# Composition, not overlay: the panel is a border-top row of the window column, so it pushes the
# content up instead of floating over it. The chain is pinned whole rather than as a bare "no
# absolute", which would be vacuous across the file.
panel_chain = """.id("find-panel")
            .w_full()
            .flex_none()
            .p(gap)
            .bg(BG_TAB)
            .border_t_1()
            .border_color(BORDER)"""
assert panel_chain in render, "the panel is a full-width composition row with a top border"
assert ".child(rows)" in render, "the panel carries the rows"
assert ".child(counter)" not in render, "and no readout column: that is the job of the status bar now"
# Both rows must resolve the field the same way: a percentage width would make the field the row and
# the fixed columns would then shrink alongside it, drifting `replace down` off `down`.
assert ".flex_1()\n            .min_w(rems(0.0 / 16.0))\n            .px_2()" in body("render_find_field"), "the field takes the leftover width, not 100 percent"
assert render.count(".flex_none()") >= 9, "the fixed columns must not shrink"
PY54F'
check "Iteration 54 the mode toggles are smaller than the action controls" bash -c 'gq -Fq "const FIND_BAR_OPTION_SIZE: f32 = 20.0;" crates/app/src/ui/window && gq -Fq "const FIND_BAR_CONTROL_SIZE: f32 = 28.0;" crates/app/src/ui/window && python3 -S - <<"PY54M"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
render = body("render_find_panel")
# The steppers and the close button are what the pointer travels to while searching; the mode
# toggles are set once. The two sizes are separate constants so the split survives a restyle.
assert "let option_size = FIND_BAR_OPTION_SIZE;" in render
assert "let control_size = FIND_BAR_CONTROL_SIZE;" in render
assert ".size(px(option_size * zoom))" in render
assert ".size(px(control_size * zoom))" in render
# The option column has to be one width on both rows even though the rows carry different toggles.
assert "w(px(FIND_BAR_OPTIONS_WIDTH * zoom))" in render
PY54M'
check "Iteration 54 a wrapped match is one outline per visual row" bash -c 'gq -Fq "fn match_row_segments(" crates/app/src/ui/window && gq -Fq "fn a_match_is_split_into_one_segment_per_visual_row()" crates/app/src/ui/window && gq -Fq "fn a_rows_visible_text_never_contains_a_line_ending()" crates/app/src/ui/window && python3 -S - <<"PY54J"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
segments = body("match_row_segments")
# The last byte of the range, not its end, decides the closing row: a range that stops exactly on a
# wrap boundary must not open the row below it.
assert "end - 1" in segments, "the closing row comes from the range last byte"
assert "wrapped_row_index" in segments, "the row split follows the paint boundary convention"
rects = body("range_row_rects")
assert "match_row_segments" in rects, "the rects are resolved from the one row split"
assert "wrap_boundaries()" in rects, "the rows come from the shaped layout, which is the only place they exist"
# The range is in the layout OWN byte space, and there is no line start to rebase on: a row is one
# source line, and a row visible text never contains a line ending. The rebase that used to be here
# implied a row spanning several source lines and read its line start out of a string the caller
# passed -- which is the wrong answer on a row shaped as two layouts, the marker and the text after
# it. Rebasing is the overlay job now, from the layout own offset.
assert "line_start_for_offset" not in rects, "the range is already in the layout byte space"
assert "match_row_segments(&boundaries, line.len, range.clone())" in rects, "the range is handed over unchanged"
assert "caret_position_for_index" in rects, "the row top is the row own y, not the block top plus a count"
# A wrapped row paints from the layout left edge, but a **segment** inside the row starts at its
# unwrapped x minus the row own unwrapped start (iteration 86 moved the paint layer to that
# convention). A match that begins mid-row is a segment: pinning it to `bounds.left()` put the find
# outline at the start of the row instead of over the text.
assert "Point::new(bounds.left() + (x0 - row_x), top)" in rects, (
    "each segment starts at its row-relative x, not at the row absolute unwrapped x"
)
assert "row_x" in rects, "the row own start is the rebase"
assert "bounds.left() + x0" not in rects, "the unwrapped x of the segment is not its painted x"
assert "size((x1 - x0)" in rects, "the width is the two glyph x values difference"
PY54J'
# Iteration 93 item 11 superseded the cross-fade: the message and the counter moved to the status
# bar, where a strip of readouts sits side by side and there is no second layer to fade against. The
# message now simply holds the slot for its lifetime. The structure of the old rule that survives is
# the important half: a find-local message is reported on the find readout, never as a window-wide
# toast over the note, and it clears itself from the frame tick with no dismissal step.
check "Iteration 93 a find message holds the status readout for three seconds and then clears itself" bash -c 'gq -Fq "pub struct FindEvent {" crates/app/src/models/find_state.rs && gq -Fq "pub event: Option<FindEvent>," crates/app/src/models/find_state.rs && gq -Fq "pub use find_state::{FindEvent, FindField, FindOptions, FindRevealAnchor, FindState};" crates/app/src/models/mod.rs && gq -Fq "const FIND_EVENT_TTL: Duration = Duration::from_secs(3);" crates/app/src/ui/window && gq -Fq "fn show_find_event(&mut self, message: impl Into<String>, is_error: bool)" crates/app/src/ui/window && ! gq -q "event_fade" crates/app/src/ui/window && ! gq -q "FIND_EVENT_FADE" crates/app/src/ui/window && python3 -S - <<"PY54K"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
# A regex error and a stepper that hit an edge are both *about this search*, so they belong on the
# readout rather than in the window-wide notice that drops a toast over the note.
for name in ("apply_find_result", "navigate_find_match", "replace_active_find_match_and_navigate", "replace_all_find_matches"):
    assert "show_find_event(" in body(name), name + " must report on the find readout"
assert "show_notice(" not in body("apply_find_result"), "a regex error is no longer a window-wide toast"
# A replacement reports itself in characters and does not go to the window notice either: the
# matched text is gone by the time the message is read, so its length is the only evidence left.
assert "replacement_summary(" in body("apply_find_replacement"), "a replacement is summarised in characters"
assert "show_notice(" not in body("apply_find_replacement"), "a failed replacement is a find-local message"
# The message holds the readout for its lifetime and then the counter comes back on its own: the
# expiry lives in the same frame tick that already drives the caret blink, so there is no dismissal
# step, no timer of its own and no fade state to step.
tick = body("tick")
assert "self.find.event = None;" in tick, "an expired find event clears itself"
assert "expires_at <= Instant::now()" in tick, "the expiry is time-based, not a dismissal step"
assert "self.find.event_fade" not in tick, "there is no fade state left to step"
assert "self.next_caret_toggle = Instant::now() + CARET_BLINK;" in tick, "the event shares the frame tick"
# The readout is where it is painted: the message while it is alive, the counter otherwise.
readout = body("find_status_readout")
assert "self.find.event" in readout and "find_count_label(" in readout, "the message and the counter share the slot"
PY54K'
check "Iteration 94 the find caret is painted inside a zero-width slot and never moves the text" bash -c 'python3 -S - <<"PY54L"
from pathlib import Path
source = __import__("window_source").text()
start = source.index("fn render_find_field(")
seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
ends = [source.find(sep, start + 1) for sep in seps]
field = source[start:min(end for end in ends if end != -1)]
# The guard that stood here from iteration 54 asserted the opposite of what iteration 94 needs: that
# the caret slot had a *fixed width in flow*. That width was the defect -- the run after the caret
# was always one pixel right of where it belonged, and every glyph stepped sideways as the caret
# crossed it. The slot is now zero-width with the bar painted absolutely inside it, which is the
# shape the app four other single-line fields already use. What must not come back is a caret that
# occupies layout space in any form.
assert "caret_slot(" in field, "the caret is the shared zero-width slot (ADR-0208)"
assert "rems(1.0 / 16.0)" not in field, "and no fixed-width slot may replace it"
assert field.index("caret_slot(") < field.index("if empty { placeholder } else { &tail }"), "the slot precedes the placeholder"
PY54L'
check "Iteration 54 the find bar has its own outlined match colour role" bash -c 'gq -Fq "SearchMatchOutline," crates/app/src/theme/mod.rs && gq -Fq "pub search_match_outline: Rgba," crates/app/src/theme/model.rs && gq -Fq "pub const SEARCH_MATCH_OUTLINE" crates/app/src/ui/shell.rs && gq -Fq "pub find_matches: Arc<[Range<SourceOffset>]>," crates/app/src/ui/editor_block.rs && gq -Fq "pub find_match_ranges: Vec<Range<usize>>," crates/app/src/ui/editor_block.rs && gq -Fq "pub active_find_match: Option<Range<usize>>," crates/app/src/ui/editor_block.rs && gq -Fq "const FIND_MATCH_OUTLINE_WIDTH: f32 = 1.0;" crates/app/src/ui/window && gq -Fq "const FIND_MATCH_CORNER_RADIUS: f32 = 1.5;" crates/app/src/ui/window && python3 -S - <<"PY54G"
from pathlib import Path
block = Path("crates/app/src/ui/editor_block.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
# The find bar set is outlined and the other two sets are filled, so they must not be one field: the
# Read Aloud chunk is appended to `search_matches` for the duration of playback, and sharing the
# field would have taken its fill away whenever the find bar was open.
assert "find_matches: find_matches.clone()," in window, "the find bar set reaches the decorations"
assert "search_matches: search_matches.clone()," in window
assert "find_matches.as_ref()," in window, "a match-only row must still be prepared dynamically"
assert "find_match_ranges.extend(" in block, "the outlined ranges are collected across the row runs"
# An outline is a quad, not a highlight: `HighlightStyle` has no border field.
assert "outline(" in window and "BorderStyle::default()" in window
assert ".border_widths(Edges::all(px(FIND_MATCH_OUTLINE_WIDTH)))" in window
# Outer stroke: gpui paints a border inside the quad, so an undilated quad shaves the glyphs.
assert "rect.dilate(px(FIND_MATCH_OUTLINE_WIDTH))" in window
PY54G'
check "Iteration 54 a windowless app reopens its main window" bash -c 'gq -Fq "application.on_reopen(bootstrap::reopen_main_window);" crates/app/src/main.rs && gq -Fq "pub fn reopen_main_window(cx: &mut App) {" crates/app/src/bootstrap.rs && gq -Fq "fn open_main_window_with(" crates/app/src/bootstrap.rs && gq -Fq "static DIAGNOSTICS_ENABLED: OnceLock<bool> = OnceLock::new();" crates/app/src/bootstrap.rs && python3 -S - <<"PY54N"
from pathlib import Path
source = Path("crates/app/src/bootstrap.rs").read_text(encoding="utf-8")
start = source.index("pub fn reopen_main_window(")
reopen = source[start:start + source[start:].index("\n}")]
# The platform promises "no windows", but opening a second copy of the main window is the one
# failure this handler can cause, and the promise is the backend own.
assert "if !cx.windows().is_empty() {" in reopen, "a reopen must not duplicate an open window"
assert "return;" in reopen
# The reopened window goes through the same path a cold start uses, so it re-acquires the vault
# instance lock the closed window dropped rather than inventing a second way to open a vault. The
# settings are loaded once, named, and handed to the shared path -- iteration 94 also gives the
# language layer a look at them first, which is why the call no longer inlines `load_settings()`.
assert "let settings = load_settings();" in reopen, reopen
assert "open_main_window_with(settings, diagnostics_enabled(), false, cx)" in reopen, reopen
assert reopen.index("let settings = load_settings();") < reopen.index("open_main_window_with("), (
    "the settings are read before the window is opened"
)
launch = source[source.index("pub fn launch("):]
assert "open_main_window_with(" in launch, "the cold start shares the reopen path"
assert "let _ = DIAGNOSTICS_ENABLED.set(options.diagnostics);" in launch
PY54N'
check "Iteration 54 the active find match has its own colour role under the selection" bash -c 'gq -Fq "ActiveSearchMatchBackground," crates/app/src/theme/mod.rs && gq -Fq "pub active_search_match_background: Rgba," crates/app/src/theme/model.rs && gq -Fq "pub const ACTIVE_SEARCH_MATCH_BG" crates/app/src/ui/shell.rs && gq -Fq "pub active_search_match: Option<Range<SourceOffset>>," crates/app/src/ui/editor_block.rs && gq -Fq "DecorationKind::ActiveSearchMatch" crates/app/src/ui/editor_block.rs && python3 -S - <<"PY54E"
from pathlib import Path
source = Path("crates/app/src/ui/editor_block.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    ends = [source.find(sep, start + 1) for sep in ("\nfn ", "\npub fn ", "\n#[cfg(test)]")]
    return source[start:min(end for end in ends if end != -1)]
# Iteration 86 moved every reader decoration out of the shaped run set and into `paint`, so the
# ranking is no longer two `Hsla` lookups inside one composition helper -- it is the order of the
# pushes, where later is painted over earlier. Asserting the three positions makes a reordered push
# fail, which a presence check would not.
layers = body("prepare_with_document_language")
plain = layers.index("DecorationKind::SearchMatch")
active = layers.index("DecorationKind::ActiveSearchMatch")
selection = layers.index("DecorationKind::Selection")
assert plain < active, "the active match outranks the plain match colour"
assert active < selection, "the selection still outranks the active match"
# The ordering is only visible if each of the three is a different colour, so the palette keeps its
# own arm for each and none of them borrows another. The arms are pinned whole rather than counted
# by token: `ACTIVE_SEARCH_MATCH_BG` contains `SEARCH_MATCH_BG`, so a substring count cannot tell
# the two roles apart and would pass on a palette that lost the plain one.
palette = body("decoration_background")
assert "DecorationKind::SearchMatch => SEARCH_MATCH_BG.into()," in palette, "the plain match arm"
assert "DecorationKind::ActiveSearchMatch => ACTIVE_SEARCH_MATCH_BG.into()," in palette, (
    "the active match arm"
)
assert "DecorationKind::Selection => EDITOR_SELECTION_BG.into()," in palette, "the selection arm"
window = __import__("window_source").text()
assert "let active_search_match = if find_ranges_live {" in window, "only the find bar owns a current match"
PY54E'
check "Iteration 54 the find-bar icons are declared and registered (the two width glyphs retired in iteration 80)" bash -c 'gq -Fq "pub const FIND_REPLACE_TOGGLE: &str = \"icons/find-replace-toggle.svg\";" crates/app/src/ui/icons.rs && gq -Fq "pub const FIND_REPLACE_UP: &str = \"icons/find-replace-up.svg\";" crates/app/src/ui/icons.rs && gq -Fq "pub const FIND_REPLACE_DOWN: &str = \"icons/find-replace-down.svg\";" crates/app/src/ui/icons.rs && gq -Fq "icons/find-replace-toggle.svg" crates/app/src/assets.rs && gq -Fq "icons/find-replace-up.svg" crates/app/src/assets.rs && gq -Fq "icons/find-replace-down.svg" crates/app/src/assets.rs && test ! -e crates/app/assets/icons/find-widen.svg && test ! -e crates/app/assets/icons/find-narrow.svg && for icon in find-replace-toggle find-replace-up find-replace-down; do test -f "crates/app/assets/icons/$icon.svg" || exit 1; done'
check "Iteration 54 the regex syntax is shaded and an escape protects what follows" bash -c 'gq -Fq "const FIND_REGEX_METACHARACTERS: &[char]" crates/app/src/ui/window && gq -Fq "fn find_regex_shaded_ranges(text: &str) -> Vec<Range<usize>>" crates/app/src/ui/window && gq -Fq "fn find_field_text_run(text: &str, shade_pattern_syntax: bool) -> StyledText" crates/app/src/ui/window && gq -Fq "fn find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape()" crates/app/src/ui/window && python3 -S - <<"PY54H"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
shaded = body("find_regex_shaded_ranges")
assert "char_indices()" in shaded, "the scan must be over characters, not bytes"
assert "ch.len_utf8()" in shaded, "a multi-byte character must not be split"
# The set is the whole pattern syntax, not just the brackets: `^.[]()` all read as syntax.
# `chr(39)` and not an apostrophe: a literal one anywhere in the body closes the `bash -c` string.
quote = chr(39)
metacharacters = source[source.index("const FIND_REGEX_METACHARACTERS"):]
metacharacters = metacharacters[:metacharacters.index("];")]
for character in ("^", "$", ".", "*", "+", "?", "(", ")", "[", "]", "{", "}", "|"):
    assert quote + character + quote in metacharacters, character + " is part of the pattern syntax"
# An escape is the one piece of regex syntax that can be recognised without parsing the pattern:
# it always consumes exactly the next character. Group matching would need a parser, and a
# half-finished group would make the shading flicker between two keystrokes.
# The needle is built from code points: a literal quote here would close the shell quoting of this
# guard and turn the rest of the body into shell words.
backslash = "if ch == " + chr(39) + chr(92) + chr(92) + chr(39)
assert backslash in shaded, "a backslash is syntax"
assert "characters.next();" in shaded, "and it consumes the character it protects"
run = body("find_field_text_run")
assert "with_highlights(highlights)" in run, "one shaped run, not one element per character"
assert "shade_pattern_syntax" in run, "shading is opt-in"
field = body("render_find_field")
assert "self.find.options.regex" in field, "the syntax is shaded only while regex is on"
PY54H'
check "Iteration 54 the pattern anchors to the start and end of every line" bash -c 'gq -Fq "fn regex_anchors_match_the_start_and_end_of_every_line()" crates/app/src/find_in_file.rs && gq -Fq "fn a_dot_does_not_match_the_line_ending()" crates/app/src/find_in_file.rs && python3 -S - <<"PY54O"
from pathlib import Path
source = Path("crates/app/src/find_in_file.rs").read_text(encoding="utf-8")
start = source.index("pub fn build_find_regex(")
seps = ("\nfn ", "\npub fn ", "\n#[cfg(test)]")
ends = [source.find(sep, start + 1) for sep in seps]
builder = source[start:min(end for end in ends if end != -1)]
# Without `multi_line` the crate anchors `^` and `$` to the ends of the *haystack*, so `^word` typed
# after a newline matched nothing at all and the regex toggle looked broken rather than strict.
assert ".multi_line(true)" in builder, "^ and $ are line anchors"
# `.` still stops at a line ending, so `.*` is a line pattern rather than the whole note. Turning
# this on would make the query match text the writer cannot see on one screen.
assert "dot_matches_new_line" not in builder, "a dot must not swallow the line ending"
# The document source is normalised to `\n` on load, so there is no `\r` for CRLF mode to disagree
# about; enabling it would be a flag that changes nothing.
assert "crlf" not in builder, "no CRLF mode: the source has no carriage returns"
assert "case_insensitive(!options.case_sensitive)" in builder, "the case toggle still owns its flag"
PY54O'
check "Iteration 54 architecture decision handbook amendment and report are bundled" bash -c 'test -f docs/adr/0050-iteration-54-find-bar-navigation-width-and-regex-replacement.md && gq -q "ADR-0050" docs/adr/README.md && gq -q "35.37. Iteration 54" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-54-report.md'
check "Iteration 54 correction decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0051-iteration-54-correction-the-tab-lock-row-names-the-state-in-both-halves.md && gq -q "ADR-0051" docs/adr/README.md && gq -q "35.38. Iteration 54 correction" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && gq -Fq "if locked { tr(\"Locked\") } else { tr(\"Unlocked\") }" crates/app/src/ui/window && test -f docs/iteration_reports/inkvault-iteration-54-report.md'
check "Iteration 54 second pass decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0052-iteration-54-second-pass-the-find-bar-is-a-grid-and-a-match-is-an-outline.md && tree_grep_q -u "Supersedes: three rules from" docs/adr/0052-iteration-54-second-pass-the-find-bar-is-a-grid-and-a-match-is-an-outline.md && gq -q "ADR-0052" docs/adr/README.md && gq -q "35.39. Iteration 54 (second pass)" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-54-report.md && test -f docs/working/inkvault-iteration-54-worklog.md'
check "Iteration 54 third pass decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0053-iteration-54-third-pass-the-strip-reads-from-the-left-and-a-match-outline-covers-every-row.md && tree_grep_q -u "Supersedes: five rules from" docs/adr/0053-iteration-54-third-pass-the-strip-reads-from-the-left-and-a-match-outline-covers-every-row.md && gq -q "ADR-0053" docs/adr/README.md && gq -q "35.40. Iteration 54 (third pass)" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-54-report.md && test -f docs/working/inkvault-iteration-54-worklog.md'

# Iteration 55: the mode rail becomes a horizontal strip inside a full-width bottom bar, the vault
# selector moves to the top-left chrome, the tab strip belongs to the editor column, and the palette
# answers a short query and a file-name match differently. These are source-level structural guards;
# the Cargo tests named in each guard remain authoritative.
check "Iteration 55 the mode rail is a horizontal strip inside the full-width bottom bar" bash -c 'gq -q "const STATUS_BAR_HEIGHT: f32 = 28.0;" crates/app/src/ui/window && gq -q "const RAIL_BUTTON_SIZE: f32 = 22.0;" crates/app/src/ui/window && gq -q "const RAIL_ICON_SIZE: f32 = 14.0;" crates/app/src/ui/window && ! gq -q "RAIL_WIDTH" crates/app/src/ui/window && python3 -S - <<"PY55D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
rail = body("render_activity_rail")
# A row of controls on one line. The vertical rail was a column, and a leftover `flex_col` here would
# stack the modes instead of ordering them left to right.
assert ".flex_col()" not in rail, rail
assert ".flex()" in rail and ".items_center()" in rail, "one line of controls, centred on the bar"
# The rail paints no ground of its own. As a column it owned one -- the sidebar colour, through a
# rail-background token -- and the bar around it is the surface colour, so the bottom edge of the
# window read as two surfaces with a black rectangle under the icons. The bar owns the ground now and
# the strip is a transparent child of it. Asserting the absence of the token from the rail is the
# point: absence from the whole file would also be satisfied by a rail that repainted the colour of
# the bar itself.
assert "bg(BG_RAIL)" not in rail, "the rail is transparent; the bar owns the ground"
assert "bg(BG_TAB)" not in rail, "and it does not repaint the ground of the bar itself"
assert ".bg(" not in rail.replace("bg(BORDER.with_alpha(RAIL_SECTION_DIVIDER_ALPHA))", ""), (
    "the section rule is the only thing in the rail that paints"
)
# One builder carries the geometry for every entry, so the rail cannot drift entry by entry.
button = body("rail_button")
assert "rems(RAIL_BUTTON_SIZE / 16.0)" in button
assert ".flex_none()" in button, "a size that is a design decision is not a shrink candidate"
assert "if active { ACCENT } else { ICON_MUTED }" in button, "the active treatment is unchanged"
assert "border_l_1()" in button, "a horizontal rail inserts to the left"
assert "border_t_1()" not in button, "a top border would draw a line across the bar"
PY55D'
check "Iteration 55 the bottom bar is a sibling of the body row and the rail leads it" bash -c 'python3 -S - <<"PY55E"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
status = body("render_status")
assert status.index("let rail = self.render_activity_rail(cx);") < status.index("let readouts =")
assert ".child(rail)" in status
# The bar is where the ground lives now, which is what makes the transparency of the rail legible:
# one strip, one colour, across the whole width of the window.
assert ".bg(BG_TAB)" in status, "the bar owns the ground the rail used to paint"
# The root: the body row holds the sidebar, the editor column and the right pane, and the bar is a
# later child of the root, so it spans the window and the side surfaces stop at its top edge. It used
# to be the editor column last child, which is why it stopped where the sidebar did.
# The slice is the tail of `render` alone: `render` is the last method in the impl, so it runs from
# the root expression to the impl closing brace. Slicing to the next top-level `fn` instead would
# reach the free functions and the test module, and `bg(BG_SIDEBAR)` is a legitimate string there.
tail = source[source.index("let quick_open ="):]
assembly = tail[: tail.index("\nfn ")]
assembly = assembly[: assembly.rindex("\n    }") + len("\n    }")]
bar = "when_some(status, |root, status| root.child(status))"
assert bar in assembly
assert assembly.index("when_some(sidebar, |body, sidebar| body.child(sidebar))") < assembly.index(bar)
assert assembly.index("when_some(right_pane, |body, pane| body.child(pane))") < assembly.index(bar)
assert "when_some(tabbar, |column, tabbar| column.child(tabbar))" in assembly, "the tab strip belongs to the editor column"
assert "bg(BG_SIDEBAR)" not in assembly, "the tab strip no longer stands in for the sidebar width"
PY55E'
check "Iteration 55 the search rail entry opens the command palette" bash -c 'python3 -S - <<"PY55F"
from pathlib import Path
source = __import__("window_source").text()
keymap = Path("crates/app/src/keymap.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
search = body("rail_search_button")
assert "on_quick_open(&QuickOpen" in search, "the palette is what a search entry point means"
assert "activate_global_search" not in search, "the sidebar panel is not what this button opens"
# The panel keeps its own entry points, so the button moving did not make it unreachable.
assert "fn activate_global_search" in source
# With the paren. `fn on_search_all` alone is also satisfied by `fn on_search_all_modes`, which is a
# different command bound to a different key, and the probe found exactly that: the mutation renamed
# this handler and the assertion was still happy.
assert "fn on_search_all(" in source
assert "KeyBinding::new(\"cmd-shift-f\", SearchAll, None)" in keymap
PY55F'
check "Iteration 55 the command palette shows a busy glyph while a query is outstanding" bash -c 'python3 -S - <<"PY55G"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
spotlight = body("render_spotlight")
# Comments are stripped and the body is flattened before matching, because the assertions below pin
# whole constructs and the file explains each of them in a comment sitting inside the construct.
def flat_code(text):
    lines = [line for line in text.splitlines() if not line.strip().startswith("//")]
    return " ".join(" ".join(lines).split())
busy = flat_code(spotlight)
# Two uses of the flag, and both are asserted as constructs rather than counted. A bare count is
# satisfied by any two mentions, and this file mentions the flag in a comment and in the tick pump --
# which is how the probe walked a mutation through the old `count(...) >= 2`.
#
# Iteration 81 (item 7) made the glyph answer `search_is_busy()` rather than `search_in_flight`: the
# spinner means "the answer is still incomplete", which is also true while a dispatch is pending in
# the debounce window and while the typed query is not the one the last dispatch carried.
assert ".when(search_busy, |input| input.pr(rems(20.0 / 16.0)))" in busy, (
    "the field reserves room for the glyph only while it is there"
)
assert "let search_busy = self.search_is_busy();" in busy, (
    "the glyph answers the one busy predicate, not the in-flight flag"
)
# The glyph is a child of the field and is emitted after the query text, so it paints above it.
assert (
    ".when(search_busy, |input| { input.child( div() .absolute() "
    ".right(rems(6.0 / 16.0))" in busy
), "the glyph is emitted by the field, conditionally, on top of the query text"
assert ".child(loading_spinner_glyph())" in busy
# The glyph is a function of the wall clock, so the frame pump has to turn it -- and it has to turn
# for the palette too, which is exactly the exclusion that made a slow query look like a hang. The
# whole gate is asserted, not the `changed = true;` that a dozen other blocks in `tick` also carry:
# the rule is *which* surfaces the pump covers, and *which* predicate demands the frame.
tick = body("tick")
pump = (
    "if self.search_is_busy()\n"
    "            && matches!(self.search.mode, SearchMode::Global | SearchMode::Spotlight)\n"
    "        {\n"
    "            changed = true;\n"
    "        }"
)
assert pump in tick, "the pump turns the glyph for both surfaces that show it"
PY55G'
check "Iteration 55 the palette does not ask the indexed search below three characters" bash -c 'gq -q "const SEARCH_MIN_INDEXED_QUERY_CHARS: usize = 3;" crates/app/src/ui/window && python3 -S - <<"PY55H"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
dispatch = body("pending_search_dispatch")
# The floor is inside the palette arm, after the current-file scope and the empty query have both
# returned, so neither of those is gated by it -- the current-file scan is local and already instant.
spotlight = dispatch.index("SearchMode::Spotlight => {")
arm = dispatch[spotlight:dispatch.index("SearchMode::None => None,")]
floor = "if self.search.query.trim().chars().count() < SEARCH_MIN_INDEXED_QUERY_CHARS {"
assert floor in arm, "the floor is the palette rule"
global_arm = dispatch[dispatch.index("SearchMode::Global =>"):spotlight]
assert "SEARCH_MIN_INDEXED_QUERY_CHARS" not in global_arm, "the sidebar panel keeps its own contract"
# The rows a *longer* query left behind are dropped, and iteration 81 (item 7) moved that drop to the
# one branch that means "nothing to ask": the floor, the empty query and the current-file scope all
# answer None, so the drop cannot be attached to only one of them any more. It is asserted inside that
# branch rather than against the whole caller, because the caller has other `clear` calls.
caller = body("maybe_dispatch_search")
assert "let Some((delay, scope)) = self.pending_search_dispatch() else {" in caller, (
    "the palette asks one place what there is to ask"
)
nothing = caller[caller.index("pending_search_dispatch() else {"):]
nothing = nothing[: nothing.index("};")]
assert "self.search.spotlight_content.clear();" in nothing, (
    "rows a longer query left behind are dropped"
)
assert "SEARCH_MIN_INDEXED_QUERY_CHARS" not in caller, (
    "the floor is stated once, in the answer, not again at the call site"
)
# And the surface says which of the two reasons it is empty for, because a one-character query was
# never sent rather than still being answered. The *definition* is pinned rather than the name: a
# mutation that renames the binding leaves every use site spelling `indexed_query_ready`, so an
# assertion on the name alone survives it -- which is what the probe did.
render = body("render_spotlight")
assert (
    "let indexed_query_ready = query.trim().chars().count() >= SEARCH_MIN_INDEXED_QUERY_CHARS;"
    in render
), "the readiness test of the palette, at its own threshold"
# Both empty states name the reason they are empty for, so a mutation that drops one of the two
# hints is caught by the count rather than by a token that the other one still carries.
assert render.count("let hint = if indexed_query_ready {") == 2, (
    "both empty states name the reason they are empty for"
)
assert "Type at least three characters to search this scope" in render
assert "Type at least three characters to search note content" in render
PY55H'
check "Iteration 55 the palette badge counts the matches a file has, not an ordinal" bash -c 'python3 -S - <<"PY55I"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
row = body("render_spotlight_content_row")
# Comments are stripped first: this file explains the old `3 / 22` badge in a comment right beside the
# new one, and an assertion that could be satisfied by prose is not an assertion about the code.
code = "\n".join(line for line in row.splitlines() if not line.strip().startswith("//"))
# `match_index` and `match_count` are per-file occurrence numbers, so `3 / 22` never meant `file 3 of
# 22` -- but that is what it reads as, and only the search index says otherwise. The count alone is
# also the number that does not change between two rows of the same file.
assert "match_index" not in code, "the ordinal is gone"
assert "match_count" in code
assert "if total == 1 { \"match\" } else { \"matches\" }" in row, "one match is not one matches"
PY55I'
check "Iteration 55 a palette row marks the part of a file name that matched" bash -c 'gq -q "fn spotlight_title_text" crates/app/src/ui/window && gq -q "fn spotlight_highlight_terms" crates/app/src/ui/window && python3 -S - <<"PY55J"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
title = body("spotlight_title_text")
assert "snippet_highlights(title, terms)" in title, "one range finder for a name and for a snippet"
assert "background_color: Some(Hsla::from(SEARCH_MATCH_BG))" in title
assert "StyledText::new(title.to_owned()).with_highlights(highlights)" in title
# The terms come from the effective query: the keyboard-layout remap replaces what was typed and the
# rows were found by the remapped query, so marking the typed text would mark nothing on them.
terms = body("spotlight_highlight_terms")
assert "navigation_layout.unwrap_or(query)" in terms
assert "spotlight_title_text(&title, highlight_terms)" in body("render_spotlight_row")
render = body("render_spotlight")
assert "spotlight_highlight_terms(&query, self.search.spotlight_navigation_layout.as_deref())" in render
PY55J'
check "Iteration 55 the spelling block is resolved before the menu is sized" bash -c 'gq -Fq "spellcheck_suggestions: HashMap<String, Arc<[String]>>," crates/app/src/ui/window && python3 -S - <<"PY55K"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
# The pass answers for the words it flagged, and the menu only ever asks about those, so the lookup is
# a hit and the block is exact on the first paint.
assert "self.spellcheck_suggestions = result" in body("apply_spellcheck_result"), "the pass fills the cache"
request = body("request_context_menu_spelling")
assert ".spellcheck_suggestions" in request, "the menu reads the cache"
assert "suggestion_requests" not in request, "the menu never queues a request"
assert "unwrap_or_default()" in request, "a word the pass could not answer for draws nothing"
# The ranges and the cache are one answer from one pass and are dropped together.
clear = body("clear_spellcheck_pass")
assert "self.spellcheck_ranges = Arc::from([]);" in clear
assert "self.spellcheck_suggestions.clear();" in clear
# The geometry is the answer rather than a guess at it — and since iteration 98 there is no geometry
# to guess: the panel is measured by the anchored element of gpui, so its height is whatever its rows draw.
# The pending allowance (39.0) cannot come back because there is no allowance at all, and neither can
# a per-arm estimate, which is what cut the last row of the tree menu off the window.
assert "fn spelling_block_height" not in source, (
    "the menu measures its panel instead of estimating a block height"
)
menu_start = source.index("fn render_context_menu(")
menu_end = source.index("\n    pub(super) fn ", menu_start)
assert "estimated_height" not in source[menu_start:menu_end], (
    "no arm may carry a hand-written height again"
)
# A rebase moves the ranges and cannot invalidate a cache keyed by the word.
assert "spellcheck_suggestions" not in body("rebase_spellcheck_cache_after_edit")
PY55K'
check "Iteration 55 the bottom bar carries no index readout and its readouts are right-aligned" bash -c 'python3 -S - <<"PY55L"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
status = body("render_status")
# The readouts are right-aligned as one group, so the space to the right of the mode icons stays
# empty. `justify_between` pinned a message to the left edge of the strip -- the first place the eye
# lands after the rail -- and that is the defect this asserts against, not merely the absence of a
# style.
assert ".justify_end()" in status, "the readouts sit together at the right"
assert ".justify_between()" not in status, "nothing is pinned against the rail"
# No indexing readout in the bar at all. The tokens are the ones the removed `let index = ...` block
# used, and the `indexing` one is the flag itself: mentioning it here is the readout coming back.
assert "self.search.indexing" not in status, "indexing is not a permanent readout"
assert "Indexing " not in status
assert ".child(index)" not in status
# The event reports itself once, through the notice channel, instead of parking a permanent message
# on the message line of the bar -- which is a readout, not an event log.
events = body("apply_event")
assert "format!(\"Indexed {indexed}/{total} notes\")" in events
assert "self.show_notice(if failed == 0 {" in events, "the completion is an event, not a readout"
assert "self.app.status_message = Some(if failed == 0 {" not in events
PY55L'
check "Iteration 55 the plugin modes are capped and the surplus lives behind one arrow" bash -c 'gq -q "const MAX_ACTIVITY_RAIL_PLUGIN_MODES: usize = 16;" crates/app/src/ui/window && gq -q "const ACTIVITY_RAIL_INLINE_PLUGIN_MODES: usize = 8;" crates/app/src/ui/window && python3 -S - <<"PY55M"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
split = body("split_activity_rail_plugins")
assert "commands.truncate(MAX_ACTIVITY_RAIL_PLUGIN_MODES);" in split, "the hard cap is applied first"
assert "if commands.len() <= ACTIVITY_RAIL_INLINE_PLUGIN_MODES {" in split, (
    "the whole set stays inline while it fits"
)
assert "commands.split_off(ACTIVITY_RAIL_INLINE_PLUGIN_MODES)" in split, (
    "past the display bound the surplus moves out, in the order the user set"
)
rail = body("render_activity_rail")
assert "split_activity_rail_plugins(plugin_rail_commands)" in rail
assert "if !overflow_plugins.is_empty()" in rail, "an arrow over an empty popup is a dead control"
assert "self.rail_plugin_overflow_button(cx)" in rail
# The popup shows exactly the entries the rail left out, from the same split, so an entry can be in
# the rail or in the popup and never in both and never in neither.
popup = body("render_activity_rail_plugin_overflow")
assert "split_activity_rail_plugins(self.ordered_activity_rail_plugin_commands())" in popup
assert "overflow.chunks(ACTIVITY_RAIL_OVERFLOW_COLUMNS)" in popup
assert "self.rail_plugin_button(" in popup, "the popup entries are the entries of the rail"
assert ".bottom(rems(STATUS_BAR_HEIGHT / 16.0))" in popup, "it hangs off the bar it belongs to"
assert "activity-rail-plugin-overflow-backdrop" in popup, "one pointer sequence dismisses it"
# Only the open bit is state: the contents are derived on every render, so the popup cannot show a
# list the rail has already moved past.
assert "activity_rail_plugin_overflow_open: bool," in source
assert "activity_rail_plugin_overflow: Vec<" not in source, "the popup is derived, not stored"
# Escape closes the topmost surface first, and any plugin entry closes the popup it was launched from.
keydown = body("on_key_down")
assert keydown.index("if self.activity_rail_plugin_overflow_open {") < keydown.index(
    "if self.vault_switcher_open {"
)
assert "this.activity_rail_plugin_overflow_open = false;" in body("rail_plugin_button")
PY55M'
check "Iteration 55 the sidebar expand/collapse control shows the direction it will take" bash -c 'test -f crates/app/assets/icons/expand-all.svg && test -f crates/app/assets/icons/collapse-all.svg && python3 -S - <<"PY55N"
from pathlib import Path
source = __import__("window_source").text()
icons = Path("crates/app/src/ui/icons.rs").read_text(encoding="utf-8")
assets = Path("crates/app/src/assets.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
button = body("collapse_tree_button")
# Outward while there is nothing open to close, inward while there is. The tooltip has always said
# which of the two the click does; the glyph says it too now, which is the part a user reads first.
assert "if any_expanded {" in button
assert "icons::COLLAPSE_ALL" in button and "icons::EXPAND_ALL" in button
# With the comma, because `icons::COLLAPSE` is a prefix of `icons::COLLAPSE_ALL`: the token that has
# to be gone is the fixed single glyph this control used to draw whatever the tree was doing.
assert "icons::COLLAPSE," not in button, "the fixed glyph is the defect this asserts against"
# A pair of chevrons, not the square-with-a-minus that was there: the two files must differ and each
# must draw two paths, or the state is not legible from the glyph.
outward = Path("crates/app/assets/icons/expand-all.svg").read_text(encoding="utf-8")
inward = Path("crates/app/assets/icons/collapse-all.svg").read_text(encoding="utf-8")
assert outward.count("<path") == 2 and inward.count("<path") == 2, "a pair, not one chevron"
assert outward != inward, "the two states draw differently"
# And the new assets resolve through the whitelist, which is the failure that ships a blank control
# instead of an error: `Assets::load` returns `None` and the `Svg` element paints nothing.
assert "icons/expand-all.svg" in assets and "icons/collapse-all.svg" in assets
assert "EXPAND_ALL" in icons and "COLLAPSE_ALL" in icons
PY55N'
check "Iteration 55 the vault switcher name filter is the menu header, not its footer" bash -c 'python3 -S - <<"PY55O"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
switcher = body("render_vault_switcher")
assert "self.render_vault_switcher_search_field(cx)" in switcher
# The field is the first thing in the menu, above the list it filters: a filter under the thing it
# filters is read only after the list has been scanned and rejected.
first = switcher.index("self.render_vault_switcher_search_field(cx)")
assert first < switcher.index("\"vault-switcher-scroll\"")
assert first < switcher.index("\"vault-switcher-open-local\"")
# One field, one definition. The popup must not carry a second copy of the geometry of the input,
# which is what the move-it-back mutation in the probe would otherwise be able to reintroduce
# unnoticed.
assert "\"vault-switcher-search\"" not in switcher, "the field is built by its own method"
field = body("render_vault_switcher_search_field")
assert ".id(\"vault-switcher-search\")" in field
assert ".mb_1()" in field, "the gap belongs below the header, not above it"
assert ".mt_1()" not in field
# Still a real text field, not a label: the platform input handler is installed on it.
assert "ElementInputHandler::new(bounds, input_entity.clone())" in field
PY55O'
check "Iteration 55 the sidebar name filter is a real field over the names on screen" bash -c 'python3 -S - <<"PY55P"
from pathlib import Path
source = __import__("window_source").text()
tree = Path("crates/app/src/ui/file_tree.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
sidebar = body("render_sidebar_panel")
assert "self.render_sidebar_filter(cx)" in sidebar, (
    "the sidebar field is painted by the panel surface, which render_sidebar delegates to"
)
assert "SidebarSurface::FilesTree | SidebarSurface::FlatFiles" in sidebar, (
    "the two file views, and no other sidebar surface"
)
# The field itself is shared: `render_filter_field` is the one builder and the sidebar row delegates
# to it. The delegate is asserted separately, so the sidebar cannot lose its field without a failure
# that names it.
delegate = body("render_sidebar_filter")
# Iteration 87 moved the row height out of the call: it belongs to the control now, because the three
# surfaces that paint this field used to pass two different numbers. The delegate names the target
# and nothing else.
assert "self.render_filter_field(FilterTarget::Sidebar, cx)" in delegate, (
    delegate
)
field = body("render_filter_field")
assert ".id(target.input_id())" in field
assert "ElementInputHandler::new(element_bounds, entity.clone())" in field, (
    "a platform input, not a label with a caret"
)
assert "this.begin_filter_pointer(target, event, window, cx)" in field
assert ".id(target.clear_id())" in field and "this.clear_filter(target, cx)" in field
assert "icons::CLOSE" in field, "a cross on the right is what resets it"
# The input semantics every other field in the shell has: word selection, drag selection, caret
# motion to a character and to an edge, the clipboard, select-all, and a key handler that defers
# printable text to the platform instead of consuming it. One implementation, addressed to one of
# the two fields by `FilterTarget`.
for method in (
    "fn filter_field",
    "fn filter_field_mut",
    "fn active_filter_target",
    "fn focus_filter",
    "fn release_filter_fields",
    "fn begin_filter_pointer",
    "fn update_filter_drag",
    "fn end_filter_drag",
    "fn move_filter_caret",
    "fn move_filter_caret_to_edge",
    "fn replace_filter_text",
    "fn delete_filter_text",
    "fn handle_filter_key",
    "fn copy_filter_selection",
    "fn cut_filter_selection",
    "fn paste_filter_clipboard",
    "fn select_all_filter",
):
    assert method in source, method
assert "fn sidebar_filter_folded" in source, "the two sidebar views still share one fold"
# The word segmenter is the one every other field uses, and it is called from the shared module
# rather than from a window method.
filter_module = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
assert "word_range_utf16(&self.query, caret_utf16)" in filter_module, (
    "the same segmenter every other field uses"
)
# Claiming the keyboard means clearing the others, and the two filter fields are claimed together:
# the loop is what makes "exactly one filter is focused" true by construction rather than by
# remembering to clear the other one. That -- not the dispatch order -- is what keeps a paste from
# landing in a second field.
claim = body("focus_filter")
assert "for candidate in FilterTarget::ALL {" in claim, claim
assert "self.filter_field_mut(candidate).focused = candidate == target;" in claim, claim
assert "self.search.input_focused = false;" in claim
assert "self.find.input_focused = false;" in claim
assert "self.close_vault_switcher(cx);" in claim
release = body("release_filter_fields")
assert "for target in FilterTarget::ALL {" in release, release
assert "self.filter_field_mut(target).focused = false;" in release, release
# ...and every other text surface releases both fields when it takes the keyboard.
assert "self.release_filter_fields();" in body("begin_search_input_pointer")
assert "self.release_filter_fields();" in body("open_find_in_file")
assert "self.release_filter_fields();" in body("open_find_replace")
assert "self.release_filter_fields();" in body("focus_find_field")
assert "this.release_filter_fields();" in body("render_vault_switcher_search_field")
# The editor stops claiming platform input while either filter has it, and the note gives it back on
# a click without discarding the query -- a filter is a view of a list, not a mode.
editor_input = body("editor_accepts_platform_input")
assert "&& !self.sidebar_filter.focused" in editor_input
assert "&& !self.outline_filter.focused" in editor_input
# Every dispatch point resolves the focused field through one function: keys, clipboard, select-all,
# caret and drag. Asserted method by method rather than as a bare count, so a method that forgets
# the fields is named by the failure.
for method in (
    "text_for_range",
    "selected_text_range",
    "marked_text_range",
    "unmark_text",
    "replace_text_in_range",
    "replace_and_mark_text_in_range",
    "bounds_for_range",
    "character_index_for_point",
    "on_key_down",
):
    assert "self.active_filter_target()" in body(method), method
assert "self.handle_filter_key(target, event, cx)" in body("on_key_down"), (
    "the key handler is addressed to the field that owns the keyboard"
)
# The filter narrows what the two views project. It is not a search: the tree keeps the ancestors of
# a match so the match still has a path back to the root, the flat list drops the rows that do not
# match, and nothing here reaches the index or the disk.
tree_view = body("render_tree")
assert "matching_rows_with_manual_order(" in tree_view
assert "let filter = self.sidebar_filter_folded();" in tree_view
flat_view = body("render_flat_files")
# Iteration 65 (ADR-0084): the flat list is a name filter over the *virtual* name it paints, so a
# managed Temporary mirror is found by the name the reader knows rather than by its opaque stem.
assert "flat_node_display_name(&external_entries, node)" in flat_view
assert ".to_lowercase()" in flat_view and ".contains(&filter)" in flat_view
assert "fn matching_rows_with_manual_order" in tree
assert "append_children(&children_by_parent, None, 0, &all_open, &mut projected);" in tree, (
    "the filter sees inside collapsed folders"
)
assert "sidebar_filter" not in body("maybe_dispatch_search"), (
    "a name filter never becomes a search request"
)
PY55P'
check "Iteration 55 the sidebar name filter row is the tab bar's height and its clear control rides inside the field" bash -c 'gq -q "pub const FILTER_ROW_HEIGHT: f32 = 36.0;" crates/app/src/ui/filter_field.rs && gq -q "pub const FILTER_INPUT_HEIGHT: f32 = 26.0;" crates/app/src/ui/filter_field.rs && gq -q "const SIDEBAR_FILTER_CLEAR_RESERVE: f32 =" crates/app/src/ui/window && python3 -S - <<"PY55Q"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
field = body("render_filter_field")
# Iteration 87: the row height belongs to the control, not to the caller, so the builder reads the shared
# constant itself. It is the same number the tab strip above the sidebar is (`window/tests.rs` pins
# the equality), and the field box is still `FILTER_INPUT_HEIGHT` inside it.
assert ".h(rems(FILTER_ROW_HEIGHT / 16.0))" in field, "the row height is the filter control own"
assert ".h(rems(FILTER_INPUT_HEIGHT / 16.0))" in field, "the field box is the shared input height"
assert "row_height: f32" not in field, "the row height is no longer a parameter a caller can vary"
# The row is the tab bar height and draws no rule of its own. The tab strip and this filter are the
# two rows that meet above the sidebar, and a filter row a few pixels shorter leaves a seam where the
# sidebar top edge steps in under the strip; a rule under the row separated the field from the list
# it filters rather than from the chrome above it.
row = field[field.index(".id(target.row_id())"):field.index(".id(target.input_id())")]
assert ".border_b_1()" not in row, "the filter row draws no rule of its own"
assert ".border_color(BORDER)" not in row, "and carries no colour for one"
# The field pads on the left only: its right edge belongs to the clear control, so the field reaches
# the panel edge instead of stopping short for a control that is not there yet.
fstart = field.index(".id(target.input_id())")
fend = field.index(".id(target.text_id())")
assert ".pl_2()" in field[fstart:fend], "the field keeps only its left padding"
assert ".px_2()" not in field[fstart:fend], "its right edge belongs to the clear control"
# The control is painted inside the field and after the input handler, so it is what the pointer
# meets; and it is claimed by the same condition that reserves its slot, so an empty field keeps the
# whole width while the reserved slot is never left behind on its own.
input_at = field.index("ElementInputHandler::new(element_bounds, entity.clone())")
clear_at = field.index(".id(target.clear_id())")
assert input_at < clear_at, "the control is painted after the input handler"
assert ".absolute()" in field[clear_at:clear_at + 260], "painted inside the field, not laid out beside it"
assert ".when(!query.is_empty(), |field| {" in field, "the slot and the control share one condition"
assert ".invisible()" not in field, "an unpainted control still claims layout space"
assert "SIDEBAR_FILTER_CLEAR_RESERVE / 16.0" in field, "the text run gives up the control width"
# The sidebar row names its own target, so the two surfaces cannot end up sharing one field.
sidebar_row = body("render_sidebar_filter")
assert "FilterTarget::Sidebar" in sidebar_row, sidebar_row
PY55Q'
check "Iteration 55 the plugin command chooser is bounded by the window and paints no scrim over the editor" bash -c 'python3 -S - <<"PY55R"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    # `pub(super) fn` is the form the split gave every method that moved out of `mod.rs`;
    # without it the body runs on into the next one.
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
picker = body("render_plugin_command_picker")
# The dialog height bound is the overlay own box, and the overlay padding is what makes that "the
# window less one margin". A fraction of the window (0.85) came out a few pixels shorter than the
# dialog own header plus two command cards, and the last card was clipped.
assert ".max_h(relative(1.0))" in picker, "the dialog may use the whole overlay, less its padding"
assert "relative(0.85)" not in picker, "a fixed fraction of the window is the defect this asserts against"
assert ".p(ui_px(&self.app.settings, 12.0))" in picker, "the margin lives on the overlay, which is the box the bound resolves against"
assert ".mx(px(28.0))" not in picker and ".my(px(24.0))" not in picker, "the dialog carries no margin of its own"
# No fill behind the dialog. A scrim that greys the whole editor hides the note the dialog is asking
# about, and the choice it offers is a choice about that note. The overlay still blocks the pointer,
# which is the part of a modal the user acts on.
assert "rgba(0x00000088)" not in picker, "no scrim is painted over the workspace"
assert ".occlude()" in picker, "the overlay still blocks the pointer"
PY55R'
check "Iteration 55 the chooser is a dialog over a live workspace and owns the keyboard while it is open" bash -c 'gq -q "let shell = if transform_preview_open {" crates/app/src/ui/window && ! gq -q "plugin_command_picker_open" crates/app/src/ui/window && gq -q "&& self.plugin_command_picker.is_none()" crates/app/src/ui/window && python3 -S - <<"PY55S"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
keys = body("on_key_down")
escape_at = keys.index("self.plugin_command_picker.take().is_some()")
swallow_at = keys.index("if self.plugin_command_picker.is_some() {")
assert escape_at < swallow_at, "Escape is handled before the dialog swallows the rest"
assert "cx.stop_propagation();" in keys[swallow_at:swallow_at + 700], "and every other key stops at the dialog"
# The editor is built behind the dialog, so it has to stop claiming platform input: the mouse is
# blocked by the overlay, and this is the keyboard half of the same rule.
assert "&& self.plugin_command_picker.is_none()" in body("editor_accepts_platform_input"), "the editor yields the keyboard to the dialog"
PY55S'
check "Iteration 55 a find hit is centred on its own row and only scrolls when it is off screen" bash -c 'gq -q "pub pending_centred_scroll_offset: Option<usize>," crates/app/src/models/editor_view_state.rs && gq -q "struct EditorScrollRequest" crates/app/src/ui/window && gq -q "fn editor_source_line_is_on_screen" crates/app/src/ui/window && gq -q "fn request_animated_editor_scroll_centred" crates/app/src/ui/window && gq -q "fn scroll_editor_to_source_line_centred" crates/app/src/ui/window && gq -q "fn centre_editor_list_on_top" crates/app/src/ui/window && gq -q "fn centred_scroll_row_offset" crates/app/src/ui/window && gq -q "fn editor_row_offset_in_block" crates/app/src/ui/window && gq -q "fn editor_block_for_offset" crates/app/src/ui/window && python3 -S - <<"PY55T"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
scroll = body("scroll_to_active_find_match")
on_screen_at = scroll.index("if self.editor_source_line_is_on_screen(line) {")
pending_at = scroll.index("pending_centred_scroll_offset = Some(offset)")
assert on_screen_at < pending_at, "a hit the viewport can already show is not scrolled to"
assert "pending_scroll_source_line" not in scroll, "the centred field is what carries a find hit"
assert "self.editor.pending_scroll_line = None;" in scroll, "the block-index scroll is cleared so a frame carries one"
hit = body("editor_source_line_is_on_screen")
assert "bounds_for_item(item_ix)" in hit and "viewport_bounds()" in hit, "a hit test against the viewport on screen now"
centred = body("scroll_editor_to_source_line_centred")
assert "self.scroll_editor_to_source_line(source_line, cx);" in centred
assert "self.centre_editor_list_on_top(source_line, row_offset);" in centred
assert "self.sync_editor_top_anchor();" in centred
nudge = body("centre_editor_list_on_top")
assert "viewport_bounds().size.height" in nudge, "half the viewport, measured, not an estimate of rows"
assert "let pull_up = half_viewport - f32::from(row_offset);" in nudge, "short by the row offset inside the block"
assert "self.editor_list.scroll_to(offset);" in nudge, (
    "the list owns the clamp at the start of the note"
)
assert "editor_offset_for_units(map, target_units, item_count," in nudge, (
    "the pull-up is expressed through the shared source-unit mapping"
)
# A line is not a row. The hit travels as a byte so the row it is on can be measured, and the pull-up
# is shortened by that row offset; a hit on the third row of a wrapped line used to land low on the
# screen because only the line first row was ever placed in the middle.
assert "let row_offset = self.centred_scroll_row_offset(source_line, centre_offset);" in centred
row = body("centred_scroll_row_offset")
assert "map.block_index_for_source_line(source_line) != Some(block_index)" in row, "only the frame that has arrived centres the hit row"
assert "self.editor_row_offset_in_block(block_index, offset)" in row
measure = body("editor_row_offset_in_block")
assert "spoken_row_extent" in measure, "the row is the same row the Read Aloud band names"
assert "row_top - block_top" in measure, "both ends from one captured snapshot, so the difference is scroll-invariant"
assert "self.editor_list.item_count() != map.blocks.len()" in measure, "captured rows are read only while the list and the projection agree"
resolve = body("editor_block_for_offset")
assert "source()" not in resolve, "the byte is resolved through the projection, not by materialising the rope"
assert "position(|block| offset <= block.source.end.0)" in resolve, "a byte on a line ending belongs to the block it ends"
prepare = body("prepare_editor_surface")
assert "self.editor.pending_centred_scroll_offset.take()" in prepare
assert "self.request_animated_editor_scroll_centred(source_line, Some(offset));" in prepare, "the centred kind animates too"
assert "self.editor_block_for_offset(offset)" in prepare, "and it resolves the byte the same way on the frame that does not tween"
tween = body("start_pending_editor_scroll_tween")
assert "if request.centred {" in tween and "request.centre_offset," in tween
request = body("request_editor_scroll_tween")
assert "centre_offset," in request, "the byte and the line are one request, not two fields that can disagree"
PY55T'
# Iteration 93 item 11 moved the counter out of the find panel and into the status bar, where the
# shell already keeps its readouts. The sentence the counter reads as is unchanged and is still what
# this guard is about; what changed is where it is painted, and the guard is re-pinned to that.
check "Iteration 93 the find counter reads as a sentence in the status bar, never in a row" bash -c 'gq -Fq "fn find_count_label(active_index: usize, total: usize) -> String {" crates/app/src/ui/window && gq -Fq "fn find_counter_reads_as_a_sentence_and_clamps_a_stale_index()" crates/app/src/ui/window && gq -q "let label = if matches_live {" crates/app/src/ui/window && gq -q "find_count_label(self.find.active_index, total)" crates/app/src/ui/window && gq -q "status-find-count" crates/app/src/ui/window && python3 -S - <<"PY55U"
from pathlib import Path
source = __import__("window_source").text()
label = source[source.index("fn find_count_label("):]
label = label[: label.index("\n}")]
assert "No matches" in label, "nothing found is a statement, not a zeroed fraction"
assert "of {total}" in label, "the reading is a sentence"
assert "/" not in label, "and never the slash form"
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
render = body("render_find_panel")
readout = body("find_status_readout")
status = body("render_status")
# The panel is the two fields and their controls; the readout is a line of its own in the status bar.
assert ".id(\"find-panel\")" in render, "the panel is the field surface"
assert ".id(\"find-count\")" not in render, "the panel carries no counter block any more"
assert "find_count_label(" in readout, "the counter belongs to the status readout"
assert "self.find.open" in readout, "present only while the bar is open: not a number about nothing"
assert "find_readout" in status, "and the status bar is where it is painted"
# A status readout is one line of text, not a surface with borders of its own.
assert ".id(\"status-find-count\")" in status, "the counter has a slot of its own in the bar"
assert ".rounded_md()" not in status[status.index("status-find-count"):][:400], "a readout, not a boxed control"
PY55U'
check "Iteration 55 a command card is never the child that gives way" bash -c 'python3 -S - <<"PY55V"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    # `pub(super) fn` is the form the split gave every method that moved out of `mod.rs`;
    # without it the body runs on into the next one.
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
picker = body("render_plugin_command_picker")
# A command card height IS its content. With the default flex_shrink of 1 the second card of a
# two-command plugin came out 50.5 px against the first card 68.5 px: the card was not clipped by the
# dialog overflow_hidden, it had shrunk. The only child allowed to give way is the scroll viewport,
# and only when the window genuinely cannot hold the content.
card = picker[picker.index(".id(element_id)"):]
card = card[: card.index(".child(")]
assert ".flex_none()" in card, "a command card never shrinks below its own content"
assert ".py(ui_px(&self.app.settings, 8.0))" in card, "and its vertical padding is the compact step that fits two of them"
viewport = picker[picker.index(".id(\"plugin-command-picker-scroll\")"):picker.index(".id(element_id)")]
assert ".flex_initial()" in viewport, "the viewport shrinks, so the cards do not have to"
assert ".min_h(ui_px(&self.app.settings, 0.0))" in viewport, "and it is allowed to shrink below its content"
assert ".overflow_y_scroll()" in viewport, "a list that does not fit scrolls as a whole"
# The dialog own chrome, in the unit its text is measured in. Iteration 64 replaced the rem steps
# (`p_4`, `gap_3`, a card `py_2`) with scaled lengths; see the chooser unit guard below.
assert ".p(ui_px(&self.app.settings, 16.0))" in picker and ".gap(ui_px(&self.app.settings, 12.0))" in picker, "the chrome is sized in the unit its text is measured in"
assert ".max_h(relative(1.0))" in picker, "the cap is the overlay own box"
PY55V'
check "Iteration 64 the chooser is measured in the unit its text is measured in" bash -c 'python3 -S - <<"PY64F"
import re
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
# One factor, two users. The dialog text is `ui_text_px`. A length that has to hold that text must be
# built from the same factor: a `rems` length carries `ui_zoom` alone, so raising the interface font
# size grew the text inside a box that stayed put. That is the defect -- at ui_font_size 15 the
# description was 1.1538x wider than at 13 while its box stayed 445 px, so its last word wrapped and
# the wrapped line was paid for by the command list, which scrolled and cut the second card.
scale = body("ui_text_scale")
assert "ui_font_size / 13.0" in scale, "the interface font size scale is one expression"
assert "clamp(0.75, 1.7)" in scale, "and it is bounded, so a past-range font size cannot run away with a layout"
assert "px(base * ui_text_scale(ui_font_size))" in body("scaled_ui_text_px"), "the text uses that one scale"
assert "px(base * ui_text_scale(settings.ui_font_size) * settings.ui_zoom)" in body("ui_px"), "and a length uses the same factor, times the zoom"
picker = body("render_plugin_command_picker")
# The width decides where the description wraps, and the wrap is the one thing the dialog height is
# computed without. A zero length is zero in every unit, so the overlay insets and the `min_w` guards
# may stay in rem; a non-zero one may not, and neither may a fixed spacing step.
for match in re.finditer(r"rems\(([^)]*)\)", picker):
    assert match.group(1).strip().startswith("0.0"), "a non-zero rem length in the chooser: " + match.group(0)
assert not re.search(r"\.(?:p|px|py|gap)_\d+\(\)", picker), "the chooser uses a fixed spacing step"
assert ".max_w(ui_px(&self.app.settings, 560.0))" in picker, "the width that decides the wrap is scaled"
PY64F'
check "Iteration 55 a find outline is drawn in the layout that holds the range" bash -c 'gq -Fq "fn find_match_outline_overlay(" crates/app/src/ui/window && gq -Fq "fn a_collapsed_run_answers_with_its_label_only_when_the_match_covers_it()" crates/app/src/ui/editor_block.rs && python3 -S - <<"PY55W"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\npub fn ", "\n    pub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
overlay = body("find_match_outline_overlay")
assert "visible_offset: usize" in overlay, "the layout own byte space is the parameter that makes the mapping correct"
assert "range.start.max(span.start)" in overlay and "range.end.min(span.end)" in overlay, "a range is clamped to the layout, never trusted"
assert "layout.range_row_rects(range.clone())" in overlay, "and handed to the row split in that space"
# ... and read at *paint* time, because that is the first moment it is shaped. `TextLayout::len`
# unwraps the shaped inner; a layout is shaped in prepaint, which runs after render built the row,
# so reading the length while the row was built panicked on every hanging-prefix row.
assert "if ranges.is_empty() {" in overlay, "nothing to draw is the only decision that does not need the layout"
assert overlay.index("move |_, _, window, _| {") < overlay.index("layout.len()"), "the layout is read when it is shaped, not while the row is built"
render = body("render_editor_block")
# Both halves of a hanging-prefix row are outlined from the same range set. The overlay used to be
# built only on the unsplit path, so every list item and every indented row lost its highlight.
assert "find_match_outline_overlay(prefix_layout.clone(), 0, find_ranges, active_find)" in render
assert "find_match_outline_overlay(layout.clone(), prefix_byte, find_ranges, active_find)" in render
assert "let find_ranges = prepared.find_match_ranges.as_slice();" in render, "one range set, both halves"
assert "find_match_outline_overlay(" in render[render.index("let match_outlines = "):], "the unsplit row is outlined by the same builder"
# A collapsed run answers with its label only when the match covers the whole source token.
block = Path("crates/app/src/ui/editor_block.rs").read_text(encoding="utf-8")
mapper = block[block.index("let visible_ranges = |ranges"):]
mapper = mapper[: mapper.index("};")]
assert "match_start == source_range.start.0 && match_end == source_range.end.0" in mapper, "a partial touch of a collapsed token answers nothing"
PY55W'
check "Iteration 55 decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md && tree_grep_q -u "Supersedes: " docs/adr/0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md && gq -q "ADR-0054" docs/adr/README.md && gq -q "35.41. Iteration 55" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-55-report.md && test -f docs/working/inkvault-iteration-55-worklog.md'
check "Iteration 55 correction decision record handbook amendment and report are bundled" bash -c 'test -f docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md && tree_grep_q -u "Supersedes: " docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md && gq -q "ADR-0055" docs/adr/README.md && gq -q "35.42. Iteration 55" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-55-report.md'

# --- Windows packaging -------------------------------------------------------
#
# The macOS bundle is the reference artifact and is known to work, so these guards exist to keep the
# Windows pipeline from ever reaching across into it. Each one is a structural property, not a
# reminder: a build script that ran on macOS, a bundle icon list that gained a Windows entry, or a
# Windows recipe that bypassed the shared portable packager would all fail here rather than at review.
check "Windows executable resources are compiled for the Windows target only" bash -c '
  test -f crates/app/build.rs &&
  grep -q "CARGO_CFG_TARGET_OS" crates/app/build.rs &&
  grep -B4 -A2 "CARGO_CFG_TARGET_OS" crates/app/build.rs | grep -q "return;" &&
  ! grep -q "target_os = \"macos\"" crates/app/build.rs &&
  grep -q "VERSIONINFO" crates/app/build.rs
'
check "the macOS bundle keeps its own icon source" bash -c '
  grep -q "InkVault.icns" packager.json &&
  ! grep -q "InkVault.ico" packager.json
'
check "a release build on Windows carries no console window" bash -c '
  grep -q "windows_subsystem = \"windows\"" crates/app/src/main.rs &&
  grep -B3 "windows_subsystem" crates/app/src/main.rs | grep -q "target_os = \"windows\"" &&
  grep -B3 "windows_subsystem" crates/app/src/main.rs | grep -q "not(debug_assertions)"
'
check "Windows packaging stages a program folder beside the archive" bash -c '
  test -f scripts/package_windows.sh && test -f scripts/windows_artifacts.py &&
  grep -q "windows-\$arch" scripts/package_windows.sh &&
  grep -q "package_portable.py" scripts/package_windows.sh &&
  grep -A6 "package_portable.py" scripts/package_windows.sh | grep -q -- "--folder" &&
  grep -q "windows_artifacts.py" scripts/package_windows.sh
'
# The shell a recipe runs in is not the toolchain it drives: a WSL shell answers `uname -s` = Linux
# and has no Rust of its own, while the Windows rustup shims next to it build this project perfectly
# well. Both lookups therefore have to go through the shared helpers rather than through `uname` or a
# bare `cargo`, or the Windows build only works from Git Bash.
check "Windows builds resolve the toolchain and the shader compiler through shared helpers" bash -c '
  test -f scripts/cargo_toolchain.sh &&
  grep -q "cargo_toolchain.sh" scripts/package_windows.sh &&
  grep -q "cargo_toolchain.sh" Justfile &&
  grep -q "rustc -vV" scripts/package_windows.sh &&
  ! grep -q "^host_os=" scripts/package_windows.sh &&
  grep -q "/mnt/c/Program Files (x86)/Windows Kits/10/bin" scripts/windows_fxc.sh &&
  grep -q "cygdrive" scripts/windows_fxc.sh &&
  grep -q "to_native_path" scripts/package_windows.sh
'
check "the Windows recipe and its verifier are wired into the justfile" bash -c '
  grep -A6 "^package-windows" Justfile | grep -q "package_windows.sh" &&
  grep -A6 "^verify-windows" Justfile | grep -q -- "--verify-only"
'
# gpui never sets WS_CAPTION on Windows, so there is no system title bar to fall back on and the app
# has to draw one. These guards pin the whole arrangement: the glyphs and their asset arms, the three
# control areas gpui maps to HTMINBUTTON/HTMAXBUTTON/HTCLOSE, the drag strip, every window that hangs
# the cluster, and the macOS side keeping the traffic lights it already had.
check "Windows windows draw their own caption because gpui never sets WS_CAPTION" bash -c '
  for glyph in window-minimize window-maximize window-restore; do
    test -s "crates/app/assets/icons/$glyph.svg" &&
    grep -q "icons/$glyph.svg" crates/app/src/assets.rs &&
    grep -q "icons/$glyph.svg" crates/app/src/ui/icons.rs || exit 1;
  done &&
  grep -r -q "fn windows_caption_cluster" crates/app/src/ui/window &&
  grep -r -q "fn caption_button" crates/app/src/ui/window &&
  grep -r -q "fn floating_windows_caption" crates/app/src/ui/window &&
  grep -r -q "WindowControlArea::Min" crates/app/src/ui/window &&
  grep -r -q "WindowControlArea::Max" crates/app/src/ui/window &&
  grep -r -q "WindowControlArea::Close" crates/app/src/ui/window &&
  grep -r -q "window.is_maximized()" crates/app/src/ui/window &&
  test "$(count_lines "floating_windows_caption(window)" crates/app/src/ui/window)" -ge 2 &&
  test "$(count_lines "windows_caption_cluster(window)" crates/app/src/ui/window)" -ge 1 &&
  grep -q "traffic_light_position" crates/app/src/bootstrap.rs &&
  grep -q "appears_transparent: true" crates/app/src/bootstrap.rs
'
# A focusable element spanning the whole window answers every mouse-down inside it, and gpui treats
# an answered mouse-down as "the app handled this non-client press" -- which silently turns off the
# system caption on Windows: the buttons stop acting and the window cannot be dragged, because gpui
# cannot move a window from the app side. These guards keep the workspace focus handle off the root
# and on the editor, and keep the macOS traffic-light pad off Windows.
check "the workspace focus handle stays off the full-window root so Windows can drag" bash -c '
  test "$(count_lines "track_focus(&self.focus_handle)" crates/app/src/ui/window)" -ge 2 &&
  ! grep -r -A12 "size_full()" crates/app/src/ui/window | grep -q "track_focus(&self.focus_handle)" &&
  grep -r -q "fn render_editor" crates/app/src/ui/window
'
check "the macOS traffic-light pad is not reserved on Windows" bash -c '
  grep -r -q "cfg(not(target_os = \"windows\"))" crates/app/src/ui/window &&
  grep -r -q "traffic-light pad" crates/app/src/ui/window
'
check "Iteration 56 report is bundled" bash -c '
  test -f docs/iteration_reports/inkvault-iteration-56-report.md &&
  grep -q "PASS=778 FAIL=0" docs/iteration_reports/inkvault-iteration-56-report.md &&
  grep -q "WS_CAPTION" docs/iteration_reports/inkvault-iteration-56-report.md &&
  grep -q "start_window_move" docs/iteration_reports/inkvault-iteration-56-report.md
'
check "the .md association script targets the shipped executable name" bash -c '
  grep -q "InkVault.exe" scripts/package_portable.py &&
  ! grep -q "inkvault.exe" scripts/package_portable.py &&
  grep -q "install-associations.ps1" scripts/package_windows.sh
'
check "the Windows artifact helper reads the architecture from the PE header" bash -c '
  grep -q "PE_MACHINES" scripts/windows_artifacts.py &&
  grep -q "MZ" scripts/windows_artifacts.py &&
  grep -q "def command_arch" scripts/windows_artifacts.py &&
  grep -q "def command_checksums" scripts/windows_artifacts.py
'
check "the Windows pipeline is documented in the release packaging guide" bash -c '
  grep -q "## Windows packaging" docs/release/cross-platform-packaging.md &&
  grep -q "dist/windows-<arch>" docs/release/cross-platform-packaging.md &&
  grep -q "just verify-windows" docs/release/cross-platform-packaging.md
'
# A GUI-subsystem process that starts a console program gets a console window painted for the child'"'"'s
# lifetime. Windows' spell checker runs one PowerShell bridge per document pass, and a document pass
# runs per keystroke, so an unhidden helper is a terminal blinking on every keypress. The flag has to
# be set where each console child is built, which is why this pins both the helper and its two hottest
# users rather than one of them.
check "console helpers start without a console window on Windows" bash -c '
  grep -q "pub fn hide_console_window" crates/app/src/platform/mod.rs &&
  grep -q "CREATE_NO_WINDOW" crates/app/src/platform/mod.rs &&
  grep -q "fn hide_console_window" crates/app/src/platform/mod.rs &&
  grep -q "hide_console_window" crates/app/src/platform/windows.rs &&
  grep -q "hide_console_window" crates/app/src/git/command.rs &&
  grep -q "hide_console_window" crates/app/src/rich_clipboard.rs &&
  grep -q "hide_console_window" crates/app/src/font_catalog.rs &&
  grep -q "hide_console_window" crates/app/src/plugins/tts_host.rs &&
  grep -q "hide_console_window" crates/app/src/plugins/read_aloud.rs
'
# A hard-coded default size and a remembered geometry are both larger than a small laptop, and a window
# that does not fit its display has its resize handle, tab close buttons and sidebar divider off the
# screen. The clamp has to cover the restored geometry (a profile moved between monitors) and the
# minimum size (otherwise the window cannot be shrunk back).
check "every window is clamped to the display it opens on" bash -c '
  grep -q "fn fit_to_display" crates/app/src/bootstrap.rs &&
  grep -q "fn fit_min_size_to_display" crates/app/src/bootstrap.rs &&
  grep -q "fn display_for_window" crates/app/src/bootstrap.rs &&
  grep -q "WindowBounds::Windowed(fit_to_display" crates/app/src/bootstrap.rs &&
  { grep -q "window_min_size: Some(fit_min_size_to_display" crates/app/src/bootstrap.rs ||
    grep -q "let window_min_size = fit_min_size_to_display" crates/app/src/bootstrap.rs; }
'

# --- Iteration 57: shell chrome ----------------------------------------------------------------
#
# The topbar lost its reading-mode control and its sidebar toggle, gained a page-up/page-down pair and
# a text-sized vault selector; the bottom bar gained the sidebar toggle on its left and the right-pane
# toggle on its right; the Auto minimap learned to yield to the right pane. These guards pin each of
# those arrangements by extracting the renderer it lives in, not by grepping a bare name.
check "the rail lights a mode icon only while the sidebar is on screen" bash -c 'python3 -S - <<"PY57E"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
for name, mode in (("rail_open_vault_button", "SidebarPanelMode::Tree"),
                   ("rail_flat_files_button", "SidebarPanelMode::FlatFiles"),
                   ("rail_git_changes_button", "SidebarPanelMode::GitChanges")):
    flat = " ".join(body(name).split())
    wanted = "let active = self.app.sidebar_visible && self.sidebar_panel_mode == " + mode + ";"
    assert wanted in flat, name
PY57E'
check "the bottom bar reuses the rail section divider before the sidebar toggle" bash -c 'python3 -S - <<"PY57F"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
start = source.index("fn rail_section_divider(")
helper = source[start:source.index("\n}", start)]
assert "RAIL_SECTION_DIVIDER_WIDTH" in helper and "RAIL_SECTION_DIVIDER_HEIGHT" in helper, helper
assert "RAIL_SECTION_DIVIDER_ALPHA" in helper, helper
assert "rail_section_divider()" in body("render_status"), "the bar draws the divider before the rail"
assert "rail_section_divider()" in body("render_activity_rail"), "the rail draws it before its plugin modes"
flat = " ".join(source.split())
assert flat.count("bg(BORDER.with_alpha(RAIL_SECTION_DIVIDER_ALPHA))") == 1, "the divider rule is spelled once"
PY57F'
check "the auto minimap yields to the right pane" bash -c 'python3 -S - <<"PY57G"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
reserve = body("minimap_should_reserve")
assert "MinimapMode::Always =>" in reserve and "MinimapMode::Auto =>" in reserve, reserve
auto = reserve.index("MinimapMode::Auto =>")
assert reserve.index("MinimapMode::Always =>") < auto, "the arms are in their declared order"
assert "self.right_pane_visible()" in reserve[auto:], "the pane check belongs to the Auto arm"
assert "self.right_pane_visible()" not in reserve[:auto], "Always keeps the minimap regardless of the pane"
PY57G'
check "the top command bar is shorter with one control box and one glyph size" bash -c 'python3 -S - <<"PY57H"
from pathlib import Path
source = __import__("window_source").text()
assert "const NORMAL_TOPBAR_HEIGHT: f32 = 36.0;" in source, "the bar is 36 px"
assert "const TOPBAR_CONTROL_WIDTH: f32 = 32.0;" in source
assert "const TOPBAR_CONTROL_HEIGHT: f32 = 28.0;" in source
assert "const TOPBAR_ICON_SIZE: f32 = 15.0;" in source
flat = " ".join(source.split())
assert "EDITOR_TOOLBAR_CONTROL_SIZE" not in flat, "the old mixed control size is gone"
PY57H'
check "the reading-mode glyph is retired with the control that used it" bash -c '
  ! grep -q "BOOK_OPEN" crates/app/src/ui/icons.rs &&
  grep -q "icons/book-open.svg\" => Some(include_bytes" crates/app/src/assets.rs &&
  test -s crates/app/assets/icons/book-open.svg
'
check "Iteration 57 decision record and report are bundled" bash -c '
  test -f docs/adr/0056-iteration-57-shell-chrome-toggles-and-page-controls.md &&
  test -f docs/adr/0057-iteration-57-second-pass-page-step-in-content-space-and-a-read-only-lock.md &&
  test -f docs/adr/0058-iteration-57-third-pass-a-page-turn-travels-one-straight-pixel-line.md &&
  grep -q "ADR-0056" docs/adr/README.md &&
  grep -q "ADR-0057" docs/adr/README.md &&
  grep -q "ADR-0058" docs/adr/README.md &&
  test -f docs/iteration_reports/inkvault-iteration-57-report.md
'
check "Iteration 58 the outline strip is a heading filter and not a label" bash -c 'python3 -S - <<"PY58A"
from pathlib import Path
source = __import__("window_source").text()
pane = Path("crates/app/src/ui/right_pane.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
header = body("render_right_pane_header")
assert ".render_filter_field(" in header, header
assert "FilterTarget::Outline" in header, header
# Iteration 87, item 2: the strip height is the shared filter row height, not a pane-local 34. Both
# — the field and the bare title that replaces it when the row is switched off — read one constant.
assert "rems(FILTER_ROW_HEIGHT / 16.0)" in header, header
assert "RIGHT_PANE_HEADER_HEIGHT" not in header, "the pane-local header height is retired"
assert "RIGHT_PANE_HEADER_HEIGHT" not in pane, "and has no constant left in the pane"
# The label builder is retired: the strip is the pane heading filter now, and the mode glyph already
# carries the meaning through its hover tooltip.
assert "pub fn header" not in pane, "the pane header label builder is retired"
assert "right_pane::header(" not in source, "nothing calls the retired header label"
# No painted literal label either: the strip paints the field, not the word Outline.
assert "\"Outline\"" not in header, "the strip paints a literal label"
PY58A'
check "Iteration 58 one filter builder serves both list surfaces with distinct ids and slots" bash -c 'python3 -S - <<"PY58B"
from pathlib import Path
source = __import__("window_source").text()
module = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
mod_rs = Path("crates/app/src/ui/mod.rs").read_text(encoding="utf-8")
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
sidebar = body("render_sidebar_filter")
assert "self.render_filter_field(FilterTarget::Sidebar, cx)" in sidebar, sidebar
field = body("render_filter_field")
for call in (
    ".id(target.row_id())",
    ".id(target.input_id())",
    ".id(target.text_id())",
    ".id(target.clear_id())",
):
    assert call in field, call
assert "this.begin_filter_pointer(target, event, window, cx)" in field
assert "this.clear_filter(target, cx)" in field
assert "icons::CLOSE" in field, "the field keeps its clear cross"
# The targets are one enum with a distinct cell slot each, so one shared cell cannot describe only
# the last field painted, and the markup ids are per-target static strings rather than a format call.
assert "pub enum FilterTarget {" in module
# Iteration 87 grew the enum to five (the vertical tab list), and iteration 91 to six (the Git
# history popup). It is sized from `COUNT` now rather than from a literal, because the window keeps
# `[Option<..>; FilterTarget::COUNT]` slots per field: a hand-written length is a slot that silently
# belongs to the wrong field the day a seventh target arrives.
assert "pub const COUNT: usize = 6;" in module
assert "pub const ALL: [Self; Self::COUNT] = [" in module
assert "Self::VerticalTabs," in module, "the vertical tab list is routed by the same array"
assert "Self::GitHistory," in module, "the history popup is routed by the same array"
assert "Self::ReadAloudProxy,\n    ];" in module, "the Read Aloud proxy is routed by the same array"
assert "pub mod filter_field;" in mod_rs
PY58B'
check "Iteration 58 the heading filter narrows the outline and the active row is resolved in filtered space" bash -c 'python3 -S - <<"PY58C"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
outline = body("right_pane_outline")
assert ".filter(|heading| self.outline_filter.matches(&heading.text))" in outline, (
    "the outline list is filtered through the shared matcher"
)
# The caret heading is resolved by offset against the *filtered* rows: the highlight addresses a row,
# and a heading the filter removed has no row to point at.
assert ".position(|heading| heading.offset == active.offset)" in outline, outline
filter_at = outline.index(".filter(|heading| self.outline_filter.matches(&heading.text))")
position_at = outline.index(".position(|heading| heading.offset == active.offset)")
assert filter_at < position_at, "the rows are filtered before the active row is resolved"
PY58C'
check "Iteration 58 the outline centre is a request consumed after the row splice" bash -c 'python3 -S - <<"PY58D"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
visible = body("set_right_pane_visible")
show = visible.index("if visible {")
hide = visible.index("} else {")
call = visible.index("self.request_outline_center();")
assert show < call < hide, "showing the pane centres the outline; hiding it does not"
mode = body("set_right_pane_mode")
assert mode.index("self.request_outline_center();") < mode.index(
    "if self.app.settings.right_pane_mode == mode {"
), "a second click on the mode icon still re-centres"
render = body("render_outline_pane")
splice = render.index("self.sync_outline_list_rows(headings);")
consume = render.index("if self.pending_outline_center {")
centre = render.index("self.centre_outline_row(active);")
assert splice < consume < centre, "the rows are spliced, then the centre request is consumed"
assert "if let Some(active) = active {" in render, "a filtered-out heading has no row to centre"
row = body("centre_outline_row")
assert "offset_in_item: px(0.0)" in row, "the anchor stays a real row, so the offset is never negative"
assert "rows_visible / 2" in row, "half a viewport of rows above the target is the whole arithmetic"
PY58D'
check "Iteration 58 every markdown command asks one shared formatting predicate" bash -c 'python3 -S - <<"PY58E"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
predicate = body("markdown_formatting_document")
assert "self.formatting_targets_editor()" in predicate, predicate
assert ".is_markdown()" in predicate, "the predicate is what restricts formatting to markdown"
for command in (
    "apply_markdown_wrap",
    "apply_markdown_separator",
    "apply_markdown_heading",
    "apply_markdown_code_block",
):
    assert "self.markdown_formatting_document()" in body(command), command
PY58E'
check "Iteration 58 the two list filters are one control in one module" bash -c 'python3 -S - <<"PY58F"
from pathlib import Path
module = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
mod_rs = Path("crates/app/src/ui/mod.rs").read_text(encoding="utf-8")
assert "pub mod filter_field;" in mod_rs
assert "pub enum FilterTarget {" in module
assert "pub struct FilterField {" in module
assert "pub const FILTER_TEXT_SIZE: f32 = 11.0;" in module, "one text size for both fields"
assert "pub fn matches(&self, text: &str) -> bool {" in module, "one matcher for both surfaces"
assert "pub fn folded(&self) -> String {" in module, "one fold for both surfaces"
PY58F'
check "Iteration 58 the code block copy control confirms in place" bash -c 'python3 -S - <<"PY58H"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
def toplevel(name):
    start = source.index("fn " + name + "(")
    return source[start : source.index("\n}\n", start) + 3]
# The label is the confirmation: the one control reads COPY and then COPIED, rather than a second
# widget appearing beside it.
row = toplevel("render_editor_block")
assert "code_copy_confirmed: bool," in row, "the row is told whether it is the confirmed block"
assert (
    "let copy_label = if code_copy_confirmed {\n"
    "                \"COPIED\"\n"
    "            } else {\n"
    "                \"COPY\"\n"
    "            };"
) in row, row
assert ".child(copy_label)" in row, "the control paints the label, not a literal"
assert "min_w(rems(CODE_COPY_CONTROL_MIN_WIDTH / 16.0))" in row, (
    "the wider label does not reflow the language chip beside it"
)
assert "this.confirm_code_copy(copy_document, index, cx);" in row, (
    "the click tells the window which block was copied"
)
confirm = body("confirm_code_copy")
assert "self.code_copied = Some(CodeCopyConfirmation {" in confirm, confirm
assert "Timer::after(CODE_COPY_CONFIRMATION_TTL).await;" in confirm, "the label reverts on a timer"
assert "confirmation.token == token" in confirm, "an older timer cannot clear a newer confirmation"
assert "const CODE_COPY_CONFIRMATION_TTL: Duration = Duration::from_millis(3000);" in source
PY58H'
check "Iteration 58 the breadcrumb shows the speaker while the voice is on this note" bash -c 'python3 -S - <<"PY58I"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
trail = body("render_document_breadcrumbs")
lock_at = trail.index("icons::icon(icons::LOCK, 12.0, ICON_MUTED)")
speaker_at = trail.index("icons::icon(icons::TTS_SPEAKER, 12.0, ICON_MUTED)")
assert lock_at < speaker_at, "the speaker is further right than the read-only lock"
assert "icons::icon(icons::TTS_SPEAKER, 12.0, ACCENT)" not in trail, (
    "the speaker wears the chrome grey the lock wears, like every other icon on the bar; the accent "
    "is reserved for the control the reader is acting on"
)
assert "if self.read_aloud_targets_active_document() {" in trail, trail
predicate = body("read_aloud_targets_active_document")
assert "self.read_aloud_targets_document(document_id)" in predicate, (
    "the icon is about this note, not about Read Aloud in general"
)
per_document = body("read_aloud_targets_document")
assert "self.read_aloud_tab_marker(document_id).is_some()" in per_document, (
    "the active-document question is the per-document one, so the breadcrumb and the tab cannot disagree"
)
marker = body("read_aloud_tab_marker")
assert "self.read_aloud.plan.as_ref().map(|plan| plan.document_id)" in marker
assert "self.read_aloud.status" in marker
assert "PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error" in source, (
    "a paused session still counts; a stopped or failed one does not"
)
PY58I'
check "Iteration 59 the bottom bar speaker is the live session and lights up while sound plays" bash -c 'python3 -S - <<"PY59B"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
status = body("render_status")
speaker_at = status.index(".when_some(read_aloud_button, |bar, button| bar.child(button))")
readouts_at = status.index(".when(readouts, |bar| {")
assert speaker_at < readouts_at, (
    "the speaker leads the strip and is outside the readouts gate, so it sits left of the save readout"
)
# Presence is the session, not the sound: the button is built while a player exists, so a paused or
# still-preparing session still has a route back to the note it is reading.
assert "let read_aloud_button = self\n            .read_aloud_session_active()\n            .then(|| self.status_read_aloud_button(cx));" in status, status
session = body("read_aloud_session_active")
assert "self.read_aloud.plan.is_some()" in session, (
    "a live session is a plan that exists; Idle clears the plan, so a status test alone is not enough"
)
assert "PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error" in session, (
    "a paused or preparing session still has a player to go back to; a stopped or failed one does not"
)
audible = body("read_aloud_is_audible")
assert (
    "self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing" in audible
), (
    "the player is the authority on whether sound is playing, and a pause must not claim sound: the "
    "player flag alone records that the chunk has started, which a pause preserves so a resume can "
    "return straight to Playing, so it stays true through a pause"
)
button = body("status_read_aloud_button")
assert ".id(\"status-read-aloud\")" in button, button
assert "this.follow_read_aloud_position(window, cx);" in button, button
assert "let audible = self.read_aloud_is_audible();" in button, (
    "the colour asks the narrower question, once, at the top of the button"
)
assert "if audible { ACCENT } else { ICON_MUTED }" in button, (
    "the accent marks sound right now; the chrome grey marks a live session that is silent"
)
follow = body("follow_read_aloud_position")
assert "self.ensure_current_read_aloud_visible();" in follow, follow
assert "document.editor.set_cursor(placed, false).is_ok()" in follow, (
    "the click places the caret at the spoken chunk even when follow is off"
)
PY59B'
check "Iteration 58 the filtered rows mark the text that matched" bash -c 'python3 -S - <<"PY58K"
from pathlib import Path
field = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
# One rule asked two ways: the yes/no answer is written in terms of the place, so a row the filter
# kept is a row the highlighter can mark, and the two cannot drift.
assert "pub fn match_range(&self, text: &str) -> Option<Range<usize>> {" in field, (
    "the field must expose the matched span, not just whether it matched"
)
assert "folded_match(&self.folded(), text)" in field, "the range asks the shared rule"
assert "needle.is_empty() || folded_match(&needle, text).is_some()" in field, (
    "matches must be written in terms of the same rule the highlighter asks"
)
rule = field[field.index("fn folded_match("):]
rule = rule[: rule.index("\n}\n") + 3]
assert "haystack[start..end].eq_ignore_ascii_case(needle)" in rule, (
    "the ASCII path compares bytes, so the per-row per-frame call allocates nothing"
)
assert "for (start, _) in text.char_indices() {" in rule, (
    "matches may only begin at a character boundary, or the range is not a valid slice"
)
assert "folded.extend(ch.to_lowercase());" in rule, (
    "the non-ASCII path folds as it goes, so the range is measured in the original string and not in "
    "a lowercased copy whose byte lengths can differ"
)
def toplevel(name):
    start = window.index("fn " + name + "(")
    return window[start : window.index("\n}\n", start) + 3]
highlight = toplevel("filter_match_highlights")
assert ".match_range(text)" in highlight, (
    "the mark asks the filter for the matched span rather than re-searching the text"
)
assert "background_color: Some(Hsla::from(SEARCH_MATCH_BG))" in highlight, (
    "the filter mark is the mark the search palette already puts on its matched terms"
)
for name in ("render_tree", "render_flat_files", "render_outline_pane"):
    start = window.index("fn " + name + "(")
    body = window[start : window.index("\n    fn ", start)]
    assert "filter_match_highlights(" in body, name + " must mark the text that matched"
# Each surface marks with the field it filtered with, so the mark cannot point at text the filter
# never looked at.
assert "let tree_filter = self.sidebar_filter.clone();" in window, (
    "the tree marks with the field that produced its rows"
)
assert "let flat_filter = self.sidebar_filter.clone();" in window
assert "let outline_filter = self.outline_filter.clone();" in window
assert "filter_match_highlights(&tree_filter, &display_name)" in window
assert "filter_match_highlights(&flat_filter, &display_name)" in window
# The outline marks the label it *painted*: the ellipsis can cut the match off, and a range past the
# visible text would mark nothing at best.
assert "let label_highlights = filter_match_highlights(&outline_filter, &label);" in window
assert "StyledText::new(display_name).with_highlights(highlights)" in window
assert "StyledText::new(label).with_highlights(label_highlights)" in window
PY58K'
check "Iteration 58 the code block chord can name a key the command layout has no character for" bash -c 'python3 -S - <<"PY58L"
from pathlib import Path
source = Path("crates/app/src/keymap.rs").read_text(encoding="utf-8")

# One physical key, three spellings, each with its control twin. The third is the one that carries
# the rule: a layout may give the key no Command character at all, and then the keystroke arrives
# with an empty key. Removing any of the six makes the chord unreachable on a layout that needs it.
for chord in ("cmd-§", "ctrl-§", "cmd-`", "ctrl-`", "cmd-", "ctrl-"):
    binding = "KeyBinding::new(\"%s\", ToggleCodeBlock, None)" % chord
    assert binding in source, binding

# An empty key reads as a typo unless the rule is written down where it is used, and the spelling
# that looks like the fix but cannot work has to be named, or it will be added again.
assert "An empty key is the" in source
assert "only name that can match it" in source
assert "cmd-ё" in source, "the comment must name the spelling that cannot work"

# And the rule is only as good as the test that asks the parser the same question.
import re
test = "the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for"
assert "fn " + test + "(" in source, test
assert "Keystroke::parse(\"cmd-\")" in source, "the test must ask the parser about the empty key"
# The whole call and its whole message. The check is made against the source with every run of
# whitespace collapsed, because the call is wider than the rustfmt call limit and rustfmt -- not this
# guard -- decides where it wraps. A prefix of the call would still match a call that asserts
# something else, which is the mutation the probe injects.
flat = re.sub(r"\s+", " ", source)
assert "assert_eq!( empty.key, \"\", \"the binding is on the empty key or it is on nothing\" );" in flat, \
    "the test must assert the empty key"
PY58L'
check "Iteration 59 the go-to-file control reuses a tab instead of clobbering one" bash -c 'python3 -S - <<"PY59A"
from pathlib import Path
model = Path("crates/app/src/models/vault_model.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()

def method(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

def toplevel(source, name):
    start = source.index("fn " + name + "(")
    return source[start : source.index("\n}\n", start) + 3]

# The lookup answers "is this file already on screen somewhere". The active tab is named only when it
# is the one showing the file, so focusing a file never moves the reader off the tab they are on; the
# fallback is the first tab in tab order that shows it.
lookup = toplevel(model, "tab_showing_file_in")
assert "if active_tab.is_some_and(|id| {" in lookup, lookup
assert "tab.id == id && tab.current_file == Some(file_id)" in lookup, (
    "the active tab is named only when it is itself showing the file"
)
assert ".find(|tab| tab.current_file == Some(file_id))" in lookup, (
    "the fallback is the first tab in tab order that shows the file"
)
assert "tab_showing_file_in(&self.tabs, self.active_tab, file_id)" in method(model, "tab_showing_file"), (
    "the model method asks the one rule rather than repeating it"
)

# Three outcomes, in order: an existing tab wins, the current tab takes the file only when it is
# free, and a pinned tab or an empty strip means a new tab. A refusal is what the request replaces.
reveal = method(window, "reveal_read_aloud_file")
assert "if let Some(tab_id) = self.vault.tab_showing_file(file_id) {" in reveal, reveal
assert "self.activate_tab_flow(tab_id);" in reveal, "an existing tab is focused, not replaced"
assert "if self.vault.active_tab.is_some() && !self.vault.active_tab_is_locked() {" in reveal, (
    "the current tab is used only when a tab exists and is not pinned"
)
assert "NavigationDisposition::CurrentTab" in reveal, reveal
assert "NavigationDisposition::NewTab" in reveal, (
    "a pinned tab means a new tab; going nowhere is the defect this replaces"
)

# Three doors now ask one helper, and none of them still replaces the current tab on its own. The
# helper is the only place the reveal is called, so the doors cannot drift apart -- and it carries the
# one rule that is true for every caller: a note already on screen is left alone. Revealing it anyway
# would replace the tab the reader is in with another tab showing the same note.
spoken = method(window, "reveal_spoken_document")
assert "self.reveal_read_aloud_file(file_id);" in spoken, spoken
assert "if self.vault.active_document == Some(document_id) {" in spoken, (
    "an already-active note is answered without revealing it"
)
assert "self.vault.active_document == Some(document_id)" in spoken, (
    "the caller is told whether the spoken note ended up on screen, so a caret is only written when "
    "it did"
)
# Iteration 83 folded the separate "go to the spoken position" button into the follow
# toggle (enabling follow is itself the jump), so the jump method is gone and the door that must
# still carry the reveal is `set_read_aloud_follow`: resolve and focus the file, then let the
# position follow from it. The rule the old assertions pinned -- reveal through the one helper,
# never a direct navigation that would clobber a tab -- holds on the new carrier.
jump = method(window, "set_read_aloud_follow")
assert "self.reveal_spoken_document();" in jump, jump
assert "self.ensure_current_read_aloud_visible();" in jump, (
    "enabling follow must also bring the spoken chunk into view, like the old To file did"
)
assert "self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);" not in jump, (
    "follow must not go straight to the current tab any more"
)
follow = method(window, "follow_read_aloud_position")
assert "self.reveal_spoken_document();" in follow, follow
assert "self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);" not in follow, (
    "the status speaker takes the same route as To file"
)
PY59A'
check "Iteration 59 a manual scroll of the file list ends the follow" bash -c 'python3 -S - <<"PY59C"
from pathlib import Path
import re
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
def flat(text):
    return re.sub(r"\s+", " ", text)

# The reader taking the scroll back is the one event that ends follow, and it has to leave no queued
# reveal behind: a pending reveal would fire on the next frame and move the list one last time, after
# the reader had already taken over.
disable = body("disable_sidebar_follow_for_manual_scroll")
assert "if !self.effective_follow_active_file() {" in disable, disable
assert "self.follow_suspended_until_active_file = true;" in disable, (
    "the runtime suspension is what actually lifts the composed follow mode"
)
assert "self.vault.session.sidebar_follow_active_file = false;" in disable, (
    "the flag itself is what the icon reads, so the icon cannot disagree with the list"
)
assert "self.pending_sidebar_reveal = None;" in disable, disable
assert "self.deferred_session_dirty = true;" in disable, (
    "the choice is persisted like the toggle it replaces -- queued for the pump, because this "
    "function is reachable from the scroll handler and the capture reads the list it is scrolling"
)

# The wheel is the reader; `scroll_to` is the app. Only the wheel path calls the scroll handler, which
# is what makes this hook unable to fire from the follow own centring or the startup restore.
install = body("install_sidebar_scroll_handlers")
assert install.count("set_scroll_handler") == 2, install
assert "self.tree_list" in install, "the tree view reports the reader own scroll"
assert "self.flat_list" in install, "the flat view reports the reader own scroll"
assert install.count("if event.count == 0 {") == 2, (
    "an empty list cannot be scrolled, so a wheel over it is not a request to stop following"
)
assert install.count("this.disable_sidebar_follow_for_manual_scroll();") == 2, install
assert install.count("cx.notify();") == 2, (
    "the icon is painted by this view, so the handler repaints it rather than relying on the list"
)
assert "workspace.install_sidebar_scroll_handlers(cx);" in source, (
    "installed once from the constructor, not per frame"
)

# The custom scrollbar drives the list through `scroll_to`, which the wheel handler cannot see, so the
# drag has to end follow itself or the thumb is pulled back under the cursor. Iteration 61 moved the arm
# into `arm_scrollbar_drag`, which *every* press that owns the thumb goes through -- a thumb drag and a
# press on the empty track alike -- so the rule is asserted there, where it now applies to both.
drag = body("arm_scrollbar_drag")
arm = drag[drag.index("ScrollbarKind::Tree =>"):]
arm = arm[: arm.index("ScrollbarKind::Editor =>")]
assert "self.disable_sidebar_follow_for_manual_scroll();" in arm, (
    "a drag of the tree scrollbar is a reader scroll too"
)
assert "self.tree_list.scrollbar_drag_started();" in arm, arm
PY59C'
check "Iteration 59 following centres the list and the reader own position survives it" bash -c 'python3 -S - <<"PY59D"
from pathlib import Path
import re
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
def flat(text):
    return re.sub(r"\s+", " ", text)

# Following is centring. The request only runs while the mode is on, so reveal and centre are the same
# request there, and the edge reveal that stops at the nearest row is not what the mode promises. The
# clear in the no-active-file branch above is a different thing and is not read here.
reveal = body("request_sidebar_reveal_for_active_file")
queued = reveal[reveal.index("self.pending_sidebar_reveal = Some(SidebarReveal {"):]
assert "strategy: RevealStrategy::CentreIfOffscreen," in queued, (
    "follow keeps the active file in the middle of the list when it has to move, not against an edge"
)
assert "RevealStrategy::Edge" not in queued, (
    "the reveal this function queues is always a centred one"
)

# A mode switch asks the one rule: following centres, otherwise the remembered top for that mode comes
# back. The two lists are separate, so the switch itself loses nothing; what it can lose is the reader
# position, because follow centring has moved the list that was on screen.
enter = body("enter_sidebar_file_view")
assert "if self.vault.session.sidebar_follow_active_file {" in enter, enter
assert "self.request_sidebar_reveal_for_active_file();" in enter, enter
assert "self.pending_tree_scroll_restore = self.vault.session.sidebar_tree_top_path.clone();" in enter, (
    "the tree remembers its own top, separately from the flat list"
)
assert "self.pending_flat_scroll_restore = self.vault.session.sidebar_flat_top_path.clone();" in enter, (
    "the flat list remembers its own top, separately from the tree"
)
tree_switch = body("show_file_tree")
assert "self.enter_sidebar_file_view(SidebarFileView::Tree);" in tree_switch, tree_switch
flat_switch = body("show_flat_files")
assert "self.enter_sidebar_file_view(SidebarFileView::Flat);" in flat_switch, flat_switch

# The remembered top is the reader position, so it is frozen while a mode owns the list: the top is
# then wherever follow last put it, which is not an answer to "where was the reader".
capture = flat(body("capture_sidebar_view_state_model"))
assert "if self.effective_follow_active_file() { return false; }" in capture, (
    "follow owns the scroll, so there is no reader position to record while it is on"
)

# Restoring a remembered top must not snap the reader sub-row offset to the row top when the list is
# already there: the row is the memory, the offset inside it is the reader own.
for name, list_field in (
    ("restore_pending_tree_scroll", "self.tree_list"),
    ("restore_pending_flat_scroll", "self.flat_list"),
):
    restore = body(name)
    assert "&& " + list_field + ".logical_scroll_top().item_ix != index" in restore, (
        name + " must skip the scroll when the list already sits on the remembered row"
    )
PY59D'
check "Iteration 59 correction the sidebar scroll handler cannot re-enter the list it is scrolling" bash -c 'python3 -S - <<"PY59E"
from pathlib import Path
source = __import__("window_source").text()
def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

# gpui invokes the scroll handler from `StateInner::scroll` while the list own `RefCell` is
# `borrow_mut` (list.rs 1085 -> 487 -> 525). Reading `logical_scroll_top()` there re-enters the cell
# and aborts the process with `already borrowed: BorrowMutError`; `mark_session_dirty` reaches that
# read through `capture_sidebar_view_state_model`. So the handler may set a flag and nothing else.
install = body("install_sidebar_scroll_handlers")
assert install.count("this.disable_sidebar_follow_for_manual_scroll();") == 2, install
assert "mark_session_dirty" not in install, (
    "the handler must not mark the session dirty: that reaches capture_sidebar_view_state_model, "
    "which reads logical_scroll_top() of the very list whose borrow the handler runs inside"
)
assert "logical_scroll_top" not in install, install
assert "capture_sidebar_view_state_model" not in install, install
assert "scroll_to" not in install, (
    "a handler that moves a list would be scrolling the list it is already scrolling"
)

# The state change itself stays synchronous, so the icon and the list agree on the same frame; only
# the capture is queued.
disable = body("disable_sidebar_follow_for_manual_scroll")
assert "self.deferred_session_dirty = true;" in disable, disable
assert "mark_session_dirty" not in disable, (
    "this function is reachable from the scroll handler, so marking dirty here is the crash"
)

# The queue is drained on the pump, where no list borrow is held.
flush = body("apply_deferred_session_dirty")
assert "!std::mem::take(&mut self.deferred_session_dirty)" in flush, flush
assert "self.mark_session_dirty();" in flush, (
    "the queued persist is what actually marks the session dirty"
)
assert "changed |= self.apply_deferred_session_dirty();" in source, (
    "the queue is drained by tick, which runs outside any list borrow"
)
PY59E'
check "Iteration 58 decision record and report are bundled" bash -c '
  test -f docs/adr/0059-iteration-58-a-heading-filter-in-the-outline-strip.md &&
  grep -q "ADR-0059" docs/adr/README.md &&
  test -f docs/adr/0060-iteration-58-second-pass-the-copy-control-confirms-in-place-and-two-speaker-indicators.md &&
  grep -q "ADR-0060" docs/adr/README.md &&
  test -f docs/adr/0061-iteration-58-third-pass-chrome-grey-speakers-a-silent-pause-and-the-filter-mark.md &&
  grep -q "ADR-0061" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0061-iteration-58-third-pass-chrome-grey-speakers-a-silent-pause-and-the-filter-mark.md &&
  test -f docs/adr/0062-iteration-58-fourth-pass-the-code-block-chord-names-a-key-with-no-command-character.md &&
  grep -q "ADR-0062" docs/adr/README.md &&
  test -f docs/iteration_reports/inkvault-iteration-58-report.md
'

check "Iteration 59 decision record and report are bundled" bash -c '
  test -f docs/adr/0063-iteration-59-going-to-the-spoken-note-reuses-a-tab-and-follow-yields-to-the-reader.md &&
  grep -q "ADR-0063" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0063-iteration-59-going-to-the-spoken-note-reuses-a-tab-and-follow-yields-to-the-reader.md &&
  test -f docs/adr/0064-iteration-59-correction-the-sidebar-scroll-handler-queues-its-persist.md &&
  grep -q "ADR-0064" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0064-iteration-59-correction-the-sidebar-scroll-handler-queues-its-persist.md &&
  test -f docs/iteration_reports/inkvault-iteration-59-report.md
'

# Iteration 60: the minimap marker extent, the link spell-check exclusion, the settings-change scroll
# anchor, the undo-after-replace navigation and the read-only top bar tint.
check "Iteration 60 the minimap marker extent is the viewport row count and not the wrapped source-unit span" bash -c 'python3 -S - <<"PY60A"
import re
from pathlib import Path

def body(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

window = __import__("window_source").text()
view = body(window, "minimap_viewport_rows")
flat = re.sub(r"\s+", " ", view)
tight = re.sub(r"\s+", "", view)

# The extent is the viewport own row count, from the settings-derived body-text pitch -- the same
# authority `editor_scrollbar_units` uses -- and it is used directly (ADR-0071).
assert "let visible_visual_rows = (viewport_height / self.editor_page_metric_row_height()) .max(1.0) .min(total_visual);" in flat, (
    "the band extent must be measured in the viewport own visual rows"
)
assert "let span = visible_visual_rows;" in flat, flat
# The wrap-mapped composition is gone: on a wrapped note it inflated the extent, and at the end of a note
# it undershot by the bottom padding.
assert "stable_viewport_visual_span" not in tight
assert "viewport_marker_visual_span" not in tight
assert ".bounds_for_item(" not in view, (
    "measured row bounds must never drive the band extent"
)

ui = Path("crates/app/src/ui/minimap.rs").read_text(encoding="utf-8")
# One geometry, one place: the band top is the scrollbar own progress over the band free travel, and the
# drift is its own bounded function, so the specification worked example stays testable.
rule_start = ui.index("fn minimap_scroll_geometry(")
rule = ui[rule_start : ui.index("\n}\n", rule_start)]
assert "let slider = span.min(total).min(panel);" in rule, rule
assert "let travel = (total.min(panel) - slider).max(0.0);" in rule, rule
assert "let top = progress.clamp(0.0, 1.0) * travel;" in rule, rule
tight_ui = re.sub(r"\s+", "", ui)
assert (
    "fnminimap_map_offset(viewport_start_row:f32,band_top_rows:f32,total_rows:f32,panel_rows:f32,)"
) in tight_ui, "the drift must be its own function, so the spec example is testable"
assert "letmax_offset=(total_rows.max(1.0)-panel_rows.max(1.0)).max(0.0);" in tight_ui, (
    "the drift must be bounded to H_map - H_view, or the atlas slides past its own end"
)
# The scrollbar is the source of truth: no independent window state, and no fit rule (a fitted panel
# is what made the band a hairline on a long note).
assert "window_start_visual_row" not in tight_ui
assert "follow_window_start" not in tight_ui
assert "fn minimap_row_pitch" not in ui
PY60A'
check "Iteration 60 a link keeps its underline and is never waved as a misspelling" bash -c 'python3 -S - <<"PY60B"
from pathlib import Path

s = Path("crates/app/src/ui/editor_block.rs").read_text(encoding="utf-8")
start = s.index("let visible_misspellings = if replacement")
guard = s[start:s.index("} else {", start)]
assert "|| style == TextStyleId::Code" in guard, guard
assert "|| style == TextStyleId::Link" in guard, (
    "a Link run must be excluded from the misspelling overlay, exactly like a Code run"
)
# The link underline itself is still set, and the superseded claim that the wave replaces it is gone.
assert "if matches!(style, TextStyleId::Link) {" in s
assert "the misspelling overlay later replaces with its red wave" not in s, (
    "the superseded rule must not survive in the source comment"
)
assert "a_link_keeps_its_underline_and_is_never_waved_as_a_misspelling" in s, (
    "the exclusion must carry its regression test"
)
PY60B'
check "Iteration 60 a settings change keeps the editor top instead of snapping to the start" bash -c 'python3 -S - <<"PY60C"
import re
from pathlib import Path

s = __import__("window_source").text()
start = s.index("fn apply_to_workspace")
rest = s[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
chunk = s[start:start + 1 + end]
chunk = chunk[: chunk.rindex("}") + 1]
flat = re.sub(r"\s+", " ", chunk)

# The list is rebuilt unconditionally, so every non-reading-mode change has to re-arm the top block.
assert "workspace.editor_list_document = None;" in flat
assert "if reading_changed { workspace.editor.pending_scroll_source_line = Some(top_source_line); workspace.editor.pending_scroll_line = None; workspace.editor.pending_scroll_offset_px = None; } else {" in flat, (
    "the reading-mode branch must stay the source-line anchor"
)
assert "workspace.editor.pending_scroll_line = Some(top_line); workspace.editor.pending_scroll_source_line = None;" in flat, (
    "every non-reading-mode change must re-arm the top block, not only a zoom change"
)
assert "else if zoom_changed" not in flat, (
    "gating the anchor on zoom left the spell-check toggle with no anchor at all"
)
PY60C'
check "Iteration 60 the undo after a single find-bar replacement returns to the change site" bash -c 'python3 -S - <<"PY60D"
import re
from pathlib import Path

s = __import__("window_source").text()
tight = re.sub(r"\s+", "", s)

# The anchor names the document, the change site and the revision the replacement produced -- the
# revision is what keeps a later Undo from claiming an unrelated edit.
struct = s[s.index("struct ReplaceUndoReveal {"):s.index("pub struct WorkspaceWindow {")]
assert "document_id: DocumentId," in struct, struct
assert "revision: Revision," in struct, struct
assert "offset: SourceOffset," in struct, struct
assert "pending_replace_undo_reveal: Option<ReplaceUndoReveal>," in s
assert "pending_replace_undo_reveal: None," in s, "the field must be initialised"

def body(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

replace = body(s, "apply_find_replacement")
assert "self.pending_replace_undo_reveal=matchranges{" in re.sub(r"\s+", "", replace), (
    "the replacement must record the site it wrote to"
)
assert "[range]=>Some(ReplaceUndoReveal{" in re.sub(r"\s+", "", replace), (
    "only a single replacement has a site to return to; a replace-all records nothing"
)
assert "offset:range.start," in re.sub(r"\s+", "", replace)

history = body(s, "edit_history")
tight_history = re.sub(r"\s+", "", history)
assert "self.pending_replace_undo_reveal.take()" in tight_history, (
    "the anchor is consumed by the Undo, not left for a later one"
)
assert "document.editor.revision()==anchor.revision" in tight_history, (
    "the anchor only applies while the document is still exactly as the replacement left it"
)
assert "ifletSome(offset)=replace_reveal{self.reveal_editor_source_offset(offset);}" in tight_history, history
assert "self.sync_reveal_to_active_cursor();" in tight_history, history

reveal = body(s, "reveal_editor_source_offset")
tight_reveal = re.sub(r"\s+", "", reveal)
assert "self.editor.pending_centred_scroll_offset=Some(offset);" in tight_reveal, (
    "the change site is revealed through the same centred scroll the find bar own hit uses"
)
assert "ifself.editor_source_line_is_on_screen(line){return;}" in tight_reveal, reveal
PY60D'
check "Iteration 60 read-only mode tints the top bar" bash -c 'python3 -S - <<"PY60E"
import re
from pathlib import Path

shell = Path("crates/app/src/ui/shell.rs").read_text(encoding="utf-8")
flat_shell = re.sub(r"\s+", " ", shell)
assert "pub const READ_ONLY_TOPBAR_TINT: ThemeColorToken = ThemeColorToken(ThemeColorRole::ReadOnlyTopbarTint);" in flat_shell, (
    "the tint is a theme role now (ADR-0078); the bar composites it over its own surface"
)
assert "pub fn topbar_surface(token: ThemeColorToken, read_only: bool) -> Hsla {" in flat_shell, (
    "one helper so the bar three grounds cannot drift apart"
)
assert "base.blend(READ_ONLY_TOPBAR_TINT.rgba())" in flat_shell, (
    "the tint is composited over the bar own surface, not substituted for it"
)

s = __import__("window_source").text()
start = s.index("fn render_topbar")
rest = s[start + 1:]
end = len(rest)
for marker in ("\n    fn ", "\n    pub fn ", "\nfn ", "\n}"):
    found = rest.find(marker)
    if found != -1:
        end = min(end, found)
chunk = s[start:start + 1 + end]
chunk = chunk[: chunk.rindex("}") + 1]
flat = re.sub(r"\s+", " ", chunk)

assert "let read_only = self.app.settings.read_only_mode;" in flat, (
    "the tint is the read-only lock the menu toggles, not reading mode"
)
assert "let bar_surface = crate::ui::shell::topbar_surface;" in flat, flat
assert flat.count(".bg(bar_surface(BG_TAB, read_only))") == 2, (
    "both the left chrome and the control strip must take the tint"
)
assert ".bg(bar_surface(BG_TAB_BAR, read_only))" in flat, (
    "the bar itself must take the tint too, or an opaque child covers it"
)
assert ".bg(BG_TAB)" not in flat, "no topbar ground may bypass the tint helper"
assert ".bg(BG_TAB_BAR)" not in flat, "no topbar ground may bypass the tint helper"
PY60E'
check "Iteration 60 decision record and report are bundled" bash -c '
  test -f docs/adr/0065-iteration-60-the-minimap-marker-extent-and-four-ui-corrections.md &&
  grep -q "ADR-0065" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0065-iteration-60-the-minimap-marker-extent-and-four-ui-corrections.md &&
  test -f docs/iteration_reports/inkvault-iteration-60-report.md
'

# Iteration 61: a scrollbar track press jumps the surface, the minimap takes the editor bottom padding
# and centres on the thumb, and the scroll tween is shorter.
check "Iteration 61 a scrollbar track press jumps to the clicked position and a drag is never smoothed" bash -c 'python3 -S - <<"PY61A"
import re
from pathlib import Path

s = __import__("window_source").text()

def body(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

def tight(chunk):
    return re.sub(r"\s+", "", chunk)

# A press on the empty track names a scroll position, and the editor travels there through its own
# tween -- identical to a click on the minimap (ADR-0072). The clicked fraction is a *scrollbar*
# fraction, not a place in the minimap picture, so a press at the same screen height means the same
# progress on either surface. The old content-space click math and the older "page the surface"
# gesture are both gone.
jump = tight(body(s, "jump_scrollbar_from_pointer"))
assert "letclick_fraction=((pointer_y-origin_y)/viewport_height).clamp(0.0,1.0);" in jump, (
    "the clicked track height names a scroll fraction"
)
assert "lettarget=self.scrollbar_track_progress(visible_fraction,click_fraction);" in jump, (
    "the press must name a scrollbar position, which is the one rule the minimap shares"
)
assert (
    "ifkind==ScrollbarKind::Editor{self.animate_editor_scroll_to_progress(target,viewport_height,cx);}"
    in jump
), "the editor track press must travel through the editor own ease"
assert "self.apply_scrollbar_progress(kind,target,viewport_height,cx);" in jump, (
    "the list scrollbars take the move directly: a list has no tween in this app"
)
assert "minimap_click_progress" not in tight(s), (
    "the content-space click mapping is gone: a click names a scroll position, not a row in the picture"
)
assert "page_editor_viewport" not in jump, (
    "the editor track press no longer pages -- it travels to the clicked position"
)
assert "page_scrollbar_from_pointer" not in tight(s), (
    "the page-the-surface gesture must be gone, not merely renamed"
)

# A scroll the reader own hand drives is a direct move, never a tween: the hand is the smoothing, and
# animating under it is the "sticky" the field reported.
for name in ("update_scrollbar_drag", "update_minimap_drag"):
    drag = tight(body(s, name))
    assert "request_editor_scroll_tween" not in drag, name
    assert "request_animated_editor_scroll" not in drag, name
    assert "animate_editor_to_minimap_ratio" not in drag, name

# The minimap drag names a place in the note, and the mapping is stable because the panel is fitted
# (ADR-0069): a panel fraction names a document row directly, so nothing has to read the window the
# painter last placed -- which is what made the position chase its own tail.
minimap_drag = tight(body(s, "update_minimap_drag"))
assert "lettop=(pointer_ratio-gesture.grab_offset_fraction).clamp(0.0,travel);" in minimap_drag, (
    "the band new screen top keeps the grab point under the hand"
)
assert "lettarget=(top/travel).clamp(0.0,1.0);" in minimap_drag, (
    "p = sliderScreenTop / (H_view - H_slider)"
)
assert "last_pointer_ratio" not in tight(s), (
    "the travel model is reverted: a drag names a place, it does not accumulate a distance"
)

# The scrollbar shows no cursor of its own: the up/down arrow it used to set on hover is gone from the
# bar and from the root drag state.
assert "CursorStyle::ResizeUpDown" not in s, (
    "the scrollbar must not change the pointer: the up/down arrow is not an affordance here"
)

# The thumb drag and the track press share the two halves the drag already needed.
begin = tight(body(s, "begin_scrollbar_drag"))
assert "self.arm_scrollbar_drag(kind,pointer_y-origin_y-thumb_top,cx);" in begin, begin
update = tight(body(s, "update_scrollbar_drag"))
assert "self.apply_scrollbar_progress(drag.kind,target_progress,viewport_height,cx);" in update, update
arm = tight(body(s, "arm_scrollbar_drag"))
assert "self.scrollbar_drag=Some(ScrollbarDrag{kind,pointer_delta,});" in arm, arm
assert "self.tree_list.scrollbar_drag_started();" in arm, arm
assert "self.editor_list.scrollbar_drag_started();" in arm, (
    "the editor drag must still yield read-aloud follow"
)
progress = tight(body(s, "apply_scrollbar_progress"))
assert (
    "self.editor_scrollbar_target_offset(target_progress,viewport_height,item_count,)"
) in progress, progress
assert "self.tree_list.scroll_to(ListOffset{item_ix,offset_in_item:px(0.0),});" in progress, progress
assert "self.outline_list.scroll_to(ListOffset{item_ix,offset_in_item:px(0.0),});" in progress, (
    progress
)

# The bottom of the track is the end of the *document*, which is past the last block because of the
# editor bottom padding. The documented past-the-end request is the only move that lands there.
target_offset = tight(body(s, "editor_scrollbar_target_offset"))
assert "iftarget_progress>=0.999{" in target_offset, target_offset
assert "item_ix:item_count," in target_offset, (
    "the bottom of the track must reach the real bottom of the note, not the top of the last block"
)

# Every scrollbar wraps its thumb in a track whose press pages, and the thumb stays the track child so
# its own press wins.
shared = tight(body(s, "render_scrollbar"))
for pair in (
    "(\"tree-scrollbar-thumb\",\"tree-scrollbar-track\")",
    "(\"editor-scrollbar-thumb\",\"editor-scrollbar-track\")",
    "(\"git-history-scrollbar-thumb\",\"git-history-scrollbar-track\")",
    "(\"right-pane-scrollbar-thumb\",\"right-pane-scrollbar-track\")",
):
    assert pair in shared, (pair, shared)
assert "this.jump_scrollbar_from_pointer(kind,pointer_y,cx);" in shared, (
    "the shared track must jump to the clicked position, identical to a minimap click"
)
assert "this.begin_scrollbar_drag(kind,pointer_y,cx);" in shared, (
    "a press on the thumb itself still starts the drag"
)
assert ".child(thumb)" in shared, "the thumb must be the track child so its own press wins"

# The editor scrollbar is a free function, so it needs its own extractor: the shared `body` above stops
# at the first column-0 closing brace and then trims back to the last inner brace, which would cut the
# `.child(thumb)` that follows the track closure. Slice to the function own end instead.
editor_start = s.index("fn render_editor_surface_scrollbar(")
editor = tight(s[editor_start : s.index("\n}\n", editor_start)])
assert "id(\"editor-scrollbar-track\")" in editor, editor
assert "id(\"editor-scrollbar-thumb\")" in editor, editor
assert "jump_scrollbar_from_pointer(ScrollbarKind::Editor,pointer_y,cx);" in editor, (
    "the editor scrollbar must jump to the clicked position, identical to a minimap click"
)
assert "workspace.begin_scrollbar_drag(ScrollbarKind::Editor,pointer_y,cx);" in editor, (
    "the editor thumb press must still start the drag"
)
assert ".child(thumb)" in editor, editor
PY61A'
check "Iteration 61 the minimap is a fixed-scale map translated by the scroll progress" bash -c 'python3 -S - <<"PY61B"
import re
from pathlib import Path

ui = Path("crates/app/src/ui/minimap.rs").read_text(encoding="utf-8")
tight_ui = re.sub(r"\s+", "", ui)

# A fixed scale: one document row is MINIMAP_VISUAL_ROW_PITCH_PX device px, so the atlas is H_map and
# is translated by the drift rather than clipped to a window.
assert "letpitch=MINIMAP_VISUAL_ROW_PITCH_PXasf32;" in tight_ui, (
    "the scale is fixed; the old fit rule made the band a hairline on a long note"
)
assert "letmap_height=(total_rows*pitch)/scale_factor;" in tight_ui, (
    "the atlas is drawn at its full H_map height"
)
assert "lety=-(offset_rows*pitch)/scale_factor;" in tight_ui, (
    "the atlas is translated, so at p = 1 its bottom is the panel bottom"
)
assert "lettop=(top_rows*pitch)/scale_factor;" in tight_ui, (
    "the band top is p * (H_view - H_slider), which touches the panel top and bottom at the ends"
)
# The band position comes from the editor scrollbar own progress -- one authority for the band and
# the thumb (ADR-0072) -- and never from the atlas own rows, which is the frame that ran apart from the
# scrollbar units on a wrapped note.
assert "lettop=progress.clamp(0.0,1.0)*travel;" in tight_ui, (
    "the band must be placed by the scrollbar progress, not by the atlas own rows"
)
assert "letoffset=minimap_map_offset(viewport_start_row,top,total,panel);" in tight_ui, (
    "the drift must be measured from the row the viewport starts at"
)
# The band height is fixed during a scroll, and the band never leaves the panel.
assert "letviewport_height=((slider_rows*pitch)/scale_factor)" in tight_ui, tight_ui
# The pointer gestures go through the same geometry the painter uses.
assert "pub fn minimap_scroll_geometry(" in ui and "pub fn minimap_map_offset(" in ui
PY61B'
check "Iteration 61 the minimap marker is anchored on the scrollbar thumb centre" bash -c 'python3 -S - <<"PY61C"
import re
from pathlib import Path

window = __import__("window_source").text()
tight = re.sub(r"\s+", "", window)

# The thumb anchor is gone: the band is placed by the scrollbar progress, so it can never be pinned.
assert "minimap_marker_anchor_fraction" not in tight, (
    "the thumb anchor is what pinned the band, which is the lag the field reported"
)
assert "fnminimap_band_geometry(&self)->Option<(f32,f32,f32,f32)>{" in tight, (
    "the pointer gestures must go through the one geometry the painter uses"
)
assert (
    "let(slider,_top,offset)=crate::ui::minimap::minimap_scroll_geometry(total,start,rows,panel_rows,progress);"
    in tight
), "the geometry must be the painter own function, not a second opinion"
assert "letpanel_rows=self.minimap_texture_cache.borrow().panel_rows();" in tight, (
    "the gestures must measure against the exact panel the painter drew, not a ceiling of it"
)
assert "letprogress=self.minimap_scroll_progress();" in tight, (
    "the band and the thumb must read one progress: the editor scrollbar own"
)
assert "self.scrollbar_metrics(ScrollbarKind::Editor)" in tight, (
    "the one progress is the editor scrollbar own, which is the source of truth"
)
PY61C'
check "Iteration 61 the scroll tween keeps its length and the cadence is unchanged" bash -c 'python3 -S - <<"PY61D"
from pathlib import Path

s = __import__("window_source").text()
# Iteration 61 first shortened these to seven frames while chasing a "sticky" scroll; the field then
# reported the *transition* (a find hit, a page turn) as less pleasant, so the length is back to nine.
# The stickiness was a drag, and a drag is a direct move -- see the guard above.
assert "const EDITOR_SCROLL_TWEEN_FRAMES: u8 = 9;" in s, (
    "the app-driven scroll tween must keep its nine-frame settle"
)
assert "const MINIMAP_SCROLL_FRAMES" not in s, (
    "the minimap click tween is gone: a click goes through the scrollbar progress"
)
assert "const EDITOR_SCROLL_TWEEN_FRAME: Duration = Duration::from_millis(14);" in s, (
    "the cadence stays at about one 60 Hz frame"
)
# The curve is untouched, so a turn still decelerates and a page turn still travels one motion. Pinned
# inside `editor_scroll_eased` itself: the same expression appears again in the jump-to-top decay, so a
# bare file-wide presence check would be satisfied by the other occurrence.
curve_start = s.index("fn editor_scroll_eased(")
curve = s[curve_start : s.index("\n}\n", curve_start)]
assert "1.0 - (1.0 - t).powi(3)" in curve, (
    "the ease-out curve must not change; only its length is a decision"
)
PY61D'
check "Iteration 61 decision record and report are bundled" bash -c '
  test -f docs/adr/0066-iteration-61-scrollbar-track-jump-minimap-centring-and-a-shorter-tween.md &&
  grep -q "ADR-0066" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0066-iteration-61-scrollbar-track-jump-minimap-centring-and-a-shorter-tween.md &&
  test -f docs/adr/0067-iteration-61-correction-the-track-pages-and-a-drag-is-never-smoothed.md &&
  grep -q "ADR-0067" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0067-iteration-61-correction-the-track-pages-and-a-drag-is-never-smoothed.md &&
  test -f docs/adr/0068-iteration-61-second-correction-the-drag-travels-and-the-padding-is-rows.md &&
  grep -q "ADR-0068" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0068-iteration-61-second-correction-the-drag-travels-and-the-padding-is-rows.md &&
  test -f docs/adr/0069-iteration-61-third-correction-the-minimap-is-a-miniature-not-a-window.md &&
  grep -q "ADR-0069" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0069-iteration-61-third-correction-the-minimap-is-a-miniature-not-a-window.md &&
  test -f docs/adr/0070-iteration-61-fourth-correction-the-band-is-the-authority.md &&
  grep -q "ADR-0070" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0070-iteration-61-fourth-correction-the-band-is-the-authority.md &&
  test -f docs/adr/0071-iteration-61-fifth-correction-the-minimap-follows-the-specified-model.md &&
  grep -q "ADR-0071" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0071-iteration-61-fifth-correction-the-minimap-follows-the-specified-model.md &&
  test -f docs/iteration_reports/inkvault-iteration-61-report.md
'

# Iteration 62: the minimap band and the editor scrollbar thumb are placed by one progress, the drift is
# measured from the row the viewport starts at, and a click travels through the editor own tween while
# a drag stays a direct move.
check "Iteration 62 the minimap band and the scrollbar thumb share one progress" bash -c 'python3 -S - <<"PY62A"
import re
from pathlib import Path

ui = Path("crates/app/src/ui/minimap.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
flat = re.sub(r"\s+", "", window)

def body(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

def tight(chunk):
    return re.sub(r"\s+", "", chunk)

# The band position is the scrollbar own progress over the band free travel, so the two indicators
# cannot disagree; the frame that ran apart from the scrollbar units on a wrapped note is gone.
rule_start = ui.index("fn minimap_scroll_geometry(")
rule = ui[rule_start : ui.index("\n}\n", rule_start)]
assert "let travel = (total.min(panel) - slider).max(0.0);" in rule, rule
assert "let top = progress.clamp(0.0, 1.0) * travel;" in rule, rule
assert "progress: f32," in ui, "the progress must be an input, not re-derived from the atlas rows"

# The extent is a count of the viewport own rows and never a difference of rows: the start row saturates
# at the document last row at the bottom of a note, and subtracting it collapsed the band there.
view = window[window.index("fn minimap_viewport_rows"):window.index("fn minimap_pointer_ratio")]
assert "let span = visible_visual_rows;" in view, view
assert "(start, span)" in view, "the viewport rows must be returned as a count, not an end row"

# One panel height, the painter own exact value, published to the gestures.
assert "cache.panel_rows = panel_rows;" in ui, ui
assert "pub fn panel_rows(&self) -> f32 {" in ui, ui
assert "visible_row_capacity" not in ui, "the ceiled capacity is gone: it disagreed with the paint"

# The one progress the band reads is the editor scrollbar own, through one helper, and both the geometry
# the gestures use and the hit test the press uses read it.
assert "fnminimap_scroll_progress(&self)->f32{" in flat, flat
assert "self.scrollbar_metrics(ScrollbarKind::Editor)" in flat, flat
band = tight(body(window, "minimap_band_geometry"))
assert "letprogress=self.minimap_scroll_progress();" in band, band
assert "letpanel_rows=self.minimap_texture_cache.borrow().panel_rows();" in band, band
assert "crate::ui::minimap::minimap_scroll_geometry(total,start,rows,panel_rows,progress)" in band, (
    band
)
gesture = tight(body(window, "begin_minimap_gesture"))
assert "letprogress=self.minimap_scroll_progress();" in gesture, (
    "the marker hit test must be measured at the progress the band is painted at"
)

# The offset is bounded to H_map - H_view, so the atlas can never slide past its own end.
offset = ui[ui.index("fn minimap_map_offset("):ui.index("\n}\n", ui.index("fn minimap_map_offset("))]
assert "let max_offset = (total_rows.max(1.0) - panel_rows.max(1.0)).max(0.0);" in offset, offset
assert "(viewport_start_row - band_top_rows).clamp(0.0, max_offset)" in offset, offset
PY62A'
check "Iteration 62 a click travels through the editor tween and a drag stays a direct move" bash -c 'python3 -S - <<"PY62B"
import re
from pathlib import Path

s = __import__("window_source").text()
flat = re.sub(r"\s+", "", s)

def body(source, name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

def tight(chunk):
    return re.sub(r"\s+", "", chunk)

# A click names a scrollbar position: the clicked height becomes a progress, and the clicked point ends
# up the centre of the viewport -- the rule the three list scrollbars already used.
track = tight(body(s, "scrollbar_track_progress"))
assert "(click_fraction-visible_fraction/2.0).clamp(0.0,1.0)" in track, track

# The click travels through the editor own tween, in progress space, so the last frame reaches the real
# bottom of the note through `apply_scrollbar_progress` -- the same path a drag takes directly.
animate = tight(body(s, "animate_editor_scroll_to_progress"))
assert "forstepin1..=frames{" in animate, animate
assert "Timer::after(EDITOR_SCROLL_TWEEN_FRAME).await;" in animate, animate
assert "letframes=EDITOR_SCROLL_TWEEN_FRAMES;" in animate, (
    "the click must use the editor own tween length, not a second animation"
)
assert "editor_scroll_eased(step,frames)" in animate, (
    "the click must use the one ease curve the rest of the editor uses"
)
assert "workspace.apply_scrollbar_progress(ScrollbarKind::Editor,progress,viewport_height,cx,);" in animate, (
    "each frame must move through the one progress-to-scroll path"
)
assert "workspace.editor_scroll_tween_generation!=generation" in animate, (
    "the tween must be owned by the editor generation, so a drag or a page turn cancels it"
)
assert "self.disable_read_aloud_follow_for_manual_scroll();" in animate, (
    "a press is a manual scroll: it ends follow and drops any in-flight app tween"
)

# Both click surfaces ask for the animation, and neither asks for anything else.
gesture = tight(body(s, "begin_minimap_gesture"))
assert "self.animate_editor_scroll_to_progress(target,viewport_height,cx);" in gesture, gesture
assert "minimap_click_progress" not in flat, (
    "the content-space click mapping is gone: a click names a scroll position"
)
jump = tight(body(s, "jump_scrollbar_from_pointer"))
assert "self.animate_editor_scroll_to_progress(target,viewport_height,cx);" in jump, jump

# A drag is a direct move, never a tween: the hand is the smoothing (ADR-0067).
for name in ("update_scrollbar_drag", "update_minimap_drag"):
    drag = tight(body(s, name))
    assert "request_editor_scroll_tween" not in drag, name
    assert "request_animated_editor_scroll" not in drag, name
    assert "animate_editor_scroll_to_progress" not in drag, name
    assert "self.apply_scrollbar_progress(" in drag, (
        name + " must move the list directly, one pointer position at a time"
    )
PY62B'
check "Iteration 62 decision record and report are bundled" bash -c '
  test -f docs/adr/0072-iteration-62-one-authority-for-the-band-an-honest-drift-and-a-click-that-travels.md &&
  grep -q "ADR-0072" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0072-iteration-62-one-authority-for-the-band-an-honest-drift-and-a-click-that-travels.md &&
  test -f docs/iteration_reports/inkvault-iteration-62-report.md
'
check "Iteration 63 an editor drag names a source-line position and its round trip is the identity" bash -c 'python3 -S - <<"PY63A"
from pathlib import Path
import re
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def toplevel(name):
    start = window.index("fn " + name + "(")
    return window[start:window.index("\n}\n", start) + 3]

def code(chunk):
    # Comments are stripped before a "must not appear" assertion, or a doc comment that *names* the
    # forbidden call -- which is exactly how the reason gets recorded -- would defeat the guard. The
    # rule is about the code, not about the prose that explains why the code is what it is.
    return "\n".join(
        line for line in chunk.split("\n") if not line.lstrip().startswith("//")
    )

# Both drags name a position through the editor source-unit progress -- and neither through the pixel
# domain. ADR-0073 moved them there and ADR-0074 moved them back: `max_offset_for_scrollbar` is
# computed from `items.summary().height`, and an unmeasured `ListItem` contributes `height: px(0.)`,
# so the number describes the overdraw band rather than the document. A drag expressed in it moved the
# note by roughly `2 * EDITOR_LIST_OVERDRAW_PX` whatever the pointer did, and could not reach the end.
drag = method("update_scrollbar_drag")
assert "self.apply_scrollbar_progress(drag.kind, target_progress, viewport_height, cx);" in drag, (
    "the editor thumb names a source-line position"
)
assert "max_offset_for_scrollbar" not in drag, (
    "the drag must not move through the pixel domain, which cannot describe an unmeasured document"
)
assert "set_offset_from_scrollbar" not in drag, drag
band = method("update_minimap_drag")
assert "self.apply_scrollbar_progress(ScrollbarKind::Editor, target, viewport_height, cx);" in band, (
    "the band drag and the thumb drag are one gesture, so they name the position the same way"
)

# One row metric, and one block height, for both directions of the mapping. Two copies would be two
# chances for the round trip to stop being the identity -- and a drag that does not round-trip is a
# drag that jumps.
assert "fn editor_scrollbar_row_height(&self) -> f32 {" in window, (
    "the scrollbar row metric must have one definition"
)
metric = method("editor_scrollbar_row_height")
assert "EDITOR_SCROLL_FALLBACK_ROW_HEIGHT" in metric, metric
forward = method("editor_scrollbar_units")
assert "self.editor_scrollbar_row_height()" in forward, (
    "the forward direction must use the shared row metric"
)
assert "stable_fraction_within_block(" in forward, (
    "the forward direction must divide by the shared block height"
)

# The inverse direction, and the defect it replaces: the in-block offset used to come from GPUI
# `bounds_for_item`, which answers None for every row that has not been laid out. A drag aims past the
# rendered band immediately, so the offset collapsed to zero and the position snapped to the top of
# each block in turn -- the note advanced in steps one block tall. That is the reported jerk.
target = method("editor_scrollbar_target_offset")
assert "bounds_for_item" not in code(target), (
    "the target must not take the in-block offset from a measured row that may not exist"
)
flat_target = re.sub(r"\s+", " ", target)
assert "editor_offset_for_units(map, target_units, item_count," in flat_target, (
    "the target must name the in-block offset through the one shared inverse"
)
assert "self.editor_block_line_metric(block)" in flat_target, (
    "the inverse direction must use the same per-block line height as the forward one"
)
# The one inverse is shared with the centred find reveal, and it is where the stable-space offset is
# named. Asserted on the helper rather than on the caller, so the two callers cannot drift apart.
inverse = toplevel("editor_offset_for_units")
assert "stable_offset_within_block(target_units, range.start, block_line_height(item_ix), span)" in inverse, (
    "the target must name the in-block offset in the stable space the forward direction divides by"
)
# The end of the track must still reach the note real bottom, and only through the past-the-end request.
assert "item_ix: item_count," in flat_target, (
    "the bottom of the note is reached by the past-the-end request, not by item_count - 1"
)

# The shared helpers the two directions are written in.
height = toplevel("stable_block_height")
assert "(line_height * span as f32).max(line_height)" in height, (
    "a block height is its span of lines, never less than one line"
)
assert "range.end.saturating_sub(range.start).max(1)" in toplevel("stable_block_span"), (
    "a block that spans no source line still spans one, or the height divides by zero"
)
inverse = toplevel("stable_offset_within_block")
assert "((target_units - block_start as f32) / span as f32).clamp(0.0, 0.999)" in inverse, inverse
assert "px(stable_block_height(line_height, span) * fraction)" in inverse, (
    "the inverse must be the exact inverse of the forward fraction"
)
# The sign is part of the contract. GPUI reads `offset_in_item` as a distance *into* the block -- it
# adds it to the item start (`list.rs:333`, `:467`, `:482`), clamps it at zero (`:707`) and subtracts
# it from the item origin (`:813`) -- so a negative one does not scroll backwards, it pushes the block
# down. That was the reported "text goes down, then jumps up", once per block.
assert "-stable_block_height" not in code(inverse), (
    "the in-block offset is a distance into the block; a negative one pushes the block down"
)
assert "px(start_offset_px * remaining_factor)" in code(method("scroll_editor_to_top")), (
    "the scroll-to-top tween animates the same positive offset down to zero"
)
assert "stable_block_height(line_height, span)" in toplevel("stable_fraction_within_block"), (
    "the forward fraction must divide by the same height the inverse multiplies by"
)

# ... and the height itself must count what the block really paints, not how many source lines it
# has. The editor wraps at the readable column (ADR-0076), so a block of wrapped prose paints more
# rows than it has lines: sized by a line count it is short by the wrap factor, and a drag moves the
# note at that fraction of the pointer rate inside the block and jumps at its end.
measured = toplevel("measured_block_line_height")
assert "row.block_index != block_index" in measured, (
    "the measured line height must be taken from the block own captured lines"
)
assert "total += height;" in measured and "count += 1;" in measured, measured
assert "(count > 0).then(|| total / count as f32)" in measured, (
    "the mean of the painted lines, so a partly painted tall block is not an undercount"
)
assert "!height.is_finite() || height <= 0.0" in measured, (
    "a row with no usable height must be skipped rather than drag the mean to zero"
)
assert "fn editor_block_line_height(&self, block_index: usize) -> Option<f32> {" in window, (
    "the block line height must have one definition"
)
block_metric = method("editor_block_line_metric")
assert "self.editor_block_line_height(block_index)" in block_metric, block_metric
assert ".unwrap_or_else(|| self.editor_scrollbar_row_height())" in block_metric, (
    "the settings metric is the fallback for a block no frame has painted, not the authority"
)
forward_flat = re.sub(r"\s+", " ", forward)
assert (
    "stable_fraction_within_block( logical_top.offset_in_item, "
    "self.editor_block_line_metric(item_ix), span, )" in forward_flat
), forward_flat
# The extent stays a whole-document, per-revision quantity: the stable fallback is the viewport row
# count clamped to the document, and every frame with a capture is answered by the measured one. A
# per-frame measured height as the *authority* is what the flicker ADR-0065 forbids.
assert "let viewport_visual_rows = (viewport_height / estimated_row).max(1.0);" in forward, forward
assert "let visible_units = viewport_visual_rows.min(total_units);" in forward, (
    "the stable fallback is the viewport rows clamped to the document"
)
assert "self.editor_scrollbar_observed_units(item_count)" in method("editor_scrollbar_frame"), (
    "the measured capture is preferred over the stable fallback"
)
assert "fn a_block_is_as_tall_as_its_wrapped_lines_paint() {" in window, (
    "the wrapped-block height must be a unit test"
)

# And the identity is a test, not a hope.
assert "fn a_scrollbar_unit_survives_the_round_trip_through_a_block_offset() {" in window, (
    "the round trip must be a unit test"
)
assert "fn a_stable_block_height_is_at_least_one_row() {" in window, (
    "the block height must be a unit test"
)

# A click still travels, and only a click: the tween keeps its shared ease, its length and its
# generation, so a page turn, a find hit or a newer press still cancels it.
tween = method("animate_editor_scroll_to_progress")
assert "EDITOR_SCROLL_TWEEN_FRAMES" in tween, tween
assert "editor_scroll_eased" in tween, "the click keeps the shared ease"
assert "editor_scroll_tween_generation" in tween, (
    "the click stays keyed on the generation, so a newer gesture cancels it"
)
assert "set_offset_from_scrollbar" not in tween, (
    "the click travels rather than snapping, so it must not use a pixel-domain setter"
)
PY63A'
check "Iteration 63 follow resolves and focuses the spoken note before it moves the reader" bash -c 'python3 -S - <<"PY63B"
from pathlib import Path
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

# The one route that puts the reader in front of the spoken note. Three controls ask it -- the status
# speaker, the player To file, and turning follow on -- so the three-way tab choice is written once.
spoken = method("reveal_spoken_document")
assert "fn reveal_spoken_document(&mut self) -> bool {" in spoken, (
    "the route answers whether the spoken note ended up on screen"
)
assert "self.read_aloud.plan.as_ref().map(|plan| plan.document_id)" in spoken, spoken
assert "if self.vault.active_document == Some(document_id) {" in spoken, (
    "a note already on screen is left alone: revealing it would replace the tab the reader is in "
    "with another tab showing the same note"
)
assert "self.file_id_for_document(document_id)" in spoken, spoken
assert "self.reveal_read_aloud_file(file_id);" in spoken, (
    "the three-way tab choice is the one reveal route, not a second copy of it"
)
assert "self.vault.active_document == Some(document_id)" in spoken, (
    "the answer is read back from the vault rather than assumed"
)

# The jump is a move *inside* the note, so it must not run before the note is on screen: a caret
# written first lands in whatever note happened to be open, at an offset from another document.
follow = method("follow_read_aloud_position")
resolve = follow.index("self.reveal_spoken_document()")
scroll = follow.index("self.ensure_current_read_aloud_visible()")
assert resolve < scroll, "the note is resolved and focused before the position is applied"
assert "let on_screen = self.reveal_spoken_document();" in follow, follow
assert "if on_screen" in follow, (
    "the caret is only written when the spoken note is the one on screen"
)
assert "document.editor.set_cursor(placed, false).is_ok()" in follow, (
    "the click still places the caret at the spoken chunk"
)

# To file took the same route as the speaker. Iteration 83 folded the button into the follow
# toggle (enabling follow is itself the jump): the jump method and its row control are gone, and
# the route -- reveal through the one helper, then bring the chunk into view, never a direct
# navigation that clobbers a tab -- lives on the toggle alone. The retired control must stay
# retired; a second door would drift from this route the way the first one did.
assert "read-aloud-player-to-file" not in window, (
    "the separate To-file button must stay folded into the follow toggle"
)

# Turning follow on is the reported door: follow is a promise to keep the
# reader in front of the spoken note, so it resolves the file too rather than scrolling whichever
# note was already on screen to a line that belongs to another document.
toggle = method("set_read_aloud_follow")
assert "self.reveal_spoken_document();" in toggle, (
    "turning follow on must resolve and focus the file, not only scroll"
)
assert "self.ensure_current_read_aloud_visible();" in toggle, toggle

# A session cannot outlive the note it speaks. A plan is document-bound, and the vault prunes a clean
# document once no tab references it, so the pump ends a session whose note is gone -- before it asks
# for the plan, so no caller can look at the plan alone and believe the session is healthy.
tick = window[window.index("fn tick(&mut self"):window.index("fn drain_open_requests")]
assert "!self.vault.documents.contains_key(&plan.document_id)" in tick, (
    "the pump must notice that the note the plan names is no longer open"
)
assert "self.read_aloud_session_active()" in tick, (
    "only a live session is stopped; a finished one has nothing to end"
)
assert "self.stop_read_aloud(cx);" in tick, tick
stop = tick.index("!self.vault.documents.contains_key(&plan.document_id)")
change = tick.index("let read_aloud_change = self.read_aloud.plan.as_ref().and_then(")
assert stop < change, (
    "the session is ended before the plan is asked for, or the same frame would act on a dead plan"
)
PY63B'
check "Iteration 63 a table row draws its own highlights and answers the pointer per cell" bash -c 'python3 -S - <<"PY63C"
from pathlib import Path
import re
model = Path("crates/core/src/display_map/model.rs").read_text(encoding="utf-8")
builder = Path("crates/core/src/display_map/builder.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()

def toplevel(source, name):
    start = source.index("fn " + name + "(")
    return source[start:source.index("\n}\n", start) + 3]

# The projection records where each cell text landed, because the offsets cannot be recovered from
# the texts alone: a cell holding bold markup draws four bytes fewer than it holds.
assert "pub visible: Range<usize>," in model, (
    "a rendered cell must record the range of the row visible text it owns"
)
row = toplevel(builder, "project_table_row")
assert "visible: visible..end," in row, row
assert "runs.push(VisualRun::Hidden {" in row, (
    "the chrome between cells is hidden rather than dropped, so the bytes stay addressable for the "
    "mapping in the other direction"
)
assert "visible_run_text(&cell_runs)" in row, (
    "the cell text is the projection of the cell runs, which is what the recorded range measures"
)

# The renderer draws the row prepared text, sliced to the range the projection recorded, so the cell
# carries the row highlights: the writer selection, the search matches and the spoken chunk all
# address visible bytes of the row. A cell rebuilt from its own text has none of them, and that is
# exactly why no selection could be seen inside a table.
block = toplevel(window, "render_editor_block")
assert "StyledText::new(cell.text.clone())" not in block, (
    "a cell must not be rebuilt from its own text, which carries no highlights at all"
)
flat = re.sub(r"\s+", " ", block)
assert "let slice = prepared.text.get(cell.visible.clone()).unwrap_or(\"\");" in flat, (
    "the cell draws the row prepared text at the range the projection recorded for it"
)
assert (
    "let mut highlights = clip_highlights(&prepared.highlights, segment_visible.clone());" in flat
), "the row highlights are rebased onto the cell line rather than discarded"
assert "let content = StyledText::new(head.to_owned()).with_highlights(highlights);" in flat, flat
# A cell broken by `<br>` is drawn as one box per line, and each box registers its own pointer
# geometry (iteration 105). One canvas for the whole cell made every line claim the same rectangle,
# so a click on the second line was answered by the first line layout and the caret landed at the
# end of the line above.
assert "let mut line_view = div() .relative() .w_full() .min_h(px(table_line_height)) .flex_none();" in flat, (
    "each line of a cell is a box of its own, one line tall, so a trailing break is a visible line"
)
assert "cell_view = cell_view.child(line_view);" in flat, (
    "the line box is what the cell stacks, not the bare text"
)
# The add-row band is a sibling below the bordered row, never a child inside its border box: inside,
# the row bottom border was drawn under the band while the column rules stopped at the top of it, so
# the table looked like it was missing its own bottom edge.
assert "let mut frame = div() .w(px(table_width)) .flex() .flex_col() .group(table_hover_group.clone()) .child(row.child(strip));" in flat, (
    "the band lives outside the border box, or the column rules stop short of the bottom line"
)
assert "style.font_weight = Some(FontWeight::BOLD);" in flat, (
    "the header weight is written onto the row highlights, not added as a competing range"
)
assert "cell_capture.borrow_mut().push(EditorPointerCellLayout {" in flat, (
    "each cell records where it was painted, so the pointer can be measured against it"
)
assert "cells: cell_geometries," in flat, (
    "the row carries its cells instead of a layout of its own"
)

# A rendered table row has no layout of its own -- the table places the cells, so the second column
# glyphs are not where a layout of the concatenated cells would put them. The cell under the pointer
# answers for the row, and the nearest cell answers for the row chrome.
resolve = toplevel(window, "source_offset_for_pointer_row")
assert "pointer_cell_for_point(&row.cells.borrow(), point)" in resolve, resolve
assert "Some(&cell.layout)" in resolve and "cell.visible_offset" in resolve, (
    "the cell the pointer chose names the byte, through its own layout and offset"
)
assert "PointerScope::Segment" in resolve, (
    "a cell click is a segment click, so the cell own layout edge is the row edge"
)
assert "source_offset_for_pointer(" in resolve and "row.layout.as_ref()" in resolve, (
    "a row with no cells still falls back to its own layout"
)
assert "PointerScope::WholeRow" in resolve, (
    "the fallback answers for the whole row, because there is no cell to scope it to"
)
choose = toplevel(window, "pointer_cell_for_point")
assert "cell.bounds.contains(&point)" in choose, "the cell whose box contains the point wins"
assert "pointer_cell_horizontal_distance(left, point)" in choose, (
    "failing that the nearest cell answers, so a click on a column divider still names a byte"
)

# The property the renderer rests on, asserted rather than assumed, over a bold cell, escaped pipes,
# CJK and an empty cell. The apostrophe is built rather than typed: a literal one closes the shell
# string this guard body lives in.
q = chr(39)
golden = Path("crates/core/tests/display_map_golden.rs").read_text(encoding="utf-8")
assert "fn a_rendered_table_row_visible_text_is_exactly_its_cells()" in golden, (
    "the row visible text equals the cells concatenated must be a test, not an assumption"
)
assert "the row" + q + "s visible text is its cells concatenated" in golden, golden
assert "a cell" + q + "s visible range must begin where the previous one ended" in golden, (
    "the ranges must tile the row visible text, or a cell would draw another cell bytes"
)

# And the cell choice is unit-tested on its own: turning a choice into a byte needs a text system,
# but deciding which cell answers does not.
assert "fn a_table_row_answers_with_the_cell_under_the_pointer()" in window, (
    "the per-cell pointer choice must be a unit test"
)
PY63C'
check "Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the accent padlock" bash -c 'python3 -S - <<"PY63D"
from pathlib import Path
import re
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def flat(chunk):
    return re.sub(r"\s+", " ", chunk)

# The breadcrumb is the header own handle on reading mode: a double click toggles the lock, and the
# topbar already tints itself while read-only is on -- so the header both says the mode and changes it,
# and no new control has to be found in the bar crowded right-hand cluster.
#
# The gesture is bound on the **trail**, the row that fills the middle of the bar -- not on the file-name
# segment it used to sit on. The reader reported the double click dead while double-clicking the
# breadcrumb, and the name is the smallest part of that row while the path segments, the separators
# and the modified label carry nothing. Pinning the row is also what makes the assertion below
# checkable: the gesture is either on the row or back on the segment, and the second case is refused.
crumbs = flat(method("render_document_breadcrumbs"))
assert (
    "on_mouse_down( MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| { "
    "if event.click_count >= 2 { this.toggle_read_only_mode(cx); } }), )" in crumbs
), "a double click on the breadcrumb must toggle read-only mode"
assert "Double-click: read-only mode" in crumbs, (
    "the gesture must be named where the file title is, or it is invisible until it is known"
)
trail_start = crumbs.index("let mut trail = div()")
trail_chain = crumbs[trail_start:crumbs.index(".text_size(", trail_start)]
assert (
    "on_mouse_down( MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| { "
    "if event.click_count >= 2 { this.toggle_read_only_mode(cx); } }), )" in trail_chain
), "the double click must be bound on the trail row, not only on the clipped file-name segment"
assert ".id(\"breadcrumb-trail\")" in trail_chain, (
    "the trail needs its own id so the row is a hitbox of its own and not an anonymous flex box"
)
# ... and the gesture must NOT be back on the file-name branch. Both halves matter: the first alone is
# satisfied by a binding anywhere in the function, including the segment that did not answer.
branch_start = crumbs.index("let item = if is_file {")
branch = crumbs[branch_start:crumbs.index("} else {", branch_start)]
assert "on_mouse_down" not in branch, (
    "the file-name segment must not carry the gesture; the row has to answer for the whole breadcrumb"
)
# The row is also deliberately not a native drag region: iteration 22 settled that native window
# movement belongs on explicit *blank* regions -- the traffic-light pad and the empty-breadcrumb
# placeholders -- never on a parent that owns a gesture.
assert "window_control_area(WindowControlArea::Drag)" not in trail_chain, (
    "the breadcrumb row must not be a drag region, because it owns a gesture"
)

# A double click on a tab locks or unlocks it -- the gesture the tab strip empty area already answers.
tabs = flat(method("render_tabbar"))
assert (
    "if event.click_count >= 2 { this.toggle_tab_lock(tab_id, cx); }" in tabs
), "a double click on a tab must toggle its lock"
assert "this.begin_tab_drag_candidate(tab_id, event.position);" in tabs, (
    "the same press also starts the drag candidate, so the lock gesture and the drag share one press"
)
assert "fn toggle_tab_lock(&mut self, tab_id: TabId, cx: &mut Context<Self>) {" in window, (
    "the tab lock must have one toggle, shared by the gesture and the context menu"
)

# A locked tab carries its own statement, and the padlock is what carries it. Locking a tab and
# read-only mode are INDEPENDENT facts -- a tab can be frozen while the vault is writable and the
# vault can be read-only with nothing locked -- so the tab strip must not paint read-only at all and
# the wash must not be gated on a tab lock. The ground is the theme own active or inactive surface,
# full stop; the violet belongs to the 12 px padlock, which is a glyph and so takes the hue at full
# strength rather than the bar 16 percent wash.
# Iteration 64 replaced the literal ground expression with `tab_ground`, which is the theme own
# surface plus this tab own colour label. The invariant the original assertion protected -- no wash,
# no read-only anywhere in the strip -- is unchanged and is still asserted above.
# Iteration 91 moved the colour out of the ground: `tab_ground` now answers the active flag alone and
# the label is a stripe (ADR-0153), so what this pins is that the strip still paints its ground
# through the one helper and never inlines a literal.
assert "bg(tab_ground(active))" in tabs, (
    "a tab ground is the theme surface and nothing else"
)
assert "bg(tab_label_stripe(color, active))" in tabs, (
    "and the tab own colour is a faded stripe inside it, not a second ground"
)
assert "topbar_surface" not in tabs, (
    "the tab strip must not borrow the header read-only wash; a locked tab and read-only are different"
)
assert "read_only" not in tabs, (
    "the tab lock must be independent of read-only mode: no read-only flag may gate anything in a tab"
)
assert "icons::icon( icons::LOCK, 12.0, crate::ui::shell::locked_icon_color(), )" in tabs, (
    "the padlock on a locked tab must be drawn by the shell padlock helper, not an inline literal"
)
# Iteration 93 turned the padlock grey (ADR-0170). The shape of the glyph carries the statement;
# the accent means "this is the active one", and a lock is a property, not an activation. What is
# pinned here is the one carrier: every padlock asks the helper, and the helper answers the muted
# icon role. (No apostrophes in this block: it lives inside a single-quoted bash string.)
shell = flat(Path("crates/app/src/ui/shell.rs").read_text(encoding="utf-8"))
assert "pub const READ_ONLY_TOPBAR_TINT: ThemeColorToken =" in shell, (
    "the read-only wash must be a theme role, not a fixed literal"
)
assert "pub fn locked_icon_color() -> Hsla { Hsla::from(ICON_MUTED.rgba()) }" in shell, (
    "the padlock is the standard muted icon grey, like the other secondary glyphs of the strip"
)
assert "Hsla::from(READ_ONLY_TOPBAR_TINT)" not in shell, (
    "the padlock must not take the wash; a wash over a 12 px glyph is a muddy grey"
)
# ... and the header still carries read-only on its own, which is the whole reason the tab strip does
# not have to.
assert "bar_surface(BG_TAB_BAR, read_only)" in flat(method("render_topbar")), (
    "the header must still carry the read-only tint, on its own surface, with no help from the tabs"
)
PY63D'
check "Iteration 63 a hand drag is painted where it wrote and a block is as tall as it paints" bash -c 'python3 -S - <<"PY63E"
from pathlib import Path
import re
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def toplevel(name):
    start = window.index("fn " + name + "(")
    return window[start:window.index("\n}\n", start) + 3]

def chain(chunk):
    # rustfmt may put a receiver on a line of its own, so flattening leaves "self .field". Collapse
    # it back, or the assertion names a line break instead of the chain it claims to name.
    return re.sub(r"\s+", " ", chunk).replace(" .", ".")

# One gesture, one owner: the editor thumb drag and the minimap band drag are the same hand on the
# same surface, so one predicate answers for both. The three list scrollbars are a different surface
# and must NOT be swept in -- their rows are one fixed height, so nothing about this applies to them.
owns = method("editor_scroll_owned_by_hand")
owns_flat = chain(owns)
assert "self.scrollbar_drag" in owns_flat, owns_flat
assert ".is_some_and(|drag| drag.kind == ScrollbarKind::Editor)" in owns_flat, (
    "the editor thumb drag owns the editor scroll"
)
assert "self.minimap_pointer_gesture" in owns_flat, owns_flat
assert ".is_some_and(|gesture| gesture.dragging)" in owns_flat, (
    "the minimap band drag owns the editor scroll too, because it writes the same position"
)
assert "ScrollbarKind::Tree" not in owns and "ScrollbarKind::RightPane" not in owns, (
    "the fixed-height list scrollbars are not part of this rule"
)

# A wheel and a drag must not share an authority. A wheel moves the list by a fixed small step, so the
# previous prepaint capture is a few pixels behind and is the better answer besides. A drag maps the
# pointer absolute position, so one frame can move the list a whole screenful: the capture then names
# where the viewport was, and the thumb and the minimap band are painted there and snap forward on the
# next frame -- the reported jerk-correction with the other indicator catching up.
authority = method("editor_position_authority")
authority_flat = re.sub(r"\s+", " ", authority)
assert "if self.editor_scroll_owned_by_hand() {" in authority_flat, authority_flat
assert "EditorPositionAuthority::Stable" in authority_flat, (
    "a hand on the scroll takes the position from the stable units the drag itself wrote"
)
assert "EditorPositionAuthority::Measured" in authority_flat, (
    "everything else keeps the measured capture, which is the wheel answer ADR-0039 chose"
)
enum_start = window.index("enum EditorPositionAuthority {")
enum_end = window.index("\n}", enum_start)
enum = window[enum_start:enum_end]
assert "Measured," in enum and "Stable," in enum, enum

# The resolver itself: the position follows the authority, and the end-of-document claim does NOT --
# only a measurement can know the tail is on screen, and dropping it while a hand drags would put the
# bottom of the track out of reach (the regression ADR-0074 had to fix once already).
units = toplevel("editor_scrollbar_frame_units")
assert "position: EditorPositionAuthority," in units, (
    "the resolver must be told which authority names the position"
)
assert "EditorPositionAuthority::Measured => observed_top_units," in units, units
assert "EditorPositionAuthority::Stable => stable_top_units," in units, units
# Iteration 81 (ADR-0104): the capture supplies **both** numbers, so the pattern names both. The end
# claim is still passed through unchanged whichever authority names the position, and the extent is
# the captured one either way -- a thumb whose length changes with the authority cannot round-trip.
assert "Some((observed_top_units, observed_visible_units, at_real_bottom))" in units, (
    "the end claim and the extent must both come from the capture even when the position does not"
)
assert "(top, observed_visible_units, at_real_bottom)" in units, (
    "the authority chooses the position; the capture still supplies the extent and the end claim"
)
assert "None => (stable_top_units, stable_visible_units, false)," in units, (
    "with no capture at all both authorities agree, so the choice cannot empty a frame"
)

# Both indicators read the same resolver, so they cannot disagree about who owns the scroll. The
# resolver is the one place the authority is consulted; the two surfaces ask it rather than each
# asking the authority themselves (iteration 81, ADR-0104).
assert "self.editor_position_authority()," in method("editor_scrollbar_frame"), (
    "the one resolver must consult the authority"
)
for surface in ("scrollbar_metrics", "minimap_viewport_rows"):
    assert "self.editor_scrollbar_frame(" in method(surface), (
        f"{surface} must resolve through the one resolver"
    )
    assert "editor_position_authority(" not in method(surface), (
        f"{surface} must not consult the authority behind the resolver"
    )

# And the rule is a test, not a hope.
assert "fn a_hand_drag_names_its_own_position_and_keeps_the_end_claim() {" in window, (
    "the drag position authority must be a unit test"
)
PY63E'
check "Iteration 63 decision record and report are bundled" bash -c '
  test -f docs/adr/0073-iteration-63-a-drag-in-pixels-a-reveal-before-the-jump-and-a-table-that-selects.md &&
  grep -q "ADR-0073" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0073-iteration-63-a-drag-in-pixels-a-reveal-before-the-jump-and-a-table-that-selects.md &&
  test -f docs/adr/0074-iteration-63-correction-a-drag-names-a-source-line-position-and-the-round-trip-is-the-identity.md &&
  grep -q "ADR-0074" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0074-iteration-63-correction-a-drag-names-a-source-line-position-and-the-round-trip-is-the-identity.md &&
  test -f docs/adr/0075-iteration-63-second-correction-the-in-block-offset-is-a-distance-into-the-block.md &&
  grep -q "ADR-0075" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0075-iteration-63-second-correction-the-in-block-offset-is-a-distance-into-the-block.md &&
  test -f docs/adr/0076-iteration-63-third-correction-a-drag-is-painted-where-it-wrote-and-a-block-is-as-tall-as-it-paints.md &&
  grep -q "ADR-0076" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0076-iteration-63-third-correction-a-drag-is-painted-where-it-wrote-and-a-block-is-as-tall-as-it-paints.md &&
  test -f docs/adr/0077-iteration-63-fourth-correction-a-locked-tab-and-read-only-mode-are-different-states.md &&
  grep -q "ADR-0077" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0077-iteration-63-fourth-correction-a-locked-tab-and-read-only-mode-are-different-states.md &&
  test -f docs/iteration_reports/inkvault-iteration-63-report.md
'

# Iteration 64: the Git family and the padlock take the theme accent, the read-only wash becomes a
# theme role, a rename lane measures its own width, the filter fields paint their selection, a tab
# carries a persisted colour label, and the code-copy control is hit at a size it is not drawn at.
check "Iteration 64 the Git surfaces and the padlock take the accent and the wash is a theme role" bash -c 'python3 -S - <<"PY64A"
from pathlib import Path
import re
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def flat(chunk):
    return re.sub(r"\s+", " ", chunk)

# The Git controls speak the accent, and the preview state keeps the warning colour: "you are looking
# at the past" is not the same statement as "this file is changed".
nav = flat(method("render_git_navigation_controls"))
assert (
    "let history_color = if preview { WARNING } else if changed { ACCENT } else { TEXT_MUTED };"
    in nav
), "a changed file must be named with the accent, and a preview must keep the warning colour"
assert "border_color(ACCENT.with_alpha(0.42))" in nav, (
    "the open history toggle must be outlined with the accent"
)
assert "LINK" not in nav, "a Git control must not speak the link blue"

popup = flat(method("render_git_history_popup"))
assert "icons::icon(icons::PLAY, 14.0, ACCENT)" in popup, (
    "the per-row restore glyph must be the accent"
)
assert "border_color(ACCENT) .text_color(ACCENT)" in popup, (
    "the Commit now button must be outlined and lettered with the accent"
)
assert "LINK" not in popup, "the history popup must not speak the link blue"

callout = flat(method("render_git_sidebar_callout"))
assert "initialize_git_repo" in callout, "the guard must be looking at the Git callout"
assert "border_color(ACCENT) .text_color(ACCENT)" in callout, (
    "Initialize Git must be outlined and lettered with the accent"
)
assert "LINK" not in callout, "the Git callout must not speak the link blue"

# The padlock is the muted icon grey (ADR-0170, superseding the accent in this record), and the wash is
# a role the bar blends.
shell = flat(Path("crates/app/src/ui/shell.rs").read_text(encoding="utf-8"))
assert "pub fn locked_icon_color() -> Hsla { Hsla::from(ICON_MUTED.rgba()) }" in shell, (
    "the padlock on a locked tab is the standard muted icon grey"
)
assert (
    "pub const READ_ONLY_TOPBAR_TINT: ThemeColorToken = "
    "ThemeColorToken(ThemeColorRole::ReadOnlyTopbarTint);" in shell
), "the read-only wash must be a theme role, not a fixed literal"
assert "base.blend(READ_ONLY_TOPBAR_TINT.rgba())" in shell, (
    "the bar must composite the role over its own ground"
)
assert "LOCKED_VIOLET" not in shell, "the shared hue literal is deleted"

# ... and nowhere else in the crate, because a second carrier of the deleted literal is exactly the
# drift the deletion was meant to prevent.
for source in sorted(Path("crates").rglob("*.rs")):
    text = source.read_text(encoding="utf-8")
    assert "LOCKED_VIOLET" not in text, f"{source} still names the deleted hue literal"

theme_mod = flat(Path("crates/app/src/theme/mod.rs").read_text(encoding="utf-8"))
assert "ReadOnlyTopbarTint," in theme_mod, "the role must join the semantic role list"
assert "ThemeColorRole::ReadOnlyTopbarTint => self.read_only_topbar_tint," in theme_mod, (
    "the role must resolve to the new field"
)

model = flat(Path("crates/app/src/theme/model.rs").read_text(encoding="utf-8"))
assert "pub read_only_topbar_tint: Rgba," in model, "the palette must carry the role"
assert model.count("read_only_topbar_tint: DEFAULT_READ_ONLY_TOPBAR_TINT,") >= 2, (
    "both built-in palettes must default to the violet the shell used to hard-code"
)
assert "#[serde(rename = \"read_only.topbar_tint\")]" in model, "the JSON override key"
assert "apply!(read_only_topbar_tint, \"read_only.topbar_tint\");" in model, "the apply! key"
assert (
    "pub const DEFAULT_READ_ONLY_TOPBAR_TINT: Rgba = Rgba { r: 130.0 / 255.0, "
    "g: 80.0 / 255.0, b: 223.0 / 255.0, a: 0.16, };" in model
), "the default must be the old violet at 16 percent, or every existing theme changes colour"

aurora = flat(Path("crates/app/assets/themes/inkvault-aurora.json").read_text(encoding="utf-8"))
assert aurora.count("\"read_only.topbar_tint\"") == 2, (
    "both Aurora appearances must name their own cast"
)
assert "\"read_only.topbar_tint\": \"#65B8FF29\"" in aurora, "Aurora Night names a blue"
assert "\"read_only.topbar_tint\": \"#1769AA29\"" in aurora, "Aurora Day names a blue"
classic = Path("crates/app/assets/themes/inkvault-classic.json").read_text(encoding="utf-8")
assert "read_only.topbar_tint" not in classic, (
    "Classic must fall back to the built-in default, or the portable variant stops matching it"
)
PY64A'

check "Iteration 64 a rename lane measures its own width instead of estimating it" bash -c 'python3 -S - <<"PY64B"
from pathlib import Path
import re
window = __import__("window_source").text()
w = re.sub(r"\s+", " ", window)

assert "rename_lane_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>," in w, (
    "the lane needs its own captured-bounds cell"
)
assert "rename_lane_bounds: Rc::new(RefCell::new(None))," in w, "and it must be constructed"

assert (
    "fn rename_lane_width(captured: Option<Bounds<Pixels>>, estimate: f32) -> f32 {" in w
), "one helper decides between the measurement and the estimate"
assert (
    "captured .map(|bounds| f32::from(bounds.size.width)) .filter(|width| *width > 1.0) "
    ".unwrap_or(estimate) .max(1.0)" in w
), "a degenerate capture is not a measurement, and a lane is never zero wide"

# Both list lanes ask the helper, and both capture their own width.
assert w.count("*rename_lane_bounds.borrow()") == 2, (
    "the tree lane and the flat lane must both read the measured width"
)
assert w.count("*lane_bounds.borrow_mut() = Some(bounds);") == 2, (
    "the tree lane and the flat lane must both capture their own painted bounds"
)
assert w.count(".child(lane_capture)") == 2, (
    "both capture canvases must actually be children of the lane they measure"
)
assert "let rename_lane_bounds = self.rename_lane_bounds.clone();" in w, (
    "the row closure must capture the cell, not borrow it"
)
# The estimate survives as the first-frame fallback, and the inline title keeps its own seam.
assert w.count("(sidebar_width - fixed_width).max(48.0),") >= 2, (
    "the old estimate must survive as the fallback, or the first frame of every rename shows nothing"
)
assert "inline_title_bounds" in w, "the editor lane keeps its own measured seam"
PY64B'

check "Iteration 64 a filter field paints its selection" bash -c 'python3 -S - <<"PY64C"
from pathlib import Path
import re
window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def flat(chunk):
    return re.sub(r"\s+", " ", chunk)

field = flat(method("render_filter_field"))
assert "selection_highlight_halves(" in field, (
    "the field must ask where the highlight falls before it builds the halves"
)
assert "with_highlights(before_highlights)" in field, "the text before the caret must be styled"
assert "with_highlights(after_highlights)" in field, "the text after the caret must be styled"
assert "background_color: Some(Hsla::from(EDITOR_SELECTION_BG))," in field, (
    "the selection must use the shell own selection role, the one the search field uses"
)
assert "let before = query[..caret_byte].to_owned();" not in field, (
    "the query must be built as styled text, not as plain children"
)

halves = flat(method("selection_highlight_halves"))
assert "if selection_start_byte >= selection_end_byte { return (None, None); }" in halves, (
    "an empty selection marks nothing"
)
assert "Some(0..selection_end_byte.saturating_sub(selection_start_byte))" in halves, (
    "a reversed selection lies wholly after the caret, relative to that half"
)
assert "(Some(selection_start_byte..selection_end_byte), None)" in halves, (
    "a forward selection lies wholly before the caret"
)
assert "a reversed selection begins on the caret" in halves, (
    "the direction the split relies on must be asserted, not assumed"
)
assert "a forward selection ends on the caret" in halves, (
    "and so must the other direction"
)
PY64C'

check "Iteration 64 a tab carries a persisted colour label, its ground answers only the active flag and the label is a stripe (iteration 91)" bash -c 'python3 -S - <<"PY64D"
from pathlib import Path
import re
model_rs = re.sub(
    r"\s+",
    " ",
    Path("crates/app/src/models/vault_model.rs").read_text(encoding="utf-8"),
)
assert "pub color: Option<TreeLabelColor>," in model_rs, "the tab must carry its own label"
assert (
    "pub fn tab_color(&self, tab_id: TabId) -> Option<TreeLabelColor> {" in model_rs
), "one reader for the label"
assert (
    "pub fn set_tab_color(&mut self, tab_id: TabId, color: Option<TreeLabelColor>) -> bool {"
    in model_rs
), "one writer for the label"
assert "fn tab_color_in(tabs: &[NavigationTab], tab_id: TabId) -> Option<TreeLabelColor> {" in model_rs, (
    "the rule must be testable without a vault"
)
assert "fn set_tab_color_in(" in model_rs, "and so must the writer"
assert "color: tab.color," in model_rs, "the tab must be written back into the session"
assert "color: flow.color," in model_rs, "and read back out of it"
assert model_rs.count("color: None,") >= 3, (
    "a new tab, an empty tab and a legacy open_tabs restore all start uncoloured"
)

session = re.sub(
    r"\s+", " ", Path("crates/core/src/session.rs").read_text(encoding="utf-8")
)
assert "#[serde(default)] pub color: Option<TreeLabelColor>," in session, (
    "a session written before tab colours existed must deserialise in place"
)
assert "use crate::vault::TreeLabelColor;" in session, "the shared label enum"

window = __import__("window_source").text()

def method(name):
    start = window.index("fn " + name + "(")
    rest = window[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return window[start:start + 1 + end]

def flat(chunk):
    return re.sub(r"\s+", " ", chunk)

w = flat(window)
# Iteration 91, item 2 retired the wash this guard was written against: the label is a stripe now
# and the ground answers only *which tab is active*. The assertions follow the superseding record
# (ADR-0153) rather than being deleted, so the "one helper decides a tab ground" claim survives.
assert "fn tab_ground(active: bool) -> Rgba {" in w, (
    "one helper decides a tab ground"
)
assert "TAB_LABEL_TINT_ALPHA" not in w, (
    "a label must not tint a tab ground any more: that is the colour change on inactivity the"
    " reader asked to remove"
)
assert "fn tint_tab_ground" not in w, "the blend is gone with the tint"
# Iteration 91 second correction (ADR-0164): the stripe is faded and a hairline. The fade is
# composited into the tab own ground -- an opaque answer, decided here rather than left to the
# compositor -- and the active tab carries the stronger of the two.
assert "pub(super) const TAB_LABEL_STRIPE_WIDTH: f32 = 1.5;" in w, (
    "a labelled tab paints a hairline stripe"
)
assert "fn tab_label_stripe(color: TreeLabelColor, active: bool) -> Rgba {" in w, (
    "one helper decides the colour of the stripe, from the swatch and the state"
)
assert "pub(super) const TAB_LABEL_STRIPE_ALPHA: f32 = 0.28;" in w
assert "pub(super) const TAB_LABEL_STRIPE_ALPHA_ACTIVE: f32 = 0.62;" in w
stripe = method("tab_label_stripe")
assert "tab_ground(active).blend(faded_swatch(color, active))" in stripe, (
    "the stripe is the swatch faded into the ground it is drawn on, not a translucent quad"
)
assert "fn faded_swatch(color: TreeLabelColor, active: bool) -> Rgba {" in w
assert "fn vertical_tab_label_stripe(color: TreeLabelColor, active: bool) -> Rgba {" in w, (
    "a vertical row composites over the sidebar grounds, which are not the strip own"
)

tabs = flat(method("render_tabbar"))
assert "let tab_color = tab.color;" in tabs, "the strip must read the label"
assert ".bg(tab_ground(active))" in tabs, (
    "and paint the ground through the helper, from the active flag alone"
)
assert ".when_some(tab_color, |row, color| {" in tabs, (
    "the label is a conditional child, so an unlabelled tab is unchanged"
)
assert ".h(px(TAB_LABEL_STRIPE_WIDTH))" in tabs, "the stripe runs along the top edge of the tab"
assert ".bg(tab_label_stripe(color, active))" in tabs, (
    "and is painted in the faded colour of the label, stronger on the tab being read"
)
assert "border_t_" not in tabs, (
    "a border would add height: the reader asked for a stripe inside the tab, not a thicker tab"
)
assert "read_only" not in tabs, "the strip still says nothing about read-only"
assert "topbar_surface" not in tabs, "and still borrows no header wash"

menu = flat(method("render_context_menu"))
assert "\"context-tab-label-picker\"" in menu, "the tab menu must carry the swatch row"
assert "\"context-tab-label-clear\"" in menu, "with a cross that clears the label"
assert "context-tab-label-{}-{color:?}" in menu, "and one id per swatch, per tab"
assert "this.set_tab_color(tab_id, Some(color), cx);" in menu, "a swatch sets the label"
assert "this.set_tab_color(tab_id, None, cx);" in menu, "the cross clears it"
assert "for color in TREE_LABEL_OPTIONS {" in menu, (
    "the tab must offer the same fixed swatches the file menu does"
)
PY64D'

check "Iteration 64 the code-copy control is hit at a size it is not drawn at" bash -c 'python3 -S - <<"PY64E"
from pathlib import Path
import re
window = __import__("window_source").text()
w = re.sub(r"\s+", " ", window)
start = w.index("if let Some(copy_range)")
# Iteration 97 folded the old image branch into a `picture` closure, so the anchor that ended this
# region moved with it; the region is still "the copy control, up to the next branch".
end = w.index("} else if let Some(picture) = collapsed_picture.take()", start)
region = w[start:end]

assert "code-copy-group-" in region, "the label and its cover must share a hover group"
assert (
    ".group(SharedString::from(format!(\"code-copy-group-{index}\")))" in region
), "the group must be opened on the control"
assert (
    ".group_hover( SharedString::from(format!(\"code-copy-group-{index}\")), "
    "|style| style.bg(BG_HOVER).text_color(TEXT), )" in region
), "the hover feedback must stay on the label, not move out to the cover"
assert (
    ".id(SharedString::from(format!(\"code-copy-{index}\"))) .absolute()" in region
), "the cover is what carries the id, and it is absolutely positioned"
assert ".top(px(-4.0)) .bottom(px(-4.0))" in region, (
    "the cover must be taller than the one-line control on both sides"
)
assert ".right(px(-6.0))" in region, "and wider on the right"
assert ".left(px(-3.0))" in region, (
    "the left inset must stay inside the row gap (gap_1 is 4px), or the cover would swallow the "
    "language chip beside it"
)
assert ".cursor_pointer()" in region, "the cover is the cursor target"
assert "on_click" in region, "and the click target"
PY64E'

check "Iteration 64 decision record and report are bundled" bash -c '
  test -f docs/adr/0078-iteration-64-the-git-surfaces-and-the-padlock-take-the-accent-and-the-wash-is-a-theme-role.md &&
  grep -q "ADR-0078" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0078-iteration-64-the-git-surfaces-and-the-padlock-take-the-accent-and-the-wash-is-a-theme-role.md &&
  test -f docs/adr/0079-iteration-64-second-a-rename-lane-measures-its-own-width.md &&
  grep -q "ADR-0079" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0079-iteration-64-second-a-rename-lane-measures-its-own-width.md &&
  test -f docs/adr/0080-iteration-64-third-the-filter-field-paints-its-selection.md &&
  grep -q "ADR-0080" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0080-iteration-64-third-the-filter-field-paints-its-selection.md &&
  test -f docs/adr/0081-iteration-64-fourth-a-tab-carries-a-persisted-colour-label.md &&
  grep -q "ADR-0081" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0081-iteration-64-fourth-a-tab-carries-a-persisted-colour-label.md &&
  test -f docs/adr/0082-iteration-64-fifth-the-code-copy-control-is-hit-at-a-size-it-is-not-drawn-at.md &&
  grep -q "ADR-0082" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0082-iteration-64-fifth-the-code-copy-control-is-hit-at-a-size-it-is-not-drawn-at.md &&
  test -f docs/adr/0083-iteration-64-sixth-the-command-chooser-is-measured-in-the-unit-its-text-is-measured-in.md &&
  grep -q "ADR-0083" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0083-iteration-64-sixth-the-command-chooser-is-measured-in-the-unit-its-text-is-measured-in.md &&
  test -f docs/iteration_reports/inkvault-iteration-64-report.md
'

# Iteration 65 (ADR-0084): the Git-history popup hangs from its icon at the tab strip's own y; a
# numeric-marker link label is annotated once; the editor scrollbar's visible extent accounts for the
# editor's wrap; and the managed Temporary-files workspace maps virtual names, withholds its tree,
# defaults to the flat list, closes a mirror from the row, and drops the path operations from its menu.
check "Iteration 65 the Git-history popup starts at the top bar and overlaps the tab strip" bash -c '
  python3 -S - <<"PY65A"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn render_git_history_popup")
end = s.index("fn render_external_close_prompt", start)
popup = s[start:end]
assert "let popup_top = NORMAL_TOPBAR_HEIGHT + GIT_HISTORY_POPUP_GAP;" in popup
assert "TABBAR_HEIGHT" not in popup, "the popup must not be pushed below the tab strip"
assert ".top(rems(popup_top / 16.0))" in popup
assert ".right(rems(git_popup_right / 16.0))" in popup
PY65A'

check "Iteration 65 a numbered-marker link label is annotated once" bash -c '
  gq -q "fn is_numbered_reference_label" crates/markdown-cleanup/src/lib.rs &&
  gq -q "is_numbered_reference_label(trimmed)" crates/markdown-cleanup/src/lib.rs &&
  gq -q "a_numeric_marker_label_is_not_duplicated_in_the_annotation" crates/markdown-cleanup/src/lib.rs
'

check "Iteration 65 the editor scrollbar extent accounts for the editor wrap factor" bash -c '
  python3 -S - <<"PY65C"
from pathlib import Path
s = __import__("window_source").text()
# Iteration 81 (ADR-0104) superseded the wrap-aware extent: the factor is no longer modelled, it is
# measured. The helper is gone, and the extent the thumb is drawn with is the capture.
assert "fn wrap_aware_visible_units(" not in s
units = s[s.index("fn editor_scrollbar_units"):s.index("/// Returns `(origin_y", s.index("fn editor_scrollbar_units"))]
assert "wrap_aware_visible_units(" not in units
assert "snapshot.source_line_count as usize == map.source_line_count" not in units
assert "the_scrollbar_extent_and_top_are_measured_one_line_at_a_time" in s
assert "fn observed_line_contribution(" in s
PY65C'

check "Iteration 65 the managed Temporary-files workspace maps virtual names and is a flat name-only view" bash -c '
  gq -q "fn is_temporary_workspace" crates/app/src/ui/window &&
  gq -q "fn external_entry_statuses" crates/app/src/ui/window &&
  gq -q "fn flat_node_display_name" crates/app/src/ui/window &&
  gq -q "flat-file-status-" crates/app/src/ui/window &&
  gq -q "The file tree view is not available in Temporary files mode." crates/app/src/ui/window &&
  gq -q "sidebar_panel_mode: if external_workspace.is_some()" crates/app/src/ui/window
'

check "Iteration 65 the tree context menu withholds folder rename move and trash in the managed workspace" bash -c '
  python3 -S - <<"PY65D"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("ContextMenuTarget::Tree(file_id, view) =>")
end = s.index("fn render_external_close_prompt", start)
arm = s[start:end]
gate = "if self.external_workspace.is_none() {"
assert gate in arm, "the four path operations must be gated on a non-managed workspace"
guarded = arm[arm.index(gate):]
for id in ("context-new-folder", "context-rename", "context-move", "context-trash"):
    assert id in guarded, id
assert "context-new-note" in arm
PY65D'

# Item-created handler: the arm that destructures the event, not any of the three `send_blocking`
# sites that construct it. Each guard below anchors on that arm's own text.
check "Iteration 65 a created file is revealed in the sidebar list" bash -c '
  python3 -S - <<"PY65E"
from pathlib import Path
s = __import__("window_source").text()
anchor = "AppEvent::ItemCreated {\n                relative_path,\n                open_note,\n                display_name,\n                begin_rename,"
start = s.index(anchor)
end = s.index("AppEvent::ExternalWorkspaceEntryCreated", start)
arm = s[start:end]
assert "self.pending_sidebar_reveal = Some(SidebarReveal {" in arm, "the created file must be revealed"
assert "strategy: RevealStrategy::Centre," in arm, "a created file is centred, not merely revealed"
assert "expand_tree_ancestors_for_file(file_id)" in arm, "a tree reveal must open the parents"
assert "self.app.sidebar_visible" in arm, "the reveal is armed only while a list is on screen"
assert "focus_editor_body_start()" in arm
PY65E'

check "Iteration 65 a context-menu create starts a preselected rename on the new item" bash -c '
  python3 -S - <<"PY65F"
from pathlib import Path
s = __import__("window_source").text()
anchor = "AppEvent::ItemCreated {\n                relative_path,\n                open_note,\n                display_name,\n                begin_rename,"
start = s.index(anchor)
end = s.index("AppEvent::ExternalWorkspaceEntryCreated", start)
arm = s[start:end]
assert "if begin_rename" in arm, "the nested create must ask for a rename"
assert "&& self.external_workspace.is_none()" in arm, "a managed mirror has no rename"
assert "self.begin_rename_on(file_id, surface);" in arm
assert "edit.selection_anchor = Some(0);" in arm, "the whole name must be selected"
assert "edit.cursor = edit.value.len();" in arm
start = s.index("fn spawn_create_with_parent")
create = s[start:s.index("\n    fn ", start)]
assert "let begin_rename = parent.is_some();" in create, "only a nested create renames"
assert "begin_rename," in create
assert "begin_rename: false," in s, "a global create and the import path keep the caret in the body"
PY65F'

check "Iteration 65 a tree drag onto a folder moves it, and only the flat list drag turns on Manual" bash -c '
  python3 -S - <<"PY65G"
from pathlib import Path
s = __import__("window_source").text()
body = s[s.index("fn finish_tree_drag"):s.index("fn persist_vault_metadata")]
tree = body[body.index("SidebarFileView::Tree =>"):body.index("SidebarFileView::Flat =>")]
flat = body[body.index("SidebarFileView::Flat =>"):]
assert "FileOperationKind::Move {" in tree, "a drop on a folder is the shared move"
assert "destination: Some(target_node.relative_path.clone())" in tree
assert "A folder cannot be moved into itself or its descendants" in tree
assert "Drag onto a folder to move; enable Manual sort to reorder" in tree, (
    "a sibling reorder in the tree stays inert until Manual is chosen"
)
assert "move_manual_path_before" in tree
assert tree.index("move_manual_path_before") < tree.index("tree_sort = TreeSortMode::Manual"), (
    "the tree only enables Manual after a reorder it was already in"
)
assert "flat_file_sort = TreeSortMode::Manual" in flat, "the flat list drag still enables Manual"
assert "flat_file_sort = TreeSortMode::Manual" not in tree
PY65G'

check "Iteration 65 a rename in flight keeps the new name on the row and the title" bash -c '
  python3 -S - <<"PY65H"
from pathlib import Path
s = __import__("window_source").text()
assert "struct PendingRenamePreview" in s
assert "fn arm_pending_rename_preview" in s
spawn = s[s.index("fn spawn_file_operation"):s.index("fn dispatch_git_rename_operation")]
assert "self.arm_pending_rename_preview(from, to);" in spawn, "the Git path arms it too"
assert "self.arm_pending_rename_preview(from, &to);" in spawn
apply = s[s.index("fn apply_reconciled_vault"):s.index("fn request_external_observation")]
assert "self.vault.tree.by_path(&preview.to).is_some()" in apply, (
    "the preview retires only when the snapshot carries the destination"
)
assert "self.pending_rename_preview = None;" in apply
assert "preview.stem.clone()" in s, "the virtual title shows the pending stem"
# Iteration 80 item 5: a row that draws a Markdown file by its stem must draw the *preview* through
# the same question, so both row arms go through `row_label` instead of cloning `label` whole --
# which is what showed `note.md` for a frame before the reconcile replaced it.
assert ".row_label(matches!(row.node.kind, VaultNodeKind::Markdown))" in s, "the tree row asks the question of the row kind"
assert ".row_label(matches!(node.kind, VaultNodeKind::Markdown))" in s, "and so does the flat row"
assert "preview.label.clone()" not in s, "no row draws the whole name for a Markdown file any more"
PY65H'

check "Iteration 65 decision record and report are bundled" bash -c '
  test -f docs/adr/0084-iteration-65-the-popup-hangs-from-its-icon-the-scrollbar-extent-is-wrap-aware-and-the-temporary-workspace-is-a-flat-name-list.md &&
  grep -q "ADR-0084" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0084-iteration-65-the-popup-hangs-from-its-icon-the-scrollbar-extent-is-wrap-aware-and-the-temporary-workspace-is-a-flat-name-list.md &&
  test -f docs/iteration_reports/inkvault-iteration-65-report.md
'

# Iteration 66 (ADR-0085): the find bar's match set has one live authority; an edit anchors the
# viewport to the source line under its top edge; a tab's context menu reveals its file; and the
# outline follows the caret, on by default, moving only a row that is off screen.
check "Iteration 66 the in-file find match set has one live authority" bash -c '
  python3 -S - <<"PY66A"
from pathlib import Path
s = __import__("window_source").text()
# The split made this method `pub(super)`, and the longer signature wrapped.
assert (
    "pub(super) fn find_match_set_is_live_for(\n"
    "        &self,\n"
    "        document_id: DocumentId,\n"
    "        revision: Revision,\n"
    "    ) -> bool {"
) in s
predicate = s[s.index("fn find_match_set_is_live_for("):s.index("fn find_match_set_is_live(", s.index("fn find_match_set_is_live_for("))]
for clause in (
    "self.find.open",
    "&& self.find.document == Some(document_id)",
    "&& self.find.revision == Some(revision)",
    "&& self.find.result_query == self.find.query",
    "&& self.find.result_options == self.find.options",
):
    assert clause in predicate, clause
assert "fn find_match_set_is_live(&self) -> bool {" in s
assert "self.find_match_set_is_live_for(document_id, document.editor.revision())" in s, (
    "the live predicate is resolved against the document on screen"
)
assert (
    "        if self.find_match_set_is_live() {\n            &self.find.ranges\n        } else {\n            &[]\n        }"
    in s
), "an empty slice, not `None`: a superseded set is not data"
assert "let find_ranges_live = workspace.find_match_set_is_live_for(document_id, revision);" in s, (
    "the render asks the one predicate rather than keeping a second copy of it"
)
PY66A'

check "Iteration 66 the find counter names only a live set and says it is searching otherwise" bash -c '
  gq -Fq "const FIND_COUNT_PENDING_LABEL: &str = \"Searching…\";" crates/app/src/ui/window &&
  python3 -S - <<"PY66B"
from pathlib import Path
s = __import__("window_source").text()
render = s[s.index("fn render_find_panel("):]
render = render[: render.index("\n    fn ", 1)]
assert "let matches_live = self.find_match_set_is_live();" in render
assert "let total = if matches_live {" in render, "the count is read only from a live set"
assert "self.find.ranges.len()" in render, "and the live set is the stored one"
assert "FIND_COUNT_PENDING_LABEL.to_owned()" in render, "a set that is not live is announced as pending"
PY66B'

check "Iteration 66 the find stepper and both replace paths walk only the live set" bash -c '
  python3 -S - <<"PY66C"
from pathlib import Path
s = __import__("window_source").text()
def body(name):
    start = s.index("fn " + name + "(")
    rest = s[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\nfn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = s[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]
for name in (
    "navigate_find_match",
    "reveal_find_match",
    "scroll_to_active_find_match",
    "replace_active_find_match",
    "replace_active_find_match_and_navigate",
    "replace_all_find_matches",
):
    b = body(name)
    assert "live_find_matches()" in b, name + " must read the live set"
    assert "self.find.ranges" not in b, name + " must not read the stored set directly"
guard = body("apply_find_replacement")
assert "!self.find_match_set_is_live_for(document_id, revision)" in guard, (
    "the replacement is gated on the live predicate, not on the document and revision alone"
)
PY66C'

check "Iteration 66 an edit anchors the viewport to the content under its top edge" bash -c '
  python3 -S - <<"PY66D"
from pathlib import Path
s = __import__("window_source").text()
assert "fn capture_edit_scroll_anchor(&mut self, document_id: DocumentId, revision: Revision) {" in s
cap = s[s.index("fn capture_edit_scroll_anchor("):]
cap = cap[: cap.index("\n    fn ", 1)]
assert "let top = self.editor_list.logical_scroll_top();" in cap
assert "let top_source_line = self.editor.source_line_for_block_index(top.item_ix);" in cap, (
    "the top row is named by the content, not the row index"
)
assert "self.editor.pending_edit_scroll_anchor = Some(EditScrollAnchor {" in cap
assert "offset_in_item: f32::from(top.offset_in_item)," in cap
apply = s[s.index("fn platform_edit_applied("):]
apply = apply[: apply.index("\n    fn ", 1)]
assert "self.capture_edit_scroll_anchor(document_id, outcome.revision);" in apply
assert apply.index("self.capture_edit_scroll_anchor(document_id, outcome.revision);") < apply.index(
    "self.editor.invalidate_projection();"
), "the anchor is read from the projection that is still on screen"
assert "edit_anchor: Option<EditScrollAnchor>," in s, "the list sync takes the anchor"
assert ".filter(|anchor| anchor.document_id == document_id && anchor.revision == revision);" in s, (
    "the anchor is one-shot for the revision it produced"
)
assert ".block_index_for_source_line(edit_anchor.top_source_line)" in s, (
    "the top source line is re-resolved against the new map"
)
assert "offset_in_item: px(edit_anchor.offset_in_item)," in s
assert "self.editor_list.scroll_to(restore);" in s
PY66D'

check "Iteration 66 the caret reveal never substitutes a source line for a row" bash -c '
  python3 -S - <<"PY66E"
from pathlib import Path
s = __import__("window_source").text()
reveal = s[s.index("fn reveal_active_caret("):]
reveal = reveal[: reveal.index("\n    fn ", 1)]
assert "unwrap_or(line)" not in reveal, "a source line is not a block index"
assert "if let Some(item_ix) = target" in reveal, (
    "the reveal binds the caret block, not a line"
)
assert "map.block_index_for_source_line(line)" in reveal
assert "&& item_ix < self.editor_list.item_count()" in reveal, (
    "an unresolvable or out-of-range row leaves the viewport alone"
)
assert "&& self.editor_pointer_rows_are_current()" in reveal, (
    "a capture from another scroll offset describes rows that have moved"
)
assert "coarse_reveal_scroll_delta(" in reveal, (
    "the edges are compared by the one helper that declines a row the viewport cuts"
)
assert "if row_top < viewport_top" not in reveal, (
    "the reveal may not compare row edges itself"
)
PY66E'

check "Iteration 66 a tab context menu reveals its file in the file manager" bash -c '
  python3 -S - <<"PY66F"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("ContextMenuTarget::Tab(tab_id) => {")
end = s.index("ContextMenuTarget::SidebarSort(view) =>", start)
arm = s[start:end]
assert "item_base(\"context-tab-reveal\")" in arm
assert "\"Reveal in File Manager\"" in arm, "one reveal verb, one label"
assert "this.reveal_in_file_manager(file_id, cx);" in arm, "the same helper the file list uses"
assert "tab_file.is_none()" in arm, "the row stays visible and dims when there is no file"
# The tab menu is the compact strip menu, not the document menu with a different anchor. It used to be
# recognised by its height constant; iteration 98 removed the estimates, so the guard asks the arm
# itself what it carries.
for absent in ("Profile: Standard", "Reading mode", "Show source"):
    assert absent not in arm, "the tab menu is the compact strip menu: " + absent
PY66F'

check "Iteration 66 the outline follows the caret on by default and moves only an off-screen row" bash -c '
  python3 -S - <<"PY66G"
from pathlib import Path
s = __import__("window_source").text()
assert "outline_last_active_row: Option<usize>," in s
assert "outline_last_active_row: None," in s
render = s[s.index("fn render_outline_pane("):]
render = render[: render.index("\n    fn ", 1)]
assert "} else if right_pane::OUTLINE_FOLLOWS_CARET {" in render
assert "let changed = self.outline_last_active_row != active;" in render
assert "self.outline_list.bounds_for_item(active)" in render, "an unmeasured row is off screen"
assert "let viewport = self.outline_list.viewport_bounds();" in render
assert "bounds.top() < viewport.top() || bounds.bottom() > viewport.bottom()" in render
assert "if changed\n                && off_screen" in render, "it moves on a change that is off screen"
assert "self.outline_last_active_row = active;" in render
reset = s[s.index("fn sync_outline_list_rows("):]
reset = reset[: reset.index("\n    fn ", 1)]
assert "self.outline_last_active_row = None;" in reset, "a reset list answers the change afresh"
# The behaviour is a constant, not a preference: there is no control for it anywhere in the pane,
# and nothing about it reaches the settings file. A toggle here would make one mode read as a
# pane-level choice, and the switcher strip is not where a reading behaviour is switched off.
pane = Path("crates/app/src/ui/right_pane.rs").read_text()
assert "pub const OUTLINE_FOLLOWS_CARET: bool = true;" in pane, (
    "following is a constant, on, and has no off switch"
)
for absent in (
    "outline_follow_button",
    "toggle_outline_follow",
    "OUTLINE_FOLLOW_BUTTON_ID",
    "outline_follow_caret",
):
    assert absent not in s, f"{absent} is a control this behaviour must not have"
settings = Path("crates/core/src/session.rs").read_text()
assert "outline_follow_caret" not in settings, (
    "a non-disableable behaviour has no business in the persisted settings"
)
PY66G'

check "Iteration 66 the sidebar search count belongs to the query it answered" bash -c '
  gq -q "pub stats_generation: QueryGeneration," crates/app/src/models/search_state.rs &&
  gq -q "stats_generation: QueryGeneration(0)," crates/app/src/models/search_state.rs &&
  gq -q "self.search.stats_generation = generation;" crates/app/src/ui/window &&
  gq -q "if self.search.stats_generation != self.search.generation {" crates/app/src/ui/window
'

check "Iteration 66 a Git operation announces itself through the notice channel" bash -c '
  python3 -S - <<"PY66H"
from pathlib import Path
s = __import__("window_source").text()
# Positive: every Git progress message is an announcement on the notice channel.
for call in (
    "show_notice(tr(\"Committing active note…\"))",
    "show_notice(tr(\"Committing staged Git changes…\"))",
    "show_notice(tr(\"Renaming and committing to Git…\"))",
    "show_notice(tr(\"Checking Git history before rename…\"))",
    "show_notice(if staged {",
):
    assert call in s, call
for call in (
    "show_notice(format!(\"Git status: {message}\"))",
    "show_notice(format!(\"Git commit failed: {message}\"))",
    "tr_args(\"Git changes: {message}\"",
    "show_notice(format!(\"Git history: {message}\"))",
    "show_notice(format!(\"Git preview: {message}\"))",
):
    assert call in s, call
# Negative: no statement that writes the status bar may mention Git. A Git operation parked there
# had no owner to clear it, which is exactly the "hangs forever" report.
lines = s.splitlines()
for i, line in enumerate(lines):
    if "status_message" in line and "=" in line and "==" not in line:
        chunk = []
        j = i
        while j < len(lines):
            chunk.append(lines[j])
            if ";" in lines[j]:
                break
            j += 1
        text = "\n".join(chunk)
        assert "Git" not in text, "a Git message is parked in the status bar:\n" + text
PY66H'

check "Iteration 66 the status bar carries state, not news (the message slot retired in iteration 86)" bash -c '
  python3 -S - <<"PY66I"
from pathlib import Path
s = __import__("window_source").text()
render = s[s.index("fn render_status("):]
render = render[: render.index("\n    fn ", 1)]
assert "bar.child(save.to_owned())" in render, "the save readout stays on the bar"
assert ".child(document_stats)" in render, "the character counter is the stats block"
# The slot this guard used to pin -- a message between the save readout and the counters -- was the
# defect: it had no owner to clear it, so "Saved original file" and "Moved X to the InkVault trash"
# sat under the editor for the rest of the session. The guard keeps its subject (what the bar shows
# between the readout and the counter) and inverts the claim: there is nothing there now. The
# comment that records why still names the old field, so the assertion names the *use* rather than
# the word -- a regression has to bring back both the field and its read to satisfy it.
assert "bar.child(message)" not in render, "the bar must not render a transient message"
assert "self.app.status_message" not in s, "the window must not read or write a status message"
assert "pub status_message" not in Path("crates/app/src/models/app_model.rs").read_text(), (
    "the model must not carry a transient message"
)
# ... because every transient message now goes through the one channel that expires on its own.
assert "fn show_notice" in s, "the notice channel is the replacement"
assert "expires_at" in s, "a notice owns its own expiry"
save_ix = render.index("bar.child(save.to_owned())")
stats_ix = render.index(".child(document_stats)")
assert save_ix < stats_ix, "the save state reads before the counters"
PY66I'

check "Iteration 66 a mirror shows its status as a dot that becomes the cross of its own colour" bash -c '
  python3 -S - <<"PY66J"
from pathlib import Path
s = __import__("window_source").text()

def body(start_marker):
    chunk = s[s.index(start_marker):]
    return chunk[: chunk.index("\n}\n")]

def region(start_marker):
    chunk = s[s.index(start_marker):]
    nxt = chunk.find("\n    fn ", 1)
    return chunk if nxt < 0 else chunk[:nxt]

# One legend, one function, for both surfaces.
legend = body("fn external_status_color(")
assert "ExternalFileStatus::Unsourced => SUCCESS," in legend, "green: nowhere to mirror to yet"
assert "ExternalFileStatus::Dirty => ICON_MUTED," in legend, "grey: the mirror holds changes"
assert (
    "ExternalFileStatus::MissingOriginal\n        | ExternalFileStatus::MissingCache\n"
    "        | ExternalFileStatus::Conflict => ERROR," in legend
), "red: something named is gone, or both sides moved"
assert "ExternalFileStatus::Synced => ICON_MUTED," in legend, "grey: in step"

# Synced is the absence of news, so its slot holds the affordance alone.
has_dot = body("fn external_status_has_dot(")
assert "status != ExternalFileStatus::Synced" in has_dot

control = body("fn external_status_control(")
head = control[: control.index(".child(")]
assert "invisible" not in head, "the control itself is never hidden: the status is the point"
assert ".group(group.clone())" in control, "the hover region is the control, not the row"
assert ".when(!has_dot, |dot| dot.invisible())" in control, "no dot for a mirror in step"
assert "dot.group_hover(group.clone(), |style| style.opacity(0.0))" in control, (
    "the dot gives way under the pointer"
)
assert "cross.group_hover(group.clone(), |style| style.opacity(1.0))" in control, (
    "the cross arrives under the pointer"
)
assert ".bg(status_color)" in control, "the dot wears the status colour"
assert ".text_color(status_color)" in control, "and so does the cross, not a fixed grey"
assert "this.request_remove_external_entry(relative_path.clone(), status, cx);" in control, (
    "the press is the export-or-discard transaction, which asks whether to save"
)

# Both surfaces draw that one control, and neither keeps a legend of its own.
assert s.count("external_status_color(status)") == 1
assert s.count("external_status_has_dot(status)") == 1
assert "external_status_control(" in region("fn render_flat_files("), "the flat list draws it"
assert "flat-file-status-" in region("fn render_flat_files("), "and gives it a flat-list id"
assert "external_status_control(" in region("fn render_tree("), "the tree draws it too"
assert "tree-file-status-" in region("fn render_tree(")
assert "external-status-dot-" not in s, "the old inline tree control is gone"
assert "ICON_MUTED.with_alpha(0.0)" not in s, "the cross is coloured by the status"
assert "ExternalFileStatus::Dirty | ExternalFileStatus::Unsourced => SUCCESS" not in s, (
    "one legend: Dirty is not the same state as Unsourced"
)
PY66J'

check "Iteration 66 a deleted external source is noticed by a stat-only pass on a clock and on activation" bash -c '
  python3 -S - <<"PY66K"
from pathlib import Path
core = Path("crates/core/src/external_workspace.rs").read_text()
app = __import__("window_source").text()

def body(src, start_marker):
    chunk = src[src.index(start_marker):]
    return chunk[: chunk.index("\n}\n")]

# The pass answers one question -- does it still exist -- and reads no content to answer it.
pass_body = body(core, "pub fn reobserve_external_existence(")
assert "read_external_text" not in pass_body, "the pass must not read a mirror"
assert "fingerprint_if_regular_file" not in pass_body, "nor read an external source"
assert "is_file()" in pass_body, "existence is a stat, not a read"
assert "entry.cache_fingerprint = None;" in pass_body, "a missing mirror loses its fingerprint"
assert "entry.original_missing = true;" in pass_body, "a missing source is recorded"
assert "entry.observed_external_fingerprint = None;" in pass_body, (
    "and the stale observation goes with it"
)
# Add-only: the source branch is guarded by `!entry.original_missing`, so the pass can establish that
# a source is gone and can never un-say it. Retracting would mean knowing the new content -- exactly
# the read this pass exists to avoid.
assert "&& !entry.original_missing" in pass_body, (
    "the pass is add-only: it never retracts that a source is gone"
)
assert "find_mirror_by_file_name" not in pass_body, (
    "the mirror-filename repair is a migration concern, not a per-tick walk"
)

# Two triggers: a slow clock, and the reader coming back to the window.
assert "const EXTERNAL_EXISTENCE_POLL_INTERVAL: Duration = Duration::from_secs(5);" in app
assert "const EXTERNAL_EXISTENCE_ACTIVATION_FLOOR: Duration = Duration::from_secs(1);" in app
gate = body(app, "fn reobserve_external_existence_if_stale(")
assert "if !self.is_temporary_workspace() {" in gate, "mirrors exist in one workspace only"
assert "now.duration_since(last) < floor" in gate, "the floor is what bounds the stat rate"
assert "self.external_existence_checked_at = Some(now);" in gate, (
    "the clock is stamped before the pass, so a focus flap cannot re-enter it"
)
assert "reobserve_external_existence(&root, session)" in gate
assert (
    "changed |= self.reobserve_external_existence_if_stale(EXTERNAL_EXISTENCE_POLL_INTERVAL);"
    in app
), "the pump runs the slow pass"
assert (
    ".reobserve_external_existence_if_stale(EXTERNAL_EXISTENCE_ACTIVATION_FLOOR)" in app
), "activation runs it at the floor"
assert "revalidate_active_document_on_activation();" in app, (
    "activation still re-validates the open document"
)
PY66K'

check "Iteration 66 Save on a deleted source asks the system for a path and keeps the mirror if cancelled" bash -c '
  python3 -S - <<"PY66L"
from pathlib import Path
s = __import__("window_source").text()

def body(start_marker):
    chunk = s[s.index(start_marker):]
    return chunk[: chunk.index("\n}\n")]

def region(start_marker):
    chunk = s[s.index(start_marker):]
    nxt = chunk.find("\n    fn ", 1)
    return chunk if nxt < 0 else chunk[:nxt]

# The record is re-checked, not trusted: a source deleted a moment ago is the very case the prompt
# is open for, and writing back to a path nobody is looking at would silently recreate a file.
needs = body("fn external_entry_needs_save_as(")
assert "None => true," in needs, "no source at all: the path must be asked for"
assert "Some(path) => !path.is_file()," in needs, "a source that is gone is not a place to write"

save = region("fn confirm_external_close_save(")
assert "if !external_entry_needs_save_as(&entry) {" in save, (
    "only a live source may be written to in place"
)
assert "self.begin_external_remove_export(prompt.relative_path, None);" in save, (
    "the in-place path is still the export-then-remove transaction"
)
assert "cx.prompt_for_new_path(&base, Some(&suggested))" in save, (
    "a deleted source routes to the system Save As dialog"
)
# One transaction: the export is what removes the mirror, and the cancel arm only clears `waiting`,
# so neither a cancelled dialog nor a failed write can take the mirror with it.
assert "active.waiting = false;" in save, (
    "cancelling the dialog only clears the wait: the mirror stays"
)
assert "begin_external_remove_export(prompt.relative_path.clone(), Some(path))" in save, (
    "a chosen path is handed to the same export transaction"
)
PY66L'

check "Iteration 66 the close-mirror modal caps its height so its three buttons cannot escape" bash -c '
  python3 -S - <<"PY66M"
from pathlib import Path
s = __import__("window_source").text()

def region(start_marker):
    chunk = s[s.index(start_marker):]
    nxt = chunk.find("\n    fn ", 1)
    return chunk if nxt < 0 else chunk[:nxt]

modal = region("fn render_external_close_prompt(")
# The margin lives on the overlay, so the card max_h_full below is a height that already leaves the
# window edges clear -- and the card can never be taller than the overlay it sits in.
assert ".p_6()" in modal, "the overlay owns the margin"
assert ".max_h_full()" in modal, "the card is capped by the overlay it sits in"
assert ".overflow_hidden()" in modal, "and the clip is the backstop if a child forgets its sizing"
# The body is the part that gives way; the header and the buttons are pinned.
assert ".id(\"external-close-body\")" in modal
assert ".flex_1()" in modal
assert ".min_h(rems(0.0 / 16.0))" in modal
assert ".overflow_y_scroll()" in modal, "the description scrolls instead of pushing the buttons out"
assert modal.count(".flex_none()") >= 2, "the header and the button row both refuse to shrink"
# The row still carries all three decisions.
for control in ("external-close-cancel", "external-close-discard", "external-close-save"):
    assert control in modal, control + " is still drawn"
PY66M'

check "Iteration 66 decision record, worklog and report are bundled" bash -c '
  test -f docs/adr/0085-iteration-66-the-find-set-has-one-live-authority-an-edit-anchors-the-view-to-content-a-tab-reveals-its-file-and-the-outline-follows-the-caret.md &&
  test -f docs/adr/0086-iteration-66-the-mirror-status-is-one-legend-and-its-mark-becomes-the-cross.md &&
  test -f docs/adr/0087-iteration-66-a-mirrors-existence-is-a-cheap-observation-and-save-never-writes-to-a-path-that-is-not-there.md &&
  grep -q "ADR-0085" docs/adr/README.md &&
  grep -q "ADR-0086" docs/adr/README.md &&
  grep -q "ADR-0087" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0085-iteration-66-the-find-set-has-one-live-authority-an-edit-anchors-the-view-to-content-a-tab-reveals-its-file-and-the-outline-follows-the-caret.md &&
  grep -q "Supersedes:" docs/adr/0086-iteration-66-the-mirror-status-is-one-legend-and-its-mark-becomes-the-cross.md &&
  grep -q "Supersedes:" docs/adr/0087-iteration-66-a-mirrors-existence-is-a-cheap-observation-and-save-never-writes-to-a-path-that-is-not-there.md &&
  test -f docs/working/inkvault-iteration-66-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-66-report.md
'

# Iteration 67 (ADR-0088): the flat file list gains a two-line mode -- the name in bold, a one-line
# preview of the note's text under it, the row's trailing control moved up to the name's line, and a
# separator between items. The mode is one persisted setting, off by default, so a reader who never
# asks for it sees exactly the list they had.
check "Iteration 67 the two-line flat list is one persisted setting, off by default" bash -c '
  gq -Fq "pub flat_list_two_line: bool," crates/core/src/session.rs &&
  gq -Fq "flat_list_two_line: false," crates/core/src/session.rs &&
  gq -Fq "settings-window-flat-two-line" crates/app/src/ui/window &&
  gq -Fq "settings-flat-two-line" crates/app/src/ui/window &&
  gq -Fq "this.settings.flat_list_two_line = !this.settings.flat_list_two_line;" crates/app/src/ui/window &&
  gq -Fq "this.app.settings.flat_list_two_line =" crates/app/src/ui/window
'
# The preview is one line, capped by characters rather than bytes, and a cut always shows. The cap is
# a safety ceiling, not the layout bound -- the row clips to its own width -- so it must count what a
# reader counts and must not be able to slice a multi-byte character in half.
check "Iteration 67 a flat preview is one line, capped at 128 characters, and marks its cut" bash -c '
  gq -Fq "fn flat_row_preview(body: &str) -> String" crates/app/src/ui/window &&
  gq -Fq "const FLAT_ROW_PREVIEW_MAX_CHARS: usize = 128;" crates/app/src/ui/window &&
  gq -Fq "fn a_flat_preview_collapses_line_breaks_to_single_spaces()" crates/app/src/ui/window &&
  gq -Fq "fn a_flat_preview_is_capped_at_128_characters_and_marks_the_cut()" crates/app/src/ui/window &&
  gq -Fq "fn a_flat_preview_window_is_clamped_to_the_rows_it_has()" crates/app/src/ui/window &&
  python3 -S - <<"PY67A"
from pathlib import Path
text = __import__("window_source").text()
start = text.index("fn flat_row_preview(body: &str) -> String")
body = text[start : text.index("\n}\n", start)]
assert "single_line_snippet(body)" in body, "the preview no longer reuses the sidebar single-line rule"
assert "let mut chars = single_line.chars();" in body, "the cap no longer walks characters"
assert "for _ in 0..FLAT_ROW_PREVIEW_MAX_CHARS {" in body, "the 128-character cap is gone"
assert "if chars.next().is_some() {" in body, "the ellipsis is no longer conditional on a character left over"
assert "preview.push(" + chr(39) + "…" + chr(39) + ");" in body, "a cut no longer marks itself"
PY67A
'
# The read is a render-phase act that must not happen in a render phase, is bounded to a window rather
# than the vault, and is trusted only for the revision it was requested for. Every one of those is a
# property of the request path, so they are asserted on that function and on the pump that calls it.
check "Iteration 67 the preview reads happen on the pump, in one bounded batch, against the tree stamp" bash -c '
  python3 -S - <<"PY67B"
from pathlib import Path
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

tick = body("tick")
assert "self.request_flat_previews(cx);" in tick, "the pump no longer asks for previews"
render = body("render_flat_files")
assert "request_flat_previews" not in render, "the render path spawns the read it must not spawn"
request = body("request_flat_previews")
assert "flat_preview_window(self.flat_list.logical_scroll_top().item_ix, row_count)" in request, "the window no longer hangs off the list scroll top"
assert "self.flat_preview_in_flight.contains(&node.relative_path)" in request, "the in-flight guard is gone"
assert "self.flat_preview_in_flight.insert(path.clone());" in request, "a requested path is no longer marked in flight"
assert ".is_some_and(|entry| entry.modified == node.modified)" in request, "the cache no longer validates against the node stamp"
assert "cx.background_spawn(async move {" in request, "the read left the background thread"
assert "let batch = read.await;" in request, "the batch is no longer awaited as one"
assert "FLAT_PREVIEW_CACHE_MAX" in request, "the cache lost its bound"
# Iteration 77: the gate asks the surface the sidebar *paints*, not the runtime panel. A profile
# that pins the file surface paints the flat list while `sidebar_panel_mode` is still the tree, so
# the runtime field rejected the read for a list that was on screen -- every second line stayed
# empty until a mode switch moved the field. Pin the whole condition, and pin the runtime field out
# of the function: a re-introduced `sidebar_panel_mode` is the bug coming back, and a substring pin
# on the predicate alone would not notice it.
#
# Iteration 79 split this one condition in two: a filter query is a second, mode-independent reason
# to read a body (the filter can keep a row for its preview line), so the surface test became its
# own early return and the mode test a binding feeding the second one. The rule is unchanged, so the
# guard is re-pinned on the new shape rather than weakened: the early return is pinned whole, the
# mode is pinned where it is read and where it is decided on, and the runtime field stays pinned
# out. A gate that lost the surface test, or a decision that stopped consulting the mode, fails.
assert "if !self.sidebar_paints_flat_files() {\n            return;\n        }" in request, (
    "the read is no longer gated on the surface the sidebar paints"
)
assert "let two_line = self.effective_flat_two_line();" in request, (
    "the gate no longer reads the mode it decides on"
)
assert "if !two_line && !filter_sweep {" in request, (
    "the read is no longer gated on the mode"
)
assert "sidebar_panel_mode" not in request, (
    "the gate asks the runtime panel instead of the surface the sidebar paints"
)
assert "cx.notify();" in request, "the batch no longer repaints when it lands"
PY67B
'
# The row itself: the mode picks the layout, the name is bold, the trailing control rides the first
# line, and the separator is between items only -- and only in the mode.
check "Iteration 67 the two-line row bolds the name, puts the control on the first line and separates items" bash -c '
  python3 -S - <<"PY67C"
from pathlib import Path
text = __import__("window_source").text()
start = text.index("    fn render_flat_files(")
flat = text[start : text.index("\n    fn ", start + 1)]
assert ".h(rems(row_height / 16.0))" in flat, "the row no longer sizes itself from the mode"
assert "let row_height = if two_line {" in flat, "the mode no longer selects a height"
assert "name = name.font_weight(FontWeight::BOLD);" in flat, "the name is no longer bold in two-line mode"
assert ".when(two_line, |row| row.flex_col().justify_center())" in flat, "the two-line stack is gone"
assert "two_line && index > 0" in flat, "the separator is no longer between items only"
assert "row.border_t_1().border_color(BORDER)" in flat, "the separator no longer uses the editor rule colour"
assert "let first_line = div()" in flat and "let second_line = div()" in flat, "the two lines are gone"
assert "row.child(first_line).child(second_line)" in flat, "the two lines are no longer the two-line row"
assert "row.child(name_lane).child(actions)" in flat, "the single-line row is no longer the name lane plus the actions"
# Iteration 73 removed the stamp filter from the *row* on purpose: filtering there blanked the
# preview for the one-to-few frames between a save and the re-read, which is the flicker the reader
# reported. So the row must read whatever the cache holds for its path, and the stamp must not come
# back here -- the pump is the only place a stamp is compared.
assert (
    "let preview_body = previews\n"
    "                    .borrow()\n"
    "                    .get(&node.relative_path)\n"
    "                    .and_then(|entry| entry.preview.clone());" in flat
), "the row no longer reads the cached preview by its own path"
assert ".filter(|entry| entry.modified == node.modified)" not in flat, (
    "the row filters its preview on the stamp again, which is the flicker iteration 73 removed"
)
assert "preview_shape_size" in flat and "preview_max_width" in flat, "the preview is no longer shaped to a width"
assert "trailing_ellipsis_to_width(" in flat, "the preview is no longer clipped to the row"
assert "flat-file-status-" in flat and "flat-file-more-" in flat, "the row lost one of its two trailing controls"
PY67C
'
# Two places reason about a flat row height, and the mode gives the list two of them. If either one
# keeps the old constant the reveal centres against the wrong row.
check "Iteration 67 the flat row height follows the mode in both places that reason about it" bash -c '
  gq -Fq "fn flat_row_height(&self) -> f32" crates/app/src/ui/window &&
  gq -Fq "pub const FLAT_TWO_LINE_ROW_HEIGHT: f32 = 54.0;" crates/app/src/ui/sidebar.rs &&
  gq -Fq "fn the_two_line_flat_row_matches_the_search_result_row()" crates/app/src/ui/sidebar.rs &&
  python3 -S - <<"PY67D"
from pathlib import Path
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

reveal = body("reveal_pending_flat_file")
assert "reveal_fixed_row_list_item(" in reveal, "the reveal goes through the strategy"
assert "reveal.strategy," in reveal, "the queued strategy must reach the list"
assert "self.flat_row_height()," in reveal, "the reveal centres against a stale row height"
assert "TREE_ROW_HEIGHT * self.app.settings.ui_zoom" not in reveal, "the reveal still hard-codes the single-line height"
helper = body("flat_row_height")
assert "self.effective_flat_two_line()" in helper, "the helper no longer asks the composed shell"
assert "FLAT_TWO_LINE_ROW_HEIGHT" in helper and "TREE_ROW_HEIGHT" in helper, "the helper no longer switches on the mode"
assert "base * self.app.settings.ui_zoom" in helper, "the helper no longer folds in the UI zoom"
PY67D
'

check "Iteration 67 decision record, worklog and report are bundled" bash -c '
  test -f docs/adr/0088-iteration-67-the-flat-file-list-gains-a-two-line-mode-with-a-bold-name-a-background-preview-and-a-row-separator.md &&
  grep -q "ADR-0088" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0088-iteration-67-the-flat-file-list-gains-a-two-line-mode-with-a-bold-name-a-background-preview-and-a-row-separator.md &&
  test -f docs/working/inkvault-iteration-67-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-67-report.md
'

# Iteration 77 (ADR-0098): the preview read asks the surface the sidebar *paints*, not the runtime
# panel the window is holding. `render_sidebar` paints `resolved_surface(shell_surface())`, and a
# profile that pins the file surface (`Code`, `Notes`) paints the flat list while `sidebar_panel_mode`
# is still the tree -- so the pump rejected the read for a list that was on screen and every second
# line stayed empty until a mode switch moved the runtime field. One predicate now answers the
# question for both the pump and the reveal.
check "Iteration 77 the preview read asks the surface the sidebar paints, not the runtime panel" bash -c '
  gq -Fq "pub(super) fn sidebar_paints_flat_files(&self) -> bool {" crates/app/src/ui/window &&
  gq -Fq "self.shell().resolved_surface(self.shell_surface()) == SidebarSurface::FlatFiles" crates/app/src/ui/window &&
  python3 -S - <<"PY77A"
from pathlib import Path
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

# The pump. The whole condition is pinned, so a shortened or reordered gate is caught; the exact
# defect expression is pinned *out*, so restoring the runtime-panel test is caught too. A substring
# pin on the predicate alone would survive that restoration whenever the predicate is still named
# somewhere in the function.
#
# Iteration 79 made the read necessary for a second reason -- a filter query can keep a row for its
# preview line, in either layout -- so the single condition became two: an early return on the
# painted surface, then a binding the mode decision reads. Re-pinned on the new shape, not weakened:
# the early return is pinned with its `return;`, and the mode is pinned both where it is read and in
# the expression that decides.
request = body("request_flat_previews")
assert "if !self.sidebar_paints_flat_files() {\n            return;\n        }" in request, (
    "the pump no longer gates on the surface the sidebar paints"
)
assert "let two_line = self.effective_flat_two_line();" in request, (
    "the pump no longer reads the mode it decides on"
)
assert "if !two_line && !filter_sweep {" in request, (
    "the pump no longer gates on the mode"
)
assert "matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)" not in request, (
    "the pump asks the runtime panel instead of the surface the sidebar paints"
)
# The mirror site: the reveal is called from the flat renderer, so the flat list *is* on screen and
# the runtime field can only ever be wrong here.
reveal = body("reveal_pending_flat_file")
assert "if !self.sidebar_paints_flat_files() {" in reveal, (
    "the reveal no longer gates on the surface the sidebar paints"
)
assert "matches!(self.sidebar_panel_mode, SidebarPanelMode::FlatFiles)" not in reveal, (
    "the reveal asks the runtime panel instead of the surface the sidebar paints"
)
PY77A
'
# The harness itself. Every guard body is one single-quoted string handed to the shell, so a literal
# apostrophe in it -- prose comments included -- closes that string early, turns the next line into a
# shell command and aborts the audit under `set -e`. That is what happened at iteration 74 and hid 17
# failing guards until iteration 77; the checker is what stops it coming back.
check "Iteration 77 the audit harness cannot be closed early by an apostrophe" bash -c '
  test -f scripts/audit-quote-check.py &&
  python3 -S scripts/audit-quote-check.py scripts/source-audit.sh
'

check "Iteration 77 decision record, worklog and report are bundled" bash -c '
  test -f docs/adr/0098-iteration-77-the-preview-read-asks-the-surface-the-sidebar-paints-and-the-audit-harness-cannot-be-closed-by-an-apostrophe.md &&
  grep -q "ADR-0098" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0098-iteration-77-the-preview-read-asks-the-surface-the-sidebar-paints-and-the-audit-harness-cannot-be-closed-by-an-apostrophe.md &&
  test -f docs/working/inkvault-iteration-77-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-77-report.md
'

# --- Iteration 79 -----------------------------------------------------------
#
# Fourteen reports. The guards below pin the *rules* those reports produced, not the pixels: a
# capitalisation rule that two callers must share, one gate for the hover card, one scrollbar per
# list, one answer per Settings row. Each of them fails on the pre-iteration-79 code, which is what
# makes it a guard rather than a description.
check "Iteration 79 a single newline and a list marker open a block through one shared rule" bash -c '
  grep -qF "pub fn line_prefix_opens_block(line_prefix: &str) -> bool {" crates/core/src/spelling/case.rs &&
  grep -qF "pub use case::{case_correction, line_prefix_opens_block, starts_sentence};" crates/core/src/spelling/mod.rs &&
  python3 -S - <<"PY79A"
from pathlib import Path

case = Path("crates/core/src/spelling/case.rs").read_text()
app = Path("crates/app/src/models/spelling_state.rs").read_text()

def body(text, name):
    start = text.index(f"pub fn {name}(")
    return text[start : text.index("\npub fn ", start + 1)]

# The pass side asks the shared rule, and does so before the whitespace skip that would eat the
# newline. The whole call is pinned, with its argument, so changing what it is asked about fails.
starts = body(case, "starts_sentence")
assert "if line_prefix_opens_block(&before[line_start..]) {" in starts, (
    "the pass rule no longer asks the shared block rule about the line prefix"
)
assert "before.rfind(" in starts, "the pass rule no longer locates the line start"

# The boundary side asks the same rule. Pinning the call *and* its argument is what keeps the two
# sides from drifting apart again, which is the defect this iteration fixed.
plan_start = app.index("pub fn capitalization_plan(")
plan = app[plan_start : app.index("\n#[cfg(test)]", plan_start)]
# Iteration 91 moved the question into one predicate both callers ask (`word_opens_sentence`), so the
# binding this guard used to pin is gone and the pins are now: the refusal that consumes the answer,
# the predicate itself, and the block question inside it. A boundary rule that grew its own copy of
# the question would have to name the shared one to pass, one that asked about different text would
# lose the argument, and a predicate that stopped asking `line_prefix_opens_block` would lose the
# third pin -- which is the one that keeps a single Enter and a list marker opening a block.
assert "if !word_opens_sentence(source, word_start) {" in plan, (
    "the boundary rule no longer asks the shared block rule, or asks it about other text"
)
assert "pub fn word_opens_sentence(source: &str, word_start: usize) -> bool {" in app, (
    "the shared predicate is missing, so the two callers cannot be asking one rule"
)
opens_start = app.index("pub fn word_opens_sentence(")
opens = app[opens_start : app.index("\npub fn ", opens_start + 1)]
assert "inkvault_core::spelling::line_prefix_opens_block(&before[line_start..])" in opens, (
    "the shared predicate keeps the block question, and asks it about the line prefix"
)
# The replaced rule, pinned out of the *whole* file rather than out of the function body: the
# sentence that stated it was a doc comment above the function, which a body slice never reads.
assert "is a hard-wrapped line of the *same* paragraph" not in app, (
    "the doc still states the superseded newline rule"
)
PY79A
'

check "Iteration 79 the marker table covers bullets and ordered markers and nothing else" bash -c '
  python3 -S - <<"PY79B"
from pathlib import Path

case = Path("crates/core/src/spelling/case.rs").read_text()
start = case.index("pub fn line_prefix_opens_block(")
rule = case[start : case.index("\n}", start)]

# Written with chr(39) because this whole guard is one single-quoted shell string and a literal
# apostrophe would close it early -- the iteration-77 failure mode. The characters being matched
# are Rust char literals, which are spelled with exactly that character.
q = chr(39)
bullets = "Some(" + q + "*" + q + " | " + q + "-" + q + " | " + q + "+" + q + " | " + q + "\u2022" + q + ") => chars.next().is_none(),"
assert bullets in rule, (
    "a bullet no longer opens a block, or a bullet with content after it does"
)
assert "if digits > ORDERED_MARKER_MAX_DIGITS {" in rule, (
    "the ordered marker lost its digit bound"
)
policy = Path("crates/core/src/spelling/policy.rs").read_text()
assert "pub const ORDERED_MARKER_MAX_DIGITS: usize = 3;" in policy, (
    "the digit bound must be one named policy constant, not a literal in the rule"
)
assert "matches!(rest, \".\" | \")\")" in rule, (
    "an ordered marker is no longer exactly digits followed by one terminator"
)
PY79B
'

check "Iteration 79 the flat file list has a scrollbar of its own" bash -c '
  python3 -S - <<"PY79C"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

flat = body("render_flat_files")
assert "let scrollbar = self.render_scrollbar(ScrollbarKind::Flat, cx);" in flat, (
    "the flat list builds no scrollbar"
)
assert ".child(scrollbar)" in flat, "the flat scrollbar is built and never composed"

assert "ScrollbarKind::Flat =>" in body("scrollbar_metrics"), (
    "the flat scrollbar has no metrics of its own"
)
render = body("render_scrollbar")
assert "ScrollbarKind::Flat => (\"flat-scrollbar-thumb\", \"flat-scrollbar-track\")," in render, (
    "the flat scrollbar reuses another surface ids"
)
enum_start = text.index("enum ScrollbarKind {")
assert "    Flat," in text[enum_start : enum_start + 1200], (
    "ScrollbarKind has no Flat variant"
)
PY79C
'

check "Iteration 79 both file lists end on a stated inset instead of a symmetric padding" bash -c '
  python3 -S - <<"PY79D"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

for name in ("render_flat_files", "render_tree"):
    render = body(name)
    assert ".pt(rems(SIDEBAR_LIST_TOP_INSET / 16.0))" in render, (
        f"{name} does not use the shared top inset"
    )
    assert ".pb(rems(SIDEBAR_LIST_BOTTOM_INSET / 16.0))" in render, (
        f"{name} does not use the shared bottom inset"
    )
    assert ".py_2()" not in render, f"{name} still pads both ends symmetrically"

assert "const SIDEBAR_LIST_TOP_INSET: f32 = 4.0;" in text, "the top inset is not stated"
assert "const SIDEBAR_LIST_BOTTOM_INSET: f32 = 8.0;" in text, "the bottom inset is not stated"
PY79D
'

check "Iteration 79 a rename previews its new name from the moment it is dispatched" bash -c '
  python3 -S - <<"PY79E"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

commit = body("commit_rename")
assert "self.arm_pending_rename_preview(&edit.relative_path, &preview_to)" in commit, (
    "the rename no longer arms its preview at dispatch"
)
assert "rename_target_relative_path(&edit.relative_path, &edit.value, rename_is_file)" in commit, (
    "the rename no longer computes the name it is about to write"
)
# Every refusal path clears it again, so a refused rename cannot leave a name on screen that the
# vault does not have.
assert "self.pending_rename_preview = None;" in commit, (
    "a refused rename leaves its preview armed"
)
PY79E
'

check "Iteration 79 a Settings shell row paints the value its own handler writes" bash -c '
  python3 -S - <<"PY79F"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

helper = body("shell_row_bool")
assert "if self.target_shell.is_locked(key) {" in helper, (
    "the row helper no longer asks whether the profile owns the row"
)
assert "            effective\n        } else {\n            preference\n        }" in helper, (
        "the row helper paints something other than the profile value or the preference"
)

minimap = body("shell_row_minimap")
assert "self.target_shell.is_locked(ShellKey::Minimap)" in minimap, (
    "the cyclic row no longer asks whether the profile owns it"
)

setter = body("set_target_shell_row")
assert "(ShellKey::Minimap, PrefValue::Minimap(mode)) => {" in setter, (
    "the cyclic row is not written through the workspace setter"
)
assert "self.settings.minimap_mode = mode;" in setter, (
    "the cyclic row does not keep the preference it is about to push in step"
)
assert "workspace.set_shell_pref(key, value, cx)" in setter, (
    "the write no longer goes through the one setter that refuses a locked row"
)
PY79F
'

check "Iteration 79 the file hover card has exactly one gate" bash -c '
  grep -qF "    FileTooltips," crates/core/src/shell/profile.rs &&
  grep -qF "pub const ALL: [Self; 18] = [" crates/core/src/shell/profile.rs &&
  grep -qF "file_tooltips: Option<bool>," crates/core/src/shell/profile.rs &&
  grep -qF "pub file_tooltips: bool," crates/core/src/shell/resolver.rs &&
  grep -qF "let expected: [[KeyPolicy; 3]; 18] = [" crates/core/src/shell/tests.rs &&
  grep -qF "FileTooltips      */ [Soft, Soft, Soft]," crates/core/src/shell/tests.rs &&
  python3 -S - <<"PY79G"
text = __import__("window_source").text()

def body(name):
    # Matches a plain method and a `pub(super)` one: the gate is declared `pub(super) fn` because
    # every surface in the module calls it.
    start = text.index(f"fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

begin = body("begin_file_tooltip")
assert "if !self.effective_file_tooltips() {" in begin, (
    "the one gate no longer asks the resolved shell"
)
assert "return;" in begin, "the gate no longer refuses"
# A refusal cancels the hover it interrupts, so a card that started while the row was on cannot
# paint after it is turned off.
assert "self.file_tooltip_generation = self.file_tooltip_generation.wrapping_add(1).max(1);" in begin, (
    "the refusal does not cancel a hover already in flight"
)

settings = __import__("pathlib").Path("crates/app/src/ui/window/settings.rs").read_text()
assert "ShellKey::FileTooltips," in settings, "Settings has no row for the hover card"
# The receiver is deliberately not pinned: the row lives in a listener closure that calls through
# `this`, and pinning `self.` here asserted a spelling rather than the wiring. The call itself is
# pinned whole, so a row that writes another key, or hands the handler a different value, fails.
assert ".set_target_shell_soft(ShellKey::FileTooltips, next, cx);" in settings, (
    "the Settings row does not write the soft override"
)
PY79G
'

check "Iteration 79 pasted whitespace that the source marked as preserved survives" bash -c '
  grep -qF "fn style_preserves_whitespace(attrs: &str) -> bool {" crates/app/src/rich_clipboard.rs &&
  grep -qF "pre_style_depth: usize," crates/app/src/rich_clipboard.rs &&
  grep -qF "fn preserves_whitespace(&self) -> bool {" crates/app/src/rich_clipboard.rs &&
  grep -qF "fn block_boundary(&mut self) {" crates/app/src/rich_clipboard.rs &&
  python3 -S - <<"PY79H"
from pathlib import Path

source = Path("crates/app/src/rich_clipboard.rs").read_text()

# The detection has to be a CSS value test, not a tag test: the whole point is that the payload does
# not use a pre tag.
detect = source[
    source.index("fn style_preserves_whitespace(attrs: &str) -> bool {") :
    source.index("fn inline_style_from_attrs(attrs: &str) -> InlineStyle {")
]
assert "property.trim().eq_ignore_ascii_case(\"white-space\")" in detect, (
    "the preserved-whitespace test no longer looks at the white-space property"
)
assert "\"pre\" | \"pre-wrap\" | \"break-spaces\"" in detect, (
    "the preserved-whitespace test lost a value that preserves spaces"
)

# A block inside preserved whitespace is a line, not a paragraph.
boundary = source[
    source.index("fn block_boundary(&mut self) {") :
    source.index("fn list_continuation_prefix(&self) -> String {")
]
assert "if self.preserves_whitespace() {\n            self.newline();" in boundary, (
    "a block boundary inside preserved whitespace is not a line boundary"
)
assert "self.paragraph_break();" in boundary, (
    "ordinary blocks lost their paragraph break"
)
PY79H
'

check "Iteration 79 the flat list filter can also match the preview line" bash -c '
  grep -qF "const FLAT_FILTER_MATCHES_PREVIEW: bool = true;" crates/app/src/ui/window/mod.rs &&
  grep -qF "const FLAT_FILTER_PREVIEW_SWEEP_MAX: usize = 512;" crates/app/src/ui/window/mod.rs &&
  grep -qF "flat_unfiltered_ids: Vec<FileId>," crates/app/src/ui/window/mod.rs &&
  python3 -S - <<"PY79I"
text = __import__("window_source").text()

def body(name):
    start = text.index(f"    fn {name}(")
    return text[start : text.index("\n    fn ", start + 1)]

flat = body("render_flat_files")
assert "let match_preview = FLAT_FILTER_MATCHES_PREVIEW && !filter.is_empty();" in flat, (
    "the filter no longer decides once whether the preview is part of the match"
)
assert ".is_some_and(|preview| preview.to_lowercase().contains(&filter))" in flat, (
    "the preview half of the filter is gone"
)
assert "self.flat_unfiltered_ids = ordered.iter().map(|node| node.id).collect();" in flat, (
    "the unfiltered row order is not recorded for the sweep"
)
assert "filter_match_highlights(&flat_filter, &preview_text)" in flat, (
    "the second line no longer marks what kept the row on screen"
)

pump = body("request_flat_previews")
assert "let filter_sweep = FLAT_FILTER_MATCHES_PREVIEW && !self.sidebar_filter_folded().is_empty();" in pump, (
    "the sweep does not wake for a query"
)
assert ".take(FLAT_FILTER_PREVIEW_SWEEP_MAX)," in pump, (
    "the sweep is unbounded, so one query reads the whole vault"
)
assert "if !two_line && !filter_sweep {" in pump, (
    "the single-line list never asks for the bodies its filter needs"
)
PY79I
'

check "Iteration 79 four colour-scheme families ship as data and meet the contrast floor" bash -c '
  test -f crates/app/assets/themes/inkvault-horizon.json &&
  test -f crates/app/assets/themes/inkvault-simplenote.json &&
  test -f crates/app/assets/themes/inkvault-catppuccin.json &&
  test -f crates/app/assets/themes/inkvault-rose-pine.json &&
  grep -qF "include_bytes!(\"../../assets/themes/inkvault-horizon.json\")" crates/app/src/theme/loader.rs &&
  grep -qF "include_bytes!(\"../../assets/themes/inkvault-simplenote.json\")" crates/app/src/theme/loader.rs &&
  grep -qF "include_bytes!(\"../../assets/themes/inkvault-catppuccin.json\")" crates/app/src/theme/loader.rs &&
  grep -qF "include_bytes!(\"../../assets/themes/inkvault-rose-pine.json\")" crates/app/src/theme/loader.rs &&
  grep -qF "\"Horizon Dark\"," crates/app/src/theme/loader.rs &&
  grep -qF "\"Simplenote Light\"," crates/app/src/theme/loader.rs &&
  grep -qF "\"Catppuccin Mocha\"," crates/app/src/theme/loader.rs &&
  grep -qF "\"Rosé Pine Moon\"," crates/app/src/theme/loader.rs &&
  grep -qF "fn every_built_in_variant_meets_the_contrast_floor() {" crates/app/src/theme/loader.rs
'

check "Iteration 79 the theme decision block carries Apply and Reset defaults in one row" bash -c '
  python3 -S - <<"PY79J"
from pathlib import Path

settings = Path("crates/app/src/ui/window/settings.rs").read_text()
start = settings.index("    fn theme_controls(&self, cx: &mut Context<Self>) -> gpui::Div {")
theme = settings[start : settings.index("\n    fn ", start + 1)]

# Apply and Cancel exist only while a preview is pending, and they are built into the decision row
# rather than appended to a trailing actions strip.
assert "let pending = self.theme_preview_original.is_some();" in theme, (
    "the block no longer knows whether a preview is pending"
)
assert "if pending {" in theme, "Apply and Cancel are unconditional"
assert "\"settings-theme-apply\"" in theme and "\"settings-theme-cancel\"" in theme, (
    "Apply or Cancel is gone"
)
assert ".child(div().flex_1())" in theme, (
    "the row has no spacer, so Apply is not left of Reset defaults"
)
assert theme.index("\"settings-theme-apply\"") < theme.index("\"settings-theme-reset\""), (
    "Apply no longer precedes Reset defaults"
)
# One block: the chips, the pending sentence and the two decisions share it.
assert ".child(decision_block)" in theme, "the decision block is built and never composed"
assert "Previewing {name} — not applied yet" in theme, (
    "the block does not say that a preview is not applied yet"
)
PY79J
'

check "Iteration 79 decision record, worklog and report are bundled" bash -c '
  test -f docs/adr/0099-iteration-79-a-single-newline-and-a-list-marker-open-a-block-and-the-hover-card-is-one-soft-row.md &&
  grep -q "ADR-0099" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0099-iteration-79-a-single-newline-and-a-list-marker-open-a-block-and-the-hover-card-is-one-soft-row.md &&
  grep -qF "hard-wrapped line of the same paragraph and capitalizes nothing" docs/adr/0099-iteration-79-a-single-newline-and-a-list-marker-open-a-block-and-the-hover-card-is-one-soft-row.md &&
  grep -q "Iteration 79" CHANGELOG.md &&
  test -f docs/working/inkvault-iteration-79-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-79-report.md
'

# Iteration 80 (ADR-0100): the Settings font filter becomes the shared control, Enter in a bullet
# closes the word, the three chrome rows become writable shell rows, the spoken band is a stated
# colour in every family, the Read Aloud player opens from a keystroke, the find bar becomes a
# bottom panel, and the editor tail padding shrinks. The ADR-0094/0098 architectural rule is
# untouched: the painted surface is still the resolved surface.
check "Iteration 80 the font filter is the shared FilterField with the workspace field geometry" bash -c '
  python3 -S - <<"PY80A"
from pathlib import Path
s = Path("crates/app/src/ui/window/settings.rs").read_text()
def body(source, name):
    start = source.index("fn " + name + "(")
    seps = ("\nfn ", "\n    fn ", "\n    pub(super) fn ", "\npub fn ", "\n}", "\n#[cfg(test)]")
    ends = [source.find(sep, start + 1) for sep in seps]
    return source[start:min(end for end in ends if end != -1)]
settings = s
assert "font_filter: FilterField," in settings, "the picker filter is the shared control"
render = body(settings, "render_font_filter_field")
# The caret is a zero-width child between the two text halves, exactly as the workspace filter
# draws it: a caret with a width of its own pushes the text one glyph aside, and a caret drawn
# after a placeholder is not where typing starts at all.
assert "caret_slot(caret_visible, rems(CARET_SLOT_HEIGHT / 16.0))" in render, (
    "the caret has no width of its own"
)
# Iteration 95, item 4: the placeholder is drawn through the layer now. It used to be a
# `FONT_FILTER_PLACEHOLDER` const, and a const cannot hold a message id -- `tr` hands back a leaked
# table entry, not a literal -- which is exactly why this one field stayed English in every
# language. The pin is therefore the call, and the second assertion keeps the const from coming
# back, because a const would pass a looser pin while silently re-breaking the translation.
assert "tr(\"Filter fonts…\").to_owned()" in render, "the placeholder is the after half"
assert "FONT_FILTER_PLACEHOLDER" not in settings, (
    "the placeholder must not go back to a const: a const cannot hold a message id"
)
assert "FONT_FILTER_TEXT_SIZE" in render, "the text size is one named constant"
handler = body(settings, "handle_font_filter_key")
# The old handler returned early on any modifier, which is exactly why the chords did nothing.
for chord in ("select_all()", "write_to_clipboard(", "read_from_clipboard()"):
    assert chord in handler, chord
assert "modifiers.platform || keystroke.modifiers.control" in handler, "the chords are answered"
blink = body(settings, "restart_font_filter_blink")
assert "if self.font_filter_blink_running {" in blink and "return;" in blink, (
    "one blink loop per window, guarded by a flag"
)
assert "!settings.font_filter.focused || settings.font_picker.is_none()" in blink, (
    "the loop retires when the field or the picker is gone"
)
close = body(settings, "close_font_picker")
assert "self.font_picker = None;" in close and "self.font_filter.focused = false;" in close, (
    "closing the picker stands the field down"
)
assert "font_filter_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>," in settings, (
    "the pointer hit test reads the painted bounds"
)
assert "fn font_filter_utf16_for_point" in settings, "a press places the caret"
filter_field = Path("crates/app/src/ui/filter_field.rs").read_text()
assert "pub const COUNT: usize = 6;" in filter_field, "the workspace routes six fields"
assert "pub const ALL: [Self; Self::COUNT] = [" in filter_field, (
    "the array is sized from COUNT, which is what the workspace sizes its slots from"
)
assert "FontPicker" not in filter_field, (
    "the picker is not a workspace target: a variant there would index past the slot arrays"
)
profile = Path("crates/core/src/shell/profile.rs").read_text()
assert "FontPicker" not in profile, "and it is not a shell key, so no profile can hide it"
PY80A
'

check "Iteration 80 Enter inside a bullet closes the word before it" bash -c '
  python3 -S - <<"PY80B"
from pathlib import Path
spelling = Path("crates/app/src/ui/window/spelling.rs").read_text()
start = spelling.index("pub(super) fn inserted_text_closes_a_word(")
end = spelling.index("\n}", start)
rule = spelling[start:end]
# The marker arrives with the newline in one edit, so what closes the word is the break at the
# front; what follows it is the next line business. The indent unit is four bytes of separators.
assert "(Some(\x27\\n\x27 | \x27\\r\x27), _) => true," in rule, "a leading line break closes the word"
assert "if inserted == \"    \" {" in rule, "the tab indent unit is separators"
assert "!single.is_alphanumeric()" in rule, "one separator character still closes it"
tests = Path("crates/app/src/ui/window/tests.rs").read_text()
assert "fn enter_in_a_list_closes_the_word_before_it()" in tests, "the regression is pinned"
for sample in ("\\n- ", "\\n* ", "\\n+ ", "\\n1. "):
    assert "inserted_text_closes_a_word(\"" + sample + "\")" in tests, sample
PY80B
'

check "Iteration 80 the three chrome rows are written, read and surfaced in both Settings surfaces" bash -c '
  gq -Fq "sidebar_filter_visible: base.name_filters_visible," crates/core/src/shell/resolver.rs &&
  gq -Fq "sidebar_actions_visible: base.sidebar_actions_visible," crates/core/src/shell/resolver.rs &&
  gq -Fq "status_bar_visible: base.status_bar_visible," crates/core/src/shell/resolver.rs &&
  gq -Fq "pub name_filters_visible: bool," crates/core/src/session.rs &&
  gq -Fq "pub sidebar_actions_visible: bool," crates/core/src/session.rs &&
  gq -Fq "pub status_bar_visible: bool," crates/core/src/session.rs &&
  gq -Fq "self.app.settings.name_filters_visible = on;" crates/app/src/ui/window/shell_policy.rs &&
  gq -Fq "self.app.settings.sidebar_actions_visible = on;" crates/app/src/ui/window/shell_policy.rs &&
  gq -Fq "self.app.settings.status_bar_visible = on;" crates/app/src/ui/window/shell_policy.rs &&
  python3 -S - <<"PY80C"
from pathlib import Path
s = __import__("window_source").text()
header = s[s.index("fn render_right_pane_header("):]
header = header[: header.index("\n    pub(super) fn ", 1) if "\n    pub(super) fn " in header[1:] else header.index("\n    fn ", 1)]
# The mode is mapped to its filter target first, so the outline and the vertical tab list share one
# gate: the shell row decides whether either paints a field or a bare title.
assert "RightPaneMode::Outline => FilterTarget::Outline," in header, (
    "the outline has its own field target"
)
assert "RightPaneMode::Tabs => FilterTarget::VerticalTabs," in header, (
    "the vertical tab list has the fifth field target"
)
assert "if self.shell().sidebar_filter_visible {" in header, (
    "the filter is gated on the name-filter row for every mode"
)
assert "self.render_filter_field(target, cx)" in header, "the field is the one shared builder"
assert ".child(right_pane_mode_label(mode))" in header, "with the row off the pane keeps a bare title"
# Iteration 82 split the pane into a wrapper and `render_right_pane_panel(floating)`, the same
# shape the sidebar took: the wrapper decides floating-ness, the panel paints. The mode
# switcher lives in the panel, so the slice follows it there.
pane = s[s.index("fn render_right_pane_panel("):]
pane = pane[: pane.index("\n    fn ", 1)]
assert ".when(self.shell().sidebar_actions_visible, |pane| {" in pane, (
    "the mode switcher is the pane half of the action-rows row"
)
settings = Path("crates/app/src/ui/window/settings.rs").read_text()
for key in ("ShellKey::SidebarFilter,", "ShellKey::SidebarActions,", "ShellKey::StatusBar,"):
    assert settings.count(key) >= 2, key + " has a row in the standalone window and the overlay"
for field in ("name_filters_visible", "sidebar_actions_visible", "status_bar_visible"):
    assert settings.count("this.settings." + field) >= 2, field + " is written by both surfaces"
# The font filter is never hideable: it is not a shell key, so no row, profile or policy reaches it.
PY80C
'

check "Iteration 80 every built-in family states the spoken band and keeps the red and blue apart" bash -c '
  gq -Fq "fn every_built_in_variant_has_a_translucent_spoken_row_wash()" crates/app/src/theme/loader.rs &&
  gq -Fq "fn diagnostic_roles_stay_red_and_blue_in_every_family()" crates/app/src/theme/loader.rs &&
  python3 -S - <<"PY80D"
import json
from pathlib import Path
# The band is a colour the theme states, not a constant the painter falls back to. Every variant
# of every family names it, translucent, and every variant keeps an error that reads red and an
# info that reads blue -- the two underlines the reader asked to keep apart.
paths = sorted(Path("crates/app/assets/themes").glob("*.json"))
assert len(paths) >= 6, "six families ship"
for path in paths:
    document = json.loads(path.read_text())
    assert document["themes"], path.name + " has no variants"
    for variant in document["themes"]:
        style = variant.get("style", {})
        band = style.get("read_aloud.line_background")
        assert band, variant["name"] + " does not state the spoken band"
        alpha = int(band[7:9], 16)
        assert 0 < alpha < 255, variant["name"] + " band is not translucent"
        error = style.get("error")
        info = style.get("info")
        assert error and info, variant["name"] + " lost a diagnostic role"
        er, eg, eb = int(error[1:3], 16), int(error[3:5], 16), int(error[5:7], 16)
        ir, ig, ib = int(info[1:3], 16), int(info[3:5], 16), int(info[5:7], 16)
        assert er > eg and er > eb, variant["name"] + " error is not red-leaning"
        assert ib > ir, variant["name"] + " info is not blue-leaning"
PY80D
'

check "Iteration 80 the Read Aloud player opens from a keystroke" bash -c '
  gq -Fq "KeyBinding::new(\"cmd-alt-p\", ToggleReadAloudPanel, None)," crates/app/src/keymap.rs &&
  gq -Fq "KeyBinding::new(\"ctrl-alt-p\", ToggleReadAloudPanel, None)," crates/app/src/keymap.rs &&
  gq -Fq "ToggleReadAloudPanel," crates/app/src/commands.rs &&
  gq -Fq ".on_action(cx.listener(Self::on_toggle_read_aloud_panel))" crates/app/src/ui/window/mod.rs &&
  python3 -S - <<"PY80E"
from pathlib import Path
read_aloud = Path("crates/app/src/ui/window/read_aloud.rs").read_text()
start = read_aloud.index("pub(super) fn on_toggle_read_aloud_panel(")
end = read_aloud.index("\n    }", start)
handler = read_aloud[start:end]
# A toggle, not a show: the same chord closes the panel it opened, so the keyboard alone can put
# the player away again.
assert "if self.read_aloud_panel_open {" in handler, "the handler reads the current state"
assert "self.minimize_read_aloud_panel(cx);" in handler and "self.open_read_aloud_panel(cx);" in handler, (
    "open and minimise are both reachable"
)
PY80E
'

check "Iteration 80 the find panel is a composition row and the width model is gone" bash -c '
  python3 -S - <<"PY80F"
from pathlib import Path
s = __import__("window_source").text()
assert "let find_panel = self.find.open.then(|| self.render_find_panel(cx));" in s, (
    "the panel is built once per frame with the other composition rows"
)
# The panel sits between the content row and the status bar: that order is what makes it push the
# note and the sidebars up, and what gives the space back on close.
assert (
    ".when_some(find_panel, |root, panel| root.child(panel))\n"
    "                    .when_some(status, |root, status| root.child(status))"
) in s, "the panel is composed between the content row and the status bar"
find_state = Path("crates/app/src/models/find_state.rs").read_text()
assert "FindBarWidth" not in find_state, "the width model retired with the overlay"
assert "FIND_BAR_STANDARD_WIDTH" not in s and "FIND_BAR_WIDEN_STRIP_WIDTH" not in s, (
    "the width constants are gone too"
)
assert "FIND_WIDEN" not in Path("crates/app/src/ui/icons.rs").read_text(), (
    "and the width glyphs with them"
)
PY80F
'

check "Iteration 80 the editor tail padding is one shrunken constant feeding every subsystem" bash -c '
  gq -Fq "pub const EDITOR_BOTTOM_PADDING: f32 = 56.0;" crates/app/src/ui/editor.rs &&
  python3 -S - <<"PY80G"
from pathlib import Path
editor = Path("crates/app/src/ui/editor.rs").read_text()
# The value is the decision; the authority rule from iteration 61 is unchanged: the minimap reads
# the same constant through its own conversion, so a smaller tail cannot desynchronise the two.
assert "minimap_bottom_padding_units" in editor, "the doc still names the minimap consumer"
s = __import__("window_source").text()
assert "fn minimap_bottom_padding_units(&self) -> f32 {" in s
assert "EDITOR_BOTTOM_PADDING / self.editor_page_metric_row_height().max(1.0)" in s, (
    "the minimap converts the one constant, it does not keep its own"
)
PY80G
'

check "Iteration 80 decision record, worklog and report are bundled" bash -c '
  test -f docs/adr/0100-iteration-80-the-find-panel-is-a-composition-row-and-the-chrome-rows-are-writable.md &&
  grep -q "ADR-0100" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0100-iteration-80-the-find-panel-is-a-composition-row-and-the-chrome-rows-are-writable.md &&
  grep -qF "a fixed 560 logical px" docs/adr/0100-iteration-80-the-find-panel-is-a-composition-row-and-the-chrome-rows-are-writable.md &&
  grep -q "Iteration 80" CHANGELOG.md &&
  test -f docs/working/inkvault-iteration-80-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-80-report.md
'

check "Iteration 81 decision records, worklog and report are bundled" bash -c '
  test -f docs/adr/0104-iteration-81-the-scrollbar-and-the-minimap-describe-the-surface-that-was-painted.md &&
  grep -q "ADR-0104" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0104-iteration-81-the-scrollbar-and-the-minimap-describe-the-surface-that-was-painted.md &&
  grep -qF "wrap_aware_visible_units(total_units, viewport_visual_rows, total_visual_rows)" docs/adr/0104-iteration-81-the-scrollbar-and-the-minimap-describe-the-surface-that-was-painted.md &&
  test -f docs/adr/0105-iteration-81-second-an-opening-quote-typed-over-a-selection-wraps-it.md &&
  grep -q "ADR-0105" docs/adr/README.md &&
  grep -qF "No rule is replaced; no" docs/adr/0105-iteration-81-second-an-opening-quote-typed-over-a-selection-wraps-it.md &&
  test -f docs/adr/0106-iteration-81-third-a-correction-underline-is-its-own-theme-role.md &&
  grep -q "ADR-0106" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0106-iteration-81-third-a-correction-underline-is-its-own-theme-role.md &&
  test -f docs/adr/0107-iteration-81-fourth-a-captured-row-is-a-block-the-extent-is-held-and-a-width-change-remodels-at-once.md &&
  grep -q "ADR-0107" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0107-iteration-81-fourth-a-captured-row-is-a-block-the-extent-is-held-and-a-width-change-remodels-at-once.md &&
  grep -qF "measured per line" docs/adr/0107-iteration-81-fourth-a-captured-row-is-a-block-the-extent-is-held-and-a-width-change-remodels-at-once.md &&
  test -f docs/adr/0108-iteration-81-fifth-the-extent-is-the-raw-measurement-and-a-width-change-remeasures-the-list.md &&
  grep -q "ADR-0108" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0108-iteration-81-fifth-the-extent-is-the-raw-measurement-and-a-width-change-remeasures-the-list.md &&
  grep -qF "adopted with hysteresis" docs/adr/0108-iteration-81-fifth-the-extent-is-the-raw-measurement-and-a-width-change-remeasures-the-list.md &&
  test -f docs/adr/0109-iteration-81-sixth-a-row-the-viewport-cuts-is-not-revealable-by-its-edges-and-an-unrenumbered-edit-does-not-re-pin.md &&
  grep -q "ADR-0109" docs/adr/README.md &&
  grep -q "Supersedes:" docs/adr/0109-iteration-81-sixth-a-row-the-viewport-cuts-is-not-revealable-by-its-edges-and-an-unrenumbered-edit-does-not-re-pin.md &&
  grep -qF "not a separate rule" docs/adr/0109-iteration-81-sixth-a-row-the-viewport-cuts-is-not-revealable-by-its-edges-and-an-unrenumbered-edit-does-not-re-pin.md &&
  grep -q "Iteration 81" CHANGELOG.md &&
  test -f docs/working/inkvault-iteration-81-worklog.md &&
  test -f docs/iteration_reports/inkvault-iteration-81-report.md &&
  grep -q "PARTIAL" docs/iteration_reports/inkvault-iteration-81-report.md
'

# Iteration 81 follow-up: the first attempt at items 3 and 4 shipped two mistakes that the reader
# found immediately — a doubled source line in the scrollbar position, and a row lookup that never
# matched, which turned every keystroke into a one-row nudge.
check "Iteration 81 the scrollbar position reads the block first line and is never held" bash -c '
  python3 -S - <<"PY81FU1"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn editor_scrollbar_observed_units(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
assert "let line_source = row.line_index;" in body, (
    "a captured row carries its block first source line, not an offset inside it"
)
assert "range.start +" not in body, "adding the block start double-counts the line"
# The extent is the raw measurement. A held extent (hysteresis) re-adopts as a step, and a step in
# `total - visible` is a step in progress — the jerk the reader reported back.
assert "latched_scrollbar_extent" not in s
assert "adopt_scrollbar_extent" not in s
assert "SCROLLBAR_EXTENT_TOLERANCE" not in s
assert "editor_scrollbar_extent" not in s
PY81FU1'

check "Iteration 81 a width change re-models the minimap in the same frame" bash -c '
  python3 -S - <<"PY81FU2"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn maybe_dispatch_minimap(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
assert "let columns_changed = self" in body
# Iteration 92, item 3 supersedes the iteration-81 clearing rule: a width change must *rebuild* in
# the same frame, but the old snapshot stays on screen until the replacement arrives. Clearing it
# was what made the minimap band vanish for a frame on every sidebar toggle and window drag.
assert "if document_changed {" in body, (
    "only a document change invalidates the snapshot outright"
)
document_branch = body[body.index("if document_changed {"):]
document_branch = document_branch[: document_branch.index("if document_changed || columns_changed {")]
assert "self.minimap_snapshot = None;" in document_branch, (
    "a snapshot from another document may not stay on screen"
)
branch = body[body.index("if document_changed || columns_changed {"):]
branch = branch[: branch.index("} else if self.minimap_dispatch_due.is_none()")]
assert "self.minimap_dispatch_due = Some(Instant::now());" in branch, (
    "the re-model is dispatched now, not after the typing debounce"
)
assert "self.minimap_snapshot = None;" not in branch, (
    "a width change keeps the stale band until the rebuild lands"
)
PY81FU2'

check "Iteration 81 a width change re-measures the editor list in the same frame" bash -c '
  python3 -S - <<"PY81FU2B"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn sync_editor_list(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
assert "let width_changed =" in body
assert "self.editor_list_wrap_columns = columns;" in body, "the change is noticed through the published width"
branch = body[body.index("if document_changed || width_changed {"):]
branch = branch[: branch.index("} else if old_count != block_count")]
assert "self.editor_list.reset(block_count);" in branch, (
    "the list cached row heights for the old width; a reset is what makes the re-layout immediate"
)
PY81FU2B'

check "Iteration 81 the correction popup does not claim keys while the palette is open" bash -c '
  python3 -S - <<"PY81FU2C"
from pathlib import Path
body = Path("crates/app/src/ui/window/spelling.rs").read_text(encoding="utf-8")
start = body.index("pub(super) fn spelling_keys_armed(&self) -> bool {")
fn_body = body[start:]
fn_body = fn_body[: fn_body.index("\n    }\n", 1)]
# Iteration 101, item 7: the palette was the first surface this was found on and the lightbox the
# second, so the clause is now the shared predicate rather than one `mode ==` (ADR-0209).
assert "if self.overlay_owns_keyboard() {" in fn_body, (
    "a surface above the editor does not disarm the correction context"
)
disarm = fn_body[fn_body.index("if self.overlay_owns_keyboard() {"):]
disarm = disarm[: disarm.index("if self.active_plan().is_some()")]
assert "return false;" in disarm, "the context must be unarmed, not the dismissal disabled"
PY81FU2C'

check "Iteration 81 an edit does not re-pin the viewport while the caret is visible" bash -c '
  python3 -S - <<"PY81FU2D"
from pathlib import Path
s = __import__("window_source").text()
assert "fn active_caret_row_is_visible" in s
assert "fn active_caret_row_overlaps_viewport" in s
assert "fn active_caret_row_edges" in s
start = s.index("fn sync_editor_list(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
skip = body.index("if (count_unchanged && self.active_caret_row_overlaps_viewport())")
anchor = body.index("block_index_for_source_line(edit_anchor.top_source_line)")
assert skip < anchor, "the visibility test is asked before the anchor is resolved"
branch = body[skip:anchor]
assert "None" in branch, "a visible caret means no scroll_to at all, not a re-pinned one"
assert "old_count == block_count" in body, (
    "a row the viewport merely cuts declines the restore only while nothing was renumbered"
)
PY81FU2D'

# Iteration 81 follow-up, third round: the reader's report isolated the jump to insertion alone —
# deletion never moved the view — because printable characters arm two movers the backspace path
# never arms, and both fired on a wrapped row the viewport cuts (ADR-0109).
check "Iteration 81 a row the viewport cuts is not revealable by its edges" bash -c '
  python3 -S - <<"PY81FU5"
from pathlib import Path
s = Path("crates/app/src/ui/window/editor_scroll.rs").read_text(encoding="utf-8")
start = s.index("pub(super) fn coarse_reveal_scroll_delta(")
body = s[start:]
body = body[: body.index("\n}\n", 1)]
assert "let overlaps = row_bottom > viewport_top && row_top < viewport_bottom;" in body, (
    "the cut-row refusal is one overlap test, not a height comparison"
)
cut = body[body.index("if overlaps {"):]
cut = cut[: cut.index("if row_bottom <= viewport_top")]
assert "return None;" in cut, "a cut row leaves the viewport alone; the shaped pass answers"
assert "row_height > viewport_height" not in body, (
    "taller than the viewport is the worst case of a cut row, not a separate rule"
)
mod = __import__("window_source").text()
restore = mod[mod.index("fn sync_editor_list("):]
restore = restore[: restore.index("\n    fn ", 1)]
assert "if (count_unchanged && self.active_caret_row_overlaps_viewport())" in restore, (
    "an unrenumbered edit does not re-pin a viewport the caret row touches"
)
assert "|| self.active_caret_row_is_visible()" in restore, (
    "a count-changing edit keeps the stricter visibility test"
)
PY81FU5'

check "Iteration 81 the command palette owns Escape while it is open" bash -c '
  python3 -S - <<"PY81FU3"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn on_key_down(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
palette = body.index(
    "if event.keystroke.key == \"escape\" && self.search.mode == SearchMode::Spotlight {"
)
find = body.index("if event.keystroke.key == \"escape\" && self.find.open {")
assert palette < find, (
    "the topmost surface is asked first: the palette Escape precedes the find bar"
)
branch = body[palette:find]
assert "self.handle_spotlight_key(event, window, cx);" in branch
assert "cx.stop_propagation();" in branch
assert "return;" in branch
PY81FU3'

check "Iteration 81 re-selecting the active file is not navigation" bash -c '
  python3 -S - <<"PY81FU4"
from pathlib import Path
s = __import__("window_source").text()
start = s.index("fn navigate_to_file(")
body = s[start:]
body = body[: body.index("\n    fn ", 1)]
guard = body.index("&& self.vault.active_file() == Some(file_id)")
capture = body.index("self.capture_active_view_state();")
assert guard < capture, (
    "the no-op decision is made before the view state is captured and restored"
)
branch = body[body.index("if matches!(disposition, NavigationDisposition::CurrentTab)"):capture]
assert "self.vault.active_document.is_some()" in branch, (
    "an unloaded file is still a navigation"
)
# Iteration 90, item 7: both early returns now name what they did, so a create gesture can tell a
# locked refusal from a real arrival. The no-op decisions still happen before the capture.
assert "return NavigationOutcome::AlreadyShown;" in branch
assert "return NavigationOutcome::RefusedLocked;" in branch
PY81FU4'

check "Iteration 81 Horizon Bright keeps its chrome white" bash -c 'python3 -S - <<"PY81FU5"
import json
from pathlib import Path
data = json.loads(
    Path("crates/app/assets/themes/inkvault-horizon.json").read_text(encoding="utf-8")
)
bright = next(v for v in data["themes"] if v["name"] == "Horizon Bright")
style = bright["style"]
assert bright["appearance"] == "light"
for role in ("background", "sidebar.background", "tab_bar.background", "editor.background"):
    assert style[role].upper() == "#FFFFFFFF", (
        f"{role} is {style[role]}: the chrome reads white, the accent carries the colour"
    )
# The warm wash survives only where it marks something, never as a surface.
assert style["element.hover"].upper() != style["background"].upper()
assert style["spelling.correction_underline"].upper() == "#8A807CFF"
PY81FU5'

check "Iteration 80 correction the active find match is a colour every theme states" bash -c '
  gq -Fq "#[serde(rename = \"search.active_match_background\")]" crates/app/src/theme/model.rs &&
  python3 -S - <<"PY80H"
import json
from pathlib import Path
model = Path("crates/app/src/theme/model.rs").read_text()
# The mapping is pinned whole: a token that parses but is never applied would leave every theme on
# the built-in yellow again, which is exactly the defect this correction removes -- the role existed
# since ADR-0050 but no JSON token reached it, so the active match was the one thing in the editor
# the theme could not reach while the plain match wore the theme own fill.
assert (
    "apply!(\n            active_search_match_background,\n            \"search.active_match_background\"\n        );"
) in model, "the refinement applies the token"
for path in sorted(Path("crates/app/assets/themes").glob("*.json")):
    document = json.loads(path.read_text())
    for variant in document["themes"]:
        style = variant.get("style", {})
        active = style.get("search.active_match_background")
        assert active, variant["name"] + " does not state the active match"
        assert active != style.get("search.match_background"), (
            variant["name"] + " states the plain match colour as the active one"
        )
        assert active != style.get("editor.selection.background"), (
            variant["name"] + " states the selection colour as the active match"
        )
        assert active != style.get("read_aloud.line_background"), (
            variant["name"] + " states the spoken band colour as the active match"
        )
PY80H
'

check "Iteration 80 second the profile chords are bound, dispatched and named in the menu" bash -c '
  gq -Fq "KeyBinding::new(\"cmd-ctrl-alt-s\", SelectStandardProfile, None)," crates/app/src/keymap.rs &&
  gq -Fq "KeyBinding::new(\"cmd-ctrl-alt-c\", SelectCodeProfile, None)," crates/app/src/keymap.rs &&
  gq -Fq "KeyBinding::new(\"cmd-ctrl-alt-n\", SelectNotesProfile, None)," crates/app/src/keymap.rs &&
  gq -Fq "SelectStandardProfile," crates/app/src/commands.rs &&
  gq -Fq "SelectCodeProfile," crates/app/src/commands.rs &&
  gq -Fq "SelectNotesProfile," crates/app/src/commands.rs &&
  gq -Fq ".on_action(cx.listener(Self::on_select_standard_profile))" crates/app/src/ui/window/mod.rs &&
  gq -Fq ".on_action(cx.listener(Self::on_select_code_profile))" crates/app/src/ui/window/mod.rs &&
  gq -Fq ".on_action(cx.listener(Self::on_select_notes_profile))" crates/app/src/ui/window/mod.rs &&
  python3 -S - <<"PY80I"
from pathlib import Path
policy = Path("crates/app/src/ui/window/shell_policy.rs").read_text()
# The handlers are thin on purpose: the refusal rules belong to select_profile, so a chord and a
# menu click cannot disagree about what a profile change means.
for profile in ("Standard", "Code", "Notes"):
    assert "let _ = self.select_profile(ShellProfile::" + profile + ", cx);" in policy, profile
keymap = Path("crates/app/src/keymap.rs").read_text()
# The two-modifier spelling was consumed by the OS on N and never reached the window; the third
# modifier is what makes the chord safe, and the two-binding cmd/ctrl pattern would be dead weight
# because cmd is the platform key itself.
for chord in ("cmd-alt-s", "ctrl-alt-s", "cmd-alt-c", "ctrl-alt-c", "cmd-alt-n", "ctrl-alt-n"):
    assert "KeyBinding::new(\"" + chord + "\", Select" not in keymap, (
        chord + " is the OS-consumed two-modifier spelling"
    )
overlays = Path("crates/app/src/ui/window/overlays.rs").read_text()
for hint in ("⌃⌥⌘S", "⌃⌥⌘C", "⌃⌥⌘N", "Ctrl+Alt+Win+S", "Ctrl+Alt+Win+C", "Ctrl+Alt+Win+N"):
    assert hint in overlays, hint + " is named in the menu"
start = overlays.index("for profile in ShellProfile::ALL {")
block = overlays[start : overlays.index(".on_click(cx.listener(move |this, _, _, cx| {", start)]
assert "profile_menu_row_label(profile)" in block, "the label stays the leading flex child"
assert "profile_menu_row_hint(profile)" in block, "the chord hint is the trailing child"
assert ".text_color(TEXT_MUTED)" in block, "the hint is quiet type, not a second label"
assert "scaled_ui_text_px(ui_font_size, 11.0)" in block, "the hint is smaller than the label"
assert "icons::icon(icons::CHECK, 14.0, TEXT_CHROME)" in block, "the check slot survives"
PY80I
'


# Iteration 82, correction (the reader run): the flat list is a queue of *notes*, not of files.
# The first build let image files into it, where a picture has no body, no preview line and
# nothing a two-line row could say about it. The filter must therefore *name* Markdown, and the
# older folder-negation spelling must not come back: `!Folder` is the shape that let images in.
check "Iteration 82 correction the flat list is notes only and images live in the tree" bash -c '
  python3 -S - <<"PY82F"
text = open("crates/app/src/ui/file_tree.rs").read()
start = text.index("pub fn flat_files_with_manual_order(")
body = text[start : text.index("\n}", start)]
assert ".filter(|node| matches!(&node.kind, VaultNodeKind::Markdown))" in body, (
    "the flat list must include Markdown notes only"
)
assert ".filter(|node| !matches!(&node.kind, VaultNodeKind::Folder))" not in body, (
    "the folder-negation filter is the shape that let image files into the flat list"
)
assert "fn the_flat_list_is_notes_only_and_leaves_images_to_the_tree" in text, (
    "the keeper test must stay"
)
PY82F
'

# Iteration 82, correction (the reader run): an image opens like a note, and the tab that holds
# it paints a primitive preview, never the editor. The no-document branch of render_editor has
# to *ask* for the preview before falling back to the placeholder, and the preview itself must
# refuse a tab that does not show an image. The fit is a paint-time clamp, because any
# render-time estimate of the pane size is one frame stale.
check "Iteration 82 correction an image tab paints the preview and the tree opens it with one click" bash -c '
  python3 -S - <<"PY82P"
text = open("crates/app/src/ui/window/mod.rs").read()
start = text.index("    fn render_editor(")
body = text[start : text.index("\n    fn ", start + 1)]
nulldoc = body.index("let Some(document_id) = self.vault.active_document else {")
nulldoc_end = body.index("};", nulldoc)
branch = body[nulldoc:nulldoc_end]
assert "self.render_image_preview()" in branch, (
    "the no-document branch must ask for the image preview before the placeholder"
)
start = text.index("    fn render_image_preview(")
body = text[start : text.index("\n    fn ", start + 1)]
assert "matches!(&node.kind, VaultNodeKind::Image(_))" in body, (
    "the preview must refuse a tab that does not show an image"
)
assert "window.paint_image(" in body, "the picture is painted, not re-encoded"
assert ".clamp(0.01, 1.0)" in body, "the fit downscales to the painted bounds and never upscales"
click = text.index("            VaultNodeKind::Image(_) => {")
arm = text[click : text.index("}", click)]
assert "self.spawn_open_note(file_id)" in arm, (
    "a single click on an image in the tree must navigate to its preview tab"
)
PY82P
'

# Iteration 82, correction (the reader run): the preview decode rides the one image worker and
# cache the editor already uses, under a synthetic owner. The owner is what the result drain
# compares against the active document before splicing an editor row, so it must sit outside
# every id the allocator can hand out -- or a finished preview could splice a row of whatever
# note happens to be open.
check "Iteration 82 correction the preview decode rides the shared worker under a synthetic owner" bash -c '
  python3 -S - <<"PY82O"
text = open("crates/app/src/inline_image.rs").read()
start = text.index("pub fn image_preview_owner()")
body = text[start : text.index("\n}", start)]
assert "DocumentId(u64::MAX)" in body, (
    "the owner must sit outside every id the document allocator hands out"
)
assert "fn the_preview_owner_never_names_a_real_document" in text, (
    "the keeper test must stay"
)
start = text.index("pub fn preview_image_state(")
body = text[start : text.index("\n}", start)]
assert "image_state_for_owner(cache, requests, key, source, image_preview_owner())" in body, (
    "the preview path must use the shared owner-aware helper"
)
start = text.index("pub fn image_state_for_owner(")
body = text[start : text.index("\n}", start)]
# The helper exists because the inline spelling held the RefMut across the match and
# re-borrowed inside the mark_pending arm, aborting the app on the first image click.
assert body.count("borrow_mut") == 1, (
    "the preview cache decision must run under exactly one borrow guard"
)
assert "try_send" in body and "mark_pending" in body, (
    "the decode request and its pending mark stay in the helper"
)
assert "fn the_preview_state_function_never_re_borrows_the_cache_it_holds" in text, (
    "the keeper test must stay"
)
window = open("crates/app/src/ui/window/mod.rs").read()
start = window.index("    fn render_image_preview(")
body = window[start : window.index("\n    fn ", start + 1)]
assert "preview_image_state(" in body, (
    "the preview must ask the tested single-borrow helper for its cache state"
)
assert "borrow_mut" not in body, (
    "the render path must not borrow the image cache itself any more"
)
PY82O
'

check "Iteration 83 an externally deleted tracked note is rescued into the trash before commit_all records the loss" bash -c '
  python3 -S - <<"PY83R"
text = open("crates/app/src/git/trash.rs").read()
start = text.index("pub fn rescue_deleted_into_trash(")
body = text[start : text.index("\n}", start)]
# The extraction is one `ls-tree` of HEAD plus `git cat-file blob HEAD:<path>` per row,
# and every copy is written under the reversible flat trash name before it is staged.
assert "ls-tree" in body, "the rescue must read HEAD as one tree listing"
assert "cat-file" in body and "blob" in body, (
    "the last committed version must be extracted from HEAD"
)
assert "trash_name(" in body, "the copy must carry the reversible trash name"
assert "add\", \"-f\", \"--" in body, "the copy must be staged with -f like every trash entry"
assert "commit\", \"--only" in body, "the rescue must commit --only on the paths it touched"
assert "METADATA_DIR" in body, (
    "a copy deleted from inside .inkvault must never be rescued back"
)
# A failed commit rolls its own copies back, so a retry re-rescues once instead of
# stacking a duplicate per timer tick.
assert body.count("discard_rescued_copies(root, &plans)") == 2, (
    "both the staging failure and the commit failure must discard the written copies"
)
for keeper in (
    "fn an_externally_deleted_note_is_rescued_by_commit_all",
    "fn an_untracked_externally_deleted_file_is_skipped_but_a_tracked_one_is_rescued",
    "fn a_copy_deleted_from_the_trash_folder_itself_is_never_rescued_again",
):
    assert keeper in text, "the keeper test must stay: " + keeper
command = open("crates/app/src/git/command.rs").read()
start = command.index("pub fn commit_all(")
body = command[start : command.index("\npub fn commit_file", start)]
rescue = body.index("rescue_deleted_into_trash(")
bulk = body.index("add\", \"-A")
assert rescue < bulk, "the rescue must run before the bulk add records the deletion"
assert "if rescued > 0 {" in body and body.count("status_all(root)?") >= 2, (
    "after a rescue the held status is stale and must be refreshed"
)
PY83R
'

# Iteration 85, item 1: the reader pasted the same rich clipboard into Obsidian and into InkVault and
# got `****bold****` and `[******label](url)******` where Obsidian writes `**bold**` and
# `**[label](url)**`. The converter opened one delimiter per element, so a `strong` wrapping a span
# that restates the weight wrote two. An emphasis now writes only the part of its style that is not
# already in force, and closing restores the style the parent established.
check "Iteration 85 a pasted emphasis writes only the style that is not already in force" bash -c 'python3 -S - <<"PY85A"
text = open("crates/app/src/rich_clipboard.rs").read()
start = text.index("fn open_emphasis(&mut self, style: InlineStyle) {")
body = text[start : text.index("\n    }", start)]
assert "style.added_over(self.resolved)" in body, (
    "the element must contribute only what the document does not already carry"
)
assert "style.resolved_over(previous)" in body, (
    "the resolved style has to advance with the element"
)
assert "if added.is_plain() {" in body and "written: true," in body, (
    "an element that adds nothing still pushes a frame, so open and close stay paired"
)
assert "self.push_emphasis_frame(&added.opening_marker(), &added.closing_marker(), previous)" in body
close = text[text.index("fn close_emphasis(&mut self) {") :]
close = close[: close.index("\n    }")]
assert "self.resolved = frame.previous;" in close, (
    "closing must restore the style the parent established"
)
frame = text[text.index("struct EmphasisFrame {") :]
frame = frame[: frame.index("}")]
assert "previous: InlineStyle," in frame, "the frame must remember what to restore"
for tag in (
    "\"mark\" => self.open_emphasis(InlineStyle::highlight()),",
    "\"strong\" | \"b\" => self.open_emphasis(InlineStyle::bold()),",
    "\"em\" | \"i\" => self.open_emphasis(InlineStyle::italic()),",
    "\"del\" | \"s\" | \"strike\" => self.open_emphasis(InlineStyle::strike()),",
):
    assert tag in text, "the element must go through the resolved-style model: " + tag
for keeper in (
    "fn a_restated_bold_writes_one_delimiter",
    "fn a_restated_style_between_two_runs_collapses_instead_of_nesting",
    "fn emphasis_inside_a_link_label_stays_inside_it",
):
    assert keeper in text, "the keeper test must stay: " + keeper
PY85A'

# The delimiter belongs outside the label. Written eagerly at the anchor, every opener still pending
# landed inside the label and closed after the destination, which is not valid Markdown at all.
check "Iteration 85 a bold link opens its delimiter outside the label" bash -c 'python3 -S - <<"PY85B"
text = open("crates/app/src/rich_clipboard.rs").read()
start = text.index("            \"a\" => {")
arm = text[start : text.index("            }", start)]
space = arm.index("self.flush_pending_space();")
openers = arm.index("self.write_emphasis_openers();")
bracket = arm.index("self.push_raw(\"[\");")
assert space < openers < bracket, (
    "the held-back space and the pending delimiters must both precede the bracket"
)
assert "self.links.push(attr_value(attrs, \"href\"));" in arm
assert "fn a_bold_link_opens_its_delimiter_before_the_bracket" in text
assert "fn a_space_before_a_bold_link_stays_outside_the_delimiter" in text
PY85B'

# `Godot_(game_engine)` ends the destination at the first closing parenthesis, so the link points at
# a truncated URL and the rest becomes text. Obsidian escapes both, and that was the last difference
# between the two conversions of the captured payload.
check "Iteration 85 a link destination escapes its parentheses" bash -c 'python3 -S - <<"PY85C"
text = open("crates/app/src/rich_clipboard.rs").read()
start = text.index("fn escape_link_destination(target: &str) -> String {")
body = text[start : text.index("\n}", start)]
q = chr(39)
needle = "matches!(ch, " + q + "(" + q + " | " + q + ")" + q + ")"
assert needle in body, "the destination escaper must escape both parentheses"
assert "self.push_raw(&format!(\"]({})\", escape_link_destination(&href)));" in text, (
    "a link destination must go through the escaper"
)
assert "escape_link_destination(&src)" in text, "an image destination must too"
assert "fn parentheses_in_a_link_destination_are_escaped" in text
assert "fn parentheses_in_an_image_destination_are_escaped_too" in text
PY85C'

# Iteration 85, item 2: `[[1](url)]` was painted with the link style starting at the outer bracket,
# so the closing one fell outside it. CommonMark opens the link at the innermost unmatched bracket,
# which is what the scanner now does.
check "Iteration 85 a link opens at the innermost unmatched bracket" bash -c 'python3 -S - <<"PY85D"
text = open("crates/core/src/display_map/builder.rs").read()
start = text.index("fn label_brackets_are_balanced(label: &str) -> bool {")
body = text[start : text.index("\n}", start)]
assert "depth += 1" in body and "return false" in body and "depth == 0" in body, (
    "an unmatched closing bracket and an unclosed opener must both disqualify the label"
)
scan = text.index("fn project_markdown_link_or_image(")
scan_body = text[scan : text.index("\nfn project_highlight(", scan)]
check_at = scan_body.index("label_brackets_are_balanced(&text[open..label_close])")
target_at = scan_body.index("let target_start = label_close + 2;")
assert check_at < target_at, (
    "the label has to be rejected before the destination is measured from it"
)
golden = open("crates/core/tests/display_map_golden.rs").read()
for keeper in (
    "fn a_link_inside_literal_brackets_paints_only_its_label",
    "fn two_links_inside_one_literal_bracket_pair_paint_both_labels_only",
    "fn a_balanced_bracket_inside_link_text_is_still_a_link",
):
    assert keeper in golden, "the keeper test must stay: " + keeper
PY85D'

# The reader's vault held fifteen commits that contain no note — a `.DS_Store` from the Finder, and
# a vault config written by a sidebar toggle. The timer now records notes and the vault config by
# default, media only on request, and the trash always: a filter that skipped everything under
# `.inkvault/` would undo iteration 83's rescued deletion.
#
# Iteration 109 folded the always-committed paths into one branch (the vault config, the repository's
# control files and the trash) and moved the junk test into the shared `is_os_junk_path` predicate —
# the same one `status_all` filters rows with, so the file and the filter cannot disagree (ADR-0248).
check "Iteration 85 the timed auto-commit commits notes and config, media only on request" bash -c 'python3 -S - <<"PY85E"
text = open("crates/app/src/git/command.rs").read()
start = text.index("fn auto_commit_keeps(path: &str, scope: AutoCommitScope) -> bool {")
body = text[start : text.index("\n}", start)]
junk = body.index("is_os_junk_path(path)")
config = body.index("path == VAULT_CONFIG_PATH")
trash = body.index("path.starts_with(\".inkvault/trash/\")")
note = body.index("is_note_path(path)")
scope = body.index("scope == AutoCommitScope::NotesConfigAndMedia")
assert junk < config < note < scope, (
    "the rule must answer junk first, then the always-committed paths, then the scope"
)
assert "return false" in body[junk:config], "OS junk is the one unconditional refusal"
assert body.rstrip().endswith("scope == AutoCommitScope::NotesConfigAndMedia"), (
    "the scope comparison must be the final answer"
)
always = body[config:note]
for needle in ("is_repository_control_path(path)", "path.starts_with(\".inkvault/trash/\")"):
    assert needle in always, (
        "the always-committed branch must name " + needle + ": a repository control file left to "
        "the scope is the reader report about `.gitignore`"
    )
assert trash < note, "a rescued copy is content whatever its extension"
assert body.count("return true;") == 2, (
    "only the always-committed branch (vault config, control files, trash) and the note branch may "
    "answer early: a third early answer is exactly the mutation the media tests were written to catch"
)
assert body.count("return false;") == 1, "one unconditional refusal, and only for junk"
listing = text[text.index("const OS_JUNK_FILES"):]
listing = listing[: listing.index(";")]
for name in (".DS_Store", "Thumbs.db", "desktop.ini"):
    assert chr(34) + name + chr(34) in listing, "the junk list must name " + name
assert "const VAULT_CONFIG_PATH: &str = \".inkvault/vault.json\";" in text
scan = text.index("pub fn commit_all(")
commit = text[scan : text.index("\npub fn commit_file", scan)]
filter_at = commit.index(".filter(|change| auto_commit_keeps(&change.path, scope))")
add_at = commit.index("add.args([\"add\", \"-A\", \"--\"])")
assert filter_at < add_at, "the scope has to be applied before anything is staged"
assert "if changes.is_empty() {" in commit, "an out-of-scope snapshot alone must end the tick"
for keeper in (
    "fn auto_commit_never_records_the_finders_own_files",
    "fn auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick",
    "fn auto_commit_leaves_media_alone_until_the_reader_asks_for_it",
    "fn auto_commit_still_commits_a_copy_that_lives_in_the_trash",
):
    assert keeper in text, "the keeper test must stay: " + keeper
PY85E'

# A status row need not stage anything — a file rewritten byte for byte leaves the index equal to
# HEAD — and the old path turned that into "There are no staged changes to commit", an error the
# reader did nothing to earn. An idle tick must also say nothing at all.
check "Iteration 85 an auto-commit that stages nothing makes no commit and no notice" bash -c 'python3 -S - <<"PY85F"
text = open("crates/app/src/git/command.rs").read()
scan = text.index("pub fn commit_all(")
commit = text[scan : text.index("\npub fn commit_file", scan)]
probe = commit.index("if !staged_changes_exist(root)? {")
commit_at = commit.index("commit_staged(root, message)?;")
assert probe < commit_at, "the index must be asked before the commit is made"
helper = text[text.index("fn staged_changes_exist(root: &Path) -> Result<bool, String> {"):]
helper = helper[: helper.index("\n}")]
assert "Some(1) => Ok(true)" in helper and "Some(0) => Ok(false)" in helper, (
    "the probe must answer on the index, not on the status snapshot"
)
notice = text[text.index("impl CommitOutcome {"):]
notice = notice[: notice.index("\n}")]
# Iteration 97: the fact leaves the worker, and the sentence belongs to the window. A tick that
# committed nothing still says nothing, through the then_some form.
assert "Option<super::worker::GitNotice>" in notice, (
    "the notice is a sentence in a module that has no interface again"
)
assert "GitNotice::AutoCommit {" in notice, "the notice no longer names what happened"
assert "then_some" in notice, "a tick that committed nothing must not produce a notice"
for keeper in (
    "fn staged_changes_exist_answers_false_when_the_index_matches_head",
):
    assert keeper in text, "the keeper test must stay: " + keeper
PY85F'

# Media in history is a settings decision, not a constant: the row exists in both settings surfaces
# and the tick reads it at dispatch time, so a choice made while the timer waits applies to the tick
# that fires next.
check "Iteration 85 media in automatic commits is a settings row on both surfaces" bash -c 'python3 -S - <<"PY85G"
core = open("crates/core/src/session.rs").read()
assert "pub git_auto_commit_media: bool," in core, "the preference must be a settings field"
assert "git_auto_commit_media: false," in core, "and it must default to off (iteration 109)"
assert "fn media_auto_commit_defaults_off_and_on_survives_a_round_trip" in core
standalone = open("crates/app/src/ui/window/settings.rs").read()
assert "settings-window-git-auto-commit-media" in standalone, (
    "the settings window must offer the row"
)
assert "!this.settings.git_auto_commit_media" in standalone, (
    "the row must toggle the preference rather than set it"
)
overlay = open("crates/app/src/ui/window/mod.rs").read()
assert "settings-git-auto-commit-media" in overlay, "the in-window settings must offer it too"
assert "!this.app.settings.git_auto_commit_media" in overlay, (
    "the in-window row must toggle the same preference"
)
tick = open("crates/app/src/ui/window/git.rs").read()
start = tick.index("fn maybe_auto_commit_git(&mut self) -> bool {")
body = tick[start : tick.index("\n    }", start)]
assert "scope: if self.app.settings.git_auto_commit_media {" in body, (
    "the request must be built from the setting, not from a constant"
)
assert "GitRequest::CommitAll" in body
assert "AutoCommitScope::NotesConfigAndMedia" in body and "AutoCommitScope::NotesAndConfig" in body
PY85G'

# Media is routed through Git LFS when the reader asks for it in history: the mapping is written once,
# into the repository config and the file Git actually reads, and it never touches the global config.
check "Iteration 85 media in history goes through Git LFS when it is installed" bash -c 'python3 -S - <<"PY85H"
text = open("crates/app/src/git/command.rs").read()
start = text.index("fn ensure_media_lfs(root: &Path) -> Result<bool, String> {")
body = text[start : text.index("\n}\n", start)]
assert "\"lfs\", \"install\", \"--local\"" in body, (
    "LFS must be configured per repository, never globally"
)
assert "media_lfs_configured(root)" in body, (
    "a repository already carrying the current rule must not be rewritten"
)
assert "managed_attributes(&existing)" in body, (
    "the block is written as a whole, so an older extension list becomes the complement rule"
)
assert "MEDIA_LFS_MARKER" in text, "the managed block must be recognisable"
assert "filter=lfs diff=lfs merge=lfs -text" in text, (
    "the attribute line is what makes Git route media to the filter"
)
scan = text.index("pub fn commit_all(")
commit = text[scan : text.index("\npub fn commit_file", scan)]
available = commit.index("git_lfs_available()")
setup = commit.index("ensure_media_lfs(root)")
staged = commit.index("add.args([\"add\", \"-A\", \"--\"])")
assert available < setup < staged, "the mapping has to exist before the media is staged"
assert "is_media_path(&change.path)" in commit, (
    "only media routes to LFS: a script committed under the same scope must not configure it"
)
assert "fn media_without_git_lfs_is_skipped_rather_than_stored_as_a_blob" in text
assert "extra_paths.push(GIT_ATTRIBUTES_PATH)" in commit, (
    "the mapping itself belongs in the same commit as the media it routes"
)
assert "fn media_lfs_is_configured_once_and_only_when_git_lfs_answers" in text
PY85H'


# Iteration 86: seven reported defects. Each guard pins the *invariant* the fix restored rather than
# the edit that restored it, so a later change that re-breaks the behaviour trips it.

check "Iteration 86 the scan window widens to the margin before it widens to a word" bash -c '
  gq -q "an_incremental_window_starts_and_ends_on_word_boundaries" crates/app/src/spellcheck.rs &&
  gq -q "a_window_pass_never_reports_a_fragment_of_a_word" crates/app/src/spellcheck.rs &&
  python3 -S - <<"PY86A"
from pathlib import Path
source = Path("crates/app/src/spellcheck.rs").read_text(encoding="utf-8")
start = source.index("fn changed_window(")
body = source[start : source.index("\n    fn ", start + 10)]
# The ordering *is* the fix. Snapping to a word boundary and then subtracting the 96-byte margin
# undoes the snap: the margin lands inside whatever word sits there and the checker judges that
# fragment -- `Подсветка` arrives as `етка`. Asserting that both calls exist would pass on the broken
# order, and so would a bare `body.index("WINDOW_MARGIN_BYTES")`, because the *end* edge carries a
# margin too and after the regression it is the first one in the function. Each edge is therefore
# pinned in its own arm, and the order of the three steps is pinned across the whole body.
start_arm = body[body.index("let mut start") : body.index("let mut end")]
assert "expand_left_to_word(new, prefix).saturating_sub(WINDOW_MARGIN_BYTES)" in start_arm, (
    "the margin must be applied to the expanded start edge, in one expression"
)
end_arm = body[body.index("let mut end") : body.index("while start > 0")]
assert "expand_right_to_word(new, new.len() - suffix)" in end_arm
assert ".saturating_add(WINDOW_MARGIN_BYTES)" in end_arm, "and to the end edge"
# The character snap follows both edges, and the word expansion is the last step -- it is the one
# that carries the guarantee, so nothing may widen the window after it.
snap = body.index("!new.is_char_boundary(start)")
word = body.index("start = expand_left_to_word(new, start);")
assert body.index("let mut end") < snap < word, "margin, then the character snap, then the word edge"
assert "expand_right_to_word(new, end)" in body[word:], "the right edge is re-expanded too"
PY86A'

check "Iteration 86 a fenced Markdown block is highlighted as Markdown" bash -c '
  gq -q "a_markdown_fence_is_highlighted_as_markdown" crates/app/src/ui/syntax.rs &&
  gq -q "markdown_emphasis_code_links_and_markers_get_their_own_colours" crates/app/src/ui/syntax.rs &&
  python3 -S - <<"PY86B"
from pathlib import Path
source = Path("crates/app/src/ui/syntax.rs").read_text(encoding="utf-8")
# The family has to be reachable by the names a note actually writes, and it has to be a family --
# a `Family::Markdown` that no alias resolves to is a highlighter nothing can ask for.
assert "\"md\" | \"markdown\" => Some(\"markdown\")" in source, "the aliases a fence can name"
assert "Some(\"markdown\") => Family::Markdown" in source, "the alias resolves to the family"
# Every construct the family claims has its own scanner, and the plain-prose test keeps the set from
# swallowing text that is not syntax.
for scanner in (
    "md_comment_re", "md_inline_code_re", "md_heading_re", "md_quote_marker_re",
    "md_list_marker_re", "md_link_re", "md_strong_re", "md_emphasis_re", "md_strike_re",
):
    assert scanner + "()" in source, scanner + " is not wired into the family"
assert "fn markdown_prose_keeps_its_quotes_and_numbers_plain" in source
PY86B'

check "Iteration 86 answering the network-image prompt does not move the reader" bash -c '
  python3 -S - <<"PY86C"
from pathlib import Path
prompt = Path("crates/app/src/ui/window/image_prompt.rs").read_text(encoding="utf-8")
# `editor_list_document = None` tells `sync_editor_list` the document changed, which drops its scroll
# anchor and rebuilds from the top -- so answering the prompt threw the reader to the beginning of
# the note. The projection is what actually changed, so the projection is all that may be dropped.
assert "self.editor_list_document = None" not in prompt, (
    "clearing the list identity resets the scroll position"
)
assert prompt.count("self.editor.invalidate_projection();") >= 2, (
    "both the policy answer and the rewrite have to rebuild the rows"
)
PY86C'

check "Iteration 86 a table claims a horizontal gesture in the capture phase" bash -c 'python3 -S - <<"PY86E"
from pathlib import Path
layout = Path("crates/app/src/ui/window/table_layout.rs").read_text(encoding="utf-8")
claim_start = layout.index("pub(super) fn table_wheel_claim(")
claim = layout[claim_start:]
# The axis rule, the tie rule and the edge rule are the whole behaviour, and each one is a line that
# a later edit could drop without any test noticing. `|dx| <= |dy|` is the dominance test *with the
# tie going to the page*; a strict `<` would move the table on a 45-degree swipe.
assert "if delta_x.abs() <= delta_y.abs() {" in claim, "the axis is decided by dominance, ties to the page"
assert "if delta_x == 0.0 {" in claim, "a wheel with no x at all is unambiguously the page"
assert "let next = clamp_table_scroll(offset - delta_x, overflow);" in claim, (
    # Superseded by ADR-0226 (iteration 105). The offset is a *scroll position*, so a forward
    # gesture subtracts on both axes -- the same rule the GPUI `List` follows (`scroll_top -
    # delta.y`). Iteration 86 pinned the opposite sign, quoted here because this guard used to
    # assert it: "the claimed offset is clamped before it is written", against
    # `clamp_table_scroll(offset + delta_x, overflow)`. The reader inverted the direction; the
    # clamp, the dominance rule, the tie rule and the edge rule below are unchanged.
    "the claimed offset is clamped before it is written, and a forward gesture subtracts"
)
assert "if next == clamp_table_scroll(offset, overflow) {" in claim, (
    "a gesture the table cannot obey is handed back, not swallowed"
)
assert "if !delta_x.is_finite() || !delta_y.is_finite() || !overflow.is_finite() {" in claim

render = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
# The ordering fact this exists for: `List::paint` paints its items and only *then* registers its own
# wheel listener, and the bubble phase runs in reverse registration order -- so the bubble handler of
# a row can never outrank the list that contains it. Capture runs first, and stopping there prevents
# the bubble phase entirely.
assert "if phase != DispatchPhase::Capture" in render, "the table must claim in the capture phase"
assert ".on_scroll_wheel(" not in render, (
    "a bubble handler here is dead code at best: the list has already scrolled"
)
# ... and it must only stop propagation when it actually took the gesture, or the note becomes
# unscrollable with the pointer over a wide table.
assert "if claimed {" in render and "cx.stop_propagation();" in render
window = __import__("window_source").text()
assert "fn scroll_table_from_wheel(" in window
assert "TableWheelClaim::Leave => false," in window, "leaving the gesture must not claim it"
PY86E'

check "Iteration 105 a collapsed construct in a cell is one unit for every gesture" bash -c 'python3 -S - <<"PY105A"
from pathlib import Path
keys = Path("crates/app/src/ui/window/table_keys.rs").read_text(encoding="utf-8")
edit = Path("crates/app/src/ui/window/table_edit.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()

# The rule lives in the pure module, and it is scoped to a rendered table row on purpose: a future
# replacement run elsewhere must not inherit a deletion rule it was not designed for.
assert "pub(super) fn table_atomic_span(" in keys
start = keys.index("pub(super) fn table_atomic_span(")
body = keys[start:keys.index("\n}\n", start)]
assert "block.table_row.as_ref()?;" in body, (
    "the atomic rule is the table cell rule, not a rule about every replacement run"
)
assert "inkvault_core::display_map::VisualRun::Replacement { source, .. }" in body, (
    "a `<br>` is the replacement run: four source bytes drawn as one break"
)
assert "if forward {" in body, "the direction is the key direction, not the caret direction"
# The escaped pipe is the second collapsed construct of a cell, and it is spelled as a hidden
# backslash plus a one-byte pipe run rather than as a replacement.
assert "text.starts_with(" in body and "source.start..SourceOffset(text_source.start.0 + 1)" in body, (
    "an escaped pipe is two bytes drawn as one glyph, so the pair is the construct"
)

# Two gestures, one span: a delete and an arrow both step over the whole construct.
assert "pub(super) fn table_atomic_delete(" in edit
assert "pub(super) fn table_atomic_step(" in edit
assert edit.count("let Some(span) = self.table_atomic_span(forward) else {") == 2, (
    "both the delete and the arrow read the same span, or the two can disagree"
)
assert "document.editor.replace(span.start.0..span.end.0, \"\")" in edit, (
    "the delete removes the whole span in one transaction, so one press is one undo entry"
)

# And the window asks before the generic arms, which are the ones that work a grapheme at a time.
atomic = window.index("self.table_atomic_delete(key == \"delete\", cx)")
generic = window.index("\"backspace\" => document.editor.backspace().ok().flatten(),")
assert atomic < generic, (
    "the atomic delete must be asked before the grapheme-wise backspace, or the tag loses one byte"
)
assert window.index("self.table_atomic_step(key == \"right\", event.keystroke.modifiers.shift)") < generic
assert "if self.editor_is_read_only() {" in edit, (
    "a read-only document must not delete a construct it would not let the reader type"
)
PY105A'

check "Iteration 105 a tag is markup for the engine and code for the source view" bash -c 'python3 -S - <<"PY105B"
from pathlib import Path
prose = Path("crates/core/src/markdown/non_prose.rs").read_text(encoding="utf-8")
assert "fn html_tag_span(" in prose
scan = prose.index("fn scan_inline(")
scan_body = prose[scan:prose.index("\n}\n", scan)]
# The order is the rule: an autolink is answered by its own probe first, because `<https://...>` is
# not a tag this projection claims to understand, and a tag is answered before a bare URL because a
# tag can contain a slash and a URL cannot start with `<`.
assert scan_body.index("autolink_span(") < scan_body.index("html_tag_span("), (
    "an autolink must be answered before the tag rule, or a URL would be swallowed as markup"
)
assert scan_body.index("html_tag_span(") < scan_body.index("bare_url_span(")
assert "if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {" in prose, (
    "a comparison (`a < b`) has no name after the `<` and is not a tag"
)
builder = Path("crates/core/src/display_map/builder.rs").read_text(encoding="utf-8")
assert "style: if is_break {" in builder and "TextStyleId::Code" in builder, (
    "the tag is drawn in the code colour when the table is revealed as source"
)
golden = Path("crates/core/tests/display_map_golden.rs").read_text(encoding="utf-8")
assert "fn an_html_tag_is_non_prose()" in prose, (
    "the exclusion must be a test, not an assumption: the engine offered `be` for `br`"
)
assert "fn a_delete_removes_the_whole_br_tag_and_never_half_of_it()" in Path(
    "crates/app/src/ui/window/table_keys.rs"
).read_text(encoding="utf-8")
assert "assert_eq!(*style, TextStyleId::Code);" in golden
PY105B'

check "Iteration 105 the five decision records and the report are bundled" bash -c 'python3 -S - <<"PY105C"
from pathlib import Path
adrs = {
    "0225": "iteration-105-a-keystroke-costs-the-parse-not-a-scan",
    "0226": "iteration-105-a-tables-keys-belong-to-the-cell",
    "0227": "iteration-105-a-collapsed-construct-is-one-unit",
    "0228": "iteration-105-a-table-cell-is-a-stack-of-lines",
    "0229": "iteration-105-the-add-row-band-lives-below-the-border",
}
index = Path("docs/adr/README.md").read_text(encoding="utf-8")
for number, slug in adrs.items():
    path = Path("docs/adr") / ("%s-%s.md" % (number, slug))
    assert path.is_file(), "missing %s" % path
    # The index line, not merely the number: a README that mentions ADR-0227 somewhere does not make
    # the decision discoverable.
    assert "[ADR-%s]" % number in index, "ADR-%s has no index line" % number
    assert path.name in index, "the index line does not link to %s" % path.name
    body = path.read_text(encoding="utf-8")
    assert "- Status: Accepted" in body, "ADR-%s is not a decision record" % number
assert Path("docs/working/inkvault-iteration-105-worklog.md").is_file()
assert Path("docs/iteration_reports/inkvault-iteration-105-report.md").is_file()
assert "Iteration 105" in Path("CHANGELOG.md").read_text(encoding="utf-8")
PY105C'



check "Iteration 86 the six decisions and the report are bundled" bash -c 'python3 -S - <<"PY86D"
from pathlib import Path
# Six rule changes, six ADRs, one index line each, and the report that says what was measured.
adrs = {
    "0124": "a-list-marker-is-the-text-the-note-contains-and-the-bullet-is-a-compile-time-constant",
    "0125": "the-status-bar-carries-state-not-news",
    "0126": "a-readers-decoration-is-a-paint-layer-never-a-shaped-run",
    "0127": "a-table-wider-than-the-column-slides-as-one-strip",
    "0128": "the-scan-window-widens-to-the-margin-and-then-to-word-boundaries",
    "0129": "second-a-table-claims-a-horizontal-gesture-in-the-capture-phase",
}
index = Path("docs/adr/README.md").read_text(encoding="utf-8")
for number, slug in adrs.items():
    path = Path("docs/adr") / ("%s-iteration-86-%s.md" % (number, slug))
    assert path.is_file(), "missing %s" % path
    # The index line, not merely the number: a README that mentions ADR-0127 somewhere does not make
    # the decision discoverable, and this audit has been burned by a bare-number grep before.
    assert "[ADR-%s:" % number in index, "ADR-%s has no index line" % number
    assert path.name in index, "the index line does not link to %s" % path.name
assert Path("docs/iteration_reports/inkvault-iteration-86-report.md").is_file(), (
    "the iteration report is missing"
)
assert "Iteration 86" in Path("CHANGELOG.md").read_text(encoding="utf-8")
PY86D'



check "Iteration 87 the create control shares the filter row and the row is the control's" bash -c '
  gq -q "one_row_height_centres_every_field" crates/app/src/ui/filter_field.rs &&
  gq -q "the_filter_row_is_the_tab_strips_height" crates/app/src/ui/window/tests.rs &&
  python3 -S - <<"PY87A"
from pathlib import Path
import re

field = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
# Item 2: the row height is a property of the *control*, and the inset it produces is the one the
# reader measured. Pinning the arithmetic, not only the two numbers, is what stops a future pair of
# values that happen to satisfy one test and put the box one pixel off in the other panel.
assert "pub const FILTER_ROW_HEIGHT: f32 = 36.0;" in field
assert "pub const FILTER_INPUT_HEIGHT: f32 = 26.0;" in field

window = __import__("window_source").text()
# The row height stopped being a parameter: the old signature is what let three surfaces pass three
# different heights (36, 34, 34). A `row_height: f32` here is that regression coming back.
render = window[window.index("fn render_filter_field(") :]
render = render[: render.index("\n    fn ", 10)]
assert "row_height" not in render, "the row height must not be a parameter again"
assert ".h(rems(FILTER_ROW_HEIGHT / 16.0))" in render
assert ".h(rems(FILTER_INPUT_HEIGHT / 16.0))" in render

# Item 1: the create control is composed onto the row, `flex_none` beside a flexible field, and the
# toolbar keeps its own copy under its own id.
sidebar = window[window.index("fn render_sidebar_filter(") :]
sidebar = sidebar[: sidebar.index("\n    fn ", 10)]
assert "render_filter_field(FilterTarget::Sidebar, cx)" in sidebar
assert "new_note_button(\"sidebar-filter-new-note\", cx)" in sidebar
assert ".flex_none()" in sidebar
assert "new_note_button(\"sidebar-new-note\", cx)" in window, "the toolbar copy is kept"

# Every call site asks for a target and nothing else, so no surface can pass a fourth height.
calls = [
    call
    for call in re.findall(r"render_filter_field\((.*?)\)", window, re.S)
    if "target: FilterTarget" not in call
]
assert len(calls) >= 4, "every surface that paints a field is a call site: " + repr(calls)
for call in calls:
    assert re.fullmatch(r"(FilterTarget::\w+|target),\s*cx", call.strip()), (
        "a call site passes more than the target: " + call
    )
git = Path("crates/app/src/ui/window/git.rs").read_text(encoding="utf-8")
assert "render_filter_field(FilterTarget::GitChanges, cx)" in git
assert "GIT_CHANGE_ROW_HEIGHT, cx" not in git
PY87A'

check "Iteration 87 a caret on an empty line is the height of the line it sits in" bash -c '
  python3 -S - <<"PY87B"
from pathlib import Path
source = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
# Item 3. The blank row names its height once and uses that name for the row and for the caret; the
# old shape was a 20 px literal in a 29 px row, and the fix is not a bigger literal but the absence of
# one. Any `rems(20.0 / 16.0)` left in the blank-row caret is the bug returning.
start = source.index("} else if is_blank {")
blank = source[start : source.index("\n    } else {", start)]
assert "let row_height = px(" in blank, "the blank row must name its height"
assert ".h(row_height)" in blank, "the row uses the name"
assert ".h(row_height)" in blank[blank.index("if caret_byte == Some(0)") :], "and so does the caret"
assert "20.0 / 16.0" not in blank, "no 20 px literal may survive in the blank row"
assert "EDITOR_BLANK_LINE_HEIGHT * ui_zoom" in blank, "reading mode keeps its own height"
# The empty code line is the same caret in a different container: its padding and its height are read
# from names, because the 11/4 literal it used to carry had already drifted one pixel from the 10/3
# padding it was copying.
assert "let pad_top = px(" in source
assert ".pt(pad_top)" in source
assert ".top(pad_top)" in source
assert "round_top ? 11.0 : 4.0" not in source, "the drifted literal must be gone"
PY87B'

check "Iteration 87 an undo after a caret move still vetoes the correction" bash -c '
  gq -q "the_caret_leaving_the_correction_drops_the_mark_and_keeps_the_memory" crates/app/src/spelling/popup_state.rs &&
  gq -q "a_second_correction_does_not_evict_the_first_from_the_memory" crates/app/src/spelling/popup_state.rs &&
  gq -q "an_edit_inside_a_departed_record_vetoes_and_clears_only_that_record" crates/app/src/spelling/popup_state.rs &&
  gq -q "the_veto_offers_the_mark_then_the_departed_memory_and_only_its_own_document" crates/app/src/spelling/popup_state.rs &&
  gq -q "a_reset_drops_the_applied_correction_and_its_departed_memory" crates/app/src/spelling/popup_state.rs &&
  python3 -S - <<"PY87C"
from pathlib import Path
state = Path("crates/app/src/models/spelling_state.rs").read_text(encoding="utf-8")
popup = Path("crates/app/src/spelling/popup_state.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/spelling.rs").read_text(encoding="utf-8")
# Item 4. Two jobs, two slots: `applied` is the mark the reader can see, `departed` is the memory the
# veto reads after the caret has left. One field doing both is what made `cmd+z` depend on where the
# caret happened to be.
# Iteration 91 second correction (ADR-0162): the memory is a bounded stack, newest first, and the
# veto answers the record the undo actually restored -- not the newest one, which is what left an
# older correction unrecognisable when a newer one had evicted it.
assert "pub departed: VecDeque<AppliedCorrection>," in state
assert "pub const DEPARTED_CAPACITY: usize = 32;" in state
assert "pub applied: Option<AppliedCorrection>," in state
# The caret move must *push* the record onto the memory, not drop it, and it must not suppress
# anything on the way out -- leaving a correction is not a veto (ADR-0093 D1).
caret = popup[popup.index("pub fn on_caret(") :]
caret = caret[: caret.index("\n}", 10)]
# Iteration 92 moved the "push once, newest first" mechanics into `remember_departed`; the caret
# path and `begin_request` must share it rather than growing a second spelling of the same rule.
remember = popup[popup.index("fn remember_departed(") :]
remember = remember[: remember.index("\n}", 10)]
assert ".departed" in remember and ".retain(" in remember
assert "state.departed.push_front(record);" in remember
assert "state.departed.truncate(DEPARTED_CAPACITY);" in remember
assert "kept.range != record.range || kept.corrected != record.corrected" in remember, (
    "a record that leaves the mark twice is kept once, by its range and its correction"
)
assert "remember_departed(state, record);" in caret
assert ".departed" not in caret, "the caret path uses the one memory helper"
# Nothing may be suppressed on the way out. The assertion names the suppression *store* rather than
# the word, because the comment above the line says "nothing is suppressed here either" and a bare
# word search would fail on the sentence that documents the rule.
assert "state.suppressed" not in caret, "leaving a correction must not suppress the word"
# The order is stated once, in one function, and the veto calls it rather than re-deriving it.
assert "pub enum CorrectionSlot {" in popup
assert "Mark," in popup and "Departed(usize)," in popup
assert "pub fn corrections_for_veto(" in popup
assert "pub fn take_correction(" in popup
veto = window[window.index("fn veto_taken_back_correction(") :]
veto = veto[: veto.index("\n    fn ", 10)]
assert "popup_state::corrections_for_veto" in veto
assert "popup_state::take_correction" in veto
assert "original_restored" in veto and "corrected_stands" in veto, (
    "the answer is the record whose original the undo put back, not merely one whose correction left"
)
assert "self.spelling.applied" not in veto, "the veto must not read the mark on its own"
PY87C'

check "Iteration 87 every bundled theme keeps the tab ground contract" bash -c '
  gq -q "every_built_in_variant_keeps_the_tab_ground_contract" crates/app/src/theme/loader.rs &&
  gq -q "a_tab_ground_answers_only_the_active_flag_and_the_label_is_a_faded_stripe" crates/app/src/ui/window/chrome_helpers.rs &&
  gq -q "a_vertical_tab_row_borrows_the_sidebar_grounds" crates/app/src/ui/window/chrome_helpers.rs &&
  python3 -S - <<"PY87D"
from pathlib import Path
loader = Path("crates/app/src/theme/loader.rs").read_text(encoding="utf-8")
test = loader[loader.index("fn every_built_in_variant_keeps_the_tab_ground_contract(") :]
# Iteration 88 replaced the bar-based contract with the shelf contract: the active tab is the editor,
# and the inactive one is darker than it. The strip paints `BG_EDITOR` itself, so `tab_bar_background`
# is the top command bar role and no longer belongs in this test.
assert "MIN_TAB_DELTA_LSTAR" in test, "the floor is perceptual, in CIE L*"
assert "fn linear(" in test and "powf(2.4)" in test, (
    "L* is defined on linear luminance, not on the gamma-encoded channels"
)
for field in (
    "colors.tab_active_background",
    "colors.tab_inactive_background",
    "colors.editor_background",
):
    assert field in test, field + " is not part of the contract"
assert "colors.tab_bar_background" not in test, (
    "the strip ground is the editor, so the bar role is not part of the tab contract"
)
assert "luminance" in test, "clause 2 is a luminance comparison"
assert "the active tab is not the editor" in test, "clause 1s message"
assert "the inactive tab is not darker" in test, "clause 2s message"
assert "cannot be told apart from the active one" in test, "clause 3s message"
assert "not paler than the strip" not in test, "the paler-than-the-bar clause is retired"
# The tint half of the contract lived with the tinting function, and the direction mattered: an
# inactive tab was tinted more weakly than an active one. Iteration 91 retired the tint (ADR-0153),
# so there is no pair to keep in step any more -- what survives is the ground contract above and the
# stripe, which is asserted by its own test and by the absence of the constants that would bring the
# wash back.
helpers = Path("crates/app/src/ui/window/chrome_helpers.rs").read_text(encoding="utf-8")
assert "TAB_LABEL_TINT_ALPHA" not in helpers, "the tint is retired, not merely unused"
assert "fn tab_label_stripe(color: TreeLabelColor, active: bool) -> Rgba {" in helpers, (
    "the label is a stripe now, and the theme contract is about the ground alone"
)
assert "TAB_LABEL_STRIPE_ALPHA" in helpers, "the stripe is faded (ADR-0164)"
PY87D'

check "Iteration 87 the tab speaker names only the note that is speaking" bash -c '
  gq -q "the_tab_speaker_names_only_the_spoken_note_and_only_a_live_session" crates/app/src/ui/window/read_aloud.rs &&
  python3 -S - <<"PY87E"
from pathlib import Path
marker = Path("crates/app/src/ui/window/read_aloud.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
# Item 6. The marker is a free function over four plain values so it can be driven by a test without a
# window, and the three dead statuses are excluded by name -- a `Finished` plan must not keep a glyph.
# The *last* definition is the free one: the method above it delegates to it.
assert "pub(super) fn read_aloud_tab_marker(" in marker
body = marker[marker.rindex("pub(super) fn read_aloud_tab_marker(") :]
body = body[: body.index("\n}")]
assert "plan_document == Some(document_id)" in body, "the tab must be asked about its own note"
for status in ("PlaybackStatus::Idle", "PlaybackStatus::Finished", "PlaybackStatus::Error"):
    assert status in body, status + " must not keep the speaker"
assert "engaged.then_some(audible)" in body
# The method that the strip calls hands the plan document to that function and nothing else.
method = marker[marker.index("pub(super) fn read_aloud_tab_marker(") :]
method = method[: method.index("\n    }")]
assert "self.read_aloud.plan.as_ref().map(|plan| plan.document_id)" in method
assert "self.read_aloud_is_audible()" in method
# The strip asks about the tab own file, not the active document: that is the whole point of the mark.
strip = window[window.index("fn render_tabbar(") :]
strip = strip[: strip.index("\n    fn ", 10)]
assert "read_aloud_tab_marker(document_id)" in strip
assert "self.vault.active_document" not in strip[strip.index("let document_id") : strip.index("let spoken")]
PY87E'

check "Iteration 87 the markdown-cleanup plugin collapses a run of dots" bash -c '
  gq -q "dot_runs_become_one_ellipsis_or_one_full_stop" crates/markdown-cleanup/src/lib.rs &&
  gq -q "collect_dot_run_edits" crates/markdown-cleanup/src/lib.rs &&
  python3 -S - <<"PY87F"
from pathlib import Path
source = Path("crates/markdown-cleanup/src/lib.rs").read_text(encoding="utf-8")
# Item 7. The rule runs in the text event beside the horizontal-space rule, and it distinguishes three
# dots from two, and a range (`1..2`) from punctuation -- the one case where collapsing would destroy
# meaning.
assert "collect_horizontal_space_edits" in source
body = source[source.index("fn collect_dot_run_edits(") :]
body = body[: body.index("\nfn ", 10)]
assert "\\u{2026}" in body or "…" in body, "three dots must become an ellipsis"
assert "is_alphanumeric" in body, "the 1..2 range exception must be there"
event = source[source.index("Event::Text") :]
event = event[: event.index("\n            Event::", 10)]
assert "collect_dot_run_edits" in event, "the rule must be wired into the text event"
PY87F'

check "Iteration 87 an unpainted row is revealed in one step, by the painted window" bash -c '
  gq -q "an_unpainted_row_lands_by_the_painted_window_and_is_settled_inside_it" crates/app/src/ui/window/tests.rs &&
  gq -q "unpainted_row_landing" crates/app/src/ui/window/editor_scroll.rs &&
  python3 -S - <<"PY87G"
import re
from pathlib import Path
scroll = Path("crates/app/src/ui/window/editor_scroll.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
# Item 8, restated by the iteration 91 second correction (ADR-0163): one step, decided by the
# window of blocks the last frame measured whole -- not by a row count divided out of one
# estimated row height, which answered "already visible" for a caret below the fold on any note
# that soft-wraps. The loop the original guard refused stays refused; the search is anchored to a
# line start so the prose in the comments is not mistaken for it.
assert "pub(super) fn unpainted_row_landing(" in scroll
assert "pub(super) struct EditorPaintedWindow {" in scroll
assert "unpainted_row_reveal_delta" not in scroll, "the estimate is retired from the reveal"
reveal = window[window.index("fn reveal_active_caret(") :]
reveal = reveal[: reveal.index("\n    fn ", 10)]
assert "unpainted_row_landing(" in reveal
assert "editor_painted_window()" in reveal
assert re.search(r"\n\s*while\b", reveal) is None, "the stepped correction must be gone"
assert "EDITOR_SCROLL_FALLBACK_ROW_HEIGHT" not in reveal, (
    "the fallback estimate is no unit of the reveal any more"
)
PY87G'

check "Iteration 87 the vertical tab list is the tab strip in another orientation" bash -c '
  gq -q "a_mode_whose_feature_is_off_falls_back_to_the_outline" crates/core/src/session.rs &&
  python3 -S - <<"PY87H"
from pathlib import Path
session = Path("crates/core/src/session.rs").read_text(encoding="utf-8")
pane = Path("crates/app/src/ui/right_pane.rs").read_text(encoding="utf-8")
field = Path("crates/app/src/ui/filter_field.rs").read_text(encoding="utf-8")
window = __import__("window_source").text()
settings = Path("crates/app/src/ui/window/settings.rs").read_text(encoding="utf-8")

# The mode, its label, its serde name and the predicate that gates it.
assert "    Tabs,\n}" in session
assert "pub const ALL: &" + chr(39) + "static [Self] = &[Self::Outline, Self::Tabs];" in session
assert "pub const fn enabled(self, vertical_tabs: bool) -> bool {" in session
assert "Self::Tabs => vertical_tabs," in session
assert "pub vertical_tabs: bool," in session
assert "vertical_tabs: false," in session
# A stored mode whose feature is off is repaired on load, not merely hidden.
assert "if !self.right_pane_mode.enabled(self.vertical_tabs) {" in session
assert "self.right_pane_mode = RightPaneMode::Outline;" in session

# The pane description of the mode, and the fact that the content carries no rows.
assert "Tabs," in pane and "RightPaneMode::Tabs => icons::TABS_VERTICAL," in pane
assert "RightPaneMode::Tabs => \"right-pane-mode-tabs\"," in pane
assert "RightPaneMode::Tabs => tr(\"No open tabs\")," in pane
assert "    /// The open tabs, as a vertical list (iteration 87, item 9)." in pane

# The filter target: its own four ids, its own placeholder, its own slot.
assert "    VerticalTabs,\n" in field
assert "Self::VerticalTabs => \"vertical-tabs-filter\"," in field
# Iteration 95, item 4: every placeholder is a message now. Pinned arm by arm rather than as a
# count, because "the placeholder is translated" is a per-arm fact and a count would pass with one
# arm left in English. The proxy arm is the deliberate exception: it is an address example, and an
# address is not language.
for arm in ("Sidebar => tr(\"Filter by name…\"),",
            "Outline => tr(\"Filter headings…\"),",
            "VerticalTabs => tr(\"Filter tabs…\"),",
            "GitChanges => tr(\"Filter changed files…\"),",
            "GitHistory => tr(\"Filter by date or message…\"),"):
    assert "Self::" + arm in field, "this placeholder is not translated: " + arm
assert "ReadAloudProxy => \"socks5h://127.0.0.1:2080\"," in field, (
    "the proxy example is an address, not a message id"
)
assert "Self::VerticalTabs => 2," in field
assert "Self::GitChanges => 3," in field
# Iteration 91 sized the array from `COUNT` (the window keeps one slot per target) and added the
# history popup as the sixth target.
assert "pub const ALL: [Self; Self::COUNT] = [" in field

# The renderer: it paints from the one tab model and calls the strip own operations. Asserting the
# operation names is the point -- a second implementation of "close this tab" is the thing this item
# was about.
assert "fn render_vertical_tabs(" in window
vertical = window[window.index("fn render_vertical_tabs(") :]
vertical = vertical[: vertical.index("\n    fn ", 10)]
for operation in (
    "self.vault.tabs.clone()",
    "activate_tab_flow(tab_id)",
    "request_close_tab(tab_id, cx)",
    "toggle_tab_lock(tab_id, cx)",
    "begin_tab_drag_candidate(tab_id, event.position)",
    "finish_tab_drag(cx)",
    "tab_insertion(tab_id)",
    "update_tab_drag_at(event, true, cx)",
    "ContextMenuTarget::Tab(tab_id)",
    "vertical_tab_ground(active)",
    "self.tab_display_label(file_id)",
    "self.vertical_tabs_filter.matches(&label)",
):
    assert operation in vertical, operation + " is missing from the vertical list"
# And it stands on the sidebar ground, with the active row on the selected ground (iteration 88,
# item 2). The strip editor-ground contract is about the strip; a right-pane list is a sidebar.
# Iteration 91 moved both grounds into the helper, so what the renderer names is the pair rather than
# the sidebar literal -- and the pair itself is asserted where it is decided.
assert ".bg(vertical_tab_ground(active))" in vertical
assert "row.hover(|style| style.bg(BG_HOVER))" in vertical, (
    "hover is a refinement of the inactive row only"
)
# One label function, two views.
assert "fn tab_display_label(" in window
assert window.count("let label = self.tab_display_label(file_id);") == 2

# The switcher draws only the modes the predicate admits, and the pair is centred.
switcher = window[window.index("fn render_right_pane_switcher(") :]
switcher = switcher[: switcher.index("\n    fn ", 10)]
assert ".justify_center()" in switcher
assert ".filter(|mode| mode.enabled(vertical_tabs))" in switcher

# The icon and its asset are real files, registered and named.
assert Path("crates/app/assets/icons/tabs-vertical.svg").is_file()
assets = Path("crates/app/src/assets.rs").read_text(encoding="utf-8")
# Pinned without the wrapping: rustfmt owns where the match arm breaks, and the one-line form it
# produces is what the file carries.
assert "\"icons/tabs-vertical.svg\" => Some(include_bytes!(" in assets
assert "\"../assets/icons/tabs-vertical.svg\"))," in assets
icons = Path("crates/app/src/ui/icons.rs").read_text(encoding="utf-8")
assert "pub const TABS_VERTICAL: &str = \"icons/tabs-vertical.svg\";" in icons

# Both settings surfaces, and the horizontal row says which one it is. `window` is the
# concatenated module text, which already contains settings.rs, so each surface is read on its
# own: an assert satisfied by the other file would be a tautology.
window_mod = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
assert "settings-vertical-tabs" in window
assert "settings-window-vertical-tabs" in settings
assert "tr(\"Vertical tabs\")," in window_mod and "tr(\"Vertical tabs\")," in settings
assert "tr(\"Horizontal tabs\")," in window_mod and "tr(\"Horizontal tabs\")," in settings
for text in (window_mod, settings):
    assert "It is a mode of the right pane, not a second strip" in text
    assert "the same open tabs can also be listed vertically in the right pane" in text
PY87H'

check "Iteration 87 the spelling thresholds have one home" bash -c '
  python3 -S - <<"PY87I"
from pathlib import Path
policy = Path("crates/core/src/spelling/policy.rs").read_text(encoding="utf-8")
app = Path("crates/app/src/spellcheck.rs").read_text(encoding="utf-8")
macos = Path("crates/app/src/platform/macos_spellcheck.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/spelling.rs").read_text(encoding="utf-8")

# Item 10. The numbers the subsystem consults are named in policy.rs and nowhere else.
for name in (
    "pub const PLATFORM_GUESS_DEPTH: usize = 1;",
    "pub const SCAN_MAX_RANGES: usize = 2_048;",
    "pub const ORDERED_MARKER_MAX_DIGITS: usize = 3;",
    "pub const ALL_CAPS_MIN_LETTERS: usize = 2;",
    "pub const MAX_SUGGESTIONS: usize = 10;",
):
    assert name in policy, name
# The three copies in `app` are imports now. A `const MAX_SUGGESTIONS` or a `const MAX_MISSPELLINGS`
# in either file is the duplicate this item removed.
for source, where in ((app, "spellcheck.rs"), (macos, "macos_spellcheck.rs")):
    assert "const MAX_SUGGESTIONS" not in source, "a second copy in " + where
    assert "const MAX_RANGES" not in source, "a second copy in " + where
    assert "const MAX_MISSPELLINGS" not in source, "a second copy in " + where
assert "SCAN_MAX_RANGES" in app and "SCAN_MAX_RANGES" in macos
assert "SCAN_SUGGESTION_WORDS" in macos and "MAX_SUGGESTIONS" in macos
# The literals the sweep replaced are gone from the places that consulted them.
assert "letters >= 2" not in Path("crates/core/src/spelling/candidates.rs").read_text(encoding="utf-8")
assert "digits > 3" not in Path("crates/core/src/spelling/case.rs").read_text(encoding="utf-8")
# The platform has no confidence number; the only control is the depth, and the plan reads it.
assert ".take(PLATFORM_GUESS_DEPTH)" in window
assert "suggestions.get(&key)?.first()" not in window
PY87I'

check "Iteration 87 the abbreviation table is data consulted before the shape gate" bash -c '
  python3 -S - <<"PY87J"
from pathlib import Path
table = Path("crates/core/src/spelling/abbreviations.rs").read_text(encoding="utf-8")
proposal = Path("crates/core/src/spelling/proposal.rs").read_text(encoding="utf-8")
worker = Path("crates/app/src/spelling/worker.rs").read_text(encoding="utf-8")
policy = Path("crates/core/src/spelling/policy.rs").read_text(encoding="utf-8")
mod = Path("crates/core/src/spelling/mod.rs").read_text(encoding="utf-8")

# Item 11b. The table is a module with a seed constant, a validated loader and a lookup.
assert "pub struct Abbreviations" in table
assert "pub const SEED: &str" in table
assert "fn expand_lower" in table
assert "fn from_text" in table
assert "fn normalize_key" in table
# The re-export carries the subsystem-prefixed name; the module itself names it plainly.
assert "ABBREVIATION_SEED" in mod
# The engine consults it, and the claim check runs first: the seed must never overrule
# a word the reader put in their own dictionary.
claim = proposal.index("user.contains_lower(&lower)")
expand = proposal.index("abbreviations.expand_lower(&lower)")
assert claim < expand, "the user dictionary must be consulted before the table"
# The expansion is scored, not guessed.
assert "ABBREVIATION_SCORE_PERMILLE" in proposal
# The sentence shape exists as a free function and the typo path uses it.
assert "fn sentence_shaped(" in proposal
assert "to: sentence_shaped(" in proposal
# The threshold family lives in policy.rs with the rest (ADR-0134).
for name in (
    "ABBREVIATION_MIN_KEY_CHARS",
    "ABBREVIATION_MAX_KEY_CHARS",
    "ABBREVIATION_MAX_EXPANSION_CHARS",
    "ABBREVIATION_MAX_ENTRIES",
    "ABBREVIATION_SCORE_PERMILLE: u16 = 980",
):
    assert name in policy, name
# The loader seeds a missing file and keeps the last good table on a bad one; the stamp is a
# three-state enum, because an Option conflated never-looked with missing and skipped the seed.
assert "struct AbbreviationsFile" in worker
assert "enum Stamp" in worker and "Unseen" in worker and "Missing" in worker and "Present" in worker
assert "fn refresh_if_changed" in worker
assert "fn refresh_at" in worker
assert "abbreviations_path" in worker
assert "pub mod abbreviations;" in mod
PY87J'

check "Iteration 87 a rename is a pair the rescue leaves alone" bash -c '
  python3 -S - <<"PY87K"
from pathlib import Path
trash = Path("crates/app/src/git/trash.rs").read_text(encoding="utf-8")
command = Path("crates/app/src/git/command.rs").read_text(encoding="utf-8")

# Item 12. The rescue collects the untracked files with their sizes from the same snapshot.
assert "let mut untracked: Vec<(&str, u64)>" in trash or "let untracked: Vec<(&str, u64)>" in trash
# The pairing is content, not metadata: same size first, then the exact bytes of the deleted blob.
assert "*size == blob_bytes.len() as u64" in trash
assert "is_ok_and(|bytes| *bytes == **blob_bytes)" in trash
# A match means the deletion is one half of an external rename: the rescue skips it and the
# ordinary add -A commit records R100. The skip happens after the blob is read.
blob = trash.index("HEAD:{original}")
skip = trash.index("if is_rename {")
cont = trash.index("continue;", skip)
assert blob < skip < cont, "the rename skip must sit after the blob comparison"
# The documented skip bullet names the case.
assert "external rename" in trash
# No counter that decides nothing. The doc comment explains the decision and names the word, so
# the negatives are the code forms only.
assert "let paired" not in trash and "paired =" not in trash, "a count that is never read is the drift this item removed"
assert "commit_all" in command
PY87K'

check "Iteration 87 the pointer outside the glyph band answers the block edges" bash -c '
  python3 -S - <<"PY87L"
from pathlib import Path
pointer = Path("crates/app/src/ui/window/editor_pointer.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")

# Item 13. The classifier lives on the layout; the decision is pure and maps the outer
# positions to the block edges the clamped hit test could never produce.
assert "enum PointerEdge" in window
assert "Before," in window and "After," in window and "Within," in window
assert "fn block_edge_for_pointer" in window
assert "boundaries.get(row).copied().unwrap_or(line.len)" in window
assert "pub(super) fn pointer_source_offset(" in pointer
assert "PointerEdge::Before => block.source.start," in pointer
assert "PointerEdge::After => block.source.end," in pointer
# The row layout answers for the whole row; a table cell is a segment and skips the edge rule.
assert "enum PointerScope" in pointer
assert "PointerScope::Segment," in pointer
assert "PointerScope::WholeRow," in pointer
# The task-marker rule keeps its precedence over the block-start mapping.
marker = pointer.index("task_marker.as_ref()")
edge = pointer.index("block_edge_for_pointer(position)")
assert marker < edge, "a click left of a task body must still reach the checkbox"
# Iteration 88: the right edge is inclusive, and it begins at the final glyph midpoint -- hidden
# trailing markers paint no width, so the visible end of the word is the only target for the source
# end. A strict `>` on the band right edge made the closing `**` of a bold word unreachable.
assert "fn pointer_edge_in_band(" in window
assert "x >= after_from" in window, "the right edge is inclusive"
assert "let after_from = (last_left + right) / 2.0;" in window, (
    "the end target is the right half of the last glyph, not the empty margin"
)
PY87L'

check "Iteration 87 a start behind a pause is a stray" bash -c '
  python3 -S - <<"PY87M"
from pathlib import Path
aloud = Path("crates/app/src/plugins/read_aloud.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")

# Item 14. The three-way decision, and the refusal before the identity checks: any chunk of
# this generation playing behind a pause is stray, wherever in the plan it claims to be.
assert "pub enum StartedDecision" in aloud
for arm in ("Adopted,", "StrayWhilePaused,", "Ignored,"):
    assert arm in aloud, arm
paused = aloud.index("if self.status == PlaybackStatus::Paused {")
stray = aloud.index("return StartedDecision::StrayWhilePaused;")
segment = aloud.index("event.segment_index != self.index")
assert paused < stray < segment, "the refusal must not be narrowed to the current chunk"
# The stray is killed by re-asserting the pause, not adopted: the old code set audible here.
assert "StartedDecision::StrayWhilePaused =>" in window
arm = window[window.index("StartedDecision::StrayWhilePaused =>") :]
arm = arm[: arm.index("StartedDecision::Ignored")]
assert "self.read_aloud_worker.pause();" in arm
assert "self.read_aloud.audible" not in arm
# The dead catch-all arm is gone; every Started flows through the decision.
assert "SpeakEventKind::Started { .. } => {}" not in window
PY87M'

check "Iteration 87 the bundle is complete" bash -c '
  python3 -S - <<"PY87N"
from pathlib import Path

# The nine ADRs exist, are accepted, and are indexed.
adrs = [
    "0130-iteration-87-an-undo-veto-does-not-depend-on-the-underline-still-being-under-the-caret.md",
    "0131-iteration-87-second-the-active-tab-wears-the-editors-ground-in-every-bundled-family.md",
    "0132-iteration-87-third-a-run-of-dots-is-one-ellipsis-or-one-period-never-a-longer-run.md",
    "0133-iteration-87-fourth-vertical-tabs-are-a-mode-of-the-right-pane-not-a-second-strip.md",
    "0134-iteration-87-fifth-every-spelling-threshold-lives-in-policy-exactly-once.md",
    "0135-iteration-87-sixth-the-readers-abbreviation-table-is-data-and-it-is-consulted-before-the-shape-gate.md",
    "0136-iteration-87-seventh-a-deletion-whose-bytes-survive-elsewhere-untracked-is-a-rename-not-a-loss.md",
    "0137-iteration-87-eighth-a-pointer-outside-the-glyph-band-answers-the-blocks-edges.md",
    "0138-iteration-87-ninth-a-start-behind-a-pause-is-a-stray-killed-not-adopted.md",
]
for name in adrs:
    text = Path("docs/adr", name).read_text(encoding="utf-8")
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-20" in text, name
index = Path("docs/adr/README.md").read_text(encoding="utf-8")
for name in adrs:
    assert name in index, name + " is not indexed"
# The changelog carries the iteration, and the report exists with a status.
changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
assert "## Iteration 87 " in changelog
report = Path("docs/iteration_reports/inkvault-iteration-87-report.md").read_text(encoding="utf-8")
assert "- Status:" in report
assert "ADR-0130" in report and "ADR-0138" in report
PY87N'

check "Iteration 88 the tab strip and the vertical list each stand on their own ground" bash -c '
  python3 -S - <<"PY88A"
from pathlib import Path
import glob
import json

window = __import__("window_source").text()
chrome = Path("crates/app/src/ui/window/chrome_helpers.rs").read_text(encoding="utf-8")
model = Path("crates/app/src/theme/model.rs").read_text(encoding="utf-8")

# The strip paints the editor ground for both its outer block and the row of tabs, and the top
# command bar keeps `BG_TAB_BAR` for itself. The icon order is the vertical list order: speaker
# first, then the padlock.
strip = window[window.index("fn render_tabbar("):]
strip = strip[: strip.index("\n    fn ", 10)]
# Iteration 91 changed *which* ground this is (ADR-0153): the strip paints the inactive tab ground and
# the row paints through `tab_ground(active)`, whose active arm is the editor ground the theme
# contract pins (`every_built_in_variant_keeps_the_tab_ground_contract`). The invariant this guard was
# written for -- the strip and the row stand on a theme ground, never on the command bar role -- is
# unchanged, and the pair itself is asserted in `chrome_helpers.rs`.
assert strip.count(".bg(BG_TAB_INACTIVE)") >= 1, (
    "the strip outer block stands on the tab strip ground"
)
assert ".bg(tab_ground(active))" in strip, (
    "and the tab row stands on the ground its active flag names"
)
assert ".bg(BG_TAB_BAR)" not in strip, "the strip no longer paints the top command bar role"
speaker = strip.index("icons::TTS_SPEAKER")
lock = strip.index("icons::LOCK")
assert speaker < lock, "the speaker must lead the padlock in the horizontal strip"

# The right pane list is a sidebar list: the selected row and the sidebar surface, the same pair
# every other list in the pane uses, and hover only on the rows that are not selected.
vertical = window[window.index("fn render_vertical_tabs("):]
vertical = vertical[: vertical.index("\n    fn ", 10)]
# Iteration 91 moved the pair behind `vertical_tab_ground(active)`, so the renderer names the helper
# and the helper names the two grounds -- both are asserted, which is what keeps "the list ground is
# the sidebar" true without pinning a literal into the row.
assert ".bg(vertical_tab_ground(active))" in vertical, "the list ground is the sidebar pair"
assert "BG_SELECTED.rgba()" in chrome and "BG_SIDEBAR.rgba()" in chrome, (
    "the vertical row helper must take the selected and sidebar grounds"
)
assert ".when(!active, |row| row.hover(|style| style.bg(BG_HOVER)))" in vertical, (
    "the active row must not be hovered away from the selected ground"
)
assert vertical.index("icons::TTS_SPEAKER") < vertical.index("icons::LOCK"), (
    "the vertical row keeps the speaker before the padlock"
)
# The emergency palettes are the same contract as the bundled themes, at the same values.
assert "tab_inactive_background: rgba(0x111518ff)," in model
assert "tab_inactive_background: rgba(0xe9ebecff)," in model

# Every bundled variant: active is the editor, inactive is darker, and the pair is six points of
# CIE L* apart (iteration 91 second correction, ADR-0164). The earlier clause that tied a dark
# inactive ground to the sidebar surface is retired: the floor is the statement now, and on Horizon
# Dark it sits *below* the sidebar, which is exactly the separation the reader asked for.
def channel(value):
    return int(value, 16) / 255.0

def linear(channel_value):
    return channel_value / 12.92 if channel_value <= 0.04045 else (
        ((channel_value + 0.055) / 1.055) ** 2.4
    )

def lightness(hex_color):
    y = (
        0.2126 * linear(channel(hex_color[1:3]))
        + 0.7152 * linear(channel(hex_color[3:5]))
        + 0.0722 * linear(channel(hex_color[5:7]))
    )
    return 116.0 * y ** (1.0 / 3.0) - 16.0 if y > 0.008856 else 903.3 * y

for path in sorted(glob.glob("crates/app/assets/themes/inkvault-*.json")):
    family = json.loads(Path(path).read_text(encoding="utf-8"))
    for theme in family["themes"]:
        style = theme["style"]
        active = style["tab.active_background"]
        inactive = style["tab.inactive_background"]
        editor = style["editor.background"]
        name = theme["name"]
        assert active.upper() == editor.upper(), name + ": the active tab is not the editor ground"
        assert lightness(inactive) < lightness(active), name + ": the inactive tab is not darker"
        step = lightness(active) - lightness(inactive)
        assert step >= 5.85, (
            name + ": the inactive tab is only " + str(round(step, 2)) + " L* below the active one"
        )
PY88A'

check "Iteration 88 the pointer reaches the block end from the last glyph right half" bash -c '
  gq -q "fn a_click_on_the_last_glyph_s_right_half_reaches_the_block_end()" crates/app/src/ui/window &&
  python3 -S - <<"PY88B"
from pathlib import Path
window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
pointer = Path("crates/app/src/ui/window/editor_pointer.rs").read_text(encoding="utf-8")

# The classifier is pure and the last row answers from the last glyph midpoint, inclusively.
assert "fn pointer_edge_in_band(" in window
assert "x >= after_from" in window, "the exact end edge must be inclusive"
assert "let after_from = (last_left + right) / 2.0;" in window
assert "block_edge_for_pointer(position)" in pointer
assert "pointer_edge_in_band(x, left, after_from, row, rows)" in window
# A table cell is a segment, and the whole-row fallback is the only scope that asks the edge rule.
assert "PointerScope::Segment" in pointer and "PointerScope::WholeRow" in pointer
PY88B'

check "Iteration 88 the bundle is complete" bash -c '
  python3 -S - <<"PY88C"
from pathlib import Path

adrs = [
    "0139-iteration-88-the-tab-strip-stands-on-the-editor-and-the-vertical-list-on-the-sidebar.md",
    "0140-iteration-88-second-the-last-glyph-right-half-is-the-block-end.md",
]
for name in adrs:
    text = Path("docs/adr", name).read_text(encoding="utf-8")
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-20" in text, name
index = Path("docs/adr/README.md").read_text(encoding="utf-8")
for name in adrs:
    assert name in index, name + " is not indexed"
changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
assert "## Iteration 88 " in changelog
assert Path("docs/working/inkvault-iteration-88-worklog.md").is_file()
report = Path("docs/iteration_reports/inkvault-iteration-88-report.md").read_text(encoding="utf-8")
assert "- Status:" in report
assert "ADR-0139" in report and "ADR-0140" in report
PY88C'


# --- Iteration 90 -----------------------------------------------------------
#
# Seven reader reports from a Windows session. The guards pin the *rules* the reports produced: one
# Git program, one repository classification, one correction-radius rule, one reveal lifetime, one
# reveal edge, one header priority, one navigation answer.

check "Iteration 90 every Git launch is one program that hides the console" bash -c '
  python3 -S - <<"PY90A"
from pathlib import Path

source = Path("crates/app/src/git/command.rs").read_text(encoding="utf-8")
command = source.split("#[cfg(test)]")[0]
paths = Path("crates/app/src/platform/paths.rs").read_text(encoding="utf-8")

# The reader saw an empty terminal window at every launch: the startup probe was the one Git launch
# that did not go through a console-hiding constructor, and it is the first process the app spawns.
# Iteration 92 stopped launching the bare name at all: one resolver answers the executable, and both
# the version probe and every later command start that path through a constructor that hides the
# console.
assert "Command::new(\"git\")" not in command, "no launch uses the bare name"
constructor = command.split("fn git_program() -> Command {")[1].split("\n}\n")[0]
assert "hide_console_window(&mut command)" in constructor
assert "GIT_TERMINAL_PROMPT" in constructor
probe = command.split("fn probe_git_version(program: &Path) -> bool {")[1].split("\n}\n")[0]
assert "Command::new(program)" in probe
assert "hide_console_window(&mut command)" in probe
assert "GIT_TERMINAL_PROMPT" in probe
# Repository discovery is anchored twice: the process working directory and the -C argument, and the
# argument is the spelling Git for Windows can chdir into.
git_command = command.split("pub(super) fn git_command(root: &Path) -> Command {")[1].split("\n}\n")[0]
assert "git_program()" in git_command
assert "command.current_dir(root);" in git_command
assert "external_tool_path(root)" in git_command
assert "pub fn external_tool_path(path: &Path) -> Option<PathBuf>" in paths
assert "Prefix::VerbatimDisk(disk)" in paths and "Prefix::VerbatimUNC(server, share)" in paths
assert "pub fn comparable_path(path: &Path) -> PathBuf" in paths
PY90A'

check "Iteration 90 a repository at the home directory is a container, not the vault project" bash -c '
  python3 -S - <<"PY90B"
from pathlib import Path

command = Path("crates/app/src/git/command.rs").read_text(encoding="utf-8")
probe = command.split("pub fn probe_repo")[1].split("\n}\n")[0]

# Both sides of the comparison are in one spelling, so a verbatim root cannot fail to match the
# plain path Git prints.
assert "comparable_path(&root.canonicalize()" in probe
assert "comparable_path(&top_path.canonicalize()" in probe
assert "classify_repository(" in probe

rule = command.split("fn classify_repository(")[1].split("\n}\n")[0]
# The vault owns its repository.
assert "if vault == top {" in rule and "GitRepoState::Ready" in rule
# A non-ancestor is an error rather than a guess.
assert "!vault.starts_with(top)" in rule
# The reported defect: a repository whose worktree is the home folder is a container. It is
# classified before the inherited answer, so the vault may initialize its own repository.
home = rule.index("if home == Some(top) {")
inherited = rule.index("GitRepoState::InheritedRepository")
assert home < inherited, "the home container must be decided before the inherited answer"
assert "GitRepoState::NotRepository" in rule
# The three cases the detail record names.
for case in (
    "a_repository_at_the_home_directory_is_not_the_vault_repository",
    "a_project_repository_above_the_vault_is_still_inherited",
    "the_vault_own_repository_is_ready_and_a_foreign_root_is_an_error",
):
    assert case in command, case
PY90B'

check "Iteration 90 a line break ends the correction radius" bash -c '
  python3 -S - <<"PY90C"
from pathlib import Path

spelling = Path("crates/app/src/spelling/popup_state.rs").read_text(encoding="utf-8")

# One rule, asked by both the plan derivation and the dismissal.
assert "pub fn closing_tail_is_one_boundary(tail: &str) -> bool" in spelling
rule = spelling.split("pub fn closing_tail_is_one_boundary(tail: &str) -> bool {")[1].split("\n}\n")[0]
assert "tail.contains([" in rule, "a line break is checked as a whole run"
assert "tail == \"\\n\"" in rule and "tail == \"\\r\\n\"" in rule
assert "BOUNDARY_SLACK_BYTES" in rule, "the same-line budget is unchanged"
closed = spelling.split("pub fn closed_word_range(")[1].split("\n}\n")[0]
assert "closing_tail_is_one_boundary(tail)" in closed
# A word dismissed after a space is the word the space closed, so the scan back over whitespace
# has to happen before the word is read.
dismiss = spelling.split("pub fn dismiss_boundary(")[1].split("\n}\n")[0]
# Iteration 101, item 5: the word the boundary suppresses is the word the plan names, and both go
# through one run rule (ADR-0211). The separators are skipped inside that rule now, so the pin is
# the call and the key it builds rather than the two statements that used to spell it out.
assert "word_run_ending_at(source, boundary)" in dismiss, "the boundary shares the run rule"
assert "source[run].to_lowercase()" in dismiss, "the suppression key is the run, lowercased"
assert "if run.start != dismissed.word_start.0" in dismiss, "the record and the run must agree"
for case in (
    "a_blank_line_or_a_second_separator_ends_the_correction_radius",
    "the_boundary_rule_keeps_same_line_punctuation_and_ends_at_a_line_break",
    "a_dismissed_word_behind_a_separator_is_suppressed_on_the_next_boundary",
):
    assert case in spelling, case
PY90C'

check "Iteration 90 an undo forgets the correction plan that names the text it restored" bash -c '
  python3 -S - <<"PY90D"
from pathlib import Path

spelling = Path("crates/app/src/spelling/popup_state.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/spelling.rs").read_text(encoding="utf-8")

assert "pub fn forget_plan_overlapping(state: &mut SpellingState" in spelling
body = spelling.split("pub fn forget_plan_overlapping(")[1].split("\n}\n")[0]
assert "state.shown = None;" in body, "the plan is dropped, never re-derived"
assert "overlaps(range, &shown.proposal.window)" in body
# The veto path is the one that knows the applied range of an undo, and it is the only caller.
veto = window.split("fn veto_taken_back_correction(")[1].split("\n    fn ")[0]
assert "forget_plan_overlapping(&mut self.spelling, &applied.range)" in veto
assert "an_undo_forgets_a_plan_that_names_the_text_it_restored" in spelling
PY90D'

check "Iteration 90 the deferred caret reveal is a target with a deadline" bash -c '
  python3 -S - <<"PY90E"
from pathlib import Path

view = Path("crates/app/src/models/editor_view_state.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
scroll = Path("crates/app/src/ui/window/editor_scroll.rs").read_text(encoding="utf-8")

# A deadline, not a count of frames: the countdown was cancelled when it expired, and the viewport
# was then corrected only by the next keystroke.
assert "pub pending_caret_reveal_until: Option<Instant>" in view
assert "pending_caret_reveal_precise" not in view, "the frame countdown is gone"
assert "const CARET_REVEAL_BUDGET: Duration" in window
assert "pending_caret_reveal_until = Some(Instant::now() + CARET_REVEAL_BUDGET)" in window
# The answer is three-way, and an unanswered frame is not a finished reveal.
assert "enum CaretReveal" in scroll
assert "Unresolved" in scroll and "Moved" in scroll and "Settled" in scroll
assert "pub(super) fn caret_reveal_keeps_running(answer: CaretReveal, waited: Duration) -> bool" in scroll
rule = scroll.split("pub(super) fn caret_reveal_keeps_running(")[1].split("\n}\n")[0]
assert "CaretReveal::Settled => false" in rule
assert "waited < CARET_REVEAL_BUDGET" in rule
# The reveal function answers for itself instead of reporting which pass happened to run.
assert "fn reveal_active_caret(&mut self, require_current_projection: bool) -> CaretReveal" in window
assert "let mut answer = CaretReveal::Unresolved;" in window
assert "answer = CaretReveal::from_delta(delta);" in window
# The deferred request ends on the rule and re-asks for a frame while it keeps running.
prepare = window.split("if let Some(until) = self.editor.pending_caret_reveal_until {")[1].split("\n        }")[0]
assert "caret_reveal_keeps_running(answer, elapsed)" in prepare
assert "cx.notify();" in prepare
assert "self.cancel_pending_caret_reveal();" in prepare
tests = Path("crates/app/src/ui/window/tests.rs").read_text(encoding="utf-8")
assert "the_deferred_caret_reveal_runs_until_the_caret_is_settled_or_the_deadline_passes" in tests
PY90E'

check "Iteration 90 a caret that touches a hidden run at either edge reveals it" bash -c '
  python3 -S - <<"PY90F"
from pathlib import Path

builder = Path("crates/core/src/display_map/builder.rs").read_text(encoding="utf-8")

reveals = builder.split("fn reveals(self, start: usize, end: usize) -> bool {")[1].split("\n    }")[0]
assert "cursor.0 >= start && cursor.0 <= end" in reveals, (
    "a caret at the end of a hidden run is touching it"
)
# The projection key must agree with the builder, or a reveal is computed and never rebuilt.
spans = builder.split("pub fn inline_reveal_spans_at(")[1].split("\n}\n")[0]
assert "cursor_byte >= start_abs && cursor_byte <= end_abs" in spans
assert "a_caret_at_the_end_of_a_hidden_run_reveals_it" in Path(
    "crates/core/tests/display_map_golden.rs"
).read_text(encoding="utf-8")
PY90F'

check "Iteration 90 the header name never shrinks and its text moves the window" bash -c '
  python3 -S - <<"PY90G"
from pathlib import Path

source = __import__("window_source").text()
caption = Path("crates/app/src/ui/window/caption.rs").read_text(encoding="utf-8")

def body(name):
    start = source.index("fn " + name + "(")
    rest = source[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn "):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    chunk = source[start:start + 1 + end]
    return chunk[: chunk.rindex("}") + 1]

breadcrumbs = body("render_document_breadcrumbs")
# The name is identity: it never gives way, and the trail is the only child that can.
assert ".when(is_file, |name| name.flex_none())" in breadcrumbs
assert "trail.flex_initial()" in breadcrumbs
# The visible fragment of the header is a drag region, built by the one text-bearing builder.
assert "drag_text(" in breadcrumbs
assert "pub(super) fn drag_text(" in caption
assert ".window_control_area(WindowControlArea::Drag)" in caption
assert ".child(text.into())" in caption
assert "no_drag_region_wraps_a_child" in Path("crates/app/src/ui/window/tests.rs").read_text(
    encoding="utf-8"
)
PY90G'

check "Iteration 90 creation and its follow-up are two acts" bash -c '
  python3 -S - <<"PY90H"
from pathlib import Path

source = __import__("window_source").text()

# Navigation says what it did, so a caller with a follow-up cannot treat a refusal as an arrival.
assert "enum NavigationOutcome" in source
outcome = source.split("enum NavigationOutcome {")[1].split("\n}")[0]
for variant in ("Opened", "AlreadyShown", "RefusedLocked", "Unsupported"):
    assert variant in outcome, variant
assert "fn created_note_is_on_screen(" in source
# The create gesture opens a new tab when the current one is locked, and runs its follow-up only for
# the tab the note actually landed in.
start = source.index("\n            AppEvent::ItemCreated {")
created = source[start : start + 6000]
assert "if outcome == NavigationOutcome::RefusedLocked {" in created
assert "NavigationDisposition::NewTab" in created
assert "created_note_is_on_screen(outcome, self.vault.active_file(), file_id)" in created
assert "if arrived && !is_unsourced_mirror {" in created
assert "a_created_notes_follow_up_waits_for_it_to_be_on_screen" in Path(
    "crates/app/src/ui/window/tests.rs"
).read_text(encoding="utf-8")
PY90H'

check "Iteration 90 the decision records, worklog and report are bundled" bash -c '
  python3 -S - <<"PY90I"
from pathlib import Path

adrs = [
    "0145-iteration-90-every-git-launch-is-one-program-that-hides-the-console.md",
    "0146-iteration-90-a-repository-at-the-home-directory-is-a-container-not-the-vault.md",
    "0147-iteration-90-a-line-break-ends-the-correction-radius.md",
    "0148-iteration-90-an-undo-forgets-the-plan-it-restored.md",
    "0149-iteration-90-a-deferred-reveal-is-a-target-with-a-deadline.md",
    "0150-iteration-90-a-caret-that-touches-a-hidden-runs-end-reveals-it.md",
    "0151-iteration-90-the-header-name-never-shrinks-and-header-text-moves-the-window.md",
    "0152-iteration-90-creation-and-its-follow-up-are-two-acts.md",
]
index = Path("docs/adr/README.md").read_text(encoding="utf-8")
for name in adrs:
    text = Path("docs/adr", name).read_text(encoding="utf-8")
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-21" in text, name
    assert name in index, name + " is not indexed"
# Iteration 89 shipped four records but never added them to the index; the gap is closed here.
for old in ("0141-", "0142-", "0143-", "0144-"):
    matches = [line for line in index.splitlines() if old in line]
    assert matches, old + " is not indexed"
changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
assert "## Iteration 90 " in changelog
assert Path("docs/working/inkvault-iteration-90-worklog.md").is_file()
report = Path("docs/iteration_reports/inkvault-iteration-90-report.md").read_text(encoding="utf-8")
assert "- Status:" in report
for number in range(145, 153):
    assert "ADR-0%d" % number in report, number
PY90I'

# --- Iteration 91 -----------------------------------------------------------
#
# Eight guards, one per delivered item (item 7's root cause is in the pinned `gpui` and item 8 is
# research, so neither has a code guard; both are reported instead). Each one asserts the rule the
# ADR of the same iteration states, at the place the ADR names it.

check "Iteration 91 the history filter narrows the list by what the row paints" bash -c 'python3 -S - <<"PY91A"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


field = read("crates/app/src/ui/filter_field.rs")
assert "    GitHistory,\n" in field, "the popup field is a filter target like the others"
assert "pub const COUNT: usize = 6;" in field
assert "pub const ALL: [Self; Self::COUNT] = [" in field, (
    "ALL is sized from COUNT, or the window per-target arrays and the enum disagree"
)
block = field.split("pub const ALL: [Self; Self::COUNT] = [")[1].split("];")[0]
for target in ("Sidebar", "Outline", "VerticalTabs", "GitChanges", "GitHistory",
               "ReadAloudProxy"):
    assert target in block, target
for literal in ("\"git-history-filter\"", "\"git-history-filter-input\"",
                "\"git-history-filter-text\"", "\"git-history-filter-clear\"",
                "\"Filter by date or message…\"", "\"Clear the history filter\""):
    assert literal in field, literal

git = read("crates/app/src/ui/window/git.rs")
rows = fn_body(git, "git_history_rows")
assert "let needle = filter.trim().to_lowercase();" in rows
assert "git_history_date_label(&entry.committed_at)" in rows, (
    "the filter compares the date the row paints, not the raw timestamp"
)
assert "entry.subject.to_lowercase().contains(&needle)" in rows
assert "entry.oid" not in rows and "entry.author" not in rows, (
    "the filter compares what the row paints: a sha or an author would narrow the list for a"
    " reason the reader cannot see"
)
assert ".map(|(index, _)| index)" in rows, (
    "the projection is indices into the unfiltered list, so a row can still be previewed"
)

popup = fn_body(git, "render_git_history_popup")
assert "self.render_filter_field(FilterTarget::GitHistory, cx)" in popup, (
    "the popup reuses the shared control rather than growing its own editor"
)
assert "let visible_indices = self.git_history_visible_rows();" in popup
assert "|entry_ix| entries.get(*entry_ix)" in popup, (
    "a row resolves through the projection, so index 0 is the newest visible commit"
)
assert "\"No revisions match the filter.\"" in popup, (
    "a query that matches nothing must not read as a note with no history"
)
assert ".child(entry.subject.clone())" in popup, (
    "the row paints the subject the filter compares, or the match is invisible"
)
assert "git_history_date_label(&entry.committed_at)" in popup
assert "show_history_scrollbar = history_scope_matches && row_count > max_visible_rows" in popup, (
    "the scrollbar follows the visible count, not the unfiltered one"
)

source = __import__("window_source").text()
w = flat(source)
assert (
    "fn git_history_filter_holds_keyboard(&self) -> bool { self.git.history_open"
    " && self.git_history_filter.focused }" in w
), "a field whose surface is gone cannot own the keyboard"
assert (
    "if target == FilterTarget::GitHistory { return"
    " self.git_history_filter_holds_keyboard(); }" in w
), "the popup focus is resolved against whether the popup is still on screen"
assert source.count("!self.git_history_filter_holds_keyboard()") == 3, (
    "every keyboard gate the changed-files filter closes must close for the popup field too"
)
keys = fn_body(source, "handle_filter_key")
assert "\"up\" | \"down\" if target == FilterTarget::GitHistory => {" in keys, (
    "the arrows must reach the list while the field has the keyboard"
)
assert "self.step_git_history_preview(event.keystroke.key == \"down\", cx);" in keys
assert "the_history_filter_matches_the_painted_date_and_the_subject" in git
assert "the_history_projection_is_ordered_indices_into_the_unfiltered_list" in git
PY91A'

check "Iteration 91 a vertical tab keeps the sidebar grounds and wears its colour on the inner edge" bash -c 'python3 -S - <<"PY91B"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


window = __import__("window_source").text()
w = flat(window)
assert "pub(super) fn vertical_tab_ground(active: bool) -> Rgba {" in w
assert "BG_SELECTED.rgba()" in w and "BG_SIDEBAR.rgba()" in w, (
    "a vertical tab keeps the sidebar grounds it borrowed in iteration 88"
)
start = window.index("fn render_vertical_tabs(")
end = window.index("fn right_pane_outline(")
vertical = flat(window[start:end])
assert ".bg(vertical_tab_ground(active))" in vertical
assert ".w(px(TAB_LABEL_STRIPE_WIDTH))" in vertical, "the stripe is a width on a vertical edge"
assert ".right(px(0.0))" in vertical, "on the inner right edge, right of the close cross"
assert ".bg(vertical_tab_label_stripe(color, active))" in vertical
assert "border_r_" not in vertical, "a border would narrow the row; the stripe is painted inside"
helpers = read("crates/app/src/ui/window/chrome_helpers.rs")
assert "fn tab_ground(active: bool) -> Rgba {" in helpers
assert "if active {" in helpers
assert "TAB_LABEL_TINT_ALPHA" not in helpers
PY91B'

check "Iteration 91 the settings row states the date of the last commit Git reports" bash -c 'python3 -S - <<"PY91C"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


command = read("crates/app/src/git/command.rs")
head = fn_body(command, "head_commit")
assert "\"log\", \"-1\", \"--format=%cI\"" in head, (
    "the date comes from Git in the same form the history list asks for, or the two disagree"
)
assert "\"does not have any commits yet\"" in head
assert "Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))" in head
assert "pub use command::head_commit;" in read("crates/app/src/git/mod.rs")

settings = read("crates/app/src/ui/window/settings.rs")
clause = fn_body(settings, "last_commit_clause")
assert "if self.settings.git_auto_commit_interval_minutes == 0 {" in clause, (
    "the reader asked for the fact where the timer is enabled, and nowhere else"
)
assert "Some(tr_args(" in clause and "Last commit: {date}." in clause, (
    "the date is a slot in a translated sentence (iteration 96), not a prefix glued onto it: a "
    "language that puts the date first would otherwise read English forever"
)
assert "&[(\"date\", &git_history_date_label(at))]" in clause, (
    "the same date label the history popup paints"
)
assert "Some(tr(\"No commits yet.\").to_owned())" in clause, (
    "never and unknown are different facts"
)
assert "self.last_commit.as_ref()?" in clause, (
    "an unanswered read leaves the row as it was rather than inventing a date"
)
assert "let auto_commit_note = match self.last_commit_clause() {" in settings
assert "Self::setting_row( &self.settings, tr(\"Automatic Git commits\"), auto_commit_note, )" in flat(
    settings
)
request = fn_body(settings, "request_last_commit")
assert "crate::git::head_commit(&root)" in request
assert "settings.last_commit = answer.ok().map(" in request
assert "self.request_last_commit(cx);" in settings, (
    "and it is asked for where the section paints"
)
PY91C'

check "Iteration 91 a large reveal lands on a row index and travels the app own tween" bash -c 'python3 -S - <<"PY91D"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


scroll = read("crates/app/src/ui/window/editor_scroll.rs")
landing = fn_body(scroll, "reveal_landing_offset")
assert "-> Option<ListOffset>" in landing
assert "if delta.abs() <= 0.5 {" in landing, (
    "a sub-row delta is not a landing; the shaped pass keeps it"
)
assert "target_ix.saturating_sub(fully_visible_blocks.saturating_sub(1 + margin_rows))" in landing, (
    "downward: the row arrives at the bottom, keeping the measured window above it"
)
assert "target_ix.saturating_sub(margin_rows)" in landing
assert "offset_in_item: px(0.0)," in landing, (
    "a landing is a row index, so it does not depend on a measured distance"
)
assert "viewport_height" not in landing and "row_height" not in landing, (
    "no row-height estimate may reach the landing"
)
windowed = fn_body(scroll, "unpainted_row_landing")
assert "if target_ix >= window.first_ix && target_ix <= window.last_ix {" in windowed, (
    "a caret inside the painted window is settled, not scrolled"
)
assert ".fully_visible" in windowed
assert "target_ix - keep" in windowed
assert "target_ix - margin" in windowed
window = __import__("window_source").text()
painted = fn_body(window, "editor_painted_window")
assert "viewport_bottom + 0.5" in painted, (
    "overdraw past the fold does not count as visible"
)
reveal = fn_body(window, "reveal_active_caret")
coarse = reveal.split("if let Some(delta) = coarse_reveal_scroll_delta(")[1].split(
    "// `None` here")[0]
assert "scroll_by" not in coarse, (
    "the coarse path must not resolve a distance through a height summary"
)
assert "reveal_landing_offset(" in coarse
assert "window.fully_visible" in coarse
assert "self.request_animated_editor_reveal(target);" in coarse
unpainted = reveal.split("match unpainted_row_landing(")[1].split("CaretReveal::Settled,")[0]
assert "scroll_by" not in unpainted, "nor may the unpainted path"
assert "self.request_animated_editor_reveal(target);" in unpainted
assert "CaretReveal::Moved" in unpainted
assert reveal.count("self.editor_list.scroll_by(") == 1, (
    "exactly one path keeps a raw scroll_by: the shaped, measured one, and its comment says so"
)
assert reveal.count("self.request_animated_editor_reveal(target);") == 2
queue = fn_body(window, "request_animated_editor_reveal")
assert "if already_queued {" in queue, (
    "the per-frame re-ask must not restart the tween every frame"
)
assert "self.request_animated_editor_scroll_to_offset(target, None);" in queue
tests = read("crates/app/src/ui/window/tests.rs")
assert "a_reveal_lands_on_the_row_index_rather_than_on_a_measured_distance" in tests
assert "an_unpainted_row_lands_by_the_painted_window_and_is_settled_inside_it" in tests
PY91D'

check "Iteration 91 a reverted correction suppresses its own word" bash -c 'python3 -S - <<"PY91E"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


state = read("crates/app/src/models/spelling_state.rs")
revert = fn_body(state, "revert")
assert "for word in &applied.suppressed_words {" in revert, (
    "the record naming the vetoed words is consumed here, so the suppression must happen here"
)
assert "self.suppressed.insert((applied.document_id, word.clone()));" in revert
assert revert.count("self.applied = Some(applied);") == 3, (
    "policy, document and no-op all give the record back: a refusal keeps it"
)
assert "a_reverted_correction_suppresses_its_word_and_a_refusal_keeps_the_record" in state
assert "a_locked_editor_refuses_the_revert_and_keeps_the_record" in state
PY91E'

check "Iteration 91 the sentence rule runs inside the correction" bash -c 'python3 -S - <<"PY91F"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


state = read("crates/app/src/models/spelling_state.rs")
opens = fn_body(state, "word_opens_sentence")
assert "line_prefix_opens_block(" in opens, "one predicate decides what opens a sentence"
assert "is_ascii_digit()" in opens, "an ordinal list marker is not a sentence end"
owed = fn_body(state, "suggestion_with_owed_case")
assert "if opens_sentence || word.chars().next().is_some_and(char::is_uppercase) {" in owed, (
    "the sentence rule and the case the reader already typed are one condition"
)
assert "with_initial_capital(suggestion)" in owed, (
    "the case is applied by the one function that knows how to skip decoration"
)
cap = fn_body(state, "capitalization_plan")
assert "if !word_opens_sentence(source, word_start) {" in cap, (
    "the two rules must not keep two copies of what opens a sentence"
)
spelling = read("crates/app/src/ui/window/spelling.rs")
plan = fn_body(spelling, "system_plan_from")
assert "suggestion_with_owed_case(" in plan, (
    "the capital is part of the correction, because the || chain never reaches the"
    " capitalisation pass after a landed correction"
)
assert "word_opens_sentence(&source, range.start.0)" in plan
assert "a_landed_correction_carries_the_capital_the_sentence_rule_owes_it" in state
assert "a_word_opens_a_sentence_after_a_period_a_line_or_a_marker" in state
PY91F'

check "Iteration 91 emphasis needs flanking and a backslash escapes" bash -c 'python3 -S - <<"PY91G"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


builder = read("crates/core/src/display_map/builder.rs")
escaped = fn_body(builder, "is_escaped")
assert "backslashes % 2 == 1" in escaped, (
    "only an odd run escapes: two are one literal backslash"
)
assert "next.is_ascii_punctuation().then_some(next)" in builder, (
    "only punctuation is escapable; a backslash before a letter stays text"
)
hugs = fn_body(builder, "delimiter_hugs_its_text")
assert "neighbour.is_some_and(|character| !character.is_whitespace())" in hugs, (
    "a star with a space beside it is arithmetic, not emphasis"
)
closing = fn_body(builder, "find_closing_delimiter")
assert "is_escaped(text, *candidate)" in closing, "an escaped star closes nothing"
assert "delimiter_hugs_its_text(text, *candidate, true)" in closing
project = fn_body(builder, "project_escape")
assert "push_marker_or_hidden(out, text, cursor, cursor + 1, base, reveal_backslash);" in project, (
    "the backslash is hidden, not deleted, so the caret can bring it back"
)
next_special = fn_body(builder, "next_special")
# The needle is built rather than typed: this whole guard is one single-quoted shell string, and the
# character Rust spells a backslash with is the one that would close it early (the iteration-77
# failure mode). The slice is the function *body*, so the array entry has to be there -- a needle
# searched in the whole file would be satisfied by any other function that mentioned one.
backslash_entry = chr(34) + chr(92) + chr(92) + chr(34)
assert backslash_entry in next_special, (
    "next_special must stop at a backslash or a run swallows it"
)
assert "if marker != \"`\" && !delimiter_hugs_its_text(text, content_start, false) {" in builder, (
    "the backtick keeps the old rule: a spaced code span is still a code span"
)
golden = read("crates/core/tests/display_map_golden.rs")
for test in (
    "a_delimiter_separated_by_spaces_is_not_emphasis",
    "a_backslash_escapes_its_character_and_returns_on_reveal",
    "an_escaped_star_cannot_close_emphasis",
):
    assert test in golden, test
PY91G'

check "Iteration 91 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY91H"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def fn_body(text, name):
    # The function `name` from `fn name(` to the next item marker. A `\n    }` marker would stop at
    # the first nested block, which is how a guard ends up asserting about a prefix of the function
    # it names.
    start = text.index("fn " + name + "(")
    rest = text[start + 1:]
    end = len(rest)
    for marker in ("\n    fn ", "\n    pub fn ", "\n    pub(super) fn ", "\n    pub(crate) fn ",
                   "\nfn ", "\n}"):
        found = rest.find(marker)
        if found != -1:
            end = min(end, found)
    return text[start:start + 1 + end]


adrs = [
    "0153-iteration-91-a-tabs-colour-is-a-stripe-and-its-ground-answers-only-the-active-flag.md",
    "0154-iteration-91-the-git-history-popups-filter-compares-what-its-rows-paint.md",
    "0155-iteration-91-the-last-commit-is-gits-answer-and-settings-asks-for-it.md",
    "0156-iteration-91-a-caret-reveal-lands-on-an-index.md",
    "0157-iteration-91-the-veto-is-recorded-where-the-record-is-consumed.md",
    "0158-iteration-91-the-sentence-rule-runs-inside-the-correction.md",
    "0159-iteration-91-a-large-hunk-is-aligned-by-a-diff.md",
    "0160-iteration-91-emphasis-needs-flanking-and-a-backslash-escapes.md",
    "0161-iteration-91-the-line-breaker-is-vendored-and-a-closing-mark-is-glued-to-its-word.md",
    "0162-iteration-91-the-veto-reads-a-stack-and-answers-the-record-the-undo-restored.md",
    "0163-iteration-91-a-reveal-is-measured-by-the-painted-window.md",
    "0164-iteration-91-a-tab-stripe-is-faded-and-its-grounds-are-six-lstar-apart.md",
    "0165-iteration-91-the-line-breaker-stays-upstream-and-the-closing-mark-is-left-to-upstream.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-21" in text, name
    assert name in index, name + " is not indexed"
changelog = read("CHANGELOG.md")
assert "## Iteration 91 " in changelog
assert Path("docs/working/inkvault-iteration-91-worklog.md").is_file()
report = read("docs/iteration_reports/inkvault-iteration-91-report.md")
assert "- Status:" in report
for number in range(153, 166):
    assert "ADR-0%d" % number in report, number
PY91H'

check "Iteration 91 the line breaker stays upstream and the vendored patch is gone" bash -c 'python3 -S - <<"PY91I"
from pathlib import Path
import re


def flat(chunk):
    return re.sub(r"\s+", " ", chunk)


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


manifest = read("Cargo.toml")
assert "[patch.crates-io]" not in manifest, (
    "a patch section is how a vendored dependency comes back unnoticed (ADR-0165)"
)
assert "vendor/gpui" not in manifest and "[patch.crates-io] gpui" not in manifest
# ADR-0165 removed the *vendored gpui patch*, and that is what this pins. It is not a rule against a
# vendor directory: iteration 100 vendors the MPL-2.0 `oxcrypt-core` provider under `vendor/`, as
# handbook §1.2 and §18.2 require, and that directory must not be what re-introduces a patched gpui.
assert not Path("vendor/gpui").is_dir(), (
    "the vendored line breaker was removed by ADR-0165, not renamed"
)
reversal = read(
    "docs/adr/0165-iteration-91-the-line-breaker-stays-upstream-and-the-closing-mark-is-left-to-upstream.md"
)
fw = flat(reversal)
assert "- Status: Accepted" in reversal
assert "Supersedes: ADR-0161" in reversal, (
    "the reversal names what it replaces, with a quote of the replaced clause"
)
assert "The crate is vendored, and exactly one condition changes" in fw, (
    "the superseded decision is quoted verbatim, so the history cannot be quietly lost"
)
assert "[patch.crates-io] gpui = { path =" in fw
original = read(
    "docs/adr/0161-iteration-91-the-line-breaker-is-vendored-and-a-closing-mark-is-glued-to-its-word.md"
)
assert "- Status: Accepted" in original, (
    "ADR-0161 stays accepted as history; only ADR-0165 answers the question the reader asks now"
)
PY91I'

# Iteration 93: the same bundle for this iteration, plus the two contracts the guards above were
# re-pinned to (the find readout in the status bar, the readable column as a layout constraint).
# A decision record that is not indexed, a report that does not name its ADRs, or a CHANGELOG that
# does not carry the iteration are the three ways the documentation drifts away from the code.
check "Iteration 93 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY93H"
from pathlib import Path

def read(rel):
    return Path(rel).read_text(encoding="utf-8")

adrs = [
    "0170-iteration-93-a-lock-states-a-property-so-it-is-not-the-accent.md",
    "0171-iteration-93-a-notes-history-is-its-own-path-lineage.md",
    "0172-iteration-93-the-readable-column-is-a-layout-constraint.md",
    "0173-iteration-93-the-find-readout-lives-in-the-status-bar.md",
    "0174-iteration-93-a-vault-that-gains-a-repository-starts-with-an-hourly-auto-commit.md",
    "0175-iteration-93-the-landing-window-reserves-a-corner-only-where-the-app-draws-over-the-system.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-22" in text, name
    assert name in index, name + " is not indexed"
changelog = read("CHANGELOG.md")
assert "## Iteration 93 " in changelog
assert Path("docs/working/inkvault-iteration-93-worklog.md").is_file()
report = read("docs/iteration_reports/inkvault-iteration-93-report.md")
assert "- Status:" in report or "**Status:" in report
for number in range(170, 176):
    assert "ADR-0%d" % number in report, number
PY93H'

# --- Iteration 94: the interface is translatable ------------------------------------------------
#
# `tr("Editor width")`, not `tr("settings.editor_width")`: the message id *is* the English sentence.
# The reasons are in `crates/app/src/i18n/mod.rs`; what matters here is that this design has
# invariants the compiler cannot check, and that every one of them is invisible in English -- the
# language every test and every screenshot of this build runs in. A dead translation, a duplicate
# key, a placeholder that moves without its number and a `tr(computed)` call all render correctly in
# the source language and wrongly in the only language they exist for. `scripts/i18n_catalog.py` is
# the audit over them; running it from here is what makes it part of the gate instead of a script
# somebody remembers to run.
check "Iteration 94 every locale catalog parses, no key is dead and no message id is computed" bash -c '
  test -d crates/app/assets/locales &&
  test -f crates/app/assets/locales/ru.json &&
  test -f scripts/i18n_catalog.py &&
  python3 -S scripts/i18n_catalog.py --check
'

# Coverage is the drift detector, and it is a separate guard because it fails in ordinary development
# rather than on a broken file: a label added without a translation is safe at runtime (the fallback
# shows English) and invisible in every test, which is how a label stays untranslated for a year.
# This guard is what names it the day it lands -- and a language still being translated does not
# belong in `assets/locales/` yet, because that directory is what the binary embeds.
check "Iteration 94 every catalog translates every message id the source draws" bash -c '
  python3 -S scripts/i18n_catalog.py --coverage
'

# The extractor must record the string *Rust produces*, not the text the source file holds.
#
# Iteration 95 found this the hard way. `TR_LITERAL`'s pattern used `.`, which does not match a
# newline, so a message id wrapped across two lines with a `\` continuation matched nowhere: it was
# not recorded wrongly, it was not recorded at all. Six such ids were in the source while
# `--coverage` reported 100 %, and a quoted id was recorded with its backslash still in it -- a
# catalog key no call site can match, so the label reads English forever and every check passes.
# A guard whose pattern is narrower than the language it scans is exactly as vacuous as an
# assertion weaker than its own message, so the probe is a known answer over a synthetic snippet:
# it fails if `rust_id` is ever reduced to the identity function, and it fails if the pattern stops
# crossing a newline again.
check "Iteration 95 the catalog extractor records the string Rust produces" bash -c 'python3 -S - <<"PY95I18N"
import i18n_catalog as catalog

# A line continuation collapses to nothing: Rust drops the newline and the next line indentation,
# and keeps whatever preceded the backslash — which is the single space that separates the words.
wrapped = "alpha \\\n   beta"
assert catalog.rust_id(wrapped) == "alpha beta", catalog.rust_id(wrapped)

# An escaped quote becomes a quote.
assert catalog.rust_id("say \\\"hi\\\"") == "say \"hi\"", catalog.rust_id("say \\\"hi\\\"")

# A body with no escapes is unchanged: the 594 ids that predate this fix must not move.
assert catalog.rust_id("Plain text") == "Plain text"
assert catalog.rust_id("Slots {count} stay") == "Slots {count} stay"

# And the pattern itself must cross a newline. This is the half a `rust_id` fix alone would miss.
found = catalog.TR_LITERAL.findall("tr(\"one \\\n   two\")")
assert found == ["one \\\n   two"], found
PY95I18N'

# The bundle: five decision records, the worklog, the report and the changelog entry. Iteration 94's
# guard of this shape covered its own five; this one covers this iteration's. A decision record that
# is not indexed, a report that does not name its ADRs, or a changelog that does not carry the
# iteration are the three ways documentation drifts away from the code, and none of them fails a
# build on its own.
check "Iteration 95 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY95B"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0181-iteration-95-the-vault-lock-is-taken-before-the-vault-is-touched.md",
    "0182-iteration-95-a-refused-window-asks-the-holder-over-a-loopback-socket.md",
    "0183-iteration-95-the-palette-commits-to-a-new-tab-when-locked-and-a-slash-makes-a-phrase.md",
    "0184-iteration-95-the-message-id-is-the-string-rust-produces.md",
    "0185-iteration-95-horizon-bright-surfaces-are-neutral-and-the-accent-carries-the-colour.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-24" in text, name
    assert name in index, name + " is not indexed"
    # A decision record that never states a decision is a note, not a record.
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 95 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-95-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-95-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(181, 186):
    assert "ADR-0%d" % number in report, number
PY95B'

# The layer itself. Three of these assertions are the design and one is the failure mode that
# motivated it: a label nobody translated comes back as its id, and its id is a finished English
# sentence, so there is no path from a missing translation to a blank label or a `key.like.this`.
check "Iteration 94 the layer reads one atomic and hands out static text" bash -c 'python3 -S - <<"PY94B"
from pathlib import Path

layer = Path("crates/app/src/i18n/mod.rs").read_text(encoding="utf-8")
# `chr(39)` and not an apostrophe: a literal one anywhere in this body closes the `bash -c` string
# and turns the rest of the guard into shell commands. That is the iteration-74 failure, and
# `scripts/audit-quote-check.py` refuses it.
q = chr(39)


def body(signature):
    start = layer.index(signature)
    end = layer.index("\n}\n", start)
    return layer[start:end]


# The read path is one relaxed atomic load and nothing else. `tr` runs once per label per frame --
# several hundred calls in a single paint -- so a lock here would be taken once per label per frame.
# A frame that reads the previous value paints one frame in the previous language, which is not a
# state worth a mutex.
assert "static ACTIVE: AtomicUsize = AtomicUsize::new(0);" in layer, "the active language is one index"
assert "ACTIVE.load(Ordering::Relaxed)" in body("pub fn language()"), "the read path takes no lock"
assert "ACTIVE.store(index_of(resolved), Ordering::Relaxed)" in body("pub fn set_language("), "the write path is a store"
assert "use std::sync::Mutex" not in layer and "RwLock" not in layer, "no lock is taken on the read path"

# The return type is a reference to static text, which is what lets a call site hand the result to
# `.child()`, to a `&` + `static str` field or to `.into()` without an allocation -- and it is the
# reason the table is leaked: one bounded allocation the size of the catalog, in exchange for a
# lock-free read.
assert "pub fn tr(msgid: &" + q + "static str) -> &" + q + "static str {" in layer, "tr hands out static text"
assert "pub fn tr_in(language: Language, msgid: &" + q + "static str) -> &" + q + "static str {" in layer, "the pure half, and the one tests use"
assert "pub fn tr_args(msgid: &" + q + "static str, args: &[(&str, &str)]) -> String {" in layer, "an interpolated label is built, not static"
assert "Box::leak(value.into_boxed_str())" in layer, "the one leak, and it is documented as bounded"
assert "static TABLES: OnceLock<Vec<Table>> = OnceLock::new();" in layer, "the catalog is parsed once, not per call"
assert "tables()" in body("pub fn tr_in("), "every lookup reads the loaded table"

# The fallback, which is the whole point of the message id being a sentence: a message the active
# catalog does not hold comes back as its id.
assert ".unwrap_or(msgid)" in body("pub fn tr_in("), "a missing translation is the id, never a blank label"

# A requested language with no catalog is demoted where the request is made, rather than accepted
# and painted in English anyway: one place decides, so the file, the picker and the text cannot
# disagree.
set_language = body("pub fn set_language(")
assert "let resolved = if is_available(language) {" in set_language, "availability is consulted, not assumed"
assert "Language::En" in set_language, "an unavailable language resolves to English"
assert "language == Language::En || !catalog_ids(language).is_empty()" in body("pub fn is_available("), "an empty catalog is not offered"

# Every variant is given a table and an index by an exhaustive `match`, so a new language fails to
# compile until both exist. A catch-all arm would let the next language read the wrong catalog,
# silently, because both tables are non-empty.
catalog = body("fn catalog_source(")
assert "Language::En => " + chr(34) + "{}" + chr(34) in catalog, "English is the identity and needs no file"
assert "Language::Ru => include_str!(" in catalog, "a shipped catalog is embedded, not read at runtime"
assert "Language::Ru => 1," in body("const fn index_of("), "table order and ALL order are the same order"
assert "_ =>" not in catalog, "no catch-all arm may hide a new language"
assert "_ =>" not in body("const fn index_of("), "and none may hide a new index"
PY94B'

# The setting, and the one string in the interface that is never translated.
check "Iteration 94 a language is offered only where it can change a word" bash -c 'python3 -S - <<"PY94C"
from pathlib import Path

settings = Path("crates/app/src/ui/window/settings.rs").read_text(encoding="utf-8")
bootstrap = Path("crates/app/src/bootstrap.rs").read_text(encoding="utf-8")


def body(signature):
    start = settings.index(signature)
    end = settings.index("\n    }\n", start)
    return settings[start:end]


# A picker with one option is not a choice, so the row is not built at all -- and it is not hidden
# behind a `cfg` or a flag either: the question is asked of the layer, which answers from the
# catalogs the binary actually embeds. The moment a catalog holds a message the row appears, with no
# code change to find.
assert "if crate::i18n::available().len() > 1 {" in settings, "the row is drawn only when there is a choice"
assert ".child(self.render_language_row(cx))" in settings, "and that is where it is drawn"

# A button is labelled in its own language, which is the one string in the interface that is never
# translated: a reader who has landed in a language they cannot read has to recognise their own.
assert "button.child(language.native_name())" in settings, "a language names itself"
assert "tr(language.native_name())" not in settings, "and is not translated"

# The file is told what the layer *resolved*, not what was clicked. `set_language` demotes a language
# with no catalog, and recording the click instead would persist a language this build cannot draw --
# a disagreement that shows up only after a restart.
choose = body("fn choose_language(")
assert choose.index("crate::i18n::set_language(language);") < choose.index("self.settings.language = crate::i18n::language();"), "the layer is told first, and the file records what it resolved to"
assert "self.settings.language = language;" not in choose, "the raw request is not persisted"

# Both entry points set the language before the first frame: the cold launch, and the window that is
# reopened after the last one closed. A window that outlived a settings edit must come back in the
# language the file now asks for.
assert bootstrap.count("crate::i18n::set_language(settings.language);") == 2, "every window opens in the persisted language"
PY94C'

# The bundle: five decision records, the worklog, the report and the changelog entry. A decision
# record that is not indexed, a report that does not name its ADRs, or a CHANGELOG that does not carry
# the iteration are the three ways documentation drifts away from the code.
check "Iteration 94 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY94D"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0176-iteration-94-a-row-with-no-glyphs-is-still-a-row-the-selection-covers.md",
    "0177-iteration-94-a-caret-annotates-a-position-and-may-not-occupy-layout-space.md",
    "0178-iteration-94-the-default-appearance-is-a-schema-migration-not-a-first-run-flag.md",
    "0179-iteration-94-the-top-bar-asks-one-function-what-the-systems-corner-owns.md",
    "0180-iteration-94-the-message-id-is-the-english-text.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-23" in text, name
    assert name in index, name + " is not indexed"
    # A decision record that never states a decision is a note, not a record.
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 94 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-94-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-94-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(176, 181):
    assert "ADR-0%d" % number in report, number
PY94D'

# The translator handoff is a round trip, so the guard runs it: export the whole corpus into a
# temporary directory, compare the payload against the checker's own inventory, and import it back.
# A handoff file that silently loses an id is a translation nobody can paste back, and the failure
# would only surface when the translator's answer is rejected -- the worst possible moment to find it.
check "Iteration 94 the translator handoff exports every id and reads it back" bash -c 'python3 -S - <<"PY94E"
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import i18n_catalog as catalog

work = Path(tempfile.mkdtemp(prefix="inkvault-i18n-task-"))
try:
    export = subprocess.run(
        [sys.executable, "-S", "scripts/i18n_task.py", "--export", "--language", "ru", "--out", str(work)],
        capture_output=True,
        text=True,
    )
    assert export.returncode == 0, export.stderr
    task = work / "TRANSLATION-TASK.md"
    assert task.is_file(), "the export wrote no task file"

    lines = task.read_text(encoding="utf-8").splitlines()
    start = next(i for i, line in enumerate(lines) if line.startswith("```jsonl"))
    payload = []
    for line in lines[start + 1 :]:
        if line.startswith("```"):
            break
        payload.append(json.loads(line))
    exported = [entry["id"] for entry in payload]
    expected = catalog.message_ids()
    assert len(exported) == len(set(exported)), "an id appears twice in the payload"
    assert set(exported) == expected, (
        "the payload and the source disagree: %d missing, %d unknown"
        % (len(expected - set(exported)), len(set(exported) - expected))
    )
    assert all(entry["ru"] == "" for entry in payload), "the payload ships pre-filled"

    # The importer must accept the file it produced: an empty value is untranslated, not an error.
    check = subprocess.run(
        [sys.executable, "-S", "scripts/i18n_task.py", "--import", str(task), "--language", "ru", "--dry-run"],
        capture_output=True,
        text=True,
    )
    assert check.returncode == 0, check.stderr
    assert "0/%d translated" % len(expected) in check.stdout, check.stdout
finally:
    shutil.rmtree(work, ignore_errors=True)
PY94E'

# --- Iteration 96: the interface's words stop being produced where they cannot be translated -----
#
# Four items, and three of them are one failure seen from three angles: a string that belongs to the
# interface was *produced* somewhere that cannot translate it. The core created a note from a
# hardcoded `"Untitled"` while the rename prompt already offered `Без названия` for the same file; the
# spelling pass adopted a list the platform produced with no knowledge of Markdown, so the wave and
# the autocorrect asked different questions of the same words; the command palette kept its labels in
# a `const`, where a message id cannot live. None of the three fails a test, because English is the
# language every test runs in -- each one renders correctly in the source language and wrongly in the
# only language it exists for.
#
# The guards below are structural on purpose. A test can pin the *result* of one call path; only the
# shape of the call itself says that the next creation path, the next adoption branch and the next
# const table cannot reintroduce the defect.
check "Iteration 96 a created item is named by its caller, not by the core" bash -c 'python3 -S - <<"PY96A"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def body(text, marker, indent):
    """The whole declaration a marker sits in, from its line to the brace that closes it."""
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if marker in line)
    close = " " * indent + "}"
    end = next(i for i in range(start + 1, len(lines)) if lines[i] == close)
    return "\n".join(lines[start : end + 1])


def code_only(text):
    """The same text with its comments dropped: a doc comment naming the old literal is the record of
    why it is gone, and a guard that cannot tell an explanation from a call would forbid explaining."""
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


operations = read("crates/core/src/vault/operations.rs")
for name in ("create_note", "create_folder"):
    text = body(operations, "pub fn %s(" % name, 0)
    # The stem is a parameter: the core owns `Language`, but it holds no interface text, so it cannot
    # invent a name a translator would have to reach.
    assert "stem: &str" in text, name + " does not take its stem from the caller"
    assert "create_unique(&dir, stem," in text, name + " ignores the stem it was handed"
# The literals must be gone from the file, not merely unused: a leftover default is how the defect
# comes back the next time somebody adds a third creation entry point.
assert "\"Untitled\"" not in code_only(operations), "the core still spells a name in English"
assert "\"New Folder\"" not in code_only(operations), "the core still spells a name in English"

# The unsourced mirror carried the same constant, which is why a file created in a Russian interface
# and the row that later represented it could disagree about what it was called.
mirror = read("crates/core/src/external_workspace.rs")
for name in ("create_unsourced_mirror", "create_unsourced_mirror_entry"):
    text = body(mirror, "pub fn %s(" % name, 0)
    assert "display_name: &str" in text, name + " does not take its display name from the caller"
    assert "UNTITLED_DISPLAY_NAME" not in code_only(text), (
        name + " still reaches for the English constant"
    )

# The app resolves both names once, before the work leaves the UI thread, and moves them in. A `tr`
# call inside the spawned closure would need the catalogue on a worker thread; a literal there would
# need a translator to find a string the compiler is happy with.
window = read("crates/app/src/ui/window/mod.rs")
spawn = body(window, "fn spawn_create_with_parent", 4)
assert "tr(\"Untitled\")" in spawn, "the new note is not named in the reader language"
assert "tr(\"New Folder\")" in spawn, "the new folder is not named in the reader language"
assert spawn.index("tr(\"Untitled\")") < spawn.index("thread::spawn"), (
    "the name is resolved inside the spawned closure, off the catalogue"
)

# And the numbering rule still works on the localized base -- the half a `tr` call alone would not
# prove, and the half the reader would notice first: two new notes in a row.
integration = read("crates/core/tests/vault_integration.rs")
test = body(integration, "fn create_note_numbers_a_localized_base", 0)
assert "\"Без названия 2.md\"" in test, "the localized base is not numbered"
assert "create_folder(&root, None, \"Новая папка\")" in test, "the folder base is untested"
assert "create_note(&root, None, \"a/b\")" in test, "a path-shaped stem is accepted"
PY96A'

# The spelling pass adopts prose only. Three surfaces read one list -- the red wave, the right-click
# menu and the autocorrect plan (ADR-0090) -- and before iteration 96 each asked its own question:
# the paint excluded code spans, the menu asked nothing, and the plan gated on the *whole document*
# being code. A fenced block inside a `.md` note was therefore corrected but not underlined.
#
# The fix is one filter at the single point where a pass becomes the window's answer, so the guard
# counts that point. One call is the stale-revision branch and one is the fresh branch; a result that
# is adopted through either has passed the filter, and a branch that loses it would still compile,
# still underline prose, and still correct the code.
check "Iteration 96 the spelling pass adopts prose only, through both branches" bash -c 'python3 -S - <<"PY96B"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def body(text, marker, indent):
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if marker in line)
    close = " " * indent + "}"
    end = next(i for i in range(start + 1, len(lines)) if lines[i] == close)
    return "\n".join(lines[start : end + 1])


popup = read("crates/app/src/spelling/popup_state.rs")
filter_fn = body(popup, "pub fn ranges_outside_exclusions", 0)
assert "overlaps(" in filter_fn, "the filter does not drop a range that touches an exclusion"
# The rule is a pure function so it can be pinned without a window, and the two cases that matter are
# the ones the reader reported: a word wholly inside a block, and a word the checker split across the
# block edge. A straddling range is not a prose word either -- a correction there rewrites code.
assert "fn a_flagged_word_inside_a_code_block_is_not_a_prose_range" in popup
assert "fn no_exclusions_leaves_every_range_alone" in popup

spellcheck = read("crates/app/src/ui/window/spellcheck.rs")
adopt = body(spellcheck, "pub(super) fn apply_spellcheck_result", 4)
assert adopt.count("prose_only_spellcheck_ranges(") == 2, (
    "a result can be adopted without passing the prose filter: %d adoption sites, expected 2"
    % adopt.count("prose_only_spellcheck_ranges(")
)
assert "self.spellcheck_ranges = ranges.into()" in adopt, "the stale branch stores a rebased list"
assert ".prose_only_spellcheck_ranges(" in adopt, "the fresh branch stores an unfiltered list"

helper = body(spellcheck, "fn prose_only_spellcheck_ranges", 4)
# The exclusions are the popup menu own per-revision cache, already paid for on the typing path, so
# asking them costs no second scan of the note. A fresh scan here would be a new O(n) on every
# keystroke and the guard below would not notice.
assert "spelling_exclusions_for(" in helper, "the filter scans the note instead of reading the cache"
assert "ranges_outside_exclusions(" in helper, "the filter is not the shared pure rule"
assert "pub(super) fn spelling_exclusions_for" in read("crates/app/src/ui/window/spelling.rs"), (
    "the shared per-revision cache is private again"
)
PY96B'

# The find bar's controls are a glyph or two, and the editor header's are icons: their meaning lives
# entirely in a tip, so a control without one is a control nobody can name. Both builders take the
# tip as a parameter rather than each call site attaching its own `.tooltip`, which means the guard
# has to read the *arguments* -- a bare literal compiles just as happily as `tr("...")` and is the
# exact shape this iteration removed.
check "Iteration 96 every glyph control explains itself in the reader language" bash -c 'python3 -S - <<"PY96C"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def body(text, marker, indent):
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if marker in line)
    close = " " * indent + "}"
    end = next(i for i in range(start + 1, len(lines)) if lines[i] == close)
    return "\n".join(lines[start : end + 1])


find = read("crates/app/src/ui/window/find.rs")
panel = body(find, "pub(super) fn render_find_panel", 4)
# One place decides how a tip is drawn, and it is the status bar own `ControlTooltip`.
assert "ControlTooltip" in panel, "the bar draws its own tip instead of the status bar one"
assert ".tooltip(tip(tooltip))" in panel, "a builder takes a tip and does not attach it"

squares = re.findall(r"square_control\(\s*\"([a-z-]+)\",\s*([^\n]{0,60})", panel)
options = re.findall(r"option_button\(\s*\"([a-z-]+)\",\s*\"([^\"]*)\",\s*([^\n]{0,40})", panel)
assert {cid for cid, _ in squares} == {
    "find-next",
    "find-previous",
    "find-toggle-replace",
    "find-close",
    "find-replace-next",
    "find-replace-previous",
}, "the set of glyph controls changed: %s" % sorted(cid for cid, _ in squares)
assert {cid for cid, _, _ in options} == {"find-case", "find-word", "find-regex"}
for cid, arg in squares:
    assert arg.startswith("tr(\""), "%s is tipped with a literal: %s" % (cid, arg)
for cid, label, arg in options:
    assert arg.startswith("tr(\""), "%s is tipped with a literal: %s" % (cid, arg)
# The two wide buttons are built inline rather than through a builder, so they carry their own tip --
# and the replace-all one is the reason `All` went through the catalogue in the same iteration.
for tip in ("Find the next match from here", "Replace all"):
    assert "tr(\"%s\")" % tip in panel, tip + " lost its translation"
assert ".child(tr(\"All\"))" in panel, "the replace-all label is still a bare literal"

# The header: four builders, each an icon with no label. A builder that draws one must attach a tip,
# and the tip must be a message id -- so both halves are read out of the builder body, not the call
# site, because the call site of `page_control` names the direction and nothing else.
window = read("crates/app/src/ui/window/mod.rs")
for marker, tip in (
    ("fn page_control(", "Page up (Shift: to the top)"),
    ("fn history_button(", "Previous file"),
    ("fn render_document_more_control(", "More"),
    ("fn render_editor_focus_control(", "Toggle editor focus mode"),
):
    text = body(window, marker, 4)
    assert ".tooltip(" in text, marker + " draws an icon with no tip"
    assert "tr(\"%s\")" % tip in text, marker + " lost its translated tip"

git = read("crates/app/src/ui/window/git.rs")
toggle = git[git.index(".id(\"git-history-toggle\")") :][:1400]
assert ".tooltip(" in toggle and "tr(\"File history\")" in toggle, (
    "the history toggle says nothing about whose history it opens"
)
PY96C'

# The command palette is the one place a translated *label* is also a search key, and the first attempt
# at it doubled the haystack: in the source language `localized_title()` is the message id, so every
# word entered the search text twice. That is invisible in a screenshot and in every other test, but a
# subsequence search over a doubled string is twice as permissive -- `zzzzzz` reached the focus command
# through `zen ... maximize ... zoom`, counted twice, and the ranking test that exists to prove
# *unrelated* commands are filtered is what caught it. Two invariants came out of that, and both are
# cheap to state: a part of the haystack is added only when it is not already there, and the language a
# lookup reads is a parameter, so a test can rank in Russian without switching the interface.
#
# The extractor half is a known-answer probe rather than a reading of the regex, for the reason
# iteration 95 wrote down: a pattern narrower than the language it scans is exactly as vacuous as an
# assertion weaker than its own message, and `tr_in` is a third spelling of the same call site.
check "Iteration 96 the ranking takes its language and counts no part twice" bash -c 'python3 -S - <<"PY96E"
from pathlib import Path

import i18n_catalog as catalog

source = Path("crates/app/src/spotlight/commands.rs").read_text(encoding="utf-8")
assert "pub fn localized_title(self, language: Language)" in source, (
    "the title lookup reads the process-wide language again"
)
assert "pub fn localized_keywords(self, language: Language)" in source
assert "pub fn ranked_in(" in source, "the ranking cannot be asked about a named language"
assert "language: Language," in source

# The dedup itself. A haystack built by joining five parts unconditionally is the defect, so the guard
# reads the shape that replaces it rather than a score: a part joins only when no earlier part is equal.
assert "if !parts.iter().any(|seen| seen == part)" in source, (
    "the haystack counts a part twice again, which is how zzzzzz reached a command"
)
assert "parts.join(\" \")" in source, "the haystack is no longer built from its parts"

# And no arm may go back to the active language: two spellings of one lookup in one file is how the
# translated name and the searched name drift apart.
region = source[source.index("pub fn localized_title") : source.index("fn fuzzy_score")]
assert "tr(\"" not in region, "an arm reads the active language instead of the one it was given"

# The extractor must see all three spellings of a lookup. A known answer each, because the failure mode
# is silence: an id the extractor cannot see is an id no catalog covers, and `--coverage` reports 100 %.
assert catalog.TR_LITERAL.findall("tr_in(language, \"New note\")") == ["New note"]
assert catalog.TR_LITERAL.findall("tr_args(\"A {x}\", &[(\"x\", \"y\")])") == ["A {x}"]
assert catalog.TR_LITERAL.findall("tr(\"Plain\")") == ["Plain"]
# A computed id is still refused, in both shapes -- otherwise teaching it the new spelling would have
# taught it to accept `tr_in(language, some_variable)`.
assert catalog.TR_ANY.findall("tr(id)") == ["i"]
assert catalog.TR_IN_ANY.findall("tr_in(language, id)") == ["i"]
assert catalog.TR_IN_ANY.findall("tr_in(language, \"x\")") == []
PY96E'

# The bundle: three decision records, the worklog, the report and the changelog entry. The previous
# iterations' guards of this shape covered their own records; this one covers this iteration's. A
# record that is not indexed, a report that does not name its ADRs, or a changelog that does not carry
# the iteration are the three ways documentation drifts away from the code, and none of them fails a
# build on its own.
check "Iteration 96 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY96D"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0186-iteration-96-a-created-items-name-arrives-from-the-caller.md",
    "0187-iteration-96-the-spelling-pass-adopts-prose-only.md",
    "0188-iteration-96-a-const-table-holds-message-ids.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-25" in text, name
    assert name in index, name + " is not indexed"
    # A decision record that never states a decision is a note, not a record.
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 96 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-96-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-96-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(186, 189):
    assert "ADR-0%d" % number in report, number
PY96D'

# The annotation at the top of a note is a *structural* fact, not a rendering preference, and the
# reader said exactly that: "это не обычная линия разделитель посреди строки, а именно очерчивает
# границы аннотации и работает только когда определённый паттерн строго в начале файла". The defect
# had two halves: a scanner existed (in the spelling module, private, answering a byte offset) and the
# projection did not ask it. Both halves are guarded — the delegation, and the classification that
# runs before the fences and the tables can read a line.
check "Iteration 97 the annotation rule is derived once and every reader asks it" bash -c 'python3 -S - <<"PY97A"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


frontmatter = read("crates/core/src/markdown/frontmatter.rs")
for needle in (
    "pub fn block_line_count(source: &str) -> Option<usize>",
    "pub fn part_at(source: &str, line_index: usize) -> Option<FrontmatterPart>",
    "pub enum FrontmatterPart",
    "OpeningDelimiter",
    "ClosingDelimiter",
):
    assert needle in frontmatter, needle
assert "|| text == " in frontmatter and "..." in frontmatter, (
    "the closing `...` spelling is not recognised"
)

# One derivation, not two: the spelling exclusion delegates instead of scanning again.
non_prose = read("crates/core/src/markdown/non_prose.rs")
body = non_prose[non_prose.index("fn frontmatter_end") :][:240]
assert "super::frontmatter::block_line_count(source)?" in body, (
    "the spelling exclusion scans for the annotation a second time"
)

# The projection classifies every line through one author, and the two classifiers that could
# otherwise mis-read YAML skip the lines it marked.
builder = read("crates/core/src/display_map/builder.rs")
assert "frontmatter: Option<FrontmatterPart>" in builder, "a line carries no annotation part"
assert "fn classify_frontmatter" in builder, "the classification has no single author"
assert "classify_frontmatter(&mut lines, source);" in builder, (
    "the classification exists but is never run"
)
assert "TextStyleId::Frontmatter" in builder, "the block is not given the annotation style"
fenced = builder[builder.index("fn classify_fenced_code") :][:1200]
assert "if line.frontmatter.is_some() {" in fenced, (
    "a fence can open inside the annotation"
)
tables = builder[builder.index("fn classify_markdown_tables") :][:3000]
assert "header.frontmatter.is_some()" in tables, "a table header inside the annotation is read"
assert "separator.frontmatter.is_some()" in tables, "a table separator inside it is read"
PY97A'

# The renderer answers the new style in every exhaustive match, which a compile error already covers;
# what the compiler cannot see is that the annotation is *not* routed through the fenced-code chrome
# (D2) and that nothing else in the app grew a second frontmatter scanner.
check "Iteration 97 the annotation is a block classification and not a renderer heuristic" bash -c 'python3 -S - <<"PY97B"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


block = read("crates/app/src/ui/editor_block.rs")
# The delimiters are not a rule, and the code font is what makes it metadata rather than a quote.
assert "TextStyleId::Frontmatter\n            && matches!(trimmed" in block or (
    "block.block_style != TextStyleId::Frontmatter" in block
), "an annotation delimiter would be painted as a rule"
assert "|| block.block_style == TextStyleId::Frontmatter" in block, (
    "the annotation is not set in the code font"
)
# No second scanner: nothing outside the one rule derives "where does the annotation end".
for path in (
    "crates/app/src/ui/editor_block.rs",
    "crates/app/src/ui/window/mod.rs",
    "crates/app/src/ui/window/editor_render.rs",
    "crates/core/src/display_map/model.rs",
):
    text = read(path)
    for pattern in ("fn frontmatter_end", "frontmatter_end("):
        assert pattern not in text, "%s grew a second derivation: %s" % (path, pattern)
PY97B'

# The frame handed to gpui is BGRA (ADR-0191), and the swap happens exactly once. The known-answer
# test pins the order; this guard pins the *place*, because a second swap at paint would cancel the
# first and restore the blue-skin photograph while every test still passed.
check "Iteration 97 the decoded frame is BGRA at the one decode point" bash -c 'python3 -S - <<"PY97C"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


decode = read("crates/app/src/inline_image.rs")
assert "as_chunks_mut::<4>()" in decode, "the channel swap is not the chunked one"
assert "pixel.swap(0, 2);" in decode, "no swap at the decoder"
assert decode.count("swap(0, 2)") == 1, "the swap is not a single point"
# The decode is the only RGBA-shaped buffer in the module: a second `to_rgba8` would be a second
# frame that never met the swap.
assert decode.count("to_rgba8") == 1, "a second RGBA buffer appeared beside the swapped one"
assert "pub pixels: Vec<u8>" in decode, "the buffer moved"
assert "**BGRA**" in decode, "the buffer no longer says which order its channels are in"
# No renderer re-swaps what the decoder already got right.
render = read("crates/app/src/ui/window/editor_render.rs")
assert "swap(0, 2)" not in render, "the paint path swaps channels a second time"
mini = read("crates/app/src/minimap/worker.rs")
assert mini.count("swap(0, 2)") <= 1, "the minimap grew a second swap"
PY97C'

# The picture's height ceiling is a number of text lines, not the 420 px constant that squeezed a
# 500x643 portrait to a third of the column (item 3b). The scale is a pure function with tests, so a
# restored constant is a failing build, but the guard keeps a second ceiling from appearing beside it.
check "Iteration 97 the image ceiling is typography and not a pixel constant" bash -c 'python3 -S - <<"PY97D"
from pathlib import Path

render = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
assert "fn image_display_scale(" in render, "the scale stopped being one function"
assert "image_display_scale(natural_width" in render, "the row no longer calls the scale"
assert "(natural_width * image_scale)" in render, (
    "the scale is no longer one number the row reads"
)
assert "* IMAGE_MAX_HEIGHT_LINES" in render, "the ceiling is no longer a number of text lines"
mod = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
assert "const IMAGE_MAX_HEIGHT_LINES: f32 = 24.0;" in mod, "the ceiling constant moved"
# The test module reads the constant too; only the painted row may.
assert render.split("#[cfg(test)]", 1)[0].count("IMAGE_MAX_HEIGHT_LINES") == 1, (
    "the ceiling is read in more than one place"
)
PY97D'

# The media directory is the one a note can reach (item 3c): the vault's `media/` for a note inside
# the vault, the note's own `media/` otherwise. The defect was `relative_link` returning `None` across
# roots, which is exactly the case the second arm exists for.
check "Iteration 97 the media folder is one the note can link against" bash -c 'python3 -S - <<"PY97E"
from pathlib import Path

media = Path("crates/app/src/image_media.rs").read_text(encoding="utf-8")
assert "pub fn media_directory_for(" in media, "the chooser moved or was renamed"
assert "the_media_folder_is_one_the_note_can_reach" in media, "the chooser lost its test"
prompt = Path("crates/app/src/ui/window/image_prompt.rs").read_text(encoding="utf-8")
assert "media_directory_for(&self.vault.root.native, &note_dir)" in prompt, (
    "the prompt picks the media directory some other way"
)
PY97E'

# The auto-commit notice is typed, and no interface text lives in a module that has none (ADR-0192).
# The reader saw English in a Russian window because the sentence existed as a literal that no
# `tr()` ever saw; the guard keeps the sentence out of the worker for good.
check "Iteration 97 a git worker never composes a sentence for the reader" bash -c 'python3 -S - <<"PY97F"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


import re
for module in ("crates/app/src/git/command.rs", "crates/app/src/git/worker.rs"):
    text = read(module).split("#[cfg(test)]", 1)[0]
    # A string literal handed to the window is interface text wherever it sits in the module. The
    # tests below the split are allowed their fixtures.
    assert "Some(\"" not in text, module + " answers the window with a literal"
    assert "Some( \"" not in text, module + " answers the window with a literal"
command = read("crates/app/src/git/command.rs")
assert "pub enum GitNotice" not in command, "the notice enum does not belong to a command"
assert "GitNotice::AutoCommit {" in command, "the command no longer names what happened"
worker = read("crates/app/src/git/worker.rs")
assert "pub enum GitNotice" in worker, "the notice enum moved"
assert "AutoCommit {" in worker, "the notice no longer carries what the commit did"
assert "media_via_lfs: bool," in worker, "the LFS fact is not carried"
assert "media_skipped: bool," in worker, "the skipped-media fact is not carried"
window = read("crates/app/src/ui/window/git.rs")
assert "fn git_notice_sentence" in window, "the window stopped building the sentence"
assert "tr(\"Committed all Git changes; media went to Git LFS\")" in window, (
    "the LFS variant lost its own sentence"
)
assert "tr(\"Committed all Git changes\")" in window, "the plain variant lost its sentence"
PY97F'

# The rename lane takes the keyboard, and the filter fields are a bool no `window.focus` releases
# (item 4). Both click paths must release, and the header's `Enter` must mean what `Tab` means
# (item 5): done renaming, back to the note, at the start.
check "Iteration 97 the rename lane releases the filter and Enter starts the note" bash -c 'python3 -S - <<"PY97G"
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")


def body_of(name):
    start = window.index("fn %s" % name)
    return window[start : start + 4000]


begin = body_of("begin_rename_on")
assert "self.release_filter_fields();" in begin, "beginning a rename leaves the filter focused"
assert begin.index("self.search.input_focused = false;") < begin.index(
    "self.release_filter_fields();"
), "the release must follow the bool it corrects"
key = body_of("handle_rename_key")
enter = key[key.index("\"enter\" => {") : key.index("\"tab\" => {")]
assert "edit.surface == RenameSurface::Header" in enter, "Enter commits the same on every surface"
assert "edit.focus_editor_after_commit = true;" in enter, "Enter does not hand the keyboard back"
assert "self.commit_rename();" in enter, "Enter does not commit"
render = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
# The second click path — a rename already in flight — never reaches `begin_rename_on`, so it has
# to release here too; the assertion names the comment that says why.
assert "so the release has to happen here too (iteration 97, item 4)." in render, (
    "the in-flight rename click no longer releases the filter"
)
assert "this.release_filter_fields();" in render, "the click path lost its release"
PY97G'

# A second window never opens fullscreen, and the mechanism is kept behind one constant (item 6).
check "Iteration 97 a window opens windowed and the restore is one gated constant" bash -c 'python3 -S - <<"PY97H"
from pathlib import Path

bootstrap = Path("crates/app/src/bootstrap.rs").read_text(encoding="utf-8")
assert "const RESTORE_FULLSCREEN: bool = false;" in bootstrap, "the gate is not a false constant"
assert "remembered_bounds_are_fullscreen(state.fullscreen)" in bootstrap, (
    "the read no longer gates the bounds"
)
assert "WindowBounds::Windowed(bounds)" in bootstrap, "the windowed branch is gone"
assert "WindowBounds::Fullscreen(bounds)" in bootstrap, "the mechanism was deleted instead of gated"
assert "a_remembered_fullscreen_state_is_not_restored" in bootstrap, "the gate lost its test"
PY97H'

# The image row keeps its picture (ADR-0190). The projection is unchanged on purpose; the renderer
# re-derives the picture from the line, and the state that decides it must be the caret's *presence*,
# never the blink phase — which is what would flicker the picture twice a second. As amended in the
# same iteration: the caret alone no longer turns the source strip on — only the `</>` pin does, so
# clicking the picture keeps the picture and hides the code.
check "Iteration 97 an image row keeps its picture and shows its source only by pin" bash -c 'python3 -S - <<"PY97I"
from pathlib import Path

render = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
for needle in (
    "lone_embedded_image(source_line)",
    "let revealed_image = standalone_image.is_none() && image_subject.is_some() && source_pinned;",
    "struct ImageSubject",
    "prepared.caret_here",
):
    assert needle in render, needle
assert "(standalone_image.as_ref(), inline_preview)" not in render, (
    "the old branch replaced the picture with its source"
)
assert "caret_byte.is_some() =>" not in render, "the reveal state must not read the blink"
assert "when_some(picture_below" in render, "the picture is not appended under the source"
# The caret must not be able to turn the strip on by itself: `revealed_image` is the only producer
# of the in-flow strip, and it now names the pin.
assert "image_subject.is_some() && source_pinned" in render, (
    "the caret alone can reveal the source again"
)
# The failed preview carries its own code control instead of an auto-revealed strip.
assert "image-source-failed-" in render, "the failed preview lost its code control"
block = Path("crates/app/src/ui/editor_block.rs").read_text(encoding="utf-8")
assert "pub caret_here: bool" in block, "the caret-presence flag is gone"
assert "caret_here: caret_byte.is_some()" in block, "the flag is not derived from the caret"
core = Path("crates/core/src/display_map/builder.rs").read_text(encoding="utf-8")
assert "pub fn lone_embedded_image(line: &str) -> Option<LoneEmbeddedImage>" in core, (
    "the rule moved or was renamed"
)
PY97I'

# The two controls act, are named in the reader language, and never move the caret (item 7b/7c).
check "Iteration 97 the image controls are translated and never steal the caret" bash -c 'python3 -S - <<"PY97J"
from pathlib import Path

render = Path("crates/app/src/ui/window/editor_render.rs").read_text(encoding="utf-8")
assert "tr(\"Open image fullscreen\")" in render, "the expand control says nothing"
assert "tr(\"Show source\")" in render, "the source control says nothing"
assert "on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())" in render, (
    "a press on the control pill moves the caret into the image line"
)
assert "open_image_viewer(" in render and "toggle_image_source_pin(" in render, (
    "a control does not reach the window"
)
overlays = Path("crates/app/src/ui/window/overlays.rs").read_text(encoding="utf-8")
assert "fn render_image_viewer" in overlays, "the viewer is gone"
assert "tr(\"Close image viewer\")" in overlays, "the close control says nothing"
assert "occlude()" in overlays, "the backdrop lets presses through to the editor"
assert ".on_click(|_, _, app| app.stop_propagation())" in overlays, (
    "a press on the picture closes the viewer"
)
for module in ("crates/app/src/ui/window/mod.rs", "crates/app/src/ui/window/editor_render.rs"):
    text = Path(module).read_text(encoding="utf-8")
    for literal in ("Open image fullscreen", "Show source", "Close image viewer"):
        if "tr(\"%s\")" % literal not in text and literal in text:
            raise SystemExit("%s uses %r without tr()" % (module, literal))
PY97J'

check "Iteration 97 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY97K"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0189-iteration-97-a-leading-delimiter-block-is-an-annotation.md",
    "0190-iteration-97-an-image-row-keeps-its-picture.md",
    "0191-iteration-97-the-frame-handed-to-gpui-is-bgra.md",
    "0192-iteration-97-a-worker-answers-with-what-happened.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-26" in text, name
    assert name in index, name + " is not indexed"
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 97 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-97-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-97-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(189, 193):
    assert "ADR-0%d" % number in report, number
PY97K'

# --- Iteration 98 -----------------------------------------------------------
#
# Nine reports, five decision records. The guards below pin the *rules* those reports produced rather
# than the pixels: a viewport that remembers its offset inside a block, a wikilink that reads as its
# name, two rows that reach from the tree into the note, a drop gap drawn in the orientation of the
# surface it is on, a hint bounded by the catalog, a comment and a formula, a crosshair, a speaker
# that goes back to its plan, and a label that is a message id. Each of them fails on the
# pre-iteration-98 code, which is what makes it a guard rather than a description.
check "Iteration 98 the viewport remembers how far into its top block it was" bash -c 'python3 -S - <<"PY98A"
from pathlib import Path
import re

session = Path("crates/core/src/session.rs").read_text()
state = Path("crates/app/src/models/editor_view_state.rs").read_text()
scroll = Path("crates/app/src/ui/window/editor_scroll.rs").read_text()
window = Path("crates/app/src/ui/window/mod.rs").read_text()

# The saved place is the line **and** the offset inside it, and a session written by an older build
# still deserializes: the reader must not lose their tabs to a field that did not exist yesterday.
assert "#[serde(default)]\n    pub top_offset_px: u32," in session, (
    "the saved offset must be serde-defaulted or an older session stops loading"
)
# The offset is part of the record identity. A viewport that scrolled 40 px inside one wrapped block
# has moved, and recording only the line would report "nothing changed" and lose the place.
assert "&& state.top_offset_px == top_offset_px" in session, (
    "a scroll inside one block would not be recorded"
)
assert "pub pending_scroll_offset_px: Option<f32>," in state, (
    "the offset must ride beside the source line, not inside it"
)

# One conversion, and it refuses a pixel that is not a place in a document.
start = scroll.index("pub(super) fn rounded_scroll_offset_px(")
rounded = scroll[start : scroll.index("\n}", start)]
assert "!value.is_finite() || value <= 0.0" in rounded, (
    "a negative or non-finite offset must round to the block top, not be recorded"
)
assert "return 0;" in rounded

# The restore applies the saved offset, and only when it means something.
assert "self.editor.pending_scroll_offset_px = Some(top_offset_px as f32);" in window, (
    "the restore no longer hands the offset to the scroll"
)
assert "if top_offset_px > 0 {" in window, (
    "a zero offset is the block top the source line already names"
)
# The consumer reads it once, and the scroll it belongs to is the one that carries it.
assert (
    "let offset_in_item = px(self.editor.pending_scroll_offset_px.take().unwrap_or(0.0));"
    in window
), "the consuming frame must take the offset, not read a stale one"
carried = False
for match in re.finditer(r"scroll_to\(ListOffset \{", window):
    block = window[match.start() : match.start() + 260]
    if "offset_in_item," in block:
        carried = True
assert carried, "the offset is taken but never handed to scroll_to"

# Every other scroll request clears it, so a stale offset can never move a scroll it does not belong
# to. This is the invariant, checked over the whole crate rather than at the sites someone remembered.
unpaired = []
for path in sorted(Path("crates/app/src").rglob("*.rs")):
    lines = path.read_text().splitlines()
    for index, line in enumerate(lines):
        if re.search(r"pending_scroll_(source_line|line) = ", line):
            near = lines[max(0, index - 2) : index + 3]
            if not any("pending_scroll_offset_px" in other for other in near):
                unpaired.append(str(path) + ":" + str(index + 1))
assert not unpaired, (
    "these scroll anchors leave a stale sub-block offset behind: " + ", ".join(unpaired)
)
PY98A'

check "Iteration 98 a collapsed wikilink reads as its name" bash -c 'python3 -S - <<"PY98B"
from pathlib import Path

q = chr(39)
builder = Path("crates/core/src/display_map/builder.rs").read_text()
start = builder.index("fn project_wikilink(")
wikilink = builder[start : builder.index("\nfn ", start)]

# Three states, not two: the markers revealed (the caret is on the link), the alias, and the name.
assert "} else if reveal_markers {" in wikilink, (
    "the revealed state must be a branch of its own, not the fallback"
)
assert "content.rfind(" + q + "/" + q + ")" in wikilink, (
    "the folder prefix is what makes a collapsed link read as addressing rather than prose"
)
assert "name.strip_suffix(\".md\")" in wikilink, "the extension is addressing too"
assert "VisualRun::Hidden {" in wikilink, (
    "the prefix and the suffix are hidden, not deleted, so the link keeps its bytes"
)

# A link the note can reach two ways resolves both ways, and the note-relative form wins.
links = Path("crates/core/src/links.rs").read_text()
start = links.index("pub fn resolve_wikilink(")
resolve = links[start : links.index("\n    let mut matches", start)]
assert "relative_markdown_path(current, normalized)" in resolve
assert "normalized.contains(" + q + "/" + q + ")" in resolve, (
    "only a path that names a folder is tried from the vault root"
)
assert "part == \"..\"" in resolve, "a relative path is not a root path"

golden = Path("crates/core/tests/display_map_golden.rs").read_text()
for test in (
    "a_collapsed_wikilink_reads_as_its_name",
    "an_active_line_still_shows_the_whole_wikilink_path",
):
    assert test in golden, test
PY98B'

check "Iteration 98 the tree menu inserts into the note and copies the path" bash -c 'python3 -S - <<"PY98C"
from pathlib import Path

overlays = Path("crates/app/src/ui/window/overlays.rs").read_text()
window = Path("crates/app/src/ui/window/mod.rs").read_text()

# Two rows, both translated, both withheld for a folder: a folder is neither insertable nor a target.
assert "item_base(\"context-insert-into-note\")" in overlays
assert "item_base(\"context-copy-relative-path\")" in overlays
assert ".child(tr(\"Insert into current file\"))" in overlays
assert ".child(tr(\"Copy relative path\"))" in overlays
assert "!matches!(node.kind, VaultNodeKind::Folder)" in overlays, (
    "a folder has no path to insert and no path worth copying"
)

start = window.index("fn insert_tree_node_into_active_note(")
insert = window[start : window.index("\n    /// Copy a file-tree node", start)]
assert (
    "crate::image_media::relative_vault_link(" in insert
    or "crate::image_media::relative_link(&note_dir, &target_native)" in insert
), "the link must be resolved against a logical note path, or it breaks when the note moves"
# An image is an embed **alone on its line**, which is the shape the row renderer recognises; a link
# to a file is a plain wikilink with the extension dropped, the way Obsidian writes one.
assert "if is_image {" in insert
assert "![[{link}]]" in insert
assert "let lead = if line_start {" in insert, "an image on its own line needs no extra blank line"
assert "link.strip_suffix(\".md\").unwrap_or(&link)" in insert
assert "format!(\"[[{target}]]\")" in insert
assert "document.editor.insert(&text)" in insert, "the insert lands at the caret"
assert "self.platform_edit_applied(document_id, &outcome, cx);" in insert, (
    "an insert that skips the edit pipeline has no undo and no save"
)

start = window.index("fn copy_tree_relative_path(")
copy = window[start : window.index("\n    fn on_rename_selected", start)]
assert "ClipboardItem::new_string(node.relative_path.0.to_string())" in copy
PY98C'

check "Iteration 98 a link shows a hand before the click" bash -c 'python3 -S - <<"PY98L"
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text()
state = Path("crates/app/src/models/editor_view_state.rs").read_text()
pointer = Path("crates/app/src/ui/window/editor_pointer.rs").read_text()
links = Path("crates/core/src/links.rs").read_text()

assert "pub pointer_over_link_block: Option<usize>," in state, (
    "the surface has nothing to read a cursor from"
)

start = pointer.index("pub(super) fn offset_is_link(")
opens = pointer[start : pointer.index("\npub(super) fn source_offset_for_pointer_row(", start)]
# The **click** and the **hand** ask one question, not two: the same `openable_link_at` the click path
# uses, asked of the block slice so it costs one block per move instead of the whole note.
assert "openable_link_at(text, local)" in opens
assert "external_link_at(text, local)" in opens, (
    "a URL is a link the click follows, so the hand must appear over one"
)
assert "block.source.start.0" in opens and "block.source.end.0" in opens, (
    "the scan must be scoped to the block, not to the document"
)
assert "internal_link_at" not in opens, "the pointer path must not rescan the note"
# The defect this replaces: a run-style test said "not a link" for the byte before the name, which is
# where the first glyph of a collapsed wikilink maps — so the hand never appeared on that pixel.
assert "TextStyleId::Link" not in opens, (
    "a styled-run test cannot answer for a hidden prefix"
)

start = window.index("fn set_pointer_over_link(")
setter = window[start : window.index("\n    fn ", start)]
assert "self.editor.pointer_over_link_block == block" in setter, (
    "a move that changes nothing must not repaint the window"
)
assert "self.editor.pointer_over_link_block = block;" in setter

# The cursor is decided **per row**: gpui answers with the innermost hovered element, and every text
# row sets its own IBeam, so a surface-level cursor would never win.
assert "offset_is_link(block, &hover_source, offset)" in window
assert "if pointer_over_link_block == Some(index) {" in window
assert "CursorStyle::PointingHand" in window
assert "workspace.set_pointer_over_link(over_link)" in window
render = Path("crates/app/src/ui/window/editor_render.rs").read_text()
assert "text_cursor: CursorStyle," in render
assert ".cursor(text_cursor)" in render, "the row must carry the cursor, not the surface"

# The click asks the same function, so an embed (a picture) is not followed by either.
assert "openable_link_at(&source, offset)" in window
assert "pub fn openable_link_at(" in links
assert "starts_with(" + chr(34) + "![[" + chr(34) + ")" in links

for test in (
    "a_collapsed_wikilink_is_a_link_for_the_pointer_and_for_the_click",
    "an_embedded_picture_is_not_a_link",
):
    assert test in pointer, test
PY98L'

check "Iteration 98 the tab drop is a gap the pointer names, in either orientation" bash -c 'python3 -S - <<"PY98D"
from pathlib import Path

text = __import__("window_source").text()
tabs = Path("crates/app/src/ui/tab_bar.rs").read_text()


def body(name):
    start = text.index("fn " + name + "(")
    return text[start : text.index("\n    fn ", start)]


def block(chunk, marker):
    start = chunk.index(marker)
    rest = chunk[start:]
    return rest[: rest.index(".bg(ACCENT)")]


# The list stacks its rows, so the gap between two of them is horizontal. The line sits on the top
# edge when the tab lands **before** the row and on the bottom edge when it lands **after** — the
# second half is what makes the gap past the last row a place the reader can aim at.
vertical = block(body("render_vertical_tabs"), ".when_some(insertion, |row, after| {")
assert ".h(px(1.0))" in vertical, "the vertical list must draw a horizontal line"
assert ".right(px(0.0))" in vertical, "and it must span the row"
assert ".when(!after, |line| line.top(px(0.0)))" in vertical, "before means the top edge"
assert ".when(after, |line| line.bottom(px(0.0)))" in vertical, "after means the bottom edge"
assert ".w(px(1.0))" not in vertical, "a 1 px wide bar is the strip idiom, not this one"

# The strip keeps its own orientation, and the same before/after rule along x.
strip = block(body("render_tabbar"), ".when_some(self.tab_insertion(tab_id), |row, after| {")
assert ".w(px(1.0))" in strip, "the strip still draws a vertical line between two tabs"
assert ".when(!after, |line| line.left(px(0.0)))" in strip
assert ".when(after, |line| line.right(px(0.0)))" in strip
assert ".h(px(1.0))" not in strip

# The gesture is decided from the pointer against the rows each surface painted. A hover flag cannot
# do it: `on_hover` is not delivered while a button is held, which is the state a drag is in — the
# reader saw a drop that reordered with no line to promise it.
assert "fn update_tab_drag_at(" in text, "the drag must be promoted and placed in one call"
assert "this.update_tab_drag_at(event, true, cx)" in text
assert "this.update_tab_drag_at(event, false, cx)" in text

# The line and the move are two views of **one** answer, computed when the pointer moves and stored on
# the drag. The release commits that answer and consults no geometry — which is what killed the
# "the line showed the right gap and the drop did nothing" report: the commit used to re-read a row
# record that is rebuilt every frame.
assert "fn finish_tab_drag(" in text, "the release commits the stored gap"
assert text.count("this.finish_tab_drag(cx)") >= 3, (
    "the row, the surface and the window all end the same gesture"
)
assert "fn tab_drop_at(" not in text, "the release must not re-read the rows"
assert "set_tab_drag_hover" not in text, "hover must not target the drop"

# The geometry: every gap reachable, one marker per gap, the index taken from the model rather than
# the slice.
assert "pub fn tab_gap_for_point(" in tabs
assert "pub fn tab_gap_marker(" in tabs
assert "pub fn tab_drop_target_index(" in tabs
assert "pub index: usize," in tabs, (
    "the vertical list is filtered, so a row must carry its own index in the vault list"
)
for test in (
    "every_gap_of_a_column_is_reachable_including_both_ends",
    "a_strip_decides_by_the_pointer_x",
    "every_gap_is_painted_once_and_only_by_the_row_it_precedes",
    "a_filtered_list_still_marks_and_drops_at_the_model_index",
    "the_drop_index_accounts_for_the_removal",
):
    assert test in tabs, test

# One order, two surfaces. Both loops read the vault list and there is one drop path, so a reorder
# made in either surface is what the other draws on the next frame — there is nothing to invalidate
# because nothing else holds a copy. A second order, or a second drop path, breaks that silently.
for name in ("render_vertical_tabs", "render_tabbar"):
    assert "for tab in self.vault.tabs.clone()" in body(name), (
        name + " draws its own order instead of the vault list"
    )
window = Path("crates/app/src/ui/window/mod.rs").read_text()
assert window.count("self.vault.move_tab(") == 1, (
    "a second reorder path can disagree with the surface the reader dragged in"
)
model = Path("crates/app/src/models/vault_model.rs").read_text()
assert "fn move_tab_in(" in model, "the move is not the one pure function both surfaces reach"
assert "fn a_reorder_moves_the_one_list_both_tab_surfaces_draw()" in model
PY98D'

check "Iteration 98 the launch hint is one line in every catalog" bash -c 'python3 -S - <<"PY98E"
from pathlib import Path
import json

hint = "Choose a command. The note changes only after you review and press Apply."
plugins = Path("crates/app/src/ui/window/plugins.rs").read_text()
call = "tr(\"" + hint + "\")"
assert call in plugins, "the hint is not drawn through the catalog"

# The bound is a promise, not a hope: the div cannot wrap, so the length is what decides whether the
# command cards below keep their room.
start = plugins.index(call)
before = plugins[start - 400 : start]
assert ".whitespace_nowrap()" in before, "a nowrap div cannot grow the column it is in"
assert ".overflow_hidden()" in before

assert len(hint) <= 80, "the source sentence is " + str(len(hint)) + " characters"
for path in sorted(Path("crates/app/assets/locales").glob("*.json")):
    catalog = json.loads(path.read_text())
    assert hint in catalog, path.name + " does not translate the hint"
    text = catalog[hint]
    assert len(text) <= 80, path.name + " draws a " + str(len(text)) + " character hint: " + text
    assert "\n" not in text, path.name + " hint carries a line break"

i18n = Path("crates/app/src/i18n/mod.rs").read_text()
assert "fn the_plugin_launch_hint_fits_one_line_in_every_catalog()" in i18n, (
    "a catalog added later is not checked by this guard"
)
PY98E'

check "Iteration 98 a comment is hidden and a formula keeps its markers hidden" bash -c 'python3 -S - <<"PY98F"
from pathlib import Path

builder = Path("crates/core/src/display_map/builder.rs").read_text()
assert "fn project_comment(" in builder
assert "fn project_math(" in builder

start = builder.index("fn project_comment(")
comment = builder[start : builder.index("\nfn project_math(", start)]
assert "starts_with(\"%%\")" in comment
assert "VisualRun::Hidden {" in comment, "a remark is invisible until the caret touches it"

start = builder.index("fn project_math(")
math = builder[start : builder.index("\nfn project_delimited(", start)]
assert "starts_with(\"$$\")" in math, "block math keeps its own delimiter"
assert "content.starts_with(char::is_whitespace)" in math, (
    "a dollar with a space beside it is currency, not a formula"
)
assert "TextStyleId::Math" in math

model = Path("crates/core/src/display_map/model.rs").read_text()
assert "\n    Math,\n" in model, "a formula is its own style, not a code span"

# The scanner has to stop at both openers, or a run swallows them and neither projection is reached.
special = builder[builder.index("fn next_special(") :]
special = special[: special.index("\n}")]
for needle in ("\"%%\"", "\"$\""):
    assert needle in special, "next_special never stops at " + needle

# The caret needs the whole construct, or a click inside a formula lands on half of it.
end = builder[builder.index("fn construct_end_at(") :]
end = end[: end.index("\n}")]
assert "starts_with(\"%%\")" in end
assert "starts_with(\"$$\")" in end

golden = Path("crates/core/tests/display_map_golden.rs").read_text()
for test in (
    "a_comment_is_hidden_until_the_caret_touches_it",
    "a_formula_hides_its_dollars_and_styles_its_body",
    "a_dollar_sign_that_is_not_math_stays_text",
):
    assert test in golden, test
PY98F'

check "Iteration 98 the follow control is a crosshair" bash -c 'python3 -S - <<"PY98G"
from pathlib import Path

svg = Path("crates/app/assets/icons/follow-active.svg").read_text()
assert "<svg" in svg and "viewBox=\"0 0 24 24\"" in svg
assert svg.count("<circle") >= 2, "a crosshair is a ring and a centre dot"
assert svg.count("<path") >= 4, "and four ticks, one per direction"
assert svg != Path("crates/app/assets/icons/focus-expand.svg").read_text(), (
    "a second name for the expand glyph is the defect, not the fix"
)

icons = Path("crates/app/src/ui/icons.rs").read_text()
assert "pub const FOLLOW_ACTIVE: &str = \"icons/follow-active.svg\";" in icons
assert "\n    FOLLOW_ACTIVE,\n" in icons, "an icon outside the whitelist is not served"

assets = Path("crates/app/src/assets.rs").read_text()
assert "\"icons/follow-active.svg\" =>" in assets

window = Path("crates/app/src/ui/window/mod.rs").read_text()
start = window.index("fn sidebar_follow_button(")
button = window[start : window.index("\n    fn ", start)]
assert "icons::FOLLOW_ACTIVE," in button, "the control still borrows the wrong glyph"
assert "icons::FOCUS_EXPAND," not in button
PY98G'

check "Iteration 98 the speaker goes back to the plan it is reading" bash -c 'python3 -S - <<"PY98H"
from pathlib import Path

read_aloud = Path("crates/app/src/ui/window/read_aloud.rs").read_text()
start = read_aloud.index("fn rail_read_aloud_button(")
rail = read_aloud[start : read_aloud.index("\n    fn ", start)]
assert "this.read_aloud_session_active()" in rail, (
    "with a live plan the icon is a way back, not a switch over the note on screen"
)
assert "this.follow_read_aloud_position(window, cx)" in rail
assert "this.toggle_read_aloud_panel(cx)" in rail, "with no plan there is nothing to go back to"

# The way back shows the player even when it was minimised: the open flag is the whole of that state.
start = read_aloud.index("fn follow_read_aloud_position(")
follow = read_aloud[start : read_aloud.index("\n    fn ", start)]
assert "self.read_aloud_panel_open = true;" in follow, "a minimised player stays minimised"
assert "self.reveal_spoken_document()" in follow
PY98H'

check "Iteration 98 no label is a bare literal and the notice debt cannot grow" bash -c 'python3 -S - <<"PY98I"
from pathlib import Path
import re

# Two literals stay literals on purpose: a product name and a protocol acronym are not translated.
ALLOWED = {"InkVault", "PROXY"}
bad = []
for path in sorted(Path("crates/app/src").rglob("*.rs")):
    text = path.read_text()
    for match in re.finditer(r"\.child\(\"([^\"\\\\]*)\"\)", text):
        literal = match.group(1)
        if literal in ALLOWED or not any(character.isalpha() for character in literal):
            continue
        bad.append(str(path) + ": " + literal)
    for _ in re.finditer(r"show_notice\(\"", text):
        bad.append(str(path) + ": a notice that never reaches the catalog")
assert not bad, "these labels are drawn in English in every language: " + ", ".join(bad[:10])

# What is left, and why it is not a label: a notice built with `format!` carries a value, so it needs
# a translated *template* and a placeholder contract rather than a wrapper. There are thirty-four of
# them (iteration 98 report, "not done"), and the number is a ceiling rather than a count: adding a
# new one fails here, translating one only lowers it. A ratchet, because a claim that the interface
# is translated would be false while they exist, and a guard that quietly allowed more would make the
# claim weaker every iteration.
FORMAT_NOTICES = 34
count = sum(
    path.read_text().count("show_notice(format!")
    for path in Path("crates/app/src").rglob("*.rs")
)
assert count <= FORMAT_NOTICES, (
    str(count) + " notices are built with format! and never reach the catalog, up from "
    + str(FORMAT_NOTICES)
)
PY98I'

check "Iteration 98 the context menu is measured, not estimated" bash -c 'python3 -S - <<"PY98M"
from pathlib import Path

overlays = Path("crates/app/src/ui/window/overlays.rs").read_text()
start = overlays.index("fn render_context_menu(")
menu = overlays[start : overlays.index("\n    pub(super) fn ", start)]

# The panel is placed by the anchored element of gpui: it measures the panel during prepaint and keeps
# it inside the window, flipping it above the pointer when there is no room below.
assert "anchored()" in menu
assert ".position(menu.position)" in menu
assert "anchor(Corner::TopRight)" in menu, (
    "the document menu hangs from the top bar by its right edge, under the button that opened it"
)
assert ".child(anchor_position.child(panel))" in menu, (
    "the panel must be the anchored child, or nothing measures it"
)
panel_start = menu.index("let mut panel = div()")
assert ".absolute()" not in menu[panel_start : panel_start + 300], (
    "an absolute panel positions itself and ignores the anchor"
)

# The reader photographed a menu whose last row was cut off. The cause was a height written per arm:
# the tree menu grew two rows in this iteration and the constant did not, so the panel was clamped as
# if it were shorter than it is. A measurement cannot go stale; a number beside a row count can.
assert "estimated_height" not in menu, (
    "the menu must not carry a hand-written height; the tooltip overlay has its own and is not this"
)

# The one case an anchor cannot fix: a panel taller than the window. It is capped so the last row stays
# reachable by scrolling rather than painted outside the frame.
assert ".max_h(px(tallest))" in menu
PY98M'

check "Iteration 98 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY98J"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0193-iteration-98-the-viewport-remembers-its-top-offset.md",
    "0194-iteration-98-a-collapsed-wikilink-reads-as-its-name.md",
    "0195-iteration-98-the-vertical-tab-strip-drops-on-a-line.md",
    "0196-iteration-98-a-comment-is-hidden-and-a-formula-keeps-its-markers-hidden.md",
    "0197-iteration-98-the-launch-hint-is-bounded-by-the-catalog.md",
    "0198-iteration-98-the-context-menu-is-measured-not-estimated.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-27" in text, name
    assert name in index, name + " is not indexed"
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 98 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-98-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-98-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(193, 199):
    assert "ADR-0%d" % number in report, number
PY98J'

# --- Iteration 100: the encrypted vault answers the keyboard -----------------------------------
#
# The two encrypted-vault dialogs live inside the workspace entity, and gpui matches the keymap
# *before* it dispatches a `KeyDown`. So `Cmd+V` in the passphrase prompt is not a key event the
# dialog can see: it arrives as the `Paste` action, dispatched on the workspace, and the handler
# that used to paste into the note behind the dialog is the one that runs. This guard is that
# ordering: every action that would read or write the note asks the modal predicate first, and the
# prompt takes the clipboard itself.
check "Iteration 100 a modal vault dialog owns the clipboard and the note behind it takes nothing" bash -c 'python3 -S - <<"PY100A"
import re
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
dialog = Path("crates/app/src/ui/window/encrypted_ui.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(name):
    start = window.index("    fn " + name + "(")
    end = window.index("\n    fn ", start + 10)
    return flat(window[start:end])


# One question, asked by every action that could touch the note behind a dialog.
assert (
    "pub(super) fn encrypted_dialog_owns_keyboard(&self) -> bool { self.unlock_prompt.is_some() || self.move_picker.is_some() }"
    in flat(dialog)
), "the modal predicate no longer covers both dialogs"

# Paste is the one chord the prompt accepts: a password manager fills the field, not the note.
paste = body("on_paste")
assert (
    "if self.unlock_prompt.is_some() { let text = cx.read_from_clipboard().and_then(|item| item.text());"
    in paste
), "paste no longer routes the clipboard to the passphrase prompt"
assert "self.paste_into_unlock_prompt(&text, cx);" in paste, "paste reads the clipboard but never delivers it"
assert paste.index("paste_into_unlock_prompt") < paste.index("paste_rename_clipboard"), (
    "the prompt must be asked before any other field of the shell"
)

# Copy, cut, undo and select-all: refused or rerouted, never the note behind the dialog.
assert (
    "if self.encrypted_dialog_owns_keyboard() { return; } let changed = if self.rename_edit.is_some()"
    in body("on_copy")
), "copy reaches the note behind a modal dialog"
assert (
    "if self.encrypted_dialog_owns_keyboard() { return; } let changed = if self.rename_edit.is_some()"
    in body("on_cut")
), "cut reaches the note behind a modal dialog"
assert (
    "if self.unlock_prompt.is_some() { self.select_all_in_unlock_prompt(cx); return; }"
    in body("on_select_all")
), "select-all reaches the note behind the passphrase prompt"
assert (
    "if self.encrypted_dialog_owns_keyboard() { return; } if self.search_accepts_platform_input()"
    in body("on_undo")
), "undo reaches the note behind a modal dialog"
assert (
    "&& !self.encrypted_dialog_owns_keyboard()" in body("formatting_targets_editor")
), "a Markdown chord still formats the note behind the dialog"
PY100A'

# Lock is a domain command, not a screen transition (handbook §7.3): refuse while the in-memory
# copy is the only one, flush the encrypted session, join the watcher that holds the decrypted
# handle, and only then let the window go. The order is the whole point, so it is asserted as an
# order rather than as a set of statements that merely exist.
check "Iteration 100 Lock flushes the vault and stops its watcher before the container is released" bash -c 'python3 -S - <<"PY100B"
import re
from pathlib import Path

source = Path("crates/app/src/ui/window/encrypted_ui.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


start = source.index("    pub(super) fn lock_vault(")
end = source.index("\n    pub(super) fn on_lock_vault(", start)
lock = flat(source[start:end])

assert "if !self.is_encrypted() { self.show_notice(" in lock, "Lock no longer refuses a plain vault"
assert (
    lock.index("find(|document| !matches!(document.disk.save_state, SaveState::Clean))")
    < lock.index("self.flush_encrypted_state();")
), "a dirty or conflicted document is flushed instead of refused"
assert (
    lock.index("self.flush_encrypted_state();") < lock.index("service.stop(true)")
), "the watcher is stopped before the encrypted session is flushed"
assert (
    lock.index("service.stop(true)") < lock.index("window.replace_root")
), "the window is replaced before the watcher is joined"
assert "self.watcher_service.as_mut()" in lock, "the watcher is not joined at all"

flush_start = source.index("    fn flush_encrypted_state(&mut self)")
flush_end = source.index("\n    /// Lock the encrypted vault", flush_start)
flush = flat(source[flush_start:flush_end])
assert (
    ".put_private_state(\"session\", \"vault\", &session)" in flush
), "the session no longer reaches the encrypted private state"
assert (
    ".put_private_state(\"vault\", \"decorations\", &decorations)" in flush
), "the decorations no longer reach the encrypted private state"
assert (
    flush.index("put_private_state(\"session\"") < flush.index("self.index_writer.flush()")
), "the index is flushed before the session is written"
PY100B'

# A native path chosen by the system picker names a ciphertext directory in an encrypted vault, so
# Move asks the tree instead — and both pickers commit through one function, or the plain and
# encrypted paths can drift apart in validation while looking like two implementations of one idea.
check "Iteration 100 the encrypted Move asks the tree and both pickers commit through one function" bash -c 'python3 -S - <<"PY100D"
import re
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
dialog = Path("crates/app/src/ui/window/encrypted_ui.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(name):
    start = window.index("    fn " + name + "(")
    end = window.index("\n    fn ", start + 10)
    return flat(window[start:end])


move_body = body("begin_move")
assert (
    "if self.vault.storage.kind() == VaultStorageKind::CryptomatorV8 {" in move_body
), "Move no longer branches on the storage kind"
assert "self.begin_logical_move(file_id, cx);" in move_body, (
    "Move in an encrypted vault no longer opens the logical picker"
)
assert move_body.index("self.begin_logical_move(file_id, cx);") < move_body.index(
    "cx.prompt_for_paths("
), "the system picker must never open for an encrypted vault"
assert (
    "self.finish_move_to_folder(file_id, destination);" in body("finish_move_destination")
), "the native picker no longer commits through the shared function"
assert (
    "self.finish_move_to_folder(picker.file_id, picker.destination);" in flat(dialog)
), "the logical picker no longer commits through the shared function"
assert (
    ".filter(|node| matches!(&node.kind, VaultNodeKind::Folder))" in flat(dialog)
), "the picker no longer lists the folders of the decrypted tree"
assert (
    "path_is_within(folder, &source)" in flat(dialog)
), "the picker no longer refuses a move into itself or a descendant"
PY100D'

check "Iteration 100 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY100C"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0203-iteration-100-the-passphrase-prompt-owns-the-clipboard-and-not-the-note.md",
    "0204-iteration-100-the-vendored-provider-is-a-path-dependency-and-scryptcostparam-is-n.md",
    "0205-iteration-100-an-encrypted-move-asks-the-tree-not-the-system-picker.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-27" in text, name
    assert name in index, name + " is not indexed"
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 100 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-100-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-100-report.md")
assert "- Status:" in report or "**Status:" in report, "the report does not state a verdict"
for number in range(203, 206):
    assert "ADR-0%d" % number in report, number
PY100C'

# --- Iteration 101: the landing wizard, the caret, and who owns the keyboard --------------------
#
# Eight field reports, and five of them share one cause: a surface that is *above* another one but
# does not know it. The wizard was laid out inside a zero-width slot, the caret was painted as a
# glyph, the find bar kept the keyboard under the palette, the correction popup kept `Escape` over
# the lightbox, and a dirty note skipped the Git prompt. Each guard below pins the shape that
# removed the cause rather than the symptom, so the next surface that forgets to ask is a failure
# here instead of a fresh report.

# The wizard is modal over the whole window, and its footer is the one item that cannot be taken
# away from it. The root being window-sized is not cosmetic: `modal_backdrop` is `absolute +
# size_full`, so a root with no size made the backdrop cover nothing — which was simultaneously
# "centred in a zero-width box", "Create is off the bottom", "Choose cannot be pressed" and "the
# landing rows are still live under the dialog". One cause, four reports.
check "Iteration 101 the create-protected-vault wizard is a window-sized modal with a footer that cannot leave" bash -c 'python3 -S - <<"PY101A"
import re
from pathlib import Path

landing = Path("crates/app/src/ui/window/landing.rs").read_text(encoding="utf-8")
dialog = Path("crates/app/src/ui/window/encrypted_ui.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


wizard = body(landing, "render_create_encrypted")

# 1k: the field selects the folder the `.inkvault` container is created *in*, while the ordinary
# vault flow selects a folder itself. The copy must name it as the parent, in one line, without
# explaining the child folder or promising what has not happened yet.
assert (
    "\"Parent folder \u2014 the protected .inkvault vault is created inside it.\"" in wizard
), "the copy above the folder no longer says the folder is the parent of a protected vault"
assert "Nothing is written until you press Create." not in wizard, (
    "the dropped second sentence is back above the folder"
)
assert "InkVault creates a Name.inkvault folder here" not in landing, (
    "the old child-folder description is back"
)

# 1a / 1d: the root is the window, so the backdrop covers it and `.occlude()` means something.
assert (
    "div() .id(\"create-protected-vault-root\") .absolute() .top_0() .left_0() .size_full()"
    in wizard
), "the wizard root is not a window-sized overlay: the backdrop has no box to cover or occlude"
assert ".child(modal_backdrop().child(panel))" in wizard, "the backdrop no longer wraps the panel"
assert ".occlude()" in body(dialog, "modal_backdrop"), (
    "the backdrop no longer occludes the landing rows behind it"
)

# 1a / 1b: the panel is bounded by the window and the body is the only shrinkable item. `flex_1`
# would be `flex-basis: 0`, and against an auto-height panel that collapses the form to nothing.
assert ".max_h(DefiniteLength::Fraction(0.92))" in wizard, "the panel is not bounded by the window"
assert ".id(\"create-protected-vault-body\") .flex_auto() .min_h(px(0.0))" in wizard, (
    "the scrolling body is not an auto-basis, shrinkable item: the panel either overflows or collapses"
)
assert ".overflow_y_scroll()" in wizard, "the body does not scroll"

# 1c: the footer is last, and cannot be shrunk by the body above it.
assert wizard.index(".child(body)") < wizard.index(".child(footer)"), (
    "the footer is not the last item of the panel"
)
assert ".flex() .flex_none() .justify_end()" in wizard, "the footer can be shrunk by the body"
assert (
    "\"create-vault-create\", if busy { tr(\"Creating…\") } else { tr(\"Create\") }, ready, !busy,"
    in wizard
), "Create is not pressable while the form is idle, so a half-filled form cannot say what is missing"

# 1a: the wizard is the last child of the landing root, so it paints above the vault menu too.
assert landing.index(".child(self.render_create_encrypted(cx))") > landing.index(
    ".child(vault_context_menu)"
), "the wizard no longer paints above the vault menu"
PY101A'

# A caret is a quad, not a glyph (ADR-0177, extended to the last two fields). The glyph form carried
# an advance width and an ink width of its own, which is the couple of pixels the reader saw the text
# move by (item 3); the palette and the wizard were the two fields still painting it.
check "Iteration 101 a caret is a zero-width quad in every field and no field paints a caret glyph" bash -c 'python3 -S - <<"PY101B"
from pathlib import Path

root = Path("crates/app/src")
helpers = (root / "ui/window/chrome_helpers.rs").read_text(encoding="utf-8")

assert "pub(super) fn caret_slot(" in helpers, "the one caret helper is gone"
start = helpers.index("pub(super) fn caret_slot(")
slot = helpers[start : helpers.index("\n}\n", start)]
assert ".w(px(0.0))" in slot, "the caret slot takes layout space again"
assert ".w(px(1.0))" in slot and ".bg(TEXT)" in slot, "the caret is no longer a one-pixel bar"

# One call per field, and the count is pinned so a field that goes back to its own caret fails here.
fields = {
    "ui/window/mod.rs": 4,      # spotlight, global search, filter fields, vault switcher
    "ui/window/find.rs": 1,
    "ui/window/settings.rs": 1,
    "ui/window/landing.rs": 1,  # the create-protected-vault wizard
}
for name, expected in fields.items():
    text = (root / name).read_text(encoding="utf-8")
    assert text.count("caret_slot(") == expected, name + ": a field paints its caret some other way"
    for line in text.splitlines():
        if "\u258f" in line:
            assert line.lstrip().startswith("//"), (
                name + ": the caret glyph is painted again: " + line.strip()
            )

# A masked line paints one three-byte `•` per character, so its caret offset is a byte offset into
# the mask, and the split never slices through a glyph. Returning the character count was the
# iteration-101 panic (the split asked for byte 1, inside the first three-byte bullet).
landing = (root / "ui/window/landing.rs").read_text(encoding="utf-8")
assert "const MASKED_GLYPH: &str = \"\u2022\";" in landing, "the mask glyph is not one constant"
assert "MASKED_GLYPH.repeat(password_len)" in landing, "the password mask no longer uses the constant"
assert "chars().count() * MASKED_GLYPH.len()" in landing, (
    "the masked caret is measured in characters again, and the render slices bytes"
)
assert "while !value.is_char_boundary(caret)" in landing, (
    "a caret off a character boundary slices through a glyph again"
)
PY101B'

# The palette is the topmost surface whenever it is open, so the find bar behind it takes nothing:
# not the typing, not the arrows, not `Enter`. The rule is one predicate, and both the key routing
# and the platform text input ask it.
check "Iteration 101 the palette owns the keyboard over the in-file find bar" bash -c 'python3 -S - <<"PY101C"
import re
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
find = Path("crates/app/src/ui/window/find.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


assert (
    "self.find.open && self.find.input_focused && self.search.mode != SearchMode::Spotlight"
    in body(find, "find_accepts_platform_input")
), "the find bar no longer stands down while the palette is open"
assert "self.search_captures_keyboard()" in body(window, "search_accepts_platform_input"), (
    "the palette is asked for a focus flag it never sets, which is what handed the keys to the find bar"
)
assert (
    "if self.find_accepts_platform_input() { self.handle_find_key(event, cx);"
    in body(window, "on_key_down")
), "the find bar takes keys without asking whether it owns the keyboard"
assert "self.find.open && self.find.input_focused" not in window, (
    "a second copy of the find bar focus rule is back; ask find_accepts_platform_input"
)
assert "let focused = self.find_accepts_platform_input() && self.find.field == field;" in flat(find), (
    "the find caret no longer follows the same answer the routing does"
)
PY101C'

# One predicate names every surface that sits above the editor, and the correction popup asks it
# before `Escape`. gpui matches a keymap binding before it dispatches `KeyDown`, so a key context
# that stays armed over an overlay takes the key away from that overlay: the palette was the first
# report (iteration 81) and the lightbox the second (item 7).
check "Iteration 101 one predicate names the surface above the editor and the correction popup asks it" bash -c 'python3 -S - <<"PY101D"
import re
from pathlib import Path

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
spelling = Path("crates/app/src/ui/window/spelling.rs").read_text(encoding="utf-8")
popup = Path("crates/app/src/spelling/popup_state.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


overlay = body(window, "overlay_owns_keyboard")
for member in (
    "self.encrypted_dialog_owns_keyboard()",
    "self.image_viewer.is_some()",
    "self.pending_git_rename.is_some()",
    "self.context_menu.is_some()",
    "self.settings_open",
    "self.vault_switcher_open",
    "self.rename_edit.is_some()",
    "self.search_captures_keyboard()",
    "self.find_accepts_platform_input()",
    "self.active_filter_target().is_some()",
):
    assert member in overlay, "the overlay predicate forgot a surface above the editor: " + member

armed = body(spelling, "spelling_keys_armed")
assert "if self.overlay_owns_keyboard() { return false; } if self.active_plan().is_some()" in armed, (
    "the correction popup arms its key context over an overlay again, so Escape cannot reach it"
)

# The dismissed word is the plan word: one rule for the run, shared by the dismissal and the
# completed-form boundary (item 5). Whitespace splitting named `(teh` where the plan named `teh`.
assert "word_run_ending_at(source, boundary)" in body(popup, "dismiss_boundary"), (
    "the boundary dismissal went back to its own idea of a word"
)
run_at = body(popup, "word_run_at")
assert "word_run_ending_at(source, caret)" in run_at, "the dismissal stopped sharing the word rule"
assert "is_whitespace" not in run_at, "the dismissal is splitting on whitespace again"
assert "if run.end != caret {" in run_at, (
    "the run grows across separators again, gluing `ab ,cd` into one word no plan asks about"
)
PY101D'

# A note with uncommitted changes is the one rename that has work worth carrying, and it used to be
# the one Git never got to carry. It is offered the Git path, and the path commits the note first
# because `git mv` refuses a dirty path.
check "Iteration 101 a note with uncommitted changes is offered the Git rename and the commit comes first" bash -c 'python3 -S - <<"PY101E"
import re
from pathlib import Path

command = Path("crates/app/src/git/command.rs").read_text(encoding="utf-8")
git_ui = Path("crates/app/src/ui/window/git.rs").read_text(encoding="utf-8")
window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


assert "matches!(self, Self::Preserved | Self::Dirty)" in body(command, "preserves_history"), (
    "a dirty path is skipped before the prompt again, which is the report"
)
assert "matches!(self, Self::Dirty)" in body(command, "commits_before_move"), (
    "only a dirty path needs the commit, and the predicate no longer says so"
)
rename = body(command, "rename_file_with_commit")
assert "if !history.preserves_history() {" in rename, "the plain-rename fallback lost its condition"
assert "if history.commits_before_move() {" in rename, "the rename never commits the current content"
assert rename.index("commit_file(root, from, &message)") < rename.index(
    "\"mv\", \"--\""
), "the move happens before the commit, so git mv refuses the dirty path"
# Both fallback branches carry the whole construct with its context: `GitFailed` is returned from
# two places (a failed commit and a failed `git mv`), and an existence check would survive the loss
# of either one.
commit_branch = rename[
    rename.index("if let Err(detail) = commit_file(root, from, &message) {") : rename.index(
        "args([\"mv\", \"--\"])"
    )
]
assert "return Ok(RenameOutcome::Plain { reason: PlainRenameReason::GitFailed, detail, });" in commit_branch, (
    "a failed commit no longer falls back to the on-disk rename (ADR-0117)"
)
move_branch = rename[rename.index("let detail = stderr_message(&moved);") :]
assert "return Ok(RenameOutcome::Plain { reason: PlainRenameReason::GitFailed, detail, });" in move_branch, (
    "a failed git mv no longer falls back to the on-disk rename (ADR-0117)"
)

assert "history.commits_before_move()" in flat(git_ui), "the prompt does not ask what the move will do"
assert "pending.commits_first = commits_first;" in flat(git_ui), (
    "the prompt state is not told that the move commits first"
)
assert "commits_first: false," in flat(window), "the pending decision has no default for the new field"

# A rename commit names its destination and nothing else: the history row is one line, and the old
# path is already the parent commit. The prompt says what the two buttons do in one short line
# instead of explaining Git to the reader (iteration 101 amendment, ADR-0214).
assert "commit.arg(format!(\"Rename > {to}\"));" in rename, (
    "the rename commit names both paths again, and the history row grows"
)
assert "format!(\"Rename {from} to {to}\")" not in command, "the old two-path rename subject is back"
assert "tr(\"This note has uncommitted changes\")" in flat(git_ui), (
    "the dirty prompt title is long again"
)
assert "tr(\"Changes are saved first, then Git records the rename.\")" in flat(git_ui), (
    "the dirty prompt no longer says the one thing the reader needs"
)
assert "tr(\"Git records the rename in the file history.\")" in flat(git_ui), (
    "the clean prompt lost its one-line explanation"
)
for stale in (
    "A plain filesystem rename can make the existing history harder to follow",
    "Renaming with Git commits the note",
):
    assert stale not in git_ui, "the long prompt copy is back: " + stale
PY101E'

# The link-to-annotation rewrite is a branch behind one constant and the constant is off (item 4).
# The rules that exist only to serve the rewrite live inside the same branch, so no position of the
# switch can leave a document pointing at a definition that was deleted.
check "Iteration 101 the link annotation branch is off behind one constant and its appendix rule is generated" bash -c 'python3 -S - <<"PY101F"
import re
from pathlib import Path

cleanup = Path("crates/markdown-cleanup/src/lib.rs").read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


assert "pub const LINK_ANNOTATIONS_ENABLED: bool = false;" in cleanup, (
    "the switch is on, or it stopped being one constant"
)
assert "cleanup_with(source, mode, LINK_ANNOTATIONS_ENABLED)" in body(cleanup, "cleanup"), (
    "the production path no longer passes the switch, so the branch and production can drift"
)
run = body(cleanup, "cleanup_with")
assert "if annotations_enabled && !is_generated_annotation_line(source, range.start)" in run, (
    "the inline rewrite is outside the switch"
)
assert "if annotations_enabled { collect_reference_definition_deletions(" in run, (
    "a reference definition is deleted on a pass that cannot rewrite the link pointing at it"
)

# The appendix is generated text and starts with a thematic break (item 4a).
assert "const APPENDIX_RULE: &str = \"---\\n\\n\";" in cleanup, "the appendix rule is gone"
appendix = body(cleanup, "links_appendix")
assert appendix.index("APPENDIX_RULE") < appendix.index("\"Links:\""), (
    "the rule is written after the heading instead of before it"
)
PY101F'

# The vendored provider is a path dependency outside the workspace, so nothing stops a rebase from
# dropping a local patch silently. The register in UPSTREAM.md and the markers in the files are two
# halves of one answer, and this guard is what makes them one answer.
check "Iteration 101 the vendored provider patch register matches the markers in its files" bash -c 'python3 -S - <<"PY101G"
import re
from pathlib import Path

vendor = Path("vendor/oxcrypt-core")
upstream = (vendor / "UPSTREAM.md").read_text(encoding="utf-8")

rows = re.findall(r"^\| (\d+) \| `([^`]+)` \| (.+?) \|", upstream, re.M)
assert len(rows) >= 4, "the patch register lost its rows"

registered = {}
for number, site, marker in rows:
    found = re.findall(r"INKVAULT-PATCH\((\d+)\)", marker)
    if not found:
        continue
    assert found == [number], "row " + number + " names marker " + repr(found)
    registered[number] = site

assert "4" in registered, "the dead-code patch this iteration added is not registered"
assert any(site == "LICENSE" and not re.findall(r"INKVAULT-PATCH", marker) for _, site, marker in rows), (
    "the copied LICENSE row is missing"
)

for number, site in registered.items():
    text = (vendor / site).read_text(encoding="utf-8")
    assert "INKVAULT-PATCH(" + number + ")" in text, (
        site + " carries no marker for patch " + number + ", so a rebase cannot find it"
    )

marked = set()
for path in vendor.rglob("*"):
    if path.is_file() and path.suffix in (".rs", ".toml"):
        marked |= set(re.findall(r"INKVAULT-PATCH\((\d+)\)", path.read_text(encoding="utf-8")))
assert marked == set(registered), (
    "a marker exists that the register does not list: " + repr(sorted(marked))
)

password = (vendor / "src/vault/password.rs").read_text(encoding="utf-8")
assert password.count("#[cfg_attr(not(feature = \"async\"), allow(dead_code))]") == 2, (
    "the dead-code patch is not the conditional one, or it is gone"
)
assert "#[allow(dead_code)]\n    pub(crate) master_key" not in password, (
    "the conditional attribute became a bare allow, which hides the warning in the async build too"
)
PY101G'

check "Iteration 101 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY101H"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0206-iteration-101-the-wizard-is-a-window-sized-modal-and-create-can-say-what-is-missing.md",
    "0207-iteration-101-a-link-annotation-is-a-branch-behind-one-constant.md",
    "0208-iteration-101-a-caret-is-a-quad-in-every-field.md",
    "0209-iteration-101-one-predicate-names-the-surface-that-owns-the-keyboard.md",
    "0210-iteration-101-a-dirty-note-commits-before-it-moves.md",
    "0211-iteration-101-the-dismissed-word-is-the-word-the-plan-names.md",
    "0212-iteration-101-the-vendored-provider-carries-a-patch-register.md",
    "0213-iteration-101-correction-a-masked-caret-is-a-byte-offset-into-the-mask.md",
    "0214-iteration-101-correction-a-rename-names-its-destination.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-28" in text, name
    assert name in index, name + " is not indexed"
    assert "## Decision" in text and "## Consequences" in text, name
assert "## Iteration 101 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-101-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-101-report.md")
assert "## Status" in report, "the report has no Status section"
assert any(verdict in report for verdict in ("**SUCCESS**", "**PARTIAL**", "**BLOCKED**")), (
    "the report does not state a verdict"
)
for number in range(206, 215):
    assert "ADR-0%d" % number in report, number
PY101H'

# Iteration 103 (ADR-0217..0220). The four guards below are the iteration behaviour: the
# table cell that owns the caret, the anchor that resolves through a slug, the one version
# string, and the inline formula painted over its own span. The fifth is the bundling guard
# every iteration carries.

check "Iteration 103 a table row has no layout of its own so the cell owns the caret" bash -c 'python3 -S - <<"PY103A"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


window = read("crates/app/src/ui/window/mod.rs")
hit = read("crates/core/src/display_map/hit_test.rs")
block = read("crates/app/src/ui/editor_block.rs")
render = read("crates/app/src/ui/window/editor_render.rs")
pointer = read("crates/app/src/ui/window/editor_pointer.rs")
table_layout = read("crates/app/src/ui/window/table_layout.rs")

# The mapping that can answer an empty cell, and the clamp that keeps a click in the cell it hit.
assert "pub fn cell_visible_byte_to_source(" in hit, "the cell-aware mapping is gone"
assert "pub fn clamp_source_to_span(" in hit, "the span clamp is gone"
assert "pub fn visible_byte_to_source_in_span(" in hit, "the span mapper is gone"

flat_block = flat(block)
assert "pub caret_source: Option<SourceOffset>," in block, "the caret source byte is gone"
assert (
    "let caret_source = decorations .caret .filter(|caret| caret.0 >= block.source.start.0 "
    "&& caret.0 <= block.source.end.0);" in flat_block
), "the caret source byte is no longer filtered to this block"
assert "caret_byte = Some(cell.visible.start + local);" in flat_block, (
    "a table cell no longer claims the caret, so an empty cell answers the cell before it"
)

assert "const TABLE_ADD_COLUMN_GUTTER: f32 = 16.0;" in window, "the column gutter is gone"
assert "const TABLE_ADD_ROW_BAND: f32 = 12.0;" in window, "the add-row band is gone"
flat_render = flat(render)
assert "let table_width = table_border_box_width(readable_width, gutter);" in flat_render, (
    "the table is not narrowed by its own gutter"
)
assert (
    "pub(super) fn table_border_box_width(readable_width: f32, gutter: f32) -> f32 {" in table_layout
), "the border-box width helper is gone"
assert "(readable_width - gutter).max(1.0)" in table_layout, (
    "the gutter is not spent outside the border box"
)
assert ".w(px(table_width))" in flat_render, "the table row is not the narrowed width"
assert (
    "div() .relative() .w_full() .group(row_hover.clone()) .child(frame) .child(" in flat_render
), "the add-column control is not a sibling of the table border box"
assert "\"table-add-row-{}-{index}\"" in flat_render, "the add-row band is gone"
assert "caret_layout .caret_position_for_index(index)" in flat_render, (
    "the caret in a table cell is not painted from the cell that owns it"
)
# `TextLayout::len` unwraps the shaped inner, which is `None` until the cell has been prepainted, so
# the clamp has to be read inside the paint closure. Reading it while the element is built panicked
# the whole window the first time the caret entered a table cell (iteration 103, item 1b).
assert "let index = index.min(caret_layout.len());" in flat_render, (
    "the caret index is no longer clamped inside the paint closure"
)
assert flat_render.count("caret_layout.len()") == 1, (
    "the caret index is clamped somewhere other than the paint closure, which panics before prepaint"
)
assert "fn pointer_cell_source_offset(" in pointer, "the pointer cell clamp is gone"
assert "pointer_cell_source_offset(mapped, cell)" in flat(pointer), (
    "a click no longer clamps into the cell it landed in"
)
print("ok A")
PY103A'

check "Iteration 103 an anchor link resolves through the heading slug before any other rule" bash -c 'python3 -S - <<"PY103B"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


def body(text, name):
    start = text.index("fn " + name + "(")
    start = text.rindex("\n", 0, start) + 1
    indent = len(text[start:]) - len(text[start:].lstrip())
    return flat(text[start : text.index("\n" + " " * indent + "}", start)])


links = read("crates/core/src/links.rs")
window = read("crates/app/src/ui/window/mod.rs")

assert "pub fn heading_anchor(text: &str) -> String {" in links, "the heading slug is gone"
assert "pub fn heading_offset_for_anchor(source: &str, fragment: &str)" in links, (
    "the anchor to heading lookup is gone"
)
assert "pub fn anchor_link_at(source: &str, offset: SourceOffset) -> Option<AnchorLink> {" in links, (
    "the anchor link is gone"
)
quote = chr(39)
assert "if link.target.trim_start().starts_with(" + quote + "#" + quote + ") {" in links, (
    "a note link may still claim a fragment, which is the anchor rule to answer"
)
assert (
    "assert_eq!( heading_anchor(\"Часть 4. Мягкие тела и физика уровня BeamNG\"), "
    "\"часть-4-мягкие-тела-и-физика-уровня-beamng\" );" in flat(links)
), "the reader exact anchor pair is no longer pinned"

open_link = body(window, "open_link_at")
assert open_link.index("anchor_link_at(&source, offset)") < open_link.index(
    "openable_link_at(&source, offset)"
), "the anchor rule no longer runs before the note rule"
assert open_link.index("openable_link_at(&source, offset)") < open_link.index(
    "external_link_at(&source, offset)"
), "the note rule no longer runs before the URL rule"
assert "activate_outline_heading(" in open_link, (
    "an anchor does not jump with the outline call, so the two destinations can disagree"
)
print("ok B")
PY103B'

check "Iteration 103 the version and the iteration are configuration and every path reads them" bash -c 'python3 -S - <<"PY103C"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


version = read("crates/app/src/version.rs")
window = read("crates/app/src/ui/window/mod.rs")

assert "env!(\"INKVAULT_VERSION\")" in version, (
    "the version module no longer reads the value the build decided"
)
assert "pub const ITERATION" not in version, "the iteration is a Rust constant again"
assert "pub const SEMVER" not in version, "the release is a Rust constant again"
assert "0.1.0" not in version, "a copy of the release number is back in Rust source"
assert "= 103;" not in version, "the iteration is spelled in Rust source again"
assert "mod version;" in read("crates/app/src/main.rs"), "the version module is not compiled"
assert "status-version" not in flat(window), "the version is in the status bar again"
about = read("crates/app/src/ui/window/about.rs")
assert "crate::version::build_info()" in about, "the About surface stopped reading the build"
assert "fn about_facts()" in about, "the About rows are not one shared function"

root = read("Cargo.toml")
head = root[root.index("[workspace.package]") :].split("\n[")[0]
assert "version = \"0.1.0\"" in head, "the workspace does not declare the release number"
assert re.search(
    r"iteration = \d+", root[root.index("[workspace.metadata.inkvault]") :]
), "the iteration is not a key of its own table"
assert "\"version\": \"0.1.0\"" in read("packager.json"), "the packager manifest disagrees"

# The build reads the same two keys. Only a **positive** iteration may name a build: a zero, a
# negative value and an absent key all fall back to the release, because the alternative is a
# trailing minus in every place the number is displayed.
build = read("crates/app/build.rs")
assert "join(\"../../Cargo.toml\")" in build, "the build no longer reads the workspace manifest"
assert "cargo:rerun-if-changed={}" in build, (
    "a manifest edit no longer rebuilds the crate, so the binary can report a stale number"
)
assert "cargo:rustc-env=INKVAULT_VERSION=" in build, (
    "the build no longer hands the version to the compiler"
)
assert "Ok(number) if number > 0 => number," in build, (
    "the join no longer requires a positive iteration"
)
assert "Ok(_) => 0," in build and "None => 0," in build, (
    "a zero, negative or absent iteration no longer falls back to a release"
)
assert "if iteration > 0 {" in build, (
    "the suffix is appended without a guard, which can leave a trailing minus"
)
assert "format!(\"{release}-{iteration}\")" in build, (
    "the version no longer carries the iteration"
)
assert "the build cannot name itself without it" not in build, (
    "a missing iteration panics the build again instead of building a release"
)

# The scripts answer the same question through one resolver, and no packaging path keeps a parser of
# its own: two parsers are two answers the first time the table moves.
resolver = read("scripts/project_version.py")
assert "ITERATION_TABLE = \"[workspace.metadata.inkvault]\"" in resolver, (
    "the script resolver reads a different table than the build"
)
assert "ITERATION_KEY = \"iteration\"" in resolver, (
    "the script resolver reads a different key than the build"
)
assert "if number > 0 else release()" in resolver, (
    "the script resolver can append an empty iteration"
)
assert "return 0" in resolver, "the script resolver refuses a tree with no iteration"

portable = read("scripts/package_portable.py")
assert "import project_version" in portable, "the portable packager parses the version itself"
assert "project_version.version()" in portable, "the portable packager ignores the resolver"
assert "workspace_version" not in portable, "a second parser is back in the portable packager"

config = read("scripts/packager_config.py")
assert "project_version.release()" in config, "the packager config parses the release itself"
assert "project_version.version()" in config, "the packager config ignores the resolver"
assert "WORKSPACE_VERSION" not in config, "a second parser is back in the packager config"

# And the recipes: `just version` is how a human asks, and every dev run says which build it is.
justfile = read("Justfile")
assert "scripts/project_version.py" in justfile, "no recipe can ask for the version"
assert "\nversion:\n" in justfile, "the version recipe is gone"
assert "\nversion-check:\n" in justfile, "the drift check recipe is gone"
assert "project_version.py --check" in justfile, "the drift check does not run the resolver"
assert "InkVault %s" in justfile, "a dev run no longer says which build it is"

# The literal exists in exactly one module. A plugin manifest spells a plugin own version in its
# fixtures, which is a different number about a different thing, so the scan is the app surface.
surface = list(Path("crates/app/src/ui").rglob("*.rs")) + [
    Path("crates/app/src/bootstrap.rs"),
    Path("crates/app/src/main.rs"),
]
copies = [str(path) for path in surface if "0.1.0" in path.read_text(encoding="utf-8")]
assert copies == [], "a second copy of the release number is back: %s" % copies
print("ok C")
PY103C'

check "Iteration 103 an inline formula is painted over its own span and never moves the text" bash -c 'python3 -S - <<"PY103D"
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


inline = read("crates/app/src/ui/window/inline_math.rs")
block = read("crates/app/src/ui/editor_block.rs")
render = read("crates/app/src/ui/window/editor_render.rs")
worker = read("crates/app/src/inline_image.rs")

assert "pub(super) fn inline_formula_fit(" in inline, "the fit rule is gone"
assert "(span_width / width).min(line_height / height).min(1.0)" in inline, (
    "the picture is no longer capped by both the line height and the source width"
)
assert "pub(super) fn inline_formula_left(" in inline, "the picture is no longer centred"
assert "pub(super) fn inline_math_revealed(" in inline, "the caret no longer reveals the source"
assert "pub(super) fn inline_math_overlay(" in inline, "the overlay is gone"
assert "window.paint_image(" in inline, "the overlay does not paint the picture"
assert "range_row_rects(" in inline, "the overlay does not use the row rect geometry"

# The cover and the picture are one decision: same loop, after the same geometry test. Hiding the
# source in the run set instead is the reader empty field -- the run set is built before the layout
# has geometry, so it cannot know what the overlay will refuse.
assert "window.paint_quad(" in inline, "nothing covers the source under the picture"
cover = inline.index("window.paint_quad(")
picture = inline.index("window.paint_image(")
assert cover < picture, "the cover is painted after the picture, so the LaTeX shows through"
# A formula that wraps in a narrow cell used to be refused outright, which left the cell showing its
# LaTeX forever. It is drawn now, in the widest row of its own footprint, over one cover per row.
assert "max_by(|left, right| {" in inline, (
    "a wrapped formula is no longer drawn, so a narrow cell keeps its LaTeX"
)
assert inline.index("for rect in &rects {") < cover or "for rect in &rects" in inline, (
    "the cover is not one quad per row, so it can paint over text beside the formula"
)
assert "inline_math_highlights" not in inline and "inline_math_highlights" not in render, (
    "the source is hidden in the run set again, which cannot agree with the paint"
)
assert "fade_out = Some(1.0)" not in inline, "a faded run is back where the cover belongs"

flat_block = flat(block)
assert "pub inline_math: Vec<PreparedInlineMath>," in block, (
    "the row no longer carries its formula spans"
)
assert "if style == TextStyleId::Math && !replacement && block.formula.is_none()" in flat_block, (
    "the Math run is not collected, or a one formula row would be painted twice"
)
assert "a_formula_inside_a_table_cell_is_a_span_of_that_cell" in block, (
    "a formula in a table cell is not pinned to its own cell"
)

flat_render = flat(render)
assert ".filter(|_| prepared.inline_math.is_empty())" in flat_render, (
    "a row with a formula takes the shaped fast path, which has no per run geometry"
)
assert "let highlights = prepared.highlights.clone();" in flat_render, (
    "the row rewrites its run set to hide a formula again"
)
assert flat_render.count("inline_math_overlay(") == 3, (
    "the overlay is not built for the prose row, its hanging prefix half and the table cell"
)
assert "fn formula_mask() -> gpui::Hsla {" in render, (
    "the cover is not painted in the editor own ground, so it shows as a box"
)
assert "formula_band_px(reading_mode, font_scale)" in flat_render, (
    "a block formula can grow its row outside reading mode"
)
assert "fn formula_raster_has_ink(" in worker, (
    "a formula that typesets to nothing is painted as an empty field instead of falling back"
)

for path in ("crates/app/src/ui/window/editor_render.rs", "crates/app/src/ui/window/inline_math.rs"):
    assert "latex_to_png" not in read(path), "LaTeX is typeset on the paint path in %s" % path
print("ok D")

PY103D'

check "Iteration 103 the unlock failure and the created notice are translated" bash -c 'python3 -S - <<"PY103E"
import json
import re
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(text):
    return re.sub(r"\s+", " ", text)


catalog = json.loads(read("crates/app/assets/locales/ru.json"))
messages = catalog["messages"] if isinstance(catalog, dict) and "messages" in catalog else catalog
for message in (
    "Could not unlock this vault. The password may be incorrect or the vault may be damaged.",
    "Created {name}",
    "No heading matches this link: {anchor}",
):
    assert message in messages, "the catalog is missing %r" % message
    assert isinstance(messages[message], str) and messages[message].strip() != "", (
        "%r has no translation" % message
    )

bootstrap = flat(read("crates/app/src/bootstrap.rs"))
assert "fn encrypted_open_error(" in bootstrap, "the unlock error builder is gone"
assert "tr_args(" in bootstrap or "crate::i18n::tr(" in bootstrap, (
    "the bootstrap errors are not translated"
)
assert "Could not unlock this vault" in bootstrap, (
    "the unlock sentence is no longer the id the builder asks for"
)
print("ok E")
PY103E'

check "Iteration 103 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY103F"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = [
    "0217-iteration-103-a-table-row-has-no-layout-of-its-own.md",
    "0218-iteration-103-an-anchor-link-resolves-through-the-heading-slug.md",
    "0219-iteration-103-the-version-is-one-string-with-the-iteration.md",
    "0220-iteration-103-an-inline-formula-is-painted-over-its-own-span.md",
    "0221-iteration-103-correction-the-version-is-configuration.md",
]
index = read("docs/adr/README.md")
for name in adrs:
    text = read("docs/adr/" + name)
    assert "- Status: Accepted" in text, name
    assert "- Date: 2026-10-30" in text, name
    assert name in index, name + " is not indexed"
    assert "## Decision" in text and "## Consequences" in text, name
# The correction names the decision it replaces, and quotes the clause it replaces: a superseding
# record that only says "changed" leaves the reader to find what changed.
correction = read("docs/adr/" + adrs[4])
assert "- Supersedes: ADR-0219" in correction, "the correction does not name what it supersedes"
assert "a `u32` constant in that module" in correction, (
    "the correction does not quote the clause it replaces"
)
assert "## Iteration 103 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
assert Path("docs/working/inkvault-iteration-103-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-103-report.md")
assert "## Status" in report, "the report has no Status section"
assert any(verdict in report for verdict in ("**SUCCESS**", "**PARTIAL**", "**BLOCKED**")), (
    "the report does not state a verdict"
)
for number in range(217, 222):
    assert "ADR-0%d" % number in report, number
PY103F'

check "Iteration 108 the index records the storage pair and never invents one" bash -c 'python3 -S - <<"PY108A"
from pathlib import Path
import re


def text(rel):
    return Path(rel).read_text(encoding="utf-8")


def flat(rel):
    return re.sub(r"\s+", " ", text(rel))


# The storage is the one source of the pair, because the vault tree reads the same fields of the same
# object. A reader that answers None, or a writer that answers the clock, makes every note permanently
# outdated and the health audit cannot converge (ADR-0234).
types = text("crates/core/src/vault/storage/types.rs")
# The two fields are pinned inside the struct that must carry them: `StorageEntry` has a `modified`
# field of the same shape, so a file-wide substring would still match after this one was removed.
loaded_object = types.split("pub struct LoadedObject {", 1)[1].split("\n}", 1)[0]
assert "pub modified: Option<SystemTime>," in loaded_object, "LoadedObject does not carry the stored mtime"
assert "pub stored_len: u64," in loaded_object, "LoadedObject does not carry the stored length"

file_io = text("crates/core/src/document/file_io.rs")
assert "modified: object.modified," in file_io, "load_note_from_storage answers a made-up mtime"
assert "stored_len: object.stored_len," in file_io, "load_note_from_storage answers a made-up length"
assert "modified: None," not in file_io, "load_note_from_storage hard-codes None again"

helpers = text("crates/app/src/ui/window/lifecycle_helpers.rs")
assert "StoredFileMeta::from_node(&node)" in helpers, "the initial index does not copy the tree node"
assert "fn index_document(" not in helpers, "index_document is back, and it invents a timestamp"
assert helpers.count("mtime_ns: stored.mtime_ns,") == 1, "the initial index does not write the stored pair"
assert helpers.count("size_bytes: stored.size_bytes,") == 1, "the initial index does not write the stored length"

window = text("crates/app/src/ui/window/mod.rs")
assert window.count("mtime_ns: stored.mtime_ns,") == 2, "incremental indexing or the repair does not write the stored pair"
assert window.count("size_bytes: stored.size_bytes,") == 2, "incremental indexing or the repair does not write the stored length"
assert "mtime_ns: SystemTime::now()" not in window, "an index row is written from the clock again"
# The repair writes back the pair it compared, not a fresh stat: two stats microseconds apart are two
# different answers on a filesystem being written to, and the repair would chase its own tail.
assert flat("crates/app/src/ui/window/mod.rs").count(
    "let stored = expected_meta .get(path) .copied() .unwrap_or_else(|| StoredFileMeta::from_loaded(&loaded));"
) == 1, "the repair does not write the pair it audited"
assert "const INDEX_HEALTH_MAX_REPAIR_PASSES: u32 = 3;" in window, "the repair loop has no cap"
assert window.count("repair_allowed") >= 3, "the cap is not wired into the audit thread"
PY108A'

check "Iteration 108 a background AppKit call owns an autorelease pool" bash -c 'python3 -S - <<"PY108B"
from pathlib import Path

module = Path("crates/app/src/platform/macos_spellcheck.rs").read_text(encoding="utf-8")
# A std::thread has no pool, so every autoreleased object AppKit makes on it waits for a thread that
# lives as long as the application. The pool belongs at this boundary, where every future AppKit call
# from that thread is already inside it (ADR-0236).
assert "objc2::rc::autoreleasepool(|_pool| scan_in_pool(text))" in module, (
    "the spell-check pass is not inside an autorelease pool"
)
assert "fn scan_in_pool(text: &str) -> Result<SpellcheckScan, String> {" in module, (
    "the pass body is not the pooled function"
)
# The module names the symbol in prose directly above the boundary, so the count that matters is the
# count in code: a second pool there would mean this boundary is not the one pool.
code = "\n".join(line for line in module.splitlines() if not line.lstrip().startswith("//"))
assert code.count("objc2::rc::autoreleasepool") == 1, (
    "more than one pool in this module means the boundary is not the one pool"
)
PY108B'

check "Iteration 108 the correction snapshot keeps one copy and pays only when asked" bash -c 'python3 -S - <<"PY108C"
from pathlib import Path

correction = Path("crates/search-index/src/correction.rs").read_text(encoding="utf-8")
# One sorted copy of the terms is its own exact-evidence index; the duplicate map held a clone of every
# one of them (122 517 strings on the reader vault).
assert "deletes: OnceLock<DeleteIndex>," in correction, "the delete index is built eagerly again"
assert "exact: HashMap<String, usize>," not in correction, "the duplicate exact map is back"
assert "fn delete_index(&self) -> &DeleteIndex {" in correction, "there is no on-demand delete index"
assert "self.deletes.get_or_init(" in correction, "the delete index is not built on first use"
assert correction.count("self.term_index(") >= 3, "exact evidence is not a binary search over the sorted terms"

reader = Path("crates/search-index/src/reader.rs").read_text(encoding="utf-8")
# An unbounded channel whose consumer only drains it on a search queued snapshot after snapshot, each a
# full vocabulary, with nobody to take them (ADR-0235).
assert "std::sync::mpsc::sync_channel::<Result<CorrectionSnapshot, String>>(1);" in reader, (
    "the snapshot channel is not bounded to one pending snapshot"
)
assert "std::sync::mpsc::channel::<Result<CorrectionSnapshot" not in reader, (
    "the snapshot channel is unbounded again"
)
PY108C'

check "Iteration 108 a revision-keyed editor cache drops the revisions it cannot be asked for" bash -c 'python3 -S - <<"PY108D"
from pathlib import Path
import re

window = Path("crates/app/src/ui/window/mod.rs").read_text(encoding="utf-8")
flat = re.sub(r"\s+", " ", window)
# A revision is what every keystroke produces, so without a sweep the two limits fill with blocks no
# later frame can ask for (ADR-0237).
assert window.count("fn retain_current_revision(&mut self, document_id: DocumentId, revision: Revision)") == 2, (
    "both revision-keyed caches must be able to drop a past revision"
)
assert "fn prune_revision_caches(&mut self, document_id: DocumentId, revision: Revision) {" in window, (
    "nothing sweeps the caches when the revision moves"
)
assert "self.prune_revision_caches(document_id, revision);" in window, (
    "the render never sweeps the caches"
)
assert flat.count(
    "self.prepared_blocks .borrow_mut() .retain_current_revision(document_id, revision);"
) == 1, "the prepared-block cache is not swept"
assert flat.count(
    "self.shaped_lines .borrow_mut() .retain_current_revision(document_id, revision);"
) == 1, "the shaped-line cache is not swept"
PY108D'

check "Iteration 108 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY108E"
from pathlib import Path
import re


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = {
    "0234": "0234-iteration-108-the-index-records-the-storages-own-pair.md",
    "0235": "0235-iteration-108-the-correction-snapshot-pays-only-when-asked.md",
    "0236": "0236-iteration-108-a-background-appkit-call-owns-a-pool-at-the-ffi-boundary.md",
    "0237": "0237-iteration-108-a-revision-keyed-cache-drops-the-revisions-it-cannot-be-asked-for.md",
}
index = read("docs/adr/README.md")
for number, name in adrs.items():
    path = Path("docs/adr") / name
    assert path.is_file(), "missing %s" % path
    body = path.read_text(encoding="utf-8")
    assert "- Status: Accepted" in body, "ADR-%s is not a decision record" % number
    assert "- Date: 2026-11-08" in body, "ADR-%s is undated" % number
    assert "## Decision" in body and "## Consequences" in body, "ADR-%s is incomplete" % number
    assert "[ADR-%s]" % number in index, "ADR-%s has no index line" % number
    assert name in index, "the index line does not link to %s" % name
assert Path("docs/working/inkvault-iteration-108-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-108-report.md")
assert "## Status" in report, "the report has no Status section"
# The verdict is pinned inside the Status section, not anywhere in the file: prose elsewhere in a report
# may quote the form, and a report whose verdict line was weakened still contains that quote.
status_section = report.split("## Status", 1)[1].split("\n## ", 1)[0]
# The corpus states the verdict as a bold status line, so a report that hedges in prose alone does not
# count as having reached one.
assert re.search(r"\*\*Status: (SUCCESS|PARTIAL|BLOCKED)\*\*", status_section), (
    "the report does not state a verdict"
)
assert "## Iteration 108 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
PY108E'

# A pasted picture is embedded as a **preview**: a two-megabyte photograph became 2.7 MB of base64
# inside the note, and every projection, save and diff afterwards paid for pixels the editor throws
# away at paint time. The ladder is decided by the picture — untouched when it already fits, lossless
# WebP when it has alpha (PNG as the fallback), JPEG otherwise — and the ceiling is the reader's 480
# px on the long side (ADR-0245).
check "Iteration 109 a pasted picture is embedded as a preview" bash -c 'python3 -S - <<"PY109A"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


src = read("crates/app/src/image_preview.rs")
assert "pub const PREVIEW_MAX_EDGE: u32 = 480;" in src, (
    "the ceiling is the reader requirement: at most 480 px on the long side"
)
fn = src[src.index("pub fn preview_for_embedding(") : src.index("fn image_format_of(")]
fits = fn.index("width.max(height) <= PREVIEW_MAX_EDGE")
decode_at = fn.index("let decoded = decode(bytes, image_format)?;")
assert fits < decode_at, (
    "a picture that already fits must answer before anything decodes or re-encodes it: a "
    "generation loss on a 200 px diagram saves nothing and costs the reader pixels"
)
assert "reencoded: false" in fn[fits:decode_at], "the untouched path has to say it converted nothing"
assert "reencoded: true" in fn[decode_at:], "a converted preview has to say so"
alpha = fn.index("resized.color().has_alpha()")
webp = fn.index("WebPEncoder::new_lossless")
jpeg = fn.index("JpegEncoder::new_with_quality")
assert alpha < webp < jpeg, (
    "the alpha channel decides first: lossless WebP for transparency, and JPEG only for an opaque "
    "picture, because this crate cannot write a lossy WebP"
)
assert "Ok(()) if !webp.is_empty() => (webp, ImageFormat::Webp)" in fn, (
    "an encoder that writes nothing has to fall through to the next container, not return empty bytes"
)
assert "image::codecs::png::PngEncoder::new(&mut png)" in fn, "PNG is the alpha fallback"
assert "JPEG_QUALITY" in fn[jpeg:], "the JPEG is written at the pinned quality"
assert "PREVIEW_MAX_EDGE,\n        PREVIEW_MAX_EDGE," in fn, (
    "the resize is capped on both axes by the same number: the ceiling is the long side"
)
assert "crate::inline_image::MAX_IMAGE_DIMENSION" in src, (
    "the preview decodes under the inline-image worker own ceilings rather than a second set"
)
assert "crate::inline_image::MAX_DECODED_IMAGE_BYTES" in src, (
    "a crafted payload must not ask for an unbounded bitmap on the paste thread"
)
paste = read("crates/app/src/ui/window/image_paste.rs")
assert "preview_for_embedding(&image.bytes, image.format)" in paste, (
    "the paste path embeds the preview, not the picture the reader copied"
)
assert "bytes.len() > MAX_BASE64_EMBED_BYTES" in paste, (
    "the 2 MB ceiling is measured on what really enters the note"
)
for keeper in (
    "fn a_large_photo_becomes_a_480_pixel_jpeg",
    "fn a_transparent_image_keeps_its_transparency",
    "fn an_image_that_already_fits_is_left_untouched",
    "fn an_undecodable_payload_answers_nothing",
    "fn a_tall_picture_is_capped_by_its_long_side",
):
    assert keeper in src, "the keeper test must stay: " + keeper
PY109A'

# A picture row paints no text layout, so there is no glyph index to hang a caret on and no glyph
# geometry to answer a press. The row therefore has to register its own rectangle during prepaint and
# answer the two edges of the construct — before `![` and after `)` — from the picture middle. Without
# it the caret could not be placed after a picture with no newline below it, which is the reader's
# report (ADR-0246).
check "Iteration 109 a picture answers which of its two edges a caret is on" bash -c 'python3 -S - <<"PY109B"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


render = read("crates/app/src/ui/window/editor_render.rs")
enum_at = render.index("enum ImageCaretSide {")
assert "Before," in render[enum_at : render.index("}", enum_at)], "a construct has two edges"
side = render[render.index("fn image_caret_side(") : render.index("/// The source line as the image")]
assert "caret.0 < source.start || caret.0 > source.end" in side, (
    "a caret outside the construct is not on either edge"
)
assert "caret.0 >= source.end" in side and "ImageCaretSide::After" in side, (
    "the end of the construct is inclusive: a caret placed right after `)` is after the picture"
)
bar_at = render.index("fn image_caret_bar(")
bar = render[bar_at : render.index("\nfn ", bar_at)]
assert "ImageCaretSide::Before => 0.0" in bar, "the left edge is the construct start"
assert "ImageCaretSide::After => (width - 1.0).max(0.0)" in bar, (
    "the right edge stays inside the picture own box, so the row clip cannot hide it"
)
assert "EditorPointerImageLayout" in render, (
    "a picture row has to register the rectangle a press is measured against"
)
pointer = read("crates/app/src/ui/window/editor_pointer.rs")
scan = pointer.index("pub(super) fn source_offset_for_pointer_row(")
row_fn = pointer[scan : pointer.index("\n}", pointer.index("PointerScope::WholeRow", scan))]
image_at = row_fn.index("row.image.as_ref()")
assert image_at < row_fn.index("PointerScope::WholeRow"), (
    "the picture rectangle answers before the text layout, because a picture row has none"
)
answer = pointer[pointer.index("pub(super) fn image_source_offset_for_pointer(") :]
answer = answer[: answer.index("\n}")]
assert "row_left + image.left + image.width / 2.0" in answer, (
    "the dividing line is the picture own middle, the rule every collapsed run uses"
)
assert "image.source.start" in answer and "image.source.end" in answer, (
    "the only two answers are the construct edges"
)
for keeper in (
    "fn a_picture_has_exactly_two_caret_edges",
    "fn a_press_on_a_picture_names_the_edge_it_aimed_at",
    "fn a_megabyte_payload_is_quoted_as_an_excerpt",
    "fn an_excerpt_never_splits_a_character",
):
    assert keeper in render or keeper in pointer, "the keeper test must stay: " + keeper
PY109B'

# The 2 MB base64 note ran at 2 fps. The render path already short-circuits on the content key; the
# cost was the projection itself, which searched a two-megabyte line for a target it had already
# located and scanned every line pair for table pipes. Both are arithmetic now, and the budget is a
# test rather than a claim (ADR-0247).
check "Iteration 109 a multi-megabyte payload projects within one frame" bash -c 'python3 -S - <<"PY109C"
from pathlib import Path

text = Path("crates/core/src/display_map/builder.rs").read_text(encoding="utf-8")
assert "let raw_target = &text[target_start..target_close];" in text, (
    "the target slice is already in hand; searching the haystack for it again was the 2 fps bug"
)
assert "target_start + (raw_target.len() - raw_target.trim_start().len())" in text, (
    "the leading whitespace is measured arithmetically, not found by a second scan"
)
assert "text[target_start..target_close].find(target)" not in text, (
    "the self-search must not come back: it is quadratic in the payload length"
)
cells = text[text.index("fn split_table_cells(line: &str)") :]
cells = cells[: cells.index("\n}")]
pipe = cells.index("if !line.as_bytes().contains(&b\x27|\x27)")
body = cells.index("let mut segments = Vec::new();")
assert pipe < body, (
    "a line with no pipe cannot be a table row: the early return has to come before the scan"
)
assert "fn projecting_a_two_megabyte_payload_stays_within_one_frame" in text, (
    "the budget is a test, not a claim"
)
assert "#[ignore" in text[text.index("fn projecting_a_two_megabyte_payload_stays_within_one_frame") - 400 : text.index("fn projecting_a_two_megabyte_payload_stays_within_one_frame")], (
    "the wall-clock budget is ignored by default: a shared CI machine must not fail on scheduling"
)
for keeper in (
    "fn a_data_image_stays_collapsed_while_the_caret_is_on_its_line",
    "fn a_file_image_still_reveals_its_source_under_the_caret",
    "fn reading_the_document_as_source_reveals_the_payload",
):
    assert keeper in text, "the keeper test must stay: " + keeper
PY109C'

# The reader saw `.gitignore` in the panel — and saw `.DS_Store` beside it. The file is a repository
# control file: it is committed with the notes, it never travels through LFS, and it is shown with the
# note-shaped half. OS junk is the opposite: `status_all` drops it, so no surface can offer it, and a
# fresh repository writes the rule into `.gitignore` so it never enters history either (ADR-0248).
check "Iteration 109 OS junk is never a change row and .gitignore is committed with the notes" bash -c 'python3 -S - <<"PY109D"
from pathlib import Path


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


text = read("crates/app/src/git/command.rs")
assert "pub const GITIGNORE_PATH: &str = \".gitignore\";" in text, (
    "the ignore file is named once, not spelled at every call site"
)
junk = text[text.index("fn is_os_junk_path(path: &str) -> bool {") :]
junk = junk[: junk.index("\n}")]
assert "path.rsplit(\x27/\x27)" in junk and "OS_JUNK_FILES.contains(&name)" in junk, (
    "junk is compared by whole file name, in any folder"
)
status = text[text.index("pub fn status_all(") : text.index("fn parse_status_changes(")]
parse_at = status.index("parse_status_changes(&output.stdout)?")
retain_at = status.index("changes.retain(|change| !is_os_junk_path(&change.path));")
ok_at = status.index("Ok(changes)")
assert parse_at < retain_at < ok_at, (
    "the filter belongs to status_all, so the list, the commit, the rescue and the rename preflight "
    "all see the same repository: a display-only filter would let Commit all record a hidden file"
)
control = text[text.index("pub fn is_repository_control_path(path: &str) -> bool {") :]
control = control[: control.index("\n}")]
assert "path == GITIGNORE_PATH || path == GIT_ATTRIBUTES_PATH" in control, (
    "one predicate answers for both control files, so LFS routing, the timer and the panel cannot "
    "disagree"
)
media = text[text.index("fn is_media_path(path: &str) -> bool {") :]
media = media[: media.index("\n}")]
assert "!is_repository_control_path(path)" in media, (
    "a control file routed through LFS breaks a clone before it can read the rule that says so"
)
keeps = text[text.index("fn auto_commit_keeps(path: &str, scope: AutoCommitScope) -> bool {") :]
keeps = keeps[: keeps.index("\n}")]
assert "is_repository_control_path(path)" in keeps, (
    "the timer commits .gitignore with the notes; leaving it to the scope is the reader report"
)
block = text[text.index("fn os_junk_ignore_block() -> String {") :]
block = block[: block.index("\n}")]
assert "for name in OS_JUNK_FILES" in block, (
    "the written block is built from the same list the filter uses: two lists would drift"
)
ensure = text[text.index("pub fn ensure_os_junk_ignored(root: &Path)") :]
ensure = ensure[: ensure.index("\n}")]
assert "if updated == existing {" in ensure, "the write is idempotent: a second pass changes nothing"
worker = read("crates/app/src/git/worker.rs")
init = worker[worker.index("GitRequest::InitRepo { generation } =>") :]
init = init[: init.index("GitResult::RepoState")]
assert "ensure_os_junk_ignored(root)" in init, (
    "a fresh repository starts with the rule, so junk never enters history even before the reader "
    "ignores anything"
)
assert "matches!(state, GitRepoState::Ready)" in init, (
    "a repository that was not created has nothing to write into"
)
panel = read("crates/app/src/ui/window/git.rs")
rows = panel[panel.index("fn git_change_rows(") :]
rows = rows[: rows.index("\n}")]
assert "is_repository_control_path(path)" in rows, (
    "with media off the panel must still show the file that decides what the repository holds"
)
for keeper in (
    "fn auto_commit_never_records_the_finders_own_files",
    "fn os_junk_is_never_a_change_row",
    "fn the_managed_gitignore_is_committed_with_the_notes",
    "fn the_junk_rule_is_written_once_and_keeps_the_readers_lines",
    "fn a_junk_rule_deleted_by_hand_returns",
    "fn a_truncated_block_never_eats_the_readers_rules",
):
    assert keeper in text, "the keeper test must stay: " + keeper
assert "fn hidden_media_keeps_the_repository_control_files" in panel, (
    "the panel rule has its own test"
)
PY109D'

# The decision records, the worklog and the report are the iteration's durable output; a build whose
# ADR was written but never indexed, or whose report states no verdict, is a build that cannot be
# audited next time.
check "Iteration 109 the decision records, worklog and report are bundled" bash -c 'python3 -S - <<"PY109E"
from pathlib import Path
import re


def read(rel):
    return Path(rel).read_text(encoding="utf-8")


adrs = {
    "0238": "0238-iteration-109-media-auto-commit-is-opt-in.md",
    "0239": "0239-iteration-109-gitignore-is-edited-from-the-tree.md",
    "0240": "0240-iteration-109-cmd-k-arms-a-window-chord.md",
    "0241": "0241-iteration-109-a-pasted-image-is-a-question.md",
    "0242": "0242-iteration-109-the-dock-menu-holds-three-unit-actions.md",
    "0243": "0243-iteration-109-a-pasted-file-keeps-its-name.md",
    "0244": "0244-iteration-109-gitignore-state-is-loaded-not-guessed.md",
    "0245": "0245-iteration-109-a-pasted-picture-is-embedded-as-a-preview.md",
    "0246": "0246-iteration-109-a-picture-row-answers-its-two-caret-edges.md",
    "0247": "0247-iteration-109-the-projection-is-arithmetic-on-the-payload.md",
    "0248": "0248-iteration-109-gitignore-is-a-vault-file-and-os-junk-is-not-a-row.md",
}
index = read("docs/adr/README.md")
for number, name in adrs.items():
    path = Path("docs/adr") / name
    assert path.is_file(), "missing %s" % path
    body = path.read_text(encoding="utf-8")
    assert "- Status: Accepted" in body, "ADR-%s is not a decision record" % number
    assert "- Date: 2026-11-09" in body, "ADR-%s is undated" % number
    assert "## Decision" in body and "## Consequences" in body, "ADR-%s is incomplete" % number
    assert "[ADR-%s]" % number in index, "ADR-%s has no index line" % number
    assert name in index, "the index line does not link to %s" % name
assert Path("docs/working/inkvault-iteration-109-worklog.md").is_file(), "the worklog is missing"
report = read("docs/iteration_reports/inkvault-iteration-109-report.md")
assert "## Status" in report, "the report has no Status section"
# Pinned inside the Status section, not anywhere in the file: prose elsewhere may quote the form.
status_section = report.split("## Status", 1)[1].split("\n## ", 1)[0]
assert re.search(r"\*\*Status: (SUCCESS|PARTIAL|BLOCKED)\*\*", status_section), (
    "the report does not state a verdict"
)
assert "## Iteration 109 " in read("CHANGELOG.md"), "the changelog does not carry the iteration"
PY109E'

# --- Worker: report and stop -------------------------------------------------
#
# A worker has run its stripe and printed nothing. The sentinel carries the number of guards
# this process walked, which is how the driver tells a worker that finished from one that
# died: a stripe that aborted after guard 12 would otherwise look like a shorter audit rather
# than a broken one, and the guards it never reached would silently not be checked.
if (( audit_worker )); then
  printf '#done\t%d\n' "$guard_seq" >>"$audit_results"
  exit 0
fi

# --- Driver: run the guards in parallel, report them in file order -----------
if (( audit_driver )); then
  audit_results=$(mktemp "${TMPDIR:-/tmp}/inkvault-audit-results.XXXXXX")
  audit_script="${BASH_SOURCE[0]:-$0}"
  worker_pids=()
  k=0
  while (( k < audit_jobs )); do
    INKVAULT_AUDIT_STRIPE="$k/$audit_jobs" \
      INKVAULT_AUDIT_RESULTS="$audit_results" \
      INKVAULT_AUDIT_GIT_GREP="$git_grep_ok" \
      INKVAULT_AUDIT_JOBS="$audit_jobs" \
      bash "$audit_script" &
    worker_pids+=("$!")
    k=$((k + 1))
  done
  workers_failed=0
  for pid in "${worker_pids[@]}"; do
    wait "$pid" || workers_failed=$((workers_failed + 1))
  done

  # The merged report is printed in guard order, so it reads exactly like a serial run --
  # diffing two runs stays meaningful, which is how a change to the audit is checked.
  guard_total=$(awk -F'\t' '$1 == "#done" { n = $2 } END { printf "%d", n + 0 }' "$audit_results")
  guard_reported=$(awk -F'\t' '$1 != "#done" { n++ } END { printf "%d", n + 0 }' "$audit_results")

  if (( workers_failed > 0 )); then
    printf 'ERROR: %d of %d audit workers exited non-zero\n' "$workers_failed" "$audit_jobs" >&2
  fi
  if (( guard_total == 0 )); then
    printf 'ERROR: no audit worker reported any guard; the parallel run produced nothing\n' >&2
  elif (( guard_reported != guard_total )); then
    printf 'ERROR: %d guards were walked but only %d reported a result\n' \
      "$guard_total" "$guard_reported" >&2
    awk -F'\t' -v n="$guard_total" '
      $1 != "#done" { seen[$1] = 1 }
      END {
        for (i = 1; i <= n; i++) {
          if (!(i in seen)) { printf "  guard #%d never reported\n", i; missing++ }
        }
        if (missing == 0) printf "  (no gap: a worker wrote a duplicate index)\n"
      }' "$audit_results" >&2
  fi
  if (( workers_failed > 0 || guard_total == 0 || guard_reported != guard_total )); then
    # A lost guard must never be indistinguishable from a passing one, so this exits non-zero with
    # no verdict at all rather than a partial PASS/FAIL count that could be read as the whole run.
    rm -f "$audit_results"
    printf '\nSUMMARY: INCOMPLETE -- %d of %d guards reported, %d of %d workers failed; no verdict\n' \
      "$guard_reported" "$guard_total" "$workers_failed" "$audit_jobs"
    exit 1
  fi

  while IFS=$'\t' read -r idx status ms label; do
    if [[ "$status" == "PASS" ]]; then
      printf 'PASS: %s\n' "$label"
      pass=$((pass + 1))
    else
      printf 'FAIL: %s\n' "$label"
      fail=$((fail + 1))
    fi
    if (( timing_enabled )); then
      printf '%s\t%s\n' "$ms" "$label" >>"$timings_file"
    fi
  done < <(awk -F'\t' '$1 != "#done"' "$audit_results" | sort -t $'\t' -k1,1n)
  rm -f "$audit_results"
fi

audit_end_ms=$(date +%s)
audit_end_ms=$((audit_end_ms * 1000))
total_ms=$((audit_end_ms - audit_start_ms))

printf '\nSUMMARY: PASS=%d FAIL=%d TOTAL=%dms\n' "$pass" "$fail" "$total_ms"

if (( timing_enabled )) && [[ -s "$timings_file" ]]; then
  # Where the wall clock actually went. `checks` is the sum of every guard, so
  # `overhead` is the part spent outside the guards themselves (shell startup,
  # forks, the summary itself). A large `overhead` with small `checks` means the
  # cost is process/fork overhead, not any single guard.
  read -r checks_ms guard_count < <(
    awk -F'\t' '{ sum += $1 } END { printf "%d %d\n", sum, NR }' "$timings_file"
  )
  if (( audit_jobs > 1 )); then
    # A striped run overlaps its guards, so the sum of their durations exceeds the wall clock
    # by design and `overhead` would print as a large negative number. The useful figure there
    # is how much guard time the stripes absorbed. The per-guard numbers below are wall time
    # under contention, so they are comparable between guards in *this* run, not to a serial one.
    printf 'TIMING: total=%dms guards=%d jobs=%d summed-guard-time=%dms\n' \
      "$total_ms" "$guard_count" "$audit_jobs" "$checks_ms"
  else
    printf 'TIMING: total=%dms guards=%d checks=%dms overhead=%dms\n' \
      "$total_ms" "$guard_count" "$checks_ms" "$(( total_ms - checks_ms ))"
  fi

  printf '\nSLOWEST GUARDS (top 15):\n'
  sort -rn "$timings_file" | sed -n '1,15p' | while IFS=$'\t' read -r ms label; do
    printf '  %7s ms  %s\n' "$ms" "$label"
  done

  printf '\nGUARDS OVER 1000ms:\n'
  awk -F'\t' '$1 >= 1000 { printf "  %7s ms  %s\n", $1, $2 }' "$timings_file" | sort -rn
  awk -F'\t' '$1 >= 1000 { n++ } END { if (n == 0) print "  (none)" }' "$timings_file"
fi
rm -f "$timings_file"

(( fail == 0 ))
