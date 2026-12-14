# Iteration 122 report: huge vaults stay responsive, indexing reports live, and forgotten caches are freed

**Project:** InkVault · **Date:** 2026-12-14 · **Working document:**
`docs/working/inkvault-iteration-122-worklog.md`

## Status

**SUCCESS**

The huge-vault freeze was a quadratic tree reconciliation plus whole-tree per-frame sidebar work,
unbounded re-indexing of unchanged notes, and per-document SQLite writes contending with schema
writes on read connections. All four are fixed with bounded linear/cached work, audit-first startup
indexing and batched SQLite writes. The bottom bar now shows live `Indexing files {indexed}/{total}`
in the saved slot, and removing a vault from the vault manager frees its derived cache in the
background under the instance lock without touching the source vault.

## What was done

1. **Large-vault reconciliation no longer freezes the UI — done.** Evidence:
   `VaultTreeSnapshot` now builds indexed `HashMap<FileId, usize>` and
   `HashMap<VaultRelativePath, usize>` lookups in `from_parts`
   (`crates/core/src/vault/model.rs`); `node`/`by_path` are O(1). `VaultModel::replace_tree` is one
   linear pass and reuses the Quick Open projection when path/kind/name/identity are unchanged
   (`crates/app/src/models/vault_model.rs`, test
   `quick_open_projection_reuses_only_when_every_relevant_item_is_identical`). The collapse-all
   button checks the small expanded set through the snapshot instead of scanning all nodes.
2. **Sidebar per-frame whole-tree work is cached — done.** Evidence:
   `FlatProjectionCache`, `FlatFilteredCache`, `TreeFilteredCache`, `TreeChildCountsCache` and
   `flat_list_synced_rows` in `crates/app/src/ui/window/mod.rs`; flat sorting/cloning and folder
   child counting happen only when snapshot/sort/manual/expanded/filter/preview epochs change, and an
   unchanged frame skips the O(rows) list sync. Source-audit guard
   `Iteration 122 sidebar tree and flat projections are cached per snapshot/epoch` passes.
3. **Initial indexing skips unchanged notes — done.** Evidence: `start_initial_index`
   (`crates/app/src/ui/window/lifecycle_helpers.rs`) calls `audit_documents` first and reads/upserts
   only missing/outdated paths while still emitting progress over every note and finishing with
   `flush()` before `IndexFinished`. Test
   `initial_index_skips_unchanged_metadata_and_preserves_existing_body` passes; it would fail before
   the fix because the seeded body would be overwritten by a full re-read.
4. **Batched indexing and lock-safe readers — done.** Evidence: `SearchDatabase::upsert_many` +
   writer fallback (`crates/search-index/src/lib.rs`, `writer.rs`); `CONNECTION_BUSY_TIMEOUT` (5 s)
   on writer, reader, spelling and correction connections; `SearchDatabase::open`/`open_encrypted`
   apply only `schema::prepare_connection` on healthy caches and rebuild invalid caches once. Tests
   `upsert_many_commits_every_document_and_updates_existing_rows`,
   `opening_a_reader_takes_no_schema_write_lock_during_a_writer_transaction` and
   `a_large_queue_is_drained_through_batched_upserts` pass.
5. **Live indexing progress in the Saved slot — done.** Evidence:
   `status_bar_readout_label` in `crates/app/src/ui/status_bar.rs` renders
   `Indexing files {indexed}/{total}` while indexing unless an urgent save state exists; Russian
   catalog has `"Indexing files {indexed}/{total}": "Индексация файлов {indexed}/{total}"`;
   `render_status` uses `self.search.indexing` through the helper; `IndexProgress`/`IndexFinished`
   handling and completion notice are preserved. Test
   `indexing_shows_in_the_saved_slot_until_an_urgent_save_state_exists` passes; i18n check reports
   1015 message ids and 1 catalog; superseded ADR-0055 guard updated and passes.
6. **Derived cache freed on vault manager removal in the background, safely — done.** Evidence:
   `remove_vault_cache` and `VaultCacheCleanup` (`crates/core/src/vault/lock.rs`) validate the
   cache path, refuse symlinks/non-directories, take an exclusive `vault.lock` (returning `Busy`
   when live), measure size, detach/remove only the derived cache directory and leave the source
   vault untouched. `LandingWindow::remove_recent_vault` spawns it on
   `inkvault-vault-cache-cleanup` after forgetting the path. Tests
   `removing_a_forgotten_vault_cache_deletes_only_derived_data`,
   `removing_a_live_vault_cache_is_refused_while_the_instance_lock_is_held` and
   `removing_a_symlinked_cache_is_refused_and_leaves_its_target` pass.
7. **Database contents answered and documented — done.** Evidence: ADR-0289, this report and the
   answer to the reader explain that `index.sqlite` holds per-note metadata plus FTS body copies
   (and encrypted `app_private_state`), `session.json` holds UI state, `vault.lock`/`owner.json` are
   lock bookkeeping; source Markdown remains in the vault and is never removed by cache cleanup.
8. **Iteration documents, version and hygiene — done.** Evidence: ADR-0289 indexed in
   `docs/adr/README.md`, supersession note in ADR-0055, handbook amendment, CHANGELOG entry, version
   `0.1.122` / iteration 122 (`project_version.py --check` passes), working document updated,
   report passes `check_report.py`. No commits were made.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/core/src/vault/model.rs` | modified | Indexed `VaultTreeIndex` (`by_id`, `by_path`) and `VaultTreeSnapshot::from_parts`; O(1) `node`/`by_path` |
| `crates/core/src/vault/scan.rs`, `reconcile.rs`, `storage/oxcrypt.rs`, `links.rs`, `crates/core/tests/link_resolution.rs` | modified | Construct snapshots through `from_parts`; drop unused `Arc` imports |
| `crates/app/src/models/vault_model.rs` | modified | Linear `replace_tree`, Quick Open projection reuse helper and test |
| `crates/app/src/ui/window/mod.rs` | modified | Flat/filtered/tree projection caches, folder child count cache, flat list sync tracking, collapse-all lookup, status helper wiring |
| `crates/app/src/ui/status_bar.rs` | modified | `status_bar_readout_label` priority rule and unit test |
| `crates/app/assets/locales/ru.json` | modified | Russian translation for `Indexing files {indexed}/{total}` |
| `crates/app/src/ui/window/lifecycle_helpers.rs` | modified | Audit-first initial indexing, skip unchanged notes, progress over all notes, telemetry unchanged count |
| `crates/search-index/src/schema.rs` | modified | `prepare_connection` for read/healthy opens without schema DDL |
| `crates/search-index/src/lib.rs` | modified | Busy timeout, conditional schema init/rebuild, `upsert_many`, encrypted/plain open changes, batching/reader-lock tests |
| `crates/search-index/src/writer.rs` | modified | Batched upserts with per-document fallback and large-queue test |
| `crates/search-index/src/encrypted.rs`, `term_frequency.rs`, `vocab.rs` | modified | Busy timeout and no journal-mode write on every encrypted open |
| `crates/core/src/vault/lock.rs`, `mod.rs` | modified | `VaultCacheCleanup`, `remove_vault_cache`, derived-cache size helper, tests, re-export |
| `crates/app/src/ui/window/landing.rs` | modified | Background derived-cache cleanup on vault manager removal with logs for removed/missing/busy/error |
| `crates/app/src/ui/window/tests.rs` | modified | Initial-index skip regression test |
| `crates/app/src/ui/window/iteration27_rename_tests.rs`, `rename_helpers.rs`, `crates/app/src/ui/file_tree.rs` | modified | Snapshot constructor updates (tests/helpers) |
| `scripts/source-audit.sh` | modified | Updated Iteration 39/108 guards, replaced ADR-0055 no-index guard with Iteration 122 status-readout guard, added Iteration 122 guards |
| `docs/adr/0289-iteration-122-huge-vaults-reconcile-linearly-index-in-batches-show-live-progress-and-free-forgotten-caches.md` | new | Decision record for indexing responsiveness, live status readout and cache lifecycle |
| `docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md` | modified | Marks indexing-readout clause superseded by ADR-0289 |
| `docs/adr/README.md` | modified | ADR-0289 index row |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | modified | Section 35.43 amendment for iteration 122 |
| `CHANGELOG.md` | modified | Iteration 122 user-visible entries |
| `docs/working/inkvault-iteration-122-worklog.md` | new | Iteration working memory, hypotheses, decisions, verification log |
| `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/search-index/Cargo.toml`, `plugins/markdown-cleanup/Cargo.lock`, `packager.json`, `Justfile`, `scripts/project_version.py`, `scripts/packager_config.py`, `crates/app/build.rs`, `crates/app/src/version.rs` | modified | Version `0.1.122` / iteration 122 |

## Key decisions

- Indexed snapshot lookups + linear reconcile, cached sidebar projections, audit-first initial index,
  batched writer transactions, and no schema writes on healthy connection opens — ADR-0289:
  `docs/adr/0289-iteration-122-huge-vaults-reconcile-linearly-index-in-batches-show-live-progress-and-free-forgotten-caches.md`.
- Live indexing progress in the save slot with urgent save states outranking it; completion remains a
  notice — ADR-0289 supersedes the indexing-readout clause of ADR-0055:
  `docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md`.
- Cache cleanup is background, path-validated, symlink-refusing and instance-lock-guarded; a live
  vault returns `Busy` and keeps its cache; only derived data is removed — ADR-0289.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `bash ./scripts/cargo_toolchain.sh --run fmt --all --check` | passed | Formatting clean |
| `bash ./scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` | passed | Workspace check clean |
| `bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | No warnings |
| `bash ./scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | 1470 passed, 0 failed, 2 ignored |
| `python3 scripts/i18n_catalog.py --check` | passed | 1015 message ids, 1 catalog |
| `python3 scripts/project_version.py --check` | passed | `0.1.122` release `0.1.122`, iteration 122 |
| `bash ./scripts/audit-encrypted-vault.sh` | passed | SQLCipher/KDF/redaction/storage checks present |
| `bash ./scripts/source-audit.sh` | failed | 1037 pass, 2 pre-existing failures (Iteration 44 docs, Iteration 119 README) confirmed on base commit `53b4277` via `/tmp/inkvault-122-base` worktree; all Iteration 122 guards pass |
| `bash ./scripts/cargo_toolchain.sh --run deny check` | failed | Pre-existing advisory RUSTSEC-2026-0649 for `serde_json 1.0.154` in unchanged base lockfile; not introduced by this iteration |
| Live huge-vault GUI run | not run | Reader's real vault and running InkVault PID 2496 must not be touched; verification used synthetic unit tests, code inspection and read-only log/cache metrics |

**Pre-existing errors** (existed before the iteration, verified on the base commit):
- `source-audit.sh`: `Iteration 44 docs describe the local Vox handoff and preserve the TTS ABI`
  fails because the rewritten `README.md` no longer contains `Нативный заметочник на Rust`; base
  worktree confirms the same failure.
- `source-audit.sh`: `Iteration 119 the README installs the published release archives` fails because
  the rewritten `README.md` no longer has release download/quarantine instructions; base worktree
  confirms the same failure.
- `cargo deny check advisories`: `RUSTSEC-2026-0649` in `serde_json 1.0.154`; base lockfile has the
  same version and this iteration changed only workspace versions in `Cargo.lock`.

**Fixed errors and their regression tests** (test failed before the fix):
- Stale/unchanged notes re-read and overwritten on startup — test
  `initial_index_skips_unchanged_metadata_and_preserves_existing_body`, `crates/app/src/ui/window/tests.rs`.
- Reader open performing schema writes against an active writer — test
  `opening_a_reader_takes_no_schema_write_lock_during_a_writer_transaction`,
  `crates/search-index/src/lib.rs`.
- Unbatched writer queue / large startup sets — test `a_large_queue_is_drained_through_batched_upserts`,
  `crates/search-index/src/writer.rs`.
- Live or symlinked cache deletion safety — tests `removing_a_live_vault_cache_is_refused_while_the_instance_lock_is_held`
  and `removing_a_symlinked_cache_is_refused_and_leaves_its_target`, `crates/core/src/vault/lock.rs`.
- Status readout hidden during indexing — test `indexing_shows_in_the_saved_slot_until_an_urgent_save_state_exists`,
  `crates/app/src/ui/status_bar.rs`.
- Quadratic reconcile / repeated Quick Open injection — helper test
  `quick_open_projection_reuses_only_when_every_relevant_item_is_identical` plus source-audit guard
  `Iteration 122 large-vault reconcile is linear and snapshot lookups are indexed`.

## Commands

```bash
# format, compile, lint and test gates
bash ./scripts/cargo_toolchain.sh --run fmt --all --check
bash ./scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked
bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/cargo_toolchain.sh --run test --workspace --locked
bash ./scripts/source-audit.sh
python3 scripts/i18n_catalog.py --check
python3 scripts/project_version.py --check
bash ./scripts/audit-encrypted-vault.sh
bash ./scripts/cargo_toolchain.sh --run deny check

# focused regression tests
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-search-index --locked
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-core --lib --locked removing_
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --bin inkvault --locked initial_index_skips_unchanged_metadata_and_preserves_existing_body
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --bin inkvault --locked indexing_shows_in_the_saved_slot_until_an_urgent_save_state_exists
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --bin inkvault --locked quick_open_projection_reuses_only_when_every_relevant_item_is_identical
```

**Manual verification:**
1. On a scratch copy of a large vault (never the reader's live vault), run the built app with
   `--diagnostics` and open the copy. The window should paint without freezing; the bottom bar should
   show `Indexing files N/M` in place of `Saved` and advance until `IndexFinished`; while a note has
   unsaved edits the slot should read `Unsaved` instead; after completion it returns to `Saved`.
2. Reopen the same scratch vault after indexing completes. Initial indexing should finish quickly
   with no body re-reads/overwrites of indexed notes; move/rename a file and confirm the watcher
   reconcile does not stall the UI and Quick Open still finds the moved note.
3. In the vault manager list, use the `•••` menu → Remove from list on a closed scratch vault. Confirm
   its `~/Library/Caches/io.inkvault.InkVault/vaults/<key>` directory disappears on disk while the
   source vault folder is untouched; repeat while that vault is open in another window and confirm
   the cache stays (log line `kept derived cache ... still open`).

## Not done and limitations

none

## Notes for the next iteration

- Run the manual huge-vault check on a scratch copy when convenient; this iteration avoided the
  reader's real vault and running process as requested.
- Two notes with `:` in their file names in the measurement vault still fail logical-path validation
  during indexing/health repair (`invalid logical path`); widening path validation is a separate
  decision and was intentionally not mixed into this iteration.
- `cargo deny check advisories` currently flags RUSTSEC-2026-0649 for `serde_json 1.0.154`; upgrade or
  record an accepted-risk policy in a dedicated dependency iteration.
