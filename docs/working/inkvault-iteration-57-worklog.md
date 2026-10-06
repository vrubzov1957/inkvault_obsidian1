# InkVault — iteration 57 worklog (survives context compression)

**Task:** 8 UI chrome changes to the workspace shell (topbar / status bar / sidebar / minimap).
**Baseline:** end of iteration 56 (audit `PASS=778 FAIL=0`, 777 guards; 589 tests).
**Deliverables:** this worklog → implementation → guard updates → `docs/iteration_reports/inkvault-iteration-57-report.md`
→ `<project-id>-iteration-57-result.zip` (repo without target/build/dist/node_modules).

`project-id` = `inkvault` (report file is `inkvault-iteration-57-report.md`; zip `inkvault-iteration-57-result.zip`).

---

## 0. Repo facts (do not re-derive)

- Workspace crates: `crates/{app,core,markdown-cleanup,plugin-runtime,search-index}`; Rust 2024, gpui `=0.2.2`.
- The whole workspace UI lives in **`crates/app/src/ui/window.rs`** (~37k lines, 1.6 MB). Everything below is
  in that file unless stated otherwise.
- Toolchain is NOT on PATH: `export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`.
- Verification gate (all four):
  1. `bash ./scripts/source-audit.sh` (= `just audit-source`) — must be `FAIL=0`. Run `bash -n` first.
  2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
  3. `cargo fmt --all --check` (run `cargo fmt --all` first)
  4. `cargo test --workspace --locked`
  `cargo deny` is **not installed** → report `not-run`, never passing.
- Docs are append-only. New ADR in `docs/adr/` with `Supersedes:` in the NEW file only; append to
  `docs/adr/README.md`. The handbook is frozen.
- **Never edit `scripts/source-audit.sh` while an audit runs**; never run audit + guard probe concurrently.
  Check `pgrep -fl "source-audit.sh|guard_probe.py"` first.

---

## 1. The 8 requests, mapped to code, with status

| # | Request (RU → intent) | Where | Status |
|---|---|---|---|
| 1 | Move the LEFT-sidebar toggle out of the topbar into the **bottom-left of the status bar**, left of the tree-mode icon, smaller icon, with a **vertical divider** (same rule as the rail's system/plugin divider). Toggle lights with ACCENT when the sidebar is visible. Clicking tree/flat icons must reveal the sidebar AND light both the mode icon and the toggle; when the sidebar is hidden the mode icons must NOT be lit. | topbar `render_topbar`/`top_toggle_sidebar_button`; status `render_status`; rail `render_activity_rail`/`rail_open_vault_button`/`rail_flat_files_button`/`rail_git_changes_button`; state `app.sidebar_visible` | DONE |
| 2 | Move the RIGHT-pane toggle to the **bottom-right of the status bar**, right of the char counter. Smaller icon, ACCENT when active. | topbar `render_right_pane_control` (moved out); status `render_status`; state `app.settings.right_pane_visible` | DONE |
| 3 | Move history back/forward arrows from top-left to top-right, **to the right of the page-up/down pair**. | topbar `render_topbar` child order; `history_button` | DONE |
| 4 | Scroll-to-top becomes **two** buttons: chevron-up = page-up, chevron-down = page-down. `Shift`+click = jump to very top / very bottom. | `render_scroll_to_top_control`; `scroll_editor_to_top`; `page_editor_viewport`; new `scroll_editor_to_bottom`; page = one viewport less a 2-**line** overlap, targeted as a `ListOffset` and made reversible by a remembered page history | DONE |
| 5 | Remove the reading-mode book button from the topbar. Reading mode stays only in the document `⋯` context menu (already implemented at `context-document-reading`). | `render_reading_mode_control` (delete); keep `render_context_menu` Document arm | DONE |
| 6 | Vault switcher button: drop the right triangle; width = text width (capped, varies per vault); remove the topbar's "sidebar" vertical separator; add faint **"git available"** right of the vault name. | `top_vault_selector`, `render_topbar` (left_chrome border + fixed width), `TOP_CHROME_COLLAPSED_WIDTH` | DONE |
| 7 | Make the whole topbar a bit shorter; icons a bit smaller. | `NORMAL_TOPBAR_HEIGHT`, control sizes | DONE |
| 8 | Minimap in **Auto** mode: hide it while the right pane is visible. | `minimap_should_reserve` (`MinimapMode::Auto` arm) | DONE |
| 9 | **Read-only mode for notes** (asked with the 5th review round). Raised from the document `⋯` menu, global (every note you navigate to is locked), *like* reading mode only in that it refuses changes: the caret stays, the selection stays, the formatting does not change. An attempted edit shows the main window-wide toast; a **padlock** appears to the right of the modified time. | new `AppSettings::read_only_mode` (`crates/core/src/session.rs`); `editor_is_read_only` (third lock); `show_read_only_edit_notice` (third message); new `toggle_read_only_mode`; `render_context_menu` Document arm (`context-document-read-only`); `render_document_breadcrumbs` (trailing `icons::LOCK`); the two unguarded choke points `apply_find_replacement` + `apply_spell_popup_result` | DONE |

### Key code locations (verified by reading, iteration 57)

- Constants block `window.rs:200-440`:
  - `EDITOR_TOOLBAR_HORIZONTAL_PADDING=12`, `EDITOR_TOOLBAR_CONTROL_SIZE=28`, `EDITOR_TOOLBAR_CONTROL_GAP=4`
  - `NORMAL_TOPBAR_HEIGHT=48` (line 220), `TABBAR_HEIGHT=36` (347), `STATUS_BAR_HEIGHT=28` (354)
  - `RAIL_BUTTON_SIZE=22` (361), `RAIL_ICON_SIZE=14` (362), `RAIL_ITEM_GAP=2` (363),
    `RAIL_HORIZONTAL_PADDING=6` (364)
  - `RAIL_SECTION_DIVIDER_{WIDTH=1,HEIGHT=14,ALPHA=0.35}` (371-373)
  - `TOP_CHROME_COLLAPSED_WIDTH=200` (429)
- `render_topbar` (24738): `left_width` = sidebar width or `TOP_CHROME_COLLAPSED_WIDTH`; `left_chrome`
  has `border_r_1()` (the separator to delete) + traffic-light pad + `top_vault_selector` +
  `top_toggle_sidebar_button`. `controls` children: back, forward, breadcrumbs, scroll-to-top (conditional
  on `editor.scrolled_from_top`), git nav, reading mode, more, right-pane, focus.
- `render_tabbar` (24857) — untouched.
- `top_vault_selector` (23902): `id("vault-switcher-trigger")`, `flex_1`, ends with `TRIANGLE_RIGHT` icon.
- `top_toggle_sidebar_button` (23937): `id("top-toggle-sidebar")`, `PANEL_LEFT` 16px, `toggle_sidebar`.
- `render_document_breadcrumbs` (24647): the `flex_1` file-name/path/modified block; also the drag area.
- `history_button` (25638): `size(EDITOR_TOOLBAR_CONTROL_SIZE)`, icon 15px.
- `render_git_navigation_controls` (25077): git branch toggle `size(EDITOR_TOOLBAR_CONTROL_SIZE)`.
- `render_scroll_to_top_control` (25224): `id("editor-scroll-top")`, `w(36) h(30)`, `ARROW_UP` 16px,
  click → `scroll_editor_to_top`.
- `render_editor_focus_control` (25242): `w(36) h(30)`, `FOCUS_EXPAND` 16px.
- `render_reading_mode_control` (25267): `id("reading-mode-control")`, `BOOK_OPEN` 16px → **delete**.
- `render_document_more_control` (25047): `w(36) h(30)`, `MORE` 17px.
- `render_right_pane_control` (23036): `id("right-pane-control")`, `PANEL_RIGHT` 16px → move to status bar.
- `render_status` (27717): `let rail = self.render_activity_rail(cx);` then readouts strip gated on
  `readouts` (`show_status_bar`) with `justify_end()`, children: status message, stats
  (`Words: N   Characters: M` + optional `Selected: N`).
- `render_activity_rail` (27804): horizontal rail; `rail_button` (27852) is the draggable mode button;
  the system/plugin divider is emitted inline at 27827-27834.
- `rail_open_vault_button` (23610) / `rail_flat_files_button` (23626) / `rail_git_changes_button` (23642):
  `active = sidebar_panel_mode == X` — **must add `&& self.app.sidebar_visible`**.
- `show_file_tree`/`show_flat_files`/`show_git_changes` (18067-18092) already call `set_sidebar_visible(true)`.
- `toggle_sidebar` (18128), `set_sidebar_visible` (18057), `right_pane_visible` (18544),
  `set_right_pane_visible` (18552).
- `minimap_should_reserve` (15490): `Off|Always|Auto`; Auto = line count > `MINIMAP_AUTO_LINE_THRESHOLD`.
  Used by `render_editor` (26035) and `editor_viewport_paint` (32415).
- `page_editor_viewport(direction, cx)` (15940) — **already exists**, exactly a PageUp/PageDown step.
- `scroll_editor_to_top` (25761) — animated tween; `finish_scroll_editor_to_top` (25827).
- Git availability: `matches!(self.git.repo_state, GitRepoState::Ready)`
  (`git/worker.rs:7`; same test used by the rail to show git-changes, `window.rs:22237`).
- Context menu already has reading mode: `context-document-reading` (30758).
- Icons: `ARROW_UP` and `CHEVRON_UP` are the **same chevron-up glyph**; `CHEVRON_DOWN` exists and is
  registered in `assets.rs:98`. No new icon needed. `TRIANGLE_RIGHT` only used by the selector.

### Audit guards that touch this area (must be updated / re-probed)

- `source-audit.sh:409` "floating scroll-to-top control is conditional" — pins
  `editor.scrolled_from_top` + `editor-scroll-top`. **Decision:** both page buttons are always visible
  while a document is open (a page-down button that only appears after scrolling is broken), so this
  guard is rewritten.
- `source-audit.sh:444` "the top-left chrome is the vault selector and the folder button is gone" — its
  embedded python asserts `top_vault_selector` before `top_toggle_sidebar_button` inside `render_topbar`
  and `WindowControlArea::Drag` before the selector. **Both change** (toggle leaves the topbar).
- `source-audit.sh:581` "global reading mode is persisted and exposed by a book SVG toggle" — pins
  `icons::BOOK_OPEN` in `window.rs`; deleting the topbar control removes that token. Rewrite to pin the
  context-menu row (`context-document-reading`) + the persisted setting.
- `source-audit.sh:475-500` status-bar guard — still valid; the sidebar toggle goes **before** the rail
  and the pane toggle **after** the readout gate, so `rail < gate` and `"show_status_bar" not in gate:`
  must still hold.
- Add new iteration-57 guards for: the status-bar sidebar toggle + divider, the status-bar pane toggle,
  the two page buttons + shift behaviour, the selector width/git label, the topbar height, the Auto
  minimap/right-pane rule.

All of the above landed as planned. Pass 5 added `the read-only lock refuses every editor change and shows the
lock in the chrome` (PY57B) and rewrote the page-pair guard's arithmetic assertions; pass 6 added
`a page turn animates along one straight pixel line` (PY57C) and extended the page-pair and bundled-docs
guards. **Any further change to the page turn has to update PY57A *and* PY57C**, and every case in
`cases.iteration-57.json` has to be re-probed: an anchor that the edit makes ambiguous, or deletes, is a
`PROBE BUG` rather than a vacuous guard, and the case list goes stale silently otherwise.

---

## 2. Design decisions (write these down so later edits stay coherent)

1. **Topbar height 48 → 40.** `NORMAL_TOPBAR_HEIGHT` drives the topbar, the git-history popup top and the
   document-context-menu top, so those move with it (correct). `WINDOWS_FLOATING_CAPTION_HEIGHT` stays 48
   (it is the caption for landing/settings windows, which have no topbar).
2. **Topbar controls unify to 32×28 with 15px icons** (new constants `TOPBAR_CONTROL_WIDTH/HEIGHT/ICON_SIZE`),
   replacing the mixed 28×28 / 36×30 / 16px / 17px set. `EDITOR_TOOLBAR_CONTROL_SIZE` stays for the git
   popup width maths but is no longer the topbar control size.
3. **Left chrome is content-sized**, not sidebar-width: the vault selector sizes to its text with
   `max_w(TOP_CHROME_COLLAPSED_WIDTH)`, and the `border_r_1` separator is deleted.
4. **Right cluster order** in `controls`: `[breadcrumbs flex_1 centered] [page-up] [page-down] [back]
   [forward] [git] [more] [focus]` — the page pair leads the cluster and the history stack closes it
   (round 2 reversed the round-1 order; the reader asked for history to be to the *right* of the pair).
   Git popup `.right()` is unaffected: Git still has two controls to its right.
5. **Status bar** = `[pl] [sidebar-toggle] [divider] [rail] [flex_1] [readouts(justify_end) ...]
   [pane-toggle] [pr]`. The divider reuses the rail's own divider geometry via a new
   `rail_section_divider()` helper so the two rules cannot drift.
6. **Rail active state** gains `&& self.app.sidebar_visible` for tree/flat/git-changes.
7. **Page buttons always visible when a document is open**; `Shift` → `scroll_editor_to_top` /
   new `scroll_editor_to_bottom`.
8. **Auto minimap** returns false when `right_pane_visible()`.
9. **A page is a screen distance in pixels; the way back is remembered.** The target is
   `viewport_bottom - PAGE_SCROLL_OVERLAP_LINES * editor_page_row_height()`, a y in the list's own coordinate
   space, turned into a `ListOffset` by `editor_page_offset_for_y` through the rows the previous frame painted
   — so a page lands *inside* a block and the overlap is the same real distance on every page. Never size a
   page by a count of items or of source lines (a block is a heading one moment and a four-line paragraph the
   next) and never with `scroll_by` (measured-height space). Reversibility is *not* arithmetic: a page-up
   target is above the viewport, which the virtual list has never painted, so positions live in
   `editor_page_anchors` and are settled against `logical_scroll_top` after the turn lands. Rounds 1-3 all
   failed by expressing the page in a unit; this is the category fix, and the guard now pins the mechanism.

---

## 3. Progress log

- [x] Research map (this document).
- [x] Implement items 1-8 (window.rs; `icons::BOOK_OPEN` retired in icons.rs).
- [x] Update + re-probe audit guards. `cases.iteration-57.json`: **non-vacuous 46/46** (first run, no
      holes). Audit: `PASS=786 FAIL=0`, no stderr noise (the `gq` multi-path fix removed 32
      `fatal: unable to resolve revision` lines).
- [x] Four gates: `bash -n` OK; audit `PASS=786 FAIL=0` (786 guards, 0 stderr noise);
      `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings`
      exit 0; `cargo test --workspace --locked` exit 0 (21 suites, 595 tests, 0 failed). `cargo deny`
      not installed → not-run.
- [x] Report written to `docs/iteration_reports/inkvault-iteration-57-report.md` (Status: SUCCESS).
- [x] Zip `inkvault-iteration-57-result.zip` (501 files).
- [x] **Refinement pass (same iteration).** *(Superseded by passes 2, 3 and 4 below — kept as the record of
      what each round got wrong; `editor_scroll_units_observed` no longer exists.)* The page pair was wrong
      in two ways and both were fixed:
      - **Distance.** `scroll_by(viewport_height)` asks the *measured-height* space, which only counts the
        laid-out items (viewport + `EDITOR_LIST_OVERDRAW_PX` = 96 px); past that region the summary stops
        growing, so the seek landed a few lines down instead of a screenful. The step is now measured in
        the source-line units the scrollbar and the minimap already share, via a new
        `editor_scroll_units_observed` that takes the *observed* top and page from
        `editor_scrollbar_observed_units` whenever a row capture exists (constant-metric estimate as the
        fallback), and clamps the target to `total_units - page_units`.
      - **Animation.** The step is now a source-line target handed to
        `request_animated_editor_scroll` + `start_pending_editor_scroll_tween`, i.e. the same tween a find
        hit or a restored viewport uses. `page_editor_viewport` must never call `scroll_by` again — the
        guard refuses it.
      - **Enabled state.** `editor_page_controls_enabled` dims each half (box and glyph kept, hit target
        dropped) when its own move is impossible; `at_bottom` is only trusted from a current capture.
      - **Ordering.** Confirmed `[breadcrumbs][back][forward][page-up][page-down][git][more][focus]` and
        pinned it with a new assertion in PY57B: the page pair is right of the history stack.
      - Guard `the editor page controls step one page and jump to the edge on shift` → renamed to
        `the editor page controls turn one animated page and jump to the edge on shift` and rewritten to
        extract six function bodies; `cases.iteration-57.json` reworked (5 stale cases replaced by 16 new
        ones, 57 total).
      - ADR-0056 amended in place (the iteration's decision record is not yet committed, so it is not yet
        frozen): new Context bullet on the `scroll_by` defect, the new Decision paragraph, three new
        Consequences, and the guard list updated.
- [x] Re-run the four gates + probe and rebuild the zip after the refinement.
      `bash -n` OK; audit `PASS=786 FAIL=0` (0 stderr noise); `cargo fmt --all --check` exit 0;
      clippy exit 0; `cargo test --workspace --locked` exit 0 (21 suites, 595 tests, 0 failed);
      probe `non-vacuous 57/57` (first run `52/57`, five `PROBE BUG: anchor is not unique` — fixed with
      `"all": true`). Tree pristine after the probe.
- [x] **Refinement pass 2 (same iteration).** *(Superseded by pass 4 below: it kept a page a *count*. Kept as
      the record of what this round got wrong.)* The page pair still drifted, landed somewhere slightly
      different every time, and left nothing of the previous screen on screen; the cluster order was also
      backwards relative to the request.
      - **Landing → a lattice.** The round-1 target `top + page` re-derived the next position from the
        painted rows, whose heights drift by fractions of a line as rows are re-shaped. Page positions are
        now `k * step`, `step = page_lines - anchor`, the index is the *nearest* lattice point
        (`editor_page_lattice_index`, a new free function with two unit tests), and the document's clamped
        bottom uses `div_ceil` so a page up from the end steps back one page and not two.
      - **Page size → the stable metric.** *(Wrong — pass 3 replaced this with the observed painted-block
        count; see below.)* `editor_page_units` now takes the *size* from
        `editor_scrollbar_units` (the constant metric the thumb is sized from) and only the *position* from
        `editor_scrollbar_observed_units`. An observed size moved the lattice frame to frame.
      - **Overlap → `PAGE_SCROLL_ANCHOR_LINES = 2`.** A page now leaves the previous screen's last two
        lines visible at the top of the next one; the overlap is built into the lattice, so it is the same
        on every page.
      - **Block snap.** Both ends of a step go through `editor_block_start_source_line`, because
        `scroll_editor_to_source_line` addresses *blocks* — the line a page lands on is then the line the
        next page measures from.
      - **Enabled state → one question.** `editor_page_controls_enabled` now asks
        `editor_page_target_source_line` in each direction, so a lit control always has a move.
      - **Ordering reversed.** `[breadcrumbs][page-up][page-down][back][forward][git][more][focus]`; PY57B's
        assertion inverted to `page_controls < history_button`.
      - Guard PY57A extended (lattice call, anchor cap, step subtraction, block snap, stable-size fallback,
        `div_ceil`) and gained a `toplevel()` extractor for the new free function; `cases.iteration-57.json`
        reworked to **66** cases (4 stale anchors replaced, 9 added, 1 re-filed).
- [x] Re-run all four gates + probe after refinement pass 2 and rebuild the zip.
      `bash -n` OK; audit `PASS=786 FAIL=0` (0 stderr noise); `cargo fmt --all --check` exit 0;
      clippy exit 0; `cargo test --workspace --locked` exit 0 (21 suites, **597** tests, 0 failed);
      probe `non-vacuous 66/66` (first round-2 run `65/66`: the ordering case was filed under the page-pair
      guard, which does not read the topbar — re-filed under the top-left-chrome guard). Tree pristine.
- [x] **Refinement pass 3 (same iteration).** *(Superseded by pass 4 below: it fixed the size but still
      expressed a page as a count. Kept as the record of what this round got wrong.)* The step now moved a
      full page *stably* (the round-2 lattice held), but it moved a page that was **too big**: the overlap
      was in the lattice yet never survived, so the new screen was all-new text and the reader could not
      read continuously.
      - **Root cause.** Round 2 sized the page with `editor_scrollbar_units` — viewport height ÷ an *assumed*
        29 px row (`EDITOR_SCROLL_FALLBACK_ROW_HEIGHT * scale * ui_zoom`, floored at 18). Right for the thumb
        (it only needs an extent) and wrong for the step, because `scroll_editor_to_source_line` moves
        **blocks**: one soft-wrapped line is one block several rows tall, and Heading1/Heading2/Code are 38/32/25
        px against body 29. So "viewport ÷ one row" counted blocks that were not on screen, the step moved
        further than a screen, and the 2-row overlap was eaten by the overshoot.
      - **Page size → the painted blocks.** New `editor_visible_item_count(item_count) -> Option<usize>` walks
        `editor_pointer_rows`, keeps the rows whose bounds overlap the viewport (`overlap > 0.0`) and counts
        each `row.block_index` **once** (`seen.insert`), so a wrapped block counts once and a block whose
        first row is above the viewport still counts. `editor_page_units` now returns
        `(page_items, top_item)` and consults that first, with `visible_units.round().max(1.0) as usize` as
        the fallback for a frame that has not painted. `editor_block_start_source_line` was **deleted** — the
        block index *is* the unit now, so there is nothing left to snap.
      - **The lattice moved to item space.** `editor_page_lattice_index(top_item, max_top_item, step)`,
        `step = page_items - anchor`, `anchor = PAGE_SCROLL_ANCHOR_LINES.min(page_items - 1)`,
        `max_top_item = item_count - page_items`, target item `(target_index * step).min(max_top_item)`,
        returned as `map.source_line_range_for_block(target_item).map(|range| range.start)`. Same rules, same
        proof obligations; only the currency changed.
      - **Overlap is now a floor.** `PAGE_SCROLL_ANCHOR_LINES = 2` counts *blocks*, and a block is never
        shorter than the one visual row it occupies, so at least two visual rows of the previous screen stay
        in view and a wrapped block leaves more. Constant doc comment rewritten to say so.
      - **Guard PY57A strengthened, not just updated.** Assertions moved to the new anchors, and three new
        ones were added: `overlap > 0.0 && seen.insert(row.block_index)` (the distinct-block rule),
        `.map(|range| range.start)` (the target is the block's *first* line), and — the important one —
        **the order** `units.index("self.editor_visible_item_count(item_count)") <
        units.index("self.editor_scrollbar_units(viewport_height, item_count)")`. Without it a mutation that
        put the metric first would leave both strings present, the observed count dead, and the overshoot
        back, while every other assertion still passed.
      - `cases.iteration-57.json` reworked to **70** cases: 9 stale anchors re-pointed
        (`page_lines`/`current_line`/`max_top_line` → `page_items`/`top_item`/`max_top_item`), 4 added
        (distinct-block rule, page-size binding, the observed-first ordering, the fallback denominator).
- [x] Re-run all four gates + probe after refinement pass 3 and rebuild the zip.
      `bash -n` OK; audit `PASS=786 FAIL=0` (0 stderr noise); `cargo fmt --all --check` exit 0;
      clippy exit 0 (0 `warning:`/`error:`); `cargo test --workspace --locked` exit 0 (21 suites, **597**
      tests, 0 failed); probe `non-vacuous 70/70` (first round-3 run `69/70`: one
      `PROBE BUG: mutation anchor is not unique` on the bare `self.editor_scrollbar_units(viewport_height,
      item_count)` — 3 call sites — fixed by pinning the mutation with its own `let (_, visible_units, _) =`
      binding rather than widening it with `"all": true`, so the mutation stays inside the guarded function).
      Tree pristine.
      **Process note:** the round-3 probe was killed and re-run once because a `window.rs` edit landed while
      it was in flight (the harness snapshots per case, so the restore reverted that edit). One writer at a
      time applies to the probe too, not only to the audit.
- [x] **Refinement pass 4 (same iteration) — the category fix.** The reader reported the artefacts directly:
      page down keeps about one line, page down again and the line is *visually* gone, page back and the view
      returns at a *different* offset. The request was to stop patching and rebuild the mechanism on the
      correct foundation ("изучи тему и откорректируй чтобы надежно работало"), so this pass re-derived what a
      page is from first principles instead of adjusting a number again.
      - **Root cause: a page was a count, and a page is a distance.** Rounds 1-3 all expressed a page in a
        *unit* — pixels in the list's measured space, then source lines, then blocks. Every one of those is a
        different number of screen pixels depending on the content: a block is a heading one moment and a
        four-line paragraph the next, so "two blocks of overlap" was two lines above a paragraph and two
        pixels above a heading. That is exactly the reported symptom — a line kept on one turn, the line being
        read swallowed on the next.
      - **The step is now a y in the list's own space.** `editor_page_target_y(viewport_bottom,
        viewport_height, overlap_px) -> Option<f32>` returns `viewport_bottom - overlap_px` (and `None` when
        the overlap would swallow the viewport, so no history entry is recorded for a no-op). The overlap is
        `PAGE_SCROLL_OVERLAP_LINES (2.0) * editor_page_row_height()`, i.e. **two lines of body text in
        pixels**, using the same metric the scrollbar thumb is sized from (`EDITOR_SCROLL_FALLBACK_ROW_HEIGHT
        * scale * ui_zoom`, floored at 18) so it tracks font size and UI zoom. Identical distance on every
        page, by construction — the arithmetic never consults the content.
      - **The target is a `ListOffset`, not a line.** `editor_page_offset_for_y(rows, item_count, viewport_top,
        viewport_bottom, target_y) -> Option<ListOffset>` walks `editor_pointer_rows` (the rows the *previous
        frame* painted, in list coordinates), keeps the **last** row whose top is at or above `target_y`, and
        returns `ListOffset { item_ix: anchor.block_index, offset_in_item: px((target_y - top).max(0.0)) }`.
        `offset_in_item` is a *pixel* offset, so a page can land **inside** a block instead of on a boundary —
        which is what makes the overlap a real distance. A target outside `[viewport_top - 0.5, viewport_bottom
        + 0.5]` is refused: the frame is not the screen the reader is on, and guessing is worse than refusing.
      - **Reversibility is memory, not arithmetic.** This is the second half of the fix and it is a different
        problem. A page-up target is *above* the viewport, and the virtual list paints only the viewport plus
        `EDITOR_LIST_OVERDRAW_PX` — so the region has **no geometry at all** and no arithmetic over the current
        frame can name it. New `editor_page_anchors: Vec<ListOffset>` is the page history (push on down, pop on
        up, `PAGE_SCROLL_HISTORY_LIMIT = 64`); `editor_page_remembered_target()` returns `checked_sub(2)` (the
        entry *before* the current one), and `editor_page_anchor_is_current()` gates it so a history left over
        from another reading session (the reader arrived by wheel, find hit, caret reveal or document switch)
        is discarded rather than trusted. `editor_page_anchor_geometry` (viewport width, height, row height)
        invalidates the history on a resize or a font-size change.
      - **A request is not what you got.** `ListState::scroll_to` is honoured exactly *except* past the end,
        where it is clamped to the last full screenful (list.rs:348-357). So `settle_editor_page_history()`
        runs from `tick` after the turn has **landed** (`EditorPageTurn::{Idle, Travelling, Landed}`) and
        rewrites the top of the stack to the real `logical_scroll_top`. Without it the next page up returns to
        a position the reader was never shown — the "it came back with a different offset" half of the report.
      - **The arrival is the request, not the end of the interpolation.** `request_animated_editor_scroll_to_offset`
        resolves the target block's first source line for the *travel* and sets `request.landing = Some(target)`;
        on the final tween frame `start_pending_editor_scroll_tween` calls `scroll_editor_to_list_offset(landing)`
        and sets `EditorPageTurn::Landed`. The interpolated frames move through lines (that is what the eye
        reads as motion); the last frame is the measured pixel offset, because that is what the next turn
        measures from. New `scroll_editor_to_list_offset` clamps `item_ix` to the last item and updates
        `top_visible_line` / `scrolled_from_top`.
      - **Deleted:** `PAGE_SCROLL_ANCHOR_LINES`, `editor_page_lattice_index`, `editor_page_units`,
        `editor_visible_item_count`, `editor_page_target_source_line`, `editor_block_start_source_line`.
        **Added:** the three free functions above plus `editor_page_row_height`, `editor_page_overlap_px`,
        `editor_pointer_rows_are_current`, `editor_page_target`, `editor_page_down_target`,
        `editor_page_metric_target`, `editor_page_base_line`, `editor_page_anchor_is_current`,
        `editor_page_remembered_target`, `record_editor_page_target`, `editor_page_history_is_stale`,
        `settle_editor_page_history`, `scroll_editor_to_list_offset`, `request_animated_editor_scroll_to_offset`,
        the `EditorPageTurn` enum and the four new struct fields.
      - **Tests replaced, not extended.** The two lattice tests were deleted; three new ones cover the new
        arithmetic: `a_page_step_is_one_viewport_less_the_overlap` (exact overlap kept, the step is the same
        distance on every page, and no step at all when the overlap would swallow the viewport),
        `a_page_target_lands_inside_the_block_that_contains_it` (the containing block plus the offset into it,
        a target outside the frame refused, a stale row degrading to a shorter page rather than a panic), and
        `two_page_offsets_are_the_same_only_within_a_sub_pixel`.
      - Guard PY57A **rewritten** (4901 → 7844 chars, 56 assertions) to extract the new bodies, including the
        three free functions via `toplevel()`. `cases.iteration-57.json` reworked to **83** cases: the 16 stale
        lattice anchors dropped, 41 new page cases added, the 42 still-valid cases from the other guards kept.
      - **The probe found one real hole, and it was in the guard, not the case.** First run `82/83`, the
        VACUOUS case being the down branch's `push(target)`. Cause: `record_editor_page_target` pushes `target`
        in **two** branches (the down branch and the else branch), so mutating only the down branch left the
        assertion satisfied by the other one — the "assertion weaker than the invariant its message names" trap.
        Fixed by making the guard pin the down branch's **sequence**
        (`push(current)` inside the `is_empty` guard, then `push(target)`), which is the actual invariant: the
        entry before the current one is where the reader *was*. Re-run: `non-vacuous 83/83`. The guard is now
        strictly stronger than before this pass.
- [x] Re-run all four gates + probe after refinement pass 4 and rebuild the zip.
      `bash -n` OK; audit `PASS=786 FAIL=0` (0 stderr noise); `cargo fmt --all --check` exit 0;
      clippy exit 0 (the only `warning:` line is the pre-existing `block`/`proc-macro-error2`
      future-incompat notice); `cargo test --workspace --locked` exit 0 (21 suites, **598** tests, 0 failed —
      597 − 2 lattice tests + 3 new); probe `non-vacuous 83/83`. Tree pristine (no `*.probebak`).
- [x] **Refinement pass 5 — the drift was still there, and the cause was the coordinate space.**
      The reader reported: *"still wrong — it drifts, especially after two scrolls and when trying to come
      back; you are summing and computing the heights with the offsets wrong — compute it all"*, plus a
      request for **more competent tests** and for **read-only mode**.
      - **Diagnosis (verified by reading gpui `list.rs`, not guessed).** `List::prepaint_items` places the
        item at the scroll top at `bounds.top() + padding.top - scroll_top.offset_in_item` (list.rs:812-813)
        and advances by `item.size.height` (list.rs:860); the editor list has **zero** padding; the row's
        `canvas` is `.absolute()` inset 0 inside a `.relative()` row, so `EditorPointerRowLayout::bounds`
        *is* the whole item box. So the geometry was arithmetically exact — the reader's "padding" hypothesis
        was **not** the cause, and the arithmetic is unchanged in that respect. What *was* wrong is where it
        was done.
      - **The real cause.** Substituting the paint rule into the old comparison
        (`target_y` vs `bounds.top()`, answer `target_y - anchor_top`) makes the anchor **cancel out**:
        `content(named) = content(frame) + (target_y - viewport_top)` = `content(frame) + step`. The page was
        measured from **wherever the frame was captured**, not from where the reader is. A frame one turn
        behind therefore names the position the reader is *already at* — no move — so
        `editor_page_down_target` returned `None` and the turn fell through to `editor_page_metric_target`,
        the **block-boundary** line estimate. Two consecutive turns moved by different distances. And the
        frame is routinely one turn behind: the rows are captured during prepaint and read on a later turn,
        and the tween scrolls to a new block every `EDITOR_SCROLL_TWEEN_FRAME` (14 ms) while frames land
        every ~16.7 ms. The gate that produced the switch was
        `editor_page_pointer_rows_are_current()` in `editor_page_target`'s down branch — so the drift was
        *designed* behaviour, not a slip.
      - **The fix.** `editor_page_offset_for_y` now rebases every row top on the **first painted row**
        (`rel(row) = row.top - rows[0].top` — a property of the document alone, so the frame's own scroll
        position cancels), reads the reader off the **witness** row
        (`reader = rel(witness) + current.offset_in_item`), and takes the step from there
        (`target = reader + (target_y - viewport_top)`). The witness must be painted or the turn is refused.
        The **currency gate is removed** from the down branch: a page down never switches mechanism. An
        anchor whose own height the target overshoots is deliberately **not** an error — the list turns
        `(item, offset)` into the linear position `top_of(item) + offset`, so an overshoot names a later
        block at exactly the right content distance. `editor_page_row_height` now prefers the new
        `editor_measured_row_height` (half-pixel-bucketed **mode** of the painted item heights) over the
        constant metric.
      - **Tests made competent, and proved to discriminate.** New `PageSim` harness mirroring
        `List::prepaint_items` (fixed block heights, `rows(snapshot)`, `content(offset)`, `offset_at(content)`)
        plus `page_frame_lags` = `[0, 0.3·step, step]` — a current frame, one animated frame behind, and a
        whole turn behind. `five_pages_down_and_five_pages_back_return_to_the_origin` walks five down and
        five back **at each lag**; `every_page_keeps_the_same_overlap` checks the kept distance at each lag;
        `a_page_step_is_the_same_distance_however_old_the_frame_is` asserts the named content position is
        identical across lags and that a frame which no longer covers the reader's block is **refused**.
        Mutating the arithmetic back to "measured from the frame" fails all three with exactly the reported
        symptoms (`moved 702, expected 742`; `kept 98, expected 58`; `named 3586, expected 3608`).
      - **Guard PY57A extended** (7844 → 10563 chars) to pin the rebasing closure, the witness read, the step
        from the reader, the witness's block-count bound, the offset from the anchor, the measured row height
        and its mode, **and** a negative assertion scoped to `editor_page_target` that neither
        `editor_page_pointer_rows_are_current` nor `editor_pointer_rows_are_current` appears in it — so the
        mechanism switch cannot come back. Verified by hand-mutation: replacing
        `reader + (target_y - viewport_top)` with `target_y - viewport_top` fails the guard.
      - **Read-only mode (request 9) implemented** — see section 1 row 9. `AppSettings::read_only_mode`
        (`#[serde(default)]`, so legacy files are not locked), third member of `editor_is_read_only`, a
        toggle that is *only* the flag + persist (no `invalidate_projection`, no `editor_list_document =
        None`, no `pending_scroll` — that absence is what the guard pins), the document-menu `checked_row`
        (estimated height 148 → 178), the trailing `icons::LOCK` in the breadcrumbs, and the two choke points
        that had been outside the lock: `apply_find_replacement` and `apply_spell_popup_result`.
      - **New guard PY57B** `the read-only lock refuses every editor change and shows the lock in the
        chrome`, and 13 new probe cases. `crates/core/src/session.rs` gained
        `read_only_mode_round_trips_and_defaults_off_for_legacy_settings`.
      - **ADR-0057 written** with an explicit `Supersedes:` section quoting the two ADR-0056 rules it
        replaces; ADR-0056 is accepted and therefore frozen, so the change lands in the new one.
      - Gates: `bash -n` OK; audit `PASS=787 FAIL=0`; fmt exit 0; clippy exit 0; tests **602**, 0 failed;
        probe `non-vacuous 102/102`.
      - **Durable lesson.** A measurement that is *arithmetically* exact can still be *semantically* wrong if
        it is taken in a coordinate space the frame owns. Rebasing on the first painted row costs one
        subtraction and makes the answer independent of *when* the frame was captured — which is the property
        a virtual list's stale frame demands. And a "fall back to a different method when the input looks
        stale" branch is a drift generator: two methods, two distances.

### Pass 6 — the animation was two mechanisms (round 6 of review)

The reader confirmed the *step* was fixed and reported two things left: drift when paging one way and then
the other, and — the sharper one — *"it animates and then slips back a couple of lines, i.e. it compensates
after the animation; it should compute where it is going correctly before the transition."*

- **Diagnosis, from the code and not from the arithmetic.** `start_pending_editor_scroll_tween` interpolated
  the travel through **source lines** (`editor_scroll_tween_line` → `scroll_editor_to_source_line`, which
  scrolls the *block containing* a line to the top) and then applied the real landing on the final frame
  (`if step == frames && let Some(landing) = request.landing`). Every frame but the last therefore sat on a
  block boundary while the landing is that boundary **plus up to a whole block**. The ease-out curve is
  concave, so its frame distances are non-increasing and its last frames move under a pixel — and then the
  final frame moved by up to a whole block. That is the slip, and it is why the reader described it as
  compensation *after* the animation.
- **Fix: one straight pixel line.** `ListOffset` reads as `top_of(item) + offset_in_item`, so an offset into
  a *single* item is a distance on the page. New `struct EditorPagePath { anchor, from, to }` with `at(eased)`;
  every frame — the last included — is `path.at(editor_scroll_eased(step, frames))`.
  `editor_page_down_path(current, step)` anchors on the item the list is scrolled to (the top of the path) and
  grows the offset by one page; `editor_page_up_path(destination, step)` anchors on the *destination's* item
  (again the top of the path) and shrinks the offset down onto it. **The anchor is always the top of the path
  so the offset never goes negative** — the list paints its leading overdraw by walking *upward* from
  `offset_in_item` and only ever *measures* those items (it never lays them out), so a negative offset leaves
  the screen above the anchor measured but unpainted.
- **`editor_scroll_eased` extracted** from `editor_scroll_tween_line` (which now calls it) so the pixel path
  and the source-line path put the same number in. The three callers with no landing/path (minimap click,
  `scroll_editor_to_top`, centred find/link jumps) are untouched.
- **Two smaller fixes behind the reversal drift.** (a) The page history's staleness key used
  `editor_page_row_height()`, which prefers the *measured* mode of the previous frame's painted heights — the
  right height for the overlap, the wrong one for a key, because it changes with *which blocks happen to be
  painted*. It now uses the split-out `editor_page_metric_row_height()` (a pure function of font size and UI
  zoom), so the history cannot clear itself while the reader sits still. (b) The down branch's staleness clear
  is gated on `editor_page_turn == EditorPageTurn::Idle`: mid-animation `anchors.last()` and
  `logical_scroll_top()` *always* disagree, so a second press during an animation used to rebuild the history
  from a mid-flight position the reader was never shown.
- **Order matters:** `page_editor_viewport` builds the path **before** `record_editor_page_target`, because a
  page up reads the position it returns to and the span of the turn that left it, and recording this turn is
  what pops that position.
- **Tests (three new).** `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` (both
  directions × three lags: begins on the reader, ends exactly on the landing, never leaves the span,
  frame distances non-increasing); `a_page_up_animates_from_the_reader_onto_the_remembered_position`
  (four down and back, same four properties, returns to the origin);
  `the_old_line_interpolation_slips_after_the_animation_ends` — the discrimination proof, asserting the
  distances *rise* on the final frame for the old mechanism, i.e. the negation of the first test. Confirmed
  by hand-mutation: halving the down span fails the first test with
  `down: frame 9 moved 371.5 after 3.56, so the turn is not decelerating`.
- **Guards.** New guard `a page turn animates along one straight pixel line`; the page-pair guard extended
  with the tween's path branch, its **ordering** against the source-line branch (index comparison — the branch
  order *is* the fix), the staleness key, the in-flight guard, the path-before-record ordering and
  `request.path = path;`. The bundled-docs guard now requires ADR-0057, ADR-0058 and their README lines.
- **ADR-0058 written**, `Supersedes:` quoting ADR-0056's "the interpolated frames travel through source
  lines". 18 new probe cases; four stale ones repaired (two anchors made ambiguous by the new tween, one
  anchor the rewrite deleted, one whose invariant a new case now carries).
- Gates: audit `PASS=788 FAIL=0`; fmt exit 0; clippy exit 0; tests **605**, 0 failed; probe
  `non-vacuous 119/119`.
- **Durable lesson.** *An animation whose last frame is computed differently from its other frames is not an
  animation with a small correction — it is two mechanisms, and the reader will see the seam.* The fix is
  never "make the correction smaller"; it is to express every frame, arrival included, as a point on one path.
  A corollary worth keeping: when a value is used both as a *measurement* and as a *staleness key*, check that
  the key does not depend on the thing being measured — a key that changes with the frame will clear state
  that is still valid.

### Exact code landmarks after the change (line numbers will drift — search the names)

- `TOPBAR_CONTROL_WIDTH/HEIGHT/ICON_SIZE` constants; `NORMAL_TOPBAR_HEIGHT = 40.0`;
  `PAGE_SCROLL_OVERLAP_LINES: f32 = 2.0`; `PAGE_SCROLL_HISTORY_LIMIT: usize = 64`.
- `rail_section_divider()` — module-level helper, the single spelling of the 1px rule.
- `editor_page_target_y(viewport_bottom, viewport_height, overlap_px)`,
  `editor_page_offset_for_y(rows, item_count, viewport_top, viewport_bottom, target_y, current)` and
  `editor_list_offsets_match(left, right)` — module-level free functions, the page arithmetic in **pixels**,
  unit-tested (the exact overlap, the same step on every page, no step when the overlap swallows the viewport,
  the containing block plus its pixel offset, a target outside the frame refused).
- `editor_scroll_eased(step, frames)` — the one ease-out curve, `1 - (1 - t)^3`; `editor_scroll_tween_line`
  calls it rather than inlining it, and the pixel path feeds it straight into `EditorPagePath::at`.
- `struct EditorPagePath { anchor, from, to }` with `at(eased)`, plus the free builders
  `editor_page_down_path(current, step)` and `editor_page_up_path(destination, step)`. **`anchor` is always an
  item whose top is at or above the whole path** — for a down that is the reader's item, for an up the
  destination's — so `offset_in_item` is never negative. Unit-tested: the turn begins on the reader, ends on
  the landing, stays inside the span, and decelerates.
- `editor_page_step_px(viewport)` — one page in pixels (`viewport_height - editor_page_overlap_px()`);
  `editor_page_path(direction, viewport)` — the turn's path, or `None` for a page up with nothing remembered.
- `editor_page_metric_row_height()` — the settings-derived row height, split out of `editor_page_row_height()`.
  **It is the page history's staleness key**; the measured height is only ever the overlap's.
- `enum EditorPageTurn { Idle, Travelling, Landed }` — where a page turn is in its life; `Landed` is the
  one-pump window in which the history has not been settled against the real layout yet.
- `render_topbar` — children: breadcrumbs, `render_editor_page_controls`, back, forward, git nav,
  more, focus. No sidebar toggle, no reading mode, no pane toggle.
- `render_document_breadcrumbs` — `trail` is `flex_1` + `justify_center` + `window_control_area(Drag)`.
- `top_vault_selector` — `max_w(TOP_CHROME_COLLAPSED_WIDTH)`, no `flex_1`, `git available` when
  `GitRepoState::Ready`.
- `status_sidebar_toggle` (`status-toggle-sidebar`), `status_right_pane_toggle`
  (`status-toggle-right-pane`) — both `RAIL_BUTTON_SIZE` + `RAIL_ICON_SIZE`, accent when active.
- `render_status` — `[pl][sidebar-toggle][divider][rail][flex_1 readout strip][pane-toggle][pr]`.
- `rail_open_vault_button` / `rail_flat_files_button` / `rail_git_changes_button` — active is
  `sidebar_visible && mode`.
- `render_editor_page_controls` / `page_control` / `scroll_editor_to_bottom` — page pair;
  `page_editor_viewport` → `editor_page_target` (down: `editor_page_down_target` measured from
  `editor_pointer_rows`; up: `editor_page_remembered_target`; either falls back to `editor_page_metric_target`)
  → `editor_page_path` (**built before the history is recorded**) → `record_editor_page_target` →
  `request_animated_editor_scroll_to_offset(target, path)` → the tween runs `path.at(editor_scroll_eased(step,
  frames))` on **every** frame, the last one restating `landing`; `editor_page_controls_enabled` asks the same
  target function twice; `tick` calls `settle_editor_page_history()`. `editor_page_lattice_index`,
  `editor_page_units`, `editor_visible_item_count` and `editor_page_target_source_line` no longer exist
  (deleted in pass 4).
- `minimap_should_reserve` — Auto arm starts with `!self.right_pane_visible()`.
- `render_git_history_popup` — `git_popup_right` (2 controls right of git; unchanged by the reorder).

### Things that WILL break if you touch them carelessly

- `render_git_history_popup`'s `git_popup_right` arithmetic is hand-computed from the cluster order.
  Adding/removing a topbar control to the right of Git means editing that sum.
- The `body()` extractor used by the audit guards stops at the next `\n    fn `, so a new method
  inserted *between* two guarded methods changes what a guard sees. Insert new methods at the end of a
  logical group, or update the guard. It does **not** find a column-0 `fn`, so a free function needs the
  separate `toplevel()` extractor (`s.index("\n}\n", start) + 3`) — without it the chunk runs to the last
  `}` in the file and every assertion in it becomes vacuous.
- A literal `'` anywhere inside a guard body — including in a comment ("a block's first line") — closes the
  `bash -c '…'` and the heredoc never starts. Run `bash -n scripts/source-audit.sh` before every audit.
- `NORMAL_TOPBAR_HEIGHT` is read by the git-history popup top, the document context menu anchor and the
  vault switcher popup top.
- The page step is a **distance, not a count**: `viewport_bottom - overlap_px`, turned into a `ListOffset`
  through the painted rows. Any change that reintroduces a count of items or of source lines brings the
  "one line kept, then the line is gone" artefact straight back, and the guard pins
  `const PAGE_SCROLL_OVERLAP_LINES: f32 = 2.0;` verbatim.
- The page history is the *only* way back. `editor_page_remembered_target` reads `checked_sub(2)`, so the
  stack must always hold the position the reader *was* at immediately before the current one — the down branch
  pushes `current` (once, and only when the stack is empty) and then `target`. PY57A pins that **sequence**,
  not just the presence of a push, because the else branch pushes a target too and would satisfy a weaker
  assertion.
- `settle_editor_page_history` must stay in `tick`. A `scroll_to` past the end is clamped by the list, so
  without the settle the history holds a position the reader was never shown and the next page up returns
  somewhere else. It is also why `EditorPageTurn::Landed` exists as a separate state: the correction can only
  run on the pump *after* the landing frame.
- **Every frame of a page turn must be a point on the same path.** The tween's `if let Some(path)` branch must
  stay *before* the source-line interpolation, and the last frame must restate `landing` rather than compute
  anything of its own. Any frame derived from a source line sits on a block boundary while the landing is that
  boundary plus up to a block, so the final frame becomes a correction and the reader sees the page slip after
  it has settled. PY57A pins the branch **order** as an index comparison for exactly this reason.
- **`EditorPagePath.anchor` must be the top of the path** (the reader's item for a down, the destination's for
  an up), so `offset_in_item` is never negative. The list paints its leading overdraw by walking *upward* from
  `offset_in_item` and only ever *measures* the items it finds there — it never lays them out — so a negative
  offset leaves the screen above the anchor measured but unpainted. An `offset_in_item` **larger** than the
  anchor's height is fine and load-bearing (the list reads `(item, offset)` as `top_of(item) + offset`).
- **The page history's staleness key must not read the frame.** It uses `editor_page_metric_row_height()`
  (settings-derived) and never `editor_page_row_height()` (which prefers the measured mode of the previous
  frame's painted heights). A key read from the frame changes with *which blocks happen to be painted*, so the
  history can clear itself while the reader sits still — and the next page up then goes to a block boundary
  from the line metric instead of to the remembered page.
- **The down branch's staleness clear must stay gated on `editor_page_turn == EditorPageTurn::Idle`.** During
  an animation `anchors.last()` and `logical_scroll_top()` always disagree, so an ungated clear rebuilds the
  history from a mid-flight position the reader was never shown.
- **`page_editor_viewport` must build the path before `record_editor_page_target`.** A page up reads both the
  position it returns to and the span of the turn that left it, and recording *this* turn is what pops that
  position off the stack.
- The mutation probe is a writer: it snapshots the mutated file per case and restores it, so **never edit a
  source file while a probe is running** — the restore silently reverts your edit. Same rule as the audit,
  and the probe must not run concurrently with an audit either.
