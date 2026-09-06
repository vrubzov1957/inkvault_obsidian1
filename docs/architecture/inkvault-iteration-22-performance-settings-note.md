# InkVault Iteration 22 — scroll hot path, complete transform previews and Settings ergonomics

**Date:** 2026-09-06
**Baseline:** last supplied `inkvault-iteration-21-result.zip`
**Reference only:** `nexus_v130(1).zip`
**Additional material:** `cur-21-lines.png`, supplied Inter/PT Sans/PT Mono/JetBrains Mono packages
**Authority:** foundation handbook + accepted ADRs, especially ADR-0006.

## Scope and evidence

Iteration 21 removed the worst invalidation boundary: editor `ListState` now lives under `Entity<EditorSurface>`, so a wheel repaint no longer rebuilds the whole workspace. Target feedback improved from roughly 200% CPU to 70–80%, but remains materially above the 30–40% peak observed in the supplied Nexus reference. The screenshot also proves that the Iteration 21 presentation-ordinal experiment was wrong for this product: code-local `1..N` replaced the file gutter and made physical file numbering appear to jump.

Iteration 22 therefore narrows three independent costs instead of introducing another editor model:

1. GPUI element/listener/text-layout work per materialized editor row;
2. whole-file plugin transform output/preview work;
3. Settings/font discovery and transient UI state.

## 1. Editor scroll: what Nexus does differently

The useful Nexus evidence is not its terminal-specific renderer but the sequence of performance corrections recorded in Iterations 50, 51, 53 and 54:

- viewport materialization was already bounded to a few dozen rows, while most remaining CPU lived after the top-level render callback in row preparation, GPUI element construction, text shaping/layout and paint;
- cache hits below a bounded resident limit stopped updating LRU bookkeeping every frame;
- frame-start cache maintenance became event-driven rather than scanning resident state on every repaint;
- ordinary rows moved to a direct `shape_line`/`ShapedLine::paint` path while selection/search/wrapping and other feature-rich rows kept the rich renderer;
- row-level interaction/render trees were kept small and the viewport remained the scroll authority.

InkVault already adopted the child entity, bounded prepared/shaped caches and direct paint for eligible static one-line text in Iteration 21. The remaining structural difference was that every materialized Markdown row still allocated equivalent pointer handlers and an empty indentation-guide layer, and line numbers themselves were normal GPUI text elements requiring layout on each materialization.

### Iteration 22 correction

- Visible row geometry is captured during prepaint into `EditorPointerRowLayout`.
- One `editor-scroll-surface` owns left-down/move/up/up-out/right-down behavior and hit-tests only the currently materialized row geometries. Rows no longer allocate five equivalent pointer closures each.
- Empty indentation-guide layers are not built.
- The 32 ms event pump no longer rewrites the 200-entry per-file session LRU on every crossed scroll line. Visual top/scrolled state remains live, while the durable view anchor is coalesced to 250 ms; explicit file/tab navigation still captures immediately.
- Physical and code-local numbers use a bounded 8,192-entry `ShapedLine` cache keyed by number + typography/theme generation and direct canvas paint. This removes a normal GPUI text-layout primitive per visible number from the scrolling path.
- Existing 2,048 prepared-block and 1,024 static shaped-line caches remain bounded; dynamic caret/selection/search/wrapped/list/quote/image rows continue through the established rich path.
- No frame cap/debounce is introduced. Trackpad cadence and `ListState` remain native GPUI behavior.

This is deliberately less invasive than Nexus's terminal custom renderer. Markdown rows have richer variable-height semantics and must preserve the existing editor hit-testing/IME/selection authority.

## 2. Correct dual line-number semantics

The outer gutter is now always the physical file line: `VisualBlock::line_index + 1`. This includes opening fence, every code body line and closing fence, so the file gutter never disappears or jumps merely because a fenced block is present.

`VisualBlock::code_line_number` remains a separate projection fact for code-body rows only. Its local `1..N` is rendered inside a small code-surface gutter. The prior `gutter_line_number` presentation ordinal is removed because it conflated two distinct identities.

The outer gutter remains absolutely positioned and never increases the 83-column readable maximum. With line numbers enabled, minimum horizontal row clearance is increased so a narrow editor starts yielding width slightly earlier instead of allowing the absolute gutter to collide with the file tree. The code-local gutter is internal to fenced-code presentation.

## 3. Transform preview: complete file, background host derivation

The v0.1 WIT call was already a whole-document batch: one source value enters the guest and one proposal returns. The apparent truncation came from host preview policy, not the ABI: Iteration 21 still limited derived preview text to 6,000 characters.

Iteration 22 removes that cutoff completely. After validation:

- `preview_after` constructs transformed text in one forward pass over the already sorted non-overlapping edits instead of repeated reverse `String::replace_range` mutations;
- before/after changed ranges are marked with a monotonic range sweep rather than scanning every edit for every line;
- line materialization no longer performs a separate newline-count pass before the real scan;
- complete diff construction runs on GPUI's background executor;
- only after the complete rows are ready does the foreground install the virtualized paired `ListState`;
- revision/plugin identity is rechecked after background preparation, so a stale result is still discarded.

The policy limit remains the existing 8 MiB transform input boundary. A 12,000-line regression test proves the last line survives preview construction.

## 4. Cleanup guest: fewer WIT micro-edits

The Markdown Cleanup guest had two large-file costs independent from Wasmtime itself:

- line-level protected-range checks could scan all protected ranges for every line;
- normalization could produce many tiny edits, increasing guest allocations, component serialization, host validation and preview range count.

Protected ranges are now merged once and consumed by a monotonic line sweep. After canonicalization, nearby non-overlapping edits are coalesced into bounded transport batches (max 256 KiB replacement and 128-byte unchanged gap). Unchanged bytes inside a batch are copied verbatim, so the batch is byte-equivalent to applying the micro-edits individually. A 20,000-line cleanup fixture must produce fewer than 100 transport edits while preserving first/last normalized lines.

### Why WASM can still be slower than Python in this build

A `.wasm` binary is not automatically native machine code. ADR-0006 deliberately keeps Wasmtime **Pulley** as the developer-preview engine. The project's accepted plugin research records upstream guidance that Pulley is an interpreter and can be roughly an order of magnitude slower than native/Cranelift on compute-heavy workloads. Cranelift remains conditional on the exact signed/notarized macOS hardened-runtime/JIT gate; Iteration 22 does not silently change that security/packaging decision.

Thus this iteration removes avoidable algorithmic/host/serialization costs, but a remaining compute-engine ceiling must be measured separately on the target Mac before changing ADR-0006.

## 5. Font selector and defaults

Standalone Settings previously received whatever font list the workspace happened to know at the moment the window opened. If asynchronous OS discovery had not finished, the window could remain stuck with only the small seed list. It also forced repeated arrow clicks for long catalogs.

Iteration 22 changes this without rendering hundreds of font previews:

- Settings always seeds `PT Sans`, `PT Mono`, `Inter`, `JetBrains Mono` and `Menlo`, then performs its own background installed-font discovery;
- clicking the current font name opens a virtualized selector; rows render only their family names in the already-loaded UI font;
- the currently selected family is still previewed in the central setting control between the previous/next arrows;
- previous/next arrows remain available;
- a `↺` control resets each font family and each independent font-size control;
- defaults are `PT Sans` for interface/tree/editor, `PT Mono` for fenced code, UI size 13, tree size 13.5 and editor size 16.

The supplied font archives are now authoritative Iteration 22 resource inputs rather than reference-only material. InkVault bundles a deliberately small native pack: four PT Sans faces, PT Mono Regular, Inter variable roman/italic and JetBrains Mono variable roman/italic (9 TTF payloads, about 3.22 MiB before archive compression). Their complete SIL OFL 1.1 notices are stored beside the payloads and `fonts/manifest.toml` records exact sizes/SHA-256 hashes.

The app registers these bytes once at startup through GPUI 0.2.2 `TextSystem::add_fonts` before opening workspace/settings surfaces. Therefore `PT Sans` / `PT Mono` defaults and the Inter/JetBrains choices are deterministic on a clean machine with no global font installation. System font discovery remains additive. This does **not** introduce a web-font engine, second rasterizer, vault font storage or per-frame font loading; GPUI remains the only text system.

## 6. Remembering the Settings section

`AppSettings` now persists `last_settings_section` as a small serde-defaulted enum. Legacy schema-1 settings default to General. Both Settings surfaces update the preference when navigation changes; opening the standalone Settings window restores that section instead of forcing General. Updating this preference does not invalidate the editor projection.

## 7. Iteration 22 UX correction — hanging wraps, command chooser and macOS titlebar ownership

The final Iteration 22 correction keeps these small presentation behaviors inside existing authorities rather than adding new subsystems.

- Soft-wrapped continuations use one hanging-prefix contract. Markdown list rows continue at projected content start after the marker/task checkbox; ordinary rows with leading spaces/tabs continue after that visible indentation. The layout stays split into a non-wrapping prefix plus wrapping body, and a caret inside the prefix is painted from the prefix `TextLayout` so editing a marker does not temporarily collapse continuation indentation. This matches the established editor convention represented by Sublime's `indent_subsequent_lines` and CodeMirror's indented-wrap pattern. The minimap uses the same leading-indent continuation budget.
- A plugin with a short command catalog does not create an artificial scroll viewport. Markdown Cleanup's two host-owned mode cards therefore determine their natural container height. Scrolling is enabled only when the command catalog exceeds four entries. This is host presentation; the guest manifest/WIT ABI is unchanged.
- The transparent macOS topbar no longer marks the entire parent containing tabs and buttons as `WindowControlArea::Drag`. Native window movement is offered only on explicit blank titlebar regions (plus the already blank focus-mode guard), avoiding ambiguous ownership where AppKit and a clickable child could consume the same gesture. No `objc2` bridge is required because InkVault does not implement draggable tabs.
- File-tree rows are full-width list rows, so hover/selection background spans the complete available sidebar width while indentation continues to affect only the row contents.

Reference cross-checks for this correction:

- Sublime Text documents `indentSubsequentLines` / `indent_subsequent_lines` as keeping word-wrapped lines at the same indentation level (default enabled in the documented preference set): <https://www.sublimetext.com/docs/1/file-type-preferences>.
- CodeMirror's official indented-wrap demo explicitly aligns wrapped text with the base indentation of the line: <https://codemirror.net/5/demo/indentwrap.html>.
- GPUI 0.2.2 defines `WindowControlArea::Drag` as an area that allows dragging the platform window; InkVault now limits that area to intentional blank chrome: <https://docs.rs/gpui/0.2.2/gpui/enum.WindowControlArea.html>.

## Architecture impact

No new dependency, editor model, scroll authority, WIT capability or plugin rendering authority is introduced. ADR-0006 remains in force. Handbook §35.2 records the corrected line-number identity, viewport-level interaction ownership, complete background preview rule and Settings preference/default behavior.

## Verification boundary

Static/source checks cover the structural hot-path invariants, complete-preview regression, 20k-line cleanup batching, PT defaults/recommended catalog, Settings selector/reset behavior and persistence. Native Cargo/Clippy/tests and measured GPUI/Wasmtime CPU remain target-host gates when the Rust/macOS runtime is unavailable in the artifact environment.
