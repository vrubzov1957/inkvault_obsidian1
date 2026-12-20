# InkVault iteration 123 — tab chrome polish, undo grouping and reveal, find fixes, and split panes

**Status:** complete · **Version:** `0.1.123` · **Date:** 2026-12-20

## Task

The reader asks for nine fixes and features in one iteration:

1. **Tab icon spacing and label ellipsis.** The tab's trailing controls (speaker, padlock, close)
   must have equal spacing, and a label that does not fit must end with `…`.
2. **Spelling popup close button.** Clicking the popup's `×` must undo/dismiss (the same as
   `Escape`); now the click also falls through to the popup's keep/apply handler.
3. **Vertical tabs setting (cancelled by the reader during the iteration).** The first request asked
   to remove the unused vertical-tabs setting. The reader then corrected this: the vertical tabs
   live in the **right pane** and must stay. All removal edits were reverted; the setting and its
   panel description remain, and the description/localisation must say clearly that this is the
   vertical tab list in the right pane.
4. **Find match outline in code blocks.** In fenced code rows the active match fill is visible but
   the outline of the other matches is missing; draw the same outline overlay as ordinary text.
5. **Undo moves the view.** `Cmd+Z` must move the caret and scroll the editor to the place the
   undone step changed.
6. **Undo granularity.** Typing is currently one undo step per character. Group a typing burst into
   one snapshot by a timer (and explicit boundaries) while keeping a deep history.
7. **Typing caret reveal uses navigation rules.** When text is typed, the viewport correction must
   follow the same rules as arrow-key navigation (minimal travel, index landing, no extra margin).
8. **Find field focus selects all.** Clicking the in-file find field when focus was elsewhere selects
   all text in the field; a second click or an arrow collapses the selection.
9. **Split panes inside a tab.** A tab may hold several file panes side by side (like the terminal
   example). Tab title follows the active pane; the file-list context menu offers "Open in Split"
   in the current tab. Sidebar highlight/reveal and per-pane Read Aloud plans must keep working:
   each pane shows its own TTS player row (pane width) only when that pane has a plan.
   Extra reader rule: a **locked tab locks the pane layout** (no adding, removing or moving panes),
   but the active file inside a pane can still change and the tab title follows it. In split mode
   each pane has its own short header bar below the tab strip, with a close cross at the right.

### Acceptance criteria

| # | Criterion | Initial state |
|---|---|---|
| 1 | Speaker, padlock and close have equal gaps in the horizontal tab row; long tab labels truncate with `…` using measured width. Unit test for the label budget/truncation path. | `mr_1` on glyphs + wide close box; no ellipsis (plain `overflow_hidden` + `whitespace_nowrap`) |
| 2 | Clicking the popup close button runs only the revert handler; clicking the correction text runs keep. Unit test of the popup hit-region action helper. | Close button and whole popup both handle `mouse_down`, handler bubbles to keep |
| 3 | **Cancelled**: vertical tabs stay in the right pane; setting text and localisation describe that location clearly. | Setting + right-pane mode present, with description |
| 4 | Fenced code rows build `find_match_outline_overlay` from `find_match_ranges`/`active_find_match` in both cached and rich paths; unit test that code block preparation carries find ranges and that the row outline helper is shared. | Code branch never calls the outline overlay |
| 5 | After undo/redo the editor reveals the restored caret (sync + ensure visible + queue navigation reveal + start travel). Manual verification steps + unit test for undo restoring cursor. | Undo restores caret snapshot but never scrolls to it |
| 6 | Consecutive single-character typing/deletion edits within `UNDO_COALESCE_WINDOW` share one undo snapshot; pause, cursor movement, explicit edits, newline, IME commit break the group; depth stays 256. Tests cover grouping, timer split, movement split, redo clearing. | Every `replace_impl` pushes a snapshot |
| 7 | Edit-driven caret reveal uses the navigation rule (one code path: `ensure_active_caret_visible`); old edit-only margin/coarse distinction removed; existing reveal tests updated/added. | Edits use `require_current_projection=true` rule, arrows use different rule |
| 8 | Clicking a find field while focus was elsewhere selects all its text; clicking again or arrow key collapses and positions caret. Pure helper tested. | Click always places caret at pointer |
| 9 | `NavigationTab` holds ordered `panes` with `PaneId` and active pane; open in split adds pane to active tab; tab title and sidebar active file follow active pane; panes render side by side (active pane full editor, other panes read-only preview), per-pane Read Aloud plan/player; session persists panes; context menu row added; model + read-aloud keying tests. | One file per tab, no pane model, TTS keyed by tab |

## Initial repository state

- Branch `main`, base commit `8e5cfd5` (iteration 122), working tree clean.
- Version `0.1.122` / iteration 122.
- Gates known pre-existing at base: source-audit two README guards fail; `cargo deny` advisory
  RUSTSEC-2026-0649 on `serde_json 1.0.154`; everything else passes (1470 tests).

## Code map

| File | Responsibility | Planned change |
|---|---|---|
| `crates/app/src/ui/window/mod.rs` | Workspace window, tab bar, editor host, key routing | Tab icon layout + measured ellipsis, vertical tabs removal, find field click focus-select, edit reveal unification, split pane rendering, sidebar/tab follow, data dir |
| `crates/app/src/ui/window/text_measure.rs` | `trailing_ellipsis_to_width` | Reuse for tab labels |
| `crates/app/src/ui/spelling_popup.rs` | Correction popup geometry and markup | Separate keep/revert hit regions; pure action helper + tests |
| `crates/core/src/session.rs` | `AppSettings`, `RightPaneMode`, `SessionTab` | Remove `vertical_tabs`/`Tabs`; add `SessionPane` list on `SessionTab` |
| `crates/app/src/ui/window/settings.rs`, `fmt.rs`, `right_pane.rs`, `filter_field.rs` | Settings UI, labels, right pane, filter targets | Remove vertical tabs references |
| `crates/app/src/ui/window/editor_render.rs` | Block renderer, code branch | Add find outline overlay in code rows |
| `crates/app/src/ui/window/find_helpers.rs` | Find overlays/helpers | Shared outline helper; unit tests |
| `crates/core/src/document/editor_adapter.rs` | Undo history, cursor movement | Timer-grouped undo snapshots + tests |
| `crates/app/src/ui/window/mod.rs` (edit_history, reveal) | Undo/redo command, reveal passes | Scroll to undo site; one navigation reveal rule for edits and arrows |
| `crates/app/src/ui/window/find.rs` | Find bar fields | Select-all on focus acquisition + helper test |
| `crates/app/src/models/vault_model.rs` | Tabs/navigation | `PaneId`, `TabPane`, multi-pane tabs, split/activate APIs, session sync, tests |
| `crates/app/src/ui/window/read_aloud.rs` | Per-tab TTS plans/player | Key plans/panel/player by `PaneId`; tab marker aggregates panes; per-pane player renderer |
| `crates/app/src/ui/window/overlays.rs` | Context menu | "Open in Split" action for file rows |
| `scripts/source-audit.sh` | Behavior guards | Retire vertical-tab guards; add iteration 123 guards |
| `docs/adr/0290-...md`, `CHANGELOG.md`, manifests | Docs/version | Record decisions and version `0.1.123` |

## Hypotheses and checks

| # | Hypothesis | Check | Result | Conclusion |
|---|---|---|---|---|
| H1 | Popup close click applies because the popup-root `on_mouse_down(Left, on_keep)` bubbles after the child `on_revert`. | `spelling_popup::render_popup`: root has `on_keep`, close child has `on_revert`. | Confirmed in code | Move keep handler to the correction text and add pure hit-region test |
| H2 | Find outlines missing in code blocks because the `is_code` branch never calls `find_match_outline_overlay`, while active fill is part of `prepared.paint`. | `editor_render.rs` code branch builds decoration layers only; non-code branches call overlay. | Confirmed in code | Add overlay in code content; share helper |
| H3 | Undo does not scroll because `edit_history` only calls `sync_reveal_to_active_cursor` and never reveals/travels. | `edit_history` lacks ensure/queue/start calls except replace reveal. | Confirmed in code | Reveal restored caret with navigation rule |
| H4 | Undo is per-character because `replace_impl` always pushes a snapshot. | `replace_impl` pushes when `record_undo`; `insert` -> `replace`. | Confirmed in code | Coalesce typing bursts in adapter |
| H5 | Edit and arrow reveal diverge because `reveal_active_caret(require_current_projection)` has two rules (margin + shaped-only for edits). | `reveal_active_caret` branches on `navigation`. | Confirmed in code | Single navigation rule for all caret reveals |
| H6 | Find field click always places caret because `begin_find_field_pointer` ignores prior focus. | `begin_find_field_pointer` always `set_focused_selection(offset, offset)`. | Confirmed in code | Select all when focus newly acquired |
| H7 | Splits need a pane layer because tabs own one navigation flow and read-aloud keys are `TabId`. | `NavigationTab.current_file`, `ReadAloudPanel(HashSet<TabId>)`, `read_aloud_tab: Option<TabId>`. | Confirmed in code | Add `PaneId`/`TabPane`, key TTS by pane, per-pane player |

## Work plan

- [x] 1. Working document (this file).
- [x] 2. Item 2: spelling popup keep/revert hit regions + tests.
- [x] 3. Item 1: tab spacing + measured ellipsis + tests.
- [x] 4. Item 3: cancelled after reader correction; vertical tabs restored and note clarified.
- [x] 5. Item 4: find outline in code rows + tests.
- [x] 6. Item 6: timer-grouped undo snapshots + tests.
- [x] 7. Item 5: undo/redo reveal to change site.
- [x] 8. Item 7: unify caret reveal rule for typing and arrows.
- [x] 9. Item 8: find field focus select-all + tests.
- [x] 10. Item 9: pane model, session, TTS per pane, split rendering, context menu, tests.
- [x] 11. Version bump, ADR-0290/README, CHANGELOG, i18n.
- [x] 12. Gates and iteration report.

## Decisions, risks, must-not-break

- **Split scope:** active pane renders the full editor; other panes in the same tab render a
  read-only projected preview of their file and become the active editor when clicked. This keeps
  the single-window editor machinery intact while giving true side-by-side panes and per-pane
  Read Aloud rows. Recorded as a limitation if direct editing in an unfocused pane is expected.
- **TTS keying:** plans, panel rows and the live player owner move from `TabId` to `PaneId`; a tab
  marker aggregates its panes so the strip still shows whether anything in that tab speaks.
- **Undo grouping:** only single-character insertions and single-grapheme deletions coalesce, within
  a 1.2 s window, and only while the caret has not moved elsewhere. Programmatic/transactional edits
  and newline always start a new step.
- **Must not break:** sidebar active-file highlight and reveal in tree/flat views; session
  persistence backwards compatibility; lock/colour tab behavior; find bar steppers; source-audit
  guards for unrelated iterations; i18n coverage.

## Open questions

- Direct editing in a non-focused pane requires one editor state per pane; this iteration focuses
  the pane on click and keeps the active pane editable. Acting on the cautious variant.

## Verification log

| Command | Result | Notes |
|---|---|---|
| `repo_recon.py .` | passed | Rust/gpui workspace, branch main, clean at `8e5cfd5` |

## Step log

- 2026-12-20: Recon complete; worklog created.
- 2026-12-20: Item 2 done: popup keep handler moved from root to correction text; close button is
  a revert-only region; pure `popup_action_at_x` helper and test added.
- 2026-12-20: Item 1 done: trailing speaker/lock/close are equal 24 px boxes with centred 12 px
  glyphs; labels are measured against `tab_label_width_budget` and end with `…`.
- 2026-12-20: Item 3 started as removal, then the reader corrected that vertical tabs belong to
  the right pane and must stay. Reverted the removal, kept the feature, and refined the setting
  description to name the right pane explicitly.
- 2026-12-20: Split model started: `PaneId`, `TabPane`, multi-pane `NavigationTab`, per-pane
  back/forward, split/activate APIs, session `panes` serialisation with legacy fallback. Reader
  clarified that a locked tab locks pane layout only, and that each split pane needs a short
  header row with a close cross.

- 2026-12-20: Items 4-8 implemented: code find outlines, grouped undo (Insert/Backspace/DeleteForward,
  1.2 s, depth 256), undo/redo reveal, unified reveal rule with zero margin rows, find field
  select-all on focus acquisition; unit tests added in editor_adapter and window tests.
- 2026-12-20: Item 9 implemented: split pane model/API, soft cap 8, session panes + legacy fallback,
  lock protects pane layout only, pane header + close cross, preview for inactive panes, per-pane Read
  Aloud plans/rows/players with tab marker aggregation, context menu "Open in Split", Russian strings.
- 2026-12-20: Fixed compile/clippy issues, fmt applied; updated source-audit guards for the new pane,
  reveal, lock and Read Aloud contracts; documented vertical tabs right-pane wording.
- 2026-12-20: Added split pane model test and per-pane Read Aloud panel test; full workspace tests
  pass; clippy `-D warnings`, fmt check, i18n check, encrypted-vault audit pass; source audit passes
  all guards except the two pre-existing README guards.
- 2026-12-20: ADR-0290, README row, handbook §35.44, CHANGELOG entry, version 0.1.123, report written.
- 2026-12-20 follow-up after first UI check: tab labels use one explicit font size/family so active
  and inactive tabs never differ in size; ellipsis budget now uses the tab's measured laid-out width
  (`tab_width_measure_capture`, one follow-up frame when a box changes). One file can be open only
  once per tab: `open_in_split`, `navigate_active` and pane history refuse duplicates, the window
  stops with the corner notice `A file can be opened only once in this tab` (Russian added), and the
  split-pane model test checks the duplicate refusals.

## Split pane follow-up (in progress — handoff note for the next agent)

Reader report after the preview fix: the inactive split pane now reads in editor typography, but
(a) the mouse wheel does not scroll it and it has no visible scrollbar, (b) switching between split
panes changes the editor scroll position, and (c) the reader wants one model: the inactive pane
must render exactly like the editor (same rich rows, headings, code, tables, width cap), with only
two differences — no blinking caret and no keyboard editing (editing stays on the active pane).

Done so far:
- `render_split_pane_preview` in `crates/app/src/ui/window/mod.rs` now projects Markdown
  (`build_reading_display_map` / `build_plain_display_map`) instead of raw source and uses the
  editor font family/size, heading weights, colors and `limit_editor_width` 83-column cap.
- `cargo check -p inkvault-app --all-targets --locked` and `cargo fmt --all` passed after that.

Chosen design (not yet coded):
- Each split pane owns its own read-only `EditorSurface` + `ListState` (the same renderer as the
  active editor). Add a per-pane surface cache and `SplitPaneHandle { list, map, scrollbar bounds,
  hovered }` on `WorkspaceWindow`; `EditorSurface` gains a `split_pane_id` target so its render
  resolves the pane's document, read-only projection/source cache and its own list. Caret and
  selection are `None`, find/search/spellcheck/Read Aloud decorations are skipped, minimap and
  platform input are off for split targets.
- Active editor path stays as is (audit guards pin its exact markers). Inactive panes get a
  transparent occluding overlay above the rows (before the scrollbar in paint order) that activates
  the pane on click and forwards wheel scroll via `set_offset_from_scrollbar`; scrollbar uses the
  pane's own measured list extent like `TransformDiff`, with drag state in `WorkspaceWindow`.
- Per-pane scroll position is saved to session `file_view_state` when switching panes/tabs and in
  the live capture loop, and restored into the inactive list on first render; switching panes must
  not reset either pane's scroll.

Still to do:
1. Generalize `EditorSurface` for split targets (document, source/map cache, list sync, read-only
   decorations, overlay + pane scrollbar).
2. Wire `render_editor_area` to create/reuse per-pane surfaces, ensure all pane files are loaded,
   save/restore per-pane scroll, and remove the old preview renderer.
3. Add tests (scroll state per pane, pane switch preserves scroll, inactive pane is read-only),
   update ADR-0290 D12, worklog, report, audit guard PY123F if needed.
4. Run fmt, check, focused app tests, clippy and source audit.

## Split pane follow-up — completed

The three reader reports are resolved by giving every inactive pane the same editor model,
read-only:

- **One model, two differences.** `EditorSurface` gained a split target (`split_pane_id`,
  `SplitPaneHandle` with its own `ListState`, source/projection cache, visual-row model, captured
  pointer rows, block layouts and scrollbar slots). `EditorSurface::render_split_pane_surface`
  resolves the pane's own file/document, projects it read-only
  (`build_plain_display_map` / `build_reading_display_map` /
  `build_display_map_with_source_mode(.., usize::MAX, None, show_source)`) and paints rows through
  the same `render_editor_block` with the same typography, width cap, tables, code blocks,
  embedded images, line numbers and inline title (a read-only title for the pane's own file).
  Caret, selection, find/search/spellcheck/Read Aloud decorations, minimap and platform input are
  absent; `window.handle_input` is never registered for a split surface, so typing reaches only the
  active pane.
- **Wiring.** `render_editor_area` reuses one child `EditorSurface` per inactive pane
  (`split_pane_surfaces`, pruned when a pane leaves the active tab), calls `ensure_note_loaded` for
  every pane's file, and `render_split_pane_preview` is removed.
- **Wheel + scrollbar.** The pane's own list receives the wheel through GPUI's list scroll handler.
  A full-pane transparent overlay with `block_mouse_except_scroll()` blocks row hover/click
  handlers, activates the pane on click (`activate_pane_flow` + focus) and lets scroll through,
  because `should_handle_scroll` still sees the list hitbox. The overlay is painted before the pane
  scrollbar, so thumb and track stay in front and keep drag/jump; the overlay also ignores presses
  inside the captured scrollbar bounds. `render_split_pane_scrollbar` paints the same capsule/track
  per pane (ids carry the pane id) from `split_pane_scrollbar_metrics`, which resolves the frame
  with `split_scrollbar_frame_units` (pane visual-row model + pane list top) and inverts it with
  `split_scrollbar_target_offset`; drag state is `WorkspaceWindow::split_scrollbar_drag`, driven by
  the same root mouse move/up handlers as the active scrollbar.
- **Per-pane scroll.** `capture_active_view_state` and the throttled live capture also save every
  inactive pane's `(top source line, sub-block px)` through `split_pane_scroll_anchor`. A pane
  switch restores the entering pane's active editor from the session (existing path) and every
  inactive pane's own list through `restore_split_pane_scrolls_from_session` and
  `sync_split_list`'s session restore on document change, mapped back with
  `split_pane_scroll_offset`. Switching panes no longer moves either viewport.
- **Tests and guard.** `split_pane_scrollbar_round_trips_visual_rows` and
  `split_pane_scroll_anchor_round_trips_through_the_projection`; audit guard PY123G pins the split
  surface architecture (same row renderer, own projection/list/scrollbar, read-only overlay, no
  platform input).

Verification after this follow-up: `cargo check -p inkvault-app --all-targets --locked`,
`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked` and `bash scripts/source-audit.sh` (all guards pass except the
two pre-existing README guards: Iteration 44 Vox Russian phrase and Iteration 119 README release
link). No interactive GPUI window run was performed on this host (no screenshot capability); wheel
scrolling, scrollbar visibility and pane switching are verified by code inspection, unit tests and
the source audit only.
