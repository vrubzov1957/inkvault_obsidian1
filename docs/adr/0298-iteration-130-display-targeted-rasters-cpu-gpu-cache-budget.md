# ADR-0298: Iteration 130 — display-targeted rasters, CPU + GPU cache budget, active-document priority

- Status: Accepted
- Date: 2026-12-25
- **Refines:** ADR-0222 (inline images), ADR-0295 (HiDPI rasterisation and logical image size,
  iteration 127), ADR-0253 (pinned GPUI).
- **Research:** `tmp/inkvault-svg-memory-research.md` (second pass, 2026-12-25).

## Context

A note with ~50–70 SVG diagrams raised InkVault's physical footprint from ~300 MB to ~600 MB
(peak 708 MB), and switching between notes with different diagrams kept growing it. The research
found four causes:

1. SVG diagrams were rasterised at the size declared inside the file (after iteration 127 also
   doubled in the files themselves), not at the size they are displayed at. For a default
   ~700 CSS px column on a 2× display, 66 diagrams produced 376.7 MiB of BGRA where ~237 MiB
   covers the same physical pixels.
2. The cache cap counted CPU bytes only. gpui 0.3.9's sprite atlas pads large tiles in `etagere`
   buckets, so live GPU textures were up to 1.8× the CPU bytes; CPU + GPU reached ~355 MiB at a
   128 MiB CPU cap.
3. Switching notes never released the previous note's rasters; eviction could pick an image being
   painted in the current frame; `Failed` entries stayed forever; the file cache key hashed only
   the path, so an externally replaced image stayed stale.
4. Large raster photos were decoded at full resolution (a 3120×4208 JPEG held 50.1 MiB) and
   anything over 16.78 MP (for example a 6000×4000 camera photo) failed with "preview memory
   limit" because the output ceiling was applied to the source.

## Decision

- **D1 — display-targeted SVG.** `InlineImageRequest` carries
  `target_box: Option<ImageDisplayBox>` (`max_width`, `max_height` in CSS px) for image rows
  only; formulas, the data-URI fast path and the image preview tab pass `None`. The worker
  rasterises SVG at `display size × DPR`, rounded to a 64 px width bucket that rounds down when
  the floor keeps ≥ 98 % of the needed width (so 1800 → 1792, not 1856; 1400 → 1408). The
  raster is capped by `MAX_IMAGE_DIMENSION` (8192), the DPR ceiling (2×), and an 8 MiB per-SVG
  raster cap. `logical_width`/`logical_height` stay `tree.size()`, so layout does not move.
  `decode_svg_bytes(bytes, dpr)` and `load_and_decode(source, dpr)` remain as test/helper
  wrappers around the boxed path with `None`, keeping the pre-130 rule for callers without a box.
- **D2 — lazy re-rasterisation without flicker.** A `Ready` entry records its raster's physical
  width, the largest useful width (`native_width`: the DPR/raster-budget ceiling for SVG, the
  source width for a raster), and the bucket already requested. When a wider column, zoom or
  window needs a higher bucket, `refresh_if_needed` answers `true` once per bucket; the caller
  dispatches a new request with `target_box` while the old `Ready` raster stays on screen. The
  result replaces the raster in the same content-keyed entry and parks the old `Arc<RenderImage>`
  in `evicted_images`. The bucket is not part of `InlineImageKey`. The lookup and the refresh
  decision share one `RefMut` in a plain block: an `if let ... borrow_mut().get(...)` scrutinee
  keeps its guard alive for the whole body on edition 2024, and a second `borrow_mut()` there
  panicked with `RefCell already borrowed` on the first `Ready` raster (post-build crash fix,
  guarded in `source-audit.sh` `PY130A`).
- **D3 — CPU + GPU budget and visible protection.** `INLINE_IMAGE_CACHE_MAX_BYTES` is 64 MiB
  (CPU buffers) and `INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES` is 128 MiB, charging every ready
  raster an estimated GPU copy of 1.25× its CPU bytes (`gpu_estimate_bytes`, covering `etagere`
  padding in gpui 0.3.9). The effective CPU ceiling is `128 / 2.25 ≈ 56.9 MiB`, 8–14
  display-sized rasters. `render` calls `begin_frame`; `get` marks entries with the current
  frame. Eviction never picks an entry seen in the current frame while any unseen entry exists
  (a single image larger than the whole budget may still evict the oldest entry as a fallback).
  LRU `last_access` and `evicted_images` → `window.drop_image` stay.
- **D4 — raster photos downscaled to the display.** Source images are validated against separate
  source limits (`MAX_SOURCE_IMAGE_DIMENSION` 16384 px per side, `MAX_SOURCE_IMAGE_PIXELS`
  100 MP, `MAX_SOURCE_DECODE_ALLOC_BYTES` 512 MiB); `MAX_IMAGE_DIMENSION` (8192) and
  `MAX_DECODED_IMAGE_BYTES` (64 MiB) stay as output ceilings. Decoding takes the RGBA buffer
  with `into_rgba8()` (no clone) and, when the display box × DPR (64 px bucket, never above the
  source) is smaller than the source, downscales with `fast_image_resize` 6.2.0 (Bilinear, pure
  Rust SIMD/NEON, MIT OR Apache-2.0, one cross-platform implementation). `logical_*` stays the
  source pixel size. Without a display box the source is clamped to fit the output ceilings, so
  large photos still open in the image tab. No macOS-only ImageIO path was added: it would need a
  new `unsafe` section (`CGContext` drawing) for a macOS-only speed-up while the cross-platform
  path already cuts memory by ~75 %; it is noted as a future option.
- **D5 — cache hygiene.** Entries record the last drawing document; eviction prefers other
  documents' rasters, then stale results, then oldest `last_access`. An active-document change
  starts a 15 s grace timer; `maintenance` then drops ready rasters of inactive documents and
  pushes them to `evicted_images` (the tick reports the change so the window repaints and drops
  the GPU tiles). `Failed` entries store `failed_at` and retry after 30 s. The file source's
  cache identity includes `(mtime nanos, len)` behind a 2 s thread-local stamp memo, so an
  externally replaced file gets a new key without a per-frame `stat`. The worker's request and
  result channels are bounded to 4 instead of 8. A result whose row had left the paint region
  (`seen_frame < frame`) is stored stale with `last_access = 0` and evicted first.
- **D6 — parsed `usvg::Tree` cache deferred.** The research showed ~0.53 MiB per tree and
  1.8–2× faster re-rasterisation when the parsed tree is kept (~14.5 ms parsing saved per
  diagram). It was not added in this iteration because it is a second cache holding ~24 MiB for
  32–48 trees and would only pay off if a live resize check shows refresh lag. Enable it later
  (LRU, ≤ 24 MiB, only for SVGs) if resizing a diagram-heavy note feels slow; re-rasterisation
  today happens on the background worker once per 64 px bucket.
- **D7 — `gpui-pre` upgraded 0.3.9 → 0.3.16 and the toolchain raised to Rust 1.100.0** after the
  workspace tests passed. 0.3.16 brings exact dedicated textures for tiles > 512 px and automatic
  cleanup of inactive GPU image tiles. `gpui-pre-macros 0.3.16` uses `str::trim_prefix`, which
  stabilised in Rust 1.100.0 (tracking issue #142312), so `rust-toolchain.toml` moves from
  `1.99.1` to `1.100.0` and the workspace MSRV / plugin manifests from `1.99` to `1.100`.
  `resvg` moves to `=0.49.0` because `gpui-pre 0.3.16` depends on `resvg ^0.49`; keeping `0.46`
  would have put two `resvg` majors in the graph. API adaptations are recorded in the iteration
  report.

## Performance assessment

- Paint hot path: unchanged per row (one `get`, one width compare when a raster is `Ready`
  and requests a refresh); no parsing, no stat (2 s memo), no worker wait. Layout sizes are
  unchanged because only the physical sample count changes.
- Worker: smaller SVG rasters (~35–40 % fewer pixels at a 700 CSS column) lower rasterisation
  cost; raster photos pay one Bilinear downscale (and no longer clone the RGBA buffer).
- Memory: simulated CPU + GPU peak falls from ~355 MiB to the 128 MiB budget range; expected
  live footprint ~380–450 MB instead of ~600 MB, peak ~480–520 MB instead of 708 MB
  (measured on macOS; the arithmetic is platform-independent).

## Alternatives considered

- **Using gpui's `img()`**: in 0.3.9 it rasterises SVG at 2× declared size (3600×2160 for a
  1800×1080 diagram) with a retain-all cache; upstream PR #329 (merged 2026-12-16) rasterises at
  display size but synchronously on the UI thread, which with tiny-skia's 110–125 ms slow widths
  would drop frames. The background worker stays.
- **Putting the bucket in the cache key**: breaks the `source-audit.sh` guard on
  `source_of_bytes.cache_key(image.content_key)`, the revision-coalescing test and waiter
  coalescing, and permits several rasters per image. Rejected.
- **Skipping caching when `waiters.is_empty()`**: never true in the current code; stale detection
  uses the frame counter instead.
- **Hard-clearing the cache on every note switch**: loses hits on quick back-and-forth. The
  active-document priority plus a 15 s grace is soft and keeps idle CPU at zero.
- **`image::imageops::resize`**: 1.5–1.9× slower than `fast_image_resize` for large photos.

## Consequences

- Image cache memory is bounded by both a CPU and a CPU + GPU estimate; future rasters must set
  `native_width` (the refresh ceiling) and `logical_*` alongside physical dimensions.
- The cache key for a file now includes its disk stamp (2 s resolution); an external replacement
  is picked up within two seconds of the next frame that hashes the source.
- `gpui-pre` 0.3.16 makes the GPU estimate's 1.25× factor conservative (exact dedicated textures
  for large tiles); the budget constant is unchanged and can be tuned separately.
- Formulas, the data-URI fast path and the image preview tab keep the pre-130 sizing; the
  preview tab clamps oversized photos to the output ceiling instead of failing.
