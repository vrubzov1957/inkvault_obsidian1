# Iteration 84 report — the crash on deleting text, a spell checker that stops paying for a process, and a rename that never depends on Git

**Date:** 2026-10-19
**Baseline:** `b971290` (iteration 83 correction), clean tree.
**Scope:** five reader reports, one of which turned out to be a process-killing panic caused by the
incremental spell-check pass added two iterations earlier.

---

## Headline

| Item | Before | After |
|---|---|---|
| Deleting text in a mixed-script note | `SIGABRT` inside GPUI's `layout_line`, every time | no panic; the range is either dropped or snapped to a character |
| A spell-check pass | **331 ms** of `osascript` launch before any work | in-process `NSSpellChecker`; the three live tests take 0.15 s together |
| Rename with uncommitted changes | `Git rename failed`, rename lost | rename happens, notice names the reason history was not kept |
| Follow-the-file | re-centres on every activation | centres only a row the viewport does not hold |
| Auto-commit periods | 15 min … 6 h | 5 min … once a day, both labelled |
| The source audit | 119–175 s, serial | **28 s**, four stripes + `python3 -S`, byte-identical report (§10) |

**Gates:** `cargo fmt --check` green; `cargo clippy --workspace --all-targets --all-features
--locked -- -D warnings` green; `cargo test --workspace --locked` green — **1001 passed, 0 failed**
(597 app + 208 core + the rest), 12 s wall with a warm target directory; `bash
scripts/source-audit.sh` — **890 PASS / 14 FAIL**, the FAIL set byte-identical to a baseline worktree
at `b971290` (`diff` of the sorted FAIL lines is empty). `cargo deny` is not installed on this
machine → **not-run**, not passing.

One gate run took ~7 minutes and that is worth naming so it is not mistaken for a slow suite: clippy
runs `--all-features` and the test gate runs the default set, and features are part of cargo's
fingerprint for the whole dependency graph, so switching between them recompiles gpui, blade and
resvg from scratch. The same test command against a warm target directory is 12 s and compiles one
crate.

---

## 1. The panic: "deleting text closes the app"

### 1.1 Getting a stack trace at all

Both crash reports are `SIGABRT` with the panic machinery at the top and ten levels of recursion over
a seven-frame cycle. The release profile is `strip = "symbols"`, so `atos` had nothing to resolve.
The way in was to run the **installed** binary from a terminal, which is the only place the panic
message is not discarded:

```
thread 'main' panicked at gpui-0.2.2/src/platform/mac/text_system.rs:448:57:
end byte index 29 is not a char boundary; it is inside 'н' (bytes 28..30 of string)
```

### 1.2 The mechanism, with the arithmetic

`text_system.rs:448` is:

```rust
let text = &text[ix_converter.utf8_ix..][..run.len];
```

`TextRun::len` is a byte count, and `advance_to_utf8_ix` floors the *start* to a boundary, so the end
is the only thing that can be wrong — and the end is our run length.

The run length came from `SpellcheckMemory::merge` (iteration 82). It kept `self.ranges` in the
**old** text's coordinates and computed `window` in the **new** text's, then compared them:

```rust
} else if range.start.0 >= window.end {
```

With a deletion, `delta < 0`, so `window.end` sits `delta` bytes before the position it describes.
Every range whose old start fell in `[window.end, window.end - delta)` — ranges the window had *just
re-scanned* — was classified "entirely after the window" and shifted by `delta` instead of dropped.
Delete one ASCII byte in front of Cyrillic and every later range moves by −1; in a two-byte script
every odd offset is inside a character. The next render handed GPUI a run ending at 29 inside `'н'`.

That also explains the second report ("opening another note", once): a stale answer for a document
whose text had moved, rebased through the same window.

### 1.3 The fix, and why it is three layers

1. **Origin.** `ScanWindow` is a struct, not a `Range`. `before(delta)` is the only way into the
   remembered text's coordinates, and it is called once, at the top of `merge`. A plain range cannot
   be passed where a window is expected — during this build that type check rejected a stale test
   call site, which is precisely the class of mistake that produced the panic. The shift itself is
   guarded: non-empty, inside the new text, on character boundaries, or dropped.
2. **Composition.** `push_composed_highlights` takes the run's `&str` instead of its length, and snaps
   every boundary with `floor_char_boundary` / `ceil_char_boundary`.
3. **Shaping.** `editor_shaped_text_runs` floors and ceils in release, and under
   `#[cfg(debug_assertions)]` asserts that every run boundary is a character boundary and that the
   runs cover the row exactly.

### 1.4 The trap the new test caught

The first build snapped the *boundary set* but left the *containment test* against the raw range:
the boundary landed at 4, the style was applied by asking whether `0..4` fits inside `0..3`, it does
not, and the decoration vanished — no wave at all, which is worse than the panic because it is
silent. `a_decoration_that_splits_a_character_is_snapped_to_it` failed exactly this way.
`push_composed_highlights` now snaps every overlay range once, up front, and uses the snapped copy
for both jobs.

## 2. The spell checker: 331 ms before the first word

Measured on this machine:

```
/usr/bin/osascript -l JavaScript -e 'ObjC.import("AppKit"); …'   →  331 ms
```

`platform::macos::spellcheck_scan` wrote a temporary file and spawned exactly that for **every
pass**. Iteration 82 optimised the scan; the scan was never the floor.

`crates/app/src/platform/macos_spellcheck.rs` drives `NSSpellChecker::sharedSpellChecker()`
in-process. The algorithm is the bridge's, unchanged and deliberately so:

* whole-document language identification is **off** (it settles on one dominant language and flags
  every word of the other script);
* the text is split into runs of one Unicode script;
* each run is checked against every installed dictionary for that script;
* a token is misspelled only where **every** dictionary agrees.

Ranges stay UTF-16 — the checker's own unit and what `SpellcheckScan` documents. The JXA bridge
remains as the fallback, logs a warning when used, and is the path the 331 ms number was measured
against.

**This is the workspace's third audited `unsafe` exception.** The scan entry point takes an
out-parameter for the word count; null is what the bridge passed. One `unsafe {` in the file, pinned
by path, bounded by the audit against `transmute`, `mem::forget`, `as *mut`, `as *const` and
`from_raw_parts`.

### 2.1 The stale half-word

`rebase_source_ranges_after_edit` kept a range when the edit landed exactly at its end. That is right
for a separator that *closes* the word and wrong for a letter that *extends* it — the range then
covered the first half of the longer word until the next pass answered. The rebase now asks
`inserted_text_closes_a_word`, the predicate iteration 80 already introduced.

## 3. Rename with uncommitted changes

`rename_file_with_commit` refused when `status_file(from).changed`, and the refusal arrived **after**
the reader had chosen "rename with Git history". The UI reported `Git rename failed`, reconciled, and
the rename was lost.

The preflight now answers a four-state `RenameHistory`:

| State | Behaviour |
|---|---|
| `Preserved` | the existing prompt; both choices valid |
| `Dirty` | plain rename, notice "it has uncommitted Git changes" |
| `Untracked` | plain rename, notice "it is not committed to Git yet" |
| `NoCommits` | plain rename, notice "Git has no commit that holds it" |

`RenameOutcome::{Committed, Plain { reason, detail }}` makes "renamed without history" a typed
success. A `git mv` failure after the move began rolls back and performs the plain move; a commit
failure does the same. The rename never depends on Git succeeding.

## 4. Follow-the-file

`pending_sidebar_reveal_center: bool` and `pending_sidebar_reveal: Option<FileId>` were two fields
that could disagree. They are now one value, `SidebarReveal { file_id, strategy }`:

* `CentreIfOffscreen` — follow-the-file and the toolbar reveal;
* `Centre` — a row the app just created, where showing that it exists is the point.

`row_rect_is_visible` is the rule as pure geometry, so it is testable without a window;
`fixed_row_list_item_is_visible` supplies the two rects from the last painted layout. A row outside
the materialised window has no bounds and is therefore not visible — the case that most needs
revealing.

## 5. Auto-commit

`0 → 5 → 15 → 30 → 60 → 120 → 360 → 1440 → 0`. The last rung and its label now read the same
constant (`AUTO_COMMIT_ONCE_A_DAY_MINUTES`), so "Once a day" cannot outlive the step it names. The
first attempt at this failed to compile — `24 * 60` is an expression, not a pattern — which is the
compiler making the same point.

---

## 6. What the compiler can and cannot hold

The reader asked for the build to catch what is catchable early. Three things became compile-time:

* **`ScanWindow`** — the coordinate-space mix-up is now a type error at the call site (demonstrated:
  a stale `Range` call site was rejected during this build).
* **`RenameHistory` / `RenameOutcome`** — a `match` over the states cannot silently ignore one; a new
  state is an error at every decision site.
* **`RevealStrategy`** — one value instead of two fields that could disagree.

Two things cannot be compile-time and are enforced elsewhere: byte alignment of a decoration (the
`&str` argument plus snapping plus the debug assertion) and "every dictionary agrees" (a live test
against AppKit, which is the only way to know the FFI call is the right one).

## 7. Guards

| Guard | Change | Probe |
|---|---|---|
| unsafe-code exceptions | two modules → three; the spell-check module must contain exactly one `unsafe {` and none of the five raw-pointer constructs | a second `unsafe { }` added → **FAIL** |
| Git rename preflight checks file history | `GitRequest::HasHistory` → `GitRequest::RenamePreflight` + `RenameHistory` + `preserves_history()` in the UI | predicate call renamed → **FAIL** |
| Iteration 40 sidebar follow | `pending_sidebar_reveal_center` → `strategy: RevealStrategy::CentreIfOffscreen,` + `reveal_fixed_row_list_item` | both construction sites mutated → **FAIL** |
| Iteration 65 created file revealed | `Some(file_id)` + `_center = true` → `Some(SidebarReveal { … })` + `strategy: RevealStrategy::Centre,` | the strategy mutated → **FAIL** |
| Iteration 67 flat row height | `center_fixed_row_list_item(…)` → `reveal_fixed_row_list_item(…, reveal.strategy)` | `reveal.strategy` mutated → **FAIL** |

**The follow guard's first version was vacuous and the probe said so.** It asserted
`gq -q "RevealStrategy::CentreIfOffscreen"` over the whole `window` directory — and that literal also
appears in a *doc comment* in `editor_scroll.rs`, so the guard passed with both construction sites
mutated. It now pins the construction (`strategy: RevealStrategy::CentreIfOffscreen,`, fixed-string
search). This is the second iteration in a row where the probe caught a guard that named an invariant
it did not test.

## 8. Tests added

| Test | What it pins |
|---|---|
| `spellcheck::a_range_the_window_rescanned_is_dropped_not_shifted` | a deletion in Cyrillic drops the window's ranges instead of shifting them |
| `spellcheck::a_range_after_the_window_moves_by_the_edit_length` | the shift still happens where it should |
| `editor_block::a_decoration_that_splits_a_character_is_snapped_to_it` | a range ending inside `р` yields boundary-aligned runs and a wave covering the character |
| `window::spellcheck_rebase_drops_a_range_when_the_boundary_keystroke_extends_the_word` | the stale half-word |
| `macos_spellcheck::script_runs_split_at_the_script_change` | run partitioning |
| `macos_spellcheck::a_cyrillic_dictionary_is_not_offered_to_latin_text` | dictionary selection |
| `macos_spellcheck::the_shared_checker_flags_a_typo_and_accepts_a_word` | the live AppKit call |
| `fmt::the_auto_commit_cycle_reaches_five_minutes_and_a_day_and_returns_to_off` | both new periods and the return to off |
| `fmt::the_last_rung_is_named_once_a_day` | the label reads the ladder's constant |
| `window::following_reveals_a_row_only_when_the_viewport_does_not_hold_it` | the visibility geometry, including the exact-fit and sub-pixel cases |

## 9. Open items

* `cargo deny` is absent → reported **not-run**.
* The 14 audit failures are the baseline's; they are inherited and untouched, including
  `Iteration 59 following centres the list …`, which was already red before this iteration and is
  *not* the behaviour item 3 changed (that guard asserts the centring path still exists for the
  toolbar reveal).
* The spell checker's debounce floor (140 ms) is unchanged. With the launch gone, the next visible
  latency is the pass itself on a long note, which the incremental window already bounds.

## 10. The audit runs in stripes

Added on the reader's request after the commit: the audit took about two minutes and the ask was
15–30 s *without* cutting what it checks.

**Where the time went.** Not in any guard — the slowest was 2.3 s. The run is 904 guards making
~2704 searches, and one search is a `git grep` process at 13–35 ms depending on what else the host is
doing (the system `grep` here is shimmed and costs 104–260 ms, which is why the index-backed backend
was chosen in an earlier iteration). `TIMING` said `checks=115834ms` of `total=119000ms`: ~95 s of
searches, ~10 s of clock forks, the rest `bash -c` startup. The audit is ~5000 process launches, so it
is bound by launch cost, not by any guard's logic.

**What changed.** Three things, none of them a guard.

1. **Stripes.** The script drives itself: the top-level process runs the preamble once and starts N
   copies with `INKVAULT_AUDIT_STRIPE=k/n`; a worker runs the guards whose index `% n == k` and
   appends `index ⇥ status ⇥ ms ⇥ label` to a shared results file; the driver prints them sorted by
   index, so the report is the same 904 lines in the same order.
2. **`python3 -S -`** in all 219 heredocs — 62 ms of every python guard was `site` (79 ms → 17 ms
   measured), ~13.6 s of the serial run for one flag.
3. **Four workers by default, not eight**, because eight buys 8% and costs 50% more energy (table
   below). `INKVAULT_AUDIT_JOBS` overrides, `INKVAULT_AUDIT_SERIAL=1` restores one process.

**No guard was removed and no assertion weakened.**

**Two properties that had to be proven, not asserted.**

1. *Same verdicts.* The parallel report is `diff`-identical to a serial run — 904 lines, same order,
   same 890/14.
2. *A lost guard cannot pass.* Each worker appends `#done ⇥ <guards walked>`; a shortfall against the
   guards reported makes the driver name the missing indices and exit 1 with
   `SUMMARY: INCOMPLETE` instead of printing a PASS/FAIL count. Probed with a copy whose guard 5 does
   `exit 7`: `1 of 4 audit workers exited non-zero`, `904 walked but only 679 reported`, 225 named
   guards, exit 1.

**Measured, same conditions, with `-S`** (8 cores, runs back to back in a quiet window):

| workers | wall | CPU (user+sys) | cores busy | energy vs 1 worker |
|---|---|---|---|---|
| 1 | 80.3 s | 79.1 s | 0.98 | 1.00× |
| 4 | 28.2 s | 96.2 s | 3.41 | **1.22×** |
| 8 | 26.1 s | 117.2 s | 4.50 | 1.48× |

An earlier set, taken at load average 53 and before `-S`, gave 120.2 / 67.5 / 51.5 / 44.8 s for
1 / 2 / 4 / 8 workers, with summed guard time rising 116 s → 324 s — the workers queueing for CPU,
not a lock.

**Why the machine now runs hot.** Parallelism divides the *time*, not the *work*. Eight workers buy
3.1× the wall clock for 1.48× the energy — a good trade in joules — but temperature follows **watts**,
and eight workers mean ~4.5 cores boosting at once against ~1 before. That is the 70 °C → 90 °C. It
is also invisible in a task manager because the load is ~5000 processes that each live 10–30 ms: the
aggregate CPU graph shows it, the per-process list never will. Eight workers also buy only 8% over
four, because this host hands out ~4.2 cores, so **four is the default** (`INKVAULT_AUDIT_JOBS=2` is
the cool setting at ~45 s and ~1.9 cores; `=8` is for a machine with headroom).

**Second change: `python3 -S`.** 62 ms of every python guard was `site` doing nothing the guards use
(79 ms → 17 ms per launch, measured), and there are 219 of them: ~13.6 s of the serial run for one
flag. The guards import only `pathlib`, `re`, `json`, `hashlib`, `tomllib`, `importlib.util` and
`window_source`; `PYTHONPATH` is on `sys.path` either way. Verified by diffing the report against the
run before it: identical.

**Not cut, and three ideas rejected.**

* **Caching repeated searches** — 1927 literal helper calls hold only 1877 distinct
  `(pattern, path)` pairs (2.6%); not worth a cache that could go stale.
* **`eval` instead of `bash -c` per guard** would save 904 forks (~8 s), but one guard calling `exit`
  or `cd` would take the whole audit with it.
* **One clock read per guard instead of two** (~5 s) needs a state machine that can attribute a
  duration to the wrong guard; timings are diagnostics, and `INKVAULT_AUDIT_TIMING=0` already removes
  both forks.

And the one still on the table if it ever matters: an in-process search server (~0.1 ms per query
instead of 13 ms) would take the run to a few seconds, but it moves 2700 assertions from `git grep`'s
`regcomp` to Python's `re`. A gate that is fast because it answers a slightly different question is
worse than one that takes 28 s.
