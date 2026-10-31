# ADR-0232: A table cell is the unit of the caret's reveal and of the reader's selection

- Status: Accepted
- Date: 2026-10-31
- Scope: iteration 106, items 3 and 4 — the reader's two table-cell reports
- Builds on: **ADR-0226** (a table's keys belong to the cell), **ADR-0227** (a collapsed construct is
  one unit), **ADR-0228** (a cell is a stack of lines)

## Context

Two reports, one root: a table row is drawn as cells, and two gestures still treated it as a line.

> "Ошибка - В ячейках таблиц нет \"раскрытия\" (показания звездочек) если каретка касается текста
> курсива или жирного"

Prose reveals its own markers: the caret touching `**bold**` shows the four asterisks so they can be
edited. A cell never did, because the table projection called
`project_inline(..., RevealMode::inactive())` for every cell and was never given the caret at all. The
table was the one place in the editor where emphasis markers could not be reached.

> "Недоработка Тройной клик на ячейку в таблице выбирает всю строку (все ячейки строки) а не текст
> одной ячейки - не верно"

A pipe-table row *is* one source line, so the third click's line gesture (`select_line_at`) selected
`| c | **d** |` — every cell of the row, pipes and all. The reader pointed at one cell.

## Decision

**Inside a rendered table row, the cell is the unit: the cell that owns the caret reveals its own
markers, and a third click selects that cell's text.**

1. `project_table_row` takes the caret (`Option<SourceOffset>`) and resolves the cell that owns it by
   the rule the table's keys already use — the last cell that starts at or before the caret. A caret
   in the chrome between two cells belongs to the cell it is really in, which is the same answer
   `table_geometry_at` gives, so the projection and the keys cannot disagree.
2. Only that cell is projected with `RevealMode::active(caret)`. Its neighbours stay collapsed, so a
   table keeps one shape while the reader types in one of its cells, and only what the reader is
   touching shows its source.
3. `table_keys::table_cell_range_at` answers the cell a gesture covers. The third click selects that
   range; prose, the delimiter row, and a padded cell that holds no text keep the line gesture.
4. The collapsed constructs of a cell keep collapsing even when the cell is revealed: `collapse_escaped_pipes`
   turns a revealed `\|` back into the hidden-backslash-then-pipe shape, and `table_cell_marker` still
   replaces `<br>` with one line break. Iteration 105's atomic delete reads exactly those shapes, and a
   revealed backslash would let one `Backspace` split `\|` into a bare pipe that ends the row.

## Consequences

- A cell behaves like the paragraph beside it: touching an emphasis marker reveals it, and the
  projection's reveal cache stays correct because it is keyed by the same construct spans
  (`inline_reveal_spans_at`) the cell's reveal uses.
- Column widths are measured from the cell's **drawn** text, so a revealed cell widens its column for
  that revision rather than clipping. The table reflows by the four characters of the markers while
  the caret is in them — visible, and honest: the alternative is text the reader cannot see.
- The third click is answered by the projection on screen, never by a re-parse: `table_cell_range_at`
  reads the row's own `cell.source` ranges, which are what the frame drew.
- Tests: the cell reveals only for its own caret and its neighbour stays collapsed; a revealed cell
  keeps the collapsed `<br>` and `\|`; a third click returns one cell and never a pipe; prose and the
  delimiter row keep the line gesture.

## Alternatives rejected

- **Reveal the whole row when the caret is in any of its cells.** It is what the global source view
  does, and it moves every cell under the pointer while the reader types in one of them — the defect
  ADR-0226 and ADR-0228 were written to avoid.
- **Reveal `<br>` and `\|` too.** Consistent-looking, and it removes the atomic-delete invariant in
  the one state where the delete is actually pressed.
- **Select the cell's *visible* text on the third click.** The selection would copy `bold` out of
  `**bold**`, silently dropping the markers from anything the reader copies. The source range is what
  a selection means everywhere else in the editor.
