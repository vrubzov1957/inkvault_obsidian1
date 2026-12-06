# Iteration 121 report: a scrollbar that does not breathe, twitch or blink

**Project:** InkVault · **Date:** 2026-12-06 · **Working document:**
`docs/working/inkvault-iteration-121-worklog.md`

## Status

**DONE**

The editor scrollbar is now a document-wide **visual-row** scrollbar. Its length is the viewport's
share of the document's own wrapped rows, and its position is a continuous point in the same rows.
Per-block spans and a prefix table make the mapping continuous at every block edge, so a
soft-wrapped paragraph and the short hard-broken lines after it advance the thumb at one speed. The
thumb no longer changes length while scrolling, reaches exactly `1.0` at the bottom (and stays
there), reads exactly `0.0` at the top, and a short minimap press names the row under the pointer.

The iteration's last polish items are also closed. The thumb no longer quantises to a device pixel
while scrolling: it is painted as a fractional capsule path. A block that no frame has painted is
estimated by its whole span, so a cold click does not compress its target block into one row. And
pointer presses are now exercised live on this macOS host: the debug bridge synthesizes a real
move/press/release through `Window::dispatch_event`, so the track jump, the minimap jump, the
thumb-press no-op and the hover state have measurements rather than unit-test-only claims.

The first attempt at this iteration kept **source lines** as the progress domain. The reader tested
it and reported the thumb "twitching/jumping" during scrolling. A live measurement confirmed an ~8×
speed change (`0.000166` inside a wrapped paragraph vs `0.001162` across short lines). That attempt
was replaced within the iteration by the visual-row model described here; ADR-0288 records both the
rejected rule and the correction.

## What was done

1. **Both the extent and the position are visual rows — done.** One row is one body-text row at
   `editor_scrollbar_row_height()`. Extent = viewport rows / document rows (a browser's
   `clientHeight / scrollHeight`); position = top rows / (document rows − viewport rows). Evidence:
   `scrollbar_visible_rows`, `scrollbar_progress_from_units`,
   `the_thumb_extent_is_the_viewport_share_of_the_visual_rows`.
2. **The model stores per-block spans and a prefix table — done.** `EditorVisualRowsModel` holds
   `block_rows`, `prefix_rows` and `total_rows`; the first block carries the top padding and the
   last the bottom padding, in rows. Evidence: `sync_editor_visual_rows`,
   `document_visual_row_spans`, `visual_row_prefix`.
3. **The forward and inverse mappings share the same prefix and span — done.**
   `visual_row_position(before, span, offset, height)` maps the list's offset through the current
   block's painted height; `visual_row_offset` is its exact inverse; `visual_row_block_index` owns
   the lookup. Evidence: `the_visual_row_mapping_round_trips_and_is_continuous_at_block_edges`,
   `wrapped_and_short_blocks_advance_the_thumb_at_the_same_speed`,
   `the_thumb_position_is_a_visual_row_inside_the_current_block`.
4. **The position is synchronous, not a captured row — done.** `editor_scrollbar_units` reads
   `logical_scroll_top()` and the block's measured height. A wheel and a drag share one position
   source; there is no authority to alternate. Evidence: `editor_scrollbar_units`; the removal of
   `EditorPositionAuthority`, `editor_position_authority` and
   `editor_scrollbar_observed_position`; `the_scrollbar_frame_cannot_change_its_extent_or_reverse_during_a_wheel_gesture`.
5. **The end is exact and stable — done.** `at_real_bottom` compares `top + visible` with `total`
   in the same model, with one row of rounding room; the bottom is exactly `1.0` and stays there.
   The list's measured maximum is still consulted only to withdraw a bar when nothing scrolls.
   Evidence: `editor_scrollbar_frame_units`, `a_document_that_fits_its_viewport_never_flashes_a_scrollbar`;
   live probe (bottom `1.0` in every sample, three extra ticks no move).
6. **A short minimap press names the row under the pointer — done.** When the whole picture fits the
   panel, the press is converted from panel fraction to document fraction, then to a visual row,
   through `MinimapSnapshot::source_units_for_visual_row`, and back into the editor's visual rows so
   the tween and the thumb agree. A press below the picture is the document's end. A clipped map
   keeps the scrollbar-position rule. Evidence: `minimap_track_click_progress`,
   `minimap_click_document_fraction`,
   `a_short_map_press_names_the_row_under_the_pointer`.
7. **A short minimap drag travels only over its picture — done.**
   `minimap_band_travel_fraction(total, panel, slider)` replaces the whole-panel `1 - slider/panel`
   on a short map; clipped maps are unchanged. Evidence: `minimap_band_travel_fraction`;
   `a_short_map_band_travels_only_over_its_picture`.
8. **A track press centres the thumb on the pointer — done.** `scrollbar_track_progress` divides by
   `1 - visible_fraction`; the old `(click - visible / 2)` put every press above the pointer on a
   short document. Evidence: `a_track_press_centres_the_thumb_on_the_pointer`.
9. **The minimap band and the thumb are the same statement — done.** The band's position and extent
   come from the same `editor_scrollbar_frame`; only the source↔row bridge differs, through the
   snapshot's exact `source_visual_starts` table. Evidence: `minimap_viewport_rows`.
10. **The iteration is stamped consistently — done.** `0.1.121` / iteration 121 across the manifest,
    path dependencies, lockfiles, packager configuration and version documentation; `--check`
    passes.
11. **The thumb is painted at a fractional y — done.** It was a laid-out box, and GPUI snaps boxes
    and quads to a device pixel, so its top moved in 0.5 logical px jumps while `progress` moved
    continuously. `scrollbar_capsule_path` + `Window::paint_path` draw the capsule inside the track's
    canvas (paths are scaled, not snapped); the box stays only as the hitbox and the hover colour is
    decided at paint time from the pointer. Evidence:
    `the_editor_scrollbar_thumb_capsule_keeps_its_fractional_position`; the source guard pins
    `scrollbar_capsule_path` + `window.paint_path`; live 120-tick probe with 120 distinct painted
    tops; ADR-0288 D11.
12. **An unpainted block is estimated by its whole span — done.** `editor_block_height(index, span)`
    now returns `measured.unwrap_or(row_height * span)` and is the only height the visual-row
    forward/inverse mappings use; the source-unit paths keep the per-line metric. Evidence:
    `an_unpainted_block_is_estimated_as_its_whole_span`; source guards pin the call and the span
    scaling; the cold-click A/B shows the same landing and a different intermediate offset; ADR-0288
    D10.
13. **Pointer presses are testable on every host — done.** `Command::Click` dispatches a real
    move/press/release through `Window::dispatch_event`; the snapshot gained the painted track, the
    painted thumb capsule and the hover flag. Evidence: live track jump `0.60111`, minimap jump
    `0.39889`, thumb press unchanged, hover set/cleared; `tools/ux-probe/README.md`.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/editor_scroll.rs` | modified | Visual-row frame resolver, per-block spans/prefix helpers, forward/inverse mapping, one-row end tolerance; removed the captured-row resolver and the source-unit visible/extent helpers |
| `crates/app/src/ui/window/mod.rs` | modified | `EditorVisualRowsModel` with `block_rows`/`prefix_rows`/`total_rows`; synchronous visual-row units and inverse; removal of the authority enum and observed position; minimap band and short-map click mappings; wheel dispatch at the editor list's centre (bridge pump); whole-span `editor_block_height`; hover flag and painted bounds slots |
| `crates/app/src/ui/window/editor_render.rs` | modified | Editor thumb painted as a fractional capsule path inside the track's canvas; the box kept as the hitbox; hover colour decided at paint time from the pointer |
| `crates/app/src/ui/window/tests.rs` | modified | Continuity, constant-speed, round-trip, extent-share and stale-document tests; removed the measured-authority tests; whole-span estimate and fractional-capsule tests |
| `crates/app/src/debug_bridge.rs` | modified | `wheel { dx, dy }` and portable `click { x, y }` commands, parsing tests and protocol documentation |
| `crates/app/src/ui/window/debug.rs` | modified | Wheel command dispatch through the window's input path; click deferral to the entity; painted track/thumb bounds and hover flag in the snapshot |
| `tools/ux-probe/ux_probe.py`, `tools/ux-probe/README.md` | modified | `wheel` probe command, portable `click` on every host, protocol examples |
| `crates/app/src/ui/minimap.rs` | modified | Short-map click fraction and band-travel helpers, tests |
| `crates/app/src/minimap/model.rs` | modified | Shared `effective_columns`, snapshot row accessors |
| `crates/app/src/minimap/worker.rs` | modified | `source_visual_starts` interpolation across collapsed blocks |
| `scripts/source-audit.sh` | modified | Extent, position, authority, minimap and drag guards rewritten for ADR-0288 |
| `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/search-index/Cargo.toml` | modified | Version `0.1.121`, iteration 121, path-dependency versions |
| `packager.json`, `plugins/markdown-cleanup/Cargo.lock`, `Justfile`, `crates/app/build.rs`, `crates/app/src/version.rs`, `scripts/project_version.py`, `scripts/packager_config.py` | modified | Version follow-up and documentation examples |
| `CHANGELOG.md` | modified | User-visible entry for iteration 121 |
| `docs/adr/0288-...-thumb-extent...md` | new | Primary decision record (visual-row extent and position, correction history) |
| `docs/adr/README.md` | modified | ADR-0288 indexed |
| `docs/working/inkvault-iteration-121-worklog.md` | new | Iteration memory, decisions, live-probe evidence |

## Key decisions

- **A visual row is the unit of both quantities.** The old source-line unit mixed two different
  things: a source line can be dozens of painted rows. ADR-0288 D1.
- **Each block carries its own span and prefix.** A document-wide total alone cannot map a position
  into a block; the prefix table makes every block edge continuous. ADR-0288 D2.
- **The model is synchronous and shape-keyed.** It is a projection of text already in hand, never
  the minimap worker's snapshot, rebuilt on shape changes and throttled to 400 ms during same-shape
  typing. ADR-0288 D3.
- **The position is the list's own logical offset.** No captured row, so no one-frame lag and no
  authority alternation; the block's measured painted height is the denominator. ADR-0288 D5.
- **The bottom is exact with one row of rounding room.** At the real bottom the settings pitch and
  the painted padding do not land on the same fractional row. ADR-0288 D6.
- **A short minimap names the row under the pointer; a clipped map keeps the scrollbar rule.**
  ADR-0288 D8; band travel D9.
- **A track press centres the thumb.** `(click - visible / 2) / (1 - visible)`. ADR-0288 D7.
- **An unpainted block is whole-span tall to the mapping.** One row was the per-line fallback, not a
  block height; the extent already assumed `span * row_height`. ADR-0288 D10.
- **The thumb is a path, not a snap-able box.** A device-pixel snap cannot express the fraction the
  progress carries; `paint_path` can. ADR-0288 D11.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just fmt-check` | passed | after the final edits |
| `just check-compile` | passed | exit 0; only the pre-existing `block 0.1.6` future-incompat note |
| `just clippy` | passed | `-D warnings`; same pre-existing note |
| `just test` | passed | **1460 passed, 0 failed, 2 ignored** |
| `just audit-source` | passed | **PASS=1034 FAIL=0** |
| `just deny` | passed | advisories, bans, licenses, sources all ok |
| `just audit-encrypted-vault` | passed | SQLCipher/KDF/redaction/storage-backed reads present |
| `bash scripts/run-python.sh scripts/project_version.py --check` | passed | `0.1.121 (release 0.1.121, iteration 121)` |
| `bash scripts/run-python.sh scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1012 message ids |
| `bash scripts/cargo_toolchain.sh --run build -p inkvault-app --locked` | passed | debug binary used by the live probe |
| Live wheel probe — extent | passed | `long-mixed.md` (1200 source lines, 2000 visual rows with padding, 83-column wrap): `visible_fraction = 0.013033359311521053` in all 120 samples, spread `0.0` |
| Live wheel probe — smoothness | passed | 119 positive progress deltas, 0 reversals, median `0.000698704`, max `0.000815155` (the rejected first attempt alternated `0.000166`/`0.001162`) |
| Live wheel probe — bottom | passed | `progress = 1.0` exactly, three extra ticks did not move the list or change the value; extent constant |
| Live wheel probe — top | passed | `progress = 0.0` exactly, `scroll_top = item 0 offset 0.0` |
| Live pointer press on the minimap/scrollbar | passed | Portable `click` through `Window::dispatch_event`: 60 % track press → `progress = 0.60111`, 40 % minimap press → `0.39889`, both stable after the tween; a press on the thumb changed nothing; hover set and cleared |
| Live thumb smoothness (slow wheel) | passed | 120 × `wheel dy=-2`: 120 distinct painted thumb tops, delta `0.02117919921875`–`0.021240234375`, zero repeats; the laid-out box could only move in 0.5 px steps, about once per two dozen ticks at this pace |
| Cold-click estimate A/B | passed | Same final landing in the tested cold minimap click; the intermediate offset into the target block differed (156 px with the fixed estimate vs 14 px with the old one-row fallback) |

**Pre-existing errors** (existed before the iteration):
- `block v0.1.6` is reported by Cargo as future-incompatible. The warning is unchanged by this
  iteration and appears in `check-compile`, `clippy`, `test` and the build.

**Fixed errors and their regression tests** (the test failed before the fix):
- The thumb crawled through a wrapped paragraph and leapt through the short lines after it —
  `wrapped_and_short_blocks_advance_the_thumb_at_the_same_speed`,
  `the_visual_row_mapping_round_trips_and_is_continuous_at_block_edges`.
- The thumb's extent varied with the visible wrap density —
  `the_thumb_extent_is_the_viewport_share_of_the_visual_rows`.
- The bottom stayed a hair short and the last list position could not be reached exactly —
  live probe plus `the_scrollbar_frame_cannot_change_its_extent_or_reverse_during_a_wheel_gesture`.
- Track presses landed above the pointer on short documents —
  `a_track_press_centres_the_thumb_on_the_pointer`.
- A press on a short minimap landed above the picture —
  `a_short_map_press_names_the_row_under_the_pointer`.
- A short-map band could be dragged into the blank panel below the picture —
  `a_short_map_band_travels_only_over_its_picture`.
- The thumb stepped at a few frames per second during a slow scroll because its box was snapped to
  a device pixel —
  `the_editor_scrollbar_thumb_capsule_keeps_its_fractional_position` plus the live 120-tick probe.
- A cold click distributed the target block's offset over one row because an unpainted block was
  estimated as one line tall —
  `an_unpainted_block_is_estimated_as_its_whole_span` (and the span-scaling source guard).

## Commands

```bash
# build
bash scripts/cargo_toolchain.sh --run build -p inkvault-app --locked

# gates
just fmt-check
just check-compile
just clippy
just test
just audit-source
just deny
just audit-encrypted-vault
bash scripts/run-python.sh scripts/project_version.py --check
bash scripts/run-python.sh scripts/i18n_catalog.py --check --coverage

# live window with the debug bridge on an isolated HOME + scratch vault
INKVAULT_LAB="$TMPDIR/inkvault-iter121-lab"
HOME="$INKVAULT_LAB/home" ./target/debug/inkvault --debug-bridge 7441 "$INKVAULT_LAB/vault"
python3 tools/ux-probe/ux_probe.py --port 7441 key cmd-p
python3 tools/ux-probe/ux_probe.py --port 7441 type long-mixed
python3 tools/ux-probe/ux_probe.py --port 7441 key enter
python3 tools/ux-probe/ux_probe.py --port 7441 wheel --dy -40
python3 tools/ux-probe/ux_probe.py --port 7441 click 1172.5 300   # thumb / track
python3 tools/ux-probe/ux_probe.py --port 7441 click 1147.5 400   # minimap
```

**Suggested reader pass** (the pointer path is now also automated on macOS):
1. Open a note with a long soft-wrapped paragraph and a run of short hard-broken lines; scroll
   through both regions with the wheel, trackpad and Page Down. Expected: the thumb keeps one length;
   only its position moves, at one speed.
2. Scroll to the very end. Expected: the thumb reaches the track's end exactly and stays there under
   further ticks; the minimap band is flush with the picture's bottom.
3. Enable the minimap (`Always`), open a note short enough for its whole picture to fit the panel,
   and click at 25 %, 50 % and 75 % of the picture. Expected: the viewport centres on the row under
   the pointer, not above it. Click below the picture: expected the end of the note.
4. On a long note whose minimap is clipped, click the minimap track and drag the band. Expected: the
   established scrollbar-position rule and one continuous gesture.
5. Press the empty editor scrollbar track at several heights on a short document. Expected: the thumb
   centres under the pointer, and a drag still round-trips from the pressed position.
6. Scroll slowly through the long note and watch the right-hand thumb rather than the text. Expected:
   it glides; it no longer holds still for two or three frames and then jumps half a pixel.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Minimap picture moves in device-pixel steps | The atlas is a retained raster drawn with `Window::paint_image`, which snaps its destination to a device pixel (the band is a quad and has the same floor). The sub-pixel `paint_path` used by the thumb does not apply to a texture. A second blended copy or per-frame re-raster would add paint load/allocations and a permanent half-pixel softness for a 1-device-px step, so it is left as is. The drift itself is continuous and monotone | `crates/app/src/ui/minimap.rs` `render`; `Window::paint_image` (`snap_bounds`); ADR-0288 Consequences |
| Pixel screenshot of the live window | `screencapture` is unavailable to this process and the probe's `shot` path is Windows-only; the live check reads the painted thumb rectangle (the exact rect the path was tessellated at) and the same metrics the renderer paints from, not the framebuffer | `tools/ux-probe/README.md`; `editor.scrollbar_thumb` in the snapshot |
| Reader's own running app/vault | Left untouched; the live probe used an isolated `HOME` and a scratch vault under `$TMPDIR` | This report, Commands |

## Notes for the next iteration

- The path-based thumb is the only primitive in this app painted as a path; if another virtualised
  scrollbar ever needs sub-pixel motion (the diff view, the outline), reuse `scrollbar_capsule_path`
  rather than inventing a second shape.
- The document-wide row estimate deliberately ignores measured image/formula heights, which are not
  in the projection. A picture-heavy note may have a slightly longer thumb, but its length stays
  stable; a future per-block height model can refine `block_rows` without changing the resolver.
- The residual per-block speed variation (max/median 7/6 in the live probe) comes from the integer
  row estimate not matching the painted height exactly. Removing it needs a document-wide **pixel**
  total, which GPUI cannot supply for unpainted rows; the measured height keeps the mapping
  continuous, which is the more important property.
- Committed as `21713c2` on `main` and pushed to `origin/main` after the reader's go-ahead.
