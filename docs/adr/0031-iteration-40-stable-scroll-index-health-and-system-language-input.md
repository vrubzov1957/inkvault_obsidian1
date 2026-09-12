# ADR-0031: Iteration 40 stable scroll ownership, index health and system-language input

- Status: Accepted
- Date: 2026-09-12
- Extends: ADR-0029, ADR-0030

## Context

Native testing of Iteration 39 exposed a second-order set of ownership problems rather than a need
for a new editor or scroll architecture:

- a first edit after keyboard navigation could invalidate the virtual row containing the inline
  filename and reconstruct the list offset, pulling the title back into view;
- edit-driven caret reveal still carried an Iteration-38 low-caret centering policy even though the
  requested behavior is now edge-follow only;
- minimap track click, marker drag and the deliberately accelerated minimap wheel path were not
  separated strongly enough, so click navigation could be lost and marker drag could feel scaled;
- platform text input could receive a collapsed native replacement range while InkVault still owned
  a non-empty editor selection, causing typing/paste over a selection to become a no-op;
- system spellcheck needed to honor the user's available/preferred language set rather than rely on
  one dominant language;
- a flush barrier alone does not prove search completeness: the disposable SQLite file table and FTS
  table can still be missing, stale or metadata-outdated relative to the current vault snapshot;
- Tree/Flat navigation state had no persisted top-visible anchor, and Follow active file had no
  dedicated control distinct from sort;
- the vault switcher and tree disclosure still had avoidable interaction/chrome inconsistencies.

The existing foundation remains valid: one canonical editor, one GPUI `ListState` per scrollable
surface, platform spelling behind `platform/`, and SQLite FTS as a disposable derived index.

## Decision

### Editor and platform-text ownership

- Edit-driven caret reveal is edge-follow only. It never recenters an already-visible caret. Exact
  shaped geometry is preferred; if a newly-created tail row is not materialized yet, at most one
  bounded estimated-row nudge may occur before the precise follow-up.
- A small line-local edit preserves the current logical top `ListOffset`. The editor invalidates only
  the affected virtual row(s), using a bounded splice for small line-count changes instead of a
  whole-list reset. This keeps the inline filename/title hidden if it was already scrolled away.
- Keyboard/manual scroll still cancels stale deferred reveal by document/revision/cursor identity.
- GPUI/native replacement ranges are advisory when InkVault owns a non-empty selection: ordinary
  typing and paste replace that selection. An active IME marked range remains authoritative for
  composition updates.
- Clipboard paste mutates the document only when GPUI supplies recognizable non-empty text.

### Minimap gesture authority

- Track click is navigation and dispatches its short eased transition on mouse-down outside the
  viewport marker. It is not stored as a latent drag gesture.
- Marker drag starts only when the press began inside the marker and crossed the drag threshold. The
  initial grab offset and marker height are retained, and pointer movement maps directly to marker
  start in the minimap projection.
- The accelerated minimap wheel multiplier is wheel-only. It is never reused by marker drag, and
  wheel events are ignored while a marker drag owns the gesture.
- All minimap paths continue to drive the editor's existing `ListState`; no secondary scroll state
  or timer-driven caret animation is introduced.

### System-language spellcheck

- macOS discovers both `NSSpellChecker.userPreferredLanguages` and `availableLanguages`; Windows
  intersects the user's Windows language list with `ISpellCheckerFactory` supported providers.
- Text is partitioned by the supported Latin/Cyrillic script families. For a script, all matching
  user-preferred dictionaries participate; if none match, installed/supported matching dictionaries
  are the fallback. A range is reported misspelled only when every participating dictionary reports
  the same range. This permits mixed English/Russian (and other configured same-script language)
  notes without bundling dictionaries.
- The existing revision-bound background worker and GPUI wavy decoration remain unchanged; platform
  process startup never moves onto the UI thread.

### Search completeness and diagnostics

- The index writer exposes a serialized health audit over path + mtime + byte size from `files` and
  path presence in `notes_fts`. Healthy audits do not read note bodies.
- The app compares that audit with the current Markdown vault snapshot after startup/reconcile. It
  deletes stale index paths and rereads/reindexes only missing or metadata-outdated files, then
  flushes and audits again. Repair reads keep the existing bounded retry policy.
- Search diagnostics are visible on stderr whenever application diagnostics or render telemetry is
  enabled. `[search-telemetry]` reports query generation/scope, vault/index cardinality, startup /
  incremental commits, health audit counts, targeted repairs and remaining degraded counts.
- Index-health repair is delayed and single-flight; it is not run per keystroke or as a body-reading
  full rescan for every search.

### Sidebar and vault chrome

- Tree and Flat Files each persist their top-visible item as `VaultRelativePath`, not pixels. Path
  anchors survive font/row-height changes and are rewritten with vault renames.
- Follow active file has a dedicated toolbar button beside sort. Enabling expands ancestors when
  needed and centers the active file; disabling only turns the behavior off and reports that state.
- Folder disclosure is presentation-only. The row owns the single-click toggle; the second click of
  a double-click sequence cannot toggle a folder back.
- The vault footer uses the closed-folder triangle. The switcher is compact and path-free, lists
  vault folder names, keeps open/manage actions icon-free, and provides a bottom search field.

## Consequences

- Ordinary typing, Enter and soft-wrap creation no longer have a policy reason to recenter the
  document; scroll movement occurs only when the caret actually crosses the safe viewport edge.
- Minimap click, marker drag and wheel now have disjoint gesture semantics, which removes the main
  multiplier/handler conflict while preserving accelerated wheel browsing.
- Mixed-language spelling uses system dictionaries already installed/selected by the user. Exact
  range intersection is intentionally conservative when dictionaries tokenize a word differently.
- Search completeness becomes observable and self-repairing without turning every query into a vault
  rescan. The SQLite index remains disposable and non-authoritative.
- Sidebar scroll restoration is semantic (path-based), so a deleted/filtered anchor may simply fall
  back to the list's normal initial position.

## Rejected alternatives

- Recenter the caret on every Enter: rejected because it is the reported visual jump and needlessly
  changes the user's reading anchor.
- Animate caret-follow scrolling: rejected for edit input because frame-delayed input tracking feels
  laggy; only explicit minimap navigation keeps a short animation.
- Reuse the minimap wheel multiplier for marker dragging: rejected because a scrollbar marker must
  stay under the pointer.
- Run one dictionary only or bundle Hunspell data: rejected because the requirement is the user's
  system languages and the platform already owns those dictionaries.
- Read and hash every Markdown body on each search: rejected as unnecessary I/O. Metadata + FTS
  cardinality/path health is enough to target the exceptional files that need a body reread.
- Persist sidebar pixel offsets: rejected because pixels are unstable across zoom/font/layout
  changes; relative paths are already canonical vault-local identities.

## Primary-source check

Rechecked 2026-09-12 against current platform documentation before implementation:

- Apple AppKit `NSSpellChecker` exposes `availableLanguages`, `userPreferredLanguages`, automatic
  language identification and `setLanguage(_:)`; preferred languages are a subset of available
  spell-checking languages.
- Microsoft `ISpellCheckerFactory` is the Spell Checking API entry point and exposes
  `get_SupportedLanguages`, `IsSupported` and `CreateSpellChecker` using BCP47 language tags.

## Verification

Source-audit guards pin edge-only caret reveal, selection replacement, click/drag/wheel minimap
separation, platform language discovery, search health repair/telemetry, sidebar persisted anchors,
single tree disclosure ownership and compact vault-switcher structure. Native Rust type checking,
GPUI interaction behavior, AppKit JXA runtime and Windows Spell Checking COM runtime remain target
host gates in this Linux artifact environment.
