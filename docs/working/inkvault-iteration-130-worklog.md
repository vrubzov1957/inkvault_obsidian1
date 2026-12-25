# InkVault iteration 130 — display-targeted SVG and raster rasters, CPU+GPU cache budget, active-document cache priority, GPUI 0.3.16

**Status:** complete (PARTIAL: optional parsed-tree cache and macOS ImageIO deferred) · **Version:** `0.1.130` · **Date:** 2026-12-25

## Task

Implement the memory optimisations researched in `tmp/inkvault-svg-memory-research.md`
(2026-12-25, second pass; base HEAD `3d3898a`, iteration 129):

1. **Display-targeted SVG rasterisation (P0-1).** Rasterise SVG at
   `display size × DPR` with a 64 px width bucket and a 64 px bucket rule that never
   overshoots (round down when it stays at >= 98 % of the needed width); keep the
   declared logical size (`tree.size()`) unchanged so layout does not move. Pass the
   display box (`max_width`, `max_height` in CSS px) in `InlineImageRequest` for image
   rows only (never for formulas or data-URI fast path). Lazy re-rasterisation on
   column width/zoom changes: only visible images, only when the needed bucket exceeds
   the cached raster width and the ceiling, old raster stays on screen until the new
   one replaces it (no flicker); request target width is recorded so one bucket is
   requested once.
   - Acceptance: unit tests for bucket selection, logical size invariance, proportions,
     narrower box gives smaller raster, no refresh above the ceiling, refresh is
     requested once per bucket and the old image stays `Ready` until the result lands.
2. **CPU + GPU cache budget and visible protection (P0-2).**
   - `INLINE_IMAGE_CACHE_MAX_BYTES` = 64 MiB (CPU buffers), plus
     `INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES` = 128 MiB counting an estimated GPU copy
     of 1.25× the CPU bytes (gpui 0.3.9 `etagere` padding); effective CPU cap ≈ 57 MiB.
   - Entries record `seen_frame` (frame counter bumped once per `render` via
     `begin_frame`). `evict_ready_to_fit` never picks an entry seen in the current frame
     while any unseen entry exists; a single image larger than the whole budget may
     still evict the oldest entries (safety fallback).
   - Keep `last_access` LRU and `evicted_images` → `window.drop_image`.
   - Acceptance: cache tests for both caps, visible entry protection, fallback, and
     evicted `Arc<RenderImage>` delivered through `take_evicted_images`.
3. **Raster images (P0-3).** Downscale big photos/PNG to the display box × DPR (64 px
   bucket, never above the source resolution) with `fast_image_resize` (pure Rust,
   cross-platform, Bilinear) after `into_rgba8()` (no buffer clone; guard updated);
   keep `logical_width/height` equal to the source pixels so layout is unchanged.
   Raise source limits to 16384 px per side and 100 MP (`MAX_SOURCE_DECODE_ALLOC_BYTES`
   = 512 MiB) while the output still obeys `MAX_IMAGE_DIMENSION` 8192 and
   `MAX_DECODED_IMAGE_BYTES` 64 MiB. Photos over the old 16.78 MP ceiling (for example
   6000×4000) now decode instead of failing. No macOS-only ImageIO path (new unsafe
   section) in this iteration; cross-platform downsample is the single implementation.
   - Acceptance: tests that a >16.78 MP source passes source validation and is rejected
     by the old output validator, a moderate JPEG/PNG is downscaled to the display box
     with unchanged logical size, and no-target callers keep their behaviour (with an
     output-size clamp so oversized previews still decode).
4. **Cache hygiene (P1-1, P1-2, P1-3).**
   - Active-document priority: entries remember the document that drew them; eviction
     prefers entries from other documents; when the active document changes a 15 s
     grace deadline is set and `maintenance` evicts the inactive documents' ready
     rasters afterwards (evicted Arcs go to `evicted_images`; the window repaints and
     calls `window.drop_image`).
   - Worker channel capacity 8 → 4 (`InlineImageWorker::spawn(4)`).
   - `Failed` entries carry `failed_at` and retry after 30 s (`maintenance` removes
     them so the next frame re-dispatches).
   - `File` cache identity includes `(mtime, len)` through a 2 s thread-local stamp
     memo so an externally replaced file produces a new cache key without a per-frame
     `stat`.
   - A result whose rows were already out of the paint region when it landed
     (`seen_frame < frame`) is stored as stale and evicted first.
   - Acceptance: tests for active-document eviction order, inactive expiry, Failed TTL
     retry, stale-result demotion, file stamp key change, channel capacity 4.
5. **Optional parsed `usvg::Tree` cache (P2-1).** Not implemented in this iteration.
   Reason recorded in ADR-0298 and the report: it costs ~0.53 MiB per tree (32–48
   trees ≈ 24 MiB) and adds a second cache; enable it only if a live resize check shows
   re-rasterisation lag after this iteration.
6. **Upgrade `gpui-pre` 0.3.9 → 0.3.16 (P2-2)** after the workspace tests pass.
   Acceptance: pinned `=0.3.16` in `Cargo.toml` and `Cargo.lock`, no duplicate
   `resvg`/`image` majors, `cargo test`, `clippy`, `source-audit.sh` green, and a note
   of any API adaptations in the ADR/report.

## Initial repository state

- HEAD `3d3898a` (`feat(app): ship iteration 129`), clean working tree.
- `scripts/source-audit.sh` on HEAD: `SUMMARY: PASS=1047 FAIL=0` (per the research doc).
- Relevant code: `crates/app/src/inline_image.rs` (decoder, worker, cache),
  `crates/app/src/ui/window/editor_render.rs` (image row request/paint),
  `crates/app/src/ui/window/mod.rs` (worker spawn, tick drain, render drop_image),
  `crates/app/src/ui/window/formula.rs`, `table_layout.rs`, `inline_math.rs`,
  `crates/app/src/image_preview.rs`.

## Code map

- `crates/app/src/inline_image.rs` — constants, `ImageDisplayBox`, request/result,
  SVG/raster decoders, cache (`begin_frame`, `get`, `apply_result`, `evict_ready_to_fit`,
  `maintenance`, refresh bookkeeping), tests.
- `crates/app/src/ui/window/editor_render.rs` — pass the row's display box
  (`readable_width - image_indent`, `image_ceiling_px`) in the request; lazy refresh
  call while a `Ready` raster is drawn; call `begin_frame` once per render (from
  `window/mod.rs` render).
- `crates/app/src/ui/window/mod.rs` — worker `spawn(4)`, tick calls `maintenance`,
  `begin_frame` in `render`.
- `scripts/source-audit.sh` — update the cache cap string, the `to_rgba8` count guard,
  add `PY130A` covering the new invariant names and iteration docs.
- `Cargo.toml`, `Cargo.lock`, `packager.json` — `0.1.130` / iteration `130`,
  `fast_image_resize = "=6.2.0"`, then `gpui-pre` `=0.3.16`.

## Hypotheses and checks

- H1: the current 128 MiB CPU-only cap plus gpui 0.3.9 `etagere` padding lets live
  CPU+GPU rasters reach ~355 MiB; a 64 MiB CPU cap with a 128 MiB CPU+GPU estimate
  keeps the pair ≈ 110–150 MiB. Check: cache unit tests assert both caps; live check
  optional (debug bridge).
- H2: rasterising SVG at display × DPR yields ~1400 px rasters for a 700 CSS column
  instead of 1800 px, cutting pixels ~35–40 % with no Retina blur. Check: unit tests on
  target sizes for 900×540 and 1400×456 fixtures.
- H3: 64 px width buckets avoid the measured slow widths mostly (1664 stays possible
  but only on the background worker, at most once per bucket). Check: pure bucket
  function tests; render stays on the worker.
- H4: `into_rgba8()` removes a copy in the raster path. Check: guard count + decode
  tests.

## Work plan

- [x] 1. `Cargo.toml`: add `fast_image_resize = "=6.2.0"`, update lock; verify build.
- [x] 2. `inline_image.rs`: constants, display box type, worker request/result plumbing,
       channel capacity, SVG target rasterisation and bucket helper.
- [x] 3. `inline_image.rs`: raster downscale, source limits, `into_rgba8`, file stamp
       identity.
- [x] 4. `inline_image.rs`: cache budget (CPU + GPU estimate), `begin_frame`,
       `seen_frame`, active-doc priority + grace, Failed TTL, stale results, refresh
       bookkeeping and `refresh_if_needed`.
- [x] 5. `editor_render.rs` / `window/mod.rs`: pass display box, call `begin_frame`,
       `maintenance`, lazy refresh dispatch in the `Ready` branch.
- [x] 6. Unit tests for all new behaviours; run focused tests.
- [x] 7. Update `source-audit.sh` guards + add `PY130A`.
- [x] 8. Version bump to `0.1.130` / iteration `130`; ADR-0298, ADR README, CHANGELOG,
       report; `check_report.py`.
- [x] 9. Full checks: fmt, focused tests, workspace tests, clippy, audit, version check.
- [x] 10. After tests pass: bump `gpui-pre`/`gpui-platform` to `=0.3.16`, update lock,
       adapt to breaking API, re-run checks. `gpui-pre-macros 0.3.16` needs `str::trim_prefix`
       (Rust 1.100.0), so the toolchain/MSRV were raised to 1.100.0/1.100 and `resvg` to `=0.49.0`
       (matching `gpui-pre 0.3.16`'s `resvg ^0.49`).
- [x] 11. Final worklog/report update and repo hygiene (`git status`).

## Decisions, risks, must-not-break

- Keep `fn decode_svg_bytes(bytes: &[u8], dpr: f32)` and
  `fn load_and_decode(source: &InlineImageSource, dpr: f32)` signatures as wrappers
  (guards 15638/15640).
- Keep `let key = source_of_bytes.cache_key(image.content_key)` and the projected
  data-URI key path (guard 1776); the bucket is **not** part of `InlineImageKey`.
- Keep `MAX_IMAGE_DIMENSION: u32 = 8192`, `MAX_DECODED_IMAGE_BYTES: usize = 64 * 1024 * 1024`
  and `SVG_DPR_MAX_RASTER_BYTES: usize = 4 * 1024 * 1024` for the no-target path.
- Never panic on malformed input; every new arithmetic uses saturating/checked ops.
- Cross-platform only: `fast_image_resize` is pure Rust; no macOS-only branch.
- `image_preview.rs` keeps the old ceilings (paste preview is separate from the editor
  asset path).
- Formula rasters keep `target_box = None` and the existing DPI logic.

## Open questions

- Whether gpui-pre 0.3.16 breaks workspace APIs; resolved during item 10 with the
  upstream breaking notes and compiler output.

## Verification log

| Command | Result | Notes |
|---|---|---|
| `python3 /Users/user/Dev/skills_collection1/iterative-development/scripts/repo_recon.py .` | not run | recon done by direct file reads |
| `cargo test -p inkvault-app --locked --offline inline_image::tests` | passed | 42 passed, 0 failed (after fixing 5 initial test fixture/accounting failures) |
| `cargo test --workspace --locked --offline` (before GPUI bump) | passed | exit 0 |
| `cargo check --workspace --all-targets` (after GPUI bump, Rust 1.100.0) | passed | exit 0; 1 dead-code warning on the compatibility wrapper, allowed |
| `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings` | passed | exit 0 after fixing 1.100 lints and GPUI API changes |
| `cargo test --workspace --locked --offline` (after GPUI bump) | passed | exit 0 |
| `cargo fmt --all --check` | passed | exit 0 |
| `bash scripts/source-audit.sh` | passed | `PASS=1048 FAIL=0` |
| `python3 scripts/project_version.py --check` | passed | `0.1.130`, release `0.1.130`, iteration `130` |
| `python3 scripts/i18n_catalog.py --check` | passed | 1029 message ids, 1 catalog |
| `python3 .../check_report.py docs/iteration_reports/inkvault-iteration-130-report.md` | passed | no errors or warnings |
| `cargo check --workspace --all-targets` (after the RefCell panic fix) | passed | exit 0, Rust 1.100.0 |
| `cargo test --workspace` (after the RefCell panic fix) | passed | 32 suites, 1538 passed, 0 failed, 2 ignored |
| `bash scripts/source-audit.sh` (after the RefCell panic fix and guard) | passed | exit 0, all guards including the new `PY130A` borrow assertion |
| `cargo fmt --all --check` (after the RefCell panic fix) | passed | exit 0 |
| `just package-macos` (clean `target/`, after the fix) | passed | release compile 6m 16s, total 6m 33s; `dist/InkVault.app` (ad-hoc), `.dmg`, `.zip` |
| Launch `dist/InkVault.app/Contents/MacOS/inkvault` on the `InkvaultBasic` vault (66-SVG note) | passed | stayed alive >20 s, no stderr panic; the previous 0.1.130 build aborted there within seconds |
| User on-screen check | passed | confirmed the app works after the fix |

## Step log

- 2026-12-25: Recon complete: research doc read, code map located, guards inspected
  (`source-audit.sh` lines 1776–1777, 12359–12367, 15629–15660). Worklog created.
- 2026-12-25: Items 1–8 implemented: `fast_image_resize = "=6.2.0"`; display-targeted SVG and
  raster decode; CPU+GPU cache budget, visible protection, active-document priority, Failed TTL,
  file stamp key, 4-slot channels, lazy refresh; `editor_render.rs` and `window/mod.rs` wiring;
  guards updated and `PY130A` added; version `0.1.130`; ADR-0298, README, CHANGELOG written.
  Focused `inline_image` tests passed (42) and the full workspace test run passed before the GPUI
  bump.
- 2026-12-25: Item 10 started: `gpui-pre`/`gpui-pre-platform` =0.3.16, `resvg` =0.49.0. First
  compile failed in `gpui-pre-macros 0.3.16` (`str::trim_prefix` unstable on 1.99.1); raised
  `rust-toolchain.toml` to 1.100.0, `rust-version` to 1.100 in workspace/plugin/SDK manifests,
  plugin preflight/cargo scripts and Justfiles, README and plugin quickstart; `source-audit.sh`
  toolchain literal updated. Checking the workspace on 1.100.0 now.
- 2026-12-25: GPUI 0.3.16 / Rust 1.100.0 adaptation complete: `gpui::Path` non-generic and
  opaque (scrollbar capsule test adapted), `ScrollEvent { source: ScrollSource::Pointer }`,
  `ScrollWheelEvent`/`on_scroll_wheel` renamed to `ScrollEvent`/`on_scroll`, dynamic debug
  keystrokes via `Keystroke::parse_with_os`, `open_window` tasks detached with
  `detach_and_log_err`. Fixed Rust 1.100 clippy lints (`needless_range_loop`, `manual_clamp`,
  `assertions_on_constants`, `field_reassign_with_default`). `cargo check`, `clippy -D warnings`,
  full workspace tests and `fmt --check` pass; `source-audit.sh` passes `PASS=1048 FAIL=0` after
  fixing the `PY130A` quoting and making the iteration 97 guard check `.to_rgba8(` so it does not
  match inside `into_rgba8`; `project_version.py --check`, `i18n_catalog.py --check` and
  `check_report.py` pass. Report written with status PARTIAL for the deferred optional items and
  the unperformed visual check.
- 2026-12-25 (post-build crash fix): opening `InkvaultBasic/автор-детские-записи-школьник-проекты-гемини-20261221.md`
  (66 SVG diagrams) aborted the 0.1.130 app immediately. Crash report `tmp/panic130-1.txt`
  (SIGABRT on the main thread) and a direct launch of the installed 0.1.130 binary on the vault
  reproduced it with `thread 'main' panicked at crates/app/src/ui/window/editor_render.rs:1525:39:
  RefCell already borrowed`. Root cause: `if let Some(state) = inline_image_cache.borrow_mut().get(key, owner)`
  keeps the scrutinee's `RefMut` temporary alive for the whole `if let` body (edition 2024 drops it
  before the `else` arm only), and the body called `inline_image_cache.borrow_mut().refresh_if_needed(...)`
  on the first `Ready` raster — a second mutable borrow on the paint thread, i.e. a panic on the
  first frame after an image finished decoding. The data-URI fast path was reshaped the same way
  for hygiene. Fix: one `RefMut` in a plain block covers `cache.get` and `cache.refresh_if_needed`,
  returning `(state, refresh)`; the request dispatch / `cancel_refresh` happen after the block.
  Added a `PY130A` guard asserting the `if let ... borrow_mut().get` pattern is gone and the
  single-borrow block exists. `cargo check`, `cargo test --workspace` (1538 passed, 0 failed),
  `cargo fmt --all --check` and `source-audit.sh` pass; clean `just package-macos` built in
  6m 33s (release compile 6m 16s) and the packaged binary opened the same vault/note without a
  panic; the user confirmed it works on screen.
- 2026-12-25 (build note): `target/` was deleted before the final package build, so the 6m 16s
  release compile is a from-scratch build; `rusage_info_v4` CPU counters on Apple Silicon are in
  mach ticks (24 MHz), not nanoseconds, so `proc_stat` had to be replaced by a `mach_timebase_info`
  based meter to verify that `rustc` really was using a full core during the LTO step.
