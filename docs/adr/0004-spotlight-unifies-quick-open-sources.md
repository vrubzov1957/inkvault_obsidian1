# ADR-0004: Cmd/Ctrl+P becomes a sectioned Spotlight over commands, paths, and indexed content

- **Status:** Accepted
- **Date:** 2026-09-05
- **Iteration:** 12
- **Scope:** the `nav.quick_open` interaction surface and its ranking/persistence model. The persistent `Cmd/Ctrl+Shift+F` global-search sidebar remains available.

## Context

The foundation handbook deliberately kept Quick Open as path-only navigation and global FTS as a separate sidebar. Field use now requires a faster command-centric flow: one `Cmd/Ctrl+P` surface should return commands immediately, then files/folders, then already-indexed content without blocking on the slow source. It also needs recents/frecency and an explicit `Tab` narrowing mode for a selected file or folder.

This changes the UX boundary in handbook sections 14 and 19.7. It does **not** justify a second search engine: path matching remains Nucleo-backed and body matches still come from the existing SQLite FTS worker. The standalone global-search sidebar remains the dedicated long-lived search UI.

The supplied Spotlight research also identifies the Zed/GPUI picker pattern: a stable picker shell with asynchronous delegates/sources, cancellation by generation/task lifetime, sectioned results, and stable selection IDs. InkVault does not yet have Zed's reusable `Editor`/`Picker` crates in this workspace, so this iteration applies the same ownership/state model to the existing workspace input bridge instead of importing a new UI dependency.

## Decision

1. Keep the existing `QuickOpen` GPUI action and `nav.quick_open` command identity for keymap/backward compatibility, but the visible `Cmd/Ctrl+P` surface is named **Spotlight**.
2. For a non-empty global query, results are sectioned in this deterministic order:
   - up to five commands (synchronous, cheap fuzzy ranking plus command frecency);
   - files/folders from the existing Nucleo matcher;
   - body-content hits from the existing asynchronous SQLite FTS worker.
3. Content search is generation-guarded and may arrive after the other sections. Selection is preserved by a stable item key when late content results publish; stale generations cannot mutate the current Spotlight.
4. Empty Spotlight shows persisted recent files and recent queries ordered by a shared frecency model (`frequency × recency bucket`). File, command, and query histories are separate namespaces in the existing app-support vault session file, never in Markdown content.
5. `Cmd/Ctrl+1..5` activates the current top five command matches. Plain numeric input remains normal query text.
6. `Tab` on a file/folder enters an explicit scoped mode with a breadcrumb. Scoped body search is performed by the existing FTS worker with an exact-file or folder-prefix SQL constraint. `Esc`, or Backspace on an empty scoped query, returns to global Spotlight.
7. Selecting a Markdown path opens it; selecting a folder enters scoped mode. Selecting a content hit opens the note and reuses the current-source match-resolution path.
8. The persistent `Cmd/Ctrl+Shift+F` global search sidebar is retained. Spotlight is an opportunistic multi-source launcher; the sidebar remains the durable search workspace.
9. The proposed LLM/OpenRouter agent is **not** folded into this migration. It remains a later bounded feature requiring a provider trait, cancellation/cost limits, and explicit edit-preview semantics. No inert agent placeholder or network dependency is added in Iteration 12.

## Consequences

- Handbook statements saying Quick Open is path-only / cannot mix FTS are superseded by this ADR for `Cmd/Ctrl+P` only.
- Search-index remains the single body-search authority and its schema remains v1; scoped filtering is a query constraint, not a schema migration.
- Existing command routing remains authoritative. Spotlight command matches dispatch existing actions/handlers rather than mutating domain models directly from row rendering.
- Persisted frecency is derived UI/session state and is safe to lose; it follows the existing one-second coalesced atomic session write cadence.
- If later profiling shows Nucleo polling itself causes a UI hitch at very large vault sizes, path matching can move behind a dedicated source task without changing the section/result contract introduced here.
