# ADR-0249: A picture is caret-independent, and its source is the `</>` control's

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 2c (follows [ADR-0190](0190-iteration-97-an-image-row-keeps-its-picture.md))
- Supersedes: ADR-0190, "The projection is unchanged. A caret on the line still yields the source
  text, because the line has to be editable, and the image run genuinely is not there any more." —
  and with it the `lone_embedded_image` re-derivation that existed to survive that state.

## Context

ADR-0190 left the projection alone: a caret on a picture row turned its `VisualRun::Image` back into
the line's Markdown, and the renderer re-derived the picture from the line (`lone_embedded_image`) so
it could draw it under the source text. A `data:` payload was the one exception — it stayed an
`Image` run while the caret was on it, because revealing a multi-megabyte base64 string puts it
through projection, preparation and shaping on every frame.

The reader then reported the frame rate: on
`/Users/user/Desktop/1212/Без названия 2.md` (2 180 395 bytes, 8 lines, image lines of 200 479,
17 976 and 1 961 863 bytes) the editor fell **below 10 fps — but only while the caret was on the
picture's line or on the blank line next to it**. Moving the caret one row away restored the frame
rate.

The cost was not the projection. It was the **cache key**:
`inline_reveal_spans_at(source, reveal_line, cursor)` runs on **every frame, before the cache is
consulted**, and it stepped one character at a time along the caret's line, calling
`construct_end_at` at every byte. On a line that is 1.9 MB of base64 that is ~2 000 000 calls per
frame, each of which may itself scan the rest of the line. The key is what decides whether the
`DisplayMap` has to be rebuilt, so it is the one thing that must never be proportional to the
document.

Two properties of that key were wrong, and only one of them was about speed:

1. **It walked the payload.** The scan was per-character and unbounded, so a base64 line cost the
   same whether or not anything was revealed.
2. **It contained images at all.** Because the projection revealed an image under the caret, moving
   the caret onto a picture row invalidated the whole projection — the expensive path was reachable
   by a single arrow-key press, and the row then genuinely had to be reprojected with its payload as
   text.

The reader also restated the design they wanted, which is the one the architecture was originally
built for and which new Obsidian also has: *"изображения не должны сами раскрываться при подведении
каретки … раскрывается исходный код-ссылка-base64 только при нажатии иконки кода на изображении (если
не режим исходного кода — но когда режим полного исходного кода, то у нас не рендерится картинка и
лишь код видим оригинальный)"*.

## Decision

**A picture never reveals its Markdown because of the caret. The `</>` control is the only way to
its source, and reading the document as source is the one mode that shows the bytes.**

- The projection collapses **every** image to one `VisualRun::Image` in live preview, whatever the
  caret is doing — not only a `data:` one. `ImageReveal` (renamed from `DataImageReveal`) now has a
  single meaning: `Collapsed` for live preview, `Revealed` for `project_line_as_source`.
- `inline_reveal_spans_at` never emits an image span. `construct_is_caret_independent` names the
  rule, so the key is unchanged by a caret crossing a picture and the projection is not invalidated.
- The key's scan is **bounded by the line's markup, not by its payload**:
  - `next_construct_opener` jumps to the next byte that can begin a construct (nine of them), so
    plain text and the base64 alphabet are skipped in one scan instead of one call per character;
  - `construct_body_is_opaque` names the constructs whose bodies the projection emits as one run (a
    link's target, an image's payload, a code span, a wikilink, a formula, an escape), and a caret
    inside one ends the scan — nothing inside can be revealed on its own, and nothing after it can
    contain a caret that is inside it;
  - `construct_end_at` is therefore called **once per construct on the line**, not once per byte.
- The renderer loses the `lone_embedded_image` fallback, the `revealed_image` flag and the
  `picture_below` path: the row always has its picture from the run, and the pinned strip is drawn
  in flow **above** it. `display_map::builder::lone_embedded_image` and `LoneEmbeddedImage` are
  deleted — a second answer to "is this line one picture?" would drift from the projection the first
  time either side changed.
- `show_source` renders no picture at all: `project_line_as_source` reveals the image construct as
  ordinary text, so the row has no `VisualRun::Image` and `PreparedBlock::image` is `None`.

## Consequences

- The frame rate on the reader's note no longer depends on where the caret is: the key costs two
  linear scans of the caret's line (finding the construct's `](` and its `)`), once per frame,
  instead of two million calls.
- Clicking a picture keeps the picture, shows no code, and does not reproject the document. `</>`
  shows the source strip and keeps the picture below it — the layout ADR-0190 asked for, now reached
  without a caret.
- **Editing an image's Markdown now requires source mode.** The pinned strip is a read-only
  quotation (truncated at 8 KB), and the caret no longer turns the line into text, so there is no
  caret position from which `![alt](target)` is editable in live preview. That is the price of never
  shaping a payload: full source mode (`</>` in the header) is the editing surface for a picture, and
  it is one press away. Recorded as a limitation in the iteration report.
- A caret inside a picture construct still has a visible position: the row paints its own caret at
  one of the picture's two edges (ADR-0246), and the pointer divides the picture at its middle.
- The projection key is now *smaller* than before: an image contributes nothing, so a note whose
  lines are mostly pictures has a nearly empty key.

## Alternatives considered

- **Keep the caret reveal for short (file) images and collapse only `data:` ones.** The cheapest
  change, and it fails the reader's rule twice: clicking a photograph would still replace it with
  `![](photo.png)`, and the key would still contain an image, so the expensive path would still be
  reachable by one arrow key on any note.
- **Keep `lone_embedded_image` for the revealed state and only fix the key's scan.** The scan fix
  alone restores the frame rate, and leaves two answers to "is this line a picture" that must agree
  forever — the drift ADR-0190 itself worried about.
- **Make the pinned strip editable instead of read-only.** It would need to be a real text row over
  the same source range, which is a second editable projection of a line the projection already
  projects — and the first time the two disagreed the reader would type into a copy.
- **Cache the key by `(revision, cursor line)`.** It would hide the cost rather than remove it, and
  a cache that is consulted *after* the work it caches is not a cache. The scan is now cheap enough
  that there is nothing to hide.
