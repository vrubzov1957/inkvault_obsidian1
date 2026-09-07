# ADR-0002: Navigation-flow tabs with per-tab history

- **Status:** Accepted
- **Date:** 2026-09-04
- **Iteration:** 4
- **Supersedes:** the UI-tab identity/routing rule in handbook §19.5 only; `DocumentId` remains the identity of a loaded document object.

## Context

The implementation handbook defines a tab as keyed by `DocumentId` and says that opening an already tracked note reactivates its tab. Iteration 4 intentionally changes the product interaction: a tab is a browser-like navigation flow. Normal file selection should replace the current tab's note, while each tab keeps independent Back/Forward history. A new tab is created only through the explicit tree context command **Open in New Tab**.

Keeping UI tabs keyed directly by `DocumentId` cannot express two independent navigation histories that may both visit the same loaded document. It also encourages ordinary file activation to create/reactivate tabs instead of navigating the current flow.

## Decision

1. The app layer introduces an ephemeral `TabId` and `NavigationTab` containing:
   - `current_file: FileId`;
   - bounded `back: Vec<FileId>`;
   - bounded `forward: Vec<FileId>`.
2. `DocumentId` remains the core identity of a loaded editable document. Loaded documents are shared by navigation flows through the existing `FileId -> DocumentId` registry; changing tab semantics does not duplicate document buffers.
3. Normal tree/Quick Open/global-search activation navigates the active flow. It pushes the previous file to Back, clears Forward, and changes the tab label/content in place. If no flow exists, the first activation creates one.
4. A new flow is created only by an explicit **Open in New Tab** action. Multiple flows may intentionally point at the same `FileId` while sharing one document object.
5. Back/Forward operations mutate only the active flow and never create a tab.
6. Navigation history is bounded to 100 file entries per direction to avoid unbounded session growth.
7. Durable session state stores flow current/back/forward entries by `VaultRelativePath`, not runtime IDs. Legacy `open_tabs`/`active_tab` are still read and written during the migration period. Missing paths are skipped safely on restore.
8. Asynchronous note loading attaches the loaded document to the registry but does not activate it. The active flow remains authoritative, preventing a slow stale load from stealing the editor after the user navigated elsewhere.

## Consequences

- `VaultModel` owns tab-flow navigation state; `Document` ownership and save/conflict semantics remain unchanged.
- Closing one flow does not discard a document buffer merely because another flow/history may still reference it. Durable-close handling is still applied when a dirty current document is being closed.
- Rename/move keeps `FileId` stable for known app operations, so in-memory histories survive without rewriting IDs. Persisted path histories and per-file view state are rewritten during the same foreground rename/move reconciliation transaction.
- This is a narrow product-level deviation from handbook §19.5. Other tab contracts (single editor pane, dirty/conflict markers, durable close) remain applicable.

## Iteration 24 presentation amendment — optional tab strip

The navigation-flow model above remains authoritative, but the visual tab strip is now an optional
application setting and is **off by default**. Hiding the strip does not delete `NavigationTab`
history or change `DocumentId` ownership: normal navigation continues in the active flow and
Back/Forward remain available in the unified top command row. While the strip is hidden, an
explicit `NewTab` disposition falls back to navigating the active flow and the tree does not expose
**Open in New Tab**; this prevents invisible flows from being created. Enabling the setting renders
the existing flow strip immediately below the command row without changing persisted document
identity or save semantics.
