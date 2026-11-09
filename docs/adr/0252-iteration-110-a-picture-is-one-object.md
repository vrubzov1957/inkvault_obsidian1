# ADR-0252: A picture is one object for `Backspace`, `Delete` and the arrow keys

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 110, item 1 (one keystroke deleted one byte of a picture and left the rest unwrappable)
- Follows: [ADR-0249](0249-iteration-109-a-picture-is-caret-independent.md) — the picture is one
  `VisualRun::Image` whatever the caret does; this ADR is what the *keyboard* does with it.
- Pattern from: `table_keys::table_atomic_span`, `table_edit::{table_atomic_delete, table_atomic_step}`
  (ADR-0091 — a table row is one glyph for the keyboard)

## Context

With a picture collapsed (ADR-0249), the reader pressed `Backspace` after it and lost **one
character**. Two things then happened, and the second is the one that hurts:

1. `![alt](photo.png)` became `![alt](photo.pn` — no longer an image, so the projection re-read it as
   ordinary text;
2. for a `data:` payload, a 1.9 MB base64 line became a 1.9 MB *word*, and the line breaker cannot wrap
   a word. The reader's report: *"перестает быть base64 трактовкой и видим текст без переносов — и
   начинает тормозить так как перенести не может нормально"*. One keystroke turned the document into a
   state the editor is slow in, and `Backspace` had to be pressed another two million times to get out.

The projection already knew the answer. `VisualRun::Image` carries the construct's **whole** source
span, and the table rule had established the principle three iterations earlier: *a construct that is
painted as one glyph is deleted and stepped over as one glyph.* The keyboard simply never asked.

## Decision

**A collapsed picture is one object. `Backspace` and `Delete` remove it whole, the arrow keys step over
it whole, and a selection that touches any part of it takes it whole.**

- The rule is pure and lives in `ui/window/atomic_inline.rs`:
  `image_delete_span(map, selection, caret, forward) -> Option<Range<SourceOffset>>` and
  `image_step_target(map, caret, forward) -> Option<SourceOffset>`, both over a real `DisplayMap`.
- **The block is asked twice, in an order chosen by the direction.** A caret at a line's end belongs to
  the *next* block in source order, so a single lookup answers the wrong block at exactly the position
  the reader presses `Backspace`. `image_span_at` asks the block at the caret and the block before it —
  `[index, before]` going forward, `[before, index]` going back — and takes the first construct that
  contains the caret on the correct side (`start <= caret < end` forward, `start < caret <= end` back).
- **A selection grows to the constructs it intersects, strictly.** `span.start < to && from < span.end`
  on both sides: a selection ending exactly where a picture begins does not touch it, and `Backspace`
  there is an ordinary text deletion. The deletion is the union of the selection and every intersected
  construct, so selecting a picture *and* the text beside it removes both in one edit.
- **Images are asked before tables.** An image inside a table cell is an image first; the table rule
  would otherwise claim the keystroke and delete a cell.
- **The step refuses an open selection.** An arrow key with a selection moves the caret to the
  selection's edge — that is what the platform does — and stepping over a construct there would be a
  second, different gesture.
- **Source mode has no atomic picture.** `project_line_as_source` emits the construct as text, so there
  is no `VisualRun::Image` and the generic grapheme arms behave exactly as before. This is the one
  place the reader can still edit a picture's Markdown (ADR-0249's recorded limitation), and it is
  deliberately byte-by-byte.
- The window half mirrors the table half: `image_atomic_delete(forward, cx)` and
  `image_atomic_step(forward, extend)`, called from the same `!control && !alt && !platform` block,
  ahead of the table rule and ahead of `document.editor.backspace()`.

## Consequences

- The half-eaten state is unreachable by keystroke: every delete path either leaves the construct
  untouched or removes it whole. The tests assert the deleted range **equals** the construct's span, not
  that it contains the caret — a range that is merely "some of it" is the bug.
- Undo treats one picture as one edit, which is what the reader sees.
- `Delete` at a picture's start removes it; `Backspace` at its end removes it; a caret inside it removes
  it in either direction. All three are the same span, reached from three positions.
- Two pictures on one line are two constructs, so a keystroke removes one of them. A picture with text
  around it leaves the text alone.
- The rule costs one `partition_point` over the block index and one scan of the block's runs — the same
  cost the table rule already pays, on a keystroke, not on a frame.
- **Not changed:** the pointer. A click inside a picture still puts the caret at one of its two edges
  (ADR-0246), and a drag selection is an ordinary selection until the next keystroke grows it.

## Alternatives considered

- **Make `EditorAdapter::backspace` construct-aware.** It has no access to the projection by design (it
  is the rope's adapter), and giving it one would put the display map inside the edit primitive for
  every caller.
- **Intercept in the render layer and refuse the keystroke.** Refusing leaves the reader unable to
  delete a picture at all; the atomic delete is the gesture they meant.
- **Delete only `data:` payloads atomically and leave file images byte-by-byte.** The half-eaten
  `![](photo.pn` is just as broken as the base64 one, and the rule would need a threshold nobody can
  state.
- **Grow a selection to a picture it *ends* at.** Then selecting text up to a picture and pressing
  `Backspace` would delete the picture too — a destructive surprise from a boundary the reader did not
  cross.
