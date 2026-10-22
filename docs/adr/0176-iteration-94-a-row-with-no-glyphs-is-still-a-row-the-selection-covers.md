# ADR-0176: Iteration 94 — a row with no glyphs is still a row the selection covers

- Status: Accepted
- Date: 2026-10-23

## Context

A selection is painted from byte ranges over a row's **visible** text. Two kinds of row own no
visible text, and both looked unselected while they were copied:

- **An empty line.** Its `VisualBlock::source` is `n..n`. There are no bytes to cover, so the
  selection layer contributes no range and nothing is painted.
- **A horizontal rule.** `---` is drawn as a border, not as glyphs, so the row paints no text either.

Iteration 93 added the flag the paint needs — `PreparedBlock::selection_covers_row` — and a band for
the empty row. The reader reported that a selection crossing empty lines still painted nothing, and a
live probe through the debug bridge showed why: the band was built on every frame, but only for rows
that reached the *dynamic* path. The gate that decides that,
`editor_block_has_dynamic_decorations`, asked its own interval test
(`selection.start < block_end && selection.end > block_start`). For a zero-length block the test is
`start < n && end > n`, which is false whenever the selection **starts** at `n` — dragging downward
from the empty line itself. Such a row took the static cache with `BlockDecorations::default()`, and
the flag was computed from no selection at all. So iteration 93's marker was dead code for exactly
the gesture that reports it.

## Decision

**The marker is a property of the row, and one predicate answers for both the gate and the paint.**

- `editor_block::selection_covers_block(selection, source)` is the single answer. The gate calls it;
  the renderer's band is painted from the flag it produces. A case the gate misses cannot become a row
  the paint never sees, because there is no second spelling of the question to drift.
- It handles the zero-length row explicitly: a row that owns no bytes is covered when the selection
  reaches its start and goes at least one byte past it (over the line break the row is).
- A zero-length selection covers nothing, in both branches: a caret is not a selection.
- **Nothing is added to the source.** The band for an empty row is a painted one-space-wide element
  inside the row, the same shape the renderer already gives the row's own caret, so the document
  still contains an empty line and a copy still yields a newline.
- **A rule is marked by its own row.** Its band is the full width of the readable column and the
  rule's own height, because an empty line has no width and a rule has all of it. The renderer asks
  `is_hidden_only` **before** `is_rule`, so the two flags are not interchangeable: a rule that started
  reporting `is_hidden_only` would lose its border and the document would show a blank line where the
  author wrote `---`.

## Consequences

- A selection dragged across empty lines and rules reads as one continuous band, and the two band
  widths differ on purpose — the difference is what says "this row is empty" rather than "this row is
  a line".
- Two tests pin the pair: one asserts the four flags of a selected rule and that nothing is marked
  while nothing is selected, the other that a rule outside the selection stays unmarked. The gate has
  its own test for `blank_offset..blank_offset + 1` — the case the interval test rejected — and a
  second that a text row keeps the overlap rule, so the two predicates are shown to agree where they
  should.
- The gate now depends on a `ui` module's predicate rather than on a local expression. That is the
  intended direction: the question "is this row covered" belongs to the type that knows what a row
  is.
