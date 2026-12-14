# ADR-0289 — Iteration 122: huge vaults reconcile linearly, index in batches, show live progress in the save slot, and free derived caches when forgotten

**Status:** accepted · **Date:** 2026-12-14

**Supersedes:** one clause of ADR-0055 — "the bottom bar carries no index readout" (and the associated
source-audit assertion that `self.search.indexing` must not appear in `render_status`). ADR-0055's
other rules survive: the readouts stay right-aligned as one group, the bar carries state rather than
news, and indexing completion still arrives once through the notice channel. The indexing readout is
now live state again while work is in flight, in the same slot that normally reads `Saved`.

## Context

Opening a vault with tens of thousands of notes (the measurement vault has 54,301 Markdown notes,
~741 MB of Markdown, 817 MB on disk) made the interface stutter and then freeze completely. The
source and log inspection found four independent costs:

1. `VaultModel::replace_tree` called `tree.by_path(&old.relative_path)` for every old node, and
   `VaultTreeSnapshot::by_path`/`node` were linear `.iter().find` scans. Every watcher reconciliation
   of a 54k-node tree was therefore O(N²) — roughly 2.9 billion path comparisons.
2. Sidebar rendering did whole-vault work on every frame: `render_flat_files` cloned and sorted all
   notes each frame, `render_tree` recounted every folder's children, the collapse-all button scanned
   every node, and `tree.node(id)` lookups in the preview pump scanned linearly per visible row.
   Quick Open re-injected all 54k items on every tree swap even when the projection was unchanged.
3. `start_initial_index` read and upserted every Markdown note on every vault open without consulting
   committed metadata. The writer then committed one SQLite transaction per note.
4. Every `SearchDatabase::open` executed schema-writing statements (`PRAGMA journal_mode=WAL`,
   `CREATE TABLE IF NOT EXISTS`, `PRAGMA user_version`) and no connection had a busy timeout. Reader,
   vocabulary and writer connections opened during indexing contended for the write lock; the real
   log on 2026-12-14 contained 8,384 `SQLite error: database is locked` upsert failures and repeated
   health-repair passes.

The reader also asked what the vault database stores and whether removing a vault from the vault
manager frees space. The SQLite cache is a **derived cache**, not the vault: `index.sqlite` stores one
`files` row per note (path, file name, title, mtime, size, content hash) and one FTS5 `notes_fts` row
per note, which includes a copy of the extracted plain-text body for search, plus, for encrypted
vaults, `app_private_state` in the SQLCipher database. Per-vault `session.json` (tabs, sort, scroll and
other UI state) sits beside it; the `vault.lock` and `owner.json` files are instance-lock bookkeeping.
Source Markdown stays in the vault directory and is never deleted by cache cleanup. `remove_recent_vault`
only edited settings, so the cache directory (1.28 GB for the measurement vault) stayed on disk forever.

## Decision

### A. Large-vault opening and indexing

**D1 — snapshot lookups are indexed.** `VaultTreeSnapshot` builds an `Arc<VaultTreeIndex>` with
`HashMap<FileId, usize>` and `HashMap<VaultRelativePath, usize>` once in `from_parts`; `node(id)` and
`by_path(path)` are O(1). `VaultModel::replace_tree` is one linear pass over old nodes using those
lookups. `quick_open_projection_unchanged` compares path/kind/name/identity on the relevant nodes and
skips re-injecting Nucleo items when a reconcile only changed snapshot version or ignored images.

**D2 — per-frame sidebar work is cached by snapshot/epoch, never by the clock.** The tree keeps its
existing row-projection cache and gains a filtered-tree cache and a folder-child-count cache keyed by
`(tree.version, Arc::ptr_eq(nodes))`; the flat list gains an unfiltered sorted projection cache keyed
by `(tree.version, Arc::ptr_eq(nodes), sort_mode, flat_manual_epoch)` and a filtered cache additionally
keyed by the folded query, external-display epoch and preview-cache epoch. The flat list remembers the
last row `Arc` it spliced so an unchanged frame does no O(rows) id comparison. The collapse-all button
checks the small expanded set through the indexed snapshot instead of scanning every node.

**D3 — startup trusts already-committed metadata.** `start_initial_index` first asks the writer to
audit the tree's expected `(relative_path, mtime_ns, size_bytes)` rows. Notes present in both `files`
and `notes_fts` with matching metadata are counted as processed/indexed without reading their bodies
or upserting them. Missing/outdated notes take the existing read-and-upsert path; an audit failure
falls back to indexing everything. Progress (`IndexProgress`) still advances across every note so the
reader sees the full count, and `IndexFinished` still follows `flush()`. The health audit keeps sole
ownership of deleting stale rows.

**D4 — the writer batches; readers no longer write schema.** `SearchDatabase::upsert_many` applies the
writer's drained queue in one transaction with cached statements; on a batch error the writer falls
back to per-document upserts so a bad row still names itself in the log. Every connection sets a 5 s
`busy_timeout`. `SearchDatabase::open`/`open_encrypted` initialize/create schema only for a new,
incompatible or invalid cache; a healthy open applies only connection-local pragmas
(`synchronous`, `foreign_keys`, `temp_store`) and takes no write lock. A failed validation rebuilds
the disposable cache once.

### B. Live status-bar readout

**D5 — indexing shows where `Saved` shows.** `status_bar_readout_label(save_state, indexing)` returns
`Indexing files {indexed}/{total}` (translated as `Индексация файлов {indexed}/{total}` in Russian)
in the save/indexing readout slot while `search.indexing` is `Some`. An urgent save state (anything
other than `Clean`, e.g. `Unsaved`, `Saving…`, `Conflict`, `Save failed`, `Missing on disk`) still
wins, so long indexing never hides save feedback. With no document the slot shows indexing instead of
`Ready`; after `IndexFinished` it returns to the save label. `IndexProgress` events repaint the window
through the existing event pump. The completion notice stays a notice.

### C. Derived cache lifecycle

**D6 — forgetting a vault frees its derived cache in the background, safely.**
`inkvault_core::vault::remove_vault_cache(root)` computes the cache directory from the canonical vault
path (falling back to the remembered path when the source is already gone), validates that it is the
exact `vaults/<key>` directory under InkVault's cache root, refuses a symlinked/non-directory target,
measures its size, acquires an exclusive lock on `vault.lock` if present and returns
`VaultCacheCleanup::Busy` without deleting when any live instance holds it. While the lock is held it
renames the directory to a hidden sibling tombstone (or removes it directly if rename is unsupported),
drops the lock, then removes the tombstone. `LandingWindow::remove_recent_vault` spawns this on the
`inkvault-vault-cache-cleanup` thread after forgetting the path in settings. The source vault directory
is never opened for writing; encrypted derived caches under the same namespace are removed with it.

## Alternatives considered

- **Throttle the watcher or debounce reconciles** — hides the quadratic scan instead of fixing it; any
  single reconcile still freezes and the tree lookups remain O(N).
- **Keep per-document SQLite transactions and raise the busy timeout** — removes lock errors but leaves
  the dominant commit cost for 54k notes.
- **Skip the audit and always rebuild the index on startup** — slower and discards the existing cache;
  audit-first reuses it when metadata matches.
- **Delete the whole cache directory without a lock check** — risks corrupting or deleting the cache of
  a vault open in another window; the instance lock is the existing ownership mechanism.
- **Delete the cache only on app exit** — does not answer the reader's space/privacy expectation when a
  vault is removed, and leaves forgotten data until a later launch.

## Consequences

- First opening of a huge vault still has to scan the filesystem in bootstrap (before the workspace
  window paints) and build the first index if it is empty; that work is linear, stays on its worker
  thread, and reports live progress. A previously indexed, unchanged vault skips body reads on open.
- The audit itself reads committed metadata rows for every note (~54k rows), which is far cheaper than
  741 MB of file I/O and FTS writes.
- Removing a vault that is still open in a window forgets it from the list but leaves its cache until
  it is closed and removed again; the cleanup logs that it skipped a busy cache.
- Two colon-named notes in the measurement vault still fail logical-path validation during indexing and
  health repair; this iteration does not widen path validation and records it as a separate defect.
- Source-audit guard coverage is updated for the restored status readout and extended for the cache
  cleanup and indexed lookups.
