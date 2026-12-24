# ADR-0295: Iteration 127 — logical image size, HiDPI rasterisation on the decode worker

- Status: Accepted
- Date: 2026-12-24
- **Refines:** ADR-0222 (inline images), ADR-0293 (SVG validation and paste format, iteration 125),
  ADR-0294 (formula reflow geometry, iteration 126).

## Context

SVG diagrams and LaTeX formulas looked small and soft in the editor on Retina displays. Two
independent causes combined:

1. The inline-image decoder rasterised SVG at exactly `tree.size()` (`scale = min(8192/w, 8192/h,
   1.0)`) with no device-pixel multiplier, and `image_display_scale` capped the drawn size at 1.0.
   On a 2× display a 960 px bitmap was stretched over 1920 physical pixels, so 9–12 px labels and
   1 px strokes blurred. Formulas were rasterised at 144 DPI (1.5× CSS) and drawn at `96/144`, which
   still fell short of 2× device pixels.
2. The diagrams themselves declared small logical sizes (700×228 or 960×400 with 7–12 px labels).
   Some `base` SVGs used CSS `style="background:#f8fafc"` on the root `<svg>`, which resvg/usvg
   does not paint, so they appeared transparent.

The constraint is that the renderer's paint hot path must not pay for HiDPI: no per-frame scaling
math, no worker synchronisation, no unbounded cache growth from multiplying every raster by 4×.

## Decision

- **D1 — logical size separated from physical samples.** `DecodedInlineImage` carries both
  `width`/`height` (physical pixels of the BGRA buffer) and `logical_width`/`logical_height`
  (CSS pixels). `InlineImageCache::apply_result` builds `RgbaImage::from_raw` from the physical
  dimensions but stores the **logical** dimensions in `InlineImageState::Ready`. Every layout site
  (`image_display_size`, block and inline formula fitting, image-tab preview) already consumes
  `Ready.width`/`height` as CSS size and therefore divides by the effective device scale without
  any new per-frame work. `FORMULA_DISPLAY_SCALE` (96/144) is removed from the layout sites.
- **D2 — window DPR published through one atomic.** `ACTIVE_DPR_BITS: AtomicU32` holds the active
  scale as f32 bits. `WorkspaceWindow::render` compares `window.scale_factor()` against a cached
  `Cell<f32>` and publishes `set_active_dpr` **only on a real change** (monitor move, display
  settings). `InlineImageRequest`/`InlineImageResult` carry the `dpr` sampled at dispatch; a result
  decoded before a DPR change is not cached, and `invalidate_for_dpr_change` drops ready textures
  (handed to `take_evicted_images` for gpui release) and bumps `inline_image_generation`.
- **D3 — HiDPI SVG rasterisation with a bounded budget.** `decode_svg_bytes(bytes, dpr)` multiplies
  the raster scale by `dpr` capped at `DPR_MAX = 2.0` and by a per-image budget of
  `SVG_DPR_MAX_RASTER_BYTES = 4 MiB` (`budget_scale.max(1.0)` never shrinks below the declared
  logical size). This prevents a dense 25-diagram note from evicting its own cache from the
  unchanged 128 MiB `INLINE_IMAGE_CACHE_MAX_BYTES`. Raster photos are untouched (`dpr = 1`).
- **D4 — HiDPI formula rasterisation.** `formula_dpi(dpr)` is `max(144, 96 * dpr)`: 144 DPI on a
  1× display (unchanged) and 192 DPI on Retina. `load_and_decode` divides the decoded PNG's
  physical dimensions by `dpi / 96` to obtain `logical_width`/`logical_height`, so a formula keeps
  its CSS size and gains device samples.
- **D5 — diagrams doubled and given a light background.** All 82 project SVG diagrams in the
  reader's vault have their declared `width`/`height` doubled while `viewBox` stays unchanged, so
  even the installed 0.1.126 binary gets a 2× denser raster. The 25 `base` diagrams gained an
  explicit `<rect ... fill="#F8FAFC"/>` because resvg ignores CSS `background` on `<svg>`.
  Invisible padding comments keep the first 4096 bytes valid UTF-8 for the older byte-sniffing
  build.

## Performance assessment

- **Paint hot path:** one `f32` compare per shell frame; no allocation, parsing, or worker wait.
  GPUI samples a texture proportional to the displayed area, not the source resolution.
- **Worker thread:** SVG and formula decoding happens entirely in `inkvault-inline-image`, off the
  UI thread; 2× DPR costs about 4× tiny-skia pixels per SVG, bounded by the 4 MiB budget.
  Formula 144 → 192 DPI is ~1.8× pixels on a small buffer (tens of KiB).
- **Cache:** total cap remains 128 MiB with LRU eviction; raster photos are unchanged (dpr = 1);
  a per-SVG 4 MiB ceiling prevents a long diagram note from thrashing its own cache.

## Alternatives considered

- **Uncapped `dpr` on every SVG and formula.** Rejected: a 25-diagram note at 2× each would exceed
  the 128 MiB cache, evict and re-decode on scroll, trading blur for jank.
- **Passing `cx.device_scale()` through every request constructor.** Rejected: the scale is a
  window-level property that changes rarely; a single atomic plus a stale-result guard keeps the
  request/cache API and all call sites simple.
- **Scaling by layout zoom only.** Rejected: zoom changes CSS size and is already handled by
  `image_display_scale`; the blur was a device-pixel mismatch, not a zoom mismatch.

## Consequences

- Layout sites must treat `InlineImageState::Ready.width`/`height` as logical CSS pixels; future
  image sources must set `logical_width`/`logical_height` alongside the physical dimensions.
- On a HiDPI change the image cache is intentionally cleared once, producing a brief re-decode.
