# ADR-0079 — Iteration 64 second: a rename lane measures its own width

**Status:** accepted

**Supersedes:** one rule, quoted below. Everything else in the record it comes from stands.

ADR-0044 §1 decided, of the two list rename lanes and the editor's:

> "computes `rename_scroll_offset` against that captured width, and wraps the text in
> `div().relative().left(px(-rename_scroll))` exactly as the tree does"

The **shift mechanism** is unchanged and the shared `rename_scroll_offset` is unchanged. What is replaced is
what the tree's lane handed it: the phrase "exactly as the tree does" named a lane that computed its own
viewport as `sidebar_width − fixed_width`. All three lanes now measure themselves, so "exactly as the tree
does" is still true and the tree is now right.

## Context

The reader, on the ADR-0077 build:

> "Переименование — когда пролистываем (длинное), хвост с кареткой не виден (в смысле не в области видимости
> а где-то правее чем надо)"

Three surfaces rename a name in place: the file tree's row, the flat file list's row, and the editor's inline
title. All three shape the name, compute `rename_scroll_offset(caret_x, text_width, viewport_width)` and shift
the text box left by it, so the caret stays inside the clipped single-line field.

Two of them passed the wrong `viewport_width`. The inline title captures the width its row actually painted
(`inline_title_bounds`) — ADR-0044 §1 introduced that seam. The tree and the flat list passed
`sidebar_width − fixed_width`, a hand-kept sum of every sibling's width in the row. That sum **over-estimates**
(the paddings, gaps and per-row extras it enumerates do not add up to what the row spends), and
`rename_scroll_offset` clamps its travel to `text_width − viewport_width`:

```rust
let max_scroll = (text_width - viewport_width).max(0.0);
```

Too large a viewport therefore means too little scroll, and the caret settles past the right edge — exactly
the reported symptom, and exactly the kind of arithmetic that looks right because every term is individually
plausible.

## Decision

1. `WorkspaceWindow` gains `rename_lane_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>`, the same seam
   `inline_title_bounds` and `minimap_interaction_bounds` already use. Only one of the two lists is on screen
   at a time and only one rename is ever active, so one cell serves both.
2. The tree lane and the flat lane each add an absolutely positioned `canvas` to the label they are already
   building, capturing the label's own painted bounds during prepaint. Nothing else about the rows changes.
3. A free helper `rename_lane_width(captured, estimate) -> f32` returns the captured width when a frame has
   produced one, and the old estimate otherwise. The estimate stays as the fallback for the **first** frame of
   a rename that began before any paint — the same one-frame seam ADR-0044 §1 documented for the inline title,
   and the reason its own consequence ("an unmeasured row produces an offset of 0, not a guess") is preserved:
   a lane captured as no wider than its own short text yields `max_scroll == 0` and therefore an offset of 0.
4. The estimate is **kept, not deleted**. Deleting it would make the first frame of every rename report a
   zero-width lane, and the fallback is what keeps that frame showing the start of the name.

## Consequences

* A long name being renamed in either list keeps its caret inside the lane, whatever the row's depth, the
  sidebar's width and the interface zoom happen to be — because the lane is measured rather than predicted.
* The three rename surfaces now share one measured geometry, so they cannot drift from each other again; the
  estimate is a first-frame fallback, not a second authority.
* The capture is one frame stale by construction, like every other bounds seam in this window. It is a
  *width*, and the width of a lane does not change while a rename is being typed, so the staleness is
  invisible — unlike a position, where ADR-0076 had to distinguish a hand's scroll from the app's.
* No persisted state, no new setting, and nothing on the row-shaping path.

## Verification

* `scripts/source-audit.sh`: a new
  `Iteration 64 a rename lane measures its own width instead of estimating it` guard pins the field, both
  capture canvases, the helper and its use at both list call sites, and asserts the estimate survives as the
  fallback.
* Unit tests for `rename_lane_width` (a capture wins; a missing or degenerate capture falls back; the result
  is never below 1) and for the existing `rename_scroll_offset` cases.
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`). `cargo deny` is not
  installed and was **not run**.
