# Iteration 118 report: an honest diff thumb, real cleanup edits, longer rules, formula edges, path copy and per-vault views

**Project:** InkVault · **Date:** 2026-12-04 · **Working document:** `docs/working/inkvault-iteration-118-worklog.md`

## Status

**PARTIAL**

All eight requested items are implemented and the automated gates are green. Two verification gaps
remain: the visual/pointer items (1, 3, 5, 6) were not exercised on a live window in this session, and
a single typed marker sets/removes emphasis but cannot set bold — `Cmd+B` remains the bold chord. The
exact manual steps and the reason are recorded below.

## What was done

1. **The cleanup preview's scrollbar shows the whole file from its first frame — done.** The diff list
   is reset with a uniform 17 px (× `ui_zoom`) row-height hint, so GPUI's
   `max_offset_for_scrollbar` describes every row before the reader scrolls it into measurement. The
   reported near-full-height start, downward jump and shrinking thumb are the old visible-only
   measurement. Evidence: `TRANSFORM_PREVIEW_ROW_HINT_PX` in `crates/app/src/ui/window/mod.rs`;
   `reset_with_uniform_height` in `crates/app/src/ui/window/plugins.rs`; ADR-0272.
2. **Applying an already-clean file no longer claims a preview then “no source change” — done.** The
   supplied `tmp/проксифайр-чатгпт1-20261127.md` reproduced the cause exactly: the cleanup returned
   two `"  " -> "  "` edits for the hard break it deliberately preserves, so the preview highlighted
   unchanged bytes while `apply_batch_as_transaction` correctly answered `Ok(None)`.
   `canonicalize_edits` now receives the source and drops any edit whose replacement equals the bytes
   it replaces, before transport coalescing. Evidence:
   `an_already_clean_hard_break_produces_no_edits`; the repro example over the supplied file now
   reports `noop=0`; ADR-0273.
3. **A typeset inline formula no longer leaves a LaTeX fringe at its edges — done.** The source cover
   now extends `line_height * 0.125`, clamped to 1–3 px, past the measured run on both horizontal
   sides; the vertical band is unchanged so it cannot paint over the neighbouring row. This hides the
   corner of a leading `\` and of the red spell wave. Evidence: `inline_formula_mask_bleed`,
   `inline_formula_mask_bounds`, and the unit test
   `the_formula_cover_bleeds_past_the_measured_run_without_growing_vertically`; ADR-0275.
4. **A line of four or more dashes renders as a horizontal rule, and the cleanup unifies the
   spelling — done.** `markdown::is_thematic_break` accepts any run of three or more `-`/`*`/`_` with
   optional spaces. The paragraph join, the separator command, the editor row's `is_rule` and the
   minimap all call it. The cleanup rewrites the marker run of every `Event::Rule` to `---` while
   preserving indentation, a blockquote prefix and trailing whitespace. Evidence:
   `crates/core/src/markdown/projection.rs`, `crates/app/src/ui/editor_block.rs`,
   `crates/app/src/minimap/worker.rs`, `thematic_break_canonical_edit`; tests
   `a_thematic_break_accepts_any_run_of_three_or_more_markers`,
   `a_rule_longer_than_three_markers_paints_as_a_rule`,
   `thematic_breaks_are_unified_to_three_dashes`; ADR-0273 and ADR-0274.
5. **The tab context menu copies the note's relative path — done.** A new `Copy relative path` row
   reads the tab's file and uses the same `copy_tree_relative_path` helper as the tree; a tab with no
   file dims the row and does nothing. Evidence: `context-tab-copy-relative-path` in
   `crates/app/src/ui/window/overlays.rs`.
6. **The file-tree context menu copies a folder's relative path too — done.** The copy row moved out
   of the file-only group; `Insert into current file` remains file-only because a folder is not
   linkable. Evidence: `context-copy-relative-path` placement in
   `crates/app/src/ui/window/overlays.rs`.
7. **Typing `*` or `_` over a Markdown selection toggles emphasis instead of replacing it — done.**
   The key handler reads the typed marker from `key_char` first (so Shift+8 and Shift+minus work on
   layouts that report `8` / `-` as the key) and calls the existing selection toggle. Code and
   plain-text documents keep literal input. Evidence: the key handler in
   `crates/app/src/ui/window/mod.rs`; `markdown_underscore_wrap_toggles_the_same_selection`; ADR-0276.
8. **The tree-or-flat view can be remembered per vault, behind a setting — done, and it was cheap.**
   `VaultSession::sidebar_flat_files: Option<bool>` plus the opt-in
   `AppSettings::remember_sidebar_view_per_vault`; `preferred_sidebar_flat_files` is the single read
   rule for construction, detour return and settings adoption. Default off is byte-identical to
   iteration 117. Evidence: `crates/core/src/session.rs`,
   `crates/app/src/ui/window/mod.rs`, the new Settings row, and
   `the_per_vault_file_view_preference_is_additive_and_round_trips`; ADR-0277.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/plugins.rs` | modified | Uniform row-height hint for the diff list |
| `crates/app/src/ui/window/mod.rs` | modified | Row hint constant; `*`/`_` key handler; per-vault preferred view/remember |
| `crates/app/src/ui/window/settings.rs` | modified | “Remember the file view per vault” row and adoption/copy behaviour |
| `crates/app/src/ui/window/overlays.rs` | modified | Tab copy path; folder copy path |
| `crates/app/src/ui/window/inline_math.rs` | modified | Formula cover bleed and its geometry test |
| `crates/app/src/ui/editor_block.rs` | modified | `is_rule` uses the shared rule; longer-marker test |
| `crates/app/src/minimap/worker.rs` | modified | Longer marker runs paint as minimap rules |
| `crates/core/src/markdown/projection.rs` | modified | Shared `is_thematic_break` and its test |
| `crates/core/src/markdown/mod.rs`, `crates/core/src/display_map/mod.rs`, `crates/core/src/display_map/builder.rs`, `crates/core/src/document/editor_adapter.rs` | modified | Re-export and use the shared rule; remove the duplicated private predicates |
| `crates/core/src/session.rs` | modified | Per-vault view field, opt-in setting, serde round-trip test |
| `crates/core/tests/editor_properties.rs` | modified | Underscore selection toggle test |
| `crates/markdown-cleanup/src/lib.rs` | modified | No-op edit filter, thematic-break unification, tests |
| `crates/app/assets/locales/ru.json` | modified | Two new message ids |
| `Cargo.toml` | modified | Manifest iteration 118 |
| `docs/architecture/inkvault-iteration-21-editor-transform-note.md` | modified | Iteration-21 decision amended, not erased |
| `scripts/source-audit.sh` | modified | Guards follow the shared rule and the new cleanup test |
| `docs/adr/0272…0277`, `docs/adr/README.md`, `CHANGELOG.md` | new/modified | Decisions and user-visible log |
| `docs/working/inkvault-iteration-118-worklog.md` | new | Iteration memory |

## Key decisions

- The diff list uses a uniform height hint rather than `measure_all`; a complete-file diff can hold
  tens of thousands of rows and must not stall its first paint. ADR-0272.
- A no-op edit is a cleanup bug, not an apply bug: the filter lives at the cleanup boundary so the
  preview, plan and summary agree. ADR-0273.
- Thematic-break recognition has one implementation in core; the independent cleanup crate keeps a
  small equivalent with the same accepted spellings. ADR-0274.
- The formula cover bleeds only horizontally; growing the vertical band would erase a neighbour row's
  descenders. ADR-0275.
- Bold remains `Cmd+B`: a single key event cannot know whether the reader will type a second marker,
  so the typed `*`/`_` gesture covers the emphasis family and the chords keep bold/italic explicit.
  ADR-0276.
- The per-vault view is opt-in and additive; off is the old app-wide behaviour, on treats the vault
  session as authoritative with the app-wide flag as fallback. ADR-0277.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just check-compile` | passed | workspace, all targets; 4m51s cold rebuild |
| `cargo test -p inkvault-markdown-cleanup --locked` | passed | 36 tests, 0 failed |
| `cargo test -p inkvault-core --lib thematic_break` | passed | 3 tests |
| `cargo test -p inkvault-core --test editor_properties underscore_wrap` | passed | 1 test |
| `cargo test -p inkvault-core --lib per_vault_file_view` | passed | 1 test |
| `cargo test -p inkvault-app the_formula_cover_bleeds` | passed | 1 test |
| `cargo test -p inkvault-app a_rule_longer_than_three` | passed | 1 test |
| `just test` | passed | full workspace: 1444 passed, 0 failed, 2 ignored (910 app, 275 core lib + 172 core integration, 36 cleanup, 50 search-index, 1 plugin-runtime) |
| `just fmt-check` | passed | after the last edits |
| `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| `just audit-source` | passed | `SUMMARY: PASS=1027 FAIL=0 TOTAL=86000ms` |
| `scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1008 message ids |
| `scripts/project_version.py --check` | passed | `0.1.0-118` |
| `cargo run --example repro -p inkvault-markdown-cleanup -- tmp/проксифайр-чатгпт1-20261127.md` | passed | before: 2 no-op edits; after: 0 no-ops, 2 real rule edits; the temporary example was removed before the gates |
| live visual/pointer pass | not run | the user's running app and vault were left untouched; no second GUI session was launched |

**Pre-existing errors** (existed before the iteration, verified on the base commit):
- none observed in the base tree; `check-compile` was clean at `edbcebb`.

**Fixed errors and their regression tests** (test failed before the fix):
- The cleanup's unchanged hard break became a preview change — `an_already_clean_hard_break_produces_no_edits` and the corrected `trailing_whitespace_goes_but_an_explicit_hard_break_survives` path.
- `a_thematic_break_accepts_any_run_of_three_or_more_markers` failed for `----` before the shared rule.
- `a_rule_longer_than_three_markers_paints_as_a_rule` failed before `is_rule` used the shared rule.

## Commands

```bash
# build
just check-compile

# tests
just test

# focused tests
bash scripts/cargo_toolchain.sh --run test -p inkvault-markdown-cleanup --locked
bash scripts/cargo_toolchain.sh --run test -p inkvault-core --lib thematic_break
bash scripts/cargo_toolchain.sh --run test -p inkvault-app the_formula_cover_bleeds
```

**Manual verification:**
1. Open a long note, run Markdown Cleanup and press Apply only after reviewing: the preview scrollbar
   thumb should start at a height proportional to the whole file, not almost full, and should track
   the wheel without jumping.
2. Run Partial Cleanup on `tmp/проксифайр-чатгпт1-20261127.md`: the two 72-dash rules become `---`;
   Apply reports a real change (or no preview when only the preserved hard breaks remain).
3. Put a caret beside `$\rightarrow$` in a line: the typeset picture must show no `\` corner at the
   top-left and no red underwave corner at the bottom.
4. Write `----`, `- - -`, `***` and `___` on their own lines: each paints as the same horizontal rule;
   running cleanup changes all of them to `---`.
5. Right-click a tab and a folder row: both menus offer “Copy relative path”, and the clipboard gets
   the vault-relative path.
6. Select a word in a Markdown note and press `*` then `_`; the word becomes `*word*` / `_word_` and a
   second press removes the marker without losing the selection. In a `.txt` file the character is
   still inserted literally.
7. Settings → Interface → “Remember the file view per vault” on; switch one vault to the flat list and
   another to the tree, reopen both: each keeps its own view. Turn it off: both follow the app-wide
   last choice again.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Live window/pointer verification of items 1, 3, 5 and 6 | No second GUI session was launched against the reader's running app; the geometry and menu rows are unit-/source-pinned | manual steps above |
| Bold through a single `*`/`_` key press | A single key event cannot disambiguate `*` from `**`; `Cmd+B` remains bold | ADR-0276 |

## Notes for the next iteration

- The uniform row hint underestimates a diff whose rows mostly soft-wrap; the thumb converges as those
  rows paint. If that is visible on a very wide font, the next step is a per-row wrapped-height estimate
  from the panel width rather than `measure_all`.
- The cleanup now intentionally rewrites `***`/`___` rules to `---`; any older note that used those as
  visual markers will change on the first cleanup, and the preview shows it first.
