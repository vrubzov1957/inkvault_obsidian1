# ADR-0216: A table stays rendered, and its edge controls edit the source

- Status: Accepted
- Date: 2026-10-29
- Scope: iteration 102, items 4a–4e

## Context

Iteration 98 made a Markdown table a projection: the pipes and padding are hidden, the cells are
drawn, and the row's visible text is exactly its cells concatenated. It also made the caret reveal
the **whole table** — Obsidian Live Preview's old behaviour — so clicking a cell replaced the table
with `| … |` rows and the reader had to edit Markdown to change a value. The field report is that
the table moves out from under the pointer, and that only `---` delimiter rows are recognised.

## Decision

**The caret never reveals a table.** `raw_reveal` is
`show_source || (table_info.is_none() && line_index == reveal_line)`. The global
`show_markdown_source` switch still wins for every line; it is the one way to see the pipes.

**The delimiter row follows GFM exactly.** `table_separator_alignment` accepts one **or more**
hyphens between its optional colons (`:?-+:?`), so `-`, `:-`, `-:`, `:-:` and every longer dash run
make a table with the same alignment they always did.

**Source view mutes only the chrome.** A revealed table line keeps its inline projection, so
`**bold**` in a cell is still bold; only the `|` bytes are re-styled `Dim`. The delimiter row is one
`Dim` run. Pipes read as syntax, not as prose.

**Adding a row or column is one guarded source edit.** The renderer draws a zero-opacity `+` on the
right edge of a table row and on the bottom edge of its last row, revealed by the row group's hover.
A press resolves the **current projection's** source spans for that table group and hands them to
`table_edit.rs`, which builds insertions for those exact lines. `apply_ranged_edits_as_transaction`
applies them with the exact-text guard, as one undo record; a stale group (or a table that no longer
projects to those spans) is refused rather than rewriting whatever moved into the offsets. No line
outside the table is touched, and the separator row gains a delimiter cell so the table stays a
table.

**Copy is the source.** A selection is recorded in source bytes, and the clipboard slices the
document directly, so dragging across a rendered table yields a pipe table that pastes back as a
table. This predates the iteration; it is now pinned by a test so switching copy to the projected
text cannot pass silently.

## Consequences

- A cell is edited by clicking it and typing into the rendered row, with no mode change.
- The add controls cannot add a column to one row alone: the table's column model is shared, so the
  edit spans every row.
- A hand-written table without outer pipes gains a **trailing** pipe when a column is added; the GFM
  splitter treats the empty trailing cell after the new pipe as a cell, so the count is consistent.
- The undo entry is small (one edit per changed line) and is a single transaction.
- Pinned by the golden tests for delimiter forms and the no-reveal rule, the `table_edit` unit tests
  for both edge shapes, and the copy-range test.
