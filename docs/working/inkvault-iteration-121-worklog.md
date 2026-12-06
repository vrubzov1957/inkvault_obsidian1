# InkVault iteration 121 — a scrollbar that does not breathe, twitch or blink

**Status:** implementation complete · **Version:** `0.1.121` · **Date:** 2026-12-06

## Task

The reader reports two related scrollbar/minimap defects:

1. **The editor thumb "breathes".** It is short while the viewport shows long soft-wrapped
   paragraphs and tall while it shows short hard-broken lines, because its length is built from the
   *visibly measured* source lines. The thumb must have one length for the document and the wrap
   width, changing only when those change — not while scrolling. Precision of the position, the
   scroll tween and keyboard/minimap navigation must not regress.
2. **A click on a short minimap lands above the pointer.** The minimap panel is taller than the
   whole-document picture, yet the press is treated as a fraction of the *panel* and as a scrollbar
   progress without accounting for the thumb's own height. A press on the picture should name the
   row under the pointer when the whole map fits (there is no drift there); when the map is clipped
   and drifts, the existing scrollbar-position rule stays.

The reader also reported the thumb and minimap band blinking at the bottom of a note when typing
there.

The user explicitly asked for local-only work: no commits, no push, all builds/tests/docs done in
the tree.

## Correction during the iteration

The first attempt made the **extent** a document-wide wrapped-row ratio but kept **source lines** as
the progress domain and converted the hidden part of the current block through its source-line span.
The reader reported immediately:

> "скроллбар дёргается/прыгает во время прокрутки"

That attempt is wrong for the same reason the old extent was wrong: **a source line is not a visual
row.** A long soft-wrapped paragraph is one source line painted dozens of rows tall. Mapping the
thumb through a block's source span made it crawl through the paragraph and leap through the short
hard-broken lines after it.

A live measurement proved it. Fixture `long-mixed.md` (1200 source lines alternating long wrapped
paragraphs with short hard-broken lines, 1997 visual rows at 83 columns), 120 `wheel dy=-40` events,
122 painted frames: progress deltas alternated between `0.000166` (inside a wrapped paragraph) and
`0.001162` (across short lines) — an **~8× speed change**, zero reversals. Raw sample:
`tmp/iter121-wheel-before.json`.

The correction is recorded as the final ADR-0288: **both** the extent and the position are visual
rows, and each block carries its own span and prefix.

## Second correction (same day): the last stutter, the cold click and the press

After the visual-row model was accepted, the reader's remaining report was a thumb that occasionally
moved at "5–10 fps" during smooth scrolling, plus a jump of about half a second when a cold click on
the minimap or track landed. Three separate causes were found; all three are now fixed and recorded
in ADR-0288 (D10, D11) and the CHANGELOG.

1. **The thumb quantised to a device pixel.** A probe that read the thumb's laid-out rectangle
   alongside `progress` showed the top moving in `0.5` logical px steps while `progress` moved
   continuously. GPUI snaps every layout and every `paint_quad` to a device pixel
   (`taffy::layout_bounds` → `round_half_toward_zero`; `Window::paint_quad` → `snap_bounds`); at 2×
   that is 0.5 logical px. On the slow tail of a gesture the thumb therefore appears to step a few
   times a second even though the content moves. The fix paints the thumb as a filled capsule
   **path**, which GPUI scales rather than snaps (`Window::paint_path`), inside the track's canvas;
   the old box remains only as the hitbox. Live evidence: 120 slow `dy=-2` ticks now produce 120
   distinct painted tops (`0.0212` px steps, zero repeats); the box could only move in 0.5 logical px
   steps, about once per two dozen ticks at this pace. Raw: `tmp/iter121g-live.txt`.
2. **A cold click could land inside the wrong part of the target block.** The visual-row mapping's
   fallback for a block no frame had painted was the per-line metric — **one row** — although the
   mapping's height argument is the whole block. The landing progress was correct (it comes from the
   block prefix), but intermediate frames distributed the offset over one row of pixels, so the
   viewport entered the target block at the wrong line and then settled. `editor_block_height(index,
   span)` now estimates `row_height * span` and is the only metric the forward/inverse mappings use;
   the source-unit paths keep the per-line metric. The A/B against the old fallback showed the same
   final landing in the tested cold click and a different intermediate offset (14 px vs 156 px into
   the target block), confirming the fallback was the cliff.
3. **A pointer press could not be tested on macOS.** The debug bridge's `click` now dispatches
   `MouseMove`/`MouseDown`/`MouseUp` through the public `Window::dispatch_event` at a logical window
   point, so `ux_probe.py click` works on every host. The state snapshot reports the painted track,
   the painted thumb capsule and the hover flag, so a probe can aim at exact coordinates and verify a
   fractional thumb. Live evidence: a 60 % track press and a 40 % minimap press landed at
   `0.60111`/`0.39889` and stayed there; a press on the thumb changed nothing; hover set and cleared
   the flag. Raw: `tmp/iter121g-live.txt`.

## Remaining renderer limit: the minimap is a raster

The reader asked for the same sub-pixel treatment on the minimap bitmap that the thumb got. It cannot
have it on this renderer, and the difference is the primitive, not the geometry. The thumb is a
`Path`, tessellated at the exact fractional coordinates and scaled to device pixels. The minimap is a
retained `RenderImage` drawn with `Window::paint_image`, and that function snaps its destination
rectangle to a device pixel (`snap_bounds`) before inserting the sprite; the atlas itself is authored
at device-pixel resolution. The drift itself stays smooth — `start - band_top` is continuous and
monotone — but the picture's placement can only change in 1-device-px steps (0.5 logical px at 2×).
The viewport band is a `paint_quad` and has the same floor.

Three ways to make the picture truly fractional were considered and rejected under the iteration's
"no heavier renderer, no extra complexity" rule: a second alpha-blended copy of the same texture
(doubles the minimap paint and leaves a permanent half-pixel softness whenever the fractional part is
non-zero), re-rasterising the atlas per frame (allocations and uploads on the scroll path, which the
retained-atlas design forbids), and patching GPUI to stop snapping image bounds (a renderer change
far beyond this defect). The atlas is therefore left as is; a 1-device-px step on a textured picture
is the renderer's floor, and the thumb's path remains the only sub-pixel primitive in the app.

## Recon

- `crates/app/src/ui/window/editor_scroll.rs`
  - `editor_scrollbar_frame_units(total, visible, top)` now expresses one frame in visual rows.
  - `visual_row_position`, `visual_row_offset`, `visual_row_block_index`,
    `document_visual_row_spans` and `visual_row_prefix` are the pure forward/inverse/prefix helpers.
  - `observed_line_top`, `scrollbar_visible_units` and `document_visual_rows` were removed.
- `crates/app/src/ui/window/mod.rs`
  - `EditorVisualRowsModel` now holds `block_rows`, `prefix_rows` and `total_rows`.
  - `editor_scrollbar_units` reads the model and `logical_scroll_top()`.
  - `editor_scrollbar_frame` reconciles with the list's measured maximum only as a
    "does anything scroll" check.
  - `editor_scrollbar_target_offset` inverts the same per-block mapping.
  - `minimap_viewport_rows` derives band position and extent from the same frame, bridging through
    the snapshot's source-line row table (not a second wrap model).
  - `minimap_track_click_progress` centres the clicked row, maps it back into the editor's rows and
    returns a scrollbar progress.
  - `editor_position_authority`, `EditorPositionAuthority` and `editor_scroll_owned_by_hand` were
    removed: there is no authority to choose.
- `crates/app/src/minimap/model.rs` / `worker.rs`
  - `source_visual_starts` interpolates source lines that share a reading-mode block; the minimap's
    exact row table is used by both band and click.
- `docs/adr/0104`, `0107`, `0108` — the chain that deliberately chose the measured extent and a
  source-line position. ADR-0108 D1 accepted the "small continuous variation" as honest; the reader
  reported both that variation and the later speed change as UX antipatterns, so ADR-0288 supersedes
  those clauses.
- Source guards that pinned the old behaviour around lines 1749, 1773, 2408, 2424, 2704, 2765, 6226,
  6820, 7304, 7803, 9172 and 9230 were rewritten for ADR-0288.

## Decisions (final)

- **D1 — both quantities are visual rows.** One row is one body-text row at
  `editor_scrollbar_row_height()`. Extent = viewport rows / document rows; position = top rows /
  (document rows − viewport rows). Source lines survive only in the source-unit navigation helpers
  the find reveal still uses.
- **D2 — the model stores per-block spans and a prefix table.** `block_rows[i]` is the block's visual
  rows (padding included on the first and last); `prefix_rows` has one sentinel past the last span.
  The next block's prefix is exactly the previous prefix plus its span, so the mapping is continuous
  at every block edge.
- **D3 — the model is synchronous, shape-keyed and cheap.** It is built in `sync_editor_visual_rows`,
  rebuilt on document/block/line/width/mode/code-wrap changes and at most every 400 ms while typing
  in an unchanged shape. A `0` wrap width uses the app's fallback column count rather than leaving
  the first painted frame on a one-row-per-block guess.
- **D4 — every block contributes the rows it paints.** `ceil(painted chars / effective columns)`, at
  least one row; a non-wrapping code block counts one row. First/last block carry the editor's
  top/bottom padding.
- **D5 — the position is the list's own offset.** `logical_scroll_top()` plus the block's measured
  painted height; the offset is a magnitude. No captured row, so no one-frame lag and no authority
  alternation. Wheel and drag share the same position source.
- **D6 — the frame clamps into one document and reports the end with one row of rounding room.**
  The list's measured maximum is consulted only to withdraw a bar when nothing scrolls.
- **D7 — a track press centres the thumb.** `(click - visible / 2) / (1 - visible)`.
- **D8 — a short minimap names the row under the pointer.** Panel fraction → document fraction →
  visual row → source position → editor visual row → centred tween. A press below the picture is the
  end. A clipped map keeps the scrollbar-position rule.
- **D9 — a short minimap drag uses the map's own travel.** `min(total_rows, panel_rows) - slider_rows`.

## Plan

1. [done] Pure visual-row helpers: spans, prefix, forward/inverse, block lookup.
2. [done] `EditorVisualRowsModel` stores per-block spans and prefix; padding included.
3. [done] `editor_scrollbar_units` / `editor_scrollbar_target_offset` use the visual-row forward and
   inverse mappings.
4. [done] Remove the observed-position authority and its tests; add continuity, speed and round-trip
   tests.
5. [done] Minimap band position/extent from the same frame; short-map click centring and band travel.
6. [done] Update every source-audit guard that pinned the old source-unit extent/position.
7. [done] New ADR-0288, CHANGELOG and this worklog; report and memory.
8. [done] Gates: `fmt-check`, `check-compile`, `clippy`, `test`, `audit-source`, `deny`,
   encrypted-vault audit, version and i18n checks. No commit until the reader says so.
9. [done] Live debug-bridge wheel probe on an isolated lab vault, before and after.
10. [done] Estimate an unpainted block by its whole span in the visual-row mapping
    (`editor_block_height`), keep the per-line metric on the source-unit paths, and pin both with a
    test and a source guard.
11. [done] Paint the editor thumb as a fractional capsule path inside the track's canvas; keep the
    box as the hitbox; decide the hover colour at paint time from the pointer; report the painted rect
    in the snapshot.
12. [done] Portable synthetic `click` in the debug bridge and the probe; live track/minimap/thumb/
    hover evidence.

## Verification log

- `just fmt` / `just fmt-check` — passed.
- `just check-compile` — passed (exit 0; only the pre-existing `block v0.1.6` future-incompat
  warning).
- `just clippy` — passed with `-D warnings`; same pre-existing note only.
- `just test` — **1460 passed, 0 failed, 2 ignored**.
- `just audit-source` — **PASS=1034 FAIL=0**.
- `just deny` — advisories, bans, licenses and sources all ok.
- `just audit-encrypted-vault` — SQLCipher configuration, KDF guard, diagnostics redaction and
  storage-backed reads present.
- `scripts/project_version.py --check` — `0.1.121 (release 0.1.121, iteration 121)`.
- `scripts/i18n_catalog.py --check --coverage` — every catalog covers all 1012 message ids.
- `bash scripts/cargo_toolchain.sh --run build -p inkvault-app --locked` — the debug binary the live
  probe runs was built from this tree.

## Live debug-bridge probe

Run on macOS on 2026-12-06 with an **isolated `HOME`** and a scratch vault under `$TMPDIR`, at
`127.0.0.1:7441`, through `tools/ux-probe/ux_probe.py` and its `Bridge` class (ADR-0169). The
reader's running app and vault were not touched. The fixture was `long-mixed.md`: 1200 source lines
alternating long soft-wrapped paragraphs with short hard-broken lines, 2000 visual rows including the
editor's top/bottom padding at the default 83-column wrap.

The probe used the reader's own input paths (`key`, `type`, `wheel`, `resize`), reading the same
`scrollbar_metrics` the renderer draws from. A harmless `escape` precedes each wheel tick because
this host's debug bridge cannot move the OS pointer; the paint that the key produces gives the list's
wheel hitbox a current frame. The wheel itself still goes through `PlatformInput::ScrollWheel` at the
editor list's centre.

| Phase | What was done | Result |
|---|---|---|
| Extent under scrolling | 120 × `wheel dy=-40` down, one sample per tick | 120 samples: `visible_fraction = 0.013033359311521053` in every one, **spread 0.0**; the thumb did not breathe crossing wrapped paragraphs and short-line runs. |
| Position under scrolling | same 120 samples | 119 positive progress deltas, **0 reversals**, 0 missing scrollbars; median `0.000698704`, min `0.000468202` (the first tick), max `0.000815155`. The residual max/median of 7/6 is the integer row estimate of one block, not the old ~8× source-line leap. |
| Bottom | 600 × `wheel dy=-400` until the list stopped, then three extra ticks | `progress = 1.0` exactly, `scroll_top = item 1184 offset 25`, extent constant; the three extra ticks kept `progress = 1.0` and did not move the list. |
| Top | 600 × `wheel dy=400` until the list stopped | `progress = 0.0` exactly, `scroll_top = item 0 offset 0.0`. |
| Width change | resize 1180 → 900 → 1180 logical px | extent changed once per shape change and stayed constant after settle (allowed shape-change class, not scrolling). |

Raw samples: `tmp/iter121-wheel-after-final.json` (final, 120 samples); the rejected first attempt
is `tmp/iter121-wheel-before.json`.

**Pointer presses on this host (second pass).** The bridge's `click` now synthesizes a move, a press
and a release through `Window::dispatch_event`, so the macOS limitation is gone. A 60 % press on the
editor track jumped to `progress = 0.60111` and a 40 % press on the minimap to `0.39889`; both were
stable after the tween (1.2 s), and a press on the thumb itself changed neither progress nor
position. Moving the pointer over the thumb set `scrollbar_hovered = true`; moving it away cleared
it. After each jump the reported painted thumb top was fractional (`406.0762`, `282.9238`), i.e. the
capsule really is placed at the fractional progress. Raw: `tmp/iter121g-live.txt`.

**Slow-scroll smoothness (second pass).** 120 ticks of `wheel dy=-2` produced **120 distinct painted
thumb tops**, delta `0.02117919921875`–`0.021240234375`, zero repeated positions. The laid-out box
that preceded the path could only move in 0.5 logical px steps (about once per two dozen ticks at
this pace), which is the stutter the path removes. Raw:
`tmp/iter121g-live.txt`.

The cold-click A/B that located the one-row fallback is in `tmp/iter121d-cold-minimap.txt` (fixed)
and `tmp/iter121d-cold-minimap-old.txt` (old fallback); the final landing is identical and the
intermediate offset into the target block differed (156 px vs 14 px).

## Merge

After the reader's go-ahead, `cargo clippy --fix` was run over the workspace (it found nothing to
rewrite), `just fmt` was applied, and the full gate set was re-run: `fmt-check`, `check-compile`,
`clippy` (`-D warnings`), `test` (1460 passed / 0 failed / 2 ignored), `audit-source`
(PASS=1034 FAIL=0) and `version-check` (`0.1.121`). The iteration was committed as `21713c2`
(`fix(app+docs+audit+tools): a scrollbar that does not breathe or twitch (iteration 121)`) and
pushed to `origin/main`.
