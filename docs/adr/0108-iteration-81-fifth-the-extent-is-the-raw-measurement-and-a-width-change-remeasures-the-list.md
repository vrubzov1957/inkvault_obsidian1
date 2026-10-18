# ADR-0108 — Iteration 81 fifth: the extent is the raw measurement, a width change re-measures the list, and the palette disarms the popup's keys

**Status:** accepted

**Supersedes:** ADR-0107 **D3**, quoted; and it extends ADR-0107 D1/D2, ADR-0104 D1, and the
`Escape` rule of ADR-0107 D5 with the mechanism the first fix missed.

1. ADR-0107 **D3**, in full:

   > "**D3 — the extent is adopted with hysteresis.** `adopt_scrollbar_extent(held, measured,
   > tolerance)` keeps the held value while the measurement is within a fifth of it, and adopts the
   > measurement otherwise. … The thumb therefore has a stable length while the reader scrolls … and
   > still follows a document whose shape is genuinely different."

   The trade is worse than the one it fixed. A held extent does not change frame to frame, so when it
   finally re-adopts it changes **as a step** — and a step in `visible_units` is a step in
   `total − visible`, which is what progress divides by. The reader reported the scrollbar jerking
   again. The extent is the raw measurement, whose variation is small and continuous.

2. ADR-0104 **D1**, as it was implemented: the width authority published a number, and the readouts
   read it — but the virtual list's own *measured row heights* were never told the width had changed.
   A published number nobody re-measures against is not an authority.

---

## Context

The reader, after the second build:

> "сначала пропадает какой-либо сайдбар и мгновенно изменяется позиция текста редактора (верно), но
> коррекция ширины идёт через полсекунды только"
> "скроллбар вроде начал дёргаться как раньше"
> "проблемы с редактированием — как в самом начале — всё также скачет при вводе каждого символа"
> "из cmd+p не можем выйти по escape — скорее всего обработчик отмены автозамены"

## Decision

**D1 — the extent is the raw measurement.** No latch, no tolerance, no held value. The thumb's
length varies as rows of different heights scroll into view, because the extent is denominated in
**source lines** while other editors' content height is a **pixel total** — their viewport's share of
it cannot depend on what is on screen. A smooth, small variation is the honest answer; a held value
is a step, and a step is the jerk.

**D2 — a width change resets the virtual list.** `sync_editor_list` compares the wrap width this
frame's rows are shaped at with the one the list's cached heights belong to, and `reset`s the list
when they differ. GPUI caches what it measured; nothing in a width change invalidates those heights,
so after a sidebar toggle the text area widened at once while the re-layout happened lazily, row by
row, as each row happened to be re-painted — the reader's "the width correction takes half a second".
The reset makes the re-measurement immediate and total, and the existing content restore puts the
viewport back, exactly as an edit does.

**D3 — the correction popup does not arm its key context while the palette is open.** The palette's
first fix moved its own `Escape` branch to the front of `on_key_down` — but GPUI matches *bindings*
before dispatching key-down, and the editor root carries `key_context("SpellingPopup")` whenever a
word run is under the caret. A caret parked in a word — which it always is while the reader types a
query — armed the popup's `SpellingDismiss` binding over the palette's. `spelling_keys_armed` now
answers `false` while `SearchMode::Spotlight` is open: the context is unarmed, the dismissal itself
is untouched.

**D4 — an edit does not re-pin the viewport while the caret is visible.** The edit path restored the
viewport by content on every edit — `scroll_to` to the pre-edit top line — which is not a no-op: it
re-pins the offset against whatever heights the just-invalidated rows currently answer with.
`active_caret_row_is_visible()` now asks the same question the coarse reveal does, from the other
side, and when the caret's own row is on screen the restore is skipped entirely: the list keeps its
own position, which is the identity the report asks for.

## Consequences

* The thumb's length is a measurement and varies a little while scrolling; that is now *documented*
  behaviour (this ADR and the report), not a defect to be smoothed over.
* A sidebar/minimap/line-counter toggle re-measures every row in the same frame the text re-wraps.
  A continuous window resize resets per frame, which is the same work a resize already implies.
* `Escape` in the palette works regardless of what the caret sits in. A future surface above the
  editor must be added to the same disarm list — the guard pins the palette case.
* An edit can move the viewport only when the caret's own row is off screen. When it is, the
  restore-by-content behaviour is unchanged.
