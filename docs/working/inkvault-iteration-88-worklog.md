# InkVault — iteration 88 working notes

**Date:** 2026-10-20
**Baseline:** `d6c4d3c` (iteration 86), with the iteration-87 tree uncommitted on top.
**Scope:** four follow-ups to iteration 87 — one icon order, two tab grounds, the last unreachable
pointer position, and the source audit that iteration 87 left behind.

This file is the iteration's memory. Every claim below carries the command or the file that produced
it. The iteration-87 report claimed every gate green; the follow-up found that the audit had not been
re-run against the final tree, so the first job was to measure the real state rather than trust the
claim.

---

## The assignment, numbered, with a verifiable finish line

1. **The horizontal tab's speaker moves to the left of the padlock**, matching the vertical list.
   *Finish line:* in both `render_tabbar` and `render_vertical_tabs` the `TTS_SPEAKER` glyph is
   painted before the `LOCK` glyph; a source guard pins the order in both views.

2. **The two tab grounds become the surfaces they belong to.**
   *Finish line:* the horizontal strip paints `BG_EDITOR` for its outer block and its inner row, the
   active tab is the editor ground, and an inactive tab is **darker** than it in every bundled
   variant. The vertical list paints `BG_SIDEBAR`; its active row is `BG_SELECTED`, its inactive row
   is the sidebar surface with a pale label tint, and hover refines only an inactive row. A theme
   test states the new contract for every bundled variant, and a fallback test states the vertical
   pair.

3. **The caret can reach the end of a hidden `**Proxy**` from the visible text.**
   *Finish line:* a click on the right half of the last glyph classifies as `After` and maps to
   `block.source.end`; the exact right-edge value is inclusive (`>=`), and the decision is a pure
   helper with boundary tests. A click on the left half still resolves to the byte before the hidden
   run, and a click on a wrapped continuation row still answers that row.

4. **`scripts/source-audit.sh` is adapted to the iteration-87 code, and its backlog is cleared.**
   *Finish line:* the audit's twenty-one failures are resolved — the seven guards that iteration 87
   broke, and the fourteen that were already stale at `d6c4d3c`. Every remaining guard passes, or a
   failing guard names a real defect that this iteration fixes.

Process as usual: this worklog, an ADR per rule change, CHANGELOG, an iteration report, and all
native gates.

---

## 0. Evidence first

### 0.1 The audit was not green at the start

`bash scripts/source-audit.sh` on the iteration-87 tree:

```
SUMMARY: PASS=911 FAIL=21
```

The same audit in a clean worktree at `d6c4d3c`
(`/private/var/folders/8p/wg04lfmx1cx1rv77zskmqflr0000gn/T/inkvault-baseline`):

```
SUMMARY: PASS=904 FAIL=14
```

So iteration 87 added seven failing guards and inherited fourteen. The seven new ones were exactly the
guards naming code that iteration 87 rewrote:

| guard | cause |
|---|---|
| 53 resume | the pump now matches `Started { offset }` and then asks `StartedDecision` |
| 58 breadcrumb speaker | the active-document predicate delegates through `read_aloud_tab_marker` |
| 63 table row pointer | `source_offset_for_pointer` gained `PointerScope` and rustfmt split the call |
| 79 marker table | the digit bound is `ORDERED_MARKER_MAX_DIGITS`, not the literal `3` |
| 80 font filter | `FilterTarget::ALL` grew to five with the vertical list |
| 80 three chrome rows | the right-pane header maps `RightPaneMode` to a `FilterTarget` first |
| 81 Horizon Bright chrome | `tab_bar.background` had been changed to `#F3E4E0` |

The fourteen baseline failures were stale assertions, not regressions: the README tagline changed,
the right-pane focus predicate moved to the composed shell, the wrapped-match rectangles moved to the
paint-layer convention, the spelling menu took its rows from named constants, the filter builder grew
its fourth and fifth targets, the find reveal gained a row-accurate offset, the sidebar reveal became a
`SidebarReveal` value, the scrollbar inverse moved into `editor_offset_for_units`, the tab lock gesture
gained a drag candidate, the tint alphas changed, the tab context menu shrank, and two Git notices
were renamed. Each is asserted by a guard whose *intent* still holds; the assertion, not the code, was
the stale half.

### 0.2 The horizontal strip and the vertical list were on the wrong surfaces

`render_tabbar` painted `BG_TAB_BAR` on its outer block and `BG_TAB` on its inner row, while the
theme's tab grounds were stated about the bar. The reader's report is the consequence: the block of
tabs did not read as the top of the note, and the inactive tab was *lighter* than the active one in
the dark families.

`render_vertical_tabs` borrowed the strip's ground (`BG_TAB`) for a list that lives in the right
pane, so it was the only surface in the pane with no relationship to the panes around it. The reader
asked for the sidebar's darker surface and a lighter selected row — the pair every other sidebar list
already uses.

Measured before the change (the six dark variants):

| variant | editor | old inactive | old relation |
|---|---|---|---|
| Classic Dark | `#1C2127` | `#2E3134` | inactive lighter |
| Aurora Night | `#151A23` | `#252C3A` | inactive lighter |
| Catppuccin Mocha | `#1E1E2E` | `#232333` | inactive lighter |
| Rosé Pine Moon | `#191724` | `#242233` | inactive lighter |
| Simplenote Dark | `#1E1E1E` | `#2B2B2B` | inactive lighter |
| Horizon Dark | `#1C1E26` | `#282A35` | inactive lighter |

The light variants were already darker than their editor, so they keep their values. Horizon Bright's
bar was the exception: it had been moved to `#F3E4E0` for the iteration-87 bar contract, and the bar
is the top command bar again, so it returns to `#FFFFFF`.

### 0.3 The last pointer position was still unreachable

Iteration 87 (ADR-0137) classified the pointer against the glyph band, but used the band's right edge
with a strict `>`:

```rust
} else if row == rows - 1 && x > right {
```

For `**Proxy**` the visible text is `Proxy` and the closing hidden run has **zero width**. The
reader can now place the caret left of the leading stars (the `Before` branch) and after the letters
(the interior test), but the only place that maps to `block.source.end` is the empty margin *past*
the visible end. Aiming at the last letter — the place a reader actually aims at — stays `Within`.
The exact edge was also excluded by `>`, so even the boundary pixel did not reach the end.

### 0.4 Why the guard script broke

Every guard is a single-quoted `bash -c` body. A literal apostrophe in a comment closes the string
early; iteration 87's additions were written without that check. The audit's own syntax check is
`bash -n`; the follow-up found the first such break at the new wrapped-match comment and fixed every
one the guard pass exposed.

---

## 1. The icon order

A one-line reorder in `render_tabbar`: `.when_some(spoken, …)` now precedes `.when(locked, …)`, and
the comment says the order is the vertical list's — `[name] [speaker] [padlock] [×]`. The close
control stays at the edge; a narrow tab still clips the name before the state glyphs.

The vertical list already had this order, so the two views now agree. The audit guard pins both.

## 2. The two grounds — ADR-0139

**Horizontal.** The strip's outer block and its inner tab row paint `BG_EDITOR`. `BG_TAB_BAR` remains
the top command bar's role (it also paints `render_topbar`) and is no longer read by the strip. The
active tab is still `BG_TAB_ACTIVE`, which every bundled variant states as the editor's own ground;
the inactive tab is `BG_TAB_INACTIVE`, now the sidebar surface in every dark family.

**Vertical.** The list paints `BG_SIDEBAR`. A new `vertical_tab_ground(active, colour)` returns
`BG_SELECTED` for the active row and `BG_SIDEBAR` for an inactive one, then applies the same label
tint pair as `tab_ground`. Hover is a refinement of the inactive row only, so the selected row keeps
its selected ground under the pointer.

**Theme contract.** `every_built_in_variant_keeps_the_tab_ground_contract` now states three clauses:
the active tab is the editor, the inactive tab is darker, and the two are distinct by at least the
4/255 floor. The old "the strip differs from the editor" clause is retired because the strip *is* the
editor now. The bar role is not part of the tab contract any more.

The new contract supersedes clauses 2 and 3 of ADR-0131; the first clause (the active tab is the
editor) survives. ADR-0139 records the replacement.

## 3. The pointer end — ADR-0140

`pointer_edge_in_band(x, left, after_from, row, rows)` is a pure function: `Before` on the first row
below the left edge, `After` on the last row at or beyond `after_from`, `Within` otherwise. Both
layout branches compute `after_from` as the **midpoint of the last glyph**:

* shaped layouts read the final glyph's byte index from the runs and its x from `x_for_index`;
* rich/wrapped layouts rebase the last glyph's x by the row start, exactly as the find outline does.

The right edge is inclusive (`>=`), so the exact midpoint reaches the end. Plain text is unchanged:
the interior hit test already answers the same byte at the last glyph's right half, and the new rule
is observable only when hidden trailing markers make `block.source.end` differ from the visible end.

The boundary is tested without a text system
(`a_click_on_the_last_glyph_s_right_half_reaches_the_block_end`).

## 4. The audit — the twenty-one

The seven new guards were adapted to the code iteration 87 actually shipped; the fourteen baseline
guards were repaired to the code they were written against, without weakening their intent:

* 44: README tagline;
* 52: right-pane visibility is read from the composed `shell`;
* 54: wrapped match segments use `bounds.left() + (x0 - row_x)`;
* 55: spelling block uses `CONTEXT_MENU_ROW_HEIGHT` / `CONTEXT_MENU_SEPARATOR_HEIGHT`; the sidebar
  field is painted by `render_sidebar_panel` and gated on `SidebarSurface::FilesTree | FlatFiles`;
  the find reveal uses `centre_editor_list_on_top(source_line, row_offset)` and `scroll_to`;
* 58: `FilterTarget::ALL` is five, including `VerticalTabs`; the breadcrumb predicate delegates to
  `read_aloud_tab_marker`;
* 59: follow is composed (`effective_follow_active_file`), and the queued reveal is a
  `SidebarReveal { strategy: CentreIfOffscreen }`;
* 63: the scrollbar inverse is `editor_offset_for_units` with `stable_offset_within_block`; table
  cells pass `PointerScope::Segment`; the tab lock assertion no longer requires the listener to end
  immediately after the toggle;
* 64: the inactive tint is `0.14`;
* 66: the tab context menu is `220.0 * zoom`; the two retired Git notices are gone;
* 79: the digit bound is `ORDERED_MARKER_MAX_DIGITS` in `policy.rs`;
* 80: five filter targets; the right-pane header maps mode to target first;
* 81: Horizon Bright's bar is `#FFFFFF` again.

Three new guards cover this iteration: the two grounds, the pointer end, and the bundle.

---

## 5. Code map

| change | file |
|---|---|
| speaker before padlock | `crates/app/src/ui/window/mod.rs` (`render_tabbar`) |
| strip ground | `crates/app/src/ui/window/mod.rs` (`render_tabbar`) |
| vertical ground and hover | `crates/app/src/ui/window/mod.rs` (`render_vertical_tabs`) |
| vertical helper and shared tint | `crates/app/src/ui/window/chrome_helpers.rs` |
| contract test | `crates/app/src/theme/loader.rs` |
| classic fallbacks | `crates/app/src/theme/model.rs` |
| bundled dark palettes | `crates/app/assets/themes/inkvault-*.json` |
| pointer classifier | `crates/app/src/ui/window/mod.rs` (`pointer_edge_in_band`, `block_edge_for_pointer`) |
| boundary test | `crates/app/src/ui/window/tests.rs` |
| audit adaptation | `scripts/source-audit.sh` |

---

## 6. Audit log

| run | tree | result |
|---|---|---|
| before | iteration 87 as left | `PASS=911 FAIL=21` |
| baseline | `d6c4d3c` worktree | `PASS=904 FAIL=14` |
| after guard repairs | iteration 88 code, before docs | `PASS=933 FAIL=2` (88A assertion and the missing bundle) |
| after 88A repair | same | `PASS=934 FAIL=1` (the report's status line) |
| final | this tree | `PASS=935 FAIL=0` |

The final gate numbers are in
`docs/iteration_reports/inkvault-iteration-88-report.md`.

---

## 7. Process notes

* `cargo deny` is not installed in this environment. It is recorded as **not run**, never as passing.
* No commit was made; the iteration-87 tree was already uncommitted and was not disturbed beyond the
  files listed above.
* The worktree at `d6c4d3c` was used read-only for the baseline audit and was not modified.
