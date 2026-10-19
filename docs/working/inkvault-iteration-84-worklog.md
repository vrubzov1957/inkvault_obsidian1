# Iteration 84 — worklog

Four reader reports and one consequence of the last two iterations' spell-check work. The first
report is a process-killing panic, and its root cause turned out to be in the incremental
spell-check pass added in iteration 82 — which also explains why the checker never got faster and
why a half-typed word can stay underlined.

Baseline: clean tree at `b971290` (iteration 83 correction). Untracked at baseline: the two
reader-supplied crash reports (`crash2_open-note-tree.md`, `crash3_delete-text.md`).

## The assignment, numbered, with a verifiable finish line

1. **Panic on deleting text (and, rarely, on opening a note).**
   Done = the panic site is identified by source, the cause is fixed at its origin, the render path
   cannot be handed a non-character boundary again, and a regression test fails before the fix and
   passes after it.
2. **Renaming a file with uncommitted Git changes must not break the rename.**
   Done = the preflight answers *what Git state the file is in* before anything moves, a rename that
   cannot preserve history happens anyway with an alert, and the compile-time shape of the answer
   makes "forgot a state" a build error.
3. **Follow-the-file must centre only when the row is off screen.**
   Done = a row already fully inside the viewport is not moved at all; a row outside is centred.
   Manual verification plus a pure-geometry test.
4. **Auto-commit timer: add 5 minutes and once a day.**
   Done = both are reachable in the cycle and labelled.
5. **Spell checker: speed and the stale half-word underline.**
   Done = a pass no longer pays a process launch, and a word the reader is still typing loses its
   underline on the keystroke that extends it.

## 1. The panic: what the crash actually says

Both reports are the same shape: `SIGABRT`, `abort() called`, main thread, a ten-level recursion of
a seven-frame cycle, and the panic machinery at the top. The binary is `strip = "symbols"`, so the
addresses are unresolvable — but running the *installed* binary from a terminal prints the panic
message, which the `.app` normally discards:

```
thread 'main' panicked at gpui-0.2.2/src/platform/mac/text_system.rs:448:57:
end byte index 29 is not a char boundary; it is inside 'н' (bytes 28..30 of string)
```

`text_system.rs:448` is GPUI's `layout_line`:

```rust
let text = &text[ix_converter.utf8_ix..][..run.len];
```

`TextRun::len` is a **byte** count. `ix_converter.advance_to_utf8_ix` floors the *start* to a
character boundary, so the slice end is the only thing that can be wrong — and it is our run length.

### Where a non-aligned run length comes from

`ui/window/editor_shaping.rs::editor_shaped_text_runs` turns `PreparedBlock::highlights` into runs,
and `editor_block::push_composed_highlights` composes those highlights out of a boundary set built
from the decoration ranges. Every boundary is `offset.min(len)` — no character-boundary check
anywhere. So a decoration range that is not aligned in the *current* text reaches GPUI verbatim.

The decoration that can be misaligned is the misspelling set, and the mechanism is the incremental
pass added in iteration 82 (`spellcheck.rs::SpellcheckMemory::merge`):

* `self.ranges` are coordinates in the text **before** the edit;
* `window` comes from `changed_window(&request.source)` and is in coordinates of the text **after**
  it;
* `merge` compares them directly: `range.start.0 >= window.end`.

For a deletion `delta` is negative, so `window.end` is `delta` bytes *smaller* than the position it
corresponds to in the old text. Ranges whose old start lies in `[window.end, window.end - delta)`
therefore look like "entirely after the window" and are shifted by `delta` instead of dropped.

Concretely: delete one ASCII byte in front of Cyrillic text. `delta = -1`. A range far to the right
is shifted by −1, and in a run of two-byte characters every odd offset is inside a character. The
next render hands GPUI a run that ends at 29 inside `'н'` — which is the panic above. Every deletion
in a mixed-script note reproduces it; that is the reader's "every time".

`crash2` (opening another note) is the same class with a different trigger: a stale answer for a
document whose text moved, rebased through the same window.

### The fix, in three layers

1. **Origin** — `merge` must compare in one coordinate space. The window becomes its own type,
   `ScanWindow`, with `before(delta)` as the **only** way into the remembered text's coordinates, and
   that conversion happens once, at the top of `merge`. A plain `Range` cannot be passed where a
   window is expected (this caught a stale call site during the build, which is the point), and the
   shifted ranges are guarded: non-empty, inside the new text, on character boundaries, or dropped.
   This is the part the compiler can hold.
2. **Composition** — `push_composed_highlights` takes the run's text instead of its length and snaps
   every boundary to a character boundary, so a future overlay cannot poison a run. The compiler
   cannot see byte alignment; the type of the argument is the next best thing (a length cannot be
   snapped, a `&str` can).
3. **Shaping** — `editor_shaped_text_runs` re-checks the invariant with `debug_assert` (so a
   regression fails in the test suite with a file and a line) and floors/ceils in release, because
   the cost of being wrong is GPUI's panic, not a wrong colour.

**A trap found by the new test, worth recording.** Snapping the boundary set without snapping the
containment test is worse than not snapping at all: the boundary lands at 4, the style is applied by
asking whether `0..4` fits inside the *unsnapped* `0..3`, it does not, and the decoration silently
disappears. `a_decoration_that_splits_a_character_is_snapped_to_it` failed exactly this way on the
first build. `push_composed_highlights` now snaps every overlay range once, up front, and uses the
snapped copy for both jobs.

## 2. Rename with uncommitted changes

`git/command.rs::rename_file_with_commit` refuses when `status_file(from).changed`, and the refusal
arrives *after* the reader has chosen "rename with Git history". The UI turns it into
`Git rename failed`, reconciles, and the rename is simply lost.

The preflight only asked `has_history` (a `git log --follow` probe), which says nothing about the
working tree. What the decision needs is a four-way answer: history preserved / tracked but dirty /
untracked / no commits. That is what `rename_history` returns now, as an enum — so the match in the
UI cannot silently ignore a state.

Behaviour:
* `Preserved` → the existing prompt (both choices valid).
* `Dirty`, `Untracked`, `NoHistory` → no prompt, plain rename, and a notice that names the reason.
* A `git mv`/commit that fails anyway (a race, a lock) rolls back as before and then **performs the
  plain rename**, returning `RenameOutcome::Plain` with the reason. The rename never depends on Git.

## 3. Follow centres only when it has to

`request_sidebar_reveal_for_active_file` arms `pending_sidebar_reveal_center = true` on every
activation, so a click on a row that is already on screen re-centres the list. The decision needs
geometry, which only exists at paint time, so the *strategy* travels instead of a boolean:
`SidebarReveal { file_id, strategy }` with `RevealStrategy::{CentreIfOffscreen, Centre}`.
The two booleans became one value because a pair of fields is a pair that can disagree. There is no
`Nearest` variant: "reveal with the minimum scroll" never centres, so a row that arrives from a tab
switch lands at the very edge — visible and unreadable.

`row_rect_is_visible` is the rule as pure geometry (so it is testable without a window, and
`following_reveals_a_row_only_when_the_viewport_does_not_hold_it` drives it), and
`fixed_row_list_item_is_visible` supplies the two rects. A row that is not materialised has no bounds
and is therefore not visible — which is the right answer for a row far outside the overdraw.

## 4. Auto-commit ladder

`next_git_auto_commit_interval` cycled 0 → 15 → 30 → 60 → 120 → 360 → 0. The ladder gains 5 and
1440: 0 → 5 → 15 → 30 → 60 → 120 → 360 → 1440 → 0. `git_auto_commit_interval_label` names 1440
"Once a day" instead of "Every 24 hours".

## 5. Spell checker: the 330 ms floor and the half-word

Measured: `/usr/bin/osascript -l JavaScript -e 'ObjC.import("AppKit")…'` takes **331 ms** before it
checks a single word, and `platform::macos::spellcheck_scan` writes a temp file and spawns exactly
that for **every pass**. That is the whole reason the checker never got faster: iteration 82 made
the *scan* incremental, but the floor is the process, not the scan.

Fix: call `NSSpellChecker` in-process through the `objc2-app-kit` bindings this workspace already
depends on (the same family and the same reasoning as the pasteboard reader and the media session,
ADR-0043). Ranges stay UTF-16 — the contract `SpellcheckScan` already states — and the JXA path is
kept as the fallback for a system where the shared checker is unavailable.

The half-word: `rebase_source_ranges_after_edit` keeps a range when the edit lands exactly at its
end (`old_start >= end`), which is right for a separator that *closes* the word and wrong for a
letter that *extends* it — the range then covers the first half of a longer word until the next pass
answers. The predicate that already distinguishes the two cases is `inserted_text_closes_a_word`
(iteration 80); the rebase now asks it.

## Code map

| Area | Files | What changes |
|---|---|---|
| Panic origin | `crates/app/src/spellcheck.rs` | `merge` coordinate spaces, typed |
| Panic composition | `crates/app/src/ui/editor_block.rs` | boundary snapping |
| Panic shaping | `crates/app/src/ui/window/editor_shaping.rs` | invariant + defence |
| Stale underline | `crates/app/src/ui/window/search_helpers.rs` | end-boundary insertion rule |
| Speed | `crates/app/src/platform/macos_spellcheck.rs` (new), `platform/macos.rs`, `Cargo.toml` | in-process `NSSpellChecker` |
| Rename | `git/command.rs`, `git/worker.rs`, `ui/window/git.rs`, `ui/window/mod.rs` | `RenameHistory` + `RenameOutcome` |
| Follow | `ui/window/mod.rs`, `ui/window/editor_scroll.rs` | `SidebarReveal` + visibility |
| Timer | `ui/window/chrome_helpers.rs`, `ui/window/fmt.rs` | ladder + label |
| Audit | `scripts/source-audit.sh` | unsafe exception #3, new guards |

## Risks and things that must not break

* The editor must still paint every decoration (selection, search, find, misspelling, correction)
  exactly as before — the snapping is a no-op on already-aligned ranges.
* `rename_file_with_commit` is the only history-preserving rename; its rollback must still run.
* `ListState` may not be borrowed during a list prepaint. The visibility read happens in the tree's
  render, before the list element is built, which is where `viewport_bounds()` is already read.
* Spell checking must keep working when the shared checker is unavailable (Linux, and a macOS
  without the service): the JXA path stays.

## 6. The backtrace recipe (added on the reader's request)

The crash in item 1 was diagnosed by running the installed binary from a terminal by hand, which is
the only place the panic message is not discarded. That command is now a recipe.

`scripts/run_backtrace.sh`, behind two recipes:

* `just run-backtrace` — builds the **profiling** profile (the one profile with `strip = "none"` and
  `debug = 1`) and runs it with `RUST_BACKTRACE=full`, teeing to `tmp/inkvault-backtrace-<utc>.log`.
* `just run-package-backtrace` — the packaged artifact for this host: `dist/InkVault.app` on macOS,
  `dist/windows-<arch>/InkVault/inkvault.exe`, `dist/InkVault/inkvault` on Linux; `--app PATH` for
  `/Applications/InkVault.app` or any other bundle.

They are two recipes because they answer two questions and only one can name a function. Measured:
the profiling binary has **16 378** symbols matching `inkvault`, the packaged one **0** — the release
profile strips them. So the packaged run proves "the shipped binary still crashes" and the local run
says where.

Details that are easy to get wrong and are handled: the app is quit-or-warned about before launching
(a second copy fights the vault lock and the failure looks nothing like a crash); the first run after
another profile recompiles the dependency graph, so the script says so instead of looking hung; and on
Windows a non-debug build is a GUI-subsystem program with no console at all (`main.rs` sets
`windows_subsystem = "windows"`), so `--profile dev` is the only mode that prints a backtrace there.

## 7. The audit in stripes (added on the reader's request)

`bash scripts/source-audit.sh` took about two minutes. **No single guard was slow** — the slowest was
2.3 s and the tenth was 1.0 s — so the cost was the *number* of processes. Measured composition:

| | |
|---|---|
| guards | 904 |
| searches | ~2704 (`2134` `gq`, `129` `grep_q`, `441` plain `grep`) |
| cost of one search | **35 ms** for `git grep` on the window module; **260 ms** for `grep -R` (this host shims `grep`) |
| forks per guard | one `bash -c`, two `date` (the clock) |
| `TIMING` | `checks=115834ms` of `total=119000ms` |

So ~95 s of the 119 s was searches, ~10 s was the two clock forks, and the rest was `bash -c`
startup. Making any individual guard smarter cannot help; dividing the guards can.

**Second measurement, same day, quieter host** — the primitives are load-sensitive, which is why the
first table overstates them: `git grep` on the window module was 35 ms under load average 53 and
**13 ms** when the host settled. Per-process costs measured directly:

| launch | cost |
|---|---|
| `date +%s%N` (the clock, ×2 per guard) | **6 ms** |
| `bash -c true` (the guard body) | **9 ms** |
| `git grep -q` on the window module | 13 ms |
| `git grep -q` on one file | 11 ms |
| `python3 -c pass` | **79 ms** |
| `python3 -S -c pass` | **17 ms** |
| `grep -qE` one 1.4 MB file (this host shims `grep`) | 104 ms |

Two things fall out of that table. The audit is ~5000 process launches, so it is bound by launch
cost, not by any guard's logic. And **62 ms of every python guard was `site`**: 219 guards × 62 ms is
~13.6 s of the run spent importing nothing.

**What changed.** Three things.

1. **Stripes.** The script is now its own driver. The top-level process runs the preamble once,
   starts N copies of itself with `INKVAULT_AUDIT_STRIPE=k/n`, and each copy runs the guards whose
   index `% n == k`. A worker appends `index ⇥ status ⇥ ms ⇥ label` to a shared results file instead
   of printing; the driver waits for all of them and prints the results **sorted by guard index**, so
   the report is the same 904 lines in the same order as a serial run.
2. **`python3 -S -`** in all 219 heredocs. The guards import only the standard library
   (`pathlib`, `re`, `json`, `hashlib`, `tomllib`, `importlib.util`) and `window_source`; `site`
   contributes nothing they use, and `PYTHONPATH` is on `sys.path` either way. ~13.6 s of the serial
   run, for one flag. Verified by diffing the report: identical.
3. **Four workers by default, not eight** — see the thermal table below. `INKVAULT_AUDIT_JOBS=N`
   overrides, `INKVAULT_AUDIT_SERIAL=1` is the old single-process behaviour.

Nothing was removed — every guard still runs, and the per-guard timing is preserved.

**Why it is safe to run at once.** Every guard only reads. The nine guards whose text contains a
write token (`add`, `commit`, `mv`) contain it inside an assertion *string*; the audit's own
`GIT_OPTIONAL_LOCKS=0` already guarantees it cannot take the index lock. Guard membership is decided
by position in the file, and all 904 `check` calls are unconditional and at column 0, so the index
is the same in every worker.

**A lost guard must not look like a passing one.** Each worker ends by appending `#done ⇥ <count>`,
the number of guards it walked. If a worker dies, the driver sees a non-zero `wait` status *and* a
shortfall between guards walked and guards reported, prints which indices never reported, and exits
1 with `SUMMARY: INCOMPLETE` — no PASS/FAIL count at all. Probed, not assumed: a copy of the script
with `exit 7` inserted on guard 5 (one worker, one stripe) produced
`ERROR: 1 of 4 audit workers exited non-zero`, `ERROR: 904 guards were walked but only 679 reported a
result`, 225 named missing guards, exit 1.

**Measured, same conditions, with `-S`** (this host, 8 cores, one after another in a quiet window):

| workers | wall | CPU (user+sys) | cores busy | energy vs 1 worker |
|---|---|---|---|---|
| 1 | 80.3 s | 79.1 s | 0.98 | 1.00× |
| 4 | 28.2 s | 96.2 s | 3.41 | **1.22×** |
| 8 | 26.1 s | 117.2 s | 4.50 | 1.48× |

**That table is the answer to "why is the laptop at 90 °C".** Parallelism divides the *time*, not the
*work*. Eight workers buy 3.1× the wall clock for 1.48× the energy — a good trade in joules — but the
temperature follows **watts**, and 8 workers mean ~4.5 cores boosting at once against ~1 before.
Eight workers also buy only 8% over four, because this host hands out ~4.2 cores (a CPU probe at the
same moment measured exactly that). So four is where the curve stops paying: 3.4 cores, 2.85× the
speed of serial, 1.22× the energy. Two workers (`INKVAULT_AUDIT_JOBS=2`) is the cool setting: ~45 s,
~1.9 cores, which is the closest thing to the old 65–70 °C profile.

An earlier measurement set (load average 53, before `-S`) gave 120.2 / 67.5 / 51.5 / 44.8 s for
1 / 2 / 4 / 8 workers, with the summed guard time rising 116 s → 324 s. The rise is the workers
queueing for CPU, not serialising on a lock.

**Not cut, and three ideas rejected.** Nothing in the audit was removed.

* **An in-process search server** would answer a pattern in ~0.1 ms instead of 13 ms and take the run
  to a few seconds. Rejected: it moves 2700 assertions from `git grep`'s `regcomp` to Python's `re`,
  and the two disagree on exactly the edge cases these guards are written against.
* **Caching repeated searches** is pointless here — measured: 1927 literal helper calls contain only
  1877 distinct `(pattern, path)` pairs. A 2.6% hit rate is not worth a cache that could go stale.
* **`eval` instead of `bash -c` per guard** would save 904 forks (~8 s). Rejected: one guard that
  calls `exit` or `cd` would take the whole audit with it, and that failure is silent until it is not.
* **One clock read per guard instead of two** (~5 s) needs a state machine that can attribute a
  duration to the wrong guard. Timings are diagnostics, not verdicts; `INKVAULT_AUDIT_TIMING=0`
  already removes both forks for a run that does not need them.

## Check log

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | green |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | green (only the two future-incompat notices for `block`/`proc-macro-error2`, which are not ours) |
| `cargo test --workspace --locked` | **1001 passed, 0 failed** — 597 app + 208 core + the rest; 12 s wall with a warm target dir |
| `bash scripts/source-audit.sh` | **890 PASS / 14 FAIL** in **28 s** (4 workers, `python3 -S`; 80 s at one worker, 26 s at eight); the sorted FAIL list `diff`s empty against a worktree at `b971290`, and the parallel report is `diff`-identical to a serial run, 904 lines in order |
| `cargo deny` | **not-run** — not installed on this machine |

**Why one run took seven minutes.** The gates do not share a feature set: clippy is
`--all-features`, the test gate is the default set, and features are part of cargo's fingerprint for
the whole graph. Switching between them recompiles gpui, blade, resvg and friends from scratch
(≈5–7 min); with a warm target dir the same test command is 12 s and compiles one crate. Nothing is
wrong with the suite — it is the cost of asking for two different feature sets in one iteration. If
the rebuild must be avoided, run the gates in one feature set or accept one rebuild per switch.

**Probes run** (mutate → guard must FAIL → revert): the unsafe-exception guard (a second `unsafe {`),
the rename preflight (the predicate call renamed), the iteration-40 follow guard (both
`strategy: RevealStrategy::CentreIfOffscreen,` sites), the created-file reveal (the `Centre`
strategy), and the flat-reveal guard (`reveal.strategy`). The follow guard **passed while mutated on
the first attempt** — it matched a doc comment in `editor_scroll.rs` — and was re-pinned to the
construction before it was accepted.

**Probe of the new driver** (§7): a copy of the script with `exit 7` on guard 5 kills exactly one
worker of four. The driver must notice, name the guards it never saw, and refuse to print a verdict.
It did: exit 1, `SUMMARY: INCOMPLETE`, 225 named guards.
