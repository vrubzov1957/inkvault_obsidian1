# ADR-0228: A table cell is a stack of lines, and the pointer and the arrows answer per line

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 105, the reader's arrow-navigation and mouse follow-ups
- Supersedes: the `Up` / `Down` row of **ADR-0226** (iteration 105) — "`Up` / `Down` | the cell
  above / below in the same column, keeping the place inside the cell" — and the rule it carried
  that an arrow moves a **cell**. The column, the delimiter row and the edge behaviour all stand;
  what changes is the *unit* the arrow moves: a visual line, and only a cell when the cell's edge
  is reached.
- Amends: **ADR-0104** (iteration 63, "a table row draws its own highlights and answers the pointer
  per cell") — the cell is still the unit the pointer is measured against, and the row still has no
  layout of its own; what changes is that a cell is a **stack of line boxes**, and the pointer and
  the arrows resolve inside the stack.

## Context

The reader, twice:

> "строка была перенесена soft-переносом и 2 строки визуально — мы жмем с нижней ячейки вверх и оно
> переключается на верхнюю ячейку но на 1ю строку а не на вторую"

> "если длинная строка и перенесена и визуально вторая строка в ячейке - то нажатие вверх перескакивает
> не на первую строку как надо а на верхнюю ячейку сразу - что не верно. нужно работу с переносами и
> позицией каретки дорабатывать; но не переусложняя hot path рендер лишними вычисленями (чтобы не
> ухудшать скорость рендера)"

A cell whose text soft-wrapped is several visual lines tall, and an arrow that moves a *cell* walks
over every line in between. The mouse had the same defect in a different shape: a click on the
second line of a cell could not reach it, because the whole cell registered one rectangle and the
first line's layout answered every click inside it.

## Decision

**A cell is a stack of line boxes, and "one line up" is a hit test over those boxes — the same
question the mouse asks.**

1. **Each line of a cell is its own box.** The renderer draws a cell as one text element per line
   (a `<br>` makes a second one) and wraps each in a `line_view`: the cell's full width, one line
   tall, `min_h` a line so that a trailing `<br>` is a line the reader can see and click. The pointer
   capture canvas moved *into* that box, so each line registers its own rectangle.
2. **The pointer answers per line.** `pointer_cell_for_point` picks the box that contains the point,
   and the box that contains it is the line the reader aimed at. Before this, every line of a cell
   registered the whole cell's rectangle, so the first line answered every click and the caret
   landed at the end of the line above.
3. **The arrows answer per line, geometrically.** `table_vertical_target` takes the caret's own
   point, moves it half a line up or one and a half down, and asks which painted box contains the
   moved point — the same hit test the mouse uses, over the boxes prepaint already recorded. Nothing
   runs during a frame: the answer is read from the layout the frame left behind, so the render path
   pays nothing for it.
4. **The candidates are the cell and the same column.** The hit test only looks at the caret's own
   cell and at the same column of the neighbouring row, so the answer can never slide into a column
   beside it — a narrow cell's right edge is not the reader's x.
5. **A cell's edge is a cell.** Only when the moved point finds no box does the gesture cross into
   the neighbouring cell of the same column, entering it at its last line going up and its first
   going down. A row that is not painted (the virtual list has not materialised it) has no boxes, so
   the gesture falls back to the cell jump.
6. **A missing neighbour is not a refusal.** A cell broken by `<br>` has lines of its own even on the
   table's first row, where there is no cell above: the visual step runs with the current cell as
   its only candidate, and the table's edge is where the gesture leaves the table.

## Consequences

- The reader's two complaints are answered by one mechanism: the arrow and the mouse now resolve the
  same way, because they ask the same question of the same boxes.
- The hot path is untouched. The boxes are captured at prepaint, which the frame already does for
  the pointer; the arrow reads them and computes nothing new. The keystroke cost of the reader's
  748 KB note is unchanged (9.72 ms, measured after the change, against 9.67 ms before).
- A trailing `<br>` now shows an empty line under the text, so `Shift+Enter` at the end of a cell is
  visible instead of silent.
- The `Up`/`Down` unit is now a visual line, which is a change a reader can feel: the arrow stops
  where the eye stops.

## Alternatives rejected

- **Ask the layout for "the line above" arithmetically.** A layout knows its own lines, but a cell
  is several layouts and the row is none — the arithmetic would have to re-derive the row's geometry
  on every keypress, which is the cost the reader explicitly ruled out.
- **Move the caret by one *cell* and let the reader walk the lines with the mouse.** That is the
  defect.
- **Draw a cell as one text element with a `\n` inside.** GPUI shapes `\n` as zero width and does
  not break on it, so the break would have to be a byte in a layout that cannot break.
