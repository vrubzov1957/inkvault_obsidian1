# InkVault iteration 127 — HiDPI SVG and formula rasters, logical image size

**Status:** done (SUCCESS) · **Version:** `0.1.127` · **Date:** 2026-12-24

## Task

1. Fix SVG diagrams that render small and blurry in the reader's vault; add a light background to
   the newly extracted base diagrams.
2. Fix `decode_svg_bytes` to rasterise with the device scale and divide at display time, without a
   negative effect on the render hot path or FPS.
3. Check whether the same DPR fix architecturally improves blurry math formulas (reader screenshot
   `tmp/formula-circle1.png`, `T_{max}` visibly softer than surrounding text).
4. Bring the notes and their `media/` diagrams to a single numbering/folder layout and extract
   inline SVG blocks as embeds.
5. Ship as iteration 127 with version bump, worklog, ADR, CHANGELOG, report and source-audit guard.

## Research notes

- `crates/app/src/inline_image.rs`: `decode_svg_bytes` used `scale = min(8192/w, 8192/h, 1.0)`,
  so a 960×400 SVG became a 960×400 physical bitmap. `image_display_scale`
  (`crates/app/src/ui/window/editor_render.rs`) also capped at 1.0. On a 2× display that bitmap is
  stretched over 1920 physical pixels, blurring 9–12 px labels and 1 px strokes.
- Formulas already rasterised at `FORMULA_DPI = 144` (1.5× CSS) and were laid out at
  `FORMULA_DISPLAY_SCALE = 96/144` (~2/3), short of 2× device pixels; the STIX serif `T_{max}`
  showed the softness next to crisp sans-serif body text.
- `resvg 0.46.0` / `usvg` ignores CSS `style="background:#f8fafc"` on the root `<svg>` element;
  the 25 `base` diagrams therefore rendered transparent. Other diagrams already used an explicit
  `<rect width="..." height="..." fill="#F8FAFC"/>`.
- `WorkspaceWindow::render` already reads `window.scale_factor()` every shell frame for the debug
  bridge; `InlineImageWorker` decodes on a dedicated `inkvault-inline-image` thread, and
  `InlineImageCache::apply_result` only wraps the decoded `Vec<u8>` in `RgbaImage::from_raw` on
  the UI thread (no copy).
- `looks_like_svg` previously called `std::str::from_utf8(&bytes[..4096])`, which fails when the
  4 KiB window splits a Cyrillic character and misroutes valid SVGs as "preview unavailable".

## Design

- **D1 — logical vs physical size.** `DecodedInlineImage` gains `logical_width`/`logical_height`;
  `InlineImageState::Ready` stores the logical CSS size while `RenderImage` keeps the physical BGRA
  samples. Every layout site draws 1:1 in CSS pixels. `FORMULA_DISPLAY_SCALE` is removed from the
  formula fit rules; `inline_formula_fit`'s unit test now passes logical CSS size.
- **D2 — DPR publication and cache coherence.** `ACTIVE_DPR_BITS: AtomicU32` holds the active
  scale; `WorkspaceWindow::render` publishes only on a change, invalidates the cache (handing ready
  textures to `take_evicted_images`), bumps `inline_image_generation` and notifies. Requests and
  results carry `dpr`; results from a superseded scale are not cached.
- **D3 — bounded HiDPI rasters.** `DPR_MAX = 2.0`; `SVG_DPR_MAX_RASTER_BYTES = 4 MiB` bounds the
  per-SVG boost so a 25-diagram note does not evict itself from the 128 MiB cache.
  `formula_dpi(dpr) = max(144, 96 * dpr)` gives 144 DPI at 1× and 192 DPI at Retina.
- **D4 — diagrams.** Doubled declared `width`/`height` on all 82 project SVGs (viewBox unchanged),
  added `#F8FAFC` background rects to the 25 `base` SVGs, and re-checked UTF-8 validity at byte
  4096 (padding comments added where needed). Verified sample renders with `rsvg-convert`.
- **D5 — content layout.** Unified `спутники-старлинк-школьник-гемини-20261223.md` stages 11–18
  (removed v1/v2, merged duplicates, moved the angular-momentum formula into stage 18) and
  extracted stages 19–24 inline SVG blocks; moved diagram sets into
  `media/project_schoolboy_starlink/`, `media/project_schoolboy_trd/`,
  `media/project_schoolboy_trd_mix/`, `media/project_schoolboy_base/` and updated all embeds and
  captions. Moved `micro_trd_scheme.svg` into `project_schoolboy_trd/` and updated its note.
- **D6 — SVG sniff fix.** `looks_like_svg` switched to raw-byte prefix sniffing with a regression
  test; committed on `main` as `c1df0ea` together with the removal of two outdated README guards.

## Verification log

| Command | Result |
|---|---|
| `cargo test -p inkvault-app inline_image::tests --locked` (toolchain 1.99.1) | passed, 24 tests, 0 failures (4 new DPR tests) |
| `cargo test -p inkvault-app --locked` | passed, 954 tests, 0 failures |
| `cargo clippy -p inkvault-app --all-targets --all-features --locked -- -D warnings` | passed, 0 warnings |
| `rustfmt --edition 2024 --check` on edited Rust files | passed |
| `just audit-source` | passed, `PASS=1044 FAIL=0` (after adding `PY127A`) |
| `scripts/project_version.py --check` | passed, `0.1.127` / iteration `127` |
| `scripts/check_report.py docs/iteration_reports/inkvault-iteration-127-report.md` | passed |
| `rsvg-convert` sample renders of `base` and `starlink` SVGs | light background, crisp labels, no overlaps |

Documentation: ADR-0295 and `docs/adr/README.md` index row; CHANGELOG entry; this worklog;
`docs/iteration_reports/inkvault-iteration-127-report.md`; source-audit guard `PY127A`.

## Notes

- Live visual confirmation inside the running InkVault binary was not available on this host; the
  unit tests and `rsvg-convert` renders verify the rasters and geometry, and the reader reported
  the result as working ("вроде работает").
- Packaging a new binary with 0.1.127 was not requested; the installed 0.1.126 binary still
  benefits from the doubled SVG dimensions and light backgrounds.
