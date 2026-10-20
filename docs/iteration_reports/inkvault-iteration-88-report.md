# Iteration 88 report — the strip joins the note, the list joins the sidebar, and the last caret position answers

**Date:** 2026-10-20
**Baseline:** `d6c4d3c` (iteration 86), with the iteration-87 tree uncommitted on top.
- Status: SUCCESS — four follow-ups landed; the source audit is green (935/935).
**Scope:** four follow-ups to iteration 87 — the horizontal icon order, the horizontal and vertical
tab grounds, the unreachable end of a hidden `**Proxy**`, and the source-audit backlog.

---

## Headline

| Item | Before | After |
|---|---|---|
| 1. Speaker vs padlock | horizontal: lock then speaker; vertical: speaker then lock | both: speaker then padlock, pinned by a guard |
| 2. Horizontal ground | `BG_TAB_BAR` outer, `BG_TAB` inner; inactive lighter than active in every dark family | `BG_EDITOR` for both; active = editor, inactive = darker shelf in every bundled variant |
| 2. Vertical ground | the strip's `BG_TAB`; no relationship to the pane | `BG_SIDEBAR`; active row `BG_SELECTED`; inactive rows the sidebar surface with a pale tint; hover only on inactive rows |
| 3. `**Proxy**` end | strict `>` on the band's right edge; the closing hidden run had no target | inclusive `>=` at the last glyph's midpoint; the right half of the last letter reaches the source end |
| 4. Source audit | `PASS=911 FAIL=21` | `PASS=935 FAIL=0` |

---

## 1. Icon order

`render_tabbar` paints `.when_some(spoken, …)` before `.when(locked, …)`, so the horizontal tab reads
`[name] [speaker] [padlock] [×]` — the order the vertical list already used. The close control stays
at the edge, and a narrow tab still clips the label before the state glyphs. The iteration-88 guard
pins the order in both views.

## 2. The two grounds — ADR-0139

The strip's outer block and its inner row paint `BG_EDITOR`. The active tab is still
`tab.active_background`, which every bundled variant states as `editor.background`; the inactive tab
is now the sidebar surface in every dark family (`Classic #181C20`, `Aurora #11161E`,
`Catppuccin #181825`, `Rosé Pine #16131F`, `Simplenote #191919`, `Horizon #16161C`). The light
variants already stated values darker than their editor and keep them. Horizon Bright's bar returns
to `#FFFFFF`, because the bar is the top command bar again and no longer controls the strip.

The vertical list paints `BG_SIDEBAR`. `vertical_tab_ground(active, colour)` returns `BG_SELECTED`
for the active row and `BG_SIDEBAR` for an inactive one, then applies the same label tint pair as the
strip (`0.30` active, `0.14` inactive). Hover is `.when(!active, …)`, so the selected row keeps its
ground under the pointer.

`every_built_in_variant_keeps_the_tab_ground_contract` was rewritten: active == editor, inactive
darker, both distinct by at least 4/255. The old "the strip differs from the editor" clause and the
bar role are gone from the contract. `ThemeColors::classic_dark()` now states `#181C20` for the
inactive tab, matching Classic Dark.

## 3. The end of a hidden run — ADR-0140

ADR-0137 classified the pointer against the glyph band, but used `x > right`. With the closing `**`
painting zero width, the only place that reached the source end was the empty margin past the word.
The classifier is now the pure `pointer_edge_in_band`, and the last row's end target is the
**midpoint of the final glyph**, inclusive:

- the shaped branch reads the last glyph's byte index from its runs;
- the wrapped branch rebases the last glyph's x by the row start, the same convention the find
  outline uses.

A click on the right half of the last letter reaches `block.source.end`; the left half still names
the byte before the hidden run. Plain text is unchanged, because the interior hit test already
answers the end there. A continuation row's margin stays `Within`.

## 4. The audit — all twenty-one cleared

Iteration 87 left seven newly failing guards; `d6c4d3c` already carried fourteen stale ones. The
seven were adapted to the code iteration 87 shipped:

- 53 — the `Started { offset }` arm now asks `StartedDecision`;
- 58 — the breadcrumb predicate delegates through `read_aloud_tab_marker`;
- 63 — `source_offset_for_pointer` gained `PointerScope`;
- 79 — the digit bound is `ORDERED_MARKER_MAX_DIGITS`;
- 80 — `FilterTarget::ALL` is five with `VerticalTabs`;
- 80 — the right-pane header maps `RightPaneMode` to a target first;
- 81 — Horizon Bright's bar is `#FFFFFF` again.

The fourteen inherited guards were repaired to the code they were written against: README tagline,
composed right-pane predicate, wrapped match rectangles, spelling-menu geometry, the filter builder,
the find reveal, `SidebarReveal`, `editor_offset_for_units`, the tab lock gesture, the tint alpha, the
tab context menu height, the renamed Git notices, and the marker constant. None was weakened; each
now names the current expression that carries the original intent.

Three iteration-88 guards were added: the two grounds, the pointer end, and the bundle.

**Audit progression:** `911/21` → `933/2` (before the last assertion and the docs) → `935/0`.
Baseline for comparison: `904/14`.

---

## Guard probes

No scratch mutation probe was run for this iteration. The evidence is the audit's own progression:
it failed twenty-one guards at the start, failed two after the code and guard repairs (the 88A hover
assertion and the missing bundle), and failed none after both were fixed. The new pointer decision is
also covered by a pure unit test whose boundary cases are asserted directly (`Before`/`Within`/
`After` at and around the midpoint).

## Gates

`cargo deny` is not installed in this environment → **not run**, not passing.

- `cargo fmt --all --check`: **exit 0**.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: **exit 0**.
- `cargo test --workspace --locked`: **1070 passed, 0 failed** across every test binary.
- `bash scripts/source-audit.sh`: **PASS=935 FAIL=0**.
- `crates/markdown-cleanup` is outside the workspace. It was not touched by this iteration; its
  plugin gates are not re-run here.

## Process

The worklog is `docs/working/inkvault-iteration-88-worklog.md`. The rule changes are ADR-0139
(the two grounds; supersedes ADR-0131 clauses 2–3) and ADR-0140 (the last-glyph end; supplements
ADR-0137). Both are indexed and accepted. No commit was made, and the existing uncommitted
iteration-87 work was preserved.
