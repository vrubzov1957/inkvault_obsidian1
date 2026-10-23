# ADR-0185: Iteration 95 — Horizon Bright's chrome is white, its blocks are neutral, and the accent carries the colour

- Status: Accepted
- Date: 2026-10-24
- Amends: ADR-0081 (Horizon Bright keeps its chrome white)

## Context

Horizon Bright shipped with a warm cast over most of its surfaces: `#FDFAF9` for a raised panel,
`#F5ECE9` for the code-block ground, `#F7EDEA` for the tab shelf. Individually each is a barely-warm
white. Together, on a page of notes, they read as "slightly orange" — the reader's words — in a
theme whose *point* is that the accent is the only colour on screen.

ADR-0081 already said the chrome reads white and the accent carries the colour. It pinned four roles
(`background`, `sidebar.background`, `tab_bar.background`, `editor.background`) to `#FFFFFFFF` and left
the rest. The four it pinned were not the problem; the surfaces around them were.

The dark variant (Horizon Dark) is not part of this: it is already adapted, and the reader asked for it
to be left alone.

## Decision

**Every Horizon Bright surface is neutral, and the accent and the heading colours keep the family's
hue.**

The replacement is a property rather than a list, so it is reviewable and testable:

| Surface role | Was | Is | Rule |
|---|---|---|---|
| `background`, `sidebar.background`, `tab_bar.background`, `editor.background` | `#FFFFFFFF` | `#FFFFFFFF` | pinned by ADR-0081, unchanged |
| `surface.background` | `#FDFAF9` | `#FAFAFB` | raised ground, neutral |
| `editor.code_block.background` | `#FCF7F5` | `#F7F7F8` | a block is white-adjacent, not cream |
| `minimap.code_block.background` | `#F3E9E6` | `#ECECEF` | follows the block |
| `element.hover` | `#F7EDEA` | `#F4F4F6` | |
| `element.selected` | `#F3E4E0` | `#ECECEF` | |
| `border` | `#E9DEDA` | `#E3E3E7` | a cool hairline, not a tan one |
| `tab.inactive_background` | `#F5ECE9` | `#EDEDEF` | see below |
| `text.muted`, `icon.muted` | `#6E655F` | `#6B6B75` | a neutral grey, not a warm one |
| `markdown.blockquote` | `#F6661EB3` | `#6B6B75` | prose marks, neutral |
| `code.comment` | `#6B6B6B` | `#6B6B75` | a grey that joins the same family |
| `editor.selection.background` | `#F8DDD5` | `#F7DFE5` | the accent's own tint, not a warm one |
| `search.match_background` / `active_match_background` | `#F6E2DB` / `#EFC3B4` | `#F6D9E2` / `#EFB9C8` | matches follow the accent |
| `scrollbar.thumb` | `#D9BCB2B3` | `#C9C9D0B3` | |

The rule the test asserts: for a **surface** role, the red channel is at most the blue channel. A warm
cast is exactly `r > b`; a neutral is `r == b` or `r < b`, and the slight blue bias is what makes a
near-white read as paper rather than as cream. The accent (`#E84A72`) and the heading colour
(`#DA103FFF`) are excluded by name, because they are *meant* to be warm.

`spelling.correction_underline` is deliberately **not** neutralised. The iteration-81 audit guard pins
it to `#8A807CFF`, and it is a marking rather than a surface — the reader's request was about blocks.

The inactive tab needed a second decision. The first neutral value tried (`#F2F2F4`) left it 4.46 L\*
from the active tab, under the 6.0 the tab-ground contract requires, and the contract is right: the
tab the reader is in has to be tellable from the ones they are not. The shipped `#EDEDEF` is 6.2 L\*,
in line with every other light family in the registry (InkVault Light 6.06, Aurora Day 6.01, Catppuccin
Latte 5.99).

Rejected alternatives:

- **Neutralising only the four roles ADR-0081 pins.** They were already white; the cast was in the
  surfaces the ADR did not name.
- **A hand-written list of hex strings in the test.** It would pin today's palette and say nothing
  about the next edit — the property (`r <= b` on surfaces) is what a future surface has to satisfy.
- **Neutralising the accent too.** Then the theme has no colour, and it stops being Horizon.
- **Copying InkVault Light's palette.** The reader asked for Horizon with the blocks fixed, not for a
  second copy of the default theme.

## Consequences

- `horizon_bright_surfaces_carry_no_warm_cast` reads the embedded JSON and asserts the property over
  fifteen surface roles plus the two colours that must stay warm. It fails on a hex string *and* on a
  role added later with a warm value.
- `every_built_in_variant_keeps_the_tab_ground_contract` is what caught the tab regression, which is
  the reason the two changes are recorded together: making a surface neutral can silently remove a
  separation the theme depended on.
- Horizon Dark is untouched, byte for byte.
