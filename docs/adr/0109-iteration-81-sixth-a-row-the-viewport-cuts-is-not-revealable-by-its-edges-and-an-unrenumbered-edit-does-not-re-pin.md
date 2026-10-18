# ADR-0109 — Iteration 81 sixth: a row the viewport cuts is not revealable by its edges, and an unrenumbered edit does not re-pin

**Status:** accepted

**Supersedes:** one clause of ADR-0107 **D2**, quoted, and narrows the re-pin rule ADR-0108 left
standing for the edit anchor. Everything else in ADR-0107 and ADR-0108 stands.

1. ADR-0107 **D2**, its refusal list:

   > "**D2 — the coarse reveal refuses two cases instead of guessing.** `coarse_reveal_scroll_delta(
   > row_top, row_bottom, viewport_top, viewport_bottom)` returns `None` when the row is **taller
   > than the viewport** and `None` when it is already fully inside; otherwise it returns the minimal
   > edge-aligned delta."

   The refusal list was one case short. A wrapped row that **fits** the viewport but is only partly
   on screen is not "otherwise": its edges still say nothing about where the caret sits inside it,
   and the minimal edge-aligned delta for such a row — pulling the block's top edge to the viewport's
   top — is exactly the per-keystroke jump the reader kept reporting after both earlier corrections.

2. The edit-anchor skip this iteration introduced mid-course (the `active_caret_row_is_visible`
   gate in `sync_editor_list`): the restore was skipped only when the caret's row was fully inside
   the viewport or taller than it. A row that fits but is cut by the viewport edge counted as "not
   visible", so the `scroll_to` restore ran on every typed character anyway.

---

## Context

The reader, after the third correction round:

> "Проблемы с редактированием (когда первая строка длинной перенесенной строки не в области
> видимости) — пока еще скачет при редактировании при вводе каждого символа. Но! Заметили что при
> удалении символов ничего не скачет, скачет именно при добавлении символов."

The insert/delete asymmetry was the diagnosis delivered on a plate. Printable characters travel the
**platform input path** (`replace_text_in_range` → `platform_edit_applied`), which arms two movers
deletion never arms: `capture_edit_scroll_anchor` (a `scroll_to` restore in `sync_editor_list`) and
`queue_active_caret_reveal_after_layout` (the deferred reveal). Backspace travels the key-handler
path (`handle_editor_key`), which calls neither — so deletion could not jump no matter what the
movers did. Both movers fired in exactly the reported geometry: a long wrapped line whose first row
is above the viewport's top edge.

* The **coarse reveal** ran because the frame an edit lands on has no shaped layout for the new
  projection yet (`require_current_projection` declines the stale map). It compared the row's
  painted edges, found `row_top < viewport_top`, and returned `row_top - viewport_top` — a
  screenful-scale negative delta that yanked the viewport up to align the block's first row with
  the top edge. The shaped pass then corrected one frame later; the next keystroke yanked again.
* The **restore** re-pinned the scroll offset against row heights the frame had just invalidated
  (the edited block is spliced because its revision changed). The anchor named the same block at
  the same offset — a no-op claim — but the re-pin answered from re-modeled heights, which on a
  document whose top block is partly scrolled out lands a keystroke apart from where the reader
  was.

## Decision

**D1 — a row the viewport cuts is not revealable by its edges.** `coarse_reveal_scroll_delta`
returns `None` for any row that overlaps the viewport: cut at the top, cut at the bottom, or
spanning the whole viewport. The taller-than-the-viewport case of ADR-0107 D2 is the worst case of
the same refusal, not a separate rule. What remains is a row **entirely** outside the viewport — a
block an edit materialized below the fold or recalled from above it — where the edges are
unambiguous and the minimal edge-aligned move is the reveal. Declining is safe in every cut case
because the shaped pass has a frame budget for exactly this: when the caret genuinely sits in the
hidden part, the next frame moves the view by the minimal caret-level distance, not by the row's
full overflow.

**D2 — an edit whose block count is unchanged does not re-pin a viewport the caret's row touches.**
The edit-anchor restore in `sync_editor_list` declines when `old_count == block_count` and
`active_caret_row_overlaps_viewport()`; the stricter `active_caret_row_is_visible()` test continues
to govern when the count **did** change, because then the re-resolve of the anchor's top source
line against the new map is load-bearing (a paragraph inserted above the viewport must carry the
view down with it). A character insertion renumbers nothing: the anchor names the same block at
the same offset, and the only thing the restore can do is re-pin against re-modeled heights — the
jump itself.

**D3 — the two visibility questions are asked by name.** `active_caret_row_edges()` is the single
lookup (projection → caret block → painted row → viewport); `active_caret_row_is_visible()` answers
"may an edit move the viewport at all" (`overlaps && (inside || !fits)`), and
`active_caret_row_overlaps_viewport()` answers the narrower "is the content under the reader's eyes
the content the restore would re-pin" (`overlaps`). Both read the same capture under the same
currency rules (`editor_pointer_rows_are_current`), so neither can mix coordinates from two frames.

## Consequences

* Insertion and deletion now behave the same in the reported geometry: neither moves the viewport
  while the caret's own row is on screen, however the row is cut. The platform path's remaining
  mover — the shaped reveal — moves the view only by the minimal distance to a genuinely
  off-screen caret row, which is the reveal the reader asked for and not a jump.
* The coarse pass can now decline a row it used to reveal in one frame. The one-frame delay is the
  shaped pass's own schedule, already armed; nothing new is waited for.
* `Enter` far off-screen keeps its animated reveal; a count-changing edit keeps restore-by-content;
  navigation keeps the coarse reveal for unpainted rows. Only the cut-row cases changed hands.
* The keyboard path's shaped pass already answered cut rows correctly (the cached layout is current
  for pure movement), so the shared refusal changes no reported keyboard behaviour.
