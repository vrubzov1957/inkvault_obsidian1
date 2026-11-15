# Iteration 114 report: a bounded selection history

**Project:** InkVault · **Date:** 2026-11-15 · **Working document:** `docs/working/inkvault-iteration-114-worklog.md`

## Status

**SUCCESS**

The 1 GB retention is fixed at its owner: the editor cursor's write-only selection history is now
bounded, and undo snapshots no longer copy it. The regression test failed on the previous tree
(`live selection history grew to 800`) and passes after the patch; an 8 000-character lab run stayed
at 120 MB instead of 306 MB and kept 46 440 live 48-byte blocks instead of 2 132 502.

## What was done

1. **Owner confirmed** — `malloc_history` on an isolated build named
   `EditorAdapter::replace_impl → Vec<Selection>::clone → Vec<SelRegion>::clone` for the live blocks
   and `replace_impl → Cursor::set_offset → Cursor::set_mode` for the push. The installed process
   held 12 032 674 × 32 B plus `199 × 304 KB`, `60 × 704 KB`, `196 × 720 KB`; `196 + 60 = 256` is
   exactly the undo cap. Evidence: `docs/working/inkvault-iteration-114-memory-leak-report-20261115.md` §3–4.
2. **Bounded history and clean snapshots** — `crates/core/src/document/editor_adapter.rs` gained
   `CURSOR_HISTORY_LIMIT = 16`, `snapshot_cursor`, `trim_cursor_history` and `move_cursor`. Every
   `Cursor::set_offset` goes through `move_cursor`; `select` trims after `set_insert`; undo, redo and
   IME composition snapshots use `snapshot_cursor`, which clears the dead history.
3. **Red-before-green regression test** —
   `cursor_history_tests::selection_history_is_bounded_and_undo_snapshots_drop_it` was added before
   the patch and failed with `live selection history grew to 800`. It passes now.
4. **Undo behaviour preserved** —
   `cursor_history_tests::undo_restores_caret_and_source_after_a_typed_edit` passes, and a live
   bridge check typed `z`, ran `cmd-z`, and recovered the exact source and caret.
5. **Verification** — `fmt`, `clippy`, the full core suite, the app suite and the 1025-guard source
   audit were run; the app suite, including the repaired iteration-33 table guard, is green.
6. **Documentation** — ADR-0256, the ADR index, a CHANGELOG entry, the working document and this
   report. The manifest moved from 112 to 114.
7. **Stale table test repaired** — `iteration33_table_layout_tests::
   table_cells_wrap_and_align_on_the_text_instead_of_the_block` had been red since iteration 112:
   it still expected the inline `text_align(match cell.alignment` expression, while the renderer
   computes `cell_align` first. The guard now reads `let cell_align = match cell.alignment` and
   `text_align(cell_align)`; its behavioural assertions (no `whitespace_nowrap`, `flex_col`,
   `justify_center`, the three `TextAlign` arms, the width distribution) are unchanged.
8. **The 16.5 MB `leaks` total attributed** — on the lab process with allocation stacks, `leaks`
   reports 118 217 leaks / 15 185 232 bytes immediately after startup, and the top root is the
   compiled `spellbook` dictionary loaded once into a static `OnceLock`
   (`SpellingWorker::worker_loop → dictionaries → get_or_init → load → compile →
   spellbook::Dictionary::new`). It is stable: 15 185 232 bytes before typing and 15 185 344 bytes
   after about 950 characters. The installed process hides the symbols behind its hardened runtime
   but shows the same shape: 8.4 MB and 2.1 MB roots with 117 000 32-byte children. Recorded in the
   diagnostic report §6.5.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/core/src/document/editor_adapter.rs` | modified | Bounded cursor history, snapshot helper, one movement wrapper, and two regression tests |
| `crates/app/src/ui/window/iteration33_table_layout_tests.rs` | modified | The stale iteration-33 source guard now reads the `cell_align` variable the renderer has used since iteration 112 |
| `scripts/source-audit.sh` | modified | The iteration-38 guard now names `self.move_cursor(...)` instead of the removed `self.cursor.set_offset(...)` literals; its intent is unchanged |
| `Cargo.toml` | modified | `[workspace.metadata.inkvault] iteration` 112 → 114, and the two stale example numbers in the comment |
| `docs/adr/0256-iteration-114-a-bounded-selection-history.md` | new | The decision record for the adapter-level fix |
| `docs/adr/README.md` | modified | ADR-0256 index entry |
| `CHANGELOG.md` | modified | Reader-visible memory fix for iteration 114 |
| `docs/working/inkvault-iteration-114-worklog.md` | new | This iteration's working document |
| `docs/working/inkvault-iteration-114-memory-leak-intermediate-20261115.md` | new | Reader-requested intermediate diagnostic document (written before the patch) |
| `docs/working/inkvault-iteration-114-memory-leak-report-20261115.md` | new | Reader-requested root-cause report (written before the patch) |
| `docs/iteration_reports/inkvault-iteration-114-report.md` | new | This report |

## Key decisions

- Keep the fix in `EditorAdapter` rather than forking `floem-editor-core`; the field is public, the
  crate is pinned at `=0.2.0`, and nothing reads it. ADR-0256.
- Keep a 16-entry tail for the live cursor and clear the field in snapshots; this preserves any
  future caller while bounding both the live cursor and the 256-record undo stack.
- Use iteration **114**. The manifest said 112 and the HEAD commit was labelled 113, but no
  113 worklog, ADR or report exists; the reader chose 114 so the binary, report and ADR agree.
- Repair the stale iteration-33 guard by reading `cell_align` instead of the removed inline match;
  the behavioural assertions stay, so the test still guards wrapping and per-alignment text
  placement rather than being weakened.
- Commit after verification, at the reader's request. The iteration is commit `922d63e`, pushed to
  `origin/main`; the working tree is clean after the documentation follow-up.
- Do not touch the installed process (PID 79255) or the reader's vault. All experiments ran in the
  isolated lab under the opencode temp directory.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `cargo test -p inkvault-core --lib cursor_history --locked` (before the patch) | failed | `live selection history grew to 800` after 400 edits, as expected |
| `cargo test -p inkvault-core --lib cursor_history --locked` (after the patch) | passed | 2 tests, 0 failures |
| `cargo fmt --all --check` | passed | no output |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | only the `block 0.1.6` future-incompatibility note from a dependency |
| `cargo test -p inkvault-core --locked` | passed | 268 lib tests plus all integration suites, 0 failures |
| `cargo test -p inkvault-app --locked` | passed | 883 tests, 0 failures; the stale iteration-33 table guard was corrected during this iteration |
| `cargo test --workspace --locked` | passed | 1406 passed, 0 failed, 2 ignored across 32 test binaries |
| `scripts/source-audit.sh` (first run) | failed | the iteration-38 guard expected the removed `self.cursor.set_offset(...)` literals |
| `scripts/source-audit.sh` (after updating the guard) | passed | `SUMMARY: PASS=1025 FAIL=0` |
| `scripts/project_version.py --check` | passed | `ok: 0.1.0-114 (release 0.1.0, iteration 114)` |
| `cargo build -p inkvault-app --locked` | passed | debug binary built, then re-signed for `get-task-allow` in the lab only |
| 8 000-character lab probe, fixed build | passed | 120 MB footprint, 46 440 × 48 B, no `256 KB × 256`; revision 7985, caret 7984 |
| Live bridge undo on the fixed build | passed | typed `z`; `cmd-z` restored the exact source and caret |
| `leaks --groupByType --nostacks` on the lab at startup | passed | 118 217 leaks / 15 185 232 bytes; top root is `spellbook` |
| `leaks --groupByType --nostacks` on the lab after about 950 typed characters | passed | 118 218 leaks / 15 185 344 bytes; the total is stable |
| `leaks --groupByType` on the lab | passed | stack: `SpellingWorker::worker_loop → dictionaries → OnceLock::get_or_init → load → compile → spellbook::Dictionary::new` |

**Test corrected during the iteration:** `iteration33_table_layout_tests::
table_cells_wrap_and_align_on_the_text_instead_of_the_block` was red on the base commit: it
asserted the inline `text_align(match cell.alignment` form, while `editor_render.rs` has computed
`cell_align` since iteration 112. The guard now checks `let cell_align = match cell.alignment` and
`text_align(cell_align)` and keeps every behavioural assertion. This is a test-only correction; no
product rendering code changed.

**Fixed errors and their regression tests** (test failed before the fix):

- The cursor's unbounded `history_selections` copied into every undo snapshot —
  `cursor_history_tests::selection_history_is_bounded_and_undo_snapshots_drop_it`:
  `crates/core/src/document/editor_adapter.rs` (failed with 800 entries; passes with at most 16).

## Commands

```bash
# core tests and the new regression tests
cargo test -p inkvault-core --locked
cargo test -p inkvault-core --lib cursor_history --locked

# workspace gates
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/source-audit.sh
bash ./scripts/run-python.sh ./scripts/project_version.py --check

# build and run (development)
cargo build -p inkvault-app --locked
cargo run -p inkvault-app -- --debug-bridge 7420 <vault>
```

**Manual verification:**

1. Start the app with `--debug-bridge` on an isolated `HOME` and a lab vault, then open a note.
2. Record `footprint -p <pid>` and `heap -s <pid>`.
3. Type 8 000 characters through the bridge and record the same two commands.
4. Expected after this fix: the footprint stays near its starting value, the 32/48-byte class does
   not grow, and no `256 KB × 256` buffer appears. On the previous build the same input ended at
   306 MB, 2 132 502 live 48-byte blocks, and the exact undo signature.
5. Type one character, run `cmd-z`, and confirm the source and caret return to the previous state.

## Not done and limitations

none

## Notes for the next iteration

- On the next `floem-editor-core` upgrade, check whether it starts reading `history_selections`.
  If it does, the 16-entry trim becomes a visible behaviour and ADR-0256 needs a successor.
- The iteration number has a gap: the manifest moved from 112 to 114 because the commit labelled
  113 carried no worklog, ADR or report. Confirm the intended release number before packaging.
- Remaining memory items are separate: `index.sqlite` (143 MB) plus a 36 MB WAL on disk, about
  118 MB of IOSurface/IOAccelerator, and the process-lifetime spelling dictionary (98 000 blocks,
  about 14.5 MB). `leaks` reports the dictionary as 16.5 MB, but it does not grow; the remaining
  leaked objects are small AppKit items. See the diagnostic report §6.5. None of them is this
  retention.
- The reader's installed process was never stopped, and no user vault, plugin or cache was touched.
