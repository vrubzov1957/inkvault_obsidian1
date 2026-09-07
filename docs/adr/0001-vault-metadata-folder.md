# ADR 0001 — Non-authoritative `.inkvault` vault metadata

**Status:** accepted for bootstrap v1

## Context

The implementation handbook intentionally keeps all required application metadata and derived search data outside a vault. The bootstrap product requirement explicitly asks for an Obsidian-like hidden folder created in each opened vault.

## Decision

On first successful vault open InkVault creates:

```text
<vault>/.inkvault/vault.json
```

The file stores only schema/version, a persistent opaque vault UUID-like identifier, creation time and the last InkVault version that opened it. It contains no note content, file tree, index, session, cache or correctness-critical state.

`.inkvault` is always excluded from vault scanning/indexing/watching reconciliation. Search SQLite, logs, settings and sessions remain in the OS-specific InkVault data/cache directories.

If `vault.json` is missing, InkVault recreates it during explicit vault open. If the metadata directory/file cannot be written or contains an unsupported schema, vault opening fails visibly; InkVault does not proceed to mutate note content. User Markdown/images remain the durable source of truth.

## Consequences

- The requested visible product convention exists without turning `.inkvault` into a proprietary vault format.
- Moving/copying a vault carries a stable human-inspectable InkVault identity marker.
- Git/sync tools may copy this tiny file. They do not copy SQLite WAL or volatile session state.
- A metadata write failure blocks vault opening with a visible launcher error and does not authorize mutation of note content.

## Verification

`vault_integration::first_open_creates_metadata_and_scanner_ignores_it` checks creation and scanner exclusion. `vault_integration::metadata_is_not_required_to_read_notes` checks that note discovery survives metadata removal.

## Iteration 25 bounded presentation/document/order amendment

ADR-0014 expands the versioned non-content metadata envelope with three bounded domains: vault-local
presentation selection, per-note source-language labels, and manual tree-order ranks. This does not
make `.inkvault/vault.json` authoritative for note bytes, theme definitions, indexes, native window
state or external source content. Every path-bearing field follows the same rename/move/delete
rewriting rules as other vault-relative UI metadata.
