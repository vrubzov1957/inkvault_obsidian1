# ADR-0222: A table column stops at a character ceiling, and the table row is measured

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 104, items 1a and 1b

## Context

Two reports about typing inside a rendered table:

1. **A keystroke in a table costs far more than a keystroke in prose**, and the cost does not fall
   when the table is scrolled so that only a few of its rows are on screen. The reader saw it as the
   process working hard while editing a table and nothing else.
2. **A cell with no spaces has no width limit.** A pasted URL or a base64 line widened its column
   until the row scrolled sideways, and no wrapping happened at all — the reader's words: *"нет
   максимального лимита на ширину ячейки — поэтому когда без пробелов набираем, там могут быть
   ячейки очень широкие и нет переноса принудительного"*, followed by a concrete proposal: a light
   limit, around 80 characters of column width, after which the text must wrap.

The first report had no measurement behind it. The row builder folded the entire table arm into
`editor.row_materialize`, so a table's cost and a paragraph's cost were reported as the same number;
and the representative strings that decide a column's width were shaped from beginning to end, so
every keystroke inside a table re-measured the whole table.

## Decision

**A table row's build has its own telemetry stage, and the cells it materializes are counted.**
`Stage::EditorTableBuild` wraps the table arm of `render_editor_block`, and `EditorTableCells` /
`EditorTableCellPictures` count what the arm produced. The report prints them beside the existing
row counters, so the reader's report can be measured on the reader's machine instead of argued from
this host. The stage is emitted only when telemetry is on; a release build pays one `Option` test per
row, which is the same cost the existing scopes pay.

**A representative string is shaped only as far as the ceiling can read it.** `measure_table_text`
takes the first `TABLE_CELL_MEASURE_LIMIT_CHARS` (240) characters of the string it was handed. Past
the ceiling a longer token cannot widen its column any further, so shaping its tail measures a number
nothing reads — and it *is* measured again on every keystroke, because the representative string is
part of the metrics cache key.

**A column stops at 80 characters of the editor's own type.** `table_column_metrics_px` resolves the
font's `ch` advance for the current typography and clamps **both** the min-content and the
max-content width of every column to `80 × ch`. The min-content clamp is what forces a long,
unbreakable token to wrap: GPUI's line wrapper breaks a word at the character that overflows when no
break opportunity exists. The max-content clamp is not redundant: a column with spare room is
distributed **up to** its max-content width, so leaving that bound open would let exactly the token
the limit exists for widen the column as soon as the window had room for it.

**The CSS distribution keeps its own rule.** The earlier fair-share cap (`available / count × 2`,
floored at 64 px) is removed. It forced wrapping far earlier than the reader asked for, it scaled
min-content *below* the measured floor, and it broke three iteration-33 tests that pin CSS
behaviour: a cell never gets narrower than its min-content, and a table that does not fit scrolls.
The character ceiling is the limit the reader asked for; below it the table behaves as it always
did.

## Consequences

- Typing in a table is bounded by the visible cells: the prepared-block cache already scopes row
  building to the viewport, and the representative strings are now cut at 240 characters.
- A column may still be wide (80 characters at a 19 px font is about 700 px), and a table whose
  columns together exceed the readable width still scrolls. That is deliberate: the limit exists to
  stop unbounded growth, not to fold every table into the column.
- The ceiling follows the reader's typography rather than a pixel constant, so changing the editor
  font size moves it with the text. When the text system cannot answer, the measured widths are the
  only bound rather than a fabricated number.
- `clamp_table_widths` is pure and tested; the wrap itself is GPUI's, pinned by reading its line
  wrapper (a word with no break opportunity is broken at the overflowing character) rather than by a
  screenshot.
- The numeric before/after on a 40 × 8 table was **not** recorded in this iteration: the GUI-driving
  harness could not keep the caret inside a table cell reliably enough to produce a stable sample.
  What exists is the instrumentation, the unit tests below, and the reader's own visual check that
  typing in a table no longer overloads the process.
