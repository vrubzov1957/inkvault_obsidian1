# ADR-0177: Iteration 94 — a caret annotates a position and may not occupy layout space

- Status: Accepted
- Date: 2026-10-23

## Context

ADR-0052 §5 fixed half of this problem: the find field's caret element used to be rendered only while
the blink phase was on, so the placeholder after it was displaced twice a second. The slot was made
permanent and keyed off `focused` rather than off `show_caret`, under the rule *a blink may change a
colour and nothing else*.

The other half was left standing: the slot had a **width in flow** (`w(rems(1.0 / 16.0))`), so the run
after the caret was always one pixel right of where the glyph positions said it should be, and the
whole tail stepped sideways as the caret crossed a glyph. The audit guard pinned that width, which is
how a defect becomes a contract: the guard's message said "the caret slot is present whether or not
the blink is on" while its assertion required a fixed-width box.

Every other single-line field in the app — the sidebar name filters, the rename field, the search
palette, the settings text field — paints its bar inside a **zero-width** box with `.absolute()`. The
two find fields were the only pair that took layout space.

## Decision

**A caret is an annotation on a position. It occupies no layout space, in every single-line field.**

- The slot is `.w(px(0.0))` and the bar is painted `.absolute()` inside it, so the caret's presence,
  width and colour cannot move a glyph.
- The rule is stated once, for the whole class of fields, rather than as a find-bar special case.
- The guard that pinned the old width is **re-pinned to the opposite**: it now fails if a fixed-width
  slot replaces the zero-width one, and it pins the ordering — the slot precedes the placeholder and
  the tail run.

## Consequences

- Typing, moving the caret and selecting in the find fields no longer move the text. The tail run
  stays exactly where the shaping put it.
- A caret that needs a visible width must paint it, never reserve it. A future field that "just needs
  one pixel of room" is now the thing the guard refuses.
- The old guard's message and its assertion disagreed for forty iterations because the message
  described the *intent* and the assertion described the *implementation*. The replacement pins the
  implementation that the intent requires, and says in its own comment why the previous shape was the
  defect rather than the contract.
