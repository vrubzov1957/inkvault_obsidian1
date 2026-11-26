# ADR-0269: a context menu's owner keeps the hover ground

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 5)

## Context

Right-clicking a sidebar row, a tab, the document `⋯` control or the sidebar sort control opens an
overlay menu. The overlay occludes the pointer, so the underlying control's transient `hover` style
is gone in the very frame the menu appears. The reader sees a menu floating over an ordinary-looking
surface and has to remember which row it belongs to. `vault.selected_node` is deliberately not a
visual state (iteration 88's rule), so it cannot supply the missing highlight.

## Decision

**The owner paints the hover ground for as long as its menu is open.** `ContextMenuTarget` gains four
predicates (`owns_tree_row`, `owns_tab`, `owns_document_control`, `owns_sidebar_sort`), and
`ContextMenuState::target` exposes the target to the renders. Each owner surface reads its own
predicate once per frame and applies `.bg(BG_HOVER).text_color(TEXT)` when it owns the open menu. The
active tab and the active file keep their own selected ground: the owner ground is for the
non-active states where the transient hover used to be the only mark.

This uses the menu's **target**, not the pointer, so it is stable while the reader moves inside the
menu, and it disappears when the menu closes because the predicate is derived from the live menu
state.

## Alternatives

- **Keep the row hovered with a forced `on_hover` state.** Rejected: the overlay owns the pointer,
  and `on_hover` is not delivered through it. Forcing a hover flag would also paint rows the pointer
  has genuinely left.
- **Highlight the menu item under the pointer instead.** Rejected as the whole answer: the panel is
  measured and may flip above the pointer, so the row under the pointer is not knowable at render
  time, and the request is about the element the menu was invoked on.
- **Use `vault.selected_node`.** Rejected: that is a functional target for rename/delete, and
  iteration 88 explicitly kept it out of the paint.

## Consequences

- Tree and flat rows, vertical and horizontal tabs, the document control and the sidebar sort control
  all keep the same hover ground while their menu is open.
- The highlight is not a new selected state: closing the menu removes it, and clicking elsewhere
  does not leave it behind.
- No layout changes; the predicate is one `Option<&ContextMenuTarget>` read per render.
