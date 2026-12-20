# ADR-0290 — Iteration 123: tab chrome polish, grouped undo, one caret reveal rule, find fixes and split panes

**Status:** accepted · **Date:** 2026-12-20

## Context

The reader reported nine issues in one iteration: uneven tab icon spacing and missing label ellipsis
(1), the spelling popup close cross applying a correction instead of dismissing (2), a request to
remove the vertical-tabs setting that the reader then cancelled because the vertical tab list lives
in the right pane (3), missing non-active find outlines inside fenced code blocks (4), `Cmd+Z` leaving
the view away from the undone edit (5), one-character undo steps (6), typing caret reveal differing
from arrow-key reveal (7), clicking the in-file find field not selecting its text (8), and split panes
inside one tab with per-pane Read Aloud rows (9). The reader also set two rules for item 9: a locked
tab locks the pane **layout** only (the active file in its pane may still change and the tab title
follows it), and every split pane gets a short header row with a close cross. Pane count is
unlimited in the model; a soft cap of 8 per tab is a UI safety limit.

## Decision

### A. Tab strip and spelling popup

**D1 — trailing tab controls share one box.** The speaker, padlock and close glyphs in the horizontal
tab row are each centred in a 24 px square (`size(rems(24/16))`), with 12 px glyphs inside the label
click target; the visible gap between them is therefore constant. Every tab label uses one explicit
text size, font family and weight; active state changes only the colour and the ground, so a tab's
text never changes size when it becomes inactive. Labels are measured with
`trailing_ellipsis_to_width` against `tab_label_width_budget(zoom, trailing_icons, measured_width)`
and end in `…` when they do not fit. The budget uses the tab's real laid-out width recorded by
`tab_width_measure_capture` (the tabs are flex-sized), and the capture requests one follow-up frame
when a tab box changes so the first paint and a resize settle without waiting for another event.
The vertical tab list and split pane header keep using `tab_display_label`.

**D2 — popup close dismisses only.** The keep/apply `mouse_down` handler moved from the popup root to
the correction-text child. The close cross child handles revert only, so a click on `×` behaves like
`Escape`; `popup_action_at_x` is the pure hit-region rule covered by a unit test.

**D3 — vertical tabs stay.** The removal was reverted: `vertical_tabs` remains a setting and
`RightPaneMode::Tabs` remains the right-pane vertical tab list. Its settings text states that it is a
mode of the right pane, not a second strip, and the Russian catalog says the same.

### B. Find, undo and caret reveal

**D4 — code rows draw the find outline.** The cached and rich fenced-code branches compute
`find_match_outline_overlay` from `find_match_ranges`/`active_find_match` and paint it after text and
front decorations, matching ordinary text rows.

**D5 — undo returns the view to the edit.** `edit_history(undo, cx)` now receives the context, and
after a changed undo/redo it synchronises the reveal line, ensures the caret is visible, queues the
navigation reveal and starts the retargetable travel, using the same rule as keyboard navigation.

**D6 — typing bursts group into one snapshot.** `EditorAdapter` keeps an `ActiveUndoGroup` with a
kind (`Insert`, `Backspace`, `DeleteForward`), a 1.2 s window and a contiguity check. Single-character
insertions and single-grapheme deletions coalesce; newline, paste, selection replacements, cursor
movement, composition finish, undo/redo and any explicit non-grouped replace break the group. The
snapshot limit stays 256.

**D7 — one reveal rule.** `reveal_active_caret` removes the separate navigation margin and
`CARET_REVEAL_MARGIN_ROWS`: for blocks that fit the viewport, arrows, typing and undo all use the
minimal row travel and the index landing with zero extra margin rows. Blocks taller than the viewport
keep the shaped sub-row correction. Every travel enters `request_animated_editor_reveal_delta`.

**D8 — find field focus selects all.** `find_pointer_selects_all(was_focused, click_count, shift)`
makes a focus-acquiring first click select the field text; clicking again or an arrow key collapses
the selection so typing appends or replaces normally.

### C. Split panes inside a tab

**D9 — model: a tab owns ordered panes.** `NavigationTab` holds `panes: Vec<TabPane>` and
`active_pane: usize`; each `TabPane` has a `PaneId`, current file and its own back/forward history.
`VaultModel` exposes `open_in_split`, `activate_pane`, `close_pane`, `panes_of_tab`,
`tab_for_pane`, `pane_exists` and `pane_showing_file`; `MAX_SPLIT_PANES = 8` is a soft cap enforced
only by the split entry point (the model type itself has no fixed limit). The active file, tab title
and sidebar highlight follow the active pane; `pane_showing_file` prefers the active tab and its
active pane so the sidebar reveals the right split.

**D10 — lock protects layout only.** `open_in_split`, `close_pane` and pane moves refuse a locked tab;
`navigate_active`, back and forward still change the file inside its active pane and the tab title
follows. Closing a locked tab is still refused.

**D11 — session compatibility.** `SessionTab` serializes `panes` and `active_pane` with serde
defaults; a session without `panes` loads as one pane from the legacy `current_path/back/forward`
fields. Rename/removal paths rewrite every pane.

**D12 — rendering: one editor model, inactive panes read-only.** A split tab renders its panes
side by side; each pane has a short header row showing the file label and a close cross at the right
(closing the last pane is not offered). Every pane is the same editor surface. The active pane is
the editor the reader types into; every inactive pane is a persistent read-only `EditorSurface`
with its own `ListState`, projection/source cache, visual-row model, captured rows and scrollbar,
painting its rows through `render_editor_block` — the same projection, typography, tables, code
blocks, embedded images, line numbers and `limit_editor_width` / `EDITOR_READABLE_COLUMNS` cap as
the active editor. The only differences are the two the reader asked for: no caret or selection
(so every row is the static row the active editor paints for blocks without the caret), and no
keyboard or platform input (no `window.handle_input` is registered for a split surface; editing
belongs to the active pane). Wheel scrolling goes to the pane's own list. A transparent overlay
with `block_mouse_except_scroll()` sits in front of the rows and behind the pane scrollbar: it
blocks row hover/click handlers, activates the pane on a click, and lets the list still receive
the wheel; the pane scrollbar is painted after the overlay so its thumb and track stay draggable.
Each pane's scroll position is saved to the session `file_view_state` (top source line plus
sub-block pixels) on pane and tab switches and in the throttled live capture, and restored into
that pane's own list, so switching panes never moves either viewport. A single-pane tab keeps the
existing layout. The file-list context menu adds **Open in Split**, which opens in a new pane of
the current tab.

**D14 — one file, one pane per tab.** A tab never shows the same file in two panes. `open_in_split`
refuses a file already shown in any pane of the active tab, `navigate_active` refuses to move onto a
file another pane of the tab shows, and `go_back`/`go_forward` refuse the same target. The window
checks the rule before the Read Aloud guard at every entry (`navigate_to_file`, `open_file_in_split`,
`navigate_history`) and stops with the transient corner notice `A file can be opened only once in this
tab` (Russian: `Файл может быть открыт в этой вкладке только один раз`). A new tab may still open a
file another tab shows.

**D13 — Read Aloud is keyed by pane.** Plans, panel rows, suspended plans and the live player owner
move from `TabId` to `PaneId`; `read_aloud_tab_marker(tab_id)` aggregates its panes so the tab strip
still marks a tab that speaks. Each split column renders `render_read_aloud_player_for(pane_id)` at
its own width only when that pane has a plan (three panes with two plans show two players and none
under the third). Localisation adds Russian entries for the three new strings.

## Consequences

- Splits are real panes with independent histories, editor surfaces, scroll positions and Read
  Aloud rows; an inactive pane is the same editor model read-only (wheel-scrollable, with its own
  scrollbar) and becomes editable one click away.
- Undo is usable for typing bursts and returns the viewport and caret to the changed region.
- Arrow, typing and undo reveal share one rule, reducing edge-case drift.
- Existing source-audit guards that pinned per-tab read-aloud state, locked navigation refusal,
  old reveal margins and two label views were updated to the new contracts; the two pre-existing
  README guards remain the only known audit failures.
