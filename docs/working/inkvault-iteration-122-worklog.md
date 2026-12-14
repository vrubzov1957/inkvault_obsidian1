# InkVault iteration 122 — a huge vault opens without freezing, reports indexing live, and forgets its derived cache

**Status:** implementation complete · **Version:** `0.1.122` · **Date:** 2026-12-14

## Task

The reader reports that opening a large vault first stutters and then freezes the interface completely.
The measurement vault is read-only:
(54,301 Markdown notes of ~741 MB, 54,397 files, 212 folders, 817 MB on disk). The reader also asks
two database questions:

1. **Large vault responsiveness.** Opening/indexing the large vault must keep the UI responsive.
   Initial indexing must stay on its own thread and must not freeze the interface; the work must
   not be quadratic in node count or repeated every frame.
2. **Live indexing progress in the bottom bar.** Show live `Indexing files {indexed}/{total}` in the
   status bar at the exact place where `Saved` is rendered now (the save/indexing readout), with a
   Russian translation and updates while indexing runs. This overrides the older ADR-0055 rule that
   the bottom bar carries no indexing readout.
3. **What the vault database stores.** Answer in the report and to the reader: the SQLite cache is a
   derived cache, not a copy of the vault's source: it stores per-note metadata and the extracted
   plain text body for FTS5 (`index.sqlite`), plus per-vault session/UI state (`session.json` or, for
   encrypted vaults, `app_private_state` inside the encrypted cache). The source Markdown files stay
   in the vault and are never deleted by cache cleanup.
4. **Vault manager removal frees derived data in the background.** Removing a vault from the list
   through the vault manager must also schedule a safe background cleanup of that vault's derived
   cache directory (index, WAL/SHM, session, owner record, encrypted derived cache). It must not
   touch the source vault directory, must not delete cache of a vault currently open in any window
   (live lock held), and must not block the UI thread.
5. **Iteration discipline.** Working document, ADR, changelog entry, tests, native gates and
   iteration report per the `iterative-development` skill. No commits; do not touch the reader's
   running InkVault process or its vault data.

### Acceptance criteria

| # | Criterion | Initial state |
|---|---|---|
| 1 | Reconcile `VaultModel::replace_tree` is linear in tree size, not O(N²). `VaultTreeSnapshot::node`/`by_path` are indexed O(1). A regression test covers snapshot identity remap on a large tree. | `replace_tree` calls linear `tree.by_path` for every old node; snapshot lookups scan linearly |
| 2 | Per-frame tree/flat sidebar rendering does not clone/sort the whole tree or recount all nodes every frame. Flat projection and folder child counts are cached by tree/sort/manual epochs; regression tests cover cache invalidation. | `render_flat_files` clones and sorts all 54k nodes every frame; `render_tree` recounts all nodes every frame |
| 3 | Initial index startup skips notes already indexed with matching metadata (mtime/size) instead of reading/re-upserting every note; quiet open of an unchanged large vault is fast. | `start_initial_index` reads and upserts all 54,301 files every open |
| 4 | Index writer applies queued upserts in batch transactions; SQLite connections use a busy timeout and read connections do not re-run schema writes. `database is locked` errors from concurrent reader/writer schema initialization disappear. | One SQLite transaction per document; schema `CREATE/PRAGMA` executed on every open; no busy timeout |
| 5 | Status bar shows `Indexing files {indexed}/{total}` in the save readout slot during indexing (translated in RU), urgent save states still win; `IndexProgress` updates repaint the bar; `IndexFinished` clears it. Source-audit guard replaced and tests added. | `search.indexing` stored but never rendered; ADR-0055 guard explicitly forbids it |
| 6 | `remove_vault_cache` in core validates the cache dir, takes the vault's instance lock exclusively or returns `Busy`, removes only the derived cache directory, never the source vault. Vault manager `remove_recent_vault` spawns the cleanup in a background thread; tests cover removal, busy refusal, missing cache, symlink refusal, source intact. | `remove_recent_vault` only edits settings; cache stays on disk (e.g. 1.28 GB for the measurement vault) |
| 7 | Docs/version: ADR recorded (supersedes ADR-0055 indexing-readout clause and documents cache lifecycle), CHANGELOG entry, memory, iteration report passes `check_report.py`. | Not started |

## Initial repository state

- Branch `main`, base commit `53b4277` (`feat(about+packaging): expand build info with date and included modules`).
- Working tree clean at start; iteration 121 was committed earlier (`21713c2`), later reworked into `53b4277`.
- Version in manifests: `0.1.121` / iteration 121.
- Read-only evidence from the measurement vault and cache (no files touched):
  - source vault: 54,301 `.md`, 54,397 files, 817 MB disk;
  - `~/Library/Caches/io.inkvault.InkVault/vaults/0d2aacdbd5182d95ffa5b12d/index.sqlite` = 1,285,308,416 bytes,
    54,299 `files` rows and 54,299 `notes_fts` rows;
  - other cache dirs also hold session/index/lock/owner files; a forgotten vault would leave its cache
    directory behind forever;
  - log `~/Library/Application Support/io.inkvault.InkVault/logs/inkvault.log.2026-12-14` has 8,384
    `SQLite error: database is locked` upsert failures and repeated health-repair entries for unreadable
    logical paths containing `:` (a separate path-validation issue, out of scope here).
- Running InkVault PID 2496 was not touched; all experiments are tests on temporary directories.

## Code map

| File | Responsibility | Planned change |
|---|---|---|
| `crates/core/src/vault/model.rs` | `VaultTreeSnapshot`, node model | Add indexed lookup maps (id/path) with `from_parts` constructor; O(1) `node`/`by_path` |
| `crates/core/src/vault/scan.rs`, `reconcile.rs`, `storage/oxcrypt.rs`, tests | Snapshot producers | Use constructor |
| `crates/app/src/models/vault_model.rs` | `VaultModel::replace_tree`, quick-open projection | Linear remap with O(1) lookups; reuse quick-open items when unchanged |
| `crates/app/src/ui/file_tree.rs` | Visible/flat projections | Cache-friendly pure helpers already present; add tests as needed |
| `crates/app/src/ui/window/mod.rs` | Sidebar renderers/caches, `render_status`, event handling | Cache flat projection and folder child counts; status bar indexing readout |
| `crates/app/src/ui/status_bar.rs` | Save-state label | Add `status_bar_readout_label(save_state, indexing)` priority rule + tests |
| `crates/app/assets/locales/ru.json` | Russian catalog | Add `Indexing files {indexed}/{total}` translation |
| `crates/app/src/ui/window/lifecycle_helpers.rs` | Initial index thread | Audit first, read/upsert only missing/outdated; progress over all notes |
| `crates/search-index/src/lib.rs`, `schema.rs`, `encrypted.rs`, `term_frequency.rs`, `vocab.rs`, `writer.rs` | SQLite cache, writer queue | Batch `upsert_many`, busy timeout, avoid schema writes on read connections, batch writer path |
| `crates/core/src/vault/lock.rs`, `mod.rs` | Cache dir/key/lock | `remove_vault_cache` safe derived-cache deletion with lock guard + tests |
| `crates/app/src/ui/window/landing.rs` | Vault manager removal | Spawn background cache cleanup after forgetting path |
| `scripts/source-audit.sh` | Static guards | Replace ADR-0055 no-index-readout guard with new status readout guard; add cache cleanup / large-vault guards |
| `docs/adr/0289-...md`, `docs/adr/README.md`, `CHANGELOG.md`, manifests | Docs/version | Record decisions, version 0.1.122, changelog |

## Hypotheses and checks

| # | Hypothesis | Check | Result | Conclusion |
|---|---|---|---|---|
| H1 | Any watcher reconcile of the 54k-node vault freezes for a very long time because `VaultModel::replace_tree` calls linear `tree.by_path` inside a loop over all old nodes (O(N²), ~2.9 billion path comparisons). | Source inspection `crates/app/src/models/vault_model.rs:118-131`; `VaultTreeSnapshot::by_path` is `nodes.iter().find`. | Confirmed in code | Fix with O(1) snapshot index and linear remap map |
| H2 | Flat-files sidebar sorts/clones all 54k nodes and syncs 54k IDs every frame; tree render recounts all 54k folder children every frame; preview/tick code does linear `tree.node(id)` lookups per visible row. | Source inspection `render_flat_files`, `render_tree`, `request_flat_previews`. | Confirmed in code | Cache flat projection/counts; O(1) node lookup removes per-row scans |
| H3 | Opening a previously indexed vault still reads and re-upserts every note because `start_initial_index` does not consult the audit. | `lifecycle_helpers.rs` loops every Markdown node and calls `load_note_from_storage` + `upsert_latest` unconditionally. | Confirmed in code | Audit first; skip notes with matching metadata |
| H4 | `database is locked` errors come from per-document transactions plus every `SearchDatabase::open` executing schema writes with no busy timeout. | `SearchDatabase::open` always calls `schema::initialize`; `vocab::build_correction_snapshot` opens a connection per refresh; no `busy_timeout` anywhere; log shows 8,384 locked upserts. | Confirmed in code/log | Busy timeout; initialize only when schema missing/incompatible; batch upserts |
| H5 | Removing a vault from the vault manager leaves its cache directory intact. | `LandingWindow::remove_recent_vault` only calls `forget_vault` + `save_settings`; cache dirs are named by `vault_key` and never deleted anywhere. | Confirmed in code/cache listing | Add locked `remove_vault_cache` and background call |
| H6 | Two notes with `:` in paths fail validation every audit/repair pass. | Log shows `invalid logical path` for `...UX:UI...md` etc. | Confirmed, separate defect | Record as limitation/next-iteration note; do not widen path validation inside this iteration |

## Work plan

- [x] 1. Create working document (this file) and record initial state/hypotheses.
- [x] 2. Indexed `VaultTreeSnapshot` lookups and linear `VaultModel::replace_tree` + quick-open reuse.
- [x] 3. Sidebar projection caches (flat rows, folder child counts) and remove per-frame O(N) work.
- [x] 4. Search index: busy timeout, conditional schema init, batched `upsert_many`, writer batch path; tests.
- [x] 5. Initial index audit-first skip-unchanged with progress; tests.
- [x] 6. Status bar live indexing readout with RU translation and priority over clean/saved; tests + audit guard.
- [x] 7. Core `remove_vault_cache` safe cleanup with lock/validation/tests; wire background cleanup on vault manager removal.
- [x] 8. Version bump 0.1.122, ADR-0289/README, CHANGELOG entry.
- [x] 9. Native gates: fmt-check, check-compile, clippy, targeted tests, full tests, audit-source, i18n, version checks, encrypted audit/deny where practical.
- [x] 10. Iteration report + `check_report.py`; update memory; final Russian summary.

## Decisions, risks, must-not-break

- **Status bar priority:** while indexing, the save/indexing slot shows `Indexing files {indexed}/{total}`
  unless the active document has an urgent save state (`Unsaved`, `Saving…`, `Conflict`, `Save failed`,
  `Missing on disk`); those still win so editing feedback is never hidden. With no open document the
  slot shows indexing instead of `Ready`. When indexing finishes, `IndexFinished` clears the state and
  the slot returns to the save label. This supersedes ADR-0055's "no index readout" clause; the
  completion notice stays in the notice channel.
- **Cache cleanup safety:** never delete source vault contents; derive cache dir from canonical vault
  path (fallback to given path if the source was already deleted), reject symlink cache dirs, require
  the directory name to equal the expected vault key under the InkVault cache `vaults` root, hold an
  exclusive lock on `vault.lock` while detaching/removing the directory, and return `Busy` without
  deleting if another instance holds it. Encrypted derived cache lives under the same cache dir and is
  removed with it; source encrypted container is untouched.
- **Initial index skip rule:** only skip when audit reports path present in both `files` and FTS and
  stored `(mtime_ns, size_bytes)` equals the tree node's pair. Anything missing/outdated is read and
  upserted as before. Stale index entries remain for the health audit to delete (same as before).
- **Index schema version stays 2:** no schema change; existing 1.28 GB cache remains usable and is
  skipped on next open.
- **Must not break:** reader-visible committed flush ordering (`IndexFinished` after `flush`), encrypted
  cache privacy (SQLCipher path, zeroized keys), vault instance lock semantics, session persistence,
  ADR-0055 right-aligned status readouts and state-not-news rule, i18n catalog checks, source-audit
  guards for other iteration behaviors.

## Open questions

- Should a forgotten vault that is currently open in another window have its cache cleaned later when
  it closes? For now cleanup safely skips with a log; the reader can remove it again after closing.
  Acting on this cautious variant.
- Should the two colon-named notes be made indexable? This is a path-validation rule change beyond
  the requested responsiveness/cache work; left as a limitation and next-iteration note.

## Verification log

| Command | Result | Notes |
|---|---|---|
| `python3 .config/opencode/skills/iterative-development/scripts/repo_recon.py .` | passed | Stack Rust; branch main; tree clean at base `53b4277` |
| Read-only measurement of source vault and cache | passed | 54,301 md / 817 MB; cache 1,285,308,416 bytes, 54,299 rows |
| Log scan `inkvault.log.2026-12-14` | passed | 8,384 `database is locked`, repeated health repair unreadable colon paths |
| `cargo fmt --all --check` | passed | Clean after formatting |
| `cargo check --workspace --all-targets --locked` | passed | Workspace check clean |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | No warnings |
| `cargo test --workspace --locked` | passed | 1470 passed, 0 failed, 2 ignored |
| `python3 scripts/i18n_catalog.py --check` | passed | 1015 message ids, 1 catalog |
| `python3 scripts/project_version.py --check` | passed | `0.1.122`, iteration 122 |
| `bash ./scripts/audit-encrypted-vault.sh` | passed | Encrypted vault audit PASS |
| `bash ./scripts/source-audit.sh` | failed | 1037 pass, 2 pre-existing fails (Iteration 44 README `Нативный заметочник на Rust`, Iteration 119 README release archive links); both reproduced on base worktree `53b4277` (1032/2). All Iteration 122 guards pass |
| `cargo deny check` | failed | Pre-existing advisory RUSTSEC-2026-0649 for `serde_json 1.0.154`; lockfile version unchanged from base |
| `python3 .../scripts/check_report.py docs/iteration_reports/inkvault-iteration-122-report.md` | passed | No errors/warnings |
| Live huge-vault GUI probe | not run | Reader's real vault and running app PID 2496 were not touched; synthetic tests and read-only measurement used |

## Step log

- 2026-12-14: Recon completed; worklog created; hypotheses H1–H6 confirmed in source/log.
- 2026-12-14: Implemented indexed `VaultTreeSnapshot` lookups and constructor updates; linear
  `VaultModel::replace_tree` with Quick Open projection reuse; flat/tree/filtered/count sidebar caches;
  collapse-all O(expanded) lookup.
- 2026-12-14: Implemented search-index busy timeout, conditional schema initialization with one-shot
  rebuild, batched `upsert_many` + writer fallback; audit-first initial indexing that skips unchanged
  metadata while preserving progress and flush ordering.
- 2026-12-14: Implemented live status-bar indexing readout in the Saved slot with urgent save-state
  priority, RU translation, tests and updated ADR-0055 source-audit guard.
- 2026-12-14: Implemented `VaultCacheCleanup`/`remove_vault_cache` with path validation, symlink refusal,
  exclusive instance-lock probe and tombstone removal; wired background cleanup into vault-manager
  removal; added core/app tests and source-audit guards.
- 2026-12-14: Added ADR-0289, ADR index row, ADR-0055 supersession note, handbook 35.43, CHANGELOG entry,
  version `0.1.122` / iteration 122 and report. Gates run; only two pre-existing audit failures and one
  pre-existing deny advisory remain (both verified outside this iteration's changes).
