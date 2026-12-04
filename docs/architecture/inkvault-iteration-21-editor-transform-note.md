# InkVault Iteration 21 — editor controls, stable history anchors and transform diff

**Date:** 2026-09-06
**Baseline:** `obs_v20.zip` / repository state after Iteration 20
**Correction-pass baseline:** supplied `obs_v21(1).zip`; fixes below remain part of Iteration 21.
**Authority:** `inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs (especially ADR-0006 and ADR-0009), then implementation evidence in this repository.

## Scope resolved in this iteration

Iteration 21 is intentionally a narrow editor/transform refinement. It does not replace GPUI, the `DisplayMap`, the host-owned document model, or the experimental WASM transform ABI.

Implemented areas:

1. a persistent code-block font family separate from the normal editor font;
2. an optional projection-backed visual-block gutter plus local fenced-code ordinals;
3. a single undoable fenced-code toggle action on the current physical line or selected physical lines (`Cmd/Ctrl+§`, with the same physical ANSI key accepted as backtick);
4. native text-field behavior for header/tree rename surfaces, including selection, clipboard shortcuts and shaped-text mouse hit-testing;
5. Git-history preview navigation anchored by the physical source line at the top of the editor rather than by a snapshot-specific visual row index;
6. host-rendered Git-like transform differences precomputed once from a validated `TransformPlan`;
7. two explicit cleanup modes in the Markdown Cleanup example plugin.

## 1. Code font and line-number projection

`AppSettings` now persists `code_font_family` and `show_line_numbers` using the existing `#[serde(default)]` schema-1 compatibility path. The default code font is Menlo; existing settings files therefore deserialize without migration failures.

The normal editor font remains authoritative for prose and inline code. Only fenced-code visual rows use `code_font_family`. Code font size continues to follow editor font size; this avoids adding a second typography scale whose line metrics would complicate block geometry without a concrete product requirement.

Line numbers are rendered only for virtualized visible `DisplayMap` blocks, but they are presentation ordinals rather than raw physical-source indexes. `VisualBlock::gutter_line_number` is assigned **after** the final Live/Reading projection: every ordinary visible block consumes one outer ordinal, while a complete fenced-code group consumes one outer ordinal on its opening row. Relative fenced-code body numbers are still computed once in `classify_fenced_code` and carried as `VisualBlock::code_line_number`. Code-body rows therefore display only local `1..N`; the closing fence is unnumbered; the first outer block after the code group receives the immediately following outer ordinal. `VisualBlock::line_index` remains the physical source/navigation identity and is not reused as presentation numbering.

The Iteration 21 correction pass keeps number rendering completely out of editor layout flow. The centered readable column has the same 83-column maximum whether numbers are on or off; the number is an absolute decoration to its left and fenced code keeps invariant content padding. To prevent that off-layout decoration from colliding with the file tree in a narrow window, line-number mode raises only the row's symmetric **minimum horizontal padding** enough to cover the gutter plus a small safety gap. Wide-window centering/max width does not move; a narrow viewport simply begins shrinking/wrapping the text a little earlier. The gutter uses `code_font_family` and normal editor body size.

No new theme color was required. The existing `text.muted` semantic token is intentionally used for both global and relative line numbers. The already-existing theme-model `success` color is now exposed as a semantic runtime token for transform additions; bundled theme JSON already supplied this color, so no theme asset/schema migration was needed.

## 2. Code-block hotkey

The action is implemented through the existing GPUI action/keymap and `EditorAdapter` command path, not as a raw-key mutation in the view.

Behavior:

- no selection: target the complete physical source line containing the caret;
- selection: expand to every physical source line touched by the selection;
- outside a fenced block: wrap that target in triple-backtick fences;
- inside an existing backtick or tilde fenced block: remove that block's opening/closing fences;
- the mutation is one editor transaction, so one Undo restores the prior source.

The primary bindings are `cmd-§` and `ctrl-§`. Because the same physical key left of `1` emits a backtick on common ANSI layouts, `cmd-\`` / `ctrl-\`` are accepted as aliases.

## 3. Rename surfaces are real text controls

The previous rename state held only `value + cursor`, so it could not represent a selection and the UI could not implement conventional clipboard behavior. `RenameEdit` now includes a selection anchor and all edit helpers clamp to UTF-8 character boundaries.

Header and tree rename surfaces now support:

- `Cmd/Ctrl+A`, `C`, `X`, `V`;
- Shift+Left/Right/Home/End selection;
- deletion/replacement of the current selection;
- click-to-place-caret and Shift-click extension using the exact GPUI `TextLayout` used to shape the displayed name;
- selection highlighting and a shaped-position caret.

Clipboard paste converts line breaks to spaces because a file stem is a single-line value. Final filesystem validation still belongs to the existing rename validation/commit path.

## 4. Git history uses physical source-line anchors

A visual block index is not stable between the live document and historical snapshots, especially in Reading mode or when snapshots contain different numbers of physical lines. The stable intent is therefore:

> preserve the physical source line that was at the top of the viewport.

Before every live↔preview or preview↔preview switch the host captures that source-line anchor. After the new projection exists, `DisplayMap::block_index_for_source_line` maps it to the corresponding visual block. If the requested line is beyond the shorter snapshot, the existing mapping clamps to the last available block. A pending source-line scroll anchor takes precedence over stale `ListState` geometry, covering fast repeated snapshot switches before the previous scroll is materialized.

The exact fractional pixel offset inside the source line is not preserved; the restored line is placed at the top of the viewport. This is deliberate and keeps the anchor representation stable across differently shaped snapshots.

## 5. Transform diff stays host-owned

ADR-0006 already establishes the correct boundary: the guest returns bounded source edits; the host owns validation, preview policy, mutation authority and Apply/Undo. Iteration 21 does **not** add a diff API to WIT and does not give a guest any rendering authority.

After guest output passes `validate_output`, the host now builds a bounded `TransformPreviewDiff` once. It materializes the before/after preview text and edit-derived changed ranges once when the result arrives. The modal keeps those rows in `Arc` slices and one paired GPUI `ListState` renders each visible row as a BEFORE/AFTER pair. The two sides therefore have one scroll authority instead of two scroll containers or reciprocal scroll handlers. No LCS, plugin execution, transform replay or whole-document primitive rebuild runs per frame.

The preview uses the existing error semantic for removals and the newly exposed existing `success` semantic for additions, with row tint plus exact byte-range tint where an edit overlaps text.

This is intentionally an edit-plan diff rather than a general-purpose Myers/LCS engine. For the current document-transform contract, guest edits are already the authoritative changed ranges, which is cheaper and more deterministic.

## 6. Markdown Cleanup modes

The stable experimental command IDs remain mapped to the original `CleanupMode` enum to avoid unnecessary ABI churn:

- `Normalize` = **Partial cleanup**;
- `Simplify` = **Full cleanup**.

Both modes preserve physical line breaks and protect fenced code, metadata/frontmatter, tables and raw-HTML blocks from ordinary whitespace normalization. Both:

- remove supported Markdown/HTML base64 image embeddings;
- rewrite links/wikilinks/reference links to numbered annotations and append a `Links:` section with destinations;
- remove reference-definition source lines once their links have been materialized as annotations;
- remove leading horizontal indentation from unprotected prose lines;
- collapse prose runs of spaces/tabs to one space;
- normalize unordered `*`/`+` list markers to `-`;
- preserve inline/fenced code syntax.

Full cleanup additionally removes ATX/setext heading presentation, emphasis/strong/strikethrough wrappers and paired `==highlight==` wrappers while retaining their text.

All lossy plans remain preview-required and are still applied by the host as one revision-guarded Undo transaction.

The activity-rail contribution is intentionally plugin-level when an enabled plugin exposes more than one command. Clicking the Markdown Cleanup rail icon opens an immediate host-owned chooser containing both command titles; choosing a mode is the point at which the guest is actually invoked. Direct command buttons in Settings remain direct because the user has already chosen a specific command there. This changes only host UX and does not extend the WIT world or guest authority.

## 6.1. Iteration 21 correction — first-run latency

The supplied Iteration 21 baseline validated a component before enable using a short-lived `PluginRuntime`, but actual transforms ran on a different long-lived worker runtime. The worker therefore had to compile the same component again on first use. In addition, every invocation constructed and populated a new WASI component linker.

The correction keeps the fail-closed enable-time validation unchanged, but separately warms every enabled component on the same serial worker/runtime that will execute it. Newly enabled plugins are warmed after the refreshed catalog reaches the workspace. `PluginRuntime` also owns one linker for its lifetime. Component warm-up stays off the GPUI foreground thread; if warm-up has not completed yet, the mode chooser still opens immediately and the worker serializes warm-up before execution.

This is a host/runtime cache correction, not an ABI change. The component cache is still invalidated by path metadata (`modified` + file length), and plugin package immutability remains owned by `PluginStore`.

## 6.2. Iteration 21 correction — editor scroll hot path

The line-number correction removes the Iteration 21 layout primitive that changed readable-row geometry and fenced-code padding when the option was enabled. In addition, the workspace now caches editor `ch` and literal-space advances keyed by editor font family and effective pixel size. Scrolling therefore does not repeatedly resolve the same font and query both advances from the platform text system on every root render.

This deliberately stopped short of an architectural editor rewrite until target evidence existed. The follow-up target measurement arrived after this pass and is recorded in §6.3; the existing virtualized `ListState`, revision-keyed source/projection caches and bounded overdraw remain authoritative.

## 6.3. Iteration 21 CPU correction — child editor invalidation boundary

Target-host feedback after the visual correction measured roughly **200% CPU while wheel-scrolling the editor**, versus approximately **30–40% on Iteration 20**. `changes21.patch.md` was treated as the regression diff only, while `nexus_v130(1).zip` was treated strictly as a GPUI performance reference. The diff does not show a new whole-document algorithm in the line-number path; importantly, the editor `ListState` still rendered from the monolithic `WorkspaceWindow`. Thus every GPUI list wheel notification continued to invalidate the workspace root even when only viewport position changed. Iteration 21 added enough root/UI work that this pre-existing invalidation boundary became materially expensive even with line numbers hidden.

This is the exact structural seam already identified in `inkvault-render-performance-iteration-18.md`: Nexus keeps its large timeline under a child `Entity<PaneView>` instead of making the workspace root the list-rendering view. The target measurement now supplies the profiler/runtime justification that Iteration 18 deliberately required before applying the same boundary to InkVault.

The correction therefore adds `Entity<EditorSurface>` as a **render/invalidation child only**:

- `WorkspaceWindow` remains the single authority for documents, `DisplayMap`, editor commands, persistence, focus, and the existing `editor_list: ListState`; there is no second document/editor/scroll model;
- parent `Context::notify` is observed by `EditorSurface`, so edits, caret/selection changes, theme/settings changes, minimap results and other semantic state still repaint the editor;
- the `ListState` element itself is now materialized by `EditorSurface`, so wheel-driven list notifications invalidate that child rather than rebuilding sidebar, toolbar, Git/plugin/settings chrome and the rest of `WorkspaceWindow`;
- minimap viewport and the editor scrollbar are rendered inside the same child because both are scroll-position-dependent. Keeping them in the parent would either leave them stale or require forwarding every wheel event back to the root, defeating the boundary;
- the platform `ElementInputHandler` still targets the parent `Entity<WorkspaceWindow>`, preserving one input/mutation authority.

The first CPU pass introduced a bounded `PreparedBlock` cache for rows with no caret, selection, or search decoration. It is keyed by document/revision, retained projection generation, row index and theme generation; the current caret row always bypasses the cache even while blink is hidden. Target feedback after that pass improved intensive scroll from roughly 200% CPU to **70–80%**, but remained materially above the approximately 30–40% peak reported for the Nexus reference. That evidence closes the condition this note previously put on a shaping-specific optimization.

## 6.4. Iteration 21 CPU correction — bounded shaped-line fast path

The remaining cost is downstream of `PreparedBlock`: a prepared-cache hit still cloned text/highlight vectors, created a fresh `StyledText`, requested `layout()`, and paid GPUI shaping/layout for every materialized row on every wheel frame. The Nexus reference documents the same failure mode in its earlier timeline iterations: prepared-model caching alone did not remove display-payload construction/text shaping, and its later renderer keeps expensive derived text state bounded and event/content keyed rather than rebuilding it at frame rate. The current Nexus terminal renderer is more specialized than InkVault and is **not** copied wholesale.

InkVault now adds a narrow GPUI-native fast path: static, single-line rows with no caret/selection/search decoration, no hanging-list split, no image/rule/hidden semantics, no quote chrome, and no fade effect may reuse a bounded `Arc<ShapedLine>` keyed by the already generation-keyed prepared row plus a typography generation. On a cache miss the host builds `TextRun`s from the prepared non-overlapping highlights and calls GPUI `WindowTextSystem::shape_line` once. If the shaped width fits the current viewport/readable width, a small `canvas` calls `ShapedLine::paint_background` and `paint` directly. The same shaped line also supplies exact x/index hit-test geometry through GPUI `LineLayout`.

The rich path remains authoritative whenever width requires wrapping or the row has dynamic/interacting presentation. `StyledText` is therefore still used for wrapped rows, active caret/selection/search rows, hanging lists, quotes, images, rules and other non-eligible cases. This avoids a custom text engine and keeps variable-height Markdown behavior correct. The prepared cache is raised to 2048 lightweight entries, the shaped cache is capped at 1024 entries, cache hits below the hard bound do no LRU bookkeeping, and editor list overdraw is reduced from 192 px to 96 px. All cache maintenance remains insertion/limit driven rather than a full-cache frame scan.

The gutter width calculation deliberately uses `DisplayMap::source_line_count` only as an O(1) upper bound for digit count; it does not scan `map.blocks` on scroll.

No artificial FPS cap, debounce, alternate scroll owner, new dependency, WIT change, or editor-model migration is introduced.

## 7. mdformat cross-check

Current mdformat 1.0 documentation was rechecked on 2026-09-06:

- its default style formats thematic breaks as a 70-character underscore run;
- it applies broader whitespace/block normalization than this cleanup feature;
- a separate `mdformat-simple-breaks` plugin exists specifically to render thematic breaks as three dashes.

Primary references:

- <https://mdformat.readthedocs.io/en/stable/users/style.html>
- <https://mdformat.readthedocs.io/en/stable/users/plugins.html>
- <https://github.com/hukkin/mdformat>

**Decision (iteration 21):** do not copy mdformat's 70-character underscore rewrite into Markdown Cleanup. `---`, `***` and `___` stayed byte-identical in that iteration. The cleanup feature is deliberately lossy in named ways but preserves physical structure, and `---` also overlaps with frontmatter delimiters in Markdown ecosystems. Bullet canonicalization to `-` is retained because it directly matches the requested cleanup behavior without changing block boundaries.

**Amendment (iteration 118):** the renderer now treats *any* run of three or more `-`/`*`/`_` as one thematic break, and the reader asked the cleanup to unify the spellings. Both cleanup modes therefore rewrite the marker run to `---` and leave indentation, a blockquote prefix and trailing whitespace to their owning rules. This is not mdformat's 70-character underscore style: the canonical output is the ordinary three dashes, and a `---` break remains byte-identical. ADR-0273 and ADR-0274 record the decision and the shared recognition rule.

## 8. Verification boundary

Deterministic unit/source checks cover code-line ordinals, code-block toggle/Undo, UTF-8 rename selection helpers, transform diff ranges, cleanup modes and source-line clamp behavior. The correction pass also extends `scripts/source-audit.sh` to require non-layout-affecting line numbers, the single paired diff list, the multi-command rail chooser, worker component warm-up/linker reuse, removal of the obsolete preview helper, child-owned editor list rendering and the bounded static-row preparation/shaped-line caches, direct GPUI paint fast path and visual-block gutter numbering.

The artifact environment does not contain Cargo/Rust 1.98/rustfmt/clippy/just or a GPUI desktop runtime. Therefore native compiler/test/UI verification must be run on the target development host using the commands listed in the Iteration 21 report; source-audit/static parsing here is supplementary evidence only.
