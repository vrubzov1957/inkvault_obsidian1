# InkVault — Iteration 60 report

**Date:** 2026-10-09
**Status:** PARTIAL — five of the six field reports are fixed, guarded and probed; the sixth (a `//`
link at a wrap boundary) could not be reproduced from the source and is recorded as open rather than
"fixed" with a guess.

Baseline: the end of iteration 59 (`docs/iteration_reports/inkvault-iteration-59-report.md`, audit
`PASS=805 FAIL=0`, 625 tests across 21 suites). The working map for this iteration — every code location,
the reconnaissance that established what was already true, and the status of each item — is
`docs/working/inkvault-iteration-60-worklog.md`.

One ADR records the decisions:
`docs/adr/0065-iteration-60-the-minimap-marker-extent-and-four-ui-corrections.md`. It **supersedes**
one rule in ADR-0039 (the minimap marker's extent "always comes from the stable source-line estimate")
and one rule in ADR-0042 ("it is the plain underline the misspelling overlay later replaces with its red
wave — so a misspelled link still reads as a misspelling"), quoting each.

## What was done

### 1. The minimap marker's extent is the viewport's own row count (report: wrong visible height + end jump)

`minimap_viewport_rows` built the marker's height from `stable_viewport_visual_span(...)`, whose input
`visible_source_units` is `viewport_height / estimated_row` — **a count of unwrapped rows read as a count
of source lines**. The helper then maps that many *source lines* through the snapshot's wrap map, and a
wrapped source line is several visual rows, so on a wrapped note the marker was taller than the region the
editor can actually show — and its height changed as different amounts of wrapping scrolled into view,
which is the "jump" at its bottom edge.

The viewport's extent is now measured in the visual rows the minimap's vertical geometry is built from:
`viewport_height / editor_page_metric_row_height()` (the same settings-derived pitch
`editor_scrollbar_units` uses). New `ui::minimap::viewport_marker_visual_span(source_unit_span,
visible_visual_rows)` returns `min(...).max(1.0)` — the map can only over-count the viewport's rows, so
the smaller value is the honest extent, and on an unwrapped note the two are equal and nothing moves.

The marker's **position**, the scrollbar thumb, the `at_real_bottom` snap and the drift-window lock are
untouched. One consequence is recorded in the ADR: the thumb and the marker can now differ in *height* on
a wrapped note, because the thumb must not read the asynchronous snapshot (that is the flicker ADR-0039
exists to prevent) while the marker may.

### 2. A link is never waved as a misspelling (report: error highlighting should not apply to links)

`decorations.misspellings` are whole-document source ranges from the platform scan, which knows no
Markdown structure, so a flagged word inside a link label got the red wave — and the wave *replaced* the
link's own underline, the only cue that makes a link a link. `prepare_with_document_language` now excludes
`TextStyleId::Link` runs exactly as it already excluded `Code` runs, and the `base_highlight` comment that
claimed the wave replaces the link underline is gone.

### 3. A settings change keeps the editor's top (report: turning spell-check off jumped the position up)

`apply_to_workspace` rebuilds the editor list unconditionally (`invalidate_projection`,
`editor_list_document = None`), which drops its scroll offset, but armed a scroll anchor only when the
change was reading mode or zoom. A spell-check toggle is neither, so turning system spell checking off
scrolled the reader to the start of the note. The `else if zoom_changed` is now a plain `else`: every
non-reading-mode change re-arms the top block. The defect was never spell-check-specific — show source,
editor width, line numbers, minimap mode/width and tree sort had it too.

### 4. The Undo that follows a single find-bar replacement returns to the change site

`EditorAdapter::undo` restores the pre-edit **cursor** as well as the rope, so undoing a replacement left
the reader wherever the caret happened to sit. A single replacement now records
`ReplaceUndoReveal { document_id, revision, offset }`, and `edit_history` consumes it for the next Undo,
revealing the offset through the same centred scroll the find bar's own hit uses. The revision is part of
the anchor so any intervening edit invalidates it; a replace-all records nothing, because a change spread
over the whole note has no one site to return to.

### 5. Read-only mode tints the top bar

The lock's only chrome signal was a 12 px breadcrumb glyph. The bar's three grounds are now painted through
`shell::topbar_surface(token, read_only)`, which composites a fixed translucent violet
(`READ_ONLY_TOPBAR_TINT`, `#8250DF` at 16 %) over the theme's own surface with `Rgba::blend`. It is
deliberately not a theme role — the point is a signal that is the same in every theme — and it is gated on
`AppSettings::read_only_mode` (the menu lock), not on reading mode. Paint-only: no layout, no state.

### 6. The `//` wrap report is OPEN, not fixed

Every path that could place a glyph left of the alignment column resets the wrapped row to the *layout's*
left edge by construction: GPUI's `aligned_origin_x` returns `origin.x` for left-aligned text, and the
minimap's `wrap_styled_chars` sets `column = continuation_indent` on every flush and can only push cells at
`column >= continuation_indent`. The report therefore could not be reproduced from the source. Two
candidate mechanisms are written down with the repro each needs (a block that does not take the
hanging-prefix split; GPUI's wrap-boundary underline half-glyph shift in `paint_line`). **No change was
made** — a speculative one would move every wrapped row, and this repo's rule is to refuse rather than
guess. See the worklog, item 4.

## Changed / new files

| File | Item | What and why |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1 | `minimap_viewport_rows`: extent from the viewport's own row count, composed through the new helper. |
| `crates/app/src/ui/minimap.rs` | 1 | New `viewport_marker_visual_span` + its regression test. |
| `crates/app/src/ui/editor_block.rs` | 2 | `TextStyleId::Link` excluded from the misspelling overlay; comment corrected; regression test. |
| `crates/app/src/ui/window.rs` | 3 | `apply_to_workspace`: the non-reading-mode branch always re-arms the top block. |
| `crates/app/src/ui/window.rs` | 4 | `ReplaceUndoReveal` + `pending_replace_undo_reveal`; set in `apply_find_replacement`, consumed in `edit_history`; new `reveal_editor_source_offset`. |
| `crates/app/src/ui/window.rs`, `crates/app/src/ui/shell.rs` | 5 | `READ_ONLY_TOPBAR_TINT` + `topbar_surface`; the top bar's three grounds painted through it. |
| `scripts/source-audit.sh` | — | Six new guards (`PY60A`–`PY60E` + the bundling guard). |
| `docs/adr/0065-…md`, `docs/adr/README.md` | — | The decision record. |
| `docs/working/inkvault-iteration-60-worklog.md` | — | The working map. |

## Checks

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=811 FAIL=0`, 0 `FAIL` lines, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **627 tests, 0 failed** (baseline 625) |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u guard_probe.py scripts/source-audit.sh …/cases.iteration-60.json --root .` | `non-vacuous 18/18` on the **first** run |

`cargo check --workspace --all-targets --locked` was run first and exited 0.

Guards added (`scripts/source-audit.sh`):

* **`Iteration 60 the minimap marker extent is the viewport row count and not the wrapped source-unit span`** (`PY60A`) — the `visible_visual_rows` term from `editor_page_metric_row_height()`, the composition through `viewport_marker_visual_span`, the unchanged `(start + span).clamp(start, total_visual)` end, and that no `.bounds_for_item(` appears; plus the helper's two named authorities, its `min`, and its regression test.
* **`Iteration 60 a link keeps its underline and is never waved as a misspelling`** (`PY60B`) — the `|| style == TextStyleId::Link` exclusion beside the `Code` one, the link underline still set, the superseded "the misspelling overlay later replaces with its red wave" comment gone, and the regression test.
* **`Iteration 60 a settings change keeps the editor top instead of snapping to the start`** (`PY60C`) — the reading-mode branch unchanged, the unconditional `else` re-arming `pending_scroll_line`, no `else if zoom_changed`, and the list rebuild still there.
* **`Iteration 60 the undo after a single find-bar replacement returns to the change site`** (`PY60D`) — the `ReplaceUndoReveal` struct's three fields and its initialiser; `apply_find_replacement`'s `match ranges` with the single-range arm; `edit_history`'s `take`, its revision test, its reveal call and the sync; and `reveal_editor_source_offset`'s centred scroll and on-screen skip.
* **`Iteration 60 read-only mode tints the top bar`** (`PY60E`) — the fixed `READ_ONLY_TOPBAR_TINT`, `topbar_surface`, the `base.blend(...)` composition, `self.app.settings.read_only_mode`, the helper call, and that all three top-bar grounds go through it (two `BG_TAB` and one `BG_TAB_BAR`, with no bare `.bg(BG_TAB)`/`.bg(BG_TAB_BAR)` left).
* **`Iteration 60 decision record and report are bundled`** — the ADR file exists, is listed in `docs/adr/README.md`, carries a `Supersedes:`, and the report exists.

Unit tests added: `ui::minimap::the_marker_extent_is_the_viewport_row_count_on_a_wrapped_note` and
`ui::editor_block::a_link_keeps_its_underline_and_is_never_waved_as_a_misspelling`.

## Build / run / manual verification

```bash
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
cargo build --release && ./target/release/inkvault
```

Manual checks (no automated harness can reach them — this repo has no gpui test harness):

1. Open a note long enough to wrap, with the minimap on. The viewport marker's height must match the
   visible portion and must not change size while scrolling; it must not grow at the end of the note.
2. Put a misspelled word inside a link label and inside a bare URL. Neither may be waved; the link
   underline stays.
3. Scroll into the middle of a long note, open Settings, toggle **System spell checking**. The editor must
   not move.
4. Find a phrase with `Cmd+F`, replace one hit, then `Cmd+Z`. The viewport must centre on the restored
   text. Then replace-all and `Cmd+Z`: the viewport must not be moved to an arbitrary hit.
5. Toggle read-only mode from the Document menu. The top bar must take a faint purple cast, and the
   layout must not shift.

## Known limitations

* **The `//` wrap report (item 6) is open.** It is not fixed; the worklog records the two candidate
  mechanisms and the repro each needs.
* **The scrollbar thumb and the minimap marker can differ in height on a wrapped note.** Deliberate; the
  reasoning is in ADR-0065's consequences.
* **The minimap's `at_real_bottom` snap is untouched.** If a residual end-of-scroll snap survives, it is
  that snap, not the extent, and it needs its own diagnosis with a frame to observe.
* **`cargo deny` was not run** (not installed). It is reported as `not-run`, never as passing.
* Items 1, 3, 4 and 5 are behavioural changes no automated test in this repo can exercise end to end
  (no gpui test harness; `TestAppContext` appears nowhere). The guards pin the structure; the reader's
  rebuild confirms the behaviour.

## What matters next

1. **Reproduce item 6.** Get the exact source line from the field, then decide between the two candidate
   mechanisms. Do not change the wrap geometry blind.
2. **Consider the thumb's extent.** The marker now uses the accurate visual-row extent and the thumb does
   not. If the divergence is visible in practice, the fix is to give the *thumb* a wrap-aware extent that
   does not depend on the asynchronous snapshot (e.g. from the projection the editor already holds), not
   to move the marker back.
3. **Iteration 58's code-block chord is still dead** on a layout macOS gives no Command character for
   (ADR-0062): the ordered remaining work is a layout-independent named-key chord first, then the
   physical-keycode `NSEvent` monitor, and a second entry point for `ToggleCodeBlock`.
