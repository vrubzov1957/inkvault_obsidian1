# ADR-0067 — Iteration 61 correction: the scrollbar track pages, a drag is never smoothed, and the tween keeps its length

**Status:** accepted

**Supersedes:** two rules in ADR-0066.

ADR-0066 decided, of a press on the empty scrollbar track:

> "The jump **centres** the thumb on the click: `thumb_top = pointer_y - origin_y - thumb_height/2`. The
> reader pointed at a *place*, so the place they pointed at ends up in the middle of the viewport; putting
> the thumb's top under the pointer would land them half a thumb above where they aimed."

That is replaced: a track press **pages** the surface instead. Everything else in ADR-0066 §1 stands — the
track element, the thumb as its child, the dispatch order, the shared `arm_scrollbar_drag` /
`apply_scrollbar_progress`.

ADR-0066 also decided, of the tween's length:

> "`EDITOR_SCROLL_TWEEN_FRAMES` and `MINIMAP_SCROLL_FRAMES` drop from 9 to 7, leaving the 14 ms cadence
> alone: 126 ms → 98 ms."

That is reversed: both are **nine** frames again. The diagnosis in ADR-0066 §4 named the wrong culprit —
the "stickiness" was a scroll the reader's *hand* drives, not the app's transition — so the transition was
shortened for no reason and the field reported it as less pleasant.

Everything else in ADR-0066 stands: the marker's extent in visual rows, the drifting window's bottom
padding, the thumb-centred anchor, the track element and its dispatch order.

## Context

A second round of field reports on the same two surfaces, all of them about iteration 61's own changes:

1. the minimap's bottom never reached the editor's bottom, and scrolling afterwards made both jump;
2. a drag on the scrollbar or on the minimap marker should not be smoothed at all — "the smoothing is the
   hand";
3. the track press should go back to what it was, or page with the page-up/down effect;
4. the app-driven transition (a find hit, a page turn) should be a bit smoother again, as it was;
5. hovering the scrollbar showed an up/down arrow cursor, which is not wanted.

## Decision

### 1. The track pages

`jump_scrollbar_to_pointer` is replaced by `page_scrollbar_from_pointer`. A jump throws the reader's place
away on a gesture they only meant as "further down", and a track press lands *near* the thumb rather than
on a position anyone aimed at — so the thumb's own drag stays the only way to name a position. A page keeps
the reading position as the unit of travel.

The pointer's side of the thumb decides the direction, exactly as the two page keys do. The **editor**
routes to `page_editor_viewport(±1)` — the very turn the page pair runs, animation, page history and
landing included — so a track press and a page key travel identically. The three list scrollbars have no
turn of their own and page by one viewport of track: `step = visible_fraction / (1 - visible_fraction)`,
which is exactly the progress one viewport of travel spans and needs no per-kind unit table. A press on the
tree's track also ends follow, the same way a wheel does.

### 2. A scroll the hand drives is a direct move, never a tween

`update_scrollbar_drag` and `update_minimap_drag` both move the list through `scroll_to` — a direct set —
and must keep doing so. The hand is the smoothing; a tween under it is the "sticky" that was reported, and
it is also the only thing that can make the surface lag the pointer. This was already true; the correction
is that it is now **guarded**, so the next change that reaches for `request_animated_editor_scroll` from a
drag path fails the audit instead of shipping.

The tween's real subject is a scroll the **app** performs on the reader — a find hit, a link jump, a caret
reveal, a page turn, a minimap click — and those are the ones that want the longer settle.

### 3. The tween is nine frames again

`EDITOR_SCROLL_TWEEN_FRAMES` and `MINIMAP_SCROLL_FRAMES` are back to 9 (≈126 ms), with the 14 ms cadence
and the `1 - (1 - t)^3` curve untouched. See the superseded clause above: the length was cut to chase a
stickiness that lives in the drag paths, not here.

### 4. The bottom of the track and of the marker's travel is the end of the *document*

The editor's last block carries its own bottom padding, so the end of the document is **past** the last
block. Two places named the last block instead:

* `editor_scrollbar_target_offset`'s `target_progress >= 0.999` branch returned
  `item_ix: item_count.saturating_sub(1)`, which is the last block's **top** and stopped a screenful short
  of the bottom. Its own comment already said the intent was to "let `ListState` perform its own bottom
  clamp from the final item" — and the list only clamps a request at or past `item_count`, so
  `item_count` is the request that comment describes.
* `update_minimap_drag` mapped the bottom of the marker's travel to the last *source line*, so the
  minimap's bottom could never reach the editor's bottom either. At the end of the travel it now calls
  `scroll_editor_to_bottom`, the same documented past-the-end request the jump-to-bottom control makes.

This is also the mechanism behind the reported jump: the minimap's bottom left the editor short of its
bottom, so the editor's position and the window the lock placed for the marker disagreed, and the next
scroll snapped them together.

### 5. The scrollbar shows no cursor of its own

The thumb's `CursorStyle::ResizeUpDown` and the root's drag-time one are both gone. An up/down arrow is
the cursor for a **splitter**, and the scrollbar is not one; the field read it as a bug, which is what it
was. The bar is a surface you press, not a boundary you drag.

## Consequences

* A track press moves by one viewport, animated for the editor and immediate for the three lists; the
  thumb's drag remains the way to name an exact position.
* A drag on either surface can no longer be smoothed, and that is now enforced rather than merely true.
* Every app-driven scroll is back to the ~126 ms settle the field preferred.
* The scrollbar's bottom and the minimap's bottom both reach the note's real bottom, and the marker's
  window no longer disagrees with the editor's position there.
* The pointer over the scrollbar is the ordinary arrow, on hover and while dragging.
* `CursorStyle::ResizeUpDown` no longer appears in `window.rs` at all; the guard that pinned it as the
  thumb's cursor now pins the thumb's own press handler as the "vertically draggable" evidence.

## Verification

* `scripts/source-audit.sh`: the iteration-61 guard is **renamed** to
  `Iteration 61 a scrollbar track press pages the surface and a drag is never smoothed` and rewritten for
  the new behaviour; the tween guard is renamed to `…keeps its length…`; `custom scrollbar thumb is rounded
  and vertically draggable` is **amended** (draggability pinned on the thumb's press handler rather than on
  the removed cursor); the bundling guard now also requires this record. Every case whose `guard` named a
  renamed guard was re-filed.
* Unit tests: unchanged from ADR-0066 (`ui::minimap::the_drifting_window_carries_the_editor_bottom_padding`
  and the `drift_window_*` / `short_minimap_never_scrolls_into_blank_panel_space` family).
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`). `cargo deny` is not
  installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test in this repo can press a track, drag a
  thumb or hover a scrollbar: there is no gpui test harness (`TestAppContext` appears nowhere).
