# Iteration 130 report: display-targeted inline rasters, CPU + GPU cache budget and GPUI 0.3.16

**Project:** InkVault · **Date:** 2026-12-25 · **Version:** `0.1.130` · **Working document:**
`docs/working/inkvault-iteration-130-worklog.md`

## Status

**PARTIAL** (implementation, automated checks, packaging and the on-screen check on the 66-SVG
note are complete after the post-build panic fix below; the optional parsed `usvg::Tree` cache and
the macOS ImageIO fast path are deliberately deferred and documented in ADR-0298)

## What was done

- **Display-targeted SVG rasters (D1).** Inline SVG documents are now rasterised for the display
  box of the row (`InlineImageRequest.target_box: Option<ImageDisplayBox>`) at display width ×
  DPR, rounded to a 64 px width bucket (`needed/64` floor when that keeps ≥ 98 % of the needed
  width, otherwise ceil) and clamped by the raster ceiling. The physical raster is bounded by
  `SVG_TARGET_MAX_RASTER_BYTES` (8 MiB), `MAX_IMAGE_DIMENSION` and DPR; the logical size reported
  to layout stays `tree.size()` and `DecodedInlineImage` records `native_width`. Non-editor callers
  (formula and inline-math previews, table layout) pass `target_box: None` and keep the pre-130
  HiDPI boost. `editor_render.rs` passes the readable width × reading-mode ceiling as the box.
- **Lazy refresh when the display box grows (D2).** `InlineImageCache::refresh_if_needed` requests
  a new raster once per bucket when the row's box needs more pixels than the Ready entry carries.
  The old Ready raster stays visible until the replacement arrives; the old Arc is moved through
  `evicted_images`. A failed queue submission calls `cancel_refresh`.
- **CPU + GPU cache budget (D3).** `INLINE_IMAGE_CACHE_MAX_BYTES` is 64 MiB (CPU) and
  `INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES` is 128 MiB with `gpu_estimate_bytes(cpu) = cpu +
  cpu/4` (1.25×), giving an effective CPU cap of about 56.9 MiB. The render path calls
  `begin_frame()` before reading evictions; `seen_frame` protects rasters drawn in the current
  frame, LRU `last_access` order drives eviction, a single oversized entry can still be evicted,
  and `window.drop_image` still frees the GPU image on removal.
- **Raster decode limits and downscale (D4).** Source images may now decode up to
  `MAX_SOURCE_IMAGE_DIMENSION = 16384`, `MAX_SOURCE_IMAGE_PIXELS = 100_000_000` and
  `MAX_SOURCE_DECODE_ALLOC_BYTES = 512 MiB`, validated by `validate_source_dimensions` before
  allocation. The output stays bounded by `MAX_IMAGE_DIMENSION = 8192` and
  `MAX_DECODED_IMAGE_BYTES = 64 MiB`. `raster_target_size` downscales to the display box × DPR
  (64 px bucket, never upscaling) using `fast_image_resize 6.2.0` Bilinear (pure Rust,
  MIT OR Apache-2.0, cross-platform); `into_rgba8()` replaces the cloning `to_rgba8()`.
  `logical_*` reports the source pixel size.
- **Cache identity and lifecycle (D5).** File-cache identity includes `(mtime nanos, len)` with a
  2 s thread-local memo (`file_identity_target`, `FILE_STAMPS`, `clear_file_stamp_cache` for tests).
  The worker uses four channel slots (`InlineImageWorker::spawn(4)`). `Failed` entries retry after
  `FAILED_RETRY_AFTER` (30 s). Eviction prefers entries of inactive documents after a 15 s grace
  (`INACTIVE_DOCUMENT_GRACE`, `active_doc`, `inactive_deadline`), and results for rows not visible
  in the current frame are stored demoted (`stale = true`, `last_access = 0`) so they leave first.
  The window tick calls `maintenance(std::time::Instant::now())`.
- **GPUI 0.3.16 and Rust 1.100.0 (D7).** After the pre-upgrade workspace tests passed,
  `gpui-pre` and `gpui-pre-platform` moved from `=0.3.9` to `=0.3.16`, and `resvg` from `=0.46.0`
  to `=0.49.0` so the graph has one SVG engine (`gpui-pre 0.3.16` requires `resvg ^0.49`).
  `gpui-pre-macros 0.3.16` calls `str::trim_prefix`, stabilised in Rust 1.100.0 (issue #142312),
  so `rust-toolchain.toml` moved from `1.99.1` to `1.100.0`; workspace, plugin and SDK MSRV fields
  moved from `1.99` to `1.100`; plugin preflight/cargo scripts, plugin Justfiles, README and the
  plugin quickstart were updated with the toolchain literal in `source-audit.sh`. API adaptations:
  opaque non-generic `gpui::Path` (scrollbar capsule test checks the fractional capsule bounds and
  that the fill path builds), `PlatformInput::Scroll(ScrollEvent { source: ScrollSource::Pointer,
  .. })`, deprecated `ScrollWheelEvent`/`on_scroll_wheel` renamed to `ScrollEvent`/`on_scroll`,
  dynamic debug keystrokes parsed with `Keystroke::parse_with_os(stroke, cx.platform_info().os)`,
  and `cx.open_window` now returns a `Task` that is detached with `.detach_and_log_err(cx)` so
  opening is not cancelled when the task value is dropped. New Rust 1.100 clippy lints were fixed
  (`needless_range_loop` in the core golden test, `manual_clamp`, `assertions_on_constants`,
  `field_reassign_with_default`).
- **Iteration packaging.** Version `0.1.130` / iteration `130` in `Cargo.toml`, `Cargo.lock`,
  `packager.json`; ADR-0298 and its `docs/adr/README.md` row; CHANGELOG entry; this report;
  worklog; `source-audit.sh` guard updates plus the new `PY130A` guard; older version assertions
  updated to `0.1.130`.

## Post-build crash fix (RefCell double borrow)

The first packaged 0.1.130 build aborted as soon as a note with inline SVG diagrams was opened
(`InkvaultBasic/автор-детские-записи-школьник-проекты-гемини-20261221.md`, 66 diagrams). The
macOS crash report (`tmp/panic130-1.txt`) showed SIGABRT on the main thread inside the render
callback; launching the installed 0.1.130 binary on the vault reproduced it with:

```
thread 'main' panicked at crates/app/src/ui/window/editor_render.rs:1525:39:
RefCell already borrowed
```

**Cause.** The new lazy-refresh path in `editor_render.rs` looked the image up with
`if let Some(state) = inline_image_cache.borrow_mut().get(key, owner) { ... }`. On edition 2024
the scrutinee's `RefMut` temporary is still alive for the whole `then` block (only the `else`
arm is protected), so the `inline_image_cache.borrow_mut().refresh_if_needed(...)` call inside
that block was a second mutable borrow on the same `RefCell` — a panic on the paint thread as
soon as an entry became `Ready` (the first frames only see `Pending`, which is why the app
survived until a picture finished decoding). The data-URI fast path used the same `if let`
shape, although without a nested borrow.

**Fix.** `editor_render.rs` now takes one `RefMut` in a plain block that performs both
`cache.get(key, owner)` and, for a `Ready` state, `cache.refresh_if_needed(key, owner,
image_target_box, dpr)`, returning `(state, refresh)`; the request dispatch and the
`cancel_refresh` fallback happen after the block ends. The data-URI lookup binds its result
before matching as well. `scripts/source-audit.sh` (`PY130A`) now asserts that the
`if let Some(state) = inline_image_cache.borrow_mut().get` pattern is absent and that the
single-borrow block with `cache.refresh_if_needed(` exists.

**Verification.** `cargo check --workspace --all-targets`, `cargo test --workspace` (32 suites,
1538 passed, 0 failed, 2 ignored), `cargo fmt --all --check` and `source-audit.sh` pass after the
fix. A clean `just package-macos` (empty `target/`) compiled release in 6m 16s (6m 33s total) and
produced `dist/InkVault.app`, `dist/InkVault-0.1.130-macos-arm64.dmg` and
`dist/InkVault-macos-arm64.zip`. Launching `dist/InkVault.app/Contents/MacOS/inkvault` on the
`InkvaultBasic` vault (the same note that aborted the previous build) stayed alive with no panic,
and the user confirmed the app works on screen.

## Changed and new files

- `crates/app/src/inline_image.rs` — display box type, 64 px bucketing, SVG target
  rasterisation, raster downscale with `fast_image_resize`, source limits, `into_rgba8`,
  CPU+GPU cache budget, visible protection, active-document eviction priority, Failed TTL, stale
  demotion, refresh bookkeeping, file-stamp identity, and focused unit tests.
- `crates/app/src/ui/window/editor_render.rs` — `ImageDisplayBox` for the editor row, request
  `target_box`, lazy refresh dispatch, `scrollbar_capsule_path` returns `gpui::Path`.
- `crates/app/src/ui/window/mod.rs` — `InlineImageWorker::spawn(4)`, cache maintenance in the
  tick, `begin_frame()` in render, `ScrollEvent`/`ScrollSource::Pointer` for the debug wheel.
- `crates/app/src/ui/window/tests.rs` — scrollbar capsule test adapted to opaque `gpui::Path`.
- `crates/app/src/ui/window/debug.rs` — dynamic `Keystroke::parse_with_os`.
- `crates/app/src/ui/window/settings.rs`, `overlays.rs` — `on_scroll`/`ScrollEvent` rename.
- `crates/app/src/bootstrap.rs`, `crates/app/src/ui/window/about.rs` — detached `open_window`
  tasks via `detach_and_log_err`.
- `crates/core/tests/display_map_golden.rs` — range loop rewritten for the 1.100 clippy lint.
- `Cargo.toml`, `crates/app/Cargo.toml`, `Cargo.lock`, `packager.json` — `fast_image_resize
  = "=6.2.0"`, `gpui-pre`/`gpui-pre-platform` `=0.3.16`, `resvg` `=0.49.0`, MSRV `1.100`,
  version `0.1.130`.
- `rust-toolchain.toml`, `scripts/plugin-preflight.sh`, `scripts/plugin-preflight.ps1`,
  `scripts/plugin-cargo.sh`, `plugins/*/Justfile`, `plugins/*/Cargo.toml`,
  `sdk/rust/inkvault-plugin-sdk/Cargo.toml`, `docs/plugins/quickstart.md`, `README.md` — toolchain
  and MSRV moved to Rust 1.100.0 / 1.100.
- `docs/adr/0298-iteration-130-display-targeted-rasters-cpu-gpu-cache-budget.md`,
  `docs/adr/README.md`, `CHANGELOG.md`, `docs/working/inkvault-iteration-130-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-130-report.md`, `scripts/source-audit.sh`.

## Key decisions

- **D1 — rasterise SVGs for the display box, not for the declared size.** A 1400 px diagram drawn
  at 500 CSS px no longer allocates a 1400 × 840 (or 2800 × 1680 at 2×) raster. Bucketing to
  64 px bounds the number of rerasterisations during a resize while keeping a 2 % visual tolerance
  on the floor bucket.
- **D2 — keep the old raster until the new one is ready.** A refresh must not flash or remove the
  visible image; the old `Arc` goes through `evicted_images` so the GPU image is dropped
  deterministically.
- **D3 — budget CPU and GPU together.** The research measured 66 SVGs at 376.7 MiB, roughly 2.5×
  the CPU bytes on the GPU side of the old cache. A 64 MiB CPU cap and 128 MiB total with a 1.25×
  GPU estimate keeps the cache near 57 MiB CPU / 71 MiB GPU; `seen_frame` avoids evicting the
  images the current frame just painted.
- **D4 — allow large source files but bound the output.** The old 8192 px / 64 MiB source rejection
  dropped ordinary 50 MP photos (a 3120 × 4208 JPEG was 50.1 MiB). Decoding up to 512 MiB with
  explicit dimension validation and always downscaling to the display box removes the failure while
  the output stays capped. `fast_image_resize` was integrated (6.2.0, pure Rust, MIT OR Apache-2.0,
  already cached) instead of a hand-written resampler.
- **D5 — bound failure and churn.** Active-document priority with a 15 s grace stops background
  tabs from evicting the reader's current pictures, `Failed` TTL lets a transient file error retry,
  the file stamp catches same-path edits, four worker slots avoid queueing one slow SVG behind many
  small ones, and stale results are demoted instead of polluting the visible set.
- **D6 — parsed `usvg::Tree` cache deferred (not implemented).** It was planned as an optional
  layer in front of rasterisation because a parsed tree is about 0.53 MiB (about 24 MiB for 32–48
  documents) and would save parse work when the same SVG is rerasterised for a new bucket. It is
  deferred because the primary memory win is the display-targeted raster (D1) and the CPU cache
  budget (D3), and a tree cache adds a second eviction policy and memory budget that this
  iteration does not need yet. Enable it if resize measurements show SVG parsing (`usvg` parse)
  taking a noticeable share of the worker time on large vaults; the natural place is next to
  `InlineImageCache` with its own byte budget derived from the same total budget.
- **D7 — GPUI 0.3.16 with Rust 1.100.0, and no macOS ImageIO fast path.** 0.3.16 provides dedicated
  textures for tiles over 512 px and automatic release of inactive GPU image tiles, which directly
  addresses the GPU side of the research. It requires `resvg ^0.49` and `str::trim_prefix` (Rust
  1.100.0), so the toolchain and MSRV follow. A macOS-only ImageIO decode path was rejected because
  it would add an `unsafe` section and platform-specific code for a modest decode-speed gain;
  `fast_image_resize` and `image` stay cross-platform. The synchronous SVG parse in GPUI 0.3.16
  (upstream PR #329 is not in this release) remains a future upstream dependency.

## Verification

| Check | Result | Notes |
| --- | --- | --- |
| `cargo fmt --all --check` | passed | run after all code edits |
| `cargo check --workspace --all-targets` | passed | Rust 1.100.0, GPUI 0.3.16 |
| `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings` | passed | exit 0 |
| `cargo test -p inkvault-app --locked --offline inline_image::tests` (before GPUI bump) | passed | 42 passed, 0 failed |
| `cargo test --workspace --locked --offline` (before GPUI bump) | passed | exit 0 |
| `cargo test --workspace --locked --offline` (after GPUI bump and Rust 1.100.0) | passed | exit 0 |
| `bash scripts/source-audit.sh` | passed | all guards including `PY130A` (re-run after the crash fix) |
| `cargo check --workspace --all-targets` (after the crash fix) | passed | exit 0 |
| `cargo test --workspace` (after the crash fix) | passed | 32 suites, 1538 passed, 0 failed, 2 ignored |
| `cargo fmt --all --check` (after the crash fix) | passed | exit 0 |
| `just package-macos` (clean `target/`, after the crash fix) | passed | release compile 6m 16s, total 6m 33s; `dist/InkVault.app` (ad-hoc), `.dmg`, `.zip` |
| Launch `dist/InkVault.app/Contents/MacOS/inkvault` on the `InkvaultBasic` vault | passed | stayed alive on the 66-SVG note with no stderr panic |
| `python3 scripts/project_version.py --check` | passed | version `0.1.130` |
| `python3 scripts/i18n_catalog.py --check` | passed | catalog unchanged |
| `python3 check_report.py docs/iteration_reports/inkvault-iteration-130-report.md` | passed | no errors |
| `manual visual check` on screen | passed | user confirmed the fixed app works on screen |

## Commands

```bash
bash scripts/cargo_toolchain.sh --run fmt --all --check
CARGO_NET_RETRY=5 bash scripts/cargo_toolchain.sh --run check --workspace --all-targets
bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
bash scripts/cargo_toolchain.sh --run test --workspace --locked --offline
bash scripts/source-audit.sh
python3 scripts/project_version.py --check
python3 scripts/i18n_catalog.py --check
python3 /Users/user/Dev/skills_collection1/iterative-development/scripts/check_report.py docs/iteration_reports/inkvault-iteration-130-report.md
```

## Not done and limitations

- **Parsed `usvg::Tree` cache (D6):** deferred with its rationale, budget and trigger condition in
  Key decisions; it is a future optimisation, not part of the 0.1.130 behaviour.
- **macOS ImageIO decode fast path:** deferred to avoid a new `unsafe` section and
  platform-specific code; raster decode stays cross-platform.
- **Visual confirmation on screen:** after the crash fix the packaged app opened the 66-SVG note
  in `InkvaultBasic` without a panic and the user confirmed it works on screen. A dedicated
  scripted pass across a 64 px resize boundary, large photos and the About/Settings/Landing
  windows was not recorded separately.
- **Plugin trees:** the plugin/SDK `rust-version` and preflight scripts moved to 1.100, but the
  plugin sample trees were not rebuilt on 1.100.0 in this iteration; CI builds them with the
  pinned toolchain.
- **Feed/network:** crates.io index access was intermittent during the GPUI upgrade; the lock was
  updated successfully and all checks ran `--locked --offline` afterwards.

## Notes for the next iteration

- Measure worker resize latency with a large SVG vault; if `usvg` parsing dominates, add the D6
  parsed-tree cache with a byte budget next to the inline-image cache.
- Upstream GPUI PR #329 (off-thread SVG/raster preparation) is not in 0.3.16; recheck newer
  `gpui-pre` releases for it and for any further texture-atlas changes.
- `rust-toolchain.toml` is now `1.100.0`; keep plugin/SDK MSRV (`1.100`), plugin scripts/Justfiles
  and the `source-audit.sh` toolchain literal in sync on the next toolchain bump.
- `fast_image_resize = "=6.2.0"` is in `cargo-deny` scope; its MIT OR Apache-2.0 licence follows
  the allow list, but CI `cargo deny check` should be watched on the first run.
