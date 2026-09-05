# InkVault — Iteration 13 report

**Status: PARTIAL**  
**Date:** 2026-09-05  
**Baseline:** user-supplied `osb_v12.zip`  
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus accepted ADRs; ADR-0004 owns the sectioned `Cmd/Ctrl+P` Spotlight boundary.  
**Supporting references:** user-supplied `spotlight-opt(1).md` and `minimap-opt(1).md`, byte-identical to the existing in-repo research copies.

`PARTIAL` is deliberate. The requested source-level implementation is complete and source/structural checks are green, but this Linux sandbox does not provide the pinned Rust toolchain or a macOS/GPUI GUI runtime. `cargo fmt`, clippy, Rust unit/integration tests, release build, native IME/candidate-window behavior, real rich clipboard flavors, and minimap frame-time/visual acceptance therefore remain `not-run` rather than being reported as passed.

## What was done

### 1. Git History full-width rows

- Removed the row-local horizontal shrink that made commit rows narrower than their `list` container.
- Each interactive history row now owns the full available list width, including hover/selected background and click target.
- Existing five-visible-row bound, date/stat/restore alignment, preview selection state and conditional `Commit now` behavior are preserved.

### 2. Spotlight placeholder + next handbook input-shell batch

The field defect and the unfinished handbook work shared one root cause: Spotlight still behaved like a manually edited label instead of a platform text input.

- Placeholder text is now presentation-only; it no longer participates in query/caret layout.
- The blinking caret is rendered as a zero-width overlay at the actual query caret, so both global-empty and FILE/FOLDER-scoped empty states keep the caret at offset 0 instead of after the placeholder.
- Spotlight now participates in the existing GPUI `EntityInputHandler` / `ElementInputHandler` boundary rather than appending/removing `KeyDownEvent::key_char` text.
- Added UTF-16 query selection state, active-edge direction and explicit marked-text range for Spotlight.
- Normal printable/IME text uses `replace_text_in_range` / `replace_and_mark_text_in_range`; Backspace/Delete/Left/Right/Home/End operate on the UTF-16 caret/selection without splitting Unicode scalar values.
- Standard `Cmd/Ctrl+A/C/X/V` actions are scoped to the Spotlight field while the modal is active and no longer fall through to the note behind it.
- IME candidate bounds are derived from the query prefix and current UI-font metrics.
- Existing Spotlight commands/paths/content sections, numeric command shortcuts, frecency, stable selection and Tab narrowing remain the deterministic authorities from Iteration 12/ADR-0004.

This is the next coherent unfinished handbook slice from Gate 1 / Stage 2 and the explicit Iteration 12 deferral. No parallel Cocoa/Win32 input subsystem and no new UI dependency were added.

### 3. Minimap source fidelity without reverting the raster architecture

Iteration 12's cached `RenderImage` + separate viewport-thumb architecture is retained. The defect was in source→pixel placement and bounded sampling:

- Short documents now use a fixed two-device-pixel source-line pitch from the top while the document fits. A four-line note therefore forms a compact group at the top instead of being stretched over the entire minimap height.
- Only documents taller than the available bitmap are vertically compressed.
- Long-document sampling chooses the line nearest each source bucket's geometric centre. Blank rows are valid representatives, so real blank vertical regions are not replaced by a visually loud heading/code line.
- When compressed sampled rows collide on an output pixel row, the geometrically closest row wins; semantic prominence is no longer used as a substitute for source geometry.
- Added source-level regressions for short-document top packing, tall-document full-height compression and long-document blank/geometric sampling.

Character-level precomputed glyph patterns are intentionally still deferred. The supplied minimap research treats them as a measured follow-up after the one-image paint path; this iteration fixes source geometry first and does not claim VS Code glyph-shape parity without native evidence.

### 4. Rich clipboard repair

The existing HTML→Markdown converter already covered semantic headings, paragraphs/BR, strong/emphasis, strike, lists, links/images, code, blockquotes, tables and entities. On macOS, however, the bridge could reject rich clipboard data before it reached that converter.

- The AppleScript HTML pasteboard result now accepts/decode the `«data HTML…»` hexadecimal payload form as actual HTML bytes instead of expecting stdout to already contain literal `<...>` markup.
- Direct literal HTML remains accepted.
- Existing macOS RTF → `/usr/bin/textutil` → HTML fallback remains in place for rich sources that expose RTF instead of usable HTML.
- Added conversion for common inline rich-editor CSS: numeric/bold `font-weight`, italic/oblique `font-style`, and line-through text decoration on spans/common block containers.
- Plain text remains the hard fallback; rich-conversion failure cannot make paste unusable.

The platform contract was rechecked against current Apple pasteboard documentation. No AppKit/Objective-C dependency was introduced solely for rich paste.

### 5. Verification debt repaired without fabricating evidence

Before any Iteration 13 source-audit edits, `osb_v12` itself returned **PASS=298 FAIL=5**. Four checks required Iteration 10 PNG files that are absent from the baseline archive; one Git-history list grep no longer matched the actual bounded list implementation.

- The four stale screenshot guards now validate that the retained Iteration 10 report records those historical evidence filenames. No missing PNG was invented or silently substituted.
- The Git-history bounded-list guard now checks the actual `ListState` call site/invariant.
- Added Iteration 13 guards for Git width, minimap geometry, macOS HTML decoding/inline style conversion, Spotlight zero-width placeholder caret, GPUI UTF-16/marked input and modal edit actions.

## Changed / new files

| Path | What / why |
|---|---|
| `crates/app/src/minimap/rasterizer.rs` | Adds top-packed fixed source-line pitch for short notes and geometric collision selection for compressed minimaps; adds raster regressions. |
| `crates/app/src/minimap/worker.rs` | Replaces semantic-prominence long-note bucket selection with source-geometric representative sampling that can preserve blank rows; adds regression. |
| `crates/app/src/models/search_state.rs` | Adds Spotlight UTF-16 selection, direction and marked-text state plus caret reset helper/test. |
| `crates/app/src/rich_clipboard.rs` | Decodes macOS AppleScript raw HTML data and recognizes common inline CSS emphasis/strike while retaining existing RTF/plain fallbacks; adds regressions. |
| `crates/app/src/ui/window.rs` | Makes Git rows full width; implements Spotlight platform-input routing, UTF-16 edit/navigation, modal clipboard actions, candidate bounds and zero-width caret/placeholder rendering. |
| `scripts/source-audit.sh` | Repairs five pre-existing stale baseline guards and adds Iteration 13 structural guards/document checks. |
| `CHANGELOG.md` | Records Iteration 13 changes, constraints and verification boundary. |
| `docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md` | Records root causes, ownership boundaries, design choices and explicit deferrals. |
| `docs/build/verification.md` | Adds Iteration 13 native commands, interactive smoke matrix, performance evidence targets and known verification limitations. |
| `docs/iteration_reports/inkvault-iteration-13-report.md` | This report, bundled inside the result repository. |

No dependency manifests, lockfile, toolchain pin, `Justfile`, or `deny.toml` were changed.

## Important architecture decisions

1. **Do not revert the minimap raster migration.** The image-backed base texture and separate thumb are still the correct performance boundary. Fidelity is fixed in source geometry/sampling, not by restoring thousands of GPUI quads.
2. **Source geometry outranks semantic prominence in the minimap.** Headings/code are useful for color, but they cannot replace blank/ordinary rows when choosing which source region a minimap pixel represents.
3. **One GPUI input boundary for editor and Spotlight.** Spotlight reuses `EntityInputHandler` semantics instead of growing a second manual key/IME implementation. This follows the handbook Gate 1 constraint against a secret per-platform text stack.
4. **Placeholder is not content.** It contributes neither to query offsets nor caret layout; the caret consumes zero width.
5. **Keep rich paste dependency-free for this repair.** GPUI 0.2.2 does not expose arbitrary HTML clipboard MIME through the existing `ClipboardItem`, so the current explicit platform bridges remain, but the macOS bridge now decodes the data it actually requests. A new AppKit binding would be disproportionate for this failure.
6. **No new ADR.** These changes complete/repair implementation inside existing ADR-0004, minimap, clipboard and Gate 1 boundaries; they do not change the architecture constitution.
7. **No LLM/agent placeholder.** The Spotlight agent milestone remains deferred until deterministic input/search behavior and native performance gates are proven.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `./scripts/source-audit.sh` on untouched `osb_v12` | **failed (baseline evidence)** | `PASS=298 FAIL=5`; four missing Iteration 10 PNG guards + one stale Git-list source guard existed before this iteration. |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid after guard updates. |
| `./scripts/source-audit.sh` on final Iteration 13 repo | **passed** | `PASS=312 FAIL=0` on the final repository content before packaging. |
| Comment/string-aware delimiter scan over all changed Rust files | **passed** | Balanced `()[]{}`, normal/raw strings and nested block comments; auxiliary lexical check only, not a Rust parser. |
| Trailing-whitespace scan over changed code/audit files | **passed** | No trailing whitespace found. |
| `cmp` root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml`, `crates/app/Cargo.toml` vs `osb_v12` | **passed** | All byte-identical; no dependency/toolchain changes. |
| `cmp` supplied Spotlight/minimap markdown vs in-repo research copies | **passed** | Both reference files are byte-identical. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in the sandbox. |
| `cargo tree -d --locked` | **not-run** | `cargo` is not installed. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy unavailable. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain unavailable; source-level test additions are not claimed as executed. |
| `cargo deny check` | **not-run** | `cargo-deny` is not installed. |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain unavailable. |
| Native macOS GPUI/IME/clipboard/visual/FPS smoke | **not-run** | Sandbox is Linux without target GUI/macOS pasteboard/IME runtime. |
| Final result archive `unzip -t` | **passed** | Archive structure/compressed data validated; exclusion audit also confirms no target/dist/node_modules/cache, `.env`, or `*.log` payloads. `docs/build` is intentionally retained as repository documentation. |

### Tool availability observed

`cargo`, `rustc`, `rustfmt`, `rustup`, `just`, `cargo-deny`, `rust-analyzer`, `tree-sitter` CLI and `taplo` are absent. Host is Linux x86_64, not macOS.

## Exact native build / run commands

Run from the repository root on a development Mac with the pinned Rust 1.98.0 toolchain and project utilities installed:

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
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

## Manual verification

Use a disposable Git-backed vault with a short note, a long structurally obvious note, at least six commits, Cyrillic/emoji content, and Japanese IME enabled.

1. **Git History:** open the popup and hover/select/click near both horizontal edges of commit rows. The entire list width must own the row surface/click target; no more than five rows should be visible at once.
2. **Spotlight empty caret:** press `Cmd+P`. With empty global input, caret must sit at query offset 0 over the start of the placeholder; blink must not move layout. Select a file/folder, press `Tab`, and verify the scoped empty placeholder behaves identically.
3. **Spotlight text semantics:** type ASCII, Cyrillic and emoji/ZWJ; exercise Left/Right/Home/End and Shift selection, then `Cmd+A/C/X/V`. The note behind Spotlight must not be edited.
4. **Spotlight Japanese IME:** compose/convert/cancel/finalize Japanese text. Marked replacement must stay in the query, and the candidate window must follow the visible query caret.
5. **Spotlight regression:** verify Up/Down/Enter/Esc/Tab, empty scoped Backspace, `Cmd+1..5`, frecency recents, command/path/content ordering and late-content stable selection from Iteration 12.
6. **Short minimap:** test 4-line and ~20-line notes. Rows should form a compact top group with stable pitch; they must not be distributed across the full minimap. Insert blank lines and verify they remain blank vertical space.
7. **Long minimap:** use alternating blank regions, headings, normal prose, lists and fenced code. Vertical bands must correspond to the same source regions rather than favoring visually loud lines from elsewhere in a bucket.
8. **Minimap performance:** compare frame time while continuously scrolling the same long note with minimap Off vs Always, then profile an edit burst. Steady-state scroll should reuse the cached base image and move only the thumb.
9. **Browser rich paste:** copy H1-H3, bold, italic, strike, paragraphs/BR, nested lists, links and a table from Safari/Chrome. Pasted note source should be valid Markdown with structure preserved.
10. **Pages/Word rich paste:** repeat with Office/Cocoa content to exercise HTML and RTF→textutil fallback. Plain text must remain usable when no rich flavor converts.
11. **Negative clipboard cases:** paste plain-only and malformed/partial rich data; paste must remain available and must not invent formatting for plain text.
12. **Editor regression:** rerun the existing editor Japanese IME/candidate/caret smoke to ensure routing Spotlight through the shared `EntityInputHandler` contract did not disturb document composition state.

## Known limitations

- Native Rust type-check/format/clippy/tests/build were not executable here. Source audit and delimiter scans are not substitutes.
- Spotlight mouse x→character hit testing is not complete: `character_index_for_point` currently returns the existing Spotlight caret. Keyboard selection/platform replacement are implemented, but click/drag caret placement needs a follow-up native hardening pass.
- Minimap geometry/source correspondence is corrected, but it still uses word/run texture rather than a precomputed tiny glyph bitmap. Add the character-pattern cache only if native visual/profile evidence shows it is needed; do not return to per-segment GPUI painting.
- CSS class/stylesheet-only rich formatting is not resolved. Semantic HTML and common inline CSS are supported, with RTF→HTML and plain fallbacks; source-specific Office/browser cases still require native acceptance.
- macOS AppleScript/RTF bridges are explicit-paste subprocesses. They remain pragmatic because GPUI 0.2.2's existing clipboard surface does not expose arbitrary HTML MIME in this repo; a future GPUI clipboard API should replace them if it becomes available and verified.

## What matters for the next iteration

1. Run the exact native matrix above before broadening scope. Any Rust compiler/GPUI diagnostic has priority over feature work.
2. Capture side-by-side minimap screenshots and frame-time traces for short/long notes. If geometry is now faithful but texture is still visually too coarse, perform the measured character-pattern-cache spike described by the supplied minimap research.
3. Complete Spotlight one-line input hit testing/candidate geometry from actual native observations; do not create a second editor/IME implementation.
4. Exercise rich paste from the actual apps used in field testing. If a remaining producer publishes a distinct rich flavor or stylesheet-only HTML, add a bounded fixture/bridge based on captured non-sensitive clipboard shape rather than speculative parsing.
5. Keep the LLM/Spotlight agent deferred until deterministic input, search and minimap performance gates are stable.
