# InkVault — Iteration 57 report

**Date:** 2026-10-05
**Status:** SUCCESS

Baseline: the end of iteration 56 (`docs/iteration_reports/inkvault-iteration-56-report.md`, audit
`PASS=778 FAIL=0`, 777 guards; 589 tests). This is a field-request iteration: eight chrome changes to the
workspace shell (topbar, bottom bar, sidebar, minimap), plus a **ninth request that arrived with the fifth
review round — a global read-only mode for notes**. Six review rounds followed the first cut — one on the
page step's distance and animation, one on its landing position, its drift and the topbar cluster order, one
on the *size* of a page, one that rejected the whole approach and required the page step to be re-derived as
a **screen distance** with a remembered way back rather than a count of anything, one that showed the
drift had **survived** that re-derivation because the step was still being measured from the *frame* rather
than from the *reader*, and one that showed the **animation** was still two mechanisms — a source-line
interpolation whose final frame was corrected into place, which the reader saw as the page slipping back a
couple of lines *after* it had settled. All six are folded into the description below. The working map for
the iteration, with the code locations and the design decisions, is
`docs/working/inkvault-iteration-57-worklog.md`.

The architectural decisions are recorded in
`docs/adr/0056-iteration-57-shell-chrome-toggles-and-page-controls.md` (the chrome),
`docs/adr/0057-iteration-57-second-pass-page-step-in-content-space-and-a-read-only-lock.md` (the page step's
coordinate space, and the read-only lock) and
`docs/adr/0058-iteration-57-third-pass-a-page-turn-travels-one-straight-pixel-line.md` (the page turn's
animation, and the page history's staleness key). Each of the later two **supersedes** specific rules in an
earlier record and quotes them; nothing else in those records is affected.

## What was done

The eight requests, and what actually changed:

1. **Left-sidebar toggle → bottom-left of the status bar.** `top_toggle_sidebar_button` was deleted from
   the topbar and replaced by `status_sidebar_toggle` (`status-toggle-sidebar`), which is the first child
   of the bottom bar, followed by `rail_section_divider()` and then the mode rail. It is a
   `RAIL_BUTTON_SIZE` control with a `RAIL_ICON_SIZE` glyph (the same box and glyph as every rail icon, so
   "smaller like the others" is literal), it is *not* a `rail_button` (it is chrome — no persisted
   position, never a reorder drop target), and it paints `ACCENT` while `app.sidebar_visible`.
2. **Right-pane toggle → bottom-right of the status bar.** `render_right_pane_control` was deleted from
   the topbar and replaced by `status_right_pane_toggle` (`status-toggle-right-pane`), the last child of
   the bar, after the readouts. Same size and glyph rule; `ACCENT` while `right_pane_visible()`.
3. **History arrows → top-right, to the right of the page pair.** The `controls` cluster order is now
   `[breadcrumbs (flex_1, centred)] [page-up] [page-down] [back] [forward] [git] [more] [focus]`: the page
   pair leads the cluster and the history stack closes it, so the history arrows sit immediately to the
   **right** of the chevron pair. `render_git_history_popup`'s `git_popup_right` is unaffected — Git still
   has exactly two controls to its right (`more`, `focus`).
4. **Scroll-to-top became a two-button page pair.** `render_scroll_to_top_control` was replaced by
   `render_editor_page_controls` + `page_control(id, up, enabled, cx)`. A plain click turns one page with
   `Shift` held it calls `scroll_editor_to_top` (up) or the new `scroll_editor_to_bottom` (down). The pair
   is **always visible while a document is open** rather than only after the reader has already scrolled —
   a page-down button that appears only once you no longer need it is broken — and each half **dims**
   (keeping its box and glyph, so the pair never reflows) when its own move is impossible.
   `scroll_editor_to_bottom` is a direct `ListState::scroll_to(ListOffset { item_ix: item_count, .. })`
   (the documented past-the-end clamp), not a tween: "the bottom" is a destination. It bumps
   `minimap_scroll_generation` and `scroll_to_top_generation` so a running top-tween is aborted, and it
   deliberately does not write `top_visible_line` (the next live-view capture publishes the real top).

   **The page step itself was rewritten five times, once per review round.**

   * **Distance (round 1).** The first cut used `ListState::scroll_by(viewport_height)`, which resolves
     against the list's *measured-height* space — the virtual list only measures the viewport plus
     `EDITOR_LIST_OVERDRAW_PX` (96 px) and every other item contributes zero height, so a seek that walked
     past that region resolved against a summary that had stopped growing and landed a few lines down
     instead of a screenful. `page_editor_viewport` must never call `scroll_by` again, and the guard refuses
     it inside that function body.
   * **Animation (round 1).** The move was instantaneous, so a page turn was indistinguishable from a jump.
     It is now a source-line target handed to `request_animated_editor_scroll` +
     `start_pending_editor_scroll_tween` — the same tween a find hit or a restored viewport uses — so a page
     turn reads as travel. `page_editor_viewport` must never call `scroll_by` again, and the guard refuses
     it inside that function body.
   * **Landing (round 2).** The round-1 step landed on `top + page`, where *both* came from the painted
     rows. Measured row heights drift by fractions of a line as rows are re-shaped, so consecutive pages
     started on different fractions of a line ("it lands somewhere slightly different every time") and a
     page down followed by a page up did not return to the line it started from. Round 2 answered this with a
     lattice over items (page `k` on item `k * step`), which made a round trip exact but kept the page a
     *count* — and that is what round 4 replaced.
   * **Size (round 3).** Round 2 sized the page with the constant metric the scrollbar thumb is sized from
     (`editor_scrollbar_units`, i.e. viewport height ÷ an assumed 29 px row). That is the right question for
     a thumb — it only needs an extent — but it is **not the unit the step moves in**: a page step resolves
     to a block, and one soft-wrapped source line is a single block several rows tall while a heading, a
     table row and a code line are each taller than body text. "Viewport ÷ one row" therefore counted blocks
     that were not on screen, the step moved further than a screen, and the overlap below was consumed by the
     overshoot. Round 3 fixed the size by counting the previous frame's distinct painted blocks
     (`editor_visible_item_count`), which is the list's own currency — but it was still a count, and round 4
     showed that no count is the right unit.
   * **The category fix (round 4) — a page is a screen distance, and the way back is remembered.** Every
     earlier round expressed a page in a *unit*: pixels in the list's measured space, then source lines, then
     blocks. Each is a different number of screen pixels depending on the content, which is exactly the
     reported artefact — one line kept on one turn, the line being read swallowed on the next. The step is now
     a y in the list's own coordinate space: `editor_page_target_y` returns `viewport_bottom - overlap_px`
     (and `None` when the overlap would swallow the viewport, so a no-op records no history), where the
     overlap is `PAGE_SCROLL_OVERLAP_LINES` (2) **lines of body text** multiplied by
     `editor_page_row_height()` — the same metric the scrollbar thumb is sized from, so it tracks the editor
     font size and the UI zoom. `editor_page_offset_for_y` then names that y as a `ListOffset`: the painted
     block that *contains* it plus the pixel offset into that block. `offset_in_item` is a pixel offset, so a
     page lands **inside** a block instead of on a boundary, and the overlap is a real distance rather than
     whatever was left over. Reversibility is a different problem with a different answer: a page-up target is
     *above* the viewport, and the virtual list paints only the viewport plus its overdraw, so that region has
     no geometry at all and no arithmetic over the current frame can name it. Positions are therefore
     **remembered** in `editor_page_anchors` (pushed on a page down, popped on a page up, capped at
     `PAGE_SCROLL_HISTORY_LIMIT`), and a page up returns to a recorded position instead of recomputing one.
     Because `scroll_to` is a request — the list clamps one past the end to the last full screenful — the pump
     **settles** the top of the stack against the `logical_scroll_top` the list actually laid out, one pump
     after the turn lands (`EditorPageTurn::{Idle, Travelling, Landed}`). A history the reader has left behind
     (they arrived by the wheel, a find hit, a caret reveal or a document switch) is discarded rather than
     trusted, and the row geometry a page is measured against is part of the history's validity, so a resize
     or a font-size change invalidates it. When there is no current frame to read, either direction falls back
     to a line estimate so the pair stays live instead of flickering.
   * **The arrival is the request (round 4).** The animation is still the shared editor scroll tween
     (`request_animated_editor_scroll_to_offset` + `start_pending_editor_scroll_tween`), and the interpolated
     frames still travel through source lines — that is what the eye reads as motion. But the **last frame
     lands on the measured offset itself**, because a page turn's landing position is what the next turn
     measures from; ending on whatever line the interpolation happened to reach would put the viewport
     wherever that line's block starts, which is the boundary problem all over again.
   * **The frame's scroll position cancels out (round 5) — the step is measured from the *reader*, in the
     frame's content space.** Round 4's step was correct only while the frame it measured against was
     current, and the frame routinely is not: the rows are captured during prepaint and read on a later
     turn, and the animated turn scrolls the list to a new block every 14 ms (`EDITOR_SCROLL_TWEEN_FRAME`)
     while frames land every ~16.7 ms. Round 4 compared the target y against each row's `bounds.top()` in
     **window** coordinates, and substituting the list's paint rule shows the anchor cancels out of the
     result entirely: `content(named) = content(frame) + step`. The page was therefore measured from
     *wherever the frame was captured*, not from where the reader is. One turn behind, that names the
     position the reader is already at — no move — so `editor_page_down_target` refused it and the turn fell
     through to the block-boundary line metric, and two consecutive turns moved by different distances. That
     was the reported drift, and it was *designed* behaviour: the down branch gated the measured path on
     `editor_page_pointer_rows_are_current()`.
     `editor_page_offset_for_y` now rebases every row top on the **first painted row**
     (`rel(row) = row.top - rows[0].top`), which is a property of the document alone, reads the reader's
     position off the row for the block the list is scrolled to (`reader = rel(witness) + offset_in_item`),
     and takes the step from there (`target = reader + (target_y - viewport_top)`). Only *which blocks the
     frame painted* matters, never *where it was captured*. The currency gate is **removed** from the down
     branch, so a page down never switches mechanism; the line metric survives only for the one case with
     nothing to measure through at all (no frame has painted yet). A frame that no longer paints the
     reader's own block is **refused** rather than answered. An anchor whose own height the target overshoots
     is deliberately *not* an error: the list turns `(item, offset)` into the linear position
     `top_of(item) + offset`, so an offset past the end of a block names a point in a later block at exactly
     the content distance asked for — which is what lets a turn land beyond the painted rows. The overlap's
     line height now comes from the frame too (`editor_measured_row_height`, the half-pixel-bucketed **mode**
     of the painted item heights) with the constant metric only as a fallback, because in edit mode a body
     block carries no vertical padding and its item height *is* one line of text.
   * **Enabled state.** `editor_page_controls_enabled` asks `editor_page_target` in each direction and lights
     the half that names a position, so a control can never be lit while the move it names would be dropped —
     and a dimmed one is never a move that was dropped. Deriving the two separately is how the pair could
     disagree with the step it triggered.
   * **Order (round 2).** Pinned by a guard assertion: the cluster is
     `[breadcrumbs] [page-up] [page-down] [back] [forward] [git] [more] [focus]` — the history stack is to
     the **right** of the page pair, with nothing between them.
5. **Reading-mode button removed from the topbar.** `render_reading_mode_control` was deleted entirely and
   `icons::BOOK_OPEN` retired with its only caller. Reading mode remains reachable through the document
   `⋯` menu (`context-document-reading`), which was already implemented and still gates the persisted
   setting.
6. **Vault switcher is text-sized, capped, git-labelled, no triangle.** `top_vault_selector` lost its
   `flex_1` and its `TRIANGLE_RIGHT` glyph and now sizes to the vault's own name with
   `max_w(TOP_CHROME_COLLAPSED_WIDTH)` as a ceiling, so different vaults get different widths within
   bounds. The topbar's left chrome lost the fixed sidebar-mirroring width and its `border_r_1()`
   separator. A faint `git available` label (`TEXT_MUTED.with_alpha(0.62)`) is rendered to the right of
   the name when `matches!(self.git.repo_state, GitRepoState::Ready)`. The remaining
   file-name / shortened-path / modified-time block is the bar's `flex_1` child and is centred
   (`justify_center`) — it is one `div`, so moving the label or switching to a non-centred layout later is
   a one-line change.
7. **Shorter topbar, smaller icons.** `NORMAL_TOPBAR_HEIGHT` 48 → **40**, and every topbar control
   (history, page pair, git, more, focus) now uses one box and one glyph size:
   `TOPBAR_CONTROL_WIDTH = 32`, `TOPBAR_CONTROL_HEIGHT = 28`, `TOPBAR_ICON_SIZE = 15`, replacing the mixed
   28×28 / 36×30 boxes and 15/16/16/17 px glyphs. `EDITOR_TOOLBAR_CONTROL_SIZE` was retired.
   `WINDOWS_FLOATING_CAPTION_HEIGHT` stays 48 — that caption belongs to the landing/settings windows,
   which have no topbar.
8. **Auto minimap yields to the right pane.** `minimap_should_reserve`'s `MinimapMode::Auto` arm now
   begins with `!self.right_pane_visible() && (...)`; `Always` is untouched.
9. **A global read-only mode for notes** (requested with round 5). Raised from the document context menu —
   `context-document-read-only`, a `checked_row` beside `Reading mode` and `Show source` — and *like* reading
   mode in one respect only: it refuses changes. Unlike reading mode it changes **nothing that is drawn**:
   the caret stays where it is, the selection stays, the formatting stays exactly as it was, and there is no
   projection rebuild, no `editor_list_document = None` and no scroll re-anchor in the toggle. The whole of
   it is the flag plus `persist_app_settings`.
   * **Global, not per-note.** `AppSettings::read_only_mode` is a persisted setting rather than a field on
     the document, so every note the reader navigates to is locked as well — which is what makes it a
     *reading* lock rather than a per-file one.
   * **The third member of one predicate.** `editor_is_read_only()` becomes
     `editor_is_historical_preview() || reading_mode || read_only_mode`. Every mutation site already asked
     that question, so the lock lands everywhere at once — and that is why the two choke points that had been
     sitting *outside* it needed no new predicate of their own: `apply_find_replacement` (one guard covering
     all four of the find bar's replace buttons, which had been unguarded) and `apply_spell_popup_result`
     (which had been unguarded, and now refuses *before* taking the pending request, so the popup survives
     the refusal and the fix can still be applied once the lock is lifted).
   * **The alert names the lock that is on.** `show_read_only_edit_notice` gained a third branch —
     `"Read-only mode is on. Editing is disabled; turn it off from the document menu."` — rather than reusing
     the reading-mode text, because the three locks are lifted in different places and a message naming the
     wrong one sends the reader looking in the wrong place. It is the same window-wide toast
     (`show_notice` → `TransientNotice`) the other two use, and it is raised on an *attempted edit*: the
     keystroke path filters through `keystroke_attempts_edit`, so arrow keys and other navigation do not
     trigger it.
   * **The lock is visible in the chrome.** The breadcrumb gains `icons::LOCK` at the same 12 px a locked tab
     shows, as its **trailing** element, so the file name and modified time it qualifies read to its left.
     The document menu's estimated height grew by one 30 px row (148 → 178) so the menu still fits the
     viewport.
   * **Scope boundary: editor content, not files.** Rename, move and delete are unaffected, exactly as they
     are under reading mode. A read-only *vault* would be a different feature with a different set of call
     sites; claiming the wider scope here would make the lock's name a lie.
   * **Backward compatible.** `AppSettings` is `#[serde(default)]`, so a settings file written before the
     field existed deserialises to `false` — an upgrade never locks a vault the writer was happily editing.

Also fixed along the way: the audit's `gq` helper assumed the last argument was the only path, so every
guard that passed two paths silently fell back to plain `grep` and emitted `fatal: unable to resolve
revision: <path>` on stderr. `gq` now splits on the pattern instead; the 32 stderr lines are gone.

### Round 6 — the animation was two mechanisms, and that is the slip

The round-5 pass fixed the *step* and the reader confirmed it, with two defects left: drift when paging one
way and then the other, and — the sharper observation — *"it animates and then slips back a couple of lines,
i.e. it compensates after the animation. It should compute where it is going correctly before the
transition."*

That last sentence is a description of the code. `start_pending_editor_scroll_tween` interpolated the travel
through **source lines** and applied the real landing on the final frame:

```rust
let line = editor_scroll_tween_line(start_source_line, request.source_line, step, frames);
workspace.scroll_editor_to_source_line(line, cx);          // every frame but the last
// ...
if step == frames && let Some(landing) = request.landing {
    workspace.scroll_editor_to_list_offset(landing, cx);   // the arrival, as a correction
}
```

`scroll_editor_to_source_line` puts the *block containing* a line at the top, so every interpolated frame sat
on a block boundary while the landing the turn had measured is that boundary plus up to a whole block. The
curve is a cubic ease-out, so its frame-to-frame distances are non-increasing and its last frames move under
a pixel — and then the final frame moved by up to a whole block. The page settled and then jumped. It is
worse than no animation, because the arrival is the one frame that has to be right and it was the one frame
that arrived late.

**The fix is to travel one straight line in pixel space.** `ListOffset` reads as the linear position
`top_of(item) + offset_in_item`, so an offset into a *single* item is a distance on the page.
`EditorPagePath { anchor, from, to }` names the turn, and every frame — the last included — is
`path.at(editor_scroll_eased(step, frames))`:

* **Down** travels one step below the reader: `anchor` is the item the list is scrolled to, the top of the
  whole path, and the offset grows from the reader's own offset into it by one page.
* **Up** travels onto the remembered position one step above the reader: `anchor` is *that* position's item,
  again the top of the whole path, and the offset shrinks from one page above it down onto it.

The anchor rule is a requirement, not a preference. The list paints its leading overdraw by walking *upward*
from `offset_in_item` and only ever **measures** the items it finds there — it never lays them out — so a
negative offset would leave the screen above the anchor measured but unpainted. Keeping the anchor at the top
of the path is what keeps the offset non-negative. The two directions are otherwise the same scalar span,
which is what makes a page up the exact inverse of the page down it undoes: the reader came here by
travelling one page, so leaving by one page the other way puts them back, to the pixel.

`editor_scroll_eased` is extracted from `editor_scroll_tween_line` so the pixel path and the source-line path
put the same number in — one curve for every animated editor scroll. The other three tween callers (the
minimap click, `scroll_editor_to_top`, and the centred find/link jumps) have no landing and no path, so they
are untouched and keep the source-line travel they were designed around.

Two smaller defects sat behind the reversal drift, and both are fixed:

* **The page history's staleness key read the frame.** It was keyed on `editor_page_row_height()`, which
  prefers the measured mode of the heights the previous frame painted — the right height for the overlap and
  the wrong one for a staleness key, because it changes with *which blocks happen to be painted*. The history
  could therefore decide it was stale while the reader sat perfectly still, throw the remembered positions
  away, and send the next page up to a block boundary from `editor_page_metric_target` — a different distance
  from the page down before it. `editor_page_metric_row_height()` is now split out of
  `editor_page_row_height()`; it is a pure function of the font size and the UI zoom, so it changes when the
  layout changes and not when the painted set does, and it is what the key uses.
* **A turn in flight cleared the history.** The down branch cleared the stack when `anchors.last()` no longer
  matched `logical_scroll_top()`, and mid-animation those two *always* disagree — the list is between the
  position the history records and the one it was asked for. A second press during an animation therefore
  rebuilt the history out of a position the reader was never shown, and the page up that followed returned to
  it. The clear is now gated on `editor_page_turn == EditorPageTurn::Idle`, which is the same reasoning
  `editor_page_remembered_target` already used for the up direction.

The path is also built **before** the history is recorded. A page up reads both the position it is returning
to and the span of the turn that left it, and recording *this* turn is what pops that position off the stack;
building the path afterwards reads the wrong entry.

### Round 6 — tests that assert the motion, not just the landing

The round-5 tests asserted where a turn *lands*. They could not see this defect, because the defect was in
the frames between. Three tests now assert the motion itself:

* `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` — for both directions and all three
  frame lags: the turn begins on the reader, ends exactly on the landing, never leaves the span between them,
  and its frame-to-frame distances are **non-increasing**. That last assertion is the one the report fails,
  and it is the right shape of assertion: an ease-out is concave, so decelerating *is* non-increasing
  distances, and the only way to violate it is a final frame that moves further than the frames before it —
  a correction arriving after the animation already read as finished.
* `a_page_up_animates_from_the_reader_onto_the_remembered_position` — four pages down and back, asserting the
  same four properties on every page up and that the walk returns to the origin at every lag.
* `the_old_line_interpolation_slips_after_the_animation_ends` — builds the sequence the old mechanism
  produced and asserts the distances **rise** on the final frame. It is the discrimination proof, and it is
  deliberately the negation of the first test, so the two pin the behaviour from both sides instead of one
  quietly passing while the other is deleted.

`a_page_turn_animates_as_one_decelerating_motion_in_both_directions` was confirmed to fail against a path
that travels half a step, with the reported symptom — `down: frame 9 moved 371.5 after 3.56, so the turn is
not decelerating` — which is a 371 px jump arriving after a 3.5 px frame.

## Changed / new files

| Path | What and why |
|---|---|
| `crates/app/src/ui/window.rs` | The eight changes above. New constants `TOPBAR_CONTROL_WIDTH/HEIGHT/ICON_SIZE`, `PAGE_SCROLL_OVERLAP_LINES = 2.0` and `PAGE_SCROLL_HISTORY_LIMIT = 64`; `NORMAL_TOPBAR_HEIGHT` 48 → 40; new `rail_section_divider()` free function (one spelling of the 1px rule, shared by the rail and the bottom bar); new free functions `editor_page_target_y`, `editor_page_offset_for_y` and `editor_list_offsets_match` (the page arithmetic in **pixels**, unit-tested); new `enum EditorPageTurn { Idle, Travelling, Landed }`; `render_topbar` rewritten (content-sized left chrome, reordered right cluster, no sidebar/reading/pane controls); `top_vault_selector` text-sized + `git available` + no triangle; `top_toggle_sidebar_button`, `render_right_pane_control`, `render_reading_mode_control` and `render_scroll_to_top_control` deleted; `status_sidebar_toggle`, `status_right_pane_toggle`, `render_editor_page_controls`, `page_control`, `scroll_editor_to_bottom` added; `page_editor_viewport` rewritten (an animated page step whose target is one viewport less a 2-**line** overlap, expressed as a `ListOffset` and reversed through a remembered page history); `editor_page_target` (down measured from `editor_pointer_rows`, up remembered, either falling back to a line estimate), `editor_page_down_target`, `editor_page_metric_target`, `editor_page_base_line`, `editor_page_row_height`, `editor_page_overlap_px`, `editor_pointer_rows_are_current`, `editor_page_anchor_is_current`, `editor_page_remembered_target`, `record_editor_page_target`, `editor_page_history_is_stale`, `settle_editor_page_history`, `scroll_editor_to_list_offset`, `request_animated_editor_scroll_to_offset` and `editor_page_controls_enabled` added; `PAGE_SCROLL_ANCHOR_LINES`, `editor_page_lattice_index`, `editor_page_units`, `editor_visible_item_count`, `editor_page_target_source_line` and `editor_block_start_source_line` deleted; `render_status` rewritten; the three rail mode buttons' `active` now require `app.sidebar_visible`; `minimap_should_reserve` Auto arm gated on the right pane; `render_document_breadcrumbs` centres its content; `render_git_history_popup`'s right offset recomputed; the two lattice unit tests replaced by three covering the new arithmetic. |
| `crates/app/src/ui/icons.rs` | `BOOK_OPEN` constant and its `ALL` entry removed with the control that used it; doc note that `ALL` is a subset of bundled files (`book-open.svg` stays registered in `assets.rs` because `assets::tests::every_bundled_icon_file_is_registered` walks the directory). |
| `scripts/source-audit.sh` | 326 changed lines. `gq` multi-path fix; the scroll-to-top guard replaced by `the editor page controls turn one animated page and jump to the edge on shift` (rewritten to extract the pair, the control, the step, the target, the overlap metric, the pixel target resolver, the remembered page history and the enabled test — including the three free functions, for which the guard gained an exact top-level extractor — and to refuse `scroll_by` inside the step; the down branch's push *sequence* is pinned rather than the presence of a push, because a second branch pushes a target too); the top-left-chrome guard rewritten and extended to pin the history stack to the *right* of the page pair; new guards `the vault selector is text-wide, capped, git-labelled and has no disclosure triangle`, `the bottom bar leads with the sidebar toggle and closes with the right-pane toggle`, `the rail lights a mode icon only while the sidebar is on screen`, `the bottom bar reuses the rail section divider before the sidebar toggle`, `the auto minimap yields to the right pane`, `the top command bar is shorter with one control box and one glyph size`, `the reading-mode glyph is retired with the control that used it`, `Iteration 57 decision record and report are bundled`; the reading-mode guard, the status-bar gate guard, the focus-control guard, the floating-overlay guard, the Community-Plugin-rail guard, the fullscreen guard, the right-pane guard and the display-clamp guard amended (the last for BSD `grep`, which has no `\|` alternation). |
| `docs/adr/0056-iteration-57-shell-chrome-toggles-and-page-controls.md` | **New.** The decision record: why the toggles live in the bottom bar, why the rail's active state needs `sidebar_visible`, why `scroll_editor_to_bottom` is a direct move, why `BOOK_OPEN` is retired, why both toggles sit outside the `show_status_bar` gate, and the guard list that verifies it. |
| `docs/adr/README.md` | ADR-0056 line appended; ADR-0057 line appended in the round-5 pass. |
| `docs/working/inkvault-iteration-57-worklog.md` | **New.** The research map: repo facts, the 8 requests mapped to code with verified line numbers, design decisions, and the "things that will break if you touch them carelessly" list. Amended in the round-5 pass with the pass-4/pass-5 entries and the supersession markers. |
| `docs/iteration_reports/inkvault-iteration-57-report.md` | **New.** This file. |
| `crates/core/src/session.rs` | Round-5 pass. `AppSettings::read_only_mode` added (documented as a global lock, and as the one mode that changes permissions rather than presentation) plus its `Default` value `false`; the round-trip and legacy-default test `read_only_mode_round_trips_and_defaults_off_for_legacy_settings`. |
| `crates/app/src/ui/window.rs` (round-5 pass) | `editor_page_offset_for_y` rewritten a second time to work in the frame's **content space** (rebasing every row top on the first painted row, reading the reader's position off the witness row, taking the step from the reader); the `editor_page_pointer_rows_are_current()` gate **removed** from `editor_page_target`'s down branch; `editor_page_row_height` now prefers the new `editor_measured_row_height` (the half-pixel-bucketed mode of the painted item heights); `editor_is_read_only` gained its third lock; `show_read_only_edit_notice` gained its third message; new `toggle_read_only_mode`; the two unguarded mutation choke points (`apply_find_replacement`, `apply_spell_popup_result`) closed; the document menu gained `context-document-read-only` and its estimated height grew 148 → 178; `render_document_breadcrumbs` gained the trailing lock glyph; the four page tests replaced by five lag-parameterised ones plus the `PageSim`/`page_frame_lags` harness. |
| `docs/adr/0057-iteration-57-second-pass-page-step-in-content-space-and-a-read-only-lock.md` | **New.** The decision record for the round-5 pass, with an explicit `Supersedes:` section quoting the two ADR-0056 rules it replaces (the step is measured from the *reader*, not the frame; the search runs in content space, not window coordinates) and stating which of ADR-0056's rules remain binding. |
| `crates/app/src/ui/window.rs` (round-6 pass) | New `struct EditorPagePath { anchor, from, to }` with `at(eased)`, and the free functions `editor_page_down_path` / `editor_page_up_path` (both anchoring on the top of the path so the offset never goes negative); new free function `editor_scroll_eased` extracted from `editor_scroll_tween_line` (which now calls it) so the pixel path and the source-line path share one curve; `EditorScrollRequest` gained a `path`; `request_animated_editor_scroll_to_offset` takes it; the tween gained a `path` branch that runs for **every** frame and is taken before the source-line one; new `editor_page_step_px` and `editor_page_path`; `editor_page_metric_row_height` split out of `editor_page_row_height` and used as the page history's staleness key; the down branch's history clear gated on `editor_page_turn == EditorPageTurn::Idle`; `page_editor_viewport` builds the path before recording the turn. Three tests added (`a_page_turn_animates_as_one_decelerating_motion_in_both_directions`, `a_page_up_animates_from_the_reader_onto_the_remembered_position`, `the_old_line_interpolation_slips_after_the_animation_ends`) with the `animated_page_turn` / `page_frame_steps` / `assert_page_turn_is_one_motion` harness. |
| `docs/adr/0058-iteration-57-third-pass-a-page-turn-travels-one-straight-pixel-line.md` | **New.** The decision record for the round-6 pass, with a `Supersedes:` section quoting the one ADR-0056 rule it replaces ("the interpolated frames travel through source lines") and stating which of ADR-0056's and ADR-0057's rules remain binding. |
| `scripts/source-audit.sh` (round-6 pass) | New guard `a page turn animates along one straight pixel line` (the `EditorPagePath` type, the frame as a point on the line with **no rounding**, the shared curve and that `editor_scroll_tween_line` calls rather than re-inlines it, both path builders and their anchor rule, `editor_page_step_px`, and the refusal when nothing is remembered). The page-pair guard extended with the tween's path branch, its **ordering** against the source-line branch (an index comparison — the branch order is the fix), the staleness key being the metric height and not the measured one, the in-flight guard, the path being built before the history is recorded (also an index comparison), and `request.path = path;`. The bundled-docs guard extended to require ADR-0057, ADR-0058 and their README lines. |
| `docs/adr/README.md` (round-6 pass) | ADR-0058 line appended. |

## Checks

| gate | result |
|---|---|
| `bash -n scripts/source-audit.sh` | **passed** (`BASH_N_OK`) |
| `bash ./scripts/source-audit.sh` | **passed** — `SUMMARY: PASS=788 FAIL=0` (baseline 778; 786 after the round-4 page-step rewrite, 787 with the read-only lock guard, 788 with the round-6 page-path guard); 0 `fatal:` / `command not found` / `FAIL:` lines in the log |
| `python3 -u guard_probe.py scripts/source-audit.sh <skill>/cases.iteration-57.json --root .` | **passed** — non-vacuous **119/119** (55 page-pair + 13 read-only + 9 page-path + 42 other). Seven earlier runs were informative. The first (57 cases) reported `52/57`, all five holes being `PROBE BUG: mutation anchor is not unique` rather than vacuous guards (the guard asserts on functions that share helper calls and on two `.child(self.history_button(` sites), fixed with `"all": true`; the round-2 run reported `65/66`, the one hole being the ordering case **filed under the page-pair guard, which does not read the topbar** — re-filed under the top-left-chrome guard; the first round-3 run reported `69/70`, again one `mutation anchor is not unique`, this time on the bare `self.editor_scrollbar_units(viewport_height, item_count)` (three call sites) — fixed by pinning the mutation with its own `let (_, visible_units, _) =` binding instead of widening it with `"all": true`, so the mutation stays inside the function the guard reads. The **first round-4 run reported `82/83`, and that hole was real**: the VACUOUS case was the down branch's `push(target)`, because `record_editor_page_target` pushes `target` in two branches and mutating one left the other satisfying the assertion — the "assertion weaker than the invariant its message names" trap. Fixed by making the guard pin the down branch's **sequence** (`push(current)` inside the `is_empty` guard, then `push(target)`). The **round-5 run rebuilt the page cases from scratch**: the round-4 case list pinned the old five-argument call and the old `offset_in_item: px((target_y - top).max(0.0))` expression, both of which the rewrite deleted, so two stale cases were dropped and eight added — the content-space rebasing closure, the witness read, the step taken from the reader, the witness's block-count bound, the offset measured from the anchor, the measured row height and its mode, and the **negative** case that adds `editor_pointer_rows_are_current()` back into the gate. Thirteen read-only cases were added with the new guard. The case list is passed by **absolute path**: the harness opens it relative to the CWD, and a relative path fails with `FileNotFoundError` after a full minute. Tree pristine afterwards (no `*.probebak`, `git status` unchanged) The **round-6 run** added eighteen cases for the pixel path, the shared curve, the staleness key and the in-flight guard, and repaired four that the rewrite had invalidated: two anchors that the new tween had made ambiguous (`if step == frames`, `workspace.editor_page_turn = EditorPageTurn::Landed;` — the second widened to `"all": true`, because both branches mark the turn landed and mutating one leaves the other satisfying the assertion), one anchor the rewrite had deleted (the five-argument `request_animated_editor_scroll_to_offset(target)` call), and one whose invariant a new case now carries (the two-line preference in `editor_page_row_height`). The first run of the new cases reported `116/120` — the four holes were all `PROBE BUG`, not vacuous guards, which is the shape a stale case list takes. Tree pristine afterwards (no `*.probebak`, `git status` unchanged) |
| `cargo fmt --all --check` | **passed** (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** (exit 0, no `warning:`/`error:` from clippy; the only `warning:` lines in the log are cargo's `--future-incompat-report` notice for `block v0.1.6` / `proc-macro-error2 v2.0.1`, which is pre-existing) |
| `cargo test --workspace --locked` | **passed** (exit 0; 21 suites, 605 tests, **0 failed** — baseline 595; the round-4 pass added three page-arithmetic tests in place of two lattice tests, the round-5 pass replaced them with four lag-parameterised ones, the read-only lock added `read_only_mode_round_trips_and_defaults_off_for_legacy_settings`, and the round-6 pass added three motion tests) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |

Probe coverage (119 cases, grouped by the guard they must break): animated page pair 55, read-only lock 13, page path 9,
top-left chrome 4, vault selector 5, bottom bar 4, rail active state 2, rail section divider 3, Auto minimap
2, topbar height/glyph 3, reading-mode glyph 2, status-bar gate 3, context-menu reading mode 2,
floating-overlay guard 1, Community-Plugin rail 2, focus control 1, fullscreen 2, right pane 2, display clamp
2, bundled docs 2. The fifty-five page-pair cases each break a distinct assertion: the pair's enabled flags,
the shift branch, the edge targets, the dimmed state, the target direction, the animated tween, the `scroll_by`
prohibition, the jump-to-bottom clamp, the named overlap constant and its line metric (including the row
height's UI-zoom factor and its 18 px floor), the step subtraction, the no-step-when-swallowed guard, the
measured step's call into the resolver with the reader's position, the offset measured from the anchor block,
the content-space rebasing closure, the reader position read off the witness row, the witness's block-count
bound, the page history as a stack of positions, the remembered-target read and its currency check, the down
branch's push sequence, the page-up pop, the geometry-staleness clear, the landing state and the settle, the
landing frame's offset, the request's `landing` field, the travel's start line, the sub-pixel offset
comparison, the measured row height and its mode, the line-metric fallback and its denominator, and the
enabled predicates in both directions — plus the ordering case that moves the history stack to the *left* of
the pair, filed under the top-left-chrome guard. The thirteen read-only cases break the persisted setting,
its off-by-default, the three-way predicate, the refusal message, the toggle (twice: it stops toggling, and
it starts rebuilding the projection), its persistence, the menu row's checked state and its action, the
breadcrumb lock's glyph and its condition, and both choke points. The nine page-path cases break the down
path's anchor, a frame rounded onto a whole pixel, the shared curve, the source-line tween re-inlining that
curve instead of calling it, the up path's anchor and its span direction, the down path's span, the
no-step-when-swallowed guard, and the page-up path being built from the remembered position rather than from
the reader's own — and, on the page-pair guard, the tween ignoring the path, a travelling frame frozen on the
path's first point, the last frame no longer restating the landing, the staleness key read from the frame, the
in-flight guard dropped, the metric row height reading the frame, the request dropping the path, the row
height no longer preferring the measured one, and the path being built after the history is recorded.

## Architecture decisions

* **The bottom bar owns both panel toggles**, each at the end nearest its panel, and the divider between
  the sidebar toggle and the rail is emitted by the same helper the rail uses for its system/plugin rule
  (`rail_section_divider`) so the two one-pixel rules cannot drift.
* **Both toggles sit outside the `show_status_bar` gate**, like the rail: each is the only way to reach its
  panel. The bar's flexible child is the readout *strip* (always present, contents gated), which is what
  keeps the right-pane toggle pinned right when the readouts are off.
* **The rail's active state is `sidebar_visible && mode`.** Clicking a mode icon still reveals the panel;
  the click sets the mode and the accent reports the visibility, which is what the request asked for.
* **`scroll_editor_to_bottom` is a direct move, not a tween** — see `ListState::scroll_to` past the last
  item. `scroll_editor_to_top` keeps its animation.
* **A page is a screen distance in pixels, never a count of anything.** The target is
  `viewport_bottom − PAGE_SCROLL_OVERLAP_LINES × editor_page_row_height()`, a y in the list's own coordinate
  space, named as a `ListOffset`. Counting a page in items, in source lines or in the assumed-29px rows the
  scrollbar thumb is sized from all fail the same way: a block is a heading one moment and a four-line
  paragraph the next, so "N of them" is a different number of screen pixels on every screen, and the overlap
  comes out as one line on one turn and nothing on the next. `scroll_by` is refused inside the step for a
  related reason — it resolves through the list's measured-height summary, which knows only the rows that
  happen to have been laid out.
* **A page step is measured from the *reader*, in the frame's content space.** Every row top is rebased on
  the first painted row, which turns the frame's window coordinates into content offsets: the distance
  between two row tops is a property of the document alone, so the frame's own scroll position cancels out of
  the answer. Comparing the target y against `bounds.top()` directly instead leaves
  `content(frame) + step` — the anchor cancels out of that expression entirely — so the page is measured from
  wherever the frame was captured. With a frame one turn behind, that names the position the reader is already
  at: no move, refused, and the turn falls through to the block-boundary line metric. **Only *which blocks*
  the frame painted may matter, never *where* it was captured.** An anchor whose own height the target
  overshoots is deliberately not an error: the list turns `(item, offset)` into the linear position
  `top_of(item) + offset`, so an offset past the end of a block names a point in a later block at exactly the
  content distance asked for.
* **A page down never switches mechanism.** The measured path is not gated on the frame being current. It was,
  and that gate is what turned a routine stale frame into a turn of a different size: the rows are captured
  during prepaint and read on a later turn, and the animated turn scrolls the list to a new block every 14 ms
  while frames land every ~16.7 ms, so the list is normally a block further on than the frame that describes
  it. The line metric survives only for the case with nothing to measure through at all — no frame has painted
  yet — and a frame that no longer paints the reader's own block is **refused** rather than answered.
* **The overlap's line height comes from the frame.** `editor_measured_row_height` is the mode of the painted
  item heights, bucketed to half a pixel, with the constant metric only as a fallback. In edit mode every
  textual source row is laid out with body metrics, so a body block carries no vertical padding of its own and
  its item height *is* one line of text; the constant metric has to guess the relationship between the
  configured font size, the font scale the rows are laid out with and the UI zoom, and any disagreement
  between those three shows up as an overlap that is visibly not two lines.
* **The read-only lock is the third member of one predicate.** `editor_is_read_only()` is
  `historical_preview || reading_mode || read_only_mode`, and every mutation site already asked that question,
  so a lock added there lands everywhere at once. That is why the two choke points that had been outside it —
  the find bar's replace and the spelling-suggestion popup — needed no predicate of their own. A fourth lock
  belongs in the predicate and in `show_read_only_edit_notice`; adding it anywhere else means it does not
  cover the mutation sites.
* **Read-only mode changes permissions, not presentation.** Reading mode rebuilds the projection and
  re-anchors the scroll because it changes what is rendered. Read-only mode changes nothing that is drawn —
  the caret stays, the selection stays, the formatting stays — so its toggle is the flag plus
  `persist_app_settings` and nothing else. It is global (a setting, not a field on the document) so every note
  the reader navigates to is locked, and its scope is editor **content** mutations, not file operations:
  rename, move and delete are unaffected, exactly as they are under reading mode.
* **The overlap is a count of lines converted to pixels.** `PAGE_SCROLL_OVERLAP_LINES = 2` multiplied by
  `editor_page_row_height()` — the same metric the scrollbar thumb is sized from, so it tracks the editor font
  size and the UI zoom. That makes it a real distance, identical on every page, because the arithmetic never
  consults the content.
* **Reversibility is memory, not arithmetic.** A page-up target is above the viewport, and the virtual list
  paints only the viewport plus its overdraw, so that region has no geometry at all and no computation over
  the current frame can name it. Positions live in `editor_page_anchors`, pushed on a page down and popped on
  a page up, and the stack is settled against the `logical_scroll_top` the list actually laid out — because a
  `scroll_to` past the end is clamped, so the position a turn asked for is not always the position it got. A
  history the reader has left behind (wheel, find hit, caret reveal, document switch) is discarded, and so is
  one built against row geometry that has since changed — but a turn *in flight* is not a departure: it owns
  the position, so a second press during an animation continues the reading session instead of ending it.
* **The tween travels one straight pixel line, and the request restates its end.** A `ListOffset` reads as the
  linear position `top_of(item) + offset_in_item`, so an offset into a *single* item is a distance on the page
  — which makes a page turn one scalar. `EditorPagePath { anchor, from, to }` names the turn, every frame is
  `path.at(editor_scroll_eased(step, frames))`, and the last frame is the same point the curve was already
  heading for, restated as the requested landing. Interpolating through source lines instead put every frame
  but the last on a block boundary and left the final frame to make up the difference between that boundary
  and the landing: a jump of up to a whole block, arriving after frames that had already slowed to under a
  pixel. The reader sees the page settle and then move again — worse than no animation, because the arrival is
  the one frame that has to be right and it was the one frame that arrived late. The anchor is always an item
  whose top is at or above the **whole** path, so the offset never goes negative: the list paints its leading
  overdraw by walking *upward* from `offset_in_item` and only ever measures the items it finds there, so a
  negative offset would leave the screen above the anchor measured but unpainted.
* **One curve for every animated editor scroll.** `editor_scroll_eased` is extracted from
  `editor_scroll_tween_line` so the pixel path and the source-line path put the same number in, and the two
  animations agree frame for frame without either knowing about the other. The three tween callers with no
  landing and no path — the minimap click, `scroll_editor_to_top`, and the centred find/link jumps — are
  untouched.
* **The page history is keyed on the settings, not on the frame.** Its staleness key is
  `editor_page_metric_row_height()` — a pure function of the font size and the UI zoom — and never
  `editor_page_row_height()`, which prefers the measured mode of the previous frame's painted heights. A key
  read from the frame changes with *which blocks happen to be painted*, so the history could decide it was
  stale while the reader sat perfectly still, throw the remembered positions away, and send the next page up
  to a block boundary from the line metric: a turn that moves by a different distance from the page down
  before it, which is indistinguishable from drift.
* **A turn in flight owns the position.** The down branch's staleness clear is gated on
  `editor_page_turn == EditorPageTurn::Idle`, the same reasoning `editor_page_remembered_target` already used
  for the up direction. Mid-animation `anchors.last()` and `logical_scroll_top()` always disagree — the list
  is between the position the history records and the one it was asked for — so clearing on that rebuilt the
  history out of a position the reader was never shown, and the page up that followed returned to it.
* **The turn's path is built before the history is recorded.** A page up reads both the position it is
  returning to and the span of the turn that left it, and recording *this* turn is what pops that position off
  the stack; building the path afterwards reads the wrong entry.
* **The page step's enabled state is the same question as its target.**
  `editor_page_controls_enabled` asks `editor_page_target` in each direction and lights the half that names a
  position, so a lit control can never be the one that does nothing.
* **The page turn is animated through the shared editor scroll tween** (`request_animated_editor_scroll` +
  `start_pending_editor_scroll_tween`) — the same one a find hit or a restored viewport uses — rather than
  by a bespoke animation, so there is one scroll animation in the editor and one place to change it.
* **`BOOK_OPEN` is retired with its only caller**, but `book-open.svg` stays registered in `assets.rs`: a
  registered file with no constant is legal, the reverse is not.

## Build / run / manual verify

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH

# gates
bash -n scripts/source-audit.sh && bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# guard probe (from the skill dir)
python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
  scripts/source-audit.sh cases.iteration-57.json --root .

# build + run
cargo build --workspace --locked
cargo run -p inkvault-app --locked
```

Manual verification checklist (one window, a vault with a git repo):

1. Bottom-left: sidebar toggle left of the tree icon, a 1px rule between them. Toggle on → toggle is
   accent **and** the tree icon is accent. Toggle off → neither is lit.
2. Click the flat-files icon while the sidebar is hidden → the sidebar appears and **both** the flat icon
   and the sidebar toggle are accent.
3. Bottom-right: right-pane toggle to the right of the character counter; accent while the pane is open.
4. Topbar right: the chevron-up / chevron-down pair, then back / forward immediately to its **right**, with
   nothing between them. Plain click turns **one page, smoothly animated** (not a jump); the up control
   dims at the top of the document and the down control dims at the end. `Shift`+click jumps to the very
   top / very bottom. A page down from the top should land roughly a screenful further down — not a few
   lines — with **the last two lines of the previous screen still visible at the top of the new one**. Page
   down twice: the two lines the first turn kept must still be legible, because they are now the top of the
   second turn's screen. Page up twice must return to the exact starting offset, with the same lines in the
   same place, and repeating the same control must land in the same place every time. Change the editor font
   size and page again: the overlap is still about two lines, not two pixels and not two screens. Finally,
   press the pair as fast as the controls will register them: the step must stay the same size, and a page up
   must still return to the exact starting offset. The drift was worst when a turn arrived faster than the
   list repainted, which is the case the frame-lag tests model.
5. No book icon in the topbar; reading mode still available in the document `⋯` menu.
6. Vault switcher: no triangle, width follows the vault name (switch vaults → width changes, capped), no
   separator at the right edge, faint `git available` when the vault has git. The filename/path/modified
   block stays centred.
7. Topbar is visibly shorter than in iteration 56 and its glyphs are uniform.
8. Minimap set to Auto + a long document: hide the right pane → minimap appears; show the right pane →
   minimap disappears. `Always` still always shows it.
9. **Read-only mode.** Right-click in the note → `⋯` menu → `Read-only`. The menu row shows a check mark, a
   padlock appears to the **right of the modified time** in the breadcrumb, and the caret stays exactly where
   it was — the text looks identical to before. Type: the window-wide toast appears saying read-only mode is
   on, and **nothing in the note changes**; arrow keys and other navigation still work and do **not** raise the
   toast. Try each mutation path: `Cut` in the editor menu, `Paste`, `Delete`, the find bar's `Replace` and
   `Replace All`, and an `Alt+Enter` spelling suggestion — all refused with the same toast, and the popup
   survives the refusal. Switch to a **different note**: it is locked too (the lock is global, and the
   padlock follows). Toggle the lock off from the same menu → editing works again immediately, with the caret
   and the scroll untouched. Restart the app with the lock on → it is still on.
10. **The page turn is one motion.** In a long document, press page down once and watch the whole turn: the
   travel should slow down smoothly into its landing, with **no final nudge** — the last thing that moves is
   the last thing the animation does, not a correction after it stops. Press page down five times and page up
   five times, alternating, and check the view returns to exactly where it started each time; the drift the
   round-5 pass fixed in the *distance* showed up as a small offset appearing after a few turns in each
   direction. Press page down twice in quick succession — before the first animation finishes — and confirm
   the second press continues the travel rather than jumping back to a position between the two. Page up once
   and back down once and confirm the round trip is exact. Then scroll by hand (wheel) and press page up: it
   should fall back to a plain screenful rather than returning to a position from before the manual scroll.
   Finally, page down to the very end of the document and page up: the first frame may nudge slightly (a known
   bounded imprecision where the list clamped the landing), but the travel itself must still be one motion.

## Known limitations

* The overlap is two **body-text** lines, so a heading or a code line crossing the seam is taller than the
  overlap and a short block at the seam can leave slightly more than two rows on screen. That is the honest
  reading of "two lines" — the metric has one line height, and the seam is whatever block happens to be
  there.
* The page step tolerates a frame lag of at most the painted region — the viewport plus
  `EDITOR_LIST_OVERDRAW_PX` (96 px) — because the reader's own block has to be among the rows the frame
  painted. A frame older than that is refused rather than answered, and the pair stays live through the line
  estimate. In practice the lag is one animated frame (~30 % of a page, which is what the ease-out curve
  spends in its first step), so the bound is not reachable by pressing the controls; it exists so that a frame
  from a different document cannot be read as geometry.
* A page down falls back to the line estimate (`editor_page_metric_target`) only when **no** frame has painted
  yet — the first frame after opening a document or switching to one. That estimate lands on a block boundary
  and can be a block off; the next measured frame corrects it, and a tween already in flight is not re-aimed.
  It is no longer reachable through a stale frame, which is what the round-5 fix removed.
* The plain page step cannot reach the exact end of the document when the last screenful is partially
  filled — that is what the `Shift` edge jump is for — and a page down near the end lands on the last full
  screenful, not on the document's very last line.
* A page up depends on the page history. If the reader scrolls by hand between two page turns the history is
  cleared, so the first page up after a manual scroll falls back to the line estimate instead of returning to
  the exact position they paged down from. That is deliberate — a remembered position the reader has left is
  not a way back — but it means a down/up round trip is only exact while the page pair is the only thing
  moving the viewport. A turn *in flight* no longer counts as a manual scroll (the round-6 fix), so pressing
  the button twice in quick succession keeps the history intact instead of rebuilding it mid-animation.
* The page-up animation's span is the *current* page step, not a recorded one, because the history only
  survives while the geometry is unchanged — and under that condition the two are the same number. The one
  place they can disagree is a page down whose request the list clamped to the last full screenful: the
  history records the step that was asked for, the turn travelled less, and the page up that follows therefore
  starts its animation a clamp's width below the reader and nudges forward on its first frame. It is bounded
  by the clamp, it only happens at the document end, and it is not a bounce — the frames are still one line —
  but closing it would need the span re-measured from the frame that landed.
* During an animation the frames are expressed as an offset into an item that may be a page above them, so the
  list lays out the items in between as well as the visible ones — up to about twice the work of a settled
  frame, for the eight travelling frames of a turn. Bounded and short, but it is the cost of keeping the
  offset non-negative, which the list requires: it paints its leading overdraw by walking *upward* from the
  offset and only measures the items it finds there, so a negative offset would leave the screen above the
  anchor measured but unpainted.
* `scroll_editor_to_bottom` does not write `top_visible_line`; the readout corrects itself on the next
  live-view capture, which is imperceptible but means a test that reads `top_visible_line` synchronously
  right after the call would see the stale value.
* The topbar's left chrome no longer mirrors the sidebar width, so the bar's left region and the sidebar's
  top edge no longer align. That alignment was never a promise (the bar is its own row), but it is a
  visible difference from iteration 56.
* In editor focus mode the bottom bar is hidden, so both toggles are hidden with it. Consistent (focus
  mode hides the sidebar and the right pane regardless of settings) but worth knowing.
* `cargo deny` was not run (not installed) — dependency-licence/advisory status is unverified this
  iteration.
* Windows-specific behaviour was not re-run on Windows this iteration; the changes are all layout-level
  and the Windows caption constants were left untouched.
* No `gpui` test harness is wired into this workspace, so the page arithmetic and the *motion* are the parts
  of the page step with unit tests — the geometry it is fed, the page history, the enabled state and the tween
  wiring are held by the audit guard and by the manual checklist. The tests do now model the frame lag (three
  lags, a five-down/five-up walk and an exact-return assertion) and the animation itself (monotone travel,
  containment, first frame on the reader, and non-increasing frame distances in both directions), so what is
  *not* covered is the plumbing rather than the maths or the curve.
* Read-only mode blocks editor **content** mutations, not file operations: rename, move and delete still work
  while the lock is on, exactly as they do under reading mode. That is deliberate (a read-only *vault* is a
  different feature), but the lock's name does not say so, and a reader who expects a full lock will be
  surprised by the file tree.
* The lock is one window-wide flag with no per-note exception: there is no way to keep one note editable while
  the rest are locked, and no way to lock a single note without locking every note. Both are consequences of
  it being a setting rather than a field on the document.

## What matters next

* **Test the plumbing the page step is fed.** The arithmetic, the motion and the path builders are
  unit-tested (`editor_page_target_y`, `editor_page_offset_for_y`, `editor_list_offsets_match`,
  `editor_scroll_eased`, `editor_page_down_path`, `editor_page_up_path`), but `editor_page_target`,
  `record_editor_page_target`, `settle_editor_page_history`, `editor_page_path` and
  `editor_page_controls_enabled` still need a window. A `TestAppContext`-based test that mounts a document and
  asserts a page down leaves two lines of overlap, that a down/up round trip is exact, and that a manual scroll
  between two turns clears the history would close the last gap. The history rules in particular (pop on up,
  settle after landing, clear when stale, *not* clear while travelling) are the kind of thing a unit test
  would pin far more cheaply than the manual checklist can.
* **Close the document-end clamp imprecision.** A page up after a page down the list clamped starts its
  animation a clamp's width below the reader, because the history records the step that was *asked for* rather
  than the distance actually travelled. Measuring the span from the frame that landed would close it; the
  question to answer first is whether it is worth the extra read, since it only shows at the end of a document
  and only for one frame.
* **Decide whether the read-only lock should cover the file tree.** Today it does not, and that is defensible
  — but it is the first thing a reader will try. Either extend the predicate to the tree's rename/move/delete
  call sites (a different set of guards, and a wider promise), or rename the menu row so it says what it
  locks. Leaving it as an unstated boundary is the one option that is not fine.
* **Land the 32-line `gq` fix as its own note.** It silently weakened 32 guards to plain `grep` (no git
  tracking, no untracked-file blindness), so any guard written between then and now was weaker than it
  read. Re-probe those guards against untracked-file scenarios to confirm none of them depended on the
  fallback's laxer matching.
* **`render_git_history_popup`'s `git_popup_right` is hand-computed** from the topbar cluster order.
  Adding or removing any control to the right of Git means editing that sum; a guard that derives it
  would be better than one that pins the literal.
* The status-bar readout strip is now the flexible child with gated contents. If a second readout group is
  added, keep it inside that one strip or the pane toggle will drift.
* Consider whether the rail mode icons should stay lit when the sidebar is on but the panel is scrolled
  out of the window (narrow window) — today "visible" is the setting, not the painted rectangle.
* `page_editor_viewport` is also the minimap's drifting-track-click step, so the minimap now inherits the
  animated page turn. Worth a look in the app: a track click during a minimap drag may want to stay
  immediate.
