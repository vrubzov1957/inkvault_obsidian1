# ADR-0008 — Vault UI decorations live outside the vault

**Status:** Accepted for Iteration 19.

## Context

InkVault needs Finder-style color labels for files and folders. Labels are workspace presentation
metadata: they do not belong in Markdown, should follow InkVault-observed rename/move operations,
and should disappear when the target is deleted. The implementation handbook also establishes a
strong portability rule: the application must not require a private metadata directory inside a
user vault; cache/application-support state belongs in OS-owned locations.

Writing a `labels.json`, `.inkvault/*`, xattr, or Finder tag into the vault would either mutate the
user's portable note tree, introduce sync conflicts, couple InkVault to one filesystem, or turn UI
state into content. Session state is also not the right file: labels are durable vault decoration
state rather than ephemeral open-tab/caret state and can outlive a session.

## Decision

1. `VaultDecorations` is a separate schema-versioned model owned by `core::vault`.
2. The first decoration is `tree_labels: BTreeMap<relative_path, TreeLabelColor>` with seven
   Finder-like colors and an explicit clear/no-label state represented by absence from the map.
3. Data is stored as `decorations.json` under InkVault's OS application-support/data-local root,
   namespaced by the existing deterministic `vault_key(root)`. Nothing is created in the vault.
4. Writes use the existing `AtomicWriteFile` dependency and the workspace's one-second coalescing
   pattern. A final synchronous flush runs on clean workspace drop.
5. A newer unknown decorations schema is read safely as empty and persistence is disabled for that
   vault in the older binary, preventing destructive downgrade writes.
6. InkVault-observed rename/move rewrites the relative-path prefix, including labeled descendants
   of a moved folder. Trash/delete removes the target prefix and descendants.
7. The tree context menu is the editing surface. The tree row only consumes a small colored dot;
   no extra filesystem IO is performed during list rendering.
8. This model is internal UI state. It is not exposed to Markdown, index/search semantics, or the
   WASM plugin ABI in Iteration 19.

## Why path keys instead of `FileId`

`FileId` is a runtime scan/reconcile identity and is not a stable cross-launch persistence key.
Vault-relative paths are portable within a vault and can be rewritten atomically when InkVault
observes a rename/move. The map is intentionally small and sparse: only decorated nodes exist.

## Consequences

- Color labels survive relaunch without adding metadata files to synced notes.
- Labels follow app-observed renames/moves and are pruned on deletion/trash.
- External moves that are reconciled as `Renamed` follow the same path rewrite. If an external
  change is observed only as unrelated delete/create, the old label is removed and the new path
  does not inherit it; guessing identity from content is deliberately avoided.
- Moving the physical vault root to a different native path produces a different `vault_key`; an
  explicit vault-identity migration can be added later if product requirements demand it.

## Validation

Core tests cover set/clear, folder-prefix rewrite, and descendant removal. GUI smoke must verify
right-click color selection, clear, short/long row placement, relaunch persistence, rename/move,
and trash/delete behavior.

## Rollback

Removing the decorations model/UI leaves user vault contents untouched. The app-support JSON can be
ignored or deleted without affecting notes.
