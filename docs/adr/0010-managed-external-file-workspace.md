# ADR 0010 — Managed external-file workspace for system-opened text files

- **Status:** Accepted
- **Date:** 2026-09-06
- **Decision owners:** InkVault maintainers
- **Clarifies:** the ordinary-vault contract from the foundation handbook; arbitrary host files are represented by durable mirrors rather than becoming ordinary vault members.

## Context

InkVault is primarily an Obsidian-like vault editor, but it also needs Sublime-like handling for files opened outside a user vault. Opening a file from Finder/Explorer/the desktop must not silently convert that file's parent directory into a vault, create `.inkvault` metadata beside unrelated user data, or weaken the existing fingerprint-based save protocol.

Sublime Text's `hot_exit` behavior is a useful interaction reference: unsaved buffers survive independently of the original file and are only written back on an explicit save. InkVault additionally benefits from a vault-shaped durable representation because the existing editor, tabs, search and file tree are keyed by `VaultRelativePath`/`DocumentId` and can index Markdown mirrors directly.

The first Iteration-23 slice tied metadata too closely to the mirror's path and blocked all structural operations. That is unnecessarily restrictive for an Obsidian-like file tree and makes path movement an identity risk. The follow-up therefore separates stable mirror identity from user organization.

## Decision

Files opened outside normal vaults use one app-managed persistent **Temporary files** workspace under InkVault's platform data directory.

- The workspace keeps the private `.inkvault/external-workspace-v1` marker. It is exposed by a dedicated **Temporary files** item in the Vault chooser/manager, but it is still never written to `recent_vaults` or `last_vault` and is not treated as an ordinary user vault.
- App bootstrap acquires the managed vault instance lock before loading/importing or repairing mutable external-session state; concurrent launches therefore fail before they can mutate the shared cache. Tree/index construction happens only after import/repair.
- Mirror/session schema is version 2. Every entry has a stable opaque `entry_id`, a stable opaque mirror filename `<entry_id>.md`, the mirror's **current** vault-relative path, an optional external source path, display name and base/observed/cache fingerprints. Existing schema-1 sessions migrate in place without rewriting mirror content.
- Mirror identity does not depend on its current folder. A mirror may be moved into nested folders inside Temporary files. Normal vault reconcile deltas rewrite metadata paths; startup repair can relocate a missing recorded path by the globally unique stable mirror filename. If more than one candidate exists, repair fails closed instead of guessing.
- New folders and new unsourced mirrors are allowed in Temporary files. A new note is immediately a durable empty opaque Markdown mirror with no external source. Ordinary mirror rename/trash remains disabled because the opaque filename is identity-managed; moving mirrors/folders is the organization mechanism. Destructive history removal has a separate safety contract.
- Background creation never writes a stale full-session snapshot. It creates only the mirror/entry; the live workspace state merges the entry and persists metadata on its owner thread. This prevents a concurrent Cmd+S/export from having a newer external-path association overwritten by stale metadata.
- Unsourced mirrors autosave through the normal debounced save worker. Their visible title is derived from the first non-empty content line (bounded to 32 characters), while the opaque physical filename stays hidden from the normal presentation. Empty content displays `Untitled`.
- Explicit **Save** on an unsourced mirror opens the native Save dialog. Choosing a path attaches the first external source of truth only after the mirror itself is durably saved. First attachment refuses to overwrite an existing target. Cancelling the dialog does not discard or alter the mirror.
- Imported originals may have any filename extension, but the safe slice accepts only regular UTF-8 text without NUL bytes and refuses files larger than 64 MiB. The same guard applies again when reopening/exporting a mirror so editing cannot bypass the outward-write bound.
- Imported originals are represented by opaque Markdown mirrors. Their display name normally comes from the original filename rather than the UUID mirror name.
- Editing/autosave updates only the managed mirror. **Explicit Save** first durably saves the current mirror through the existing save worker and only then exports to the attached external source.
- Export compares the current external fingerprint with the stored base. If the external source changed, InkVault refuses to overwrite it. If a previously attached source was deleted, explicit Save may recreate it atomically from the mirror.
- Tree status is derived, not independently mutable: gray = mirror/external synchronized; green = dirty outward or unsourced durable mirror; red = external missing, mirror missing or conflicting.
- History removal without an explicit discard flow is allowed only for `Synced` entries. In particular, an unsourced mirror may be the user's only durable copy and must never be deleted by a simple history-X operation.
- Reveal-in-file-manager targets the external path when attached and otherwise the durable mirror.
- Launch arguments route regular files into this workspace while directory arguments retain the ordinary vault path. System `.md` / `.markdown` associations remain disabled until GPUI `Application::on_open_urls` events can be routed into an already-open managed workspace without taking a second vault lock; a package declaration alone is not considered implementation.

## Alternatives rejected

- **Open the parent directory as a vault.** Rejected: it changes the meaning of unrelated directories, can create metadata beside user files and makes accidental tree operations possible.
- **Edit the original path directly with a synthetic in-memory document only.** Rejected: it bypasses durable hot-exit/session behavior and would create a second document lifecycle beside the existing vault model.
- **Store every unsaved buffer as one giant session JSON.** Rejected: metadata churn would rewrite unrelated content, large buffers would make session updates expensive, and recovery/search would be worse. Content therefore lives in normal atomic Markdown mirrors; JSON stores only bounded relationship/state metadata.
- **Use the mirror path as identity.** Rejected: moving a file for organization would break its external association. Stable entry identity and mutable presentation path are separate.
- **Always overwrite the external source on autosave.** Rejected: opening a file must not imply continuous outward writes and it weakens conflict protection.
- **Copy the file into a normal user-visible vault.** Rejected: it creates ambiguous authority between two user-visible copies.

## Consequences

### Positive

- Existing editor/search/tab/save/index machinery remains authoritative.
- Unsaved and never-saved text survives in managed Markdown files rather than only memory/session JSON.
- Temporary files can be organized into nested folders without losing external associations.
- External changes are conflict-checked before outward writes.
- Temporary files are discoverable from Vault selection without polluting normal recent/last vault state.
- Metadata corruption or duplicate mirror identities fail closed rather than silently rebinding to the wrong external path.

### Costs / constraints

- External text decoding is UTF-8 only; UTF-16/legacy encodings need an explicit future codec policy.
- External-file changes are guaranteed to be detected at explicit export/re-open, but there is no separate live watcher for arbitrary external paths in this slice.
- Mirror filenames are intentionally opaque and identity-managed; users organize them by folders and content-derived/original display names, not by renaming UUID files.
- System file association and hover-X remain gated on native GPUI interaction verification; the core data-safety rules are already authoritative.

## Validation

- Import leaves the external source byte-identical and creates an opaque managed Markdown mirror.
- A schema-1 session migrates to schema 2 without losing original path or mirror content.
- Moving a mirror into a nested folder preserves its `entry_id` and external source; startup can repair the recorded path by stable filename.
- Ambiguous duplicate mirror repair fails instead of rebinding arbitrarily.
- A new unsourced mirror survives independently, derives its display name from content and cannot be history-removed as if synchronized.
- Cmd+S on an unsourced mirror attaches a new external source without overwriting an existing target.
- Dirty and valid-empty mirrors survive reopen/reimport.
- Changed external source causes a conflict and is never overwritten; a deleted attached source can be atomically recreated only by explicit Save.
- NUL/binary, non-UTF-8 and >64 MiB inputs are rejected before import/export.
- Native Rust tests/clippy must pass on target hosts. Before enabling system file associations, repeated Finder/Explorer/desktop open events must also pass a target-host callback/lock smoke test.

## Iteration 24 presentation/search/discard amendment

Temporary-files presentation must not leak the opaque mirror filename. Quick Open uses the metadata
`display_name` as its match key, initial/incremental FTS indexing writes that display name into the
indexed file-name/title fields, and search/recent result chrome maps the internal relative path back
to the metadata name. `VaultRelativePath` remains the internal identity and is still stored in the
index solely as the navigation key.

The tree status control moves to the leading edge of each managed file name. Gray/green/red retain
the status meanings above; hover turns the colored dot into a same-colored X. Clicking it invokes a
new **explicit discard** transaction: the managed Markdown mirror and its metadata entry are
removed, while an attached external original is never touched. This destructive action is
deliberately separate from `remove_external_entry_if_safe`, which keeps the synchronized-only
history-cleanup rule. The core discard stages the mirror under `.inkvault` before committing
metadata so an ordinary metadata-write failure can roll back without losing the only durable copy.

Temporary workspaces also start each session with the combined activity-rail/file-tree sidebar
hidden without changing the user's persisted normal-vault sidebar preference. Ordinary vaults keep
the persisted preference and default to visible.
