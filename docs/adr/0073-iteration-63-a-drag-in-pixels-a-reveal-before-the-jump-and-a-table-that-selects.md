# ADR-0073 — Iteration 63: a drag in pixels, a reveal before the jump, and a table that selects

**Status:** accepted

**Supersedes:** two rules, each quoted below. Everything else in the records they come from stands.

> "`update_scrollbar_drag` and `update_minimap_drag` keep calling `apply_scrollbar_progress`
> **directly** — the hand is the smoothing (ADR-0067)." (ADR-0072, Decision §3)

The *shape* of that rule is unchanged — a drag is still a direct move and is still never animated — but
what the hand moves the position *through* is replaced. A drag no longer travels through the
source-line-unit progress; it travels through GPUI's own pixel-domain scrollbar protocol.

> "Both doors — the panel's `To file` and the status-bar speaker — now call this route, so the two cannot
> disagree about what "go to the file being read" means." (ADR-0063, Decision)

The three-way tab choice in `reveal_read_aloud_file` is unchanged and still the only route. What changes
is that there are now **three** doors rather than two, and that they share one more rule: the file is
resolved and focused *before* anything moves inside it, and a note already on screen is left alone.

## Context

Three field reports, none of them related to each other:

1. **"и редактор и минимапа при попытке пролистывания drag — дергаются, а точнее перескакивают"** — dragging
   the editor's scrollbar thumb, or the minimap's band, made the position **jump** instead of moving
   smoothly, pixel by pixel. "а должны плавно попиксельно как обычный скроллбар двигать позицию, а область
   под минимапу плавно без рывков сдвигать и дейфовать корректируя немного."
2. **"follow up by lines" must first resolve the file, then jump.** The player's "follow" control was
   expected to do what the status speaker does — work out which tab should show the spoken note, put it
   there, and only then go to the line. Instead, pressing it did nothing visible.
3. **"Выделение текста таблицы в режиме чтения не работает — нужно доделать чтобы можно было выделять
   верно."** A drag-selection across a rendered Markdown table selected nothing that could be seen.

## Decision

### 1. A drag moves the position in the pixel domain

`WorkspaceWindow::set_editor_scroll_from_drag_progress(progress, cx)` is the new drag setter. It names the
position as a fraction of the list's **frozen pixel travel** and hands it to GPUI:

```rust
let max = f32::from(self.editor_list.max_offset_for_scrollbar().height);
let offset = -max * progress.clamp(0.0, 1.0);
self.editor_list.set_offset_from_scrollbar(Point { x: px(0.0), y: px(offset) });
```

`max_offset_for_scrollbar` is frozen by `scrollbar_drag_started`, so the pair is stable for the whole
gesture and the mapping cannot move under the hand as overdraw rows are measured.

Why the old path jumped. `apply_scrollbar_progress` reaches the list through
`editor_scrollbar_target_offset(progress, …)`, which names a **source line** and lets GPUI resolve it with
`items.find(Height, Bias::Right)`. That floors the target to a line, so a drag could only ever land on
line boundaries — the sub-row part of the pointer's travel was discarded every frame. Worse, the
`(item, offset_in_item)` it produced was then collapsed to zero whenever `bounds_for_item` returned
`None` for a target row that had not been laid out, so the position snapped to the start of a block.
Both effects are visible as a jump, and both disappear when the request is expressed in the one unit the
list is actually laid out in: pixels.

The three **list** scrollbars (tree, outline, git history) keep the source-unit move. Their rows are one
fixed height, so `apply_scrollbar_progress` is already exact to the row there and there is nothing to fix.

The minimap's band drag and the editor's thumb drag are one gesture on one surface (ADR-0072), so they
call the same setter. Neither calls `apply_scrollbar_progress` any more.

### 2. The painted progress is read from the same frozen pair while a hand owns the scroll

`scrollbar_metrics(ScrollbarKind::Editor)` now prefers `editor_drag_pixel_progress()`:

```rust
let progress = if let Some(drag_progress) = self.editor_drag_pixel_progress() {
    drag_progress
} else if frame.at_real_bottom {
    1.0
} else {
    scrollbar_progress_from_units(frame.top_units, frame.total_units, frame.visible_units)
};
```

`editor_drag_owns_scroll()` is true for the editor scrollbar's own drag **or** the minimap's band drag, so
both the thumb and the band are placed from the position the pointer just asked for. The progress is
**read back** from the list rather than remembered, which keeps the scrollbar the one authority (ADR-0072)
instead of introducing a second one.

This closes a second, independent desync. The source-unit progress came from the prepaint row capture,
which is **one frame stale**, and its `at_real_bottom` fallback is a different formula from the measured
one — so the thumb could flip between two authorities mid-drag. During a hand-driven scroll neither the
stale capture nor the flip can be reached.

### 3. A click still travels; only a click

`animate_editor_scroll_to_progress` is untouched: `EDITOR_SCROLL_TWEEN_FRAMES` frames of
`EDITOR_SCROLL_TWEEN_FRAME` through `editor_scroll_eased`, keyed on `editor_scroll_tween_generation`. A
press on the track or the map names a **position**, and a position is arrived at; a drag names a
**displacement**, and a displacement is followed. The two do not share a setter, and the drag setter is
deliberately not reachable from the tween.

### 4. Read Aloud resolves and focuses the note before it moves inside it

`WorkspaceWindow::reveal_spoken_document() -> bool` is the one route:

```rust
let Some(document_id) = self.read_aloud.plan.as_ref().map(|plan| plan.document_id) else {
    return false;
};
if self.vault.active_document == Some(document_id) {
    return true;
}
let Some(file_id) = self.file_id_for_document(document_id) else {
    return false;
};
self.reveal_read_aloud_file(file_id);
self.vault.active_document == Some(document_id)
```

It returns **whether the spoken note is on screen once it returns**, and the three doors read that answer:

* the status speaker (`follow_read_aloud_position`) — `let on_screen = self.reveal_spoken_document();`,
  then `ensure_current_read_aloud_visible()`, and the caret is written **only** `if on_screen`;
* the player's "To file" (`jump_to_current_read_aloud_chunk`) — reveal, then scroll;
* turning follow **on** (`set_read_aloud_follow`) — the reported door. It previously scrolled only, which
  scrolled whichever note happened to be open to a line belonging to a different document: the visible
  effect was nothing at all. It now takes the same route.

The short-circuit is the point of the `bool`. "Go to the file being read" must never replace the tab the
reader is in when that tab is **already** showing the file — the replacement would destroy the reader's
place in the note in front of them for no reason.

The caret is gated on the answer because the reveal can legitimately end with a *different* note on
screen (`file_id_for_document` can fail, or a pinned tab can send the file to a new tab that is not the
one the plan will be read from). Writing a caret into a document that is not on screen is the bug the
gate exists to prevent.

### 5. A session cannot outlive the note it speaks

`reveal_spoken_document` is synchronous, and it is safe to be: `tick` now ends a session whose document
the vault has pruned.

```rust
if self.read_aloud.plan.as_ref().is_some_and(|plan| !self.vault.documents.contains_key(&plan.document_id))
    && self.read_aloud_session_active()
{
    self.stop_read_aloud(cx);
    self.show_notice("Read Aloud stopped because the note it was reading is no longer open");
    changed = true;
}
```

A plan is `(document_id, revision)`-bound (ADR-0035) and the vault prunes a **clean** document once no tab
references it, so closing the tab of a clean note being read used to leave a plan naming a document that
no longer exists. Such a session is unreachable in every direction at once: the band has no document to
paint into, the reveal has no file to open, and the position has nothing to restore. This is the same rule
the edit-continuity path already applies when it finds the note gone, applied where the session's document
is first asked for.

The block runs **before** `let read_aloud_change = …`, so the same frame cannot act on a plan it has just
declared dead.

`ensure_current_read_aloud_visible` therefore keeps its early return on a missing document. That is now a
statement about a plan the pump has not looked at yet, not a silent no-op with nothing to retry — there is
nothing to scroll and no caret to place in a note that does not exist, and there is deliberately no queued
reveal to leave behind.

### 6. A rendered table row draws the row's highlights, sliced per cell

A rendered Markdown table row has **no layout of its own**: the table places the cells, so the second
column's glyphs are not where a layout of the concatenated cells would put them. Two consequences, both
of which were gaps rather than decisions:

**The row never carried a layout at all.** The table arm of `render_editor_block` left `text_layout` as
`None`, so the row registered no pointer geometry and no highlights could be mapped against it.

**Each cell was rebuilt from its own text.** `StyledText::new(cell.text.clone())` carries **no highlights**
— not the writer's selection, not the search matches, not the spoken chunk. A selection over a table
therefore had nothing to paint, which is the report.

Both are fixed by drawing the row's **prepared** text, sliced to the range the projection recorded for the
cell, with the row's highlights rebased onto that range:

```rust
let slice = prepared.text.get(cell.visible.clone()).unwrap_or("");
let mut highlights = clip_highlights(&prepared.highlights, cell.visible.clone());
if is_header {
    for (_, style) in highlights.iter_mut() {
        style.font_weight = Some(FontWeight::BOLD);
    }
}
let content = StyledText::new(slice.to_owned()).with_highlights(highlights);
```

The header's weight is written **onto** the highlights the row already carries rather than added as a
range of its own: those highlights partition the cell's bytes, and a second entry over the same byte would
be a competing answer for it.

The projection is what makes the slice correct. `project_table_row` now hides the pipe chrome between
cells and records each cell's range of the row's visible text (`MarkdownTableCell::visible`), so the row's
visible text is exactly the cells concatenated:

```
&block.visible_text()[cell.visible.clone()] == cell.text     // for every cell of every rendered row
```

That is a property of the projection, and it is a test rather than an assumption
(`a_rendered_table_row_visible_text_is_exactly_its_cells`, over a bold cell, escaped `\|` pipes, CJK and an
empty cell). A cell holding `**bold**` draws four bytes fewer than it holds, which is why the range cannot
be recomputed from the cell's text length.

The `\|` case is why the projection hides a **two-byte** escape behind a one-byte pipe: a rendered table
draws the pipe and not the backslash, so keeping both bytes would make the drawn cell one byte wider than
the cell's own text and would let a selection cover a backslash nobody can see.

### 7. The pointer is answered by the cell it is over

`EditorPointerRowLayout` gained `cells: Rc<RefCell<Vec<EditorPointerCellLayout>>>`. Each cell pushes its
own painted bounds, its own text layout and the visible offset it starts at, during prepaint; the row's
capture reads the list in the same prepaint (the cell canvas is added after the text child, so the text
has been laid out by then).

`source_offset_for_pointer_row` resolves a cell first and falls back to the row's own layout:

```rust
if let Some(cell) = pointer_cell_for_point(&row.cells.borrow(), point) {
    return source_offset_for_pointer(block, Some(&cell.layout), cell.visible_offset, point);
}
source_offset_for_pointer(block, row.layout.as_ref(), row.visible_offset, point)
```

`pointer_cell_for_point` is the pure choice, and it is split out so it can be tested without a text
system: the cell whose box **contains** the point wins, and failing that the **nearest** cell does. The
second rule is not decoration — a point in the row's own chrome (the 1px column divider, the padding
around the table) is not inside any cell, and without it a drag that crossed a column boundary would name
no byte at all and stop extending. The nearest-cell rule is what a text editor does with a click past the
end of a line.

## Consequences

* A drag on either surface moves the position one pixel per pixel of pointer travel, and the thumb and the
  band are painted from the same frozen pair. There is no stale capture and no authority flip mid-drag.
* A click still travels through the shared ease to a scrollbar-stop position; a drag is still never
  animated (ADR-0067). The two are now separate setters rather than one, so neither can borrow the other's
  semantics.
* Turning follow on, the status speaker, and "To file" all resolve and focus the spoken note first, and all
  three leave an already-active note alone.
* A Read Aloud session whose note is no longer open ends, with a notice, instead of lingering as a plan
  that nothing can act on.
* Table cells now carry the row's highlights, so a selection paints inside a table, and the header stays
  bold without a second highlight range.
* A drag-selection across a table names a byte in the cell it is over, including in the chrome between
  cells.

## What is deliberately not changed

* `reveal_read_aloud_file`'s three-way choice (existing tab → current tab → new tab) is untouched, and it
  remains the only place the choice is made.
* `ensure_current_read_aloud_visible` still writes `pending_scroll_source_line` and still returns before
  the caret when follow is off. Follow remains the caret's owner (ADR-0051).
* The three list scrollbars keep the source-unit progress. ADR-0065's rule that a short document stays
  scrollbar-free is untouched: the pixel-domain progress is only consulted while a hand owns the scroll.
* ADR-0023's "rendered tables while inactive, with whole-table source reveal while the caret is inside the
  table" is untouched. No cell editing was added.

## Verification

* `scripts/source-audit.sh` guard **`Iteration 63 an editor drag moves the position pixel for pixel and
  only a click travels`** (new): the drag setter names a pixel offset through
  `set_offset_from_scrollbar` and never mentions `editor_scrollbar_target_offset`; the editor thumb routes
  to it and the three list scrollbars keep `apply_scrollbar_progress`; the band drag calls the same setter
  and no longer calls `apply_scrollbar_progress(ScrollbarKind::Editor, …)`; `editor_drag_owns_scroll`
  covers both surfaces; `scrollbar_metrics` prefers `editor_drag_pixel_progress` **with its whole
  `if/else` chain**; and the tween keeps its frames, its ease and its generation and does not use the drag
  setter.
* Guard **`Iteration 63 follow resolves and focuses the spoken note before it moves the reader`** (new):
  `reveal_spoken_document` returns `bool`, short-circuits on an already-active note, resolves the file and
  calls `reveal_read_aloud_file`, and answers from the vault; in `follow_read_aloud_position` the reveal
  call is pinned to come **before** `ensure_current_read_aloud_visible` and the caret is gated on
  `on_screen`; all three doors call it; and `tick` ends a session whose document is gone **before** it asks
  for the plan.
* Guard **`Iteration 63 a table row draws its own highlights and answers the pointer per cell`** (new):
  `MarkdownTableCell::visible` exists; the projection records it and hides the chrome;
  `StyledText::new(cell.text.clone())` is **absent** from `render_editor_block`; the cell slices
  `prepared.text` by `cell.visible` and rebases the row's highlights onto it; each cell pushes an
  `EditorPointerCellLayout`; `source_offset_for_pointer_row` prefers a cell and still falls back;
  `pointer_cell_for_point` contains-then-nearest; and the two tests (the golden property and the unit
  choice) exist.
* Guard **`Iteration 63 decision record and report are bundled`** (new).
* Two existing guards are **re-pinned**, both because this iteration changed the code they pin and neither
  because the rule they state was abandoned:
  * `Iteration 59 the go-to-file control reuses a tab instead of clobbering one` — the two doors now call
    `reveal_spoken_document`, so the guard asserts the shared helper (including its already-active
    short-circuit and its `bool` answer) and that all three doors route through it.
  * `Iteration 51 Read Aloud follow owns the caret and any hand-made caret move ends it` — the guard sliced
    from `ensure_current_read_aloud_visible` to `queue_read_aloud_window`, and this iteration inserted
    `follow_read_aloud_position`, `reveal_spoken_document` and `reveal_read_aloud_file` into that span. The
    slice now ends at `read_aloud_targets_active_document`, so it pins the one function it names instead of
    swallowing three more. (Without the re-pin the guard would have stayed *green* while its
    `set_cursor(placed, false)` assertion became satisfiable by a different function.)
* `cargo test -p inkvault-core` — the new
  `a_rendered_table_row_visible_text_is_exactly_its_cells` in `crates/core/tests/display_map_golden.rs`.
* `cargo test -p inkvault-app` — the new `a_table_row_answers_with_the_cell_under_the_pointer`, which pins
  the contains-then-nearest choice including the two 1px-divider cases and both out-of-table edges.
* **The runtime proof is the reader's hand.** No automated test in this repo can press a scrollbar and feel
  the travel, or watch a table selection paint. What is asserted here is the structure the reports named;
  the acceptance is a rebuild and a drag.

## Related

* `docs/adr/0072-…` — one authority for the band, an honest drift, and a click that travels.
* `docs/adr/0068-…` — the minimap drag travels, and it shares one function with the scrollbar drag.
* `docs/adr/0067-…` — a drag is never smoothed.
* `docs/adr/0063-…` — going to the spoken note reuses a tab.
* `docs/adr/0035-…` — a speech plan is `(document_id, revision)`-bound.
* `docs/working/inkvault-iteration-63-worklog.md` — the reconnaissance this iteration worked from.
