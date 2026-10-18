# ADR-0111 — Iteration 82 second: the reveal belongs to a hidden panel, and the overlay is its own scroll boundary

**Status:** accepted

**Supersedes:** the iteration-81 reading, pinned by the first attempt's own code, that a panel
*slides out* while it is enabled. It is the other way round: an enabled panel is an ordinary child of
the body row and does not move; a **hidden** panel reveals.

---

## Context

The reader, after the first floating-sidebar build:

> "сайдбары выезжают, когда включены — а должны, когда скрыты"
> "нет анимации выезда"
> "колесо над выехавшей панелью скроллит и текст заметки, и список панели"

Three corrections to one feature. The first inverted the trigger: the setting reads "enable floating
reveal when sidebars are hidden", so `floating_left` is
`floating_sidebars && !shell.sidebar_visible && !app.sidebar_visible` — a panel the reader asked to
see normally must never leave the layout.

## Decision

**D1 — the trigger is the hidden state, resolved.** The reveal asks the *effective* shell and the
live `sidebar_visible`, not the setting alone. The painted surface is the resolved surface: the
overlay belongs to the frame in which the panel is absent from the body row, never to the frame in
which a profile would prefer it absent.

**D2 — the offset is a tween, not a snap.** The panel's offset is driven by the frame pump with
`ease_out_quint`, from its own edge inward, and back out when the pointer leaves toward the content
or off the window's top or bottom edge. Leaving the window toward the *content* must not close it —
only leaving leftward does — because a reader who moves the pointer into the window to click a
reveal row is not leaving the panel.

**D3 — the overlay is a scroll boundary.** The revealed panel occludes and stops wheel propagation:
a wheel over the overlay moves the panel's list and nothing else. This is the same rule the find
panel and the right pane already followed; the floating reveal is now a third surface with the same
contract, and the invariant is in code (`on_scroll_wheel` + `stop_propagation` on the overlay), not
in a comment.

**D4 — the resize band owns the cursor only while it is painted.** Toggling a panel away (into a
floating overlay, into focus mode, behind a transform preview) while the pointer sat on the seam left
`ResizeLeftRight` requested for the rest of the session, because GPUI does not deliver a hover-out
for an element that stopped being painted. The band's two flags are now cleared whenever the band is
not painted this frame — asked once, before the tree is built, so the root's answer and the body
row's answer cannot disagree.
