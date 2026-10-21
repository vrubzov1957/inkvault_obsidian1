# ADR-0142: Iteration 89 second — every drag region is a leaf, built by one builder

- Status: Accepted
- Date: 2026-10-21

## Context

On Windows the window has no title bar (`WS_CAPTION` is absent in gpui 0.2.2), so every window owns
its own caption and its own blank space to move by. gpui answers `WM_NCHITTEST` from the control-area
hitboxes it collected during prepaint, in paint order, and the app-side callback consults the hitbox
under the mouse.

Two facts about that follow from the source:

1. **A drag region that contains a child answers for the child.** The parent's control area is hit
   before the child's, so a button under a drag region stops minimizing, maximizing and closing.
2. **An element with no children is the only shape that is safe by construction.**

The window had its drag regions spelled out in five places — the top bar's traffic-light pad, the
breadcrumb's two pads, the empty-breadcrumb placeholders, the landing/settings floating caption —
each one a small `div()` chain, each one free to grow a child, and none of them checked. The reader
reported that the window could not be moved by its header on Windows at all.

## Decision

**Every drag region is a leaf built by `caption.rs`, and only `caption.rs` may name a control area.**

- `drag_pad(id, width)` — a fixed-width pad, or `flex_1` when `width` is `0.0`, for the blank space
  beside the breadcrumb and the floating caption's move handle.
- `drag_fill(id, min_width)` — the blank bar an untitled window has where its name would be.
- `caption_button` keeps its parameterised area (`Min`/`Max`/`Close`); it is a button, and its
  `.child()` is its glyph.

`crates/app/src/ui/window/mod.rs` no longer contains `.window_control_area(` at all, so a new drag
region cannot appear outside the guarded file without failing a test.

## Consequences

- The rule is **checked, not documented**: `no_drag_region_wraps_a_child` scans `caption.rs`, finds
  every `WindowControlArea::Drag`, walks out to the function that builds it and fails if that
  function creates a child — and fails if `mod.rs` spells a control area again.
- Measured on the running Windows window (client 1118×561, foregrounded, cursor moved with
  `SetCursorPos`): the top bar's left pad and the breadcrumb's blank strip answer `HTCAPTION`, the
  caption band answers `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE` in three contiguous runs, and every
  control between them answers `HTCLIENT` — so the buttons in the same bar still receive their click.
- The landing/settings windows are movable for the first time: their floating caption's pad is the
  drag region in front of their buttons.
- The macOS traffic-light pad is the same builder, so the two platforms cannot drift into two
  spellings of one rule.
