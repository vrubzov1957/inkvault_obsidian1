# InkVault — Iteration 60 worklog (working map)

**Baseline:** the end of iteration 59 (`docs/iteration_reports/inkvault-iteration-59-report.md`,
audit `PASS=805 FAIL=0`, 625 tests / 21 suites, probe `44/44`). Working tree = `cba950d` on `main`.

**Task:** six field reports, all UI-quality defects about surfaces iteration 57–59 touched (minimap,
spell-check, the settings sheet, wrapping, find/replace undo, read-only chrome).

**Jurisdiction:** the handbook (`docs/architecture/inkvault-implementation-foundation-handbook-v1.md`)
and every accepted ADR are the constitution. Nothing here changes a frozen rule except the one rule
called out in item 1, which lands as a **new** ADR carrying `Supersedes:` + a quote.

---

## The six reports, mapped to code

### 1. Minimap viewport marker: wrong visible height, and a jump at the end of the scroll

**Where.** `crates/app/src/ui/window.rs::minimap_viewport_rows` (≈16018) builds the marker's
`(viewport_start_row, viewport_end_row)`; `crates/app/src/ui/minimap.rs::render` (117) paints the
marker from them (`start_device`/`end_device`, `viewport_height` at 198–207).

**Mechanism (established).** The marker's *height* is
`(viewport_end_row - viewport_start_row)` visual rows. The span comes from
`crate::ui::minimap::stable_viewport_visual_span(snapshot, total_source_units, visible_source_units, top_source_units)`.

`visible_source_units` is `frame.visible_units`, which `editor_scrollbar_units` (19680) computes as
`(viewport_height / estimated_row).max(1.0).min(total_units)` — a count of **unwrapped rows read as a
count of source lines**. `stable_viewport_visual_span` then maps that many *source lines* through the
snapshot's wrap map into visual rows. On a note whose lines wrap, one source line is several visual
rows, so the mapped span is **larger than the number of rows the editor can actually show** — the
marker is too tall, and its height changes as different amounts of wrapping scroll into view. That is
both the reported wrong height and the reported "jump" (the marker's bottom edge moving as the span
changes).

**Fix (minimal, keeps the position authority untouched).** The viewport's extent is a *visual* row
count: one row of body text is `editor_page_metric_row_height()` px (the same settings-derived pitch
`editor_scrollbar_units` uses), so the viewport covers `viewport_height / editor_page_metric_row_height()`
rows. Take `span = min(source_unit_span, visible_visual_rows)`. The source-unit mapping can only
*over*-count the viewport's rows (every source line is ≥ 1 visual row), so the smaller of the two is the
honest extent; on an unwrapped note the two are equal and nothing moves. The marker's **position**
(`start`) is unchanged, so the scrollbar-thumb lock (`follow_window_start`'s `marker_fraction` regime,
ADR-0044) is untouched.

**Guarded by:** the iteration-26 guard asserts `minimap_viewport_rows` still contains
`stable_viewport_visual_span` and no `.bounds_for_item(` — both stay true, so that guard is not amended.

**Known residual.** The `at_real_bottom` snap (`editor_scrollbar_frame_units` → `progress = 1.0`,
`top_source_units = total - visible`) is deliberately **not** touched: it is the scrollbar's own
document-end claim and the memory records that changing it without a frame to observe is guessing. The
new span removes the height *fluctuation*; if a residual end-of-scroll snap survives it is that snap and
must be diagnosed separately.

### 2. Spell-check must not underline links

**Where.** `crates/app/src/ui/editor_block.rs::prepare_with_document_language` (162), the
`visible_misspellings` block at 344–367; the wave is applied in `push_composed_highlights` (663–672).
The link underline is set in `base_highlight` (556–567).

**Mechanism (established).** `decorations.misspellings` are whole-document source ranges from the
platform scan (`crates/app/src/spellcheck.rs`), with no notion of Markdown structure. A misspelled word
inside a link label (a `TextStyleId::Link` run — `builder.rs::project_wikilink` 1289/1291,
`project_markdown_link_or_image` 1365) therefore gets the red wave, and the wave *replaces* the link's
plain underline. The code comment at 556–560 states this as intended ("a misspelled link still reads as
a misspelling"); the field report reverses that.

**Fix.** Add `style == TextStyleId::Link` to the early-out that already skips `Code` runs, so a link run
never carries the wave; the link keeps its own underline and colour. Update the 556–560 comment.

### 3. Turning system spell-check off in Settings jumps the editor position up

**Where.** `crates/app/src/ui/window.rs::apply_to_workspace` (2557). The spell-check toggle is the
settings row at 4159–4175.

**Mechanism (established).** `apply_to_workspace` unconditionally calls
`workspace.editor.invalidate_projection(); workspace.editor_list_document = None;
workspace.editor_list_revision = None;` (2585–2587) — so the list is rebuilt and loses its offset — but
only sets a scroll anchor when `reading_changed` (2588–2590) or `zoom_changed` (2591–2593). A
spell-check toggle changes neither, so no anchor is armed and the list comes back at the top. It is not
spell-check-specific: every setting that is neither reading mode nor zoom (show source, editor width,
line numbers, minimap mode/width, tree sort, …) has the same defect; spell-check is the one the field
report noticed because nothing else about the note changes.

**Fix.** The `else if zoom_changed` becomes a plain `else`, so the top *block* index is re-armed for
every non-reading-mode change (`zoom_changed` is still read for `set_rem_size`, so it stays live).

### 4. Wrapping a long line that contains a `//` link leaves the slashes left of the visual alignment

**Where (candidates examined).**
- editor hanging indent: `editor_block.rs::hanging_prefix_byte` (487) /
  `leading_indent_prefix_byte` (494), consumed in `window.rs::render_editor_block` (35877–35929) as a
  `flex_none` prefix + `flex_1` wrapping body.
- GPUI's own wrapper: `gpui-0.2.2/src/text_system/line_wrapper.rs` (`is_word_char` does **not** include
  `/`, so every `/` is a break candidate) and `line_layout.rs::compute_wrap_boundaries` (128).
- minimap wrap: `minimap/worker.rs::wrap_styled_chars` (347) with `continuation_indent` (305–310);
  raster placement `minimap/rasterizer.rs::paint_minimap_row` (210–231).

**Status: PARTIAL — mechanism not confirmed.** Reading the code, every one of these paths resets the
wrapped row's x to the *layout's* left edge (`WrappedLine::paint` → `aligned_origin_x` returns
`origin.x` for `TextAlign::Left`; the minimap's `flush` sets `column = continuation_indent` and cells can
only be pushed at `column >= continuation_indent`), so no glyph can be drawn left of the alignment
column by construction. That means either (a) the row is *not* taking the hanging-prefix split for the
inputs in question (a `hanging_prefix_byte` of `None`/`0`, e.g. a line whose first visible byte is the
URL), or (b) the artifact is the link **underline**, not the glyphs — `paint_line` finishes a
wrap-spanning underline at `underline_origin.x -= max_glyph_size.width.half()` when it sits exactly on a
boundary, i.e. half a glyph to the **left** of the row start.

**Next step (needs a repro, not a guess).** Capture the exact source line from the field, then: for (a)
add a temporary trace of `hanging_prefix_byte` for that block; for (b) check whether the link spans the
wrap boundary. Do **not** change the geometry blind — the memory's rule is "make the answer invariant to
it, or refuse rather than guess", and a speculative change here can move every wrapped row.

### 5. `Cmd+Z` after a single find-bar replace must navigate to the change

**Where.** `window.rs::apply_find_replacement` (15095) → `document.editor.apply_batch_as_transaction`
(`crates/core/src/document/editor_adapter.rs`), and `window.rs::edit_history` (20852).

**Mechanism (established).** `apply_find_replacement` applies the replacement as one transaction but
records no location. `edit_history(true)` calls `document.editor.undo()` (`editor_adapter.rs:925`), which
restores the *pre-edit cursor* — i.e. wherever the caret happened to sit — and then
`sync_reveal_to_active_cursor` only moves `reveal_line`. So after an undo of a replace the reader is left
at the old caret, not at the text that came back. The field report asks for the change site, and only for
a **single** replacement (a replace-all has no one site).

**Fix.** Remember the change site on a single replacement and use it for the next undo, and only when
that undo actually undoes that replacement:
- new field `pending_replace_undo_reveal: Option<ReplaceUndoReveal { document_id, revision, offset }>`;
- set in `apply_find_replacement` when `ranges.len() == 1`, from `ranges[0].start` and the outcome's
  `revision`;
- in `edit_history`, take it, keep it only if the document and its *current* revision match the anchor
  (any intervening edit bumps the revision, so a later undo cannot claim it), and after a successful undo
  reveal the offset through the existing centred-scroll path (`pending_centred_scroll_offset`, the same
  mechanism the find bar's own hit uses), skipping the scroll when the row is already on screen.
- redo clears it.

### 6. Read-only mode should tint the top bar slightly purple

**Where.** `window.rs::render_topbar` (26106): `left_chrome` and `controls` paint `BG_TAB`, the outer bar
paints `BG_TAB_BAR` (26199–26211). The lock itself is `AppSettings::read_only_mode`
(`crates/core/src/session.rs:320`), the third member of `editor_is_read_only()` (15804, ADR-0057).

**Mechanism.** No read-only signal exists on the chrome; the only cue is the 12 px lock glyph in the
breadcrumbs (ADR-0057).

**Fix.** A fixed translucent-purple overlay composited over the bar's own surface with `Rgba::blend`, so
the theme's surface still shows through and the tint reads the same in every theme. It is deliberately
**not** a theme role: the point of the tint is that it is the *same* unmistakable signal everywhere, so
it must not be a surface a theme can repaint. Applied to `left_chrome`, `controls` and the outer bar so
no opaque child covers it. Gated on `self.app.settings.read_only_mode` (the lock the report names, the
menu toggle) — not on reading mode, which has its own rendered signal.

---

## Files this iteration will touch

| File | Item | What |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1, 3, 5, 6 | minimap span; settings anchor; replace-undo anchor + reveal; topbar tint |
| `crates/app/src/ui/editor_block.rs` | 2 | link runs never carry the misspelling wave |
| `crates/app/src/ui/shell.rs` | 6 | `READ_ONLY_TOPBAR_TINT` |
| `scripts/source-audit.sh` | all | new guards (one per item) + the bundling guard |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-60.json` | all | probe cases |
| `docs/adr/0065-…md` + `docs/adr/README.md` | all | the decision record |
| `docs/iteration_reports/inkvault-iteration-60-report.md` | — | the report |

## Verification plan (the four gates, plus the probe)

1. `bash -n scripts/source-audit.sh` before every run.
2. `bash ./scripts/source-audit.sh` → expect `PASS=810 FAIL=0` (805 + 5 new).
3. `cargo fmt --all` (before pinning any source text in a guard), then `cargo fmt --all --check`.
4. `cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0 (capture `$?` directly;
   `PIPESTATUS` is unset under zsh).
5. `cargo test --workspace --locked` → 0 failed.
6. `python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py scripts/source-audit.sh
   <abs>/cases.iteration-60.json --root .` → non-vacuous on the **first** run.
7. `cargo deny` → **not-run** (not installed).

## Status board (final)

| # | Item | Status |
|---|---|---|
| 1 | minimap marker height | **DONE** — extent is the viewport's own row count (`min` with the mapped span); position, thumb and `at_real_bottom` untouched |
| 2 | no spell wave on links | **DONE** — `TextStyleId::Link` excluded beside `Code`; comment corrected; test |
| 3 | settings toggle keeps position | **DONE** — `else if zoom_changed` → `else`; every non-reading-mode change re-arms the top block |
| 4 | `//` wrap alignment | **OPEN** — mechanism not reproducible from the source; two candidates + repro needs recorded; no change made |
| 5 | undo-after-replace navigates | **DONE** — `ReplaceUndoReveal` set on a single replace, consumed by the next matching-revision Undo, revealed centred |
| 6 | read-only topbar tint | **DONE** — fixed translucent violet over the bar's own surface via `topbar_surface` |

## Gates (final)

* `bash ./scripts/source-audit.sh` → `SUMMARY: PASS=811 FAIL=0` (baseline 805, +6 guards), no stderr noise.
* `cargo fmt --all --check` exit 0 · `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0.
* `cargo test --workspace --locked` → 21 suites, **627 tests, 0 failed** (baseline 625; the two new tests are the minimap extent and the link wave).
* `python3 -u guard_probe.py scripts/source-audit.sh …/cases.iteration-60.json --root .` → `non-vacuous 18/18` on the **first** run (6 guard labels, 18 cases).
* `cargo deny` → **not-run** (not installed).
* Tree verified pristine after the probe: no `*.probebak`, `git status --porcelain` shows only the intended changes.

## Two things the next iteration should read first

* **Item 4 is open.** Two candidate mechanisms, each with the repro it needs: (a) the block does not take
  the hanging-prefix split (`hanging_prefix_byte` `None`/`0`) — trace it for the field's exact line;
  (b) GPUI's `paint_line` finishes a wrap-spanning underline at `underline_origin.x -=
  max_glyph_size.width.half()`, half a glyph **left** of the row start — check whether the link spans the
  boundary. Do not change the wrap geometry without one of these confirmed.
* **The thumb and the marker can now differ in height on a wrapped note** (ADR-0065 consequences). The
  fix, if it matters, is a wrap-aware *thumb* extent that does not read the async snapshot — not moving
  the marker back.
