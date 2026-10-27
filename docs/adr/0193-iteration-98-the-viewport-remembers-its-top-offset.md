# ADR-0193: Iteration 98 — the viewport remembers how far into its top block it was

- Status: Accepted
- Date: 2026-10-27

## Context

The reader's report: switching back to a tab restores a viewport that is *a little above* the place it
was left, and the caret at the bottom is off screen. Reading the code found a lossy round trip.

`capture_active_view_state` recorded the top of the viewport as a **source line**:

```rust
let top_line = top.item_ix;
let top_source_line = self.editor.source_line_for_block_index(top_line);
self.vault.session.upsert_file_view_state(
    document.relative_path.clone(),
    document.editor.cursor_offset().0,
    editor_selection_anchor_offset(document),
    top_source_line,
);
```

`restore_active_view_state` set `pending_scroll_source_line`, and the frame that consumed it scrolled
to `block_index_for_source_line(source_line)` with `offset_in_item: px(0.0)`.

A source line names a whole **block**, and a block that soft-wraps is several painted rows tall — the
reason `EditScrollAnchor` already carries an `offset_in_item`. Dropping it on the navigation path
meant the restore always landed at the block's own top, i.e. *above* where the reader was. On a tall
wrapped paragraph the miss is most of a page; on ordinary prose it is the fraction of a line the
reader had scrolled into the top block, which is exactly "a bit higher than it should be".

## Decision

**The saved viewport records its sub-block offset, and the restore applies it.**

- `FileCursorScrollState` gains `top_offset_px: u32` (`#[serde(default)]`, so a session written by an
  earlier build deserializes). It is an integer rather than `f32` so the struct keeps `Eq` — the
  session is compared, and `f32` is not `Eq`.
- `EditorViewState` gains `pending_scroll_offset_px: Option<f32>`, carried *beside*
  `pending_scroll_source_line`, not inside it: the line remains the anchor every other caller sets,
  and the offset is an optional refinement only the restore provides.
- Every assignment to `pending_scroll_source_line` or `pending_scroll_line` clears the offset, so a
  stale offset can never move a scroll it does not belong to. The consumer reads it with `.take()`.
- `rounded_scroll_offset_px` is the one conversion, and it answers `0` for a negative or non-finite
  pixel — a list that has not been laid out is not a place in a document.

## Consequences

- A tab switch returns the viewport to the exact pixel it was left at, so the caret the reader was
  looking at is on screen again.
- The offset is in logical pixels, so a restore after a **zoom change** is approximate. That is
  accepted: the reader's report is about switching tabs within one session, at one zoom, and a
  line-plus-offset is still strictly better than a line alone.
- The horizontal tab reorder, the find/jump scrolls and the reading-mode switch are untouched: they
  set the line (and clear the offset), which is what they always meant.
