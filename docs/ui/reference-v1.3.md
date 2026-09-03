# UI reference reconciliation — bootstrap v1.3

Authority for this visual pass is the supplied `docs/ui/ink-ref.png`; `docs/ui/boot-screen3-before-v1.3.png` records the last native screenshot before these UI changes.

## What was visibly wrong in the native screenshot

- the platform titlebar occupied a separate strip above application chrome;
- the sidebar had only a thin header and did not reproduce the reference's activity-rail + tree-toolbar + footer composition;
- note labels exposed `.md`, unlike the reference;
- the editor had no second toolbar/breadcrumb row;
- the text column was effectively unbounded horizontally, so long paragraphs escaped the readable measure;
- the editor was one full-document scroll container and the 32 ms housekeeping timer forced a repaint every tick;
- reference pink/blue syntax accents and surface values were materially different;
- there was no immediate visible feedback when a toolbar action failed to route.

## v1.4 layout contract

The reference window proportions map closely to the bootstrap's 1380×860 logical workspace:

- integrated title/tab strip: **48 px**;
- activity rail: **48 px**;
- file tree: **360 px**;
- rail + tree: **408 / 1380 = 29.6%** of window width, matching the supplied reference proportion;
- editor breadcrumb toolbar: **40 px**;
- bottom status strip: **24 px**;
- Markdown readable column: **max 800 px**, centered in the editor pane;
- normal Markdown: soft wrap at the readable column;
- fenced code: non-wrapping rows in a darker block surface;
- titlebar traffic lights: GPUI native macOS controls positioned at `(16, 16)` over custom chrome.

The app intentionally keeps native traffic-light controls. It removes the separate default titlebar by using GPUI `TitlebarOptions { appears_transparent: true, ... }` and marks the custom top strip as a native drag control area.

## Reference colors sampled from `ink-ref.png`

- editor: `#1c2127`;
- rail/tree: `#181c20`;
- tab/code surface: `#282c34`;
- selected tree row: `#272b2f`;
- primary document text: `#dadada`;
- chrome text: `#bfc6cf`;
- pink accent: `#ff82b2`;
- blue accent: `#2f80f2`;
- code text: `#e5c07b`;
- separator: `#35393f`.

These are centralized in `crates/app/src/ui/shell.rs`; domain code must not know them.

## Interaction changes tied to the visual pass

Visible New Note/New Folder controls no longer route a synthetic action through the currently focused GPUI node. Their click handlers call the create command flow directly and show an immediate transient notice. The same pattern is used for visible Open Vault/Search/sidebar-toggle controls. Placeholder controls intentionally show a short `not implemented` notice instead of silently doing nothing.

## Scroll behavior

The old editor used `overflow_y_scroll()` around all rendered line elements and the event pump called `cx.notify()` unconditionally every 32 ms. v1.4 uses a variable-height GPUI `ListState`/`list`; normal scroll is handled by the list primitive and the housekeeping poll repaints only when it actually consumed/changed state. Soft-wrapped rows are measured as variable-height list items.

This removes the known artificial 31 Hz redraw source. A native macOS recording is still required to claim that perceived scrolling now matches the reference on the target machine.

## Verification boundary

No screenshot of v1.4 can be produced in the current Linux sandbox because the Rust/GPUI toolchain and macOS compositor are unavailable. Therefore this document records implementation intent and measured reference tokens, **not pixel-parity proof**. The next native run should capture the same vault/window size and compare it side-by-side with `ink-ref.png`; any remaining geometry tuning should stay within the UI token files and must not alter the core architecture.
