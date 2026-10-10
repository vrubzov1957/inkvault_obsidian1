# InkVault — Iteration 62 worklog (working map)

**Baseline:** end of iteration 61 (`612b47d`, "chore(tests): drop the iteration-61 cases file"; tree clean).
Audit at the end of 61: `PASS=816 FAIL=0`, 626 tests / 21 suites, probe `7/7`.

**Task:** two field reports about the minimap / editor-scrollbar pair, after the iteration-61 fifth
correction (ADR-0071) landed.

---

## 0. The field's two reports, verbatim and decoded

> **(1)** «сейчас немного не синхронизированы ровно подсветка активной области (что отображается) на
> минимапе и скролл бар … А должны быть связаны жёстко, и при этом минимапы контент должен
> сдвигаться-адаптироваться как описано в задании было, ловя и пытаясь подставить и показать что именно
> отображается в редакторе на минимапе под областью подсветки у скролла»

Decoded: the minimap's **band** and the editor scrollbar's **thumb** are the same statement about the
same viewport, and they are slightly out of agreement. They must be driven by **one** authority. At the
same time the map must still **drift** (ADR-0071's `mapOffset`) so that the band covers the content the
editor actually shows.

> **(2)** «клик на минимапу и скролл не верно работают — они перематывают во первых рвывном без нашей
> общей ease анимации перехода какая используется в иных местах в редакторе; а во вторых переход не туда
> куда надо … оно должно с нашей анимацией перейти ровно эту позицию но позицию по стопу скролл-бара
> (то есть если минимапа-текст длинный при клике на нее — перейдет точно не туда что видели на минимапе
> в этот момент куда кликали — и это нормально, так как по скролл переход должен быть перехода при клике)»

Decoded: **a click must animate** with the editor's own ease (`EDITOR_SCROLL_TWEEN_FRAMES` ×
`EDITOR_SCROLL_TWEEN_FRAME`, curve `editor_scroll_eased`), and its target must be a **scrollbar
position** — the clicked height names a progress, *not* a place in the minimap's picture. On a long
( drifting) note the content under the cursor is therefore *not* what lands, and that is accepted.

> **(3) follow-up from the user, same turn:** «при drag не должно быть сглаживания а должно быть напрямую
> передача позиции мышки как сейчас. анимация перехода позиции наша должна быть именно при клике.»

Decoded: **drag stays a direct 1:1 move** (`apply_scrollbar_progress` → `scroll_to`, no tween). The
ease belongs to the **click** only. This is already the ADR-0067 rule and must stay that way.

---

## 1. Where everything is (verified by reading, not from memory)

### 1.1 The painter — `crates/app/src/ui/minimap.rs` (478 lines)

| line | item | what it does |
|---|---|---|
| 28–101 | `MinimapTextureCache` | content-addressed retained atlas; field `visible_visual_rows: u32` = **ceiled** panel row capacity, exposed by `visible_row_capacity()` |
| 51–67 | `MinimapTextureCache::viewport_marker_fraction` | the **hit test**: derives the painted band's `(start, end)` panel fractions from `minimap_scroll_geometry` |
| 115–132 | `minimap_scroll_geometry(total, start, end, panel) -> (p, slider, top)` | `p = start/(total-span)`, `slider = span.min(total).min(panel)`, `top = p*(panel-slider)` |
| 138–146 | `minimap_map_offset(total, panel, p) -> f32` | the drift `p*(H_map-H_view)`, 0 when the map fits |
| 160–266 | `render(snapshot, viewport_start_row, viewport_end_row, theme_generation, cache)` | the canvas painter: atlas at `map_height = total*pitch/scale`, translated by `y = -(offset*pitch)/scale`; band quad at `top = top_rows*pitch/scale`, `h = slider_rows*pitch/scale` |
| 192–193 | panel rows | `panel_rows = (logical_height*scale_factor/pitch).max(1.0)` (**exact**); `panel_capacity = panel_rows.ceil()` is written into the cache |
| 319–478 | tests | the six acceptance criteria of the 61 spec |

`MINIMAP_VISUAL_ROW_PITCH_PX = 2` (`crates/app/src/minimap/model.rs:5`) — **device** px per document row.

### 1.2 The app side — `crates/app/src/ui/window.rs` (39 434 lines)

| line | item | what it does |
|---|---|---|
| 473 | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT = 29.0` | the source-line pitch used by the scrollbar |
| 510–522 | `SCROLL_TO_TOP_*`, `EDITOR_SCROLL_TWEEN_FRAMES = 9`, `EDITOR_SCROLL_TWEEN_FRAME = 14 ms` | the app's scroll tween |
| 719 | `editor_scroll_eased(step, frames) = 1 - (1-t)^3` | the one ease curve |
| 16089–16162 | `minimap_viewport_rows(&self, map) -> (start, end)` | the **band's rows**: `start` = `visual_row_for_source_units(top_source_units)`, extent = `visible_visual_rows = viewport_height / editor_page_metric_row_height()`; `end` is clamped into `virtual_total = total_visual + padding_units` |
| 16173–16175 | `minimap_bottom_padding_units` | `EDITOR_BOTTOM_PADDING / editor_page_metric_row_height()` (≈ 4.8 rows) |
| 16372–16378 | `cancel_editor_scroll_tween` | clears the pending request **and bumps `editor_scroll_tween_generation`**; sets `editor_page_turn = Idle` |
| 16432–16449 | `request_editor_scroll_tween(line, centred, centre_offset)` | queues an `EditorScrollRequest`; `tick` starts it |
| 16454–16529 | `start_pending_editor_scroll_tween` | the tween: `EDITOR_SCROLL_TWEEN_FRAMES` frames of `EDITOR_SCROLL_TWEEN_FRAME`, guarded by `editor_scroll_tween_generation`, applying `editor_scroll_eased`; the last frame lands on `request.landing` |
| 16589–16619 | `page_editor_viewport` | the page pair: bumps both generations, then `request_animated_editor_scroll_to_offset(target, path)` |
| 17006–17009 | `minimap_band_scale()` | `slider/panel_rows` — the band's share of the panel (drag) |
| 17016–17022 | `minimap_click_progress(ratio)` | `contentY = ratio*panel + offset`, `scrollTop = contentY - slider/2` → **content-space** click |
| 17025–17038 | `minimap_band_geometry()` | `(panel_rows, p, slider, offset)`; `panel_rows` from `visible_row_capacity()` (**ceiled**), `p` from the **visual-row** geometry |
| 17046–17050 | `minimap_pointer_ratio(pointer_y)` | the pointer's panel fraction from `minimap_interaction_bounds` |
| 17052–17104 | `begin_minimap_gesture` | hit-tests the band; a **non-band press** calls `minimap_click_progress` → `apply_scrollbar_progress` (**direct, no tween**) |
| 17106–17143 | `update_minimap_drag` | direct: `p = top/(1-slider_fraction)` → `apply_scrollbar_progress` (**must stay direct**) |
| 19746–19787 | `editor_scrollbar_units` | the scrollbar's **source-line** frame (`total_units`, `visible_units`, `top_units`) |
| 19870–19926 | `editor_scrollbar_target_offset(progress, vh, item_count)` | progress → `ListOffset`; `>= 0.999` → `item_ix = item_count` (the documented past-the-end bottom) |
| 19932–20059 | `scrollbar_metrics(kind) -> (origin_y, viewport_height, visible_fraction, progress)` | **the authority** for all four scrollbars |
| 20093–20118 | `jump_scrollbar_from_pointer(kind, pointer_y)` | Editor arm delegates to `minimap_click_progress`; the other three centre directly. **Direct, no tween** |
| 20155–20223 | `apply_scrollbar_progress(kind, progress, vh)` | the one progress → scroll path; Editor arm → `editor_scrollbar_target_offset` → `scroll_to` (**direct**) |
| 20269–20341 | `render_scrollbar` | thumb + track wrapper (the track press jumps) |
| 34057–34113 | `render_editor_surface_scrollbar` | the editor's own copy of the same element |
| 34162–34173 | editor-surface locals | `minimap_visible`, `minimap_snapshot`, `(minimap_viewport_start, minimap_viewport_end)` |
| 34587–34669 | `minimap_panel` | the panel element, its `minimap_interaction_bounds` capture, wheel/down/move/up handlers, and the `minimap::render(...)` call |
| 34863–34876 | the editor surface row | `div.flex` of `editor_scroll_surface` (flex_1) + the minimap panel, with the scrollbar as an absolute sibling ⇒ **the panel's top and the scrollbar track's top are the same y, and both span the editor's full height** |

### 1.3 The constitution

* `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` — frozen; iteration 61 added **no**
  section (the file contains zero "Iteration 61"). Do not edit.
* `docs/adr/0071-iteration-61-fifth-correction-the-minimap-follows-the-specified-model.md` — the current
  model. Supersedes ADR-0069/0070 in full. Its **spec** is quoted in §0 of that record.
* `docs/adr/README.md` — append-only index.
* The four gates: `scripts/source-audit.sh`, `cargo fmt --all --check`, `cargo clippy --workspace
  --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`. `cargo deny` → not-run.
  Toolchain: `/opt/homebrew/bin/cargo` (rustup resolves 1.98.0 from `rust-toolchain.toml`).

---

## 2. The two root causes, established by reading the source

### 2.1 Why the band and the thumb disagree — **two different unit systems**

* The **thumb** is placed from `scrollbar_metrics(Editor).progress`, which is built from
  `editor_scrollbar_units` — a **source-line** frame: `top_units / (total_units - visible_units)`.
* The **band** is placed from `minimap_scroll_geometry`'s `p = viewport_start_row / (total_visual - span)`,
  a **visual-row** frame, where `viewport_start_row` is the wrap-mapped row of the viewport's top source
  line.

For an unwrapped note the two agree exactly. For a note whose lines wrap, the visual-row `p` runs
**ahead** of the source-line `progress` by the wrap factor — the "немного" (slightly) the field
reported. Nothing is *wrong* with either number; they are answers in different units, and ADR-0071 said
the **editor's scrollbar is the source of truth**, so the band is the one that must move onto the
scrollbar's frame.

Secondary, smaller: `minimap_band_geometry` reads `panel_rows` from `visible_row_capacity()`, which is
the **ceiled** `panel_rows`, while the painter draws with the **exact** `panel_rows` — up to one row of
disagreement between the gestures and the paint.

### 2.2 Why the band shrinks at the bottom — **the extent is derived from a clamped end**

`minimap_viewport_rows` returns `(start, end)` with `end = (start + span).clamp(start, virtual_total)`.
At the deepest scroll `start` is clamped to `total_visual` and `virtual_total = total_visual + 4.8`, so
`end - start` collapses to ≈ 4.8 rows instead of the viewport's 27. The band therefore **shrinks to a
sliver exactly at the end of the note** — an independent, visible desync that ADR-0071's criterion 5
("the band's height is fixed during a scroll") forbids. The extent must be the viewport's own row count,
never `end - start`.

### 2.3 Why the click is instant — **the comment says otherwise**

`apply_scrollbar_progress`'s doc comment claims "the editor's own scroll tween carries the move", but
the Editor arm calls `editor_scrollbar_target_offset` → `editor_list.scroll_to(...)` — a **direct**
move. No tween is requested anywhere on the click path, so the click cuts. The tween machinery
(`request_editor_scroll_tween` / `start_pending_editor_scroll_tween`) exists and is used by find hits and
page turns; the click simply never asks for it.

### 2.4 Why the click lands "in the wrong place"

`minimap_click_progress` maps the clicked **panel fraction** through the **map's own picture**
(`content_row = ratio*panel_rows + offset`). On a drifting note `offset` is large, so a click in the
middle of the panel names a row far down the document — the clicked picture, not the clicked scrollbar
position. The field wants the **scrollbar** reading of the click instead.

---

## 3. The decision (iteration 62)

**One authority, one frame, and the honest drift.**

1. **The scrollbar's `progress` is the band's `p`.** The minimap no longer computes its own progress
   from visual rows; it is handed the editor scrollbar's progress. The band's top is
   `p * (min(H_doc, H_view) − H_slider)`, so the band and the thumb move together by construction.
2. **The band's extent is the viewport's own row count**, never `end − start`. Fixed during a scroll,
   and it no longer collapses at the end of the note.
3. **The map's drift is the honest one:** `offset = clamp(viewport_start_row − band_top, 0, H_map − H_view)`.
   It is bounded so the map's bottom edge never leaves the panel (which is what makes `p = 1` land the
   map's bottom on the panel's bottom), and on a **proportional** note it reduces *exactly* to the
   specification's `p * (H_map − H_view)` — the spec's own worked example (criterion 3) still holds.
   On a wrapped note it is the honest value rather than the proportional one, so the band keeps
   covering the row the editor's viewport starts at.
4. **A click animates through the editor's own tween.** New `animate_editor_scroll_to_progress`: it
   cancels the other scroll owners, then walks `EDITOR_SCROLL_TWEEN_FRAMES` frames at
   `EDITOR_SCROLL_TWEEN_FRAME` with `editor_scroll_eased`, applying each frame through
   `apply_scrollbar_progress` (so the target reaches the real, past-the-padding bottom). It is guarded
   by `editor_scroll_tween_generation`, so a drag, a page turn or a newer jump cancels it.
5. **A click's target is a scrollbar progress:** `target = clamp(click_fraction − visible_fraction/2, 0, 1)`,
   the same rule the three list scrollbars already use, applied to the editor and to the minimap alike.
   `minimap_click_progress` (the content-space mapping) is deleted.
6. **A drag stays direct** — `update_scrollbar_drag` and `update_minimap_drag` keep calling
   `apply_scrollbar_progress`. No tween on any drag path (ADR-0067 stands).
7. **One `panel_rows`.** The texture cache stores the painter's exact `panel_rows: f32` instead of a
   ceiled `u32` capacity, so the gestures and the paint cannot disagree by a row.

New API in `minimap.rs`:

```rust
pub fn minimap_scroll_geometry(total_rows, viewport_start_row, viewport_rows, panel_rows, progress)
    -> (slider, top, offset)          // band rows, band top rows, atlas offset rows
pub fn minimap_map_offset(viewport_start_row, band_top_rows, total_rows, panel_rows) -> f32
```

`MinimapTextureCache::panel_rows() -> f32` replaces `visible_row_capacity()`.
`MinimapTextureCache::viewport_marker_fraction(snapshot, start, rows, progress)` (progress added).
`minimap::render(..., viewport_rows, progress, ...)` (progress added).

---

## 4. Files this iteration touches

| File | Why |
|---|---|
| `crates/app/src/ui/minimap.rs` | the geometry, the offset, the cache's `panel_rows`, the painter, the tests |
| `crates/app/src/ui/window.rs` | `minimap_viewport_rows` returns `(start, rows)`; `minimap_scroll_progress`; `minimap_band_geometry`; `scrollbar_track_progress`; `animate_editor_scroll_to_progress`; the minimap click and the scrollbar track press; the `minimap::render` call |
| `scripts/source-audit.sh` | amend 8 guards that pin the superseded geometry/click, add the iteration-62 guards |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-62.json` | one probe case per amended/new guard |
| `docs/adr/0072-…md` + `docs/adr/README.md` | the decision record |
| `docs/iteration_reports/inkvault-iteration-62-report.md` | the report |

## 5. Guards that must be amended (each keeps its own invariant)

| guard | line | what breaks |
|---|---|---|
| `Iteration 26 minimap viewport highlight keeps stable source-unit extent during selection repaint` | 1685 | asserts `let slider = span.min(total).min(panel);` — **survives**; **amended** with `viewport_end_row not in ui` (ADR-0072) |
| `Iteration 38 minimap distinguishes click animation from viewport-marker drag` | 2045 | grepped the deleted `fn minimap_click_progress`; **amended** to `fn scrollbar_track_progress` + the click path must request `animate_editor_scroll_to_progress` |
| `Iteration 40 minimap track click and marker drag are independent from accelerated wheel scrolling` | 2057 | `minimap_click_progress(local_ratio` in the gesture — the click is now progress-space |
| `Iteration 51 minimap drift locks to the scrollbar and pages on a track click` | 2723 | `minimap_click_progress` in the gesture and file-wide |
| `Iteration 60 the minimap marker extent is the viewport row count…` | 5289 | `let top = p * (panel - slider).max(0.0);`, `minimap_map_offset(total_rows,panel_rows,p)` |
| `Iteration 61 a scrollbar track press jumps to the clicked position and a drag is never smoothed` | 5490 | the Editor arm's `minimap_click_progress(click_fraction)` and the "apply directly" assertion |
| `Iteration 61 the minimap is a fixed-scale map translated by the scroll progress` | 5620 | `let top = (top_rows * pitch) / scale_factor;` |
| `Iteration 61 the minimap marker is anchored on the scrollbar thumb centre` | 5646 | the geometry call's shape and the `minimap_map_offset` call |

## 6. Status board

| # | Item | Status |
|---|---|---|
| A1 | band's `p` = the scrollbar's progress (one authority) | **DONE** |
| A2 | band extent = the viewport's own row count (no shrink at the bottom) | **DONE** |
| A3 | honest, bounded drift that still reduces to the spec's `p*(H_map−H_view)` | **DONE** |
| A4 | one exact `panel_rows` shared by paint and gestures | **DONE** |
| B1 | click on the minimap animates with the editor's ease | **DONE** |
| B2 | click target is a scrollbar progress, not the map's picture | **DONE** |
| B3 | drag stays a direct 1:1 move (no tween) | **DONE** |
| C | gates + probe + ADR + report + zip | **DONE** — audit `PASS=819 FAIL=0`; fmt/clippy exit 0; tests 21 suites / 628 passed / 0 failed; probe `non-vacuous 37/37`; ADR-0072 + report written; `cargo deny` not-run |

## 7. Gates

`bash -n scripts/source-audit.sh` before every audit run · `bash ./scripts/source-audit.sh` ·
`cargo fmt --all` then `cargo fmt --all --check` ·
`cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` ·
the guard probe with `cases.iteration-62.json` · `cargo deny` → not-run (not installed).

## 8. Verification notes for a future reader

* There is **no gpui test harness** (`TestAppContext` appears nowhere), so a click's animation and a
  drag's directness are provable only by guard + unit test; the runtime proof is the reader's rebuild.
* `editor_scroll_eased`'s curve and `EDITOR_SCROLL_TWEEN_FRAMES` are **not** changed this iteration.
