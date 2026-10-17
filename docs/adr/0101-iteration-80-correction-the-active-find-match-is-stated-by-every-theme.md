# ADR-0101 — Iteration 80 correction: the active find match is stated by every theme

**Status:** accepted

**Supersedes:** nothing textual. ADR-0050 §7 created `ThemeColorRole::ActiveSearchMatchBackground`
and its doc says the split is deliberate: *"The two say different things: the plain colour says
'this text matches', the active one says 'and this is the one you are on'."* That split stands.
What this record corrects is the reach of the split: the role was created without a JSON token, so
no theme could state it, and the reader saw one rule for the plain match (the theme's own fill,
grey in Simplenote, amber in Horizon) and another for the active one (yellow in every theme).

---

## Context

The reader compared the two highlights directly: in the sidebar filters the match colour follows
the theme, but in the in-file find the active match is always yellow. The painter was not at fault —
`editor_block.rs` and the outlined match stroke both read `ACTIVE_SEARCH_MATCH_BG`, which resolves
through `ThemeColorRole::ActiveSearchMatchBackground`. The break was one line up: `apply_refinement`
had an `apply!(search_match_background, "search.match_background")` and no counterpart for the
active role, so a theme JSON had no key that could reach it, and every variant fell back to the
built-in palettes' yellow (`0xC9A12B` dark, `0xF5B942E6` light). ADR-0050 §7 had added the role to
the model and to both palettes, but not to the refinement map — the same "computed in one place,
read from another" shape this project keeps finding, here with the *write* side missing instead of
the read side lagging.

## Decision

**The active match is a colour every theme states.** `ThemeStyleRefinement` gains the field and
`apply_refinement` the mapping, under the token `search.active_match_background`, immediately after
its plain partner. Every built-in variant states it, in the hue its own plain match already wears,
stated stronger — the plain fill is translucent because a dense match set must not become a grid,
while the active one is the match the reader is asked to act on. Two constraints are pinned rather
than left to taste:

* **Not the plain match colour.** Collapsing the two brings back exactly the ambiguity ADR-0050 §7
  removed — the counter naming a match the eye could not pick out of its neighbours.
* **Not the selection and not the spoken band.** The active match, the writer's selection and the
  Read Aloud band are three different surfaces answering three different questions; one colour for
  two of them makes the editor lie about which one is showing.

The emergency fallback palette follows: `ThemeColors::classic_dark()` takes the active match from
the built-in yellow to the value the portable classic theme states, because the test that pins
"the fallback and the portable palette agree byte for byte" is the guarantee that a reader with no
loadable theme sees the same app as one with every theme — and that guarantee is worth more than
the old default colour.

## Consequences

* A theme that omits the token still resolves — the built-in default remains the fallback — but a
  built-in variant may not: the loader test reads the refinement spec, not the resolved palette,
  because a default that happens to differ would pass a palette-only check.
* The active match outline stroke (the find bar's outlined set) and the active match's text
  highlight take the same stated colour; there is still one role, not one per surface.
* The yellow the reader saw is gone from every shipped theme; a JSON theme that wants a yellow
  active match states it, as data, like every other colour in the file.
