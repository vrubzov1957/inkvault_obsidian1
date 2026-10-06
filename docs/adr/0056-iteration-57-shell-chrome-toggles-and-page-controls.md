# ADR-0056 — Iteration 57: the shell toggles move to the bottom bar, the vault selector becomes text-sized, and the scroll control becomes a page pair

**Status:** accepted

## Context

Iteration 55 made the bottom bar the single full-width strip that carries the mode rail, and iteration 56
made the whole shell build on Windows. Using those builds exposed eight chrome defects that all share one
cause: controls were placed by what the code had room for rather than by what they describe.

* The left-sidebar toggle sat in the topbar, one row away from the panel it opens, and it was the only
  control in the topbar with no active state — so "the sidebar is open" was not readable from the shell.
* The right-pane toggle sat in the topbar too, in a cluster of five controls, while the pane it opens is a
  column of the body.
* The history back/forward arrows were the first two children of the topbar, so the bar read as
  "navigation, then document", and the document controls were pushed into the middle.
* The "scroll to top" control was one-directional and conditional on already being scrolled, which is
  exactly the state in which it is not the control a reader needs.
* The first cut of the page pair measured its step with `ListState::scroll_by(viewport_height)`. That is
  the list's *measured-height* space, which counts only the items that have been laid out: the virtual
  list measures the viewport plus `EDITOR_LIST_OVERDRAW_PX` (96 px) and leaves every other item at zero
  height, so a seek that walked past the measured region resolved against a summary that had stopped
  growing and the page landed a few lines down instead of a screenful. The same cut moved the viewport
  instantaneously, so a page turn was indistinguishable from a jump — the only animation in the pair was
  the `Shift` edge jump.
* The second cut measured a page as "the top plus however many lines the painted rows add up to". That
  made the landing position a function of the measured row heights, which drift by fractions of a line as
  rows are re-shaped, so consecutive pages started on different fractions of a line — "it lands somewhere
  slightly different every time" — and a page down followed by a page up did not return to the line it
  started from. It also left no overlap at all: the new screen began on the line *after* the last visible
  one, so a page turn had nothing tying it to the screen before it and the reader lost the thread.
* The third cut fixed the drift with a lattice but sized a page with the constant metric the scrollbar thumb
  is sized from (`editor_scrollbar_units`, i.e. viewport height ÷ an assumed 29 px row). That is the right
  question for a thumb, which only needs an extent, but it is not the unit the step moves in:
  `scroll_editor_to_source_line` moves *blocks*, and a soft-wrapped source line is one block several rows
  tall while a heading, a table row and a code line are each taller than body text. "Viewport ÷ one row"
  therefore counted blocks that were not on screen, the page moved further than a screen, and the previous
  screen's last lines were gone — the overlap the step exists to leave behind was consumed by the overshoot.
* The fourth cut fixed the overshoot by counting a page in blocks, and that is where the defect became
  visible as a *category* error rather than a calibration one. A page is not a count of anything: it is a
  distance on the screen. A block is a heading one moment and a four-line paragraph the next, so "N blocks"
  is a different number of pixels on every screen — the overlap came out as one line on one turn and nothing
  on the next. And because the step was a lattice *over items*, the position a page up returned to was
  recomputed from the current top rather than remembered, so a down-then-up round trip could settle a
  fraction of a line away from where it started. The reader's report was exact: one line stays, page down
  again and the line is visually gone, page back and the view is at a different offset.
* Reading mode had two entry points (a topbar book and the document `⋯` menu) and the toolbar one was the
  least discoverable.
* The vault selector stretched across a fixed strip whose width mirrored the sidebar, with a vertical rule
  at its right edge that read as "the sidebar starts here" although the sidebar begins one row lower. It
  also carried a disclosure triangle for a popup the whole control already opens.
* The topbar was 48 px with 15/16/16/17 px glyphs in 28×28 and 36×30 boxes, which is five weights where
  the design has one.
* `MinimapMode::Auto` reserved the minimap's width whenever the document was long enough, without
  consulting the other surface that asks for the same width.

## Decision

The bottom bar owns both panel toggles, and each sits at the end nearest its panel: the sidebar toggle
leads the bar (before the mode icons it opens onto, behind the same one-pixel rule the rail draws before
its plugin modes) and the right-pane toggle closes it, after the readouts. Both are lit with the accent
while their surface is on screen, both are `RAIL_BUTTON_SIZE` controls with `RAIL_ICON_SIZE` glyphs, and
neither is a `rail_button`: they are chrome, have no persisted position, and must never be reorder drop
targets. The rule between the sidebar toggle and the rail is emitted by one helper
(`rail_section_divider`) that the rail's own system/plugin rule also uses, so the two cannot drift.

The rail's active state becomes `sidebar_visible && sidebar_panel_mode == X` for the tree, flat-files and
git-changes entries. Clicking any of them still reveals the panel, so the click sets the mode and the
accent reports the visibility.

The topbar keeps the vault selector as its whole left chrome, sized to the vault's own name with
`TOP_CHROME_COLLAPSED_WIDTH` as a ceiling and no disclosure triangle, with a faint `git available` label
when `GitRepoState::Ready`. The right edge of that chrome loses its border. The bar's flexible child is
the breadcrumb, which is the first child and centres its own content; the two-control page pair follows
it, and the history stack closes the cluster to the *right* of the pair. The page pair is present whenever
a document is open rather than only when scrolled, and each half dims — keeping its box and its glyph, so
the pair never reflows — when its own move is no longer possible.

A page turn is a **screen distance in pixels**, never a count of items and never a count of source lines. Its
target is one viewport less the overlap, expressed as a y in the list's own coordinate space
(`editor_page_target_y`) and turned into a `ListOffset` through the rows the previous frame painted
(`editor_page_offset_for_y`): the target names the painted block that *contains* it, plus the pixel offset into
that block. `ListOffset` is `(item, pixels into item)`, so a page can land in the middle of a block instead of
on a boundary, and the overlap is a real distance rather than whatever was left over. The overlap is
`PAGE_SCROLL_OVERLAP_LINES` (2) lines multiplied by `editor_page_row_height()` — the same line metric the
scrollbar thumb is sized from — so it tracks the editor font size and the UI zoom, and it is identical on every
page. Down is measured from the frame and is refused at the document end, where the list would clamp a request
past the end rather than move.

Reversibility is a separate problem and gets a separate answer. A page-up target is *above* the viewport, so the
virtual list has never painted it and no arithmetic over the current frame can name it; positions are therefore
**remembered** in a stack (`editor_page_anchors`), pushed on a page down and popped on a page up, so a page up
returns to a recorded position instead of recomputing one. A `scroll_to` is a request — near the end of a
document the list rewrites a request past the end to the last full screenful — so after each turn has landed
(`EditorPageTurn::Landed`) the pump settles the top of the stack against the `logical_scroll_top` the list
actually laid out. A manual scroll between two turns clears the stack: a remembered position the reader has left
is not a way back. When there is no current frame to read — the first frame after a jump, or a turn still in
flight — either direction falls back to a line estimate (`editor_page_metric_target`) so the pair stays live
instead of flickering; that estimate lands on a block boundary, which is the most the line metric can say, and
the reader's next page down is measured from the frame that lands there.

The move is animated through the shared editor scroll tween (`request_animated_editor_scroll_to_offset` +
`start_pending_editor_scroll_tween`): the interpolated frames travel through source lines and the **last frame
lands on the requested offset**, because a page turn's landing position is what the next turn measures from.
`Shift`+click still jumps to the very top or the very bottom (`scroll_editor_to_top` /
`scroll_editor_to_bottom`). Reading mode leaves the topbar and keeps the document `⋯` menu entry.
The bar is 40 px tall and every control in it is 32×28 with a 15 px glyph (`TOPBAR_CONTROL_WIDTH/HEIGHT`,
`TOPBAR_ICON_SIZE`); `EDITOR_TOOLBAR_CONTROL_SIZE` is retired.

`MinimapMode::Auto` returns false while the right pane is visible. `Always` is unaffected.

## Consequences

* The topbar's height is load-bearing for the git-history popup's top offset and the document context
  menu's anchor, so both move with `NORMAL_TOPBAR_HEIGHT`. The git popup's right offset is recomputed
  from the new cluster (two controls to the right of Git) instead of the old five-control arithmetic.
* The topbar's left chrome no longer mirrors the sidebar's width, so the bar's own left region and the
  sidebar's top edge no longer align. That alignment was never a promise; the bar is a separate row.
* `scroll_editor_to_bottom` is a direct move rather than the animated tween the top uses: "the bottom" is
  a destination, and `ListState::scroll_to` past the last item is the documented way to express it (the
  list lays out from the requested top, finds nothing below, and walks upward until the viewport fills).
  It therefore does not write `top_visible_line`; the next live-view capture publishes the real top.
* The page step must never go back to `scroll_by`. A page is a distance on the screen, and `scroll_by`
  resolves through the list's *measured-height* summary: only the laid-out items count (the viewport plus
  `EDITOR_LIST_OVERDRAW_PX` = 96 px) and every other item is height 0, so a pixel seek past that region
  resolves against a summary that has stopped growing and lands short. Asking the list to scroll *by* pixels
  is the same defect the scrollbar thumb had before iteration 51 gave it a stable authority.
* The step is a pure function of the viewport and the overlap, so it is unit-tested without a window.
  `a_page_step_is_one_viewport_less_the_overlap` pins that exactly `overlap` pixels of the previous screen
  stay on screen, that the step is the same distance on every page (the arithmetic never consults the
  content), and that a viewport the overlap would swallow yields no step at all rather than a negative one.
  `a_page_target_lands_inside_the_block_that_contains_it` pins that the target names the painted block that
  contains it plus the offset into that block, that a target outside the frame is refused rather than
  guessed, and that a row naming a block the list no longer has degrades to a shorter page instead of
  panicking. `two_page_offsets_are_the_same_only_within_a_sub_pixel` pins the position comparison. The
  arithmetic lives in the free functions `editor_page_target_y`, `editor_page_offset_for_y` and
  `editor_list_offsets_match`.
* A page-up target cannot be computed, only remembered. The list paints the viewport plus its overdraw, so
  everything above the viewport has no geometry at all; the page history is what makes the step reversible,
  and it is settled against the position the list actually laid out because a request past the end is
  clamped. A stale history — the reader arrived by the wheel, a find hit, a caret reveal or a document
  switch — is discarded rather than trusted, and the row geometry a page is measured against is part of the
  history's validity, so a resize or a font-size change invalidates it.
* The page step's enabled state is the *same question* as its target: `editor_page_controls_enabled` asks
  `editor_page_target` in each direction and lights the half that names a position. A lit control can
  therefore never be the one that does nothing, and a dimmed one is never a move that was dropped. Deriving
  the two separately is how the pair could disagree with the step it triggered.
* `icons::BOOK_OPEN` is retired with its only caller. `book-open.svg` stays registered in `assets.rs`
  because `assets::tests::every_bundled_icon_file_is_registered` walks the icon directory; a registered
  file with no constant is legal, the reverse is not.
* Both toggles are outside the `show_status_bar` gate, like the rail: each is the only way to reach its
  panel. The bar's flexible child is now the readout strip itself (always present, contents gated), which
  is what keeps the pane toggle pinned right when the readouts are off.
* In editor focus mode the bar is hidden, so the toggles are hidden with it. That is consistent: focus
  mode owns the whole width and hides the sidebar and the right pane regardless of their settings.

## Verification

* `scripts/source-audit.sh` guards, each proving a renderer's arrangement rather than a name:
  `the editor page controls turn one animated page and jump to the edge on shift` (which extracts the pair,
  the control, the step, the target, the overlap metric, the pixel target resolver, the remembered page
  history and the enabled test, and refuses `scroll_by` inside the step),
  `the top-left chrome is the vault selector alone and the folder button is gone` (which also pins the
  history stack to the *right* of the page pair),
  `the vault selector is text-wide, capped, git-labelled and has no disclosure triangle`,
  `the bottom bar leads with the sidebar toggle and closes with the right-pane toggle`,
  `the rail lights a mode icon only while the sidebar is on screen`,
  `the bottom bar reuses the rail section divider before the sidebar toggle`,
  `the auto minimap yields to the right pane`,
  `the top command bar is shorter with one control box and one glyph size`,
  `the reading-mode glyph is retired with the control that used it`, and the amended
  `the status-bar setting gates the readouts and never the rail or the panel toggles` and
  `global reading mode is persisted and exposed by the document context menu`.
  Each was proven able to fail with `guard_probe.py` (`cases.iteration-57.json`).
* `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check` and
  `cargo test --workspace --locked`.
