# ADR-0190: Iteration 97 — an image row keeps its picture when its source is shown, and the strip is drawn in flow

- Status: Accepted
- Date: 2026-10-26
- Amends: [ADR-0126](0126-iteration-86-a-decoration-is-painted-not-a-text-run.md) (the row is the unit of paint)

## Context

The reader compared InkVault's image rows with Obsidian's current live preview
(`tmp/obsidian-image.png`): two controls in the corner of a picture — a magnifier-with-plus that opens
a fullscreen viewer and a `</>` that shows the source — and, crucially, "просто наведение на картинку
мышки и клик на нее теперь по умолчанию не включает код с прятанием картинки" and "когда включение
показывать source code — видим в том режиме и ссылку и картинку превью под ней".

InkVault did the opposite, and it did it in the **projection**, not in the renderer. A lone
`![alt](target)` line is projected as one `VisualRun::Image` while the line is collapsed, and as its
**source text** when the caret is on it: `RevealMode::reveals` accepts any caret position between the
construct's first and last byte, and a caret on the line is always inside that range. So clicking a
picture replaced it with `![alt](target)` — the "click hides the image" half of the report — and the
projection had no way to say "the source *and* the picture".

## Decision

**The picture is not the projection's to remove, and the source strip is drawn in flow above it.**

- The projection is unchanged. A caret on the line still yields the source text, because the line has
  to be editable, and the image run genuinely is not there any more.
- `display_map::builder::lone_embedded_image(line)` answers the question the renderer needs from the
  line itself: *is this whole line one embed, and what is its target?* It is the projection's own
  rule, taken from it rather than restated — it projects the line with no reveal and accepts the
  answer only when that is exactly one `Image` run plus whitespace. An embed inside a sentence is
  therefore not a picture row, which is what keeps `text ![](x) text` from becoming a block picture.
- `render_editor_block` resolves **one** `ImageSubject` per row from either source: the image run
  when the line is collapsed, the lone-embed rule when the caret is on it. The resolution, the cache
  key, the scale and the controls read that one value, so the two states cannot diverge.
- The revealed row is the ordinary text row **plus the picture appended below it** — the same picture
  element, built by the same closure. `PreparedBlock::caret_here` is the state that decides the
  picture's *presence*: a flag that says "the caret is in this row" *regardless of the blink*, because
  `caret_byte` is gated on the blink phase and would have made the picture flicker twice a second.
- **Amended the same day, before the iteration was committed:** the caret alone does **not** turn the
  source strip on. The first cut drew the strip whenever the caret was on the line; the reader
  corrected it — the strip appears only when `</>` is pressed, and a clicked picture keeps just the
  picture and its controls. So `revealed_image` is
  `standalone_image.is_none() && image_subject.is_some() && source_pinned`, and a caret line without
  the pin is drawn exactly like a collapsed one. The lone-embed re-derivation stays: it is what keeps
  the picture painted at all while the projection shows the line's text.
- The `</>` control pins the source strip for a row whose caret is elsewhere: a plain quotation of
  the source line, drawn above the picture in the code font. It is keyed by `(document, block)` and
  dropped when the document changes. A failed preview ("предпросмотр недоступен") carries the same
  `</>` control to the right of its label instead of an auto-revealed strip — the code is one press
  away, and nothing appears the reader did not ask for.

Rejected alternatives:

- **An absolutely positioned strip over the picture.** Rows are painted in document order inside one
  virtualised list, so a row's overlay is painted *before* the rows below it and their glyphs would
  cover it; and the list's height arithmetic is captured at prepaint, so a row that paints outside
  its own box desynchronises the scrollbar. The cost of in-flow is stated: pinning the strip grows
  the row by one text line instead of overlaying.
- **Making the projection emit both the text and the image run.** Two runs for one line would break
  the visible-byte mapping every other consumer depends on — the caret, the selection, the find
  outlines — for a rendering concern.
- **Showing the controls only on hover.** gpui 0.2.2 has no `visible_on_hover`, and the row elements
  are not rebuilt while the document and revision are unchanged, so a hover flag would have to
  re-splice every visible row on every enter and leave. An `opacity(0)` pill would also keep its hit
  box and quietly eat presses in the picture's top-right corner. The pill is therefore always drawn,
  quiet on its scrim and brighter under the pointer — visible, and honest about being a control.

## Consequences

- Clicking a picture no longer hides it — and no longer shows the code either. The caret lands on the
  line, the picture and its controls stay, and the source appears only when `</>` is pressed.
- Pressing `</>` again unpins the strip: the source hides and the picture stays — "когда заканчиваем
  ввод, то остаётся картинка, а код прячется". The state machine has two states, not four.
- A picture inside a sentence still renders as a text replacement; only a whole-line embed is a
  picture row. That is the projection's rule and this ADR does not widen it.
- A press on the control pill does not move the caret: the pill stops the press before the editor body
  sees it, and the two controls act on the window (`open_image_viewer`, `toggle_image_source_pin`)
  rather than on the row.
- The pin is a `(document, block)` pair, so an edit above the pinned line moves the pin to a different
  line. It is a transient reading aid, not a document property, and it is dropped on a document
  change.
