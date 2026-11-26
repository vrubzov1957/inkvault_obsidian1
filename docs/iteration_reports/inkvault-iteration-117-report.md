# Iteration 117 report: stable decoration caches, one code-block pan, menu owners, underscore italics and a dated vault selector

**Project:** InkVault · **Date:** 2026-11-26 · **Working document:** `docs/working/inkvault-iteration-117-worklog.md`

## Status

**PARTIAL**

All seven requested items are implemented and the automated gates are green. The only remaining
verification is live visual/pointer confirmation, which this host cannot provide: the macOS session is
locked (`IOConsoleLocked = Yes`, so GPUI paints no frames) and `ux_probe click` is Windows-only. The
manual steps are recorded below.

## What was done

1. **Cmd+Z / Shift+Cmd+Z no longer blink the spell-check underlines — done.** Undo and redo now read
   the pre-move source through the revision snapshot and rebase `spellcheck_ranges` by the text
   difference, then stamp `spellcheck_revision` with the restored revision, so the revision gate keeps
   painting instead of emptying until the next system pass. Evidence:
   `rebase_spellcheck_cache_across_history` in `crates/app/src/ui/window/spellcheck.rs`;
   `edit_history` in `crates/app/src/ui/window/mod.rs`; the existing `rebase_ranges_by_text` suite.
2. **Find-in-file outlines no longer blink on a keystroke — done.** Every ordinary edit, the command
   edit path and a history move rebase `find.ranges` with the same rule, advance `find.revision`, and
   move `active_index` to the surviving match at or after the old one. Evidence:
   `rebase_find_cache_after_edit`, `rebase_find_cache_across_history`,
   `adopt_rebased_find_ranges` in `crates/app/src/ui/window/find.rs`; test
   `a_rebased_find_set_keeps_naming_the_same_match`.
3. **The Markdown cleanup preview has a scrollbar — done.** The complete-file diff now draws the app's
   vertical scrollbar from the list's own measured extent, including thumb drag and track press.
   Evidence: `ScrollbarKind::TransformDiff` in `crates/app/src/ui/window/mod.rs`;
   `render_transform_preview` in `crates/app/src/ui/window/plugins.rs`.
4. **A code block pans as one block — done.** Each rendered row folds its shaped width into a shared
   block extent; every row clamps the shared offset against that one number, and the wheel handler is
   installed over every row of a wrap-off block and reads the extent at event time. A short row now
   moves with the longest one, and mixed-length selections can pan. Evidence: `CodeBlockOverflow`,
   `code_block_overflow_of`, `code_block_pan_overflow`, `code_block_overflow` in
   `crates/app/src/ui/window/mod.rs`; the row branch in
   `crates/app/src/ui/window/editor_render.rs`; test
   `a_code_blocks_pan_extent_only_grows_within_a_measurement`.
5. **An element keeps the hover ground while its context menu is open — done.** Tree rows, flat rows,
   vertical tabs, horizontal tabs, the document `⋯` control and the sidebar sort control read the
   menu's target and paint `BG_HOVER` while their own menu is open. Evidence:
   `ContextMenuTarget::{owns_tree_row, owns_tab, owns_document_control, owns_sidebar_sort}` in
   `crates/app/src/ui/window/overlays.rs`, and the owner predicates in the five renders.
6. **`_italic_` / `__strong__` render like the asterisk spellings — done.** The display map knows both
   underscore delimiters with CommonMark's intraword prohibition, keeps escapes, nesting and caret
   reveal, and adds `_` to the projection-cache opener set. Evidence:
   `underscore_delimiter_can_open/close` and the delimiter chain in
   `crates/core/src/display_map/builder.rs`; golden tests
   `underscore_emphasis_and_strong_match_their_asterisk_spellings` and
   `underscore_markers_reveal_when_the_caret_touches_them`.
7. **The vault selector is dated and sections the temporary workspace — done.** `remember_vault`
   records `vault_last_opened_unix_ms`; `ordered_vault_entries` puts the active vault first and sorts
   the rest newest-first with a stable fallback; the temporary workspace is excluded from the normal
   list and drawn below its own rule. Evidence: `AppSettings::vault_last_opened_unix_ms` in
   `crates/core/src/session.rs`; `ordered_vault_entries` in
   `crates/app/src/ui/window/vault_paths.rs`; `render_vault_switcher` in
   `crates/app/src/ui/window/mod.rs`; tests `vault_entries_are_newest_first_with_the_active_vault_at_the_top`,
   `vault_entries_without_timestamps_keep_the_recent_order`, and the core timestamp/legacy tests.
8. **Iteration hygiene — done.** Manifest iteration 117, ADRs 0266–0271, ADR index, CHANGELOG, this
   report and the worklog.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/spellcheck.rs` | modified | Rebase the spell cache across undo/redo |
| `crates/app/src/ui/window/find.rs` | modified | Rebase find ranges on edits/history; active-index rule |
| `crates/app/src/ui/window/mod.rs` | modified | History rebase wiring, find edit wiring, `TransformDiff` scrollbar, code-pan cache, menu-owner renders, vault selector sections, manifest-facing comments |
| `crates/app/src/ui/window/editor_render.rs` | modified | Shared block extent and wheel over every code row |
| `crates/app/src/ui/window/plugins.rs` | modified | Scrollbar inside the transform diff container |
| `crates/app/src/ui/window/overlays.rs` | modified | Context-menu target predicates |
| `crates/app/src/ui/window/vault_paths.rs` | modified | `ordered_vault_entries` and its tests |
| `crates/app/src/ui/window/tests.rs` | modified | Code-pan and find-active-index tests |
| `crates/app/src/ui/window/debug.rs` | modified | `code_overflow` in the debug snapshot |
| `crates/core/src/display_map/builder.rs` | modified | `_`/`__` delimiters, intraword rule, cache-key opener |
| `crates/core/src/session.rs` | modified | Persisted last-opened timestamps and tests |
| `crates/core/tests/display_map_golden.rs` | modified | Two underscore golden tests |
| `Cargo.toml` | modified | Iteration 117 |
| `scripts/source-audit.sh` | modified | Two guards now check the selector helper and scope the diff list's measured scrollbar |
| `docs/adr/0266..0271-*` | new | Six decisions |
| `docs/adr/README.md` | modified | ADR index |
| `CHANGELOG.md` | modified | Reader-visible summary |
| `docs/working/inkvault-iteration-117-worklog.md` | new | Iteration memory |
| `docs/iteration_reports/inkvault-iteration-117-report.md` | new | This report |

## Key decisions

- Undo/redo rebase decoration caches by the text difference rather than extending the core editor
  with an undo outcome — ADR-0266.
- The cleanup diff uses GPUI's measured list extent, not a fixed row pitch — ADR-0267.
- A code block's pan extent is one measured number shared by every row and the wheel — ADR-0268.
- A context menu's owner keeps the hover ground; the target, not the pointer, decides — ADR-0269.
- Underscore emphasis follows CommonMark's intraword rule; cross-line `_` is out of scope — ADR-0270.
- The vault selector sorts by persisted opening time and gives the temporary workspace its own rule —
  ADR-0271.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just check-compile` | passed | Workspace, all targets |
| `just fmt-check` | passed | After the last edit |
| `just clippy` | passed | `-D warnings` |
| `just test` | passed | 908 app tests, 273 core tests (2 ignored), every crate and doc test, 0 failures |
| `just audit-source` | passed | `SUMMARY: PASS=1027 FAIL=0` |
| `scripts/i18n_catalog.py --check --coverage` | passed | Every catalog covers all 1006 message ids |
| `scripts/project_version.py --check` | passed | `0.1.0-117` |
| `bash ./scripts/cargo_toolchain.sh --run build -p inkvault-app --locked` | passed | Debug binary built for the live check |
| live debug-bridge probe | not run | The macOS session is locked (`IOConsoleLocked = Yes`), so GPUI paints no frames; `ux_probe click` is Windows-only. The snapshot gained `code_overflow` so the probe can be repeated on an unlocked session. |

**Pre-existing errors** (existed before the iteration, verified on the base commit):

- none. The working tree was clean at `445e17f` and every gate passed before the changes.

**Fixed errors and their regression tests** (test failed before the fix):

- None of these tests existed before the change; each was written against the new rule:
  `a_rebased_find_set_keeps_naming_the_same_match`,
  `a_code_blocks_pan_extent_only_grows_within_a_measurement`,
  `vault_entries_are_newest_first_with_the_active_vault_at_the_top`,
  `vault_entries_without_timestamps_keep_the_recent_order`,
  `underscore_emphasis_and_strong_match_their_asterisk_spellings`,
  `underscore_markers_reveal_when_the_caret_touches_them`.

## Commands

```bash
# build and check
just check-compile
just fmt-check
just clippy

# tests
just test
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-core --test display_map_golden underscore

# source guards, i18n and version
just audit-source
python3 scripts/i18n_catalog.py --check --coverage
python3 scripts/project_version.py --check

# debug binary for the live probe
bash ./scripts/cargo_toolchain.sh --run build -p inkvault-app --locked
```

**Manual verification:**

1. Start `target/debug/inkvault --debug-bridge 7433 <vault>` on an unlocked session and open a note
   with a misspelled word.
2. Type a word, wait for the underline, press `Cmd+Z`, then `Shift+Cmd+Z`; the underline must not
   vanish and return on either move.
3. Open Find in file, type a query that yields several hits, then type in the note; the other hit
   outlines must stay on screen on the keystroke, and the active hit must remain a real match.
4. Run the Markdown cleanup plugin, open the before/after preview on a long file, and drag the
   scrollbar thumb or click its track.
5. Turn code wrapping off and pan a block sideways with the trackpad over a short line; every line of
   the block must move together, including a selection of mixed-length lines.
6. Right-click a file row, a tab, the document `⋯` and the sidebar sort control; each owner must keep
   a hover ground while its menu is open.
7. Put `_italic_`, `__bold__` and `snake_case_name` in a note; the first two must hide their markers
   and style the run, the third must stay literal.
8. Open the vault selector; the current vault is first, the rest follow by last-opened time, and the
   Temporary files row sits below its own rule.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Live visual check of items 1–7 | The host's macOS session is locked, so the window paints no frames; the probe cannot click on macOS either | Prior iterations 116 recorded `frames: 0` and `IOConsoleLocked = Yes`; the same condition was checked again on 2026-11-26 |
| Wheel/trackpad check of the code pan | `tools/ux-probe` has no wheel command, and the pointer cannot be driven on this host | `tools/ux-probe/README.md` command list |
| Drag/click check of the cleanup scrollbar and the menu owner | Pointer interaction needs the unlocked session and, for clicks, a Windows host | `tools/ux-probe/README.md` |
| Visual check of the two underscore golden tests | Style ids are asserted in the display map; pixels need the window | `crates/core/tests/display_map_golden.rs` |

## Notes for the next iteration

- Repeat the eight manual steps on an unlocked session. The snapshot now exposes `code_overflow` next
  to `code_scroll_x` and `code_block_wrap`, so item 4 can be measured from the state channel even
  without a wheel probe.
- The code-block extent is built from painted rows, not a whole-block shaping pass. A block whose
  widest line has never been on screen offers the range of the widest line seen so far; the extent only
  grows within one revision. If a reader reports a first-gesture stop short, a bounded pre-measure of
  the longest visible line is the next step.
- `find` still re-queries on every document revision. The rebase keeps the outline stable, but a very
  large note still pays one worker request per keystroke; a debounce is a separate design question.
