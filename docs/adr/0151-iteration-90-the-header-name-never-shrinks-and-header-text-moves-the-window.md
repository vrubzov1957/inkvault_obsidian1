# ADR-0151: Iteration 90 — the header's name never shrinks, and its text moves the window

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0142

## Context

On Windows the header showed no note name at all, only a clipped fragment of the "modified" label,
and that fragment could not move the window. macOS was fine.

`render_document_breadcrumbs` builds `[path…][name][(modified)]`. The name and the path parts were
`min_w(0)` with the default shrink, the modified label was `flex_none`, and the trail itself was
`flex_none`. On Windows the row also carries the caption cluster (~138 px) and the two drag pads, so
the flex line was over-subscribed; every shrinkable item gave way and **the name squeezed to zero
first**, while the modified label kept its width. The reader's "only a clipped fragment is left" is
the arithmetic of that priority, and the fragment that survived was not a drag region because
ADR-0142's rule is about blank pads.

## Decision

**Identity is not negotiable, context is; and header text that is not a control is part of the
window handle.**

Layout priority inside the trail, in this order:

1. **name** — `flex_none`: it never shrinks, and it keeps its capped width when the bar is narrow;
2. **path parts** — shrink first, because they are context the reader can do without;
3. **modified label** — `flex_none` inside a shrinkable trail, so it is the last thing clipped.

The trail changes from `flex_none` to `flex_initial` (grow 0, shrink 1, basis auto), which makes it
the one child that can give way; the pads keep a zero basis, so the row is never clipped at both
ends.

For the drag half, `caption.rs` gains `drag_text`: a drag region whose only child is a label. ADR-0142
forbids a drag region around a **control**, because `WM_NCHITTEST` answers from the parent's control
area before the child's, so a button underneath stops answering. Text has no hitbox and no handler,
so a text drag region takes nothing away from anyone — which is also what a native title bar does
with its text. The `no_drag_region_wraps_a_child` guard now names this as the single exception and
pins it to exactly one child.

## Consequences

- The note's name is visible on a narrow Windows header, and the modified time is what gets clipped.
- The visible fragment of the header moves the window, while the file name keeps its double-click to
  rename.
- A second text-bearing drag builder cannot appear quietly: the guard counts them.
