# ADR-0107 — Iteration 81 fourth: a captured row is a block, the extent is held, and a width change re-models the minimap at once

**Status:** accepted

**Supersedes:** two decisions of ADR-0104, quoted, plus the rule ADR-0104's D4 implied about how
often the extent may change. Everything else in ADR-0104 stands.

1. ADR-0104 **D2**, its first sentence:

   > "**D2 — the extent is measured, and it is measured per line.** A capture row is one **source
   > line** of its block (`EditorPointerRowLayout::line_index`), and its painted height already
   > contains every wrapped row that line occupies."

   That is wrong about the datum. `EditorPointerRowLayout::line_index` is assigned from
   `VisualBlock::line_index`, which is the block's **first source line** — the value
   `block_index_for_source_line` partitions on. One captured row is one *block* (the list paints one
   canvas per item), so a paragraph of ten source lines is one row, not ten. Reading the field as an
   in-block offset made `range.start + line_index` double-count it: the scrollbar's measured top was
   placed at twice the line number it had.

2. ADR-0104 **D5**, in full:

   > "**D5 — the reveal asks for the caret's own row.** The coarse pass resolves
   > `(block_index, line_index)` for the caret's source line and uses that row's bounds. When the row
   > is not in the capture it keeps the existing one-row nudge, and never `scroll_to` the whole item."

   The row it asked for does not exist: matching `line_index == line_in_block` matches nothing for
   every block except the first, so the coarse pass fell through to the one-row nudge on **every**
   keystroke. That is the regression the reader reported as "each character the editor moves up a
   line".

3. ADR-0104 **D4**, as it was read: the extent is the capture's on every frame. A measured extent in
   source lines genuinely varies with what is on screen, so the thumb's *length* breathed.

---

## Context

The reader, after the first attempt at items 1, 3 and 4:

> "рассинхрон коррекции ширины — как был так и остался"
> "скроллбар вроде перестал дёргаться, сейчас высота почему-то его плавает. Это в целом приемлемо,
> но почему-то в иных редакторах не видели такого — проверь почему так, верно ли всё"
> "проблемы с редактированием стали ещё хуже — всё также скачет при вводе каждого символа, но теперь
> даже не возвращается куда надо, а куда-то непонятно улетает"
> "вводим символ где-то посреди файла и даже когда нет переноса каждый символ сдвигается вверх
> редактор на одну строку — это регрессия"
> "при нажатии на текущий файл в списке файлов даже текущий файл сдвигается до первой строки"
> "из cmd+p этого поиска не можем выйти по escape"

Four of those six are one mistake each, and every one of them was **in the code this iteration
added**, not in what it replaced. That is the point worth recording: the diagnosis in ADR-0104 was
right (a quantity computed from something other than the thing it describes) and the datum it was
computed from was wrong.

## Decision

**D1 — a captured row is a block, and its line is the block's first source line.** The measured top
is `row.line_index` alone. No block span, no range start, no offset. `observed_line_contribution`'s
parameter is renamed in meaning, not in shape: `line_source` is "the source line this row starts at".

**D2 — the coarse reveal refuses two cases instead of guessing.** `coarse_reveal_scroll_delta(row_top,
row_bottom, viewport_top, viewport_bottom)` returns `None` when the row is **taller than the
viewport** and `None` when it is already fully inside; otherwise it returns the minimal edge-aligned
delta. A long wrapped paragraph is one block and one row, so its edges say nothing about where the
caret is inside it — only the shaped pass can answer that, and it has a frame budget for exactly
this. The pass also requires `editor_pointer_rows_are_current()`: captured bounds are window
coordinates from the previous prepaint, so a capture taken at another scroll offset describes rows
that have moved, and applying a delta computed from it on top of a scroll that already happened is a
drift of exactly one row per keystroke.

**D3 — the extent is adopted with hysteresis.** `adopt_scrollbar_extent(held, measured, tolerance)`
keeps the held value while the measurement is within a fifth of it, and adopts the measurement
otherwise. Keyed by `(document, wrap columns)` so a new note or a width change is answered by the new
capture immediately. The thumb therefore has a stable length while the reader scrolls — which is what
every editor with a uniform row height gets for free and what a line-denominated extent cannot — and
still follows a document whose shape is genuinely different.

**D4 — a width change re-models the minimap in the same frame.** `maybe_dispatch_minimap` treats a
`max_columns` change exactly like a document change: the stale snapshot is dropped (so nothing paints
a band for a document wrapped at the old width) and the request is dispatched now, not after
`MINIMAP_UPDATE_DELAY`. The 400 ms debounce keeps its original purpose — typing, where the next
keystroke is about to obsolete the snapshot.

**D5 — the palette owns `Escape` while it is open.** The branch sits before every other `Escape`
consumer in `on_key_down`, because the palette is the topmost surface whenever it is open. It used to
be reachable only through the search branch at the end of the chain, so any surface open behind it —
a find bar is the ordinary case — took the key and the palette stayed on screen.

**D6 — re-selecting the active file is not navigation.** `navigate_to_file` returns early when the
disposition is `CurrentTab` and the tab already shows that file, keeping the row selected. The
capture → re-create → restore round trip it used to run ended with the note at its first line, which
is the one thing the reader did not ask for.

**D7 — Horizon Bright's chrome is white.** The light appearance takes `background`,
`sidebar.background`, `tab_bar.background` and `editor.background` as `#FFFFFF`; the palette's warm
cast survives only where it *marks* something (hover, selection, accent, link, the search washes).
A peach-coloured chrome reads as a tinted header rather than as a light theme.

## Consequences

* The scrollbar's measured top now lands on the line the row actually starts at, so `(total −
  visible)` and the progress built from it describe the same document the text does.
* The thumb's length changes only when the document or the width does, or when the measured screen
  disagrees with the held extent by more than a fifth. It is therefore *approximately* the visible
  share, which is the same approximation every line-denominated extent makes.
* A keystroke can no longer move the viewport unless the caret's own shaped row is outside it; the
  one-row nudge survives only for a row the capture has never seen, and only when the capture belongs
  to the current scroll offset.
* The reveal now declines in two cases where it used to move the view. Declining means the shaped
  pass answers one frame later, which is the behaviour the report asked for ("не должно скакать"),
  not a new delay: the shaped pass was already scheduled.
* `Escape` in the palette is no longer order-dependent. A future surface added above the palette must
  be placed before this branch, and the guard pins the ordering against the find bar as the example.
