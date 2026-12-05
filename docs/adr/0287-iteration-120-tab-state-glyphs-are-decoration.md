# ADR-0287: iteration 120 — tab state glyphs are decoration inside the click target

**Status:** accepted · **Date:** 2026-12-06

## Context

The horizontal tab painted its speaker and padlock as siblings of the label's `select` div. Only
`select` carried the activation click, so the strip between the label and the close button looked
like the tab but was inert: left-clicking a speaker or padlock did not activate the tab. The glyph is
a state marker, not a control, so it must not create a dead patch in an otherwise clickable tab.

The vertical tab list already binds activation on the whole row; its glyphs are inside that row and
therefore behave correctly.

## Decision

Paint the horizontal tab's speaker and padlock **inside** the label's `select` container, after the
flexible label child. The visible order stays `[name] [speaker] [padlock] [×]`, but the first three
parts now share one hit target, one cursor, one left-click activation, one double-click lock gesture
and one right-click context menu. The close button remains a separate control at the trailing edge.

## Consequences

- Clicking a speaker or padlock on a tab activates that tab exactly as clicking the name or empty tab
  surface does.
- Right-click on those glyphs opens the tab's menu; double-click still toggles the lock through the
  row handler.
- The glyphs cannot grow independent hover or click behaviour by accident: they have no hitbox of
  their own, and a future control placed there would have to be a deliberate sibling with its own
  handler.
- Narrow tabs still clip the name before the state glyphs, because the glyphs are the trailing
  non-shrinking children of the same flex container.
