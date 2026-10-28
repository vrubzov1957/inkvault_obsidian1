# ADR-0208: A caret is a quad in every field, and the field splits its own text around it

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

ADR-0177 established the rule: a caret annotates a position and may not occupy layout space. The two
find fields were converted in iteration 94, and the note's own text run in iteration 98. Two surfaces
were left behind, and both painted the `▏` glyph: the Cmd+P palette and the create-protected-vault
wizard. The reader reported the symptom on the palette — the characters after the caret shifting by a
couple of pixels as they typed — which is exactly what a glyph caret does: it has an advance width,
so the layout gives that width to the run after it, and an ink width of its own (one eighth of the
em), which lands on the first pixels of the glyph that follows.

The wizard had a second, larger version of the same problem: it painted no caret at all.

## Decision

One helper, `caret_slot(visible, height)`, in `chrome_helpers.rs`: a zero-width `flex_none()` box
whose bar is an absolutely positioned one-pixel `div` at its left edge. It is emitted whether or not
the caret is visible, so the blink changes a colour and nothing else. Every single-line field in the
window calls it — the palette, the sidebar/global search, the filter fields, the vault switcher, the
find bar, the settings font filter and the wizard's three lines — and the height is the field's own
text height, passed by the caller.

The wizard's `create_field_line` now takes the run **split around the caret** (`before`, `after`, and
whether `after` is the placeholder) instead of one string, and paints `before`, the slot, `after`.
That split is the shape every other single-line field already had; the wizard was the last field
painting one run.

The caret's position inside a masked line is measured in characters, but the renderer needs a byte
offset into what it draws: `caret_byte_in_run` maps the caret through `chars()` and then converts
that count back to bytes through `MASKED_GLYPH`, so an astral character is four UTF-8 bytes in the
text and one `•` (three bytes, and one caret position) in the mask. **Corrected 2026-10-28:** this
paragraph originally called the answer a character count, which is what panicked the password line
when the run was sliced with it — ADR-0213.

## Consequences

No field in the window paints a caret glyph, so no field can shift its own text by a pixel. The rule
is one helper and one call shape, so a new field either uses it or fails the audit.

The wizard's caret blinks on the window's own timer (`restart_create_caret_blink`), reset to solid on
every edit, caret move and line change, and the loop retires itself when the wizard closes. The
landing screen has no event pump of its own, so the field owns its timer — the shape the Settings font
filter already used.

Pinned by the audit guard *Iteration 101 a caret is a zero-width quad in every field and no field
paints a caret glyph*.
