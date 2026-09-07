# InkVault Iteration 24 — editor title, shell presentation, fonts and managed-file search

**Date:** 2026-09-07  
**Baseline:** `obs_v23.zip` / Iteration 23  
**References:** supplied current InkVault screenshot, Simplenote header screenshot, Obsidian document-menu screenshot  
**Authority:** implementation foundation handbook + ADR-0002/0010/0011/0012

## Scope and repository findings

The requested work is presentation-heavy but crosses four existing authorities: the GPUI virtual editor/list, persisted `AppSettings`, navigation-flow tabs, and ADR-0010 managed external files. The codebase already had the necessary durable state and most primitives; the main failures were ownership/placement rather than missing subsystems.

### Virtual filename title

Iteration 23 rendered the title as a sibling above the virtualized editor list. That made it visually large, prevented it from scrolling with `ListState`, and meant pointer/caret handling did not share the source column geometry. The narrow fix is not to put the filename into Markdown source: it remains a separate UI input, but is materialized only in virtual row zero, inside the same centered/readable content container as the first source row. The list therefore owns title height and scroll motion. Ordinary-vault title clicks use the existing shaped-text rename/caret path; historical/external managed titles remain read-only display names.

### Width and source visibility

The editor already computes its 83-column cap from GPUI's measured `ch` advance. Full-width mode therefore only changes the max width passed to the same row renderer after subtracting row/gutter/minimap chrome; it does not introduce another wrapping or scroll model.

Live Preview already distinguishes revealed and hidden source markers. A `show_source` projection flag can reuse that machinery by treating all editing lines/constructs as revealed. Reading mode stays a separate projection. The flag is part of the projection cache key so toggling it cannot return a stale map.

### Top shell and tabs

ADR-0002's tabs are navigation flows, not merely a visible tab strip. Removing that model would break history/session contracts. The compatible change is to preserve the internal flows while making only the strip optional (off by default). The redundant filename/breadcrumb toolbar is removed; navigation/Git/document/focus controls move to the top command bar, and an enabled tab strip renders beneath it. File-tree visibility now gates the whole left sidebar, so the activity/plugin rail cannot remain behind after the tree is hidden.

### Typography spike

`editor_block::font_px_for_mode` and `line_height_px_for_mode` already force body, heading and fenced-code rows to identical edit-mode metrics; the existing regression test covers `TextStyleId::Code`. There was no app-side code scaling bug to patch. The visible mismatch is therefore addressed by changing the default family from PT Mono to JetBrains Mono while retaining the metric invariant.

The app already discovers system fonts asynchronously. Removing PT payloads from the embedded asset pack and no longer synthesizing PT names into the recommended catalog is enough to make PT Sans/PT Mono system-optional. App-settings schema 2 performs a one-time migration of the exact old bundled defaults so existing schema-1 installs actually receive the new defaults.

### Managed external-file search/display spike

Temporary-files mirrors use opaque UUID-like Markdown paths by design. Quick Open previously matched `relative_path`, and FTS indexing used the physical mirror filename, so metadata display names could not be authoritative. The search-index schema was checked before changing code: FTS indexes `file_name`, `title`, and `body`; `relative_path` is retained for identity/navigation rather than as an FTS column. Therefore the minimum coherent migration is:

- build Temporary-files Quick Open items with metadata `display_name` as the match surface;
- index managed mirrors with metadata `display_name` as `file_name` while retaining opaque `relative_path` for navigation;
- label content hits with metadata names and suppress opaque-path detail when metadata exists;
- skip untracked Markdown mirrors in the managed workspace instead of exposing an ID as a normal note.

### Status-dot discard safety

ADR-0010 already prohibited ordinary removal of dirty/unsourced mirrors because an unsourced mirror can be the only durable copy. The requested hover-X is therefore implemented as presentation over two paths: synchronized entries use the existing re-observing safe removal; non-synchronized entries require a second click within five seconds before explicit mirror discard. The discard primitive removes only the managed `.md` snapshot and external-session metadata and never touches the external original.

## Resulting invariants

1. Markdown bytes, source offsets, undo/plugin inputs and filename title remain separate.
2. `ListState` remains the only editor scroll/height authority.
3. `show_source` and full-width are presentation settings, not document state.
4. Navigation-flow identity survives tab-strip hiding.
5. Inter/JetBrains Mono are the only bundled font families; PT families come from system discovery.
6. Temporary-files metadata names are presentation/search truth; opaque paths remain identity/navigation truth.
7. A one-click hover-X cannot destroy dirty/unsourced durable mirror data.

## Native verification still required

This iteration was prepared in a Linux environment without the pinned Rust toolchain and without a macOS GPUI runtime. Target-host verification must cover title caret hit-testing/scrolling, full-width/minimap/gutter geometry, top-command/tab-strip placement around macOS traffic lights, source-marker toggling, installed PT-family discovery, and both synchronized and second-confirmation managed-mirror removal.
