# ADR-0229: The add-row band lives below the table's border, not inside it

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 105, the reader's table-edge report

## Context

The reader's report, with the screenshot they took:

> "нижняя линия в таблице имеет лишний отступ, что центральные разделители колонок даже не могут
> дотянуться до нижней линии и некрасивый промежуток видим ... линия может не с той стороны, мы
> просили чтобы секция с добавлением новой строки (плюсик когда наводим мышкой hover там) была и не
> сдвигала нижние элементы при появлении"

What the screenshot shows: the table's bottom border is drawn a band's width below the last row, and
the vertical rules that separate the columns stop at the last row instead of reaching that border.
The table looked as if it were missing its own bottom edge.

The cause is structural, not cosmetic. The "add row" band — the strip that appears under the last
row when the pointer is over the table, with the `+` chip on it — was a **child of the bordered
row**: the row's own `border_b_1` was therefore drawn *below* the band, while the cells' vertical
rules ended at the top of it. The band was inside the border box and the border was under the band.

## Decision

**The band is a sibling below the bordered row.**

The row keeps its own border box — left, right and bottom rules around the cells — and the band is
added to the frame *after* the row, so it sits under the table's edge. The band still reserves its
height whether or not it is visible (`opacity` 0 until the row is hovered), so nothing moves under
the pointer when it appears, and the `+` chip now reads as a control *under* the table, which is
where a reader looks for "add a row".

## Consequences

- The column rules and the bottom border meet: the table's edge is one edge.
- The frame is still a column, so the band still adds height the virtual list measures — the
  scrollbar and the note stay in step, which the pinned-image rule (iteration 89) depends on.
- The `+` control is unchanged in behaviour: the same click, the same row, the same undo record.
- The audit guard for the row build now pins the frame's shape, so the band cannot quietly move
  back inside the border box.

## Alternatives rejected

- **Draw the column rules over the band.** The band is chrome that appears and disappears; painting
  the rules over it would make the table's grid depend on a hover state.
- **Make the band overlap the border.** The border would then be drawn over the band's own
  background, and the `+` would sit on the line.
- **Give the band no height and let it overlay the note below.** That is what "must not shift the
  elements below when it appears" was read to mean at first, and it desynchronises the virtual list's
  scrollbar from the note it scrolls.
