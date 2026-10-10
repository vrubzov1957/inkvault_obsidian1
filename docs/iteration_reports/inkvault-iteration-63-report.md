# InkVault — Iteration 63 report

**Date:** 2026-10-10
**Status:** SUCCESS

Baseline: the end of iteration 62 (`f7f28c9`, "fix(ui): place the minimap band and the scrollbar thumb by
one progress, drift honestly, and travel a click (ADR-0072)"; tree clean). The working map for the
iteration — every code location, the mechanism of each item and the status board — is
`docs/working/inkvault-iteration-63-worklog.md`.

Five ADRs record the decisions:

* `docs/adr/0073-iteration-63-a-drag-in-pixels-a-reveal-before-the-jump-and-a-table-that-selects.md` —
  **supersedes** two rules, quoting each: ADR-0072's "`update_scrollbar_drag` and `update_minimap_drag` keep
  calling `apply_scrollbar_progress` **directly**", and ADR-0063's "Both doors … now call this route". Item 3
  supersedes **nothing**.
* `docs/adr/0074-iteration-63-correction-a-drag-names-a-source-line-position-and-the-round-trip-is-the-identity.md`
  — **supersedes ADR-0073 §1 only**, and **reverts it**. ADR-0073 §1's pixel-domain drag was a regression
  that the reader caught on the build; see *The drag regression and its correction* below. ADR-0073 §2–§7
  (the reveal before the jump, the session-liveness rule, the table-selection change) stand unchanged.
* `docs/adr/0075-iteration-63-second-correction-the-in-block-offset-is-a-distance-into-the-block.md` —
  **supersedes one rule in ADR-0074**, and corrects its **sign**. ADR-0074 got the block right and the offset
  the wrong way round; see *The sign error and its correction* below. Everything else in ADR-0074 stands.
* `docs/adr/0076-iteration-63-third-correction-a-drag-is-painted-where-it-wrote-and-a-block-is-as-tall-as-it-paints.md`
  — **supersedes one rule in ADR-0039 and one rule in ADR-0074**, quoting each. The first is the position
  authority: the capture no longer names the position while a **hand** owns the scroll. The second is the
  block height: a block is sized by the lines it **paints**, not by the settings row height. See *The fourth
  field report* below. ADR-0039's extent rule and ADR-0074 §1 both stand untouched.
* `docs/adr/0077-iteration-63-fourth-correction-a-locked-tab-and-read-only-mode-are-different-states.md` —
  **supersedes the tab-tint rule** this iteration shipped as feature (c), quoting it. A locked tab no longer
  takes the header's read-only wash at all; the lock is carried by the padlock, drawn in the same violet at
  full strength. Freezing a tab and switching the vault to read-only are independent facts, so neither
  signal is gated on the other's flag. See *The fifth field report* below. ADR-0065 §5 — the header's own
  wash — stands untouched.

**This report was corrected four times after the first delivery.** Item 1 was shipped four times: the
ADR-0073 version, which broke the drag; the ADR-0074 version, which fixed the jerk but pushed the content the
wrong way and then snapped it back; the ADR-0075 version, which fixed the sign; and the ADR-0076 version,
which is the one that stands. All four are recorded here, because the measurement that killed each one is the
useful part — and because three of the four failures were *in the fix for the first*, which is the shape a
"quick repair" takes. The same fourth report also found that feature (a), shipped in the first delivery, had
never worked at all; that one is not a regression but a dead gesture. The fifth report corrected feature (c):
it was not a bug but a modelling error — two independent states had been given one signal.

## The three field reports

The reader sent three unrelated reports after iteration 62:

1. **Both surfaces jump on a drag.** "и редактор и минимапа при попытке пролистывания drag — дергаются, а
   точнее перескакивают… а должны плавно попиксельно как обычный скроллбар двигать позицию, а область под
   минимапу плавно без рывков сдвигать и дейфовать корректируя немного." A drag must move the position one
   pixel per pixel, like a native scrollbar, and the minimap area must follow smoothly.
2. **"Follow up by lines" must resolve the file first, then jump.** The player's follow control was
   expected to do what the status speaker does — decide which tab shows the spoken note, put it there, and
   only then go to the line. "А то есть сначала проверяем и открываем файл если надо в фокус а потом уже
   переход к месту строк файла к нужным." The reader also pointed out the choice logic already exists in
   the player icon.
3. **Table selection does not work in reading mode.** "Выделение текста таблицы в режиме чтения не
   работает - нужно доделать чтобы можно было выделять верно."

## What was done

### 1. A drag names a source-line position, and its round trip is the identity (report 1)

**The jerk.** `apply_scrollbar_progress` reaches the list through
`editor_scrollbar_target_offset(progress, …)`, and the offset *inside* the target block used to come from
GPUI:

```rust
let offset_in_item = map.source_line_range_for_block(item_ix).and_then(|range| {
    let span = range.end.saturating_sub(range.start).max(1) as f32;
    let fraction = ((target_units - range.start as f32) / span).clamp(0.0, 0.999);
    self.editor_list
        .bounds_for_item(item_ix)
        .map(|bounds| px(-f32::from(bounds.size.height).max(1.0) * fraction))
})
.unwrap_or(px(0.0));
```

`ListState::bounds_for_item` answers `None` unless that exact row is `ListItem::Measured`, and a drag aims
past the rendered band **immediately** — the band is the viewport plus `EDITOR_LIST_OVERDRAW_PX` either side.
So the `None` arm was the common path, `offset_in_item` collapsed to `px(0.0)`, and the position snapped to
the **top of each block in turn**: the note advanced in steps one block tall, and the sub-block part of the
pointer's travel was discarded. That is the reported jerk.

**The fix: one block height, used by both directions of the mapping.**

```rust
fn stable_block_span(range: &Range<usize>) -> usize { range.end.saturating_sub(range.start).max(1) }
fn stable_block_height(estimated_row: f32, span: usize) -> f32 { (estimated_row * span as f32).max(estimated_row) }
fn stable_fraction_within_block(offset_in_item: Pixels, estimated_row: f32, span: usize) -> f32 {
    (f32::from(offset_in_item).abs() / stable_block_height(estimated_row, span)).clamp(0.0, 0.999)
}
fn stable_offset_within_block(target_units: f32, block_start: usize, estimated_row: f32, span: usize) -> Pixels {
    let fraction = ((target_units - block_start as f32) / span as f32).clamp(0.0, 0.999);
    px(-stable_block_height(estimated_row, span) * fraction)
}
```

`editor_scrollbar_units` (the forward direction: a `ListOffset` to the units the thumb is placed in) and
`editor_scrollbar_target_offset` (the inverse: a progress to a `ListOffset`) now share **one row metric** —
`editor_scrollbar_row_height()`, factored out of `editor_scrollbar_units` — and **one block height**. For
`target_units = block_start + fraction * span` the inverse returns `-stable_block_height * fraction`, and the
forward direction divides that by `stable_block_height` and gets `fraction` back, clamp included. **The round
trip is the identity**, and that is what makes the mapping continuous: crossing a block boundary moves the
rendered position by `real_h(k) − est_h(k)` instead of by the whole block `real_h(k)`.

The residual, stated rather than hidden: a block whose real height differs from `estimated_row × span` lands
slightly off *inside* that block, bounded by that block's own estimate error and varying smoothly with the
pointer. Using the **measured** height when the block happens to be laid out was considered and rejected —
the forward direction must keep the stable estimate, because measured row bounds in the thumb's geometry
caused flicker and resize during selection drags (ADR-0039 / ADR-0065), and a round trip needs both
directions in one space.

The three **list** scrollbars (tree, outline, git history) are unaffected: their rows are one fixed height,
so the same source-unit path is already exact to the row.

The minimap's band drag and the editor's thumb drag are one gesture on one surface (ADR-0072), so both name
the position the same way.

**A click still travels; only a click.** `animate_editor_scroll_to_progress` is untouched: it keeps
`EDITOR_SCROLL_TWEEN_FRAMES`, `EDITOR_SCROLL_TWEEN_FRAME`, `editor_scroll_eased` and its
`editor_scroll_tween_generation` key, and it does not use any drag setter. A click names a position and is
arrived at through the shared ease; a drag names a position too, and is followed directly (ADR-0067).

### 2. Read Aloud resolves and focuses the note before it moves inside it (report 2)

`WorkspaceWindow::reveal_spoken_document() -> bool` is the one route, and it returns **whether the spoken
note is on screen once it returns**:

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

Three doors read that answer:

* **the status speaker** — `follow_read_aloud_position` binds `let on_screen = self.reveal_spoken_document();`
  **before** `ensure_current_read_aloud_visible()`, and writes the caret only `if on_screen`;
* **the player's "To file"** — `jump_to_current_read_aloud_chunk` reveals, then scrolls;
* **turning follow on** — the reported door. `set_read_aloud_follow`'s reveal branch previously called only
  `ensure_current_read_aloud_visible()`, which scrolled **whichever note happened to be open** to a line
  belonging to a different document: the visible effect was nothing at all. It now takes the same route.

The short-circuit is the point of the `bool`: "go to the file being read" must never replace the tab the
reader is in when that tab is **already** showing the file. The caret is gated on the answer because the
reveal can legitimately end with a *different* note on screen — `file_id_for_document` can fail, and a
pinned tab sends the file to a new tab.

**The route is synchronous, and that is now true rather than hopeful.** `tick` ends a session whose
document the vault has pruned:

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
references it, so closing the tab of a clean note being read used to leave a plan naming a document that no
longer exists — a session unreachable in every direction at once. This is the same rule the edit-continuity
path already applies, applied where the session's document is first asked for, and it runs **before**
`let read_aloud_change = …` so the same frame cannot act on a plan it has just declared dead.
`ensure_current_read_aloud_visible` therefore keeps its early return on a missing document, and there is
deliberately **no** queued reveal left behind.

### 3. A rendered table row draws the row's highlights, sliced per cell (report 3)

Measured first: the table arm of `render_editor_block` never set `text_layout` at all, so the row
registered no pointer geometry and no highlights could be mapped against it; and each cell was built as
`StyledText::new(cell.text.clone())`, which carries **no highlights** — not the writer's selection, not the
search matches, not the spoken chunk. A selection over a table therefore had nothing to paint.

**The projection is what makes the fix possible.** `project_table_row` now hides the pipe chrome between
cells and records each cell's range of the row's visible text (`MarkdownTableCell::visible`), so the row's
visible text is exactly the cells concatenated:

```
&block.visible_text()[cell.visible.clone()] == cell.text     // for every cell of every rendered row
```

That is a property of the projection, and it is a **test** rather than an assumption:
`a_rendered_table_row_visible_text_is_exactly_its_cells`, over a bold cell, escaped `\|` pipes, CJK and an
empty cell. A cell holding `**bold**` draws four bytes fewer than it holds, which is why the range cannot
be recomputed from the cell's own text length. The `\|` case is why the projection hides a **two-byte**
escape behind a one-byte pipe: a rendered table draws the pipe and not the backslash, so keeping both bytes
would make the drawn cell one byte wider than the cell's own text and would let a selection cover a
backslash nobody can see.

**The renderer draws the row's prepared text, sliced:**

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

The header's weight is written **onto** the highlights the row already carries rather than added as a range
of its own: those highlights partition the cell's bytes, and a second entry over the same byte would be a
competing answer for it.

**The pointer is answered by the cell it is over.** `EditorPointerRowLayout` gained
`cells: Rc<RefCell<Vec<EditorPointerCellLayout>>>`; each cell pushes its painted bounds, its own text
layout and its visible offset during prepaint (the cell canvas is added after the text child, so the text
has been laid out by then), and the row's capture reads the list in the same prepaint.
`source_offset_for_pointer_row` resolves a cell first and still falls back to the row's own layout.

`pointer_cell_for_point` is the pure choice, split out so it can be tested without a text system: the cell
whose box **contains** the point wins, and failing that the **nearest** cell does. The second rule is
load-bearing — a point in the row's own chrome (the 1px column divider, the padding around the table) is
not inside any cell, and without it a drag crossing a column boundary would name no byte and stop
extending.

## The drag regression and its correction

Item 1 was shipped twice. The first version (ADR-0073 §1) moved the drag into GPUI's **pixel domain** —
`max_offset_for_scrollbar` / `scroll_px_offset_for_scrollbar` / `set_offset_from_scrollbar` — on the argument
that the source-line round trip floors the target to a line and loses the sub-row part. The reader caught it
on the build:

> "в итерации 63 поломал движение минимапы, а точнее drag скролл бара и указателя минимапы, стало хуже чем
> в 61-62 итерациях было. мы двигаем скролл бар и на самый верх страницы передвигаем, а редактор сдвигается
> всего на несколько пикселей. а также не можем до самого низа по минимапе пролистать"

Dragging the thumb across its **entire** travel moved the note a few pixels, and the **end of the note could
not be reached at all** by dragging.

### The measurement

`ListState::max_offset_for_scrollbar()` reduces to `max(scrollbar_drag_start_height − viewport_height, 0)`,
and `scrollbar_drag_started()` freezes `state.items.summary().height`. So the whole rule is a question about
what `items.summary().height` is. From `impl sum_tree::Item for ListItem`:

```rust
ListItem::Unmeasured { focus_handle } => ListItemSummary {
    count: 1, rendered_count: 0, unrendered_count: 1,
    height: px(0.),          // <-- an unmeasured row contributes NOTHING
    has_focus_handles: focus_handle.is_some(),
},
ListItem::Measured { size, .. } => ListItemSummary { height: size.height, .. },
```

`splice` inserts every row as `ListItem::Unmeasured`, and GPUI measures a row only when it lays it out — the
viewport plus `overdraw` either side. Therefore:

```
summary().height          ≈ viewport_height + 2 * EDITOR_LIST_OVERDRAW_PX
max_offset_for_scrollbar  ≈ 2 * EDITOR_LIST_OVERDRAW_PX = 2 * 96.0 = 192 px
```

`set_offset_from_scrollbar`'s own `scroll_max` uses the same `summary().height`, so it clamps to the same
192 px. **That is both symptoms exactly**: the drag's whole travel was 192 px, and 192 px was the deepest
scroll any drag could reach.

**Why ADR-0073 §1's own proof did not catch it.** The record argued that `drag_offset` cancels and that
`progress → point.y → progress` is exact, and that argument is *correct*. It was measuring the round trip
against a range that is wrong in absolute terms. A self-consistent proof about a quantity whose *definition*
was misread proves only the self-consistency — the algebra was never asked what `summary().height` is.

**`measure_all()` is not the repair.** It exists for exactly this and would lay out every row of the document
on every `splice`, and the editor re-splices as the reader types.
`docs/architecture/inkvault-minimap-research-v1.md` already records that the minimap cannot be built through
it, and the guard `editor scrollbar avoids measure_all and uses the stable source-unit path …` forbids it.

### What changed

| Site | ADR-0073 (broken) | ADR-0074 (shipped) |
|---|---|---|
| `update_scrollbar_drag` | Editor arm → `set_editor_scroll_from_drag_progress` | `apply_scrollbar_progress(drag.kind, target_progress, viewport_height, cx)` for every kind |
| `update_minimap_drag` | `set_editor_scroll_from_drag_progress(target, cx)` | `apply_scrollbar_progress(ScrollbarKind::Editor, target, viewport_height, cx)` |
| `scrollbar_metrics` (Editor) | preferred `editor_drag_pixel_progress()` | `if frame.at_real_bottom { 1.0 } else { scrollbar_progress_from_units(..) }` |
| deleted | `editor_drag_owns_scroll`, `editor_drag_pixel_progress`, `set_editor_scroll_from_drag_progress` | — |
| `editor_scrollbar_target_offset` | `offset_in_item` from `bounds_for_item(..).unwrap_or(px(0.0))` | `stable_offset_within_block(.., self.editor_scrollbar_row_height(), span)` |
| `editor_scrollbar_units` | inline `span` / `stable_item_height` / `within_item` | `stable_block_span`, `stable_fraction_within_block`, `self.editor_scrollbar_row_height()` |
| new | — | `editor_scrollbar_row_height`, `stable_block_span`, `stable_block_height`, `stable_fraction_within_block`, `stable_offset_within_block` |

The net effect is that **the pixel domain is gone again and the jerk is fixed by a different change**: the
in-block offset is now the stable estimate the forward direction already divides by, instead of a measured
row that usually does not exist.

### Acceptance against the reader's original specification

| Criterion | How it is met |
|---|---|
| 1. `scrollTop = 0` → map top and highlight flush to the panel top | `progress = 0` → `target_units = 0` → `item_ix = 0, offset_in_item = 0` |
| 2. max `scrollTop` → map bottom and highlight flush, last line highlighted | `progress ≥ 0.999` → `ListOffset { item_ix: item_count, .. }`, the documented past-the-end request |
| 3. `H_map = 1.5 × H_view`, 10 % scroll → 5 % offset | `minimap_map_offset` unchanged (ADR-0072); still a unit test |
| 4. offset monotone and smooth, no jumps or sticking | the round trip is now the identity, so the mapping is continuous |
| 5. highlight height constant during scroll | unchanged (`H_slider = H_view × s`, from `minimap_band_scale`) |
| 6. highlight never leaves the panel | unchanged (`minimap_scroll_geometry` clamps `top` into `travel`) |

## The sign error and its correction

The ADR-0074 build fixed the reach — the whole note was draggable again — and the reader found the next
defect in the same breath:

> "работает, неплохо. но при drag минимапы и скролла — легкие подергивания и минимапы-битмапы и редактора — а
> точнее например тянем скроллбар вниз, страница должна вверх идти — а мы видим что и скроллбар идет вниз
> (верно) и текст редактора идет вниз (не верно) а затем рывком перескакивает вверх (направление вверх верно,
> рывок не верно). найди в чем дело"

Dragging the thumb **down** must scroll the note **down** — the content moves **up**. What the reader saw was
the thumb move down (correct), the text also move **down** (wrong), and then **snap upward** in a jerk (right
direction, wrong delivery). One of those per block, all the way down the note.

### The measurement

`ListOffset::offset_in_item` is **a non-negative distance *into* the item** — the gap between the block's own
top and the viewport's top. GPUI 0.2.2 assumes exactly that, in five places at once, and reading them is what
settles the sign:

| `gpui-0.2.2/src/elements/list.rs` | reads it as |
|---|---|
| `:333` `cursor.start().height + current_offset.offset_in_item` | the content position of the scroll top |
| `:467` `summary.height + logical_scroll_top.offset_in_item - drag_offset` | the pixel offset for the scrollbar |
| `:482` `let start_y = cursor.start().height + scroll_top.offset_in_item;` | where the block starts |
| `:707` `scroll_top.offset_in_item = scroll_top.offset_in_item.max(px(0.));` | a quantity the list clamps **up to zero** |
| `:813` `item_origin.y -= layout_response.scroll_top.offset_in_item;` | subtracted from the item's own origin |

The canonical relation is written out twice in the crate — `:343` `offset_in_item: new_pixel_offset -
cursor.start().height` and `:516` `let offset_in_item = new_scroll_top - start.height;` — and both are
`pixel_offset − item_start`, which is `≥ 0` whenever the viewport is at or past the block's top.

ADR-0074 returned `px(-stable_block_height(estimated_row, span) * fraction)`. A **negative** `offset_in_item`
does not scroll backwards: `:813` subtracts it, so the block is drawn **down** by its own magnitude, and the
`.max(px(0.))` at `:707` then clamps it away, which is the snap. **Text drifts the wrong way, then jumps the
right way** — the reader's sentence, from the source.

`scroll_editor_to_top` carried the same flip: it animated `offset_in_item: px(-start_offset_px *
remaining_factor)`, so a scroll-to-top approached its target from the wrong side too.

### Why the round trip could not catch it

ADR-0074's headline property was `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset`, and that
test passed **with either sign**, because `stable_fraction_within_block` takes `.abs()`. The magnitude is taken
deliberately — GPUI's own autoscroll path stores a negative offset (`list.rs:825`, `:851`), so the *forward*
direction must read both conventions as the same distance. The consequence is that **the identity is
sign-blind by construction**: `+h·f` and `−h·f` both divide back to `f`. A test that proves the round trip is
the identity therefore proves nothing about which way the block moves, and no amount of arithmetic over the
mapping could have found this. It took a hand on the scrollbar.

### What changed

| Site | ADR-0074 (broken) | ADR-0075 (shipped) |
|---|---|---|
| `stable_offset_within_block` | `px(-stable_block_height(estimated_row, span) * fraction)` | `px(stable_block_height(estimated_row, span) * fraction)` |
| `scroll_editor_to_top` | `offset_in_item: px(-start_offset_px * remaining_factor)` | `offset_in_item: px(start_offset_px * remaining_factor)` |
| `stable_fraction_within_block` | `.abs()` (unchanged) | `.abs()` — still, and now documented as to **why** |
| `stable_offset_within_block` doc | — | the five GPUI citations above, and the sign stated as part of the contract |
| `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | asserted the round trip only | additionally asserts `offset >= px(0.0)` for a target inside a block |

The sign is now **pinned twice**: the test asserts the returned offset is non-negative, and guard `PY63A`
asserts the source of `stable_offset_within_block` does not negate the block height, and that
`scroll_editor_to_top` animates the positive form. The identity stays sign-blind, and is *documented* as
sign-blind rather than left to look like coverage.

### The lesson, stated plainly

The three failures of item 1 were one failure in three costumes: **each fix was reasoned from the code's own
algebra, and each algebra was self-consistent.** ADR-0073 proved a round trip about a misread
`summary().height`; ADR-0074 proved a round trip that was sign-blind. Neither proof was wrong; both were
about the wrong question. What broke the loop was a *reader-visible direction*, not another derivation — which
is why the acceptance for this item is the hand, and why the guard now pins the sign of a quantity no test
can see.

## The fourth field report

The reader, on the ADR-0075 build — the direction is now right and the reach is now right:

> "1 при драг пролистывании по склолл-бару — кажется получше, в нужную сторону листается — но пролистав
> немного оно (и редактор и минимапа) делает рывок-коррекцию — и так через определенное расстояние — такое
> ощущение что или с округлением что-то не так, или менее точный процес идет, или плавный сдвиг без учета
> переносов и слишком медленно двигает попиксельно. и иной системе приходится корректировать-нагонять
>
> 2 двойной клик на папку для включения/выключения read-only режима не работает"

Two defects. The reader's own three hypotheses about the first — rounding, a less precise process, and a slow
move *that ignores wrapping* — turn out to name **two real causes and one that is not**: the two real ones are
below, and there is no rounding error anywhere in this path.

### Defect 1a — the indicators are painted from a frame the list has already left

`editor_scrollbar_observed_units` measures the rows captured by the **previous completed prepaint**. ADR-0039
made that capture the unconditional authority for the position, and gave a good reason: a one-frame-old
measurement is one frame of lag, whereas two alternating formulas are a visible flicker.

For a wheel tick the lag is a few pixels, and the rule is right. A drag is not a wheel tick. A drag maps the
pointer's **absolute** position, mouse moves arrive in bursts and GPUI coalesces them, so one frame can move
the list a whole screenful. The capture then names where the viewport *was*, and the thumb and the minimap
band are painted a screenful behind the pointer until the next capture updates and they snap forward. That is
the "рывок-коррекцию … и так через определенное расстояние", and it is the "иной системе приходится
корректировать-нагонять" exactly: the indicators **are** the other system, and they are the ones catching up.

The fix narrows ADR-0039 rather than reverting it. `EditorPositionAuthority` names which source owns the
position this frame:

* `Measured` — the capture. Still the answer for a wheel, a trackpad, a key: nothing else knows the real row
  heights.
* `Stable` — the position the app itself last named. The answer while a **hand** owns the scroll
  (`editor_scroll_owned_by_hand`: the editor thumb drag or the minimap band drag), because a drag already
  knows what it wrote and the round trip reproduces it exactly.

The authority is a pure function of whether a hand is on the surface, so it cannot alternate inside a gesture
— which is the property ADR-0039's rule was written to protect. `at_real_bottom` deliberately stays on the
capture under **both** authorities: only a measurement knows the tail is on screen, and dropping it while a
hand drags would put the bottom of the track out of reach (the regression ADR-0074 §1 fixed).

### Defect 1b — a source line is not a painted line

`stable_block_height(estimated_row, span)` sized a block as `span` **source lines** of the settings row
height. The editor wraps: `EDITOR_READABLE_COLUMNS = 83.0` and `limit_editor_width` defaults to **true**, so
a block of `span` source lines is `span` **wrapped** rows tall. Every wrapped block was therefore sized short
by its wrap factor, which makes the forward direction report too large a fraction and the inverse write too
small an offset: inside a block whose real height is `k` times the estimate a drag moved the note at `1/k` of
the pointer's rate — the "слишком медленно двигает" — and then jumped by the shortfall at the block's end.

That is the reader's third hypothesis verbatim: *без учета переносов*.

The measurement was already available and was being ignored. The pointer-row capture stores one entry per
**line** of a block, and a line's painted height already contains every wrapped row it occupies — so the mean
of a block's captured lines *is* that block's per-line height with the wrap factor in it, needing no wrap
model and no column arithmetic. `measured_block_line_height` computes it; `editor_block_line_metric` prefers
it and falls back to the settings estimate for a block no frame has painted. Both directions call the same
function for the same block in the same frame, so the round trip is still the identity.

The **mean** and not the sum, because a block taller than the painted band would otherwise be sized by
whatever part of it happened to be on screen and would grow as the reader scrolled through it.

ADR-0074 §3 explicitly rejected letting a measured height into this geometry, and the rejection was about the
**extent** — the quantity that resized and flickered (ADR-0039 / ADR-0065). The value admitted here is a
per-line height, and the extent line is asserted **unchanged** in the guard:

```rust
let visible_units = (viewport_height / estimated_row).max(1.0).min(total_units);
```

A per-line height cannot resize anything, because a line's height does not depend on how many lines are
materialized.

### Defect 2 — the gesture was bound on the smallest part of the row

Feature (a) never worked. The double click was bound on **one small child**: the last breadcrumb segment,
the file name — clipped to `max_w(rems(18.0))`, `overflow_hidden()`, and ellipsised by `breadcrumb_parts`
whenever the path is long. Everything else in that row carried nothing: the folder segments, the `/`
separators, the modified label, and the empty space the `flex_1()` row fills around them. The reader's own
words are a double click **on a folder** ("на папку"), and the row answered no differently there.

The binding moves to the `trail` row itself — `.id("breadcrumb-trail")` plus the listener — the same shape
the tab strip's empty area uses for its own double click (a `flex_1`, `h_full` row with an id), which does
answer. The file title keeps the tooltip that names the gesture.

**A wrong first diagnosis, recorded because the correction is the useful part.** The first attempt removed
`.window_control_area(WindowControlArea::Drag)` from `trail` on the theory that AppKit claims a double click
on a drag region as a window zoom before the app is asked. Tested against the vendored crate, that theory
**fails**: `window_control_hitboxes` are read in exactly one place (`window.rs:1138`), inside
`platform_window.on_hit_test_window_control`, and the macOS implementation of that callback is an **empty
body** (`mac/window.rs:1409`) that drops it. Only Windows consumes the area (`windows/events.rs:874`,
`HTCAPTION`). On macOS a drag region cannot eat a double click, so that removal cannot have been the fix.

The removal is kept anyway — iteration 22's rule stands on its own: native window movement belongs on
explicit *blank* regions, never on a parent that owns a gesture (the two empty-breadcrumb placeholders and
the traffic-light pad keep theirs). What is withdrawn is the explanation. The tab strip carries a comment
making the same claim about the same inert path, and it is wrong in the same way.

### The fourth lesson

Three of the four failures of item 1 were found by the reader and **none** of them were arithmetic errors —
they were a misread quantity, a sign, a stale authority and an ignored measurement. Each fix was proved by its
own algebra and each algebra held. What makes the difference is not a better derivation: it is asking, of
every quantity in the chain, **what is it actually measured in** — pixels or source lines, painted rows or
logical ones, this frame or the last.

## The fifth field report

> "у табов сейчас фон-редим цветной ставится фиолетовый лишь когда стоит режим read only — не верно, должны
> быть независимы эти стейты — заморозка таба и заморозка рид онли это разное"
>
> "уберем управление цветм фона у табов, вместо этого делаем такой пурпурным именно замочек иконку в табе,
> какой появляется когда таб заблокирован"

This one is not a bug in the arithmetic sense — nothing was broken, nothing jerked — it is a **modelling
error**, and it is worth naming as such because it is the kind that passes every gate. Feature (c) had given
a locked tab the header's read-only wash, gated on `read_only && locked`. The reader's objection is one
sentence: *freezing a tab and switching the vault to read-only are different facts about different things.*

They are. A tab can be frozen while the vault is writable; the vault can be read-only with nothing locked.
Compositing them produced the worst of both worlds:

* the purple meant **two** things at once, so it could not be read reliably as either;
* and because the gate required *both*, a locked tab looked completely ordinary whenever read-only was off —
  which is most of the time, so the signal was invisible exactly when it mattered.

The fix is two moves, and the second is the one the reader specified: the tab's ground goes back to the
theme's own `BG_TAB_ACTIVE` / `BG_TAB_INACTIVE`, and the lock is carried by the padlock a locked tab already
shows, drawn in the shell violet at **full strength** (`crate::ui::shell::locked_icon_color()`) instead of
`ICON_MUTED`. A wash works on a surface because there is a ground underneath it to leave visible; a 12 px
glyph has nothing underneath, so 16 % of a violet over a tab is a muddy grey. The hue is still one literal —
`LOCKED_VIOLET`, which `READ_ONLY_TOPBAR_TINT` is now derived from — so the two carriers cannot drift into
two purples, which was the whole point of the original shared helper.

`render_tabbar` no longer mentions `read_only` at all, and the guard asserts that: the independence the
reader asked for has to hold in the code, not only in the comment. Recorded as **ADR-0077**.

### The fifth lesson

A signal that means two things means neither, and gating one state's signal on another state's flag hides it
whenever the other state is off. **Ask what a colour is claiming before reusing it.** Reuse the *hue*, which
is cheap and keeps the palette coherent; do not reuse the *statement*.

## The three iteration-63 features

Three small features were requested alongside the fix. All three are **paint and gesture only** — no new
state, no new control, no layout change.

### (a) A double click on the breadcrumb toggles reading mode

`render_document_breadcrumbs` builds the trail, and **the trail row** carries the gesture:

```rust
let mut trail = div()
    …
    .justify_center()
    .gap_1()
    .id("breadcrumb-trail")
    .on_mouse_down(
        MouseButton::Left,
        cx.listener(|this, event: &MouseDownEvent, _, cx| {
            if event.click_count >= 2 {
                this.toggle_read_only_mode(cx);
            }
        }),
    )
    .text_size(ui_text_px(&self.app.settings, 11.5));
```

Bound on the **row** (ADR-0076). The first delivery bound it on the file-name segment alone — the smallest
part of the row, clipped to `max_w(rems(18.0))`, `overflow_hidden()` and ellipsised by `breadcrumb_parts` —
and the reader reported it dead; see *The fourth field report* above. The row is the same shape the tab
strip's empty area uses for its own double click: a `flex_1`, `h_full` box with an id of its own. The
function therefore returns `gpui::Stateful<gpui::Div>`, because `.id()` is what promotes a `Div`
(`div.rs:607`); `on_mouse_down` alone returns `Self`.

It routes to the **existing** `toggle_read_only_mode`, so there is one toggle and the context menu and the
gesture cannot disagree. The **file title keeps the tooltip** that names it —
`SharedString::from("Double-click: read-only mode")` — because a gesture with no affordance is invisible
until it is already known, and the title is the part a reader reads as the document.

The gesture is reachable at all because `window_control_area(WindowControlArea::Drag)` is **inert on macOS**:
`window_control_hitboxes` are read in exactly one place (`window.rs:1138`), and `on_hit_test_window_control` is
an empty body in `mac/window.rs:1409`; only the Windows backend maps the area to `HTCAPTION`. So the header is
an ordinary hit target and a double click reaches the app rather than the window server. **This is also why the
first attempt at the ADR-0076 fix was wrong** — see the note above.

### (b) A double click on a tab locks or unlocks it

`render_tabbar` gives each tab the same gesture:

```rust
.on_mouse_down(
    MouseButton::Left,
    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
        if event.click_count >= 2 {
            this.toggle_tab_lock(tab_id, cx);
        }
    }),
)
```

It is the gesture the tab strip's **empty area** already answers, so the strip has one double-click idiom
rather than two. `toggle_tab_lock` is the one toggle, shared by the gesture and the tab's context menu. It is
bound on the **whole tab** — label, padlock and padding — so the target is as large as the thing the lock is
about; the label's own single click still activates the tab, and activation is idempotent, so the two do not
fight.

### (c) A locked tab wears the violet padlock, and nothing else changes

The first delivery gave a locked tab the **header's read-only wash**, gated on `read_only && locked`. The
reader rejected it, and the objection is a modelling one: **freezing a tab and switching the vault to
read-only are different facts about different things.** A tab can be frozen while the vault is writable and
the vault can be read-only with nothing locked. Compositing the two made the purple mean two things at once
and — worse — made a locked tab look completely ordinary whenever read-only was off, which is most of the
time.

So the tab's ground is now just the theme's own surface:

```rust
.bg(if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE })
```

and the lock is carried by the padlock that already appears on a locked tab, drawn in the violet at **full
strength** rather than as a 16 % wash:

```rust
.child(icons::icon(
    icons::LOCK,
    12.0,
    crate::ui::shell::locked_icon_color(),
))
```

A wash works on a *surface* because there is something underneath it to leave visible; a 12 px glyph has
nothing underneath, so 16 % of a violet over the tab's own background is a muddy grey with a hint of purple.
The padlock therefore takes the hue alone — `locked_icon_color()` is `Hsla::from(LOCKED_VIOLET)` — while the
wash stays `Rgba { a: 0.16, ..LOCKED_VIOLET }`. **One hue literal, two carriers**, and neither state is
gated on the other: `render_tabbar` no longer mentions `read_only` at all, and the header still tints itself
on its own surface, which is reading mode's own statement to make.

## Changed / new files

| File | Item | What and why |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1, 2, 3, a–c | Item 1: new `editor_scrollbar_row_height` plus the free `stable_block_span` / `stable_block_height` / `stable_fraction_within_block` / `stable_offset_within_block`, used by **both** `editor_scrollbar_units` and `editor_scrollbar_target_offset`; the pixel-domain drag (`editor_drag_owns_scroll`, `editor_drag_pixel_progress`, `set_editor_scroll_from_drag_progress`) was added and then deleted, and `scrollbar_metrics` is back on the source-unit progress; the in-block offset and `scroll_editor_to_top` are **positive** (ADR-0075). **ADR-0076:** new `measured_block_line_height` (free) plus `editor_block_line_height` / `editor_block_line_metric` / `editor_scroll_owned_by_hand` / `editor_position_authority` and the `EditorPositionAuthority` enum; `stable_block_height` and the two direction helpers take a `line_height` that is the block's **own painted** height; `editor_scrollbar_frame_units` takes the authority and both call sites pass `self.editor_position_authority()`; the `trail` div in `render_document_breadcrumbs` loses `WindowControlArea::Drag`. Item 2: new `reveal_spoken_document`; `follow_read_aloud_position`, `jump_to_current_read_aloud_chunk` and `set_read_aloud_follow` route through it; `tick` ends a session whose document the vault pruned. Item 3: the table arm builds per-cell pointer geometry and draws the row's sliced highlights; new `source_offset_for_pointer_row`, `pointer_cell_for_point`, `pointer_cell_horizontal_distance`; `EditorPointerRowLayout::cells`, `EditorPointerCellLayout`, `PendingEditorBlockLayout::{layout: Option<…>, cells, text}`; four call sites updated. (a) the file-title item in `render_document_breadcrumbs` toggles reading mode on a double click and names the gesture in its tooltip. (b) each tab in `render_tabbar` toggles its lock on a double click. (c) **ADR-0077:** the tab background is the plain `if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE }` and the padlock is `icons::icon(icons::LOCK, 12.0, crate::ui::shell::locked_icon_color())` — the wash and the `read_only` gate are gone from the tab strip entirely. New tests: `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` (now also asserting a non-negative offset), `a_stable_block_height_is_at_least_one_row`, `a_table_row_answers_with_the_cell_under_the_pointer`. |
| `crates/core/src/display_map/model.rs` | 3 | `MarkdownTableCell::visible: Range<usize>`, documented as the range of the row's visible text the cell owns. |
| `crates/core/src/display_map/builder.rs` | 3 | New `TableRowProjection`; `build_visual_block` resolves `(table_row, runs)` together; `project_table_row` hides the chrome and records each cell's range; new `project_table_cell` hides `\|` behind the pipe it stands for. |
| `crates/core/tests/display_map_golden.rs` | 3 | New `a_rendered_table_row_visible_text_is_exactly_its_cells` over four sources. |
| `crates/app/src/ui/shell.rs` | c | **ADR-0077:** one hue literal — `LOCKED_VIOLET` (`#8250DF`), from which `READ_ONLY_TOPBAR_TINT` is now derived as `Rgba { a: 0.16, ..LOCKED_VIOLET }` — and a new `locked_icon_color()` returning the hue at full strength for the padlock. |
| `scripts/source-audit.sh` | — | Five new `Iteration 63` guards (`PY63A`–`PY63E`) plus the bundling guard; `PY63A` **rewritten** for the ADR-0074 correction, re-pinned for the ADR-0075 sign and re-pinned again for the ADR-0076 block height; `PY63D` extended for the breadcrumb row, then **re-pinned and renamed** for ADR-0077 (its old name asserted the coupling that ADR removes); two guards re-pinned for ADR-0073 and then **restored** by ADR-0074. |
| `docs/adr/0073-…md`, `docs/adr/0074-…md`, `docs/adr/0075-…md`, `docs/adr/0076-…md`, `docs/adr/0077-…md`, `docs/adr/README.md` | — | The decision record and its four corrections. |
| `docs/working/inkvault-iteration-63-worklog.md` | — | The working map, plus §8, §9, §10 and §11 for the four corrections. |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-63.json` | — | One probe case per new/re-pinned assertion: 33 → **66**. |

## Checks

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=825 FAIL=0`, exit 0 (baseline 819, +6: the five new guards and the bundling guard) |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (the only `warning` line is the pre-existing third-party future-incompat note) |
| Tests | `cargo test --workspace --locked` | 21 suites, **634 tests, 0 failed** (baseline 628, +6: the golden property, the cell-choice test, the round trip, the block height, the hand-drag authority and the block-as-painted height) |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py scripts/source-audit.sh ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-63.json --root .` | `non-vacuous 66/66` — 66 cases over the six guards this iteration added or rewrote, no `BROKEN`, no `VACUOUS`, no `UNSTABLE`, no `PROBE BUG`, and the tree byte-identical afterwards (no stray `*.probebak`) |

Three rounds of the audit were needed across the first two deliveries, and every failure was a **guard**
failure rather than a code failure — recorded here because they are the reusable part. The sign fix and the
three features cost **no** round: the audit was green on the first run after them (`PASS=824 FAIL=0`), which
is the point of having re-pinned the sign in the guard rather than only in the test.

1. **`Iteration 63 an editor drag …`** failed on the clean tree at
   `"self.minimap_pointer_gesture" in owns`. The extractor was fine; the assertion was not. rustfmt breaks
   the chain as `|| self\n                .minimap_pointer_gesture`, so the contiguous string
   `self.minimap_pointer_gesture` **does not exist** in the source. Fixed by asserting the
   whitespace-collapsed whole chain (`|| self .minimap_pointer_gesture .is_some_and(|gesture|
   gesture.dragging)`) — the form that survives a reflow without pinning the wrapping.
2. **`Iteration 62 a click travels …`** failed on `self.apply_scrollbar_progress(drag.kind,
   target_progress, viewport_height, cx,);` — I had transcribed a **trailing comma** that a single-line
   call does not have (the multi-line call in the same guard does, which is where the habit came from). The
   assertion was corrected to `…cx);`.
3. **The rewritten guard's `"bounds_for_item" not in target`** failed on the clean tree — because the **doc
   comment** explaining why `bounds_for_item` is gone *names it*. The guard now strips `//`-comment lines
   before asserting (`code(chunk)`), because the rule is about the code, not about the prose that records
   the reason. A guard that a comment can defeat is a guard that punishes documenting the decision.

And one probe hole, which was the **case**, not the guard: the `editor_scroll_eased` case mutated
`editor_scroll_eased(step, frames)` to `editor_scroll_eased(step, 0)` — it changed an **argument**, so the
guard's `"editor_scroll_eased" in tween` still matched and the case reported `VACUOUS`. The mutation must
*remove* the asserted text; it now renames the call to `editor_scroll_curve`, which the assertion cannot
survive.

`PY63D`'s seven cases needed the same care for a different reason: **every token the guard asserts on occurs
twice in the file.** `this.toggle_read_only_mode(cx);` is the file-title gesture *and* a context-menu entry;
`let read_only = self.app.settings.read_only_mode;` is `render_topbar` *and* `render_tabbar`; `toggle_tab_lock`
is the toggle, the gesture and the menu. A case anchored on any of those tokens would have mutated the wrong
site and the probe would have reported `PROBE BUG: mutation anchor is not unique` — or, worse, silently
measured nothing. Each case therefore pins the **whole multi-line listener** (`cx.listener(move |this, event:
&MouseDownEvent, _, cx| { if event.click_count >= 2 { this.toggle_tab_lock(tab_id, cx); } }),`), or the
declaration **with its own preceding comment line**. The lesson is the guard's, not the harness's: an
assertion that reads only `tabs` must be *mutated* only inside `render_tabbar`, and a token shared with
`render_topbar` is not an anchor.

Guards added (`scripts/source-audit.sh`):

* **`Iteration 63 an editor drag names a source-line position and its round trip is the identity`**
  (`PY63A`) — the guard that stands, after both corrections. Both drags route to `apply_scrollbar_progress`
  and neither mentions the pixel pair; `editor_scrollbar_target_offset` is checked for the **absence of
  `bounds_for_item` in its code** (comments stripped first) and for `stable_offset_within_block` with the
  shared row metric; the forward direction uses `stable_fraction_within_block`; the helpers carry their exact
  formulas; **`stable_offset_within_block` must not negate the block height and `scroll_editor_to_top` must
  animate the positive form** (the ADR-0075 sign); the past-the-end request is present; the two tests exist;
  and the click still travels through the tween. The ADR-0073 version of this guard — `… moves the position
  pixel for pixel and only a click travels`, which asserted `set_offset_from_scrollbar` and
  `editor_drag_pixel_progress` — **never shipped** and is gone.
* **`Iteration 63 follow resolves and focuses the spoken note before it moves the reader`** (`PY63B`) —
  `reveal_spoken_document` returns `bool`, short-circuits on an already-active note, resolves the file and
  calls `reveal_read_aloud_file`, and answers from the vault; in `follow_read_aloud_position` the reveal
  call is pinned to come **before** `ensure_current_read_aloud_visible` (by index) and the caret is gated on
  `on_screen`; all three doors call it; and `tick` ends a session whose document is gone **before** it asks
  for the plan (by index).
* **`Iteration 63 a table row draws its own highlights and answers the pointer per cell`** (`PY63C`) —
  `MarkdownTableCell::visible` exists; the projection records it and hides the chrome;
  `StyledText::new(cell.text.clone())` is **absent** from `render_editor_block`; the cell slices
  `prepared.text` by `cell.visible` and rebases the row's highlights onto it; each cell pushes an
  `EditorPointerCellLayout`; `source_offset_for_pointer_row` prefers a cell and still falls back;
  `pointer_cell_for_point` is contains-then-nearest; and the two tests (the golden property and the unit
  choice) exist.
* **`Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the violet padlock`**
  (`PY63D`) — the double click toggles read-only mode **and** the gesture is named in the file title's
  tooltip; the binding is pinned to the **`trail` chain** (sliced `let mut trail = div()` → `.text_size(`),
  which must also carry its own `.id("breadcrumb-trail")`, and the `let item = if is_file {` branch must
  contain **no** `on_mouse_down` — so the binding cannot creep back onto the one segment that did not
  answer; the trail must not be a native drag region; a tab's double click toggles its lock;
  `toggle_tab_lock` is one shared toggle; the tab's ground is the theme's own `BG_TAB_ACTIVE` /
  `BG_TAB_INACTIVE` with **no** `topbar_surface` and **no** `read_only` anywhere in `render_tabbar`, so the
  lock cannot be gated on reading mode again; the padlock is `icons::icon(icons::LOCK, 12.0,
  crate::ui::shell::locked_icon_color())` and not `ICON_MUTED`; the wash is `Rgba { a: 0.16,
  ..LOCKED_VIOLET }` and the padlock `Hsla::from(LOCKED_VIOLET)` — one hue literal, two carriers — and the
  header still tints itself on its own.
* **`Iteration 63 a hand drag is painted where it wrote and a block is as tall as it paints`** (`PY63E`) —
  `editor_scroll_owned_by_hand` names exactly the two hand gestures (the editor thumb, the minimap band) and
  **no** other `ScrollbarKind`; `editor_position_authority` branches on it; the resolver takes
  `position: EditorPositionAuthority` and maps `Measured → observed_top_units` /
  `Stable → stable_top_units`, with `at_real_bottom` still taken from the capture under both arms and
  `None => (stable_top_units, false)`; **both** call sites pass `self.editor_position_authority()`; and the
  unit test exists.
* **`Iteration 63 decision record and report are bundled`** — **all five** ADRs exist, all five are listed
  in `docs/adr/README.md`, all five carry a `Supersedes:`, and the report exists.

Two guards were **re-pinned** for ADR-0073 and then **restored to their original form** by ADR-0074, and one
more was re-pinned permanently. The temporary ones are worth recording because they are what a wrong decision
costs:

* `editor scrollbar position and drag use whole-document source authority` (the iteration-26-era guard) — it
  asserts `! gq -q "\.max_offset_for_scrollbar()"` and the same for `scroll_px_offset_for_scrollbar`, i.e.
  that the pixel-domain pair is used **nowhere**. ADR-0073 narrowed that negation into a scope; ADR-0074 puts
  the original negation back. The guard was right the first time.
* `Iteration 62 a click travels through the editor tween and a drag stays a direct move` — re-pinned to accept
  either direct setter (with the list half pinned separately so the `or` could not go vacuous); **restored**
  to asserting that both drag bodies call `self.apply_scrollbar_progress(`.
* `Iteration 59 the go-to-file control reuses a tab instead of clobbering one` — **permanent**, and unrelated
  to the correction: the two doors now call `reveal_spoken_document`, so the guard asserts the shared helper
  (including its already-active short-circuit and its `bool` answer) and that all three doors route through
  it. The old assertions on `self.reveal_read_aloud_file(file_id);` inside each door are gone because that
  call is no longer there.
* `Iteration 51 Read Aloud follow owns the caret and any hand-made caret move ends it` — **permanent**, and
  the most instructive of the four: the guard sliced from `ensure_current_read_aloud_visible` to
  `queue_read_aloud_window`, and this iteration inserted `follow_read_aloud_position`,
  `reveal_spoken_document` and `reveal_read_aloud_file` into that span, which also put a **second**
  `set_cursor(placed, false)` inside it. The slice now ends at `read_aloud_targets_active_document`, so it
  pins the one function it names. Without the re-pin the guard would have stayed **green** while that
  assertion became satisfiable by a different function — a vacuous guard is worse than no guard.

## Build / run / manual verification

The acceptance for items 1 and 3 and for features (a)–(c) is the reader's hand: no automated test in this repo
can press a scrollbar and feel the travel, watch a table selection paint, or double-click a tab and see its
padlock turn violet. What is asserted here is the structure the reports named.

1. `cargo run -p inkvault` (or the packaged app) on a note long enough to scroll.
2. **Item 1 (the regression that was reported)** — drag the editor scrollbar thumb from the top of the track
   to the **bottom**: the note must travel its **whole length** and the last line must be reachable. Then do
   the same on the minimap's band. If the note only moves a few hundred pixels, the pixel-domain bug is back
   (ADR-0074).
3. **Item 1 (the original report)** — drag the thumb slowly: the text must move **continuously**, with no
   jump at block boundaries, and the atlas must drift with it rather than snapping.
4. **Item 1 (the sign, reported third)** — drag the thumb **down**: the thumb goes down **and the text goes
   up**, together, for the whole travel. If the text drifts *down* first and then snaps up, the offset is
   negative again (ADR-0075). Repeat upward, and at the very top and the very bottom.
4a. **Item 1 (the correction jerk, reported fourth)** — drag slowly and watch the thumb and the minimap band:
   both must stay **under the pointer** for the whole travel. If either lags and then snaps forward every
   certain distance, the position is being read from the stale capture again (ADR-0076 §1).
4b. **Item 1 (the wrap, reported fourth)** — in a note with **wrapped** prose (editor width limited to 83
   columns), drag across one long wrapped paragraph: the text must move at the pointer's rate, not crawl and
   then jump at the paragraph's end (ADR-0076 §2). A note of unwrapped short lines is not a test of this.
5. **Item 1 (regression)** — press the empty scrollbar track and click the minimap: both must still
   **animate** to the position with the app's shared ease (ADR-0072), not snap.
6. **Item 2** — with note A on screen, start Read Aloud on note B, then press the player's follow control
   (and separately the status speaker, and separately toggle follow off/on): the app must first switch to
   the tab showing note B and then go to the spoken line. With note B already on screen, none of the three
   may replace the tab.
7. **Item 3** — in reading mode, drag-select across a table row: the selection must paint inside the cells,
   including across the column dividers and past the table's edges.
8. **Feature (a)** — turn read-only mode on from the menu, then **double-click anywhere on the breadcrumb**:
   on the file name, on a **folder** segment, on the modified label, and on the empty space beside them. All
   four must toggle the mode, and the header's purple must appear and disappear with it. Hovering the file
   name must show "Double-click: read-only mode". A single click must still do nothing.
9. **Feature (b)** — **double-click a tab**: it must lock, and double-click again to unlock. The same must
   still be reachable from the tab's right-click menu, and a single click on the label must still activate
   the tab.
10. **Feature (c)** — with read-only mode **off**, double-click a tab to lock it: the **padlock must turn
    violet** and the tab's background must not change at all. Now turn read-only mode **on**: the padlock
    stays exactly as it was and the **header** takes the purple cast — a locked tab must never contribute to
    the header's colour and the header must never contribute to a tab's. Then unlock the tab with read-only
    still on: the padlock disappears and the header is still tinted. In a light theme and a dark theme both,
    the padlock must read as violet rather than as the muted grey the close button uses (ADR-0077).
