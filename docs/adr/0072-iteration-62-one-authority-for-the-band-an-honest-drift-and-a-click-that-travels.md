# ADR-0072 — Iteration 62: one authority for the band, an honest drift, and a click that travels

**Status:** accepted

**Supersedes:** three rules in ADR-0071, each quoted below. ADR-0071's fixed-scale miniature, its
translated (never clipped) atlas, its restored drag and its acceptance criteria 1–6 all stand; what
changes is *which frame* places the band, *what* the drift is measured from, and *what a click names*.

> "`p = clamp(viewport_start_row / (total_rows - span), 0, 1)`" (ADR-0071, Decision)

The band's progress is no longer computed from the atlas's own visual rows. It is the **editor
scrollbar's** progress, read from `scrollbar_metrics(ScrollbarKind::Editor)`. The two are the same
number on an unwrapped note and differ slightly on a wrapped one — the atlas counts visual rows, the
scrollbar counts stable source-line units — and the field reported exactly that residual disagreement
as "the highlight and the scrollbar are slightly out of sync". ADR-0071 had already said the editor
scrollbar is the source of truth; this record makes the band obey it instead of re-deriving it.

> "`offset_rows = p * (total_rows - panel_rows)      // mapOffset / pitch, 0 when it fits`"
> (ADR-0071, Decision)

The drift is now measured from the **row the viewport actually starts at**, not from the progress:
`offset = clamp(viewport_start_row − band_top, 0, H_map − H_view)`. The bound is what keeps the atlas
from sliding past its own end, and on a proportional note the expression reduces *exactly* to the
superseded one — so the specification's worked example (`H_map = 1.5 × H_view`, 10 % of scroll is 5 %
of the panel) is still the value this code produces, and is still a unit test. On a wrapped note it is
the honest value, which is what keeps the band covering the rows the editor is showing.

> "**Click the map**: the clicked row is centred — `scrollTop = clamp(contentY / s − H_view / 2,
> H_doc − H_view)` — which is Sublime's gesture." (ADR-0071, *What each gesture does now*)

A click no longer names a place in the atlas's picture. It names a **scrollbar position**:
`progress = clamp(click_fraction − visible_fraction / 2, 0, 1)`, the same rule the three list
scrollbars already used, applied to the editor and to the minimap alike. On a long (drifting) note the
content under the cursor is therefore *not* what lands, and that is accepted: the scrollbar is the
source of truth, and a click names a scroll position. It also means a press at the same screen height
means the same progress on the minimap and on the scrollbar, which is what makes the two gestures one
rule rather than two.

## Decision

1. **One authority.** `MinimapTextureCache::panel_rows()` publishes the painter's **exact** panel height
   in rows (not a ceiling of it), and `minimap_scroll_progress()` publishes the editor scrollbar's
   progress. The band's top is `progress × (min(H_doc, H_view) − H_slider)`; the atlas offset is
   `clamp(viewport_start_row − band_top, 0, H_map − H_view)`. The painter and every pointer gesture go
   through the same `minimap_scroll_geometry`.

2. **The band's extent is a count of rows, never a difference of rows.**
   `minimap_viewport_rows` returns `(start_row, viewport_rows)`. Deriving the extent from
   `end − start` collapsed the band to the editor's bottom padding (≈ 4.8 rows of 27) at the very end of
   a note, because the viewport's start row saturates at the document's last row there. That is a
   second, independent desync the field was seeing.

3. **A click travels; a drag does not.** `animate_editor_scroll_to_progress` walks
   `EDITOR_SCROLL_TWEEN_FRAMES` frames of `EDITOR_SCROLL_TWEEN_FRAME` through `editor_scroll_eased`,
   applying each frame with `apply_scrollbar_progress` — so the arrival reaches the note's real bottom,
   past the last block, and the move is the same ease a find hit or a page turn uses. It is keyed on
   `editor_scroll_tween_generation`, the generation the editor's own tweens already use, so a page turn,
   a find jump, a drag or a newer press cancels it without knowing about it. `update_scrollbar_drag` and
   `update_minimap_drag` keep calling `apply_scrollbar_progress` **directly** — the hand is the
   smoothing (ADR-0067).

4. **The three list scrollbars keep their direct move.** There is no list tween in this app, and
   inventing one for the tree would be a second scroll animation for no reported reason.

`minimap_click_progress` (the content-space mapping) is deleted with its callers.

## Consequences

* The band and the thumb cannot disagree: both are placed by the same `progress`.
* Criterion 5 of the specification ("the band's height is fixed during a scroll") now also holds *at the
  end of the note*, where the extent used to collapse.
* Criterion 3 still holds exactly, and is still `the_map_drifts_by_the_documented_fraction_of_the_panel`.
* The atlas's bottom edge can never leave the panel, so the band never sits over empty background.
* A click on the minimap and a press on the editor's scrollbar track at the same screen height are now
  the same gesture, which is the property that made the two behaviours diverge in the field.

## Verification

* `scripts/source-audit.sh`: eight guards amended to the new frame, each keeping its own invariant —
  `Iteration 26 …`, `Iteration 38 minimap distinguishes click animation from viewport-marker drag`,
  `Iteration 40 minimap track click and marker drag …`,
  `Iteration 51 minimap drift locks to the scrollbar …`, `Iteration 60 the minimap marker extent …`,
  `Iteration 61 a scrollbar track press …`, `Iteration 61 the minimap is a fixed-scale map …`,
  `Iteration 61 the minimap marker is anchored on the scrollbar thumb centre` — plus the new
  `Iteration 62 …` guards and this record's bundling guard.
* Unit tests: `the_band_covers_the_row_the_viewport_starts_at`,
  `the_map_offset_never_leaves_the_panel`, and the strengthened
  `the_band_height_does_not_change_during_a_scroll` (which now also pins the saturated end of the note).
* `cargo deny` is not installed and was **not run**.
* **The runtime proof is the reader's rebuild.** There is no gpui test harness (`TestAppContext` appears
  nowhere), so no automated test here can press a track, click a minimap or watch a tween land.
