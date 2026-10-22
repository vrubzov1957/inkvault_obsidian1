# ADR-0153: Iteration 91 — a tab's colour is a stripe, and its ground answers only the active flag

- Status: Accepted
- Date: 2026-10-21
- **Supersedes:** ADR-0131's colour-label bullet, quoted below; and ADR-0081's "a tab's ground may
  now carry the tab's own **colour label** as a tint".

> **A colour label is a tint of its own tab's ground.** The active tab's label tint lifts from the
> editor ground, the inactive's from the strip — so a labelled tab stays on the side of the contract
> its ground already put it on.

ADR-0139 restated the same arithmetic for the vertical list ("the same tint pair `tab_ground` uses,
`0.30` active, …"). Both are replaced; what they were protecting — a labelled tab staying on the
side of the ground contract its ground already put it on — is now true by construction, because the
ground no longer varies with the label at all.

## Context

The reader: "all tabs one colour by default, the theme's, the same as the strip they sit on; the
active one lighter. The per-tab colour should stop washing the whole tab and become a few-pixel
stripe along the top border, inside the tab — and it must not change the colour or the saturation
when the tab is inactive."

The tint did exactly what the reader is objecting to. A labelled inactive tab was
`BG_TAB_INACTIVE` blended 30 % toward its swatch, so on a strip of one colour the labelled tabs were
the *most saturated* things on it — the label read as a state, and a stronger one than "active". The
strip also painted `BG_EDITOR`, so the strip and the tabs were the same colour and the active tab was
distinguishable only by being a lifted chip, which is the Horizon inversion ADR-0131 had just undone.

## Decision

**The ground is a function of the active flag and of nothing else; the label is a stripe.**

- `tab_ground(active)` returns `BG_TAB_ACTIVE` (which every bundled family already sets to the
  editor's ground) or `BG_TAB_INACTIVE` (the strip's own ground, darker). No third input, no blend.
- The strip paints `BG_TAB_INACTIVE` — the "same colour as the tabs they sit on" the reader asked
  for. The active tab still stands on the editor, so ADR-0131's three rules hold unchanged.
- A tab's colour label is a `TAB_LABEL_STRIPE_WIDTH`-tall band inside the tab's top edge, painted
  over the ground at full strength (`tab_label_stripe` is `tree_label_color`, not a wash of it). It
  is an absolutely positioned child, so it costs no height: the tab's height is the strip's height.
- The vertical list does the same on its **inner right edge**, right of the close cross, with
  `vertical_tab_ground` returning the sidebar's two grounds (`BG_SIDEBAR` / `BG_SELECTED`).

## Consequences

- A labelled inactive tab is now **identical** to an unlabelled one in its ground, which is the
  "no change when inactive" the reader asked for, and the label is still there — as a line rather
  than a wash.
- `TAB_LABEL_TINT_ALPHA`, `TAB_LABEL_TINT_ALPHA_ACTIVE` and `tint_tab_ground` are deleted rather
  than left unused: a surviving helper is an invitation to blend again.
- No theme file changes. `every_built_in_variant_keeps_the_tab_ground_contract` (the loader's own
  test: active == the editor ground, inactive darker, at least 0.015 apart) still passes, and it is
  the reason the active tab can be told from the strip without a tint.
- Pinned by `a_tab_ground_answers_only_the_active_flag_and_the_label_is_a_stripe` and
  `a_vertical_tab_row_borrows_the_sidebar_grounds`, which assert the stripe is opaque and one to
  three pixels wide — a translucent stripe would be the wash again, and a wider one would be a band.
