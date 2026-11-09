# ADR-0246: A picture row answers its two caret edges

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 2b

## Context

A collapsed image is one atomic visible construct, so its row paints no text layout — and two
different mechanisms were built on the assumption that every row has one:

1. **The caret.** `PreparedBlock::caret_byte` mapped a caret anywhere inside the image construct to
   the *start* of its label. With a newline after the picture the reader could still reach the line
   below; with nothing after it there was no position at all that painted a caret past the picture,
   so the caret appeared to be stuck before it.
2. **The pointer.** `EditorPointerRowLayout` carried a text layout and a cell map. A picture row had
   neither, so every press resolved to the construct's start: clicking to the right of a photograph
   put the caret before it.

`ImageSubject` also carried no source span, so even the geometry that existed could not say where
the construct ended.

## Decision

- `ImageSubject` carries `source: Range<usize>` — the construct's own span in the document.
- `image_caret_side(source, caret)` answers `Before` or `After` from that span, with an **inclusive**
  end: `caret >= source.end` is `After`, an interior offset is `Before`, and an offset outside the
  span is `None`. A base64 column is not a place the reader can meaningfully put a caret, so an
  interior offset belongs to the start.
- `image_caret_bar(side, width, line_height)` paints the caret at one of two places: `left = 0` for
  `Before`, `(width - 1).max(0)` for `After`. It is one pixel wide and one line tall — the row is a
  picture, but the caret is still a caret.
- The picture row registers `EditorPointerImageLayout { source, left, width }` during prepaint, and
  `image_source_offset_for_pointer` divides at the picture's **own middle** — the same rule
  `visible_byte_to_source` applies to every other collapsed run.
- `image_display_size` is computed **once** per row and read by both consumers: the element that
  paints the picture and the pointer layout. A second computation would be a second answer to the
  same question, and the first time they disagreed the caret would land on the wrong side of a
  picture the reader could see.

The bar is gated on `caret_visible` while the *edge* comes from `caret_source`, so a caret that is
momentarily hidden does not make the bar jump between the two edges.

## Consequences

- The end of a picture is reachable: a click past it, or `End` on its line, puts the caret after the
  construct and paints it there.
- A press left of the picture (the Markdown indent) is `Before` and a press right of it is `After`,
  which falls out of the same middle comparison.
- The pointer answer for a picture row is taken **before** the text-layout answer, because a picture
  row has no text layout to consult.
- The row's painted rect and the row's pointer rect are one arithmetic, so they cannot drift.

## Alternatives considered

- **Give the picture row a synthetic text layout.** A layout with one placeholder glyph would make
  every existing consumer work unchanged — and would put a fake character into every geometry query,
  copy range and hit test in the editor.
- **Map an interior caret to `After` instead of `Before`.** Symmetric, and wrong: the caret would
  jump to the far end of a two-megabyte payload whenever the reader clicked the picture's left half.
- **Divide the row at its centre rather than at the picture's centre.** Simpler arithmetic, and it
  disagrees with the picture whenever the row is indented.
