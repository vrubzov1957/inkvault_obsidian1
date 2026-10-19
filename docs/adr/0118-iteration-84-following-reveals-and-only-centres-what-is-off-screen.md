# ADR-0118 — Iteration 84: following the active file reveals, and only centres what is off screen

**Status:** accepted

**Supersedes:** the unconditional centring armed by `request_sidebar_reveal_for_active_file`, and the
`pending_sidebar_reveal_center: bool` field that expressed it.

---

## Context

The reader:

> following the active file in the tree/search list strictly centres on every activation; it should
> centre only when the row is outside the viewport (usually when switching tabs/history, not on a
> direct click).

The list was moved under the reader's cursor on every activation, including the one they had just
performed by clicking the row. Centring is the right answer for a row that arrived from somewhere
else — a tab switch, back/forward, a jump — and the wrong answer for a row the reader is looking at.

The decision needs geometry, which exists only while the list is painted. So it cannot be made where
the reveal is queued.

## Decision

**D1 — the strategy travels, not a boolean.** `SidebarReveal { file_id, strategy }` with
`RevealStrategy::{CentreIfOffscreen, Centre}`. The old pair — `Option<FileId>` plus
`pending_sidebar_reveal_center: bool` — was a pair that could disagree: an id with `false` and an id
with `true` are two different behaviours for the same queue slot, and clearing one without the other
was representable. One value cannot be half-set.

**D2 — `CentreIfOffscreen` is the default for anything that follows.** Both the follow-the-file path
and the toolbar's "reveal active file" pass it. A row already fully inside the viewport is not moved
at all.

**D3 — `Centre` is reserved for a row the app just created.** Creating a note is a gesture whose
point is "look, this row exists"; if the new note lands in a collapsed-looking corner of a long tree,
centring it is the whole message.

**D4 — visibility is read from the last painted layout.** `fixed_row_list_item_is_visible` compares
`bounds_for_item(index)` against `viewport_bounds()` with half a pixel of slack. A row outside the
materialised window has no bounds and is therefore not visible — the right answer for a row far
outside the overdraw, and the case that most needs revealing. The answer is one frame old; that is
the right age for a question about where the list already is, and the alternative (measuring during
prepaint) would require borrowing `ListState` re-entrantly, which it forbids.

**D5 — the read happens before the list element is built.** `viewport_bounds()` is already read at
that point in the tree's render, so the visibility check adds no new borrow window.

## Alternatives considered

* **Decide at queue time from the previous frame's geometry.** Rejected: the queue is filled during
  event handling, where no layout exists, and a stale answer there would centre a row that is about to
  become visible.
* **Always reveal with the minimum scroll (`scroll_to_reveal_item`).** Rejected: it never centres, so
  a row that arrives from a tab switch appears at the very edge — technically visible, practically
  unreadable.
* **A "recently clicked" flag.** Rejected: it infers intent from a proxy. Whether the row is on screen
  is the fact the reader is describing.

## Consequences

* A click on a visible row no longer moves the list.
* A tab switch, history jump or reveal from elsewhere still centres.
* The reveal queue has one field, and every construction site states its strategy.
