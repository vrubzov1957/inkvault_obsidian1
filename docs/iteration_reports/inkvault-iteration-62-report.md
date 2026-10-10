# InkVault — Iteration 62 report

**Date:** 2026-10-10
**Status:** SUCCESS

Baseline: the end of iteration 61 (`612b47d`, "chore(tests): drop the iteration-61 cases file"; tree clean),
audit `PASS=816 FAIL=0`, 21 suites / 628 tests, probe `non-vacuous 24/24`. The working map for the
iteration — every code location, the mechanism of each item and the status board — is
`docs/working/inkvault-iteration-62-worklog.md`.

One ADR records the decisions:
`docs/adr/0072-iteration-62-one-authority-for-the-band-an-honest-drift-and-a-click-that-travels.md`. It
**supersedes** three rules in ADR-0071, quoting each: the band's progress formula, the drift formula, and
the "click the map centres the clicked row" gesture. ADR-0071's fixed-scale miniature, its translated
(never clipped) atlas, its restored drag and its acceptance criteria 1–6 all stand.

## The two field reports

The reader sent two reports about the minimap after the iteration-61 fifth correction (ADR-0071) landed:

> **(1)** «сейчас немного не синхронизированы ровно подсветка активной области (что отображается) на
> минимапе и скролл бар … А должны быть связаны жёстко, и при этом минимапы контент должен
> сдвигаться-адаптироваться как описано в задании было, ловя и пытаясь подставить и показать что именно
> отображается в редакторе на минимапе под областью подсветки у скролла»

The minimap's **band** and the editor scrollbar's **thumb** are the same statement about the same
viewport and they are *slightly* out of agreement ("немного"). They must be **rigidly coupled** — one
authority — while the map must still **drift** so that the band covers what the editor is showing.

> **(2)** «клик на минимапу и скролл не верно работают — они перематывают во первых рвывном без нашей
> общей ease анимации перехода какая используется в иных местах в редакторе; а во вторых переход не туда
> куда надо … оно должно с нашей анимацией перейти ровно эту позицию но позицию по стопу скролл-бара
> (то есть если минимапа-текст длинный при клике на нее — перейдет точно не туда что видели на минимапе
> в этот момент куда кликали — и это нормально, так как по скролл переход должен быть перехода при клике)»

A click must **animate** with the editor's own ease, and its target must be a **scrollbar position** — the
clicked height names a progress, not a place in the minimap's picture. On a long (drifting) note the
content under the cursor is therefore *not* what lands, and the reader explicitly accepts that.

> **(3) the same turn, a follow-up:** «при drag не должно быть сглаживания а должно быть напрямую
> передача позиции мышки как сейчас. анимация перехода позиции наша должна быть именно при клике.»

Drag stays a **direct 1:1** move; the ease belongs to the click only. This is ADR-0067 and it stands.

## What was done

### 1. The band and the thumb are placed by one progress (report: "немного не синхронизированы")

The two indicators disagreed because they were computed in **two different unit frames**:

* the **thumb** from `scrollbar_metrics(ScrollbarKind::Editor).progress`, built on
  `editor_scrollbar_units` — a **stable source-line** frame;
* the **band** from the atlas's own `p = viewport_start_row / (total_visual − span)` — a **visual-row**
  frame, where `viewport_start_row` is the wrap-mapped row of the viewport's top source line.

On an unwrapped note the two agree exactly; on a wrapped one the visual-row `p` runs *ahead* of the
source-line `progress` by the wrap factor — the "немного" the reader was seeing. ADR-0071 had already
declared the editor scrollbar the source of truth, so the band is the one that had to move onto the
scrollbar's frame.

`minimap_scroll_geometry` now takes `progress` as an input and never re-derives it:

```rust
let span   = viewport_rows.max(1.0);
let slider = span.min(total).min(panel);
let travel = (total.min(panel) - slider).max(0.0);
let top    = progress.clamp(0.0, 1.0) * travel;
let offset = minimap_map_offset(viewport_start_row, top, total, panel);
```

`MinimapTextureCache::viewport_marker_fraction` and `minimap::render` both take the progress, and the new
`window.rs` helper `minimap_scroll_progress()` publishes it from `scrollbar_metrics(ScrollbarKind::Editor)`.
The painter, the band hit test and the drag all read the same number, so the two indicators cannot
disagree.

### 2. The band's extent is a count of rows, never a difference of rows (a second, independent desync)

`minimap_viewport_rows` used to return `(start, end)` with `end = (start + span).clamp(start, virtual_total)`.
At the deepest scroll `start` saturates at the document's last row and `virtual_total = total_visual +
padding`, so `end − start` collapsed to the editor's bottom padding — about 4.8 rows of 27 — and the band
**shrank to a sliver exactly at the end of a note**, which ADR-0071's criterion 5 ("the band's height is
fixed during a scroll") forbids. The helper now returns `(start_row, viewport_rows)` — a **count** — so
the extent can never be derived from two clamped rows.

### 3. The drift is the honest, bounded one, and still reduces to the specification's formula

The drift is now measured from **the row the viewport actually starts at**, not from the progress:

```rust
let max_offset = (total_rows.max(1.0) - panel_rows.max(1.0)).max(0.0);
(viewport_start_row - band_top_rows).clamp(0.0, max_offset)
```

The bound is what keeps the atlas from sliding past its own end (so `p = 1` lands the map's bottom edge on
the panel's bottom edge, and the band never sits over empty background). On a **proportional** note the
expression reduces *exactly* to the superseded `p × (H_map − H_view)`, so the specification's worked
example (`H_map = 1.5 × H_view`, 10 % of scroll is 5 % of the panel) is still the value this code produces
and is still a unit test — `the_map_drifts_by_the_documented_fraction_of_the_panel`. On a wrapped note it
is the honest value, which is what keeps the band covering the row the editor's viewport starts at
(`the_band_covers_the_row_the_viewport_starts_at`).

### 4. A click travels through the editor's own tween (report: "рвывном без нашей общей ease анимации")

`apply_scrollbar_progress`'s doc comment claimed "the editor's own scroll tween carries the move", but the
Editor arm calls `editor_scrollbar_target_offset` → `editor_list.scroll_to(...)` — a **direct** move. No
tween was requested anywhere on the click path, so the click cut.

New `animate_editor_scroll_to_progress(target_progress, viewport_height, cx)`:

* reads the start progress and returns early if it is already there;
* calls `disable_read_aloud_follow_for_manual_scroll()` (a press is a manual scroll: it ends follow and
  drops any in-flight app tween);
* captures `editor_scroll_tween_generation`;
* spawns `EDITOR_SCROLL_TWEEN_FRAMES` frames at `EDITOR_SCROLL_TWEEN_FRAME` (14 ms), each applying
  `editor_scroll_eased(step, frames)` through `apply_scrollbar_progress(ScrollbarKind::Editor, …)` and
  `sync_editor_top_anchor()`, guarded by `editor_scroll_tween_generation != generation` so a drag, a page
  turn, a find jump or a newer press cancels it without knowing about it.

Because each frame goes through `apply_scrollbar_progress`, the last frame reaches the note's **real**
bottom — past the last block, through the editor's bottom padding — which is the behaviour the reader
asked for. `EDITOR_SCROLL_TWEEN_FRAMES`, `EDITOR_SCROLL_TWEEN_FRAME` and `editor_scroll_eased` are
**unchanged**: the click reuses the one animation the rest of the editor already uses.

### 5. A click names a scrollbar position, not a place in the picture (report: "переход не туда куда надо")

`minimap_click_progress` mapped the clicked panel fraction through the **map's own picture**
(`content_row = ratio × panel_rows + offset`). On a drifting note `offset` is large, so a click in the
middle of the panel named a row far down the document — the clicked picture, not the clicked scrollbar
position. It is **deleted**, with its callers, and replaced by one rule shared by the minimap click and the
editor scrollbar track press:

```rust
fn scrollbar_track_progress(&self, visible_fraction: f32, click_fraction: f32) -> f32 {
    (click_fraction - visible_fraction / 2.0).clamp(0.0, 1.0)
}
```

— the same rule the three list scrollbars already used. A press at the same screen height therefore means
the same progress on the minimap and on the scrollbar, which is the property that made the two behaviours
diverge in the field. `jump_scrollbar_from_pointer`'s Editor arm now calls `animate_editor_scroll_to_progress`;
the tree / git-history / outline arms keep calling `apply_scrollbar_progress` directly (there is no list
tween in this app, and inventing one would be a second scroll animation for no reported reason).

### 6. A drag stays a direct move (the reader's follow-up)

`update_scrollbar_drag` and `update_minimap_drag` still call `apply_scrollbar_progress` **directly** —
one pointer position per event, no tween, the hand is the smoothing (ADR-0067). The guard now pins this
explicitly: neither drag body may mention `request_editor_scroll_tween`,
`request_animated_editor_scroll` or `animate_editor_scroll_to_progress`.

### 7. One exact `panel_rows` for the paint and the gestures

`MinimapTextureCache` stored `visible_visual_rows: u32` — a **ceiled** capacity — and
`minimap_band_geometry` read it, while the painter drew with the **exact** `panel_rows`. The two could
differ by up to one row. The field is now `panel_rows: f32` (the painter's own exact value, published by
`cache.panel_rows = panel_rows` and read back through `panel_rows()`), and `visible_row_capacity()` is gone.

## Changed / new files

| File | Item | What and why |
|---|---|---|
| `crates/app/src/ui/minimap.rs` | 1, 3, 7 | `minimap_scroll_geometry` takes `progress` and returns `(slider, top, offset)`; `minimap_map_offset(viewport_start_row, band_top_rows, total_rows, panel_rows)` is the bounded honest drift; `MinimapTextureCache::panel_rows: f32` replaces `visible_visual_rows`; `viewport_marker_fraction` and `render` take the progress; tests rewritten. |
| `crates/app/src/ui/window.rs` | 1, 2, 4, 5, 6 | `minimap_viewport_rows` returns `(start, rows)`; new `minimap_scroll_progress`; `minimap_band_geometry` returns `(panel_rows, progress, slider, offset)`; new `scrollbar_track_progress` replaces the deleted `minimap_click_progress`; new `animate_editor_scroll_to_progress`; `begin_minimap_gesture` and `jump_scrollbar_from_pointer` animate; the `minimap::render` call passes the progress. |
| `scripts/source-audit.sh` | — | Eight existing guards amended to the new frame, plus three new `Iteration 62` guards (`PY62A`, `PY62B`, bundling). |
| `docs/adr/0072-…md`, `docs/adr/README.md` | — | The decision record. |
| `docs/working/inkvault-iteration-62-worklog.md` | — | The working map. |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-62.json` | — | One probe case per amended/new guard. |

## Checks

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=819 FAIL=0` (baseline 816, +3: the three new guards), 0 `FAIL` lines |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **628 tests, 0 failed** |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py scripts/source-audit.sh ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-62.json --root .` | `non-vacuous 37/37` on the first run — 37 cases over the eleven amended/new guards, no `PROBE BUG`, no `VACUOUS`, no `UNSTABLE`, and the tree byte-identical afterwards (no stray `*.probebak`) |

Guards added (`scripts/source-audit.sh`):

* **`Iteration 62 the minimap band and the scrollbar thumb share one progress`** (`PY62A`) — the band's
  `travel` and `top = progress.clamp(0,1) * travel` inside `minimap_scroll_geometry`; that `progress` is an
  input; that `minimap_viewport_rows` returns a count (`let span = visible_visual_rows;`, `(start, span)`)
  and never a difference of rows; that `cache.panel_rows = panel_rows` and `panel_rows()` exist and
  `visible_row_capacity` is gone; that `minimap_scroll_progress` reads
  `scrollbar_metrics(ScrollbarKind::Editor)`; that `minimap_band_geometry` and `begin_minimap_gesture` both
  read it; and that `minimap_map_offset` is bounded to `H_map − H_view`.
* **`Iteration 62 a click travels through the editor tween and a drag stays a direct move`** (`PY62B`) —
  `scrollbar_track_progress`'s centre rule; `animate_editor_scroll_to_progress`'s frame loop, cadence,
  `EDITOR_SCROLL_TWEEN_FRAMES`, `editor_scroll_eased`, the per-frame `apply_scrollbar_progress` call, the
  generation guard and the follow-disabling; that both click surfaces request the animation; that
  `minimap_click_progress` is gone; and that neither drag body mentions any tween.
* **`Iteration 62 decision record and report are bundled`** — the ADR file exists, is listed in
  `docs/adr/README.md`, carries a `Supersedes:`, and the report exists.

Eight existing guards were **amended** for code that moved, each keeping its own invariant and each with
its own probe case: `Iteration 26 minimap viewport highlight …` (the extent must never be derived from the
viewport's end row), `Iteration 38 minimap distinguishes click animation from viewport-marker drag` (the
shared progress rule replaces the deleted content-space mapping, and the click path must request the tween
— the guard's own "click animates, drag does not" invariant, now pinned on the new symbols),
`Iteration 40 minimap track click and marker drag …`, `Iteration 51 minimap drift locks to the scrollbar …`,
`Iteration 60 the minimap marker extent …`, `Iteration 61 a scrollbar track press …`,
`Iteration 61 the minimap is a fixed-scale map …`, and
`Iteration 61 the minimap marker is anchored on the scrollbar thumb centre`.

Unit tests changed in `crates/app/src/ui/minimap.rs` (all green):

| Test | What it pins |
|---|---|
| `the_band_touches_the_panel_top_at_the_start_and_its_bottom_at_the_end` | the band's travel is the panel minus the band |
| `the_map_drifts_by_the_documented_fraction_of_the_panel` | the specification's worked example (`H_map = 1.5 × H_view`) still holds exactly |
| `the_map_drifts_monotonically_with_the_scroll` | the drift never reverses |
| `the_band_height_does_not_change_during_a_scroll` | criterion 5, now also **at the saturated end of the note** |
| `the_band_never_leaves_the_panel` | the band stays inside the panel at every progress |
| `a_note_that_fits_the_viewport_never_drifts` | a short note is not made scrollable |
| `the_band_covers_the_row_the_viewport_starts_at` | **new** — the honest drift keeps the band over the viewport's start row |
| `the_map_offset_never_leaves_the_panel` | **new** — the atlas's bottom edge can never leave the panel |
| `the_band_fraction_matches_the_painted_band` | the hit test and the paint agree |

## Build / run / manual verification

```bash
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
cargo build --release && ./target/release/inkvault
```

Manual checks (no automated harness can reach them — this repo has no gpui test harness, `TestAppContext`
appears nowhere, so the runtime proof is the reader's rebuild):

1. Open a long note whose paragraphs **wrap**. Scroll slowly. The minimap's band and the editor
   scrollbar's thumb must stay in lockstep from the first pixel to the last — no "slightly out of sync".
2. Scroll to the very **bottom** of the note. The band must keep its height (no sliver at the end), and
   the map's bottom edge must stay on the panel's bottom edge.
3. **Click** the minimap above the band. The viewport must **animate** there — the same ease a find hit or
   a page turn uses — not cut.
4. Click the minimap on a **long** note. The content that lands is the **scrollbar** position of the
   clicked height, which on a drifting note is deliberately *not* the row that was under the cursor.
   Clicking the editor scrollbar track at the same screen height must land the same place.
5. **Press and drag** the band, then press and drag the editor thumb. Both must follow the pointer
   directly, one pointer position per event, with no smoothing and no rubber-banding.
