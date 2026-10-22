# ADR-0172: Iteration 93 — the readable column is a layout constraint, not a measurement

- Status: Accepted
- Date: 2026-10-22
- Extends: ADR-0167 (the paint-time width reconciliation), which kept one frame of lag alive.

## Context

Iteration 92 cut the reflow lag from 180–555 ms to one frame by requesting a follow-up frame on a
paint-time width mismatch. The reader measured a residue: on *widening* (the sidebar hides, the field
gets wider) the text's position changed first and the column width corrected 30–50 ms later.

The cause was not the frame request. It was the number the rows were built from:
`readable_width = min(available, cap)` where `available` came from
`workspace.editor_list.viewport_bounds()` — the width measured in the *previous* frame. On a
widening that value is smaller than the container, so `content.max_w(px(readable_width))` clamped the
column to the old width, and only the next frame could measure the new one. On a narrowing the
too-wide block is clamped by the container itself, which is why narrowing never lagged.

## Decision

**The cap is a layout constraint; the measured number is only used where pixels are needed.**

- `EditorColumnWidths { resolved, cap }` carries both, so the two cannot be confused.
  `cap` is the typographic limit (`EDITOR_READABLE_COLUMNS` × ch) and is `None` when the reader has
  not limited the width; `resolved` is the measured `min(available, cap)` and feeds the layouts that
  are genuinely pixel arithmetic (table cell widths, the inline image's scale, the code strip's
  minimum).
- The block is `w_full()` capped by `cap`. Taffy resolves `min(available, cap)` inside the layout
  pass that is running, so a container that just grew is already obeyed by the text being prepared in
  that same frame. No measurement from a previous frame participates in this frame's geometry.
- The paint-time reconciliation canvas stays (ADR-0167): it is what lets the numeric layouts — table
  cells, the minimap's wrap model, the scrollbar extent — catch up in the follow-up frame.

## Consequences

- A widening reflows in the frame that first sees the wider container; there is no corrective frame
  for the text anymore. Narrowing is unchanged (it was already immediate).
- Table cell widths and the minimap's wrap columns may still be one frame behind on a width change;
  they are numbers, not the text wrap, and the reconciliation frame refreshes them.
- Probed on macOS with the debug bridge: after a window resize (900 → 1400) and a sidebar toggle,
  every sampled frame reported `painted_viewport_width == viewport_width`, and the settle was within
  the same sample (≤ 40 ms). The visual half of the claim — the glyphs following the container —
  cannot be measured on this host: the driver's screenshot path is Win32-only, and the state channel
  exposes the frame's *inputs*, not the painted column width.
- Pinned by the audit guard `line-number chrome never expands the authoritative readable editor
  width`, re-pinned to `EditorColumnWidths` and the `max_w(cap)` constraint.
