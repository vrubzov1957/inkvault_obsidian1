# InkVault — Iteration 15 report

**Status: PARTIAL**
**Date:** 2026-09-05
**Baseline/current:** user-supplied `obs_v14.zip`, treated as the sole implementation baseline for this iteration.
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, `docs/architecture/inkvault-foundation-research-v2.md`, and accepted ADRs.
**Reference evidence:** supplied `sublime.png`, `ink-obs.png`, `obs-ink.png`, `obs-obs.png`, `ink.md`, and `obs.md`; these are behavioral/reference inputs, not alternate baselines.

`PARTIAL` is deliberate. The requested source changes, focused source tests, documentation and structural audit are implemented, but this artifact environment has no Rust toolchain and is not a macOS/GPUI runtime. Rust type checking, rustfmt, clippy, native tests, clipboard flavor behavior, visual minimap/scrollbar acceptance and real image responsiveness are therefore `not-run`, not claimed as passed.

## What was done

### 1. Minimap: exact source/visual mapping plus Sublime-like independent follow window

The minimap now separates **document geometry** from the bounded raster sample.

- `MinimapSnapshot` carries an exact source-line → projected-visual-row prefix (`source_visual_starts`) including a sentinel. Mapping of editor lines, minimap overlay and click/drag therefore no longer depends on which rows survived the 4096-row raster sample.
- The existing 83-column readable-width model remains the effective wrapping budget.
- Raster placement uses a fixed 2-device-pixel pitch instead of compressing the whole miniature document into the panel.
- Short documents are top-packed and keep unused panel space blank. The viewport overlay cannot falsely travel to the bottom of empty minimap space.
- Long documents have their own `window_start_visual_row`. A sticky 18% comfort margin lets the miniature stay still during ordinary editor scrolling and moves it only when the editor viewport approaches a minimap-window edge.
- The viewport overlay is still painted independently after the cached minimap texture.
- Pointer navigation maps panel y → current minimap visual window → exact source line.

This intentionally reproduces the behavior visible in the supplied Sublime reference without claiming access to/proprietary parity with Sublime's internal implementation.

### 2. Editor scrollbar: stable thumb size, smoother position

The editor scrollbar remains independent from minimap state.

- thumb extent uses stable logical item count and a stable estimated visible-row count instead of the set of GPUI rows measured at that moment;
- top position includes a fractional offset inside the current top item, using its measured height if available and the stable estimate as fallback;
- normal scrolling no longer changes thumb height merely because virtual-row measurement coverage changed.

This removes the reported oscillating-height failure mode. The model is intentionally a stable logical approximation; it is not presented as an exact full-document pixel-height index for arbitrarily heterogeneous wrapped rows.

### 3. Rich browser paste now matches the supplied Obsidian source more closely

The supplied `ink.md`/`obs.md` comparison was used as concrete input evidence.

- `<mark>` now becomes Obsidian-style `==...==`, including nested strong text.
- Ordinary rendered square brackets are preserved instead of becoming `\[` / `\]`, fixing citation groups such as `[[1](...), [2](...)]`.
- Generic block CSS such as `font-weight:700` no longer invents semantic Markdown bold. Inline `<span>` rich style still maps to Markdown formatting.
- List `<br>` becomes a Markdown hard break (`two spaces + newline`) plus four-space continuation indentation.
- Block descendants inside list items remain indented under the item, covering card/link/image structures from the supplied browser paste.
- Formatting/plain-text boundaries retain browser whitespace so bold/italic/link fragments do not concatenate with adjacent plain text.

The converter remains bounded and dependency-free; it is not expanded into a full browser DOM/CSS engine.

### 4. Live Preview reveal is exact for inline constructs, not whole-line

The former line-wide reveal rule was the root cause of unrelated URLs/base64 payloads opening merely because the caret was somewhere on the same logical line.

- Markdown links/images, wikilinks/embeds, strong, emphasis, strike, inline code and `==highlight==` now reveal raw syntax only when the caret is inside that construct's exact UTF-8 source-byte range.
- Structural prefixes (heading/list/quote and fenced-code chrome) keep the established line/block semantics.
- The projection cache keys cursor-sensitive inline state by the containing syntax-range set instead of the raw caret byte, avoiding a whole-document projection rebuild for every byte of ordinary caret motion.
- `==highlight==` uses semantic zero-width highlight boundaries, so the yellow background survives nested styling while raw `==` delimiters remain independently revealable.

This is a real refinement of the handbook's original MVP reveal rule, so it is recorded as accepted `docs/adr/0005-inline-live-preview-reveals-by-source-range.md` rather than hidden as a local exception.

### 5. Base64 Markdown images render as bounded asynchronous previews

Collapsed Markdown images now have a typed `VisualRun::Image` containing exact source/target ranges. For standalone supported base64 image rows:

- supported MIME types are `png`, `jpeg`/`jpg`, `webp`, and `gif`; remote `http(s)` targets are never fetched;
- a dedicated bounded `inkvault-inline-image` worker performs base64 parsing and image decode off the GPUI foreground path;
- the decoder rejects encoded data URIs above 32 MiB, dimensions above 8192×8192, and decoded RGBA above 64 MiB;
- locked `image` 0.25.10 decoder limits are applied before decode and dimensions/bytes are validated again afterward;
- duplicate in-flight content requests share one decode and fan completion out to waiting document/revision rows;
- decoded content uses a 128 MiB app-local LRU with monotonic access ticks; evicted GPUI images are explicitly passed to `Window::drop_image` on a later render;
- stale document/revision waiters cannot splice current rows;
- failures are cached for that content key rather than retried every frame;
- cache identity is content-based rather than revision-based, so typing elsewhere does not re-decode an unchanged embedded image;
- importantly, the potentially multi-megabyte content key is computed once during `DisplayMap` projection, not by re-hashing the base64 target on every paint frame.

When the caret is outside the image's exact source range, a standalone collapsed image can render the preview. Clicking/entering that exact source range reveals the raw Markdown/base64 again. Mixed prose + image rows remain textual replacements in this iteration to avoid introducing a second mixed inline-layout engine.

### 6. Current primary-source behavior was rechecked

Because image decoding/API behavior is version-sensitive, current primary documentation was rechecked for the locked `image` 0.25.10 APIs (`ImageReader`, dimension probing and `Limits`). Obsidian's CodeMirror 6 editor model and current CodeMirror replacement/viewport decoration model were also checked as support for exact source-range replacement semantics. Sublime's public behavior/settings were used only at the behavior level; its internal minimap follow implementation is not public.

No new dependency was added and all root/app manifests, lockfile, pinned toolchain, `Justfile` and `deny.toml` remain byte-identical to the v14 baseline.

## Changed / new files

| Path | What / why |
|---|---|
| `crates/app/src/inline_image.rs` | New bounded async data-image decode worker, content-keyed/coalescing cache, decoded LRU and MIME/base64/size validation. |
| `crates/app/src/main.rs` | Registers the new inline-image module. |
| `crates/app/src/minimap/model.rs` | Adds exact source→visual prefix geometry and fixed visual-row pitch. |
| `crates/app/src/minimap/worker.rs` | Builds exact visual-row prefixes while retaining bounded raster sampling and DisplayMap/83ch projection. |
| `crates/app/src/minimap/rasterizer.rs` | Rasterizes a fixed-pitch minimap visual window instead of compressing the whole document vertically. |
| `crates/app/src/models/editor_view_state.rs` | Projection cache tracks precise inline reveal-range signature. |
| `crates/app/src/rich_clipboard.rs` | Obsidian-style highlight, punctuation, list continuation/indent and CSS-semantics paste fixes with regressions. |
| `crates/app/src/ui/editor_block.rs` | Consumes typed image runs, semantic highlight boundaries and standalone-image metadata. |
| `crates/app/src/ui/minimap.rs` | Sticky minimap-window follow, window-aware texture key/pointer mapping, separate viewport overlay. |
| `crates/app/src/ui/shell.rs` | Adds Markdown highlight background token. |
| `crates/app/src/ui/window.rs` | Exact minimap viewport mapping, stable/fractional scrollbar units, async image request/cache/render/invalidation path and atlas cleanup. |
| `crates/core/src/display_map/builder.rs` | Exact inline source-range reveal, `==` projection, typed image runs and projection-time embedded-image content key. |
| `crates/core/src/display_map/model.rs` | Adds semantic highlight boundaries, typed image run and compact embedded-image content identity. |
| `crates/core/src/display_map/hit_test.rs` | Keeps hidden/highlight boundaries zero-width and image replacements source-addressable. |
| `crates/core/src/display_map/mod.rs` | Re-exports precise projection APIs/content-key type. |
| `crates/core/tests/display_map_golden.rs` | Regressions for exact inline reveal, highlight projection, cache signatures and data-image collapse/source mapping. |
| `docs/adr/0005-inline-live-preview-reveals-by-source-range.md` | Accepted decision refining handbook line-wide reveal for inline constructs. |
| `docs/architecture/inkvault-iteration-15-minimap-rich-preview.md` | Root-cause analysis, research, ownership/performance decisions and native gate. |
| `docs/build/verification.md` | Adds exact native build/test/run commands and Iteration 15 manual acceptance matrix. |
| `scripts/source-audit.sh` | Repairs v14 minimap guards for current ownership and adds Iteration 15 structural invariants. |
| `CHANGELOG.md` | Records Iteration 15 behavior and verification boundary. |
| `docs/iteration_reports/inkvault-iteration-15-report.md` | This report, bundled inside the full repo. |

## Important architecture decisions

1. **DisplayMap remains projection authority.** Inline reveal, image ranges and highlight boundaries are source-backed typed runs; UI does not independently parse Markdown for reveal decisions.
2. **Exact inline reveal is now constitutional.** ADR-0005 supersedes handbook line-wide reveal only for inline constructs; structural block prefixes keep their established model.
3. **Minimap geometry is exact even when texture sampling is bounded.** Navigation/overlay use the full source→visual prefix; the 4096-row texture can remain sampled on huge files.
4. **Minimap and scrollbar are separate systems.** The minimap has its own visual window/follow state; the scrollbar has stable logical extent and no minimap dependency.
5. **Do not compress short minimap content to the panel.** Blank lower panel area is real blank space, not document range.
6. **No image decode or giant target hash in the paint hot path.** Decode is background/coalesced/bounded; content identity is derived during projection.
7. **No remote images.** This iteration renders only supported embedded data images and preserves the project's no-HTTP boundary.
8. **No dependency churn.** Existing `image` 0.25.10 APIs cover the required bounded decode path.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `./scripts/source-audit.sh` on untouched v14 baseline | **passed** | `PASS=315 FAIL=0`; establishes baseline before this iteration. |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid after Iteration 15 guard additions. |
| `./scripts/source-audit.sh` on final source tree | **passed** | `PASS=324 FAIL=0` after report/architecture/ADR are bundled. |
| Auxiliary comment/string-aware delimiter scan of all 16 changed Rust files | **passed** | Balanced delimiters/lexical states; structural aid only, not a Rust parser/compiler. |
| Trailing-whitespace scan of changed/new code/docs/audit files | **passed** | No trailing spaces/tabs after documentation cleanup. |
| `cmp` vs v14: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml`, `crates/app/Cargo.toml` | **passed** | All byte-identical; no dependency/toolchain/build-recipe change. |
| `cargo fmt --all --check` | **not-run** | `cargo` and `rustfmt` are not installed in this environment. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust/cargo unavailable. |
| `cargo test --workspace --locked` | **not-run** | Rust/cargo unavailable; newly added Rust tests are source-level only until native rerun. |
| `cargo deny check` | **not-run** | `cargo-deny` unavailable. |
| `cargo build --workspace --release --locked` | **not-run** | Rust/cargo unavailable. |
| `just check` / `just package-macos` | **not-run** | `just` and Rust toolchain unavailable. |
| Native macOS rich clipboard comparison against supplied Obsidian reference | **not-run** | Requires actual platform clipboard flavors and GPUI runtime. |
| Native minimap sticky-follow / scrollbar constant-thumb visual acceptance | **not-run** | Requires real GPUI virtual-list measurements and interaction. |
| Native base64 preview responsiveness / cache/decode profiling | **not-run** | Requires GPUI renderer and native frame/profile capture. |
| Result archive integrity + forbidden-artifact scan | **passed** | Final packaging step validated with `unzip -t`; generated build/cache/secret/log patterns are excluded. |

Tool discovery in this sandbox reports `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, and `cargo-deny` all missing.

## Exact build / run / manual verify commands

Run from repository root on macOS with the pinned Rust 1.98.0 toolchain:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
just check
just package-macos
```

Run against a disposable vault:

```bash
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
# or:
just dev /absolute/path/to/disposable-vault
```

Manual acceptance sequence:

1. Paste the same browser content used for supplied `ink.md`/`obs.md`. Verify `==highlight==`, citation brackets, non-semantic block CSS, list hard breaks and four-space card/list descendants match the Obsidian-source behavior.
2. Verify whitespace around bold, italic and links in both directions; formatted/plain fragments must neither concatenate nor accumulate extra spaces.
3. Put multiple links on one source line. Plain-text caret movement keeps all collapsed; caret inside one exact link source reveals only that link; moving out collapses it.
4. Open a standalone supported `![](data:image/...;base64,...)`. Caret elsewhere shows the preview; clicking/entering that exact source reveals only that image's raw Markdown/base64; moving out restores the preview.
5. Try malformed, oversized and unsupported data URIs plus an `https://` image. Expect a bounded failure/textual replacement, no crash, no network request, no payload in error text and no tight retry loop.
6. With a large embedded image visible, type/scroll elsewhere and profile. Unchanged content should reuse the content-keyed decoded cache rather than decode again on each revision/frame.
7. Short note: minimap content remains at the top and the viewport overlay never travels through blank minimap panel space.
8. Long 83ch-wrapped note: compare top/middle/bottom editor viewport against minimap overlay; click/drag must land on the corresponding source area.
9. Long note slow scroll: minimap content window stays fixed inside its comfort region then follows near edges; the overlay and editor scrollbar remain independent.
10. With no edit/resize/zoom/font change, scroll top → bottom and confirm far-right scrollbar thumb height is constant. Position should move smoothly within tall rows.
11. Repeat with headings, fenced code and very tall wrapped paragraphs; record any remaining logical-progress approximation separately from thumb-height oscillation.
12. Test >4096 projected minimap rows: navigation/overlay remain source-correct, while content texture may be sampled as documented.

## Known limitations

- **Native Rust correctness is not established here.** Structural audit and delimiter scans cannot prove GPUI/Rust type correctness; the compiler/test matrix is mandatory before merging/releasing.
- **Huge minimap textures remain sampled.** Exact source↔visual mapping is retained above 4096 projected rows, but the miniature content bitmap is still globally sampled for bounded cost.
- **Scrollbar progress is stable, not pixel-exact.** Highly heterogeneous row heights can make track progress approximate even though thumb height no longer depends on measurement churn. Exactness would require a stable cumulative height model.
- **Only standalone collapsed data-image rows render as images.** Mixed text + image rows remain lightweight text replacements in this iteration.
- **Image formats are deliberately bounded.** SVG and remote images are not decoded/fetched by this path.
- **DisplayMap rebuild remains document-wide on revision invalidation.** This iteration removes per-frame giant-payload hashing/decode but does not introduce an incremental Markdown parser.
- **The HTML converter is not a CSS/DOM engine.** It covers the observed Obsidian/browser-paste structures; unusual browser markup can still degrade to plain text/limited Markdown.

## What matters next iteration

1. Run the exact macOS matrix and preserve one screen recording covering: short/long minimap following, independent scrollbar, exact link reveal, and base64 image click-to-raw behavior.
2. Profile one note with a multi-megabyte data image and one >4096-row note before increasing fidelity/limits. If image performance regresses, capture worker/cache/paint timing rather than moving decode back into UI code.
3. If scrollbar progress (not height) is still visibly wrong on heterogeneous wrapped documents, spike a stable cumulative-height estimator/index as a separate narrow change; do not reconnect scrollbar geometry to minimap state or GPUI's partially measured maximum.
