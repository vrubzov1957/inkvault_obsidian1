# ADR-0170: Iteration 93 — a lock states a property, so it is not the accent

- Status: Accepted
- Date: 2026-10-22
- Supersedes: the accent clause of ADR-0078 / the iteration-64 correction, which made
  `locked_icon_color()` answer `ACCENT`.

## Context

The padlock on a locked tab (and the one in the tab overflow) was drawn in the theme accent. The
accent is this shell's mark for *"this is the live/primary one of these"* — the active tab's control,
the primary button, the editor focus ring. A lock says nothing of the kind: a locked tab is a tab the
reader froze, and it can sit in the middle of a row of ordinary tabs.

In the InkVault themes the accent is also a strong hue (pink `#ff82b2` dark / `#b72c6d` light), so a
12 px glyph in it read as an error or a link, and it was the most saturated thing on the strip after
iteration 91's tab-colour fix deliberately demoted everything else. The reader asked for it to join
the other grey icons.

## Decision

**The padlock takes the muted icon role, and the accent means activation only.**

- `ui::shell::locked_icon_color()` returns `Hsla::from(ICON_MUTED.rgba())`. One helper feeds every
  padlock, so a future surface cannot pick up a stale accent by accident.
- `source-audit.sh` pins the one carrier: every padlock asks the helper, the helper answers the muted
  icon role, and the padlock never takes the read-only wash either (a wash over a 12 px glyph is a
  muddy grey — that clause of ADR-0078 is unchanged).
- The tab ground, the fade and the stripe are untouched (ADR-0153): the lock is a glyph on a ground
  that already states *where* the tab is; the lock states *what has been done to it*.

## Consequences

- Every padlock in the tab strip is grey, at the same strength as the other secondary glyphs.
- A reader who relied on the accent as "which tabs are locked" now reads the lock from the shape. The
  state is still told at a glance — the glyph is present or absent — but it no longer competes for
  colour.
- Adding a padlock anywhere else means asking the helper, not choosing a colour; the audit guard is
  what makes that true rather than merely intended.
