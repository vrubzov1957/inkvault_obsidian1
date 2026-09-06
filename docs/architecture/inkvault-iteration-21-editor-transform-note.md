# InkVault Iteration 21 — editor controls, stable history anchors and transform diff

**Date:** 2026-09-06  
**Baseline:** `obs_v20.zip` / repository state after Iteration 20  
**Authority:** `inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs (especially ADR-0006 and ADR-0009), then implementation evidence in this repository.

## Scope resolved in this iteration

Iteration 21 is intentionally a narrow editor/transform refinement. It does not replace GPUI, the `DisplayMap`, the host-owned document model, or the experimental WASM transform ABI.

Implemented areas:

1. a persistent code-block font family separate from the normal editor font;
2. an optional physical source-line gutter plus relative line numbers inside fenced code blocks;
3. a single undoable fenced-code toggle action on the current physical line or selected physical lines (`Cmd/Ctrl+§`, with the same physical ANSI key accepted as backtick);
4. native text-field behavior for header/tree rename surfaces, including selection, clipboard shortcuts and shaped-text mouse hit-testing;
5. Git-history preview navigation anchored by the physical source line at the top of the editor rather than by a snapshot-specific visual row index;
6. host-rendered Git-like transform differences precomputed once from a validated `TransformPlan`;
7. two explicit cleanup modes in the Markdown Cleanup example plugin.

## 1. Code font and line-number projection

`AppSettings` now persists `code_font_family` and `show_line_numbers` using the existing `#[serde(default)]` schema-1 compatibility path. The default code font is Menlo; existing settings files therefore deserialize without migration failures.

The normal editor font remains authoritative for prose and inline code. Only fenced-code visual rows use `code_font_family`. Code font size continues to follow editor font size; this avoids adding a second typography scale whose line metrics would complicate block geometry without a concrete product requirement.

Physical line numbers are rendered only for virtualized visible `DisplayMap` blocks. Relative fenced-code numbers are computed in `classify_fenced_code` when the projection is built and carried as `VisualBlock::code_line_number`; the renderer does not walk backward through a code block on each frame.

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

After guest output passes `validate_output`, the host now builds a bounded `TransformPreviewDiff` once. It materializes the before/after preview text and edit-derived changed ranges once when the result arrives. The modal keeps those rows in `Arc` slices and GPUI `ListState` renders only visible rows. No LCS, plugin execution, transform replay or whole-document primitive rebuild runs per frame.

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

## 7. mdformat cross-check

Current mdformat 1.0 documentation was rechecked on 2026-09-06:

- its default style formats thematic breaks as a 70-character underscore run;
- it applies broader whitespace/block normalization than this cleanup feature;
- a separate `mdformat-simple-breaks` plugin exists specifically to render thematic breaks as three dashes.

Primary references:

- <https://mdformat.readthedocs.io/en/stable/users/style.html>
- <https://mdformat.readthedocs.io/en/stable/users/plugins.html>
- <https://github.com/hukkin/mdformat>

**Decision:** do not copy mdformat's thematic-break rewrite into Markdown Cleanup. `---`, `***` and `___` stay byte-identical in this iteration. The cleanup feature is deliberately lossy in named ways but preserves physical structure, and `---` also overlaps with frontmatter delimiters in Markdown ecosystems. Bullet canonicalization to `-` is retained because it directly matches the requested cleanup behavior without changing block boundaries.

## 8. Verification boundary

Deterministic unit/source checks were added for code-line ordinals, code-block toggle/Undo, UTF-8 rename selection helpers, transform diff ranges, cleanup modes and source-line clamp behavior.

The artifact environment does not contain Cargo/Rust 1.98/rustfmt/clippy/just or a GPUI desktop runtime. Therefore native compiler/test/UI verification must be run on the target development host using the commands listed in the Iteration 21 report; source-audit/static parsing here is supplementary evidence only.
