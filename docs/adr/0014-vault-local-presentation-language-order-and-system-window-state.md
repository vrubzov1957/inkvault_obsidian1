# ADR 0014 — Vault-local presentation/language/order; OS window state remains system-local

- **Status:** Accepted
- **Date:** 2026-09-08
- **Decision owners:** InkVault maintainers
- **Clarifies:** ADR-0001, ADR-0009, ADR-0010, ADR-0012
- **Supersedes:** ADR-0007 rule 2 only for persisted Editor-focus restore intent

## Context

Iteration 25 adds several pieces of state that look similar in the UI but have different ownership lifetimes:

1. a vault should reopen with its selected theme preset, typography, sidebar composition and focused-editor/module state;
2. a managed external mirror must retain the source language implied by the user's original file extension even though the durable mirror itself has an opaque `.md` name;
3. drag ordering in the file tree must survive reopen without changing filesystem paths;
4. real native window fullscreen is installation/window state, not vault state.

Persisting all four in `AppSettings`, or all four in `.inkvault/vault.json`, would mix those lifetimes and cause cross-vault leakage. Applying vault presentation only after `WorkspaceWindow` is visible would also cause a first-frame flash in the wrong theme/font/sidebar layout.

## Decision

### Vault metadata schema 2

`.inkvault/vault.json` remains small, versioned and non-authoritative for note bytes, but gains three bounded domains:

- `presentation`: selected `ThemeSelection`, UI/tree/editor/code font families, UI/tree/editor sizes, sidebar visibility, and optional `editor_focus_path`;
- `documents`: per-relative-path `DocumentLanguage` metadata;
- `manual_tree_order`: a flat stable relative-path rank list used only by Manual tree sorting.

Theme **definitions** remain app-owned JSON registry data under ADR-0009. A vault stores only the selected preset IDs/mode and typography values needed to render that vault.

When a vault has no presentation snapshot yet, bootstrap creates one from InkVault product defaults rather than inheriting presentation from whichever vault was opened previously. The sidebar default differs by vault kind: ordinary vault visible, managed Temporary-files vault hidden. The snapshot is resolved and applied before the destination GPUI root/window is first painted. In-window vault switching uses the same resolver before `replace_root`; it must not inherit and render the source vault's presentation for an intermediate frame.

### Editor focus restore

`WorkspaceBlockFocus` remains the runtime shell mechanism from ADR-0007 and remains distinct from OS fullscreen. The only persisted focus intent is an optional vault-relative editor path. Reopen activates Editor focus only when that requested path (or an explicit external launch target that supersedes it) resolves successfully. Missing paths clear the persisted restore intent rather than focusing an unrelated tab.

### Source language

`DocumentLanguage` is one of:

- Markdown;
- plain text with no syntax projection;
- code with a canonical language identifier.

Managed external-session schema advances to 3 and stores the same language next to each mirror relationship. Import/first attachment derives it from the external source extension; known source/code extensions map to a canonical language, `.txt`/`.text`/`.log` map to plain text, and unknown/no extension defaults to Markdown. The relationship language is copied into vault document metadata so the opaque mirror extension cannot change editor semantics.

Non-Markdown documents use a source-preserving one-line-per-source-line display projection. Code documents use the configured code family and the existing bounded visible-row syntax highlighter; plain text receives neither Markdown hiding nor code syntax coloring. The metadata seam intentionally allows a future user-facing language selector without changing document bytes.

### Manual tree order

Manual sorting changes presentation order only. Directory hierarchy and paths remain filesystem-authoritative. The first successful same-parent drag seeds a complete deterministic path order from the current sort and switches the per-vault session to `TreeSortMode::Manual`. Dropping a row targets a stable insertion position; drag direction must not change before/after semantics. Cross-parent drag does not masquerade as reorder because moving filesystem paths is still the explicit Move operation.

When Manual mode is active, newly observed created items are inserted immediately after the current active sibling when possible; subsequent creations follow the previous new item. Renames/moves/deletions rewrite/remove metadata ranks together with other vault-relative metadata.

### Native main-window state

Real GPUI/macOS fullscreen and restore bounds are stored in app-system data (`system-state.sqlite`), never in the vault. The state is read before main-window creation so a previous fullscreen window is created as `WindowBounds::Fullscreen` rather than first flashing windowed and toggling afterward. Main-window close persists whether the native window was fullscreen and its restore bounds. Auxiliary Settings/Vault-manager windows do not become the source of truth for this state.

## Consequences

- Theme/font/sidebar/focus choices no longer bleed conceptually between vaults, and the managed Temporary-files sidebar default can differ safely from normal vaults.
- Native fullscreen follows the application window across vaults, as expected for OS window state.
- A `.py` or `.txt` opened through Temporary files continues to render with its original language semantics despite an opaque `.md` mirror name.
- Manual tree order is durable without turning UI sorting into filesystem mutation.
- Vault metadata grows only with bounded presentation/path metadata; note content, theme definitions, external source bytes and generated indexes remain elsewhere.

## Validation

- Vault metadata round-trip tests cover theme/font/sidebar/focus, manual order and document language.
- External-session migration/import tests cover schema 1/2 -> 3 and extension-derived language.
- Projection/editor tests cover non-Markdown source preservation and whole-document code font/syntax behavior.
- Manual-order tests cover sibling hierarchy and direction-independent insertion.
- Bootstrap source audit requires presentation resolution before both cold open and in-window root replacement.
- macOS manual smoke must verify immediate native fullscreen restore and no first-frame vault-theme/sidebar flash.
