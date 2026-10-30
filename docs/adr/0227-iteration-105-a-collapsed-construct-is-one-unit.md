# ADR-0227: A collapsed construct is one unit for every gesture, and a tag is markup

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 105, the reader's `<br>` follow-ups
- Amends: **ADR-0226** (iteration 105) — its point 4, "`Shift+Enter` writes `<br>`", and the
  consequences it drew from it. The gesture stays; what changes is what the four bytes of the tag
  *are* once they are in the source.

## Context

The reader pressed `Shift+Enter` in a table cell and the line break did not survive. Three separate
defects were stacked on top of each other, and each of them had to be named before any of them could
be fixed:

1. **The tag was corrected into something else.** The cell showed `точек<be>` — `br` had become
   `be`. The spelling engine read the two letters inside the tag as a word in prose and offered the
   obvious neighbour; the correction landed, and `<be>` is not a tag, so the break it stood for was
   gone. The tag was invisible until the correction made it visible, which is why the defect looked
   intermittent: the break was drawn correctly, and then quietly stopped being a break.
2. **A delete removed one byte of the tag.** With the tag drawn as a line break, the reader pressed
   `Backspace` next to it and got `<br` — visible, and three more presses to clear. Four source bytes
   were drawn as one glyph, and the key treated them as four glyphs.
3. **A click could not reach the second line.** A cell broken by `<br>` is two visual lines, and the
   pointer could not put the caret on the lower one: the whole cell registered **one** rectangle, so
   every click was answered by the first line's layout and landed at its end. The arrows could get
   there; the mouse could not.

The reader's summary of what they wanted, in their words: "либо переносы строки чтобы были, либо
же если очень сложно то хотя бы `<br>` этот подсвечивался иным цветом (цветом каким кодовый блок
вставленный у нас красится)" — real line breaks, or at least the tag drawn in another colour.

## Decision

**A construct that is drawn as one glyph is one unit for every gesture that can reach it, and a tag
is markup rather than prose.**

1. **A tag is not prose.** `markdown/non_prose.rs` gained `html_tag_span`: `<br>`, `<br/>`,
   `<br />`, `<BR>`, `</div>` and `<span class="x">` are excluded from the spelling engine, so the
   engine never offers a correction for the letters inside them. The rule is GFM's inline HTML,
   deliberately loose, and it refuses three things that look like tags: an autolink
   (`<https://example.com>` — answered by its own probe first), an e-mail autolink (`<user@x.y>` —
   the `@` fails the name test), and a comparison (`a < b` — no name after the `<`).
2. **A collapsed construct is deleted as a whole.** `table_keys::table_atomic_span` answers the
   source span of the construct the caret is touching: a `VisualRun::Replacement` (the `<br>` tag)
   or a hidden escape plus the glyph it protects (the `\|`, which the projection spells as a hidden
   backslash followed by a one-byte pipe run). `Backspace` and `Delete` remove that span in one
   guarded transaction — one press, one undo entry — and a caret *inside* the construct is answered
   in both directions, because a caret inside a tag is a state the next keystroke would split.
3. **A collapsed construct is stepped over as a whole.** `Left` and `Right` move the caret across
   the construct rather than into it. The same span answers both gestures, so the arrow and the
   delete can never disagree about where the construct is.
4. **The rule is the table's, not the run's.** `table_atomic_span` refuses a block that is not a
   rendered table row. A future replacement run elsewhere — a reading-mode soft break, a list bullet
   — must not silently inherit a deletion rule it was not designed for.
5. **The tag is drawn in the code colour where it is visible.** In the source view a table row's
   `<br>` is a `TextStyleId::Code` run, the same colour an inline code span gets, because the tag is
   a construct the reader put there to mean "line break" and not table chrome. The pipes around it
   stay muted: they *are* chrome.

## Consequences

- The tag is one unit in the model, in the key handler and in the source view, so the three
  behaviours cannot drift apart: the same span answers the delete, the arrow and the test.
- The rule is scoped to a rendered table row, so a `Replacement` run elsewhere in the projection is
  unaffected — the reading-mode soft break and the list bullet keep their ordinary editing.
- Three unit tests carry the rule: the `<br>` tag is taken whole in all four caret positions, the
  escaped pipe is taken whole, and prose is not a table and has no atomic construct.
- The spelling exclusion is a test too (`an_html_tag_is_non_prose`), because the defect it answers
  was invisible until a correction made it visible.

## Alternatives rejected

- **Let the spelling engine correct tags and repair the tag afterwards.** The engine's correction
  lands between the reader and the document, and a repair would have to recognise the four spellings
  of a broken tag — which is the same recognition the projection already does, done twice and
  asynchronously.
- **Draw the tag as text instead of a break.** The reader asked for a line break, and a tag drawn as
  text is a tag the reader has to read past on every line of every cell.
- **Make `Backspace` delete the whole cell.** Larger than the problem, and it would take the
  reader's text with it.
- **Leave the delete alone and only colour the tag.** It answers the second half of the reader's
  sentence, but the first half — "переносы строки чтобы были" — was the request, and the tag was
  never visible in the rendered table to begin with.
