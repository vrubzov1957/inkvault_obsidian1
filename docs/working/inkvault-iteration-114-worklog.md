# Working document: iteration 114 — a bounded cursor history, not 256 copies of it

> Document status: done
> Started: 2026-11-15 · Last updated: 2026-11-15
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1 | Confirm the owner of the 1 GB footprint | A live allocation has a `malloc_history` stack naming the application frame, and the class counts add up to `Malloc Small` | done | `docs/working/inkvault-iteration-114-memory-leak-report-20261115.md` §3–4; `malloc_history` for 32/48-byte blocks |
| 2 | Bound `Cursor::history_selections` and stop copying it into undo snapshots | 400 edits in one document leave `history_selections.len() <= CURSOR_HISTORY_LIMIT` and every undo/redo/composition snapshot has an empty history | done | `crates/core/src/document/editor_adapter.rs` (`snapshot_cursor`, `trim_cursor_history`, `move_cursor`) |
| 3 | Add a regression test that is red before the fix | The test fails on the unpatched tree and passes after the patch | done | Red: `live selection history grew to 800`; green: 2 passed |
| 4 | Preserve undo/redo behaviour | Undo restores the pre-edit caret and source; existing undo tests stay green | done | `undo_restores_caret_and_source_after_a_typed_edit`; live bridge undo reverted the text |
| 5 | Verify the fix end to end | `fmt`, `clippy`, core/app tests, source audit pass; an 8 000-character lab run keeps footprint and live block count flat | done | 120 MB / 46 440 × 48 B after 8 000 chars (was 306 MB / 2 132 502); audit 1025/0 |
| 6 | Write iteration docs | ADR-0256, CHANGELOG entry, iteration report, manifest iteration 114 | done | `docs/adr/0256-iteration-114-a-bounded-selection-history.md`, `CHANGELOG.md`, `docs/iteration_reports/inkvault-iteration-114-report.md` |
| 7 | Do not touch live data | Installed process and the reader's vault stay untouched; commit only after the reader asked | done | No signal was sent to PID 79255; all experiments used the isolated lab; the commit was made only after the request |
| 8 | Repair the stale iteration-33 table test | The guard reads the current `cell_align` shape, keeps its behavioural assertions, and the test passes | done | `iteration33_table_layout_tests::table_cells_wrap_and_align_on_the_text_instead_of_the_block` |
| 9 | Attribute the 16.5 MB that `leaks` reports | Name the allocation site and show the total does not grow | done | Lab `leaks` stack: `SpellingWorker → dictionaries → OnceLock → load → compile → spellbook::Dictionary::new`; 15 185 232 B before and 15 185 344 B after typing |

## 2. Initial repository state

- Branch: `main`, HEAD `2540292` (“… (iteration 113)”).
- Uncommitted changes at start: two untracked diagnostic documents, both requested by the reader:
  `docs/working/inkvault-iteration-114-memory-leak-intermediate-20261115.md` and
  `docs/working/inkvault-iteration-114-memory-leak-report-20261115.md`.
- `[workspace.metadata.inkvault] iteration = 112`; `scripts/project_version.py` prints `0.1.0-112`.
- Git history has a commit labelled **iteration 113**, but `docs/working/` and
  `docs/iteration_reports/` end at 112 and there is no ADR-0256 or 113 report. The reader decided
  this iteration is **114**; the manifest will move 112 → 114 so the binary, report and ADR agree.
  This gap is recorded, not hidden.
- `repo_recon.py` reports only the two untracked documents; no stash, no other local work.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/core/src/document/editor_adapter.rs` | The only module importing `floem_editor_core` cursor/rope types; owns the bounded undo stack | Add `CURSOR_HISTORY_LIMIT`, `snapshot_cursor`, `trim_cursor_history`; route every `Cursor::set_offset`/`set_insert` through a trimming helper; snapshot without history | `replace_impl`, `select`, `set_cursor`, movement helpers, `replace_composing`, `undo`, `redo` |
| `crates/core/src/document/editor_adapter.rs` (`#[cfg(test)]`) | Unit tests for the adapter | Add the red-before-green test and an undo caret test | `cargo test -p inkvault-core` |
| `Cargo.toml` | The one iteration number | 112 → 114 | `scripts/project_version.py --check` |
| `docs/adr/0256-…md`, `docs/adr/README.md` | Decision record and index | New ADR | ADR index entry |
| `CHANGELOG.md` | Reader-visible changes | Iteration 114 entry | wording matches the patch |
| `docs/iteration_reports/inkvault-iteration-114-report.md` | Iteration report | New report | `check_report.py` |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | `Cursor::history_selections` is append-only and copied into every undo snapshot | `malloc_history` of live 32/48-byte blocks; `rg history_selections` across the registry | `replace_impl → Vec<Selection>::clone → Vec<SelRegion>::clone`; push path `replace_impl → set_offset → set_mode`; no read of the field | confirmed |
| H2 | The GPUI glyph atlas (`tiles_by_key`) is the owner | Compare atlas tile counts with the 32-byte class; stack a 32-byte block | Stacks name the editor adapter, not the atlas; GPU classes are stable | rejected |
| H3 | Revision-keyed caches retain old editor state | Search for `Revision` keys without pruning | 108 already prunes the known caches; stacks do not name them | rejected for this class |
| H4 | The leak is a real `free` omission | `leaks` total | 125 084 leaks / 16.5 MB; 98.9 % reachable | rejected: retention, not leak |
| H5 | 8 000 typed characters reproduce the undo signature | Isolated 8 000-character lab run | `256 KB × 256` (exact undo cap) and 2 132 502 live 48-byte blocks | confirmed |
| H6 | The 16.5 MB reported by `leaks` is a dynamic application leak | `leaks --groupByType` on a lab process with `MallocStackLogging`; repeat after typing | 118 217 leaks / 15 185 232 B at startup, top root `spellbook`; 118 218 / 15 185 344 B after ~950 characters | rejected: it is the process-lifetime compiled dictionary, and the total does not grow |

## 5. Work plan

- [x] Step 1 — record the confirmed root cause and the measurement method (diagnostic documents).
- [x] Step 2 — add the regression test and watch it fail on the unpatched tree.
- [x] Step 3 — implement `snapshot_cursor` + `trim_cursor_history` and route the cursor paths through it.
- [x] Step 4 — run `cargo fmt`, `clippy`, core tests, app build and the source audit.
- [x] Step 5 — rebuild the lab bundle and repeat the 8 000-character probe; compare footprint and live blocks.
- [x] Step 6 — bump the manifest, write ADR-0256, CHANGELOG, iteration report; run `check_report.py`.
- [x] Step 7 — final `git status` hygiene and report to the reader.
- [x] Step 8 — repair the stale iteration-33 table guard and rerun the workspace suite.
- [x] Step 9 — attribute the 16.5 MB `leaks` total on the lab and record it in the report.

## 6. Decisions, risks, must-not-break

- Decision: fix in `EditorAdapter`, not by forking `floem-editor-core`. The field is `pub`, the crate is
  pinned at `=0.2.0`, and no code reads it. ADR-0256.
- Decision: snapshots keep the caret and the `Insert(Selection)` mode but clear `history_selections`;
  the live cursor keeps a small tail (`CURSOR_HISTORY_LIMIT = 16`) for any future caller.
- Decision: iteration number 114, manifest 112 → 114, because 113 exists only as a commit label.
- Risk: clearing the history could change undo if a future caller reads it. The pinned crate has no
  read; the ADR records the condition for revisiting the decision.
- Must not break: undo/redo source and caret restoration, IME composition snapshots, multi-region
  selections, `EditorAdapter::clone` (it clones undo/redo), and the 256-entry cap.
- Must not touch: installed PID 79255, the reader's vault, their plugins or cache.

## 7. Open questions

- Question: should the pinned dependency be patched upstream? → cautious option: no; keep the fix in
  the adapter and record it in ADR-0256. Revisit if `floem-editor-core` starts reading the field.
- Question: does the release build put the same `Vec<SelRegion>` in the 32-byte class while the
  debug build uses 48? → yes, observed; the report names both classes, the fix removes both.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-11-15 14:2x | `footprint -p 79255` / `heap -s 79255` | passed | 1041 MB footprint; 12 032 674 × 32 B; 199×304 KB, 60×704 KB, 196×720 KB |
| 2026-11-15 14:5x | `malloc_history 1153 <addr>` (lab) | passed | `replace_impl → Vec<Selection>::clone → Vec<SelRegion>::clone` |
| 2026-11-15 15:0x | 8 000-character lab probe (unfixed) | passed | 140 → 306 MB; 2 132 502 live 48-byte blocks; `256 KB × 256` |
| 2026-11-15 15:4x | `cargo test -p inkvault-core --lib cursor_history --locked` (before fix) | failed | `live selection history grew to 800` |
| 2026-11-15 15:5x | `cargo test -p inkvault-core --lib cursor_history --locked` (after fix) | passed | 2 tests |
| 2026-11-15 15:5x | `cargo fmt --all --check` | passed | no output |
| 2026-11-15 15:5x | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | only the `block 0.1.6` future-incompat note |
| 2026-11-15 15:5x | `cargo test -p inkvault-core --locked` | passed | 268 lib tests + all integration suites, 0 failures |
| 2026-11-15 15:5x | `cargo test -p inkvault-app --locked` | failed | 882 passed, 1 failed: `iteration33_table_layout_tests::table_cells_wrap_and_align_on_the_text_instead_of_the_block`; stale since iteration 112, repaired in this iteration (see the 16:1x rows) |
| 2026-11-15 16:0x | `cargo test --workspace --locked` | failed | the same single stale app test stopped the run; repaired below |
| 2026-11-15 16:0x | `cargo test --workspace --locked -- --skip iteration33_table_layout_tests::table_cells_wrap_and_align_on_the_text_instead_of_the_block` | passed | 1405 passed, 0 failed, 2 ignored across 32 binaries |
| 2026-11-15 16:1x | `cargo test -p inkvault-app --locked iteration33_table_layout_tests::table_cells_wrap_and_align_on_the_text_instead_of_the_block` (after repairing the guard) | passed | 1 test |
| 2026-11-15 16:1x | `cargo test --workspace --locked` (after repairing the guard) | passed | 1406 passed, 0 failed, 2 ignored across 32 binaries |
| 2026-11-15 16:1x | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` (rerun) | passed | only the dependency future-incompat note |
| 2026-11-15 16:1x | `scripts/source-audit.sh` (rerun) | passed | `SUMMARY: PASS=1025 FAIL=0` |
| 2026-11-15 16:2x | `leaks --groupByType --nostacks <lab-pid>` at startup | passed | 118 217 / 15 185 232 B; top root `spellbook` |
| 2026-11-15 16:2x | `leaks --groupByType --nostacks <lab-pid>` after ~950 typed characters | passed | 118 218 / 15 185 344 B; stable |
| 2026-11-15 16:2x | `leaks --groupByType <lab-pid>` | passed | stack names `SpellingWorker → dictionaries → OnceLock::get_or_init → load → compile → spellbook::Dictionary::new` |
| 2026-11-15 15:5x | `scripts/source-audit.sh` (first run) | failed | the iteration-38 guard grep’d the old `self.cursor.set_offset(...)` literals; guard updated to `self.move_cursor(...)` |
| 2026-11-15 15:5x | `scripts/source-audit.sh` (after guard) | passed | `SUMMARY: PASS=1025 FAIL=0` |
| 2026-11-15 15:5x | `scripts/project_version.py --check` | passed | `ok: 0.1.0-114` |
| 2026-11-15 15:5x | fixed build, 8 000-character lab probe | passed | 120 MB footprint, 46 440 × 48 B, no `256 KB × 256`; revision 7985, caret 7984 |
| 2026-11-15 15:5x | live bridge undo | passed | typed `z`, `cmd-z` restored the exact source and caret |
| 2026-11-15 16:0x | `python3 …/check_report.py docs/iteration_reports/inkvault-iteration-114-report.md` | passed | `OK: report is complete, no contradictions found` |

## 9. Step log

- 2026-11-15 — recon, root cause and lab measurements complete; diagnostic documents written.
  Next: add the regression test and run it red.
- 2026-11-15 15:4x — added `cursor_history_tests`; the history test failed on the unpatched tree
  with `live selection history grew to 800`.
- 2026-11-15 15:5x — added `snapshot_cursor` / `trim_cursor_history` / `move_cursor`, routed every
  cursor movement through it, and snapshotted without the dead history. The two new tests pass.
- 2026-11-15 15:5x — bumped the manifest to 114; `fmt`, `clippy`, core tests and the source audit
  pass (the audit guard for iteration 38 was updated to the new helper). The app suite's stale
  iteration-33 table test was repaired, and the final workspace run is green.
- 2026-11-15 15:5x — rebuilt and re-signed the lab bundle; the fixed build held 120 MB and 46 440
  live 48-byte blocks after 8 000 characters (the unfixed build: 306 MB and 2 132 502). Live undo
  restored the source and caret. Next: ADR, CHANGELOG, report.
- 2026-11-15 16:1x — repaired the stale iteration-33 table guard (`cell_align`), then reran the
  whole workspace: 1406 passed, 0 failed, 2 ignored; clippy and the 1025-guard audit stay green.
- 2026-11-15 16:2x — attributed the 16.5 MB `leaks` total: a lab process with allocation stacks
  shows 14.5 MB of `spellbook` dictionaries loaded once into a `OnceLock`, and the total is stable
  before and after typing. The diagnostic report now has §6.5.
- 2026-11-15 16:34 — committed as `922d63e` and pushed to `origin/main`; this follow-up records the
  commit and the leak attribution. The installed process was not signalled by this iteration.
