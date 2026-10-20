# ADR-0139: Iteration 88 — the tab strip stands on the editor, and the vertical list stands on the sidebar

- Status: Accepted
- Date: 2026-10-20
- Supersedes: clauses 2 and 3 of ADR-0131

## Context

Iteration 87 stated a three-part tab contract (ADR-0131): the active tab is the editor's ground, the
strip differs from the editor, and the inactive tab is paler than the strip. That contract was
written around `tab_bar.background` because the strip painted it. The reader then asked for the
opposite arrangement on both axes:

- the **horizontal strip** should stand on the editor's own background, so the block of tabs reads as
  the top of the note, and an inactive tab should be **darker** than the active one — a shelf, not a
  lift;
- the **vertical list** in the right pane should stand on the sidebar's background, with a selected
  row in the lighter `BG_SELECTED` that every other sidebar list uses, not on the strip's ground.

The two requests are not a palette tweak. They change what the two surfaces *are*: the strip is part
of the note, and the vertical list is a sidebar list. Keeping the old bar-based clauses would make the
active tab invisible against the strip (clause 2 forbids the strip being the editor) and would make
the inactive tab lighter than the active one (clause 3).

## Decision

**The strip's ground is the editor's, and the inactive tab is a darker shelf under it.**

1. `render_tabbar` paints `BG_EDITOR` on the outer block and on the inner row of tabs.
   `BG_TAB_BAR` remains the top command bar's role and is not read by the strip.
2. The active tab remains `tab.active_background`, and every bundled variant states that value as
   `editor.background`.
3. The inactive tab remains `tab.inactive_background`, and every bundled **dark** variant now states
   the sidebar surface; the light variants already stated a value darker than their editor.

**The vertical list is a sidebar list.**

4. `render_vertical_tabs` paints `BG_SIDEBAR` for the list.
5. `vertical_tab_ground(active, colour)` returns `BG_SELECTED` for the active row and `BG_SIDEBAR`
   for an inactive one. A colour label is the same tint pair `tab_ground` uses (`0.30` active,
   `0.14` inactive), so a labelled tab reads as the same label in both orientations.
6. Hover refines an inactive row only; the selected row keeps its selected ground under the pointer.

**The theme contract is restated, not weakened.**

`every_built_in_variant_keeps_the_tab_ground_contract` now asserts, for every bundled variant:

1. `tab.active_background == editor.background`;
2. `luminance(tab.inactive_background) < luminance(tab.active_background)`;
3. the two grounds differ by at least 4/255 on some channel.

`tab_bar.background` is no longer part of this test. It is the top command bar's role, and Horizon
Bright's bar may read white without saying anything about the strip.

## Consequences

- The active tab and the strip are the same colour, so the active tab reads as the note continuing
  upward; the inactive tabs are the only darker shapes on the row.
- A dark family's inactive tab is the same colour as its sidebar, which is the surface the reader
  already reads as "beside the note".
- The vertical list no longer borrows the strip's surface. It joins the outline and the file tree in
  the selected-row vocabulary of the pane.
- ADR-0131's first clause survives; its second and third clauses are superseded by this record.
- `ThemeColors::classic_dark()` states `#181C20` for the inactive tab, matching the bundled Classic
  Dark family.
