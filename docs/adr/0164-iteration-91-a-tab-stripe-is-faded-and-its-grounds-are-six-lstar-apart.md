# ADR-0164: Iteration 91 — a tab's stripe is faded, and the tab grounds are six points of L* apart

- Status: Accepted
- Date: 2026-10-21
- Supersedes: the stripe clause of ADR-0153 ("the colour of a tab's label stripe: the swatch itself,
  at full opacity", two pixels) and the tab-ground contract's 4/255 channel floor
- Supplements: ADR-0131 (the tab bar's roles), ADR-0088 (a tab's colour is the reader's own)

## Context

The reader, on the delivered iteration: the contrast between an inactive and an active tab is
insufficient (tested on Horizon Dark — "the active tab is too dark"), and the colour stripe should
be faded again — more transparent on inactive tabs, less on the active one but still visibly
stronger, applied to the **line** rather than the ground, and a little thinner. "Мы немного
обозначаем, чтобы быстро человек мог найти, но не акцентируем внимания."

Two measures were wrong. The stripe was the raw swatch: a 2 px full-opacity line is a mark that
competes with the label rather than a cue. And the ground contract's floor was a *channel*
difference — 4/255 — which is the wrong measure on a dark ground: Horizon Dark's pair cleared it at
10/255 while reading as two shades of black, because near the bottom of the range the eye needs a
larger relative step than a channel delta describes.

## Decision

**The stripe is a faded swatch composited into the tab's own ground, and the ground contract is
perceptual.**

- `TAB_LABEL_STRIPE_WIDTH` is `1.5` — a hairline that reads as a colour without reading as a border.
- `tab_label_stripe(color, active)` blends the swatch over `tab_ground(active)` at
  `TAB_LABEL_STRIPE_ALPHA` (0.28) on an inactive tab and `TAB_LABEL_STRIPE_ALPHA_ACTIVE` (0.62) on
  the active one; `vertical_tab_label_stripe` does the same over the sidebar grounds, which the
  shared full-opacity version never had to distinguish. The result is an **opaque** colour: the fade
  is decided here, where both grounds are known, and cannot depend on what the compositor happens
  to have behind the line. The line stays a line — the ground itself is untouched.
- The tab-ground contract's third clause is now a floor of **six points of CIE L*** (with 0.15 of
  8-bit rounding slack), computed on linearized channels. L* is compressive in exactly the way the
  eye is, so one number works for a near-black palette and for a white one. The first clause — the
  active tab is the editor's ground — and the second — the inactive is darker — are unchanged.
- Every bundled variant's `tab.inactive_background` was moved to that floor by scaling its linear
  channels (hue preserved), not by picking new literals; the two emergency palettes in
  `theme::model` moved with their bundled twins. Horizon Dark: `#16161C` → `#111117`.

## Consequences

- A labelled inactive tab still differs from an unlabelled one in its ground by nothing — the
  statement "no colour change while inactive" survives, because the fade lives in the line.
- The contract is pinned by `every_built_in_variant_keeps_the_tab_ground_contract` (which now
  computes L*) and the stripe by
  `a_tab_ground_answers_only_the_active_flag_and_the_label_is_a_faded_stripe` and
  `a_tab_ground_is_the_theme_surface_and_the_label_is_a_faded_stripe`.
- A future palette that misses the floor fails the gate with its own numbers in the message, which
  is the honest way to tell a porter what "distinct" means here.
