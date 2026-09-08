# InkVault Iteration 26 — close, scroll geometry, and multi-window implementation note

Date: 2026-09-08

## Scope and observed regressions

Iteration 25 host testing found four classes of problems rather than one isolated UI defect:

1. editor chrome was partly derived from late asynchronous/materialized state, so the minimap and scrollbar could change layout after the document was already visible;
2. a few “blank” shell surfaces had no product interaction even though users expect Obsidian-like double-click behavior;
3. Temporary-files removal conflated safe mirror cleanup, unsaved mirror state and external export, while vault switching still inherited an ordinary-vault conflict gate;
4. the vault manager was still single-window only even though GPUI bootstrap already provides an independent workspace-window construction path.

The implementation keeps the existing authorities: one `DisplayMap`, one GPUI `ListState`, the existing save worker, the managed external relationship manifest, and the existing vault-instance lock.

## Minimap width reservation

`MinimapMode::Auto` previously depended primarily on the asynchronous minimap raster snapshot. The editor could therefore paint at full width and then shrink when the raster worker published a snapshot. The correct early signal already exists: the synchronous/current `DisplayMap` knows `source_line_count` before minimap rasterization.

Auto reservation now uses the current projection's source-line threshold as soon as the editor projection exists, with the snapshot retained only as a fallback. The renderer therefore allocates the configured minimap column before the image arrives. Raster generation remains asynchronous and bounded; no placeholder image or second text layout is introduced.

## Stable editor scrollbar geometry

The custom editor thumb previously incorporated GPUI `bounds_for_item` measurements into its visible-row extent. Those bounds legitimately change as selected/caret rows are reshaped and as virtualization materializes rows. Using them as thumb-size authority made the scrollbar disappear briefly for short documents and resize/flicker during drag selection.

Iteration 26 separates concerns:

- scrollbar *extent and progress units* use stable document/source units plus the configured editor text metric;
- GPUI measured row bounds may still be used when converting a drag destination into the final physical `ListOffset`, where local geometry is actually required;
- no `measure_all()` or full-document layout scan is added.

This preserves virtualization while removing caret/selection-dependent thumb geometry.

## Empty-surface double clicks

An empty navigation flow is represented explicitly as a tab whose `current_file` is `None`. It owns no document and is not serialized as a fake path. The next ordinary navigation fills that flow. Double-clicking the interactive blank tab-strip area opens such a flow. That area is intentionally not marked as a native titlebar drag region, because macOS may consume a titlebar double click as a window zoom action before the product handler can create the tab.

The blank file-tree surface creates a new root note on double click. Tree row handlers stop propagation, so a row double click continues to mean row-specific behavior and cannot fall through to blank-space creation.

## Temporary close transaction

A dirty/conflicting/unsourced managed mirror now opens a full-workspace modal. The effective status includes unsaved in-memory editor state, so a still-synchronized durable mirror cannot bypass the prompt while newer text only exists in memory. Save first makes the private mirror durable, then exports. Unsourced Save invokes the native Save As picker and only closes after a successful export. Don’t Save routes through the explicit managed-mirror discard operation; if a mirror save is already in flight, discard waits for that writer to finish and then removes the mirror/metadata so the completed writer cannot recreate an orphan. Cancel and all failed/cancelled asynchronous paths leave the mirror relationship intact.

Status affordance geometry was adjusted independently: the colored status dot is 6 px inside an 18 px hit target; hover reveals an 18 px neutral-gray `×`. The status color no longer colors the destructive glyph.

## Temporary vault switching

The private mirror is the autosave/durability authority under ADR-0010. An attached original is an export target, not a prerequisite for navigation. Temporary vault switching therefore skips the ordinary-vault unresolved conflict/missing gate and waits only for local mirror flushes. A stale/missing private cache path is refreshed using a forced save base because the in-memory managed document is the source to preserve. Real private-cache I/O failure still pauses the switch rather than pretending data is durable.

Repeated switches within one process additionally use a small warm-tree LRU (maximum four vaults). When leaving a vault, the current `VaultTreeSnapshot` is cached outside the vault. Reopening that vault can construct the first workspace frame from the snapshot and reuse the existing on-disk `index.sqlite` rather than synchronously scanning the whole directory before the UI appears. This cache is deliberately provisional: the watcher is installed first and then an eager `full_reconcile` runs on its background thread, so changes made while the vault was inactive are applied immediately after open. `clear_cache` and cold-process opens still perform the normal scan.

## Vault manager / multi-window

The vault manager's row ellipsis owns a clamped popup with:

- Open in New Window;
- Reveal in File Manager;
- Remove from list.

Remove from list updates launcher history only; it does not delete the vault. Open in New Window invokes the same bootstrap preparation path as a normal open so each window gets independent workspace state/workers. The existing vault lock intentionally rejects a second writable window for the same vault. Auxiliary windows deliberately use centered windowed bounds and do not read/write the primary system-fullscreen snapshot.

The pre-existing color-token implementation was app-global, which would make opening a differently themed second vault repaint the first with the wrong committed colors. Iteration 26 keeps the theme registry global but resolves semantic tokens from the rendering workspace's vault-owned `ThemeSelection`; thus committed windows paint independently without copying theme definitions into the vault. Ordinary switching remains same-window; multi-window is an explicit action recorded in ADR-0015.

## Toolchain cleanup from host logs

The Iteration-25 host log reported four app dead-code warnings and Rust 1.98 Clippy `manual_pattern_char_comparison` diagnostics. Iteration 26 removes/limits the unused compatibility entry points and adopts array `Pattern` forms (`[' ', '\t']`, etc.) rather than suppressing lints. Source-audit checks that depended on exact formatting were rewritten to assert architectural behavior rather than one source spelling, while artifact hygiene still rejects committed/generated `target/` output.

## Manual verification focus

On macOS, verify in this order:

1. open a long note with Auto minimap and confirm text never shifts when the raster appears;
2. click/drag selection in short and long notes and confirm scrollbar height does not blink or resize;
3. double-click blank tab strip and blank tree surface;
4. open the document ellipsis near the right edge and confirm the menu starts below the trigger;
5. exercise Temporary Save / Don’t Save / Cancel, including unsourced Save As cancellation;
6. switch away from a dirty Temporary vault without exporting the external original; switch back and confirm the cached first frame appears immediately, then edits made while inactive are reconciled;
7. open a second *different* vault in a new window, then confirm a same-vault duplicate is rejected by the lock.

## Host follow-up: minimap viewport highlight, editor selection theme, and menu affordances

A second Iteration-26 host pass showed that stabilizing the editor scrollbar did not fully stabilize
the minimap viewport rectangle. Its vertical **position** was already correct because the top edge
uses measured visible-row geometry, but its **height** still used the last measured visible row.
Selection repaint can legitimately re-shape/re-materialize those rows, so the rectangle extent was
still coupled to transient GPUI measurements.

The follow-up keeps the existing top-edge mapping and changes only the extent authority. The
minimap viewport height is now derived from the same stable source-document units used by the
editor scrollbar and converted through `MinimapSnapshot::source_visual_starts`. This preserves the
sticky long-document follow window and local top-edge alignment while removing selection/caret
measurement churn from rectangle height. A pure geometry regression test covers the stable
source-unit-to-visual-span conversion.

Editor text selection also receives its own semantic theme role,
`editor.selection.background`. It is intentionally distinct from `element.selected`, which remains
the generic tree/tab/control selection surface. InkVault Classic Dark defines the requested
`#313F5CFF`; the other bundled variants define palette-compatible values. Older partial user themes
remain compatible because the token falls back to the matching built-in base. Vault metadata does
**not** duplicate raw theme colors: as with all other theme colors, the vault persists its
`ThemeSelection`, and that selected theme resolves the new token during first-frame presentation.
This preserves ADR-0009/Iteration-25 theme ownership while making the selection color vault-specific
through the existing presentation snapshot.

Context menus now render over an explicit full-workspace occluding backdrop. A click outside the
popup therefore closes the menu before any underlying control can receive the same mouse event;
clicking the top-right ellipsis again acts as a close gesture instead of close-then-immediate-reopen.
The file tree additionally exposes a compact right-side ellipsis that calls the same tree-context
entry point as right-click, including rename commit and selected-node synchronization. Finder-style
label dots remain in the same right-side action cluster.

The Rust 1.98 host Clippy follow-up is handled without new lint suppressions: default-struct field
initialization, collapsible conditionals, needless borrows, unit `rem` expressions and `Copy`
highlight cloning are rewritten idiomatically. The test-only eight-argument Markdown projection
wrapper is removed; tests use the already-authoritative language-aware projection entry point.
