# ADR-0106 — Iteration 81 third: a correction underline is its own theme role, and every family ships both appearances

**Status:** accepted

**Supersedes:** the implicit rule that a corrected word is underlined in the theme's `link` colour,
pinned by the assertion in `an_applied_correction_is_underlined_in_the_link_colour` (the test is renamed
and restated by this ADR, not deleted).

---

## Context

The reader, on Horizon:

> "в теме Horizon подчёркивание исправления красное — выглядит как ошибка"
> "и нет светлого варианта Horizon, хотя `horizon-light.json` лежит в репозитории"

`editor_block.rs` underlined a word the autocorrect had changed with `LINK`. In most themes `link` is a
blue, and the mark read as "this is a link" — wrong but harmless. In Horizon `link` is `#E95378`, a red,
so the same mark read as "this is an error", which is the opposite of what a correction means. The
colour was doing two jobs with one token.

Horizon also had one appearance. `horizon-light.json` sat in the repository root, unused, while the
theme family shipped a single dark variant.

## Decision

**D1 — the mark has a role.** `ThemeColorRole::CorrectionUnderline`, refinement key
`spelling.correction_underline`, `ThemeColors::spelling_correction_underline`, token
`CORRECTION_UNDERLINE`. `editor_block.rs` paints `Hsla::from(CORRECTION_UNDERLINE)`.

**D2 — the default is deliberately neutral.** `#A8B0BB` on the classic dark palette and `#7C8794` on the
light one: a grey that reads as an annotation rather than as a state, and is neither the link colour nor
the error colour. Every built-in variant states its own value; a variant that states none inherits the
neutral default and stays readable, which is what makes the role additive for third-party themes.

**D3 — the loader test states the rule for every variant.** `every_built_in_variant_states_its_own_correction_underline`
reads each family's `ThemeFamilySpec` for the token and asserts the resolved palette differs from `link`
and from `error` and is opaque. `the_horizon_family_ships_both_appearances` asserts Horizon contains
`("Horizon Dark", Dark)` and `("Horizon Bright", Light)`.

**D4 — `Horizon Bright` is a full light variant.** Background `#FDF0ED`, accent `#E84A72`, text
`#06060C`; `text.muted` and `icon.muted` are `#6E655F`, darkened from the source palette's `#7A716C`
because the first attempt measured 4.28:1 against `#FDF0ED` — below the 4.5:1 floor the loader enforces.
The ten syntax tokens come from the same source palette, so the light appearance is not a guess.

## Consequences

* A correction reads as an annotation in every theme, and Horizon stops reading as an error.
* `Horizon Bright` is selectable, meets the contrast floor, and states its own correction underline.
* Adding a role to `ThemeColors` is a breaking change for a third-party theme only in the sense that the
  new token is *missing*; the default answers, so no theme file has to be updated to keep working.
* The theme JSON files were rewritten with `indent=2`. The first attempt used `indent=4` and produced an
  800-line diff for eleven inserted keys; it was reverted and redone, because a diff that large hides
  the one line that matters.

## References

* `crates/app/src/theme/model.rs`, `mod.rs`, `loader.rs`; `crates/app/src/ui/shell.rs`;
  `crates/app/src/ui/editor_block.rs`.
* `crates/app/assets/themes/inkvault-horizon.json` — `Horizon Dark` and `Horizon Bright`.
* `docs/adr/0090-…`, `0091-…` — what the underline marks.
