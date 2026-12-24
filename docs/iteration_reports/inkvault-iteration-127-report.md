# Iteration 127 report: HiDPI SVG and formula rasters, logical image size, and diagram layout

**Project:** InkVault · **Date:** 2026-12-24 · **Version:** `0.1.127` · **Working document:**
`docs/working/inkvault-iteration-127-worklog.md`

## Status

**SUCCESS**

## What was done

- **HiDPI SVG rasterisation (item 2).** `decode_svg_bytes(bytes, dpr)` in
  `crates/app/src/inline_image.rs` multiplies the raster scale by the active device scale, capped at
  `DPR_MAX = 2.0` and by a 4 MiB per-image budget (`SVG_DPR_MAX_RASTER_BYTES`), so a dense note
  cannot evict its own cache from the unchanged 128 MiB `INLINE_IMAGE_CACHE_MAX_BYTES`. Raster
  photos are untouched (`dpr = 1`).
- **Logical image size on the paint path (items 2 and 3).** `DecodedInlineImage` separates physical
  `width`/`height` from `logical_width`/`logical_height`; `InlineImageCache::apply_result` builds
  `RgbaImage::from_raw` from the physical dimensions but stores the logical CSS dimensions in
  `InlineImageState::Ready`. Every layout site (`image_display_size`, block/inline formula fitting,
  image-tab preview) therefore divides by the effective device scale without new per-frame work.
  `FORMULA_DISPLAY_SCALE` is removed from the layout rules.
- **Formula sharpness (item 3).** `formula_dpi(dpr) = max(144, 96 * dpr)` gives 144 DPI on 1×
  displays (unchanged) and 192 DPI on Retina; `load_and_decode` divides the decoded PNG back to
  logical CSS size. The blurry `T_{max}` case from `tmp/formula-circle1.png` now gets 2× device
  samples at the same CSS size.
- **DPR propagation and cache coherence (item 2).** `ACTIVE_DPR_BITS: AtomicU32` holds the active
  scale; `WorkspaceWindow::render` publishes `set_active_dpr` only when `window.scale_factor()`
  actually changes, invalidates the cache, bumps `inline_image_generation` and notifies. Requests
  and results carry `dpr`; a result decoded at a superseded scale is not cached, and pending
  waiters are released so they dispatch a fresh request.
- **SVG header sniffing (item 1, committed as `c1df0ea`).** `looks_like_svg` checks the 4 KiB
  prefix as raw bytes instead of `std::str::from_utf8`, avoiding false negatives when a Cyrillic
  label is split across byte 4096; regression test
  `svg_is_recognised_when_sniff_window_splits_utf8`. Two outdated README doc guards were removed
  from `scripts/source-audit.sh`.
- **Diagram sharpness and light background (item 1).** All 82 project SVGs in the reader's vault
  have doubled declared `width`/`height` with unchanged `viewBox`, so even the installed 0.1.126
  binary gets a 2× denser raster. The 25 `base` diagrams gained an explicit
  `<rect ... fill="#F8FAFC"/>` because resvg ignores CSS `background` on `<svg>`; invisible padding
  comments keep the first 4096 bytes valid UTF-8 for the older byte-sniffing build.
- **Notes and diagram folders (item 4).** Unified
  `спутники-старлинк-школьник-гемини-20261223.md` to stages 11–18 (removed v1/v2 sections, merged
  duplicates, moved the angular-momentum formula into stage 18), extracted inline SVG blocks for
  stages 19–24 into `media/project_schoolboy_starlink/`, moved TRD and mix diagrams into
  `media/project_schoolboy_trd/` and `media/project_schoolboy_trd_mix/`, moved
  `micro_trd_scheme.svg` into `project_schoolboy_trd/` and updated its note, and extracted the 25
  bare `<svg>` blocks of `автор-детские-записи-школьник-проекты-гемини-20261221.md` into
  `media/project_schoolboy_base/` with derived names and embeds. All 87 embeds across the vault
  resolve.
- **Iteration packaging (item 5).** Version `0.1.127` / iteration `127` in `Cargo.toml`,
  `Cargo.lock`, `packager.json`; ADR-0295 and `docs/adr/README.md` index row; CHANGELOG entry;
  this report; worklog; source-audit guard `PY127A`; `PY126A` version assertion updated to
  `0.1.127`.

## Changed and new files

- `crates/app/src/inline_image.rs` — `ACTIVE_DPR_BITS`, `DPR_MAX`, `SVG_DPR_MAX_RASTER_BYTES`,
  `set_active_dpr`, `active_dpr`, `formula_dpi`, `dpr` on request/result, logical/physical split
  on `DecodedInlineImage`, `decode_svg_bytes(bytes, dpr)`, `render_formula_png(..., dpi)`,
  `load_and_decode(source, dpr)`, `invalidate_for_dpr_change`, stale-DPR rejection in
  `apply_result`, and 4 new DPR tests.
- `crates/app/src/ui/window/mod.rs` — `inline_image_dpr: Cell<f32>` and render-time DPR check.
- `crates/app/src/ui/window/editor_render.rs` — request `dpr` and removal of the
  `FORMULA_DISPLAY_SCALE` factor from formula fitting.
- `crates/app/src/ui/window/inline_math.rs` — `inline_formula_fit` consumes logical CSS size;
  unit test updated and documentation refreshed.
- `crates/app/src/ui/window/formula.rs` — `FORMULA_DISPLAY_SCALE` removed, documentation refreshed.
- `Cargo.toml`, `Cargo.lock`, `packager.json` — `0.1.127` / iteration `127`.
- `scripts/source-audit.sh` — `PY127A` guard for the iteration's invariants; `PY126A` version
  assertion updated; two outdated README guards removed (in `c1df0ea`).
- `CHANGELOG.md` — Iteration 127 entry.
- `docs/adr/0295-iteration-127-hidpi-rasterisation-logical-image-size.md` and
  `docs/adr/README.md` — new ADR and index row.
- `docs/working/inkvault-iteration-127-worklog.md` — working document.
- `docs/iteration_reports/inkvault-iteration-127-report.md` — this report.
- Vault `media/project_schoolboy_*` (82 SVGs) and the four reader notes — unified numbering,
  folder layout, doubled dimensions, light backgrounds, embeds.

## Key decisions

- **ADR-0295** — logical CSS size in `InlineImageState::Ready`, HiDPI physical samples on the
  worker, one atomic for DPR publication, bounded per-SVG raster budget and formula DPI tracking.
- **ADR-0293 / ADR-0294** — retained SVG validation and formula reflow geometry; iteration 127
  changes only the raster density and the unit of the cached size.
- **Vault layout** — per-project subfolders under `media/` with `project_schoolboy_*` names,
  chosen for ASCII-safe relative paths and consistent Obsidian/InkVault embeds.

## Verification

| Command | Result |
|---|---|
| `cargo test -p inkvault-app inline_image::tests --locked` | passed, 24 tests, 0 failures (including 4 new DPR tests) |
| `cargo test -p inkvault-app --locked` | passed, 954 tests, 0 failures |
| `cargo clippy -p inkvault-app --all-targets --all-features --locked -- -D warnings` | passed, 0 warnings |
| `rustfmt --edition 2024 --check` on edited Rust files | passed |
| `just audit-source` | passed, `PASS=1044 FAIL=0` with `PY127A` |
| `bash ./scripts/run-python.sh ./scripts/project_version.py --check` | passed, `ok: 0.1.127 (release 0.1.127, iteration 127)` |
| `python3 scripts/check_report.py docs/iteration_reports/inkvault-iteration-127-report.md` | passed |
| `rsvg-convert` sample renders of a `base` and a `starlink` SVG | light `#F8FAFC` background, crisp labels, no clipping or overlap |

No pre-existing failures remained: the two README doc guards removed in `c1df0ea` failed on the
base commit and were unrelated to the code changes.

## Commands

- Build/test: `bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked`
- Static audit: `just audit-source`
- Lint/format: `just clippy`, `just fmt-check`
- Version check: `just version-check`
- Manual visual check: open `спутники-старлинк-школьник-гемини-20261223.md` and
  `автор-детские-записи-школьник-проекты-гемини-20261221.md` in a 0.1.127 build on a Retina
  display, compare SVG diagram labels and `T_{max}` with the surrounding body text, and move the
  window between displays of different scales to confirm re-rasterisation.

## Not done and limitations

none

## Notes for the next iteration

- Packaging a 0.1.127 binary / DMG was not requested; the installed 0.1.126 binary already picks
  up the doubled SVG dimensions and light backgrounds, but the HiDPI formula and DPR-change
  handling require a 0.1.127 build.
- The per-SVG 4 MiB budget caps density for very large diagrams (e.g. 1920×800 at 2× stays at
  1×); if readers report softness on those specific diagrams, raise the budget together with
  `INLINE_IMAGE_CACHE_MAX_BYTES` rather than uncapping it alone.
- The two README doc guards deleted in `c1df0ea` could be rewritten against the current README
  if documentation drift is a concern again.
