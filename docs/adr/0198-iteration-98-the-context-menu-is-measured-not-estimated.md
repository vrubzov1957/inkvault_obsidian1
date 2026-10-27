# ADR-0198: Iteration 98 — the context menu is measured, not estimated

- Status: Accepted
- Date: 2026-10-27

## Context

The reader photographed a file-tree context menu whose last row was cut off by the bottom of the
window: no margin below it, and one row half-painted outside the frame.

The panel was positioned by clamping a click position against the viewport with a **hand-written
height per menu arm**:

```rust
let estimated_height = match &menu.target {
    ContextMenuTarget::Editor => (142.0 + spelling_block_height(&menu)) * zoom,
    ContextMenuTarget::Document => 340.0 * zoom,
    ContextMenuTarget::Tree(_, _) => 332.0 * zoom,
    ContextMenuTarget::SidebarSort(_) => 276.0 * zoom,
    ContextMenuTarget::Tab(_) => 220.0 * zoom,
};
let max_top = (f32::from(viewport.height) - estimated_height - edge).max(edge);
let top = desired_top.clamp(edge, max_top);
```

The tree arm's constant was 332 px. In the same iteration that menu gained two rows and a separator
(item 2: **Insert into current file**, **Copy relative path**), so it now needs about 400 — and the
clamp, believing the old number, left the panel's bottom 68 px below the window edge. Nothing failed
and no test could see it: a constant beside a row count is only ever as true as the last person to
count.

## Decision

**The menu is measured, and the measurement decides where it goes.**

- The panel is a child of gpui's `anchored()` element, positioned at the click (`position(menu.position)`),
  which measures its child during prepaint and then either keeps it inside the window or switches the
  anchor corner so it opens upward — the behaviour of a native menu.
- The document menu keeps its own anchor: `Corner::TopRight` at the top bar's bottom edge, because the
  ellipsis lives at the end of the bar and a left-anchored menu would run off the window.
- The per-arm estimates, `spelling_block_height` and `CONTEXT_MENU_SEPARATOR_HEIGHT` are **deleted**.
  They existed only to feed the estimate; leaving them would be a rule with no consumer, and a future
  reader would reasonably wire them back up.
- One case no placement rule can fix — a panel taller than the window — is capped at the viewport
  height and scrolls, so the last row stays reachable instead of being painted outside the frame.

## Consequences

- A row added to any menu arm is inside the measured panel by construction, so it cannot push the
  panel past the edge. The class of defect is gone, not the instance.
- The menu opens **upward** when there is no room below, which keeps the row the reader right-clicked
  visible. It also means the panel's height can change the *side* it appears on but never its
  visibility.
- Two older guards (iteration 25 and 26) pinned the clamp expressions; they now pin the measurement
  and the document anchor. Iteration 50's and 55's guards pinned the estimate and the spelling-block
  formula; they now pin the absence of an estimate in the menu and the presence of the dictionary row,
  which is what those guards were about.
- The menu can no longer be positioned by arithmetic on its contents. A future surface that wants the
  same guarantee should ask `anchored()`, not copy a number.
