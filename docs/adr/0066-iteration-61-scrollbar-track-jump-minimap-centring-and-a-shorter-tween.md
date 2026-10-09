# ADR-0066 — Iteration 61: a scrollbar track press jumps the surface, the minimap takes the editor's bottom padding and centres on the thumb, and the scroll tween is shorter

**Status:** accepted

**Supersedes:** two clauses in ADR-0044, both about the drift lock.

ADR-0044 decided that

> "The marker itself is still painted from `(viewport_start - window_start)`, so this single placement is
> what makes the marker and the scrollbar thumb **coincide**; no second geometry path and no change to the
> marker drawing code."

"Coincide" is now **centres coincide**: the anchor passed to `follow_window_start` is the thumb's centre
less half the marker's own height, so the two indicators line up on their centres rather than their tops.

ADR-0044 also decided, of the same lock:

> "**The clamp is the one place the lock can break, and it is documented rather than hidden.** The window
> cannot scroll past its own end, so within the last few percent of the document the marker can sit below
> the thumb."

The clamp no longer engages in that last stretch: the drifting window's total now includes the editor's
own bottom padding as extra rows, so it does not run out of track while the editor still has distance to
travel. Everything else in ADR-0044 stands — the two regimes, the regime-dependent track click, the
hysteresis of the margin follow, and the marker drawing code itself.

## Context

One field request and three refinements of the same two surfaces:

1. a press on the **empty scrollbar track** did nothing;
2. the minimap had **no free space** inside it, so at the very bottom of a note the marker's bottom edge
   jumped;
3. the minimap marker and the scrollbar thumb were aligned by their **tops**, which reads as an offset;
4. the scroll **transition** felt "sticky".

## Decision

### 1. The scrollbar track is a target, and a press on it centres the thumb on the pointer

`render_scrollbar` rendered **only the thumb** — an absolutely-positioned rounded rect — so a press above
or below it hit whatever was underneath and the scrollbar did nothing. Each thumb is now wrapped in a
**track**: `.absolute().top(0).right(0).bottom(0).w(width + inset*2)` with a `MouseButton::Left` handler
that calls the new `jump_scrollbar_to_pointer`. The thumb is the track's **child**, so GPUI's
deepest-first dispatch runs the thumb's own handler first and its existing `stop_propagation()` keeps a
thumb press from also jumping; the geometry is unchanged, because the thumb's `.right(inset)` is still the
same edge. Applied to all four scrollbars (`Tree`, `Editor`, `GitHistory`, `RightPane`), so the behaviour
is one rule rather than an editor special case.

The jump **centres** the thumb on the click: `thumb_top = pointer_y - origin_y - thumb_height/2`. The
reader pointed at a *place*, so the place they pointed at ends up in the middle of the viewport; putting
the thumb's top under the pointer would land them half a thumb above where they aimed. It is also what
makes a click and a drag the same gesture — a drag grabs the thumb wherever it was pressed, and a click
is that gesture with the grab point at the thumb's centre. Because the click arms the drag with that same
offset, the press can become a drag without a second jump.

Two helpers came out of the existing drag so the click could not become a second implementation:
`arm_scrollbar_drag(kind, pointer_delta, cx)` (the `scrollbar_drag_started` / follow-disabling calls plus
the field write) and `apply_scrollbar_progress(kind, target_progress, viewport_height, cx)` (the four-arm
`match` that turns a track fraction into a scroll).

### 2. The drifting minimap window carries the editor's own bottom padding

The editor gives its **last block** `EDITOR_BOTTOM_PADDING` (140 logical px, `ui/editor.rs`) of free space,
so at the bottom of a note the reader can scroll past the last line into blank. The minimap's retained
atlas is exactly `visual_row_count` rows tall and its window was clamped to
`[0, visual_row_count - visible_rows]`, so it had no such space: the window ran out of track while the
editor still had distance to travel, the lock's clamp engaged in the last few percent, and the marker —
whose painted position the lock is what keeps stable — jumped.

When the atlas is actually clipped (drifting), the window's total is now
`visual_row_count + minimap_bottom_padding_rows(scale_factor)`, with

```
minimap_bottom_padding_rows(scale) = round(EDITOR_BOTTOM_PADDING * scale / MINIMAP_VISUAL_ROW_PITCH_PX)
```

The conversion is the faithful one: the padding is `EDITOR_BOTTOM_PADDING` *logical* px in a panel that is
the same logical height as the editor viewport, and one minimap row is `pitch / scale` logical px. The
atlas is still only `visual_row_count` rows tall, so the extra rows paint as the same free space the
editor shows. A document that **fits** is not padded — it must not become scrollable — which is what
`follow_window_start`'s own `total_rows <= visible_rows` early return protects, and what the existing test
`short_minimap_never_scrolls_into_blank_panel_space` pins.

### 3. The minimap marker is anchored on the thumb's centre

`editor_scrollbar_thumb_fraction` returned the thumb's **top** fraction, and that was the anchor the
painter placed the marker on. The two indicators answer the same question and sit in the same flex row, so
the eye compares them directly, and lining up their tops makes the shorter one look offset by half the
difference.

It is replaced by `minimap_marker_anchor_fraction(marker_rows, scale_factor)`, which returns the thumb's
**centre** less half the marker's own height fraction. The marker's height fraction is computable on the
app side — `minimap_viewport_rows` returns its row extent, and the panel's row count is
`viewport_height * scale / pitch` — so the painter still takes one number and its drawing code is
unchanged. `None` (no scrollbar: the document fits) still leaves the minimap on its own short-document
geometry.

The marker's hit test (`MinimapTextureCache::viewport_marker_fraction`) is unaffected: it derives the
marker's fraction from the *painted* window, so it follows the anchor automatically.

### 4. The scroll tween is shorter, not faster per frame

`EDITOR_SCROLL_TWEEN_FRAMES` and `MINIMAP_SCROLL_FRAMES` drop from 9 to 7, leaving the 14 ms cadence
alone: 126 ms → 98 ms. The cadence is already about one 60 Hz frame, so shortening it would only make
steps land in the same painted frame, while a shorter *count* shortens the slow tail of the cubic ease-out
`1 - (1 - t)^3` — 87.5 % of the distance is covered in the first half of the time and the remaining 12.5 %
takes the other half, and that tail is what reads as the viewport sticking at the end. The curve is not
touched, so a turn still decelerates.

`SCROLL_TO_TOP_FRAMES` is left alone: it is unused (the "jump to bottom" control is a direct
`ListState::scroll_to`). The page-turn tests read `EDITOR_SCROLL_TWEEN_FRAMES` directly, so they follow the
constant, and the ease-out stays concave, so `assert_page_turn_is_one_motion`'s "non-increasing frame
distances" still holds.

## Consequences

* Every scrollbar — the editor's, the file tree's, the git history's and the outline's — now jumps on a
  track press, and a press can become a drag from where it landed.
* A track press and a drag cannot disagree about what a track fraction means: they share one function.
* The minimap's last few percent no longer clamps, so the marker's bottom edge stops jumping, and the panel
  can show the same free space below the last line that the editor does.
* The marker and the thumb line up on their centres; on an unwrapped note the two are the same height and
  this is exactly the old alignment.
* Every animated editor scroll — a find hit, a link jump, a caret reveal, a page turn, a minimap click — is
  about 22 % shorter. The curve, the landing and the frame cadence are unchanged.
* `minimap_marker_anchor_fraction` now needs the device scale factor, so it is called from
  `EditorSurface::render` (which has the window) rather than from a bare `&self` context.

## Verification

* `scripts/source-audit.sh` guards (new): one per item, plus the bundling guard.
* Three existing guards were **amended** for code that moved, each keeping its own invariant:
  `custom scrollbar thumb is rounded and vertically draggable` (the thumb chain is now pinned through
  `let thumb = div()` rather than a fixed-line window after `fn render_scrollbar`, which the track element
  pushed past), `Iteration 51 minimap drift locks to the scrollbar and pages on a track click` (the anchor
  symbol is now `minimap_marker_anchor_fraction`), and `Iteration 59 a manual scroll of the file list ends
  the follow` (the tree arm's follow-disabling now lives in `arm_scrollbar_drag`, which every
  thumb-owning press goes through). Each amendment carries its own probe case.
* Unit tests: `ui::minimap::the_drifting_window_carries_the_editor_bottom_padding`, and the existing
  `short_minimap_never_scrolls_into_blank_panel_space` / `drift_window_*` tests still pin the lock.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`, 24 cases over 6 guard
  labels). The **first** run reported `non-vacuous 23/24` with one `PROBE BUG`: the case for the curve was
  anchored on `1.0 - (1.0 - t).powi(3)`, which occurs twice in the file, and that exposed a genuinely weak
  assertion — a file-wide presence check would have been satisfied by the *other* occurrence. The guard now
  pins the curve inside `editor_scroll_eased` and the case anchors there, giving `non-vacuous 24/24`.
  `cargo deny` is not installed and was **not run**.
* **The runtime proof is the reader's rebuild.** This repo has no gpui test harness (`TestAppContext`
  appears nowhere), so no automated test can press the track or paint the minimap. The guards pin the
  structure; the rebuild confirms the behaviour.
