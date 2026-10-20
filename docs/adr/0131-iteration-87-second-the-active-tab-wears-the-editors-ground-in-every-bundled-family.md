# ADR-0131: Iteration 87 second — the active tab wears the editor's ground, and the strip states it in every bundled family

- Status: Accepted
- Date: 2026-10-20

## Context

The reader: an inactive tab reads as *more* than the active one — in Horizon the active tab is a
raised chip while the inactive one is the colour of the note itself, which is backwards from every
other bundled family.

Measured across the bundled palettes (`theme/loader.rs`, iteration 87 item 5), every family except
Horizon states one contract, and it is the contract the palettes were designed around (iteration 73's
comment in `theme/model.rs`):

1. **The active tab is the editor's own background.** The note continues into its tab — that is what
   makes the active tab read as *here* rather than as a chip.
2. **The strip's ground differs from the editor's.** Otherwise rule 1 makes the active tab
   invisible.
3. **The inactive tab is paler than the strip and distinct from the active tab.** A lift off the bar,
   never the more prominent of the two.

Horizon inverted all three: its bar was `#1C1E26`, the same colour as its editor, so the theme
author had put the editor ground on the *inactive* tab (`#1C1E26`) and a lifted chip on the *active*
one (`#232530`). Nothing in the code said which role means what, so a ported theme could assign them
the other way round — and did.

## Decision

**The contract is the rule, and every bundled variant must satisfy it — including a restated
Horizon.** Horizon Dark's strip becomes bar `#232530`, active `#1C1E26` (the editor's own ground),
inactive `#282A35`; Horizon Bright follows the same shape. No code changes: `tab_ground` already
painted what the palette said, and the palette was the thing that was wrong.

- **The 4/255 floor is the smallest difference that is not a rounding artefact.** Catppuccin Mocha's
  bar and editor are only nine units apart, so any larger floor would be a rule no faithful port of
  that palette could satisfy — a contract that excludes a bundled family is not a contract.
- **A colour label is a tint of its own tab's ground.** The active tab's label tint lifts from the
  editor ground, the inactive's from the strip — so a labelled tab stays on the side of the contract
  its ground already put it on.
- **The contract is pinned for all bundled variants** (`every_built_in_variant_keeps_the_tab_ground_contract`),
  so a new family cannot ship the inversion again.
- **The vertical tab list stands on the strip's ground** (`BG_TAB`), not the sidebar's: the contract
  is stated about the strip, and a second surface for the same rows would be a fourth ground the
  contract says nothing about.
