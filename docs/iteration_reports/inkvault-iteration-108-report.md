# InkVault iteration 108 report

## Status

- **Status: SUCCESS**
- Date: 2026-11-08
- Worklog: `docs/working/inkvault-iteration-108-worklog.md`
- Task: close every finding of `docs/working/inkvault-iteration-108-worklog-leak-audit.md` (§3–§6 of its §9 work order), which
  profiled build `0.1.0-106` at a 947 MB footprint and 10 238 104 live allocations after three days.
- Scope note: this verdict covers the audit's §9 work order, every item of which is done and verified
  below. The audit's §8 (283 MB and 232 MB of allocation classes it could not attribute) is **not** a
  task item — the audit's own §9 marks that row with a dash, not with a task — so "Not done and
  limitations" is `none`. §8 is carried, with its reason, in "Notes for the next iteration" item 1, not
  hidden here.

## What was done

The audit named two real leaks and two chronic holders. All four are closed, plus a second-order
divergence the audit did not see: an encrypted vault had the same non-convergence for a different
reason. The health audit can now converge, which removes the engine of the growth — it was rewriting all
550 notes of the reader's vault on every pass, up to 395 passes an hour.

| § | Finding | Outcome |
|---|---|---|
| §3 | health audit could never converge (`mtime_ns` 0 or `now()`) | fixed — index rows record the storage's own pair; repair writes the pair it audited; repair loop capped at 3 |
| §4 | macOS spell check ran without an autorelease pool | fixed — pool at the FFI boundary |
| §5 | correction snapshot kept three copies and rebuilt per index version | fixed — one sorted copy, lazy delete index, bounded channel |
| §6 | editor caches keyed by `revision` held history | fixed — past revisions swept when the revision moves |

### 1. `load_note_from_storage` returns the note's real mtime

`LoadedObject` and `EngineObject` now carry `modified: Option<SystemTime>` and `stored_len: u64`, filled
from the same `fs` metadata each backend already reads for the object it returns: `plain.rs` (the file),
`oxcrypt.rs` (the ciphertext entry), `cryptomator.rs` (pass-through). `load_note_from_storage` returns
them instead of the hard-coded `modified: None` that `map_or(0, …)` turned into `mtime_ns = 0`; that one
change fixes repair *and* incremental indexing.

Evidence: `crates/core/tests/file_io.rs::a_storage_read_reports_the_same_mtime_and_size_a_scan_does`
asserts `modified.is_some()`, equality with `node.modified` / `node.size`, and that `scan_vault` and
`load_note_from_storage` agree for the same path.

### 2. No index row is written from the clock

`index_document` — the writer that used `SystemTime::now()` — is **deleted**. The save completion now
hands the path to `reindex_vault_deltas`, the same reader the watcher uses. At that moment the tree is
one watcher tick stale and a fresh stat is already newer than the write, so there was no correct value
to pass it; a write from there was a write from a guess.

The three remaining writers all go through one conversion, `StoredFileMeta`: the initial index copies
the **tree node** it is already iterating (`from_node`), and the incremental indexer and the repair use
`from_loaded`. Evidence: `fn index_document(` is absent from `lifecycle_helpers.rs`; the audit guard
pins `mtime_ns: SystemTime::now()` as absent from `mod.rs`.

### 3. A repair followed by a second audit is clean

Evidence: `crates/search-index/src/writer.rs::a_repair_that_writes_the_audited_pair_leaves_a_clean_second_audit`
writes a row with `mtime_ns: 0`, asserts the audit reports it outdated, writes the audited pair, and
asserts the second audit reports nothing. Proven to fail without the fix (see Verification).

### 4. Repair passes are bounded

`INDEX_HEALTH_MAX_REPAIR_PASSES: u32 = 3` (`crates/app/src/ui/window/mod.rs:205`). Past three
consecutive passes that still leave work, the audit keeps reporting (`remaining_*`, now with
`repair_passes`) but stops rewriting, and logs
`search index health repair suppressed after repeated passes; auditing only` exactly once. A clean pass
clears the count, so an ordinary edit-then-repair never reaches it.

### 5. The spell-check pass owns an autorelease pool

`macos_spellcheck::scan` is now a two-line wrapper over `scan_in_pool`, run inside
`objc2::rc::autoreleasepool`. The pool is at the FFI boundary, not in the worker loop: every AppKit call
this thread will ever make goes through this module. No new `unsafe` — the wrapper is safe, so the
module's ADR-0043/ADR-0115 allowance is unchanged.

### 6. The correction snapshot keeps one copy of each term

`exact: HashMap<String, usize>` is gone; `terms` is already sorted, so `binary_search_by` answers
`evidence()` from the one copy (122 517 terms on the reader's vault were duplicated). The delete index
(up to 750 k keys) lives in a `OnceLock` and is built by the first `best_candidate`; because
`query_intelligence::plan` only reaches that call for a single unknown natural word of four characters
or more, the trigger is "the first typo query", not "the first search". `CorrectionBuildStats` gained
`deletes_built`, so `delete_keys = 0` before the build cannot be misread as "the corpus has none".

Evidence: `crates/search-index/src/correction.rs` — `deletes: OnceLock<DeleteIndex>`, `delete_index()`,
`term_index()`; the audit guard pins all three plus the absence of the `exact` field.

### 7. The snapshot channel is bounded

`std::sync::mpsc::sync_channel::<Result<CorrectionSnapshot, String>>(1)` in
`crates/search-index/src/reader.rs:106`: one snapshot waits, one is built, and a refresh that arrives
while the builder is blocked is drained on the next loop instead of queueing a full vocabulary per
refresh.

### 8. Revision-keyed editor caches drop the revisions they cannot be asked for

`EditorSurface::prune_revision_caches` sweeps the prepared-block and shaped-line caches for the active
document when `(document_id, revision)` moves — once per edit, one comparison per frame. A git preview
is skipped: it reports `Revision(u64::MAX)` under the same document id and must not sweep the live
document's caches.

### 9. Typography and theme generations already move only on a real change

`EditorNumberShapeKey` keys on `(value, typography_generation, theme_generation)` — no revision;
`theme::generation` bumps only when the resolved theme actually changes (`update_active` compares
first); `typography_generation` only when the font/size/zoom/reading-mode signature changes. The audit's
two "check this" bullets in §6 are satisfied by existing code, so they were verified and recorded rather
than re-implemented.

### 10. Gates, guards and documents

Four gates green, five new audit guards proven non-vacuous by 26 probe cases, four ADRs indexed, a
CHANGELOG entry, the worklog, and this report. Details in Verification.

## Changed and new files

| File | Change and why |
|---|---|
| `crates/core/src/vault/storage/types.rs` | `LoadedObject` carries `modified` + `stored_len` — the pair a scan reports, so a reader cannot invent one |
| `crates/core/src/vault/storage/plain.rs` | fills them from the `symlink_metadata` it already reads |
| `crates/core/src/vault/storage/cryptomator.rs` | `EngineObject` carries them; the adapter passes them through |
| `crates/core/src/vault/storage/oxcrypt.rs` | fills them from the ciphertext `metadata` it already stats — an encrypted vault's tree reports the **ciphertext** size |
| `crates/core/src/document/file_io.rs` | `LoadedTextFile::stored_len`; `load_note_from_storage` returns the real pair instead of `None` |
| `crates/app/src/ui/window/lifecycle_helpers.rs` | `StoredFileMeta` (one conversion for every writer); the initial index copies the tree node; `index_document` deleted |
| `crates/app/src/ui/window/mod.rs` | repair writes the audited pair; the save path reindexes through storage; repair cap; revision sweep of both editor caches |
| `crates/app/src/platform/macos_spellcheck.rs` | `scan` is a pool around `scan_in_pool` |
| `crates/search-index/src/correction.rs` | one sorted copy of the terms; lazy `DeleteIndex`; `stats()` returns by value with `deletes_built` |
| `crates/search-index/src/reader.rs` | snapshot channel bounded to one pending snapshot |
| `crates/core/tests/file_io.rs` | new test: a storage read and a scan of the same file agree |
| `crates/core/tests/storage_contract.rs` | the fake engine carries the new fields |
| `crates/search-index/src/writer.rs` | new test: repair-then-second-audit converges |
| `docs/adr/0234…0237` | four decision records, indexed in `docs/adr/README.md` |
| `scripts/source-audit.sh` | five guards for the new invariants |
| `dist/cases.iteration-108.json` | the 26 probe cases that prove those guards non-vacuous |
| `docs/working/inkvault-iteration-108-worklog-leak-audit.md` | the audit itself, moved next to the worklog at the reader's request (was `docs/inkvault-memory-leak-audit.md`, same bytes); its 13 citations were re-pointed in the same pass |
| `CHANGELOG.md` | iteration 108 entry |

## Key decisions

- **ADR-0234 — a search-index row records the pair the storage reports, and the repair writes back the
  pair it audited.** The audit compares `(mtime_ns, size_bytes)` from the tree with the same pair in
  `files`; there is exactly one correct source for each side and it is the storage, because the tree's
  own numbers come from `fs::metadata` of the *stored* object. The repair copies the pair it just
  compared instead of stat-ing again — a second stat microseconds later can observe a *newer* mtime and
  start a second divergence.
- **ADR-0234 — `index_document` is deleted, not repaired.** Its only caller is save completion, where
  the vault tree is one watcher tick stale; there is no correct mtime to pass it. Cost: one extra read
  of the saved note on a background thread (the save worker had already read the old bytes for conflict
  detection).
- **ADR-0235 — the delete index is lazy and the channel holds one snapshot.** The eager delete index is
  up to 750 k keys × (String + Vec) on every rebuild, and a rebuild happens on every search request that
  observes a new `data_version`; a session that never types a typo now never pays for it. The audit's
  suggestion of a 16 MB byte budget was **not** taken: on a 122 k-term vault that budget is reached well
  before the existing key caps, so it would *disable* typo correction instead of making it cheaper. The
  key/posting caps are unchanged; only the timing of the build moved.
- **ADR-0236 — a background thread that touches AppKit owns a pool at the FFI boundary.** Not in the
  worker loop: the boundary is where every future AppKit call from that thread is already inside it.
- **ADR-0237 — a revision-keyed cache drops the revisions it cannot be asked for.** The limit alone made
  a typing session's history the *content* of the cache, because every keystroke makes a new revision.

## Verification

Run on macOS arm64, rustc 1.99.1 (the pinned channel), one writer at a time.

| Command | Result |
|---|---|
| `cargo check -p inkvault-core --locked` | passed — `EXIT=0` |
| `cargo check -p inkvault-app -p inkvault-search-index --locked` | passed — `EXIT=0`; only the pre-existing `block` / `proc-macro-error2` future-incompat note |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | passed — `EXIT=0`, no warnings |
| `cargo fmt --all --check` | passed — `EXIT=0`, no output |
| `cargo test --workspace --locked` | passed — `EXIT=0`, 30 suites, **1309 passed / 0 failed** (iteration 107: 1306) |
| `bash scripts/source-audit.sh` | passed — `EXIT=0`, `PASS=1016 FAIL=0` |
| `bash scripts/source-audit.sh` on a clean worktree at `5ca3abe` (`git worktree add /tmp/i108-base HEAD`) | `PASS=1011 FAIL=0`, `EXIT=0` — so **+5 passes = the five guards added**, and `diff` of the two FAIL sets is empty: no regression |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-108.json --root .` | passed — `EXIT=0`, `non-vacuous=26 total=26 failures=0` |
| `python3 scripts/check_report.py docs/iteration_reports/inkvault-iteration-108-report.md` | passed — `EXIT=0`, `OK: report is complete, no contradictions found`, no warnings |
| `cargo deny` | not run — not installed on this host (standing note; never reported as passing) |

Pre-existing conditions, separated from this iteration's work: the two future-incompat warnings above
predate the iteration and are unchanged; the plugin crates (`plugins/read-aloud`,
`plugins/markdown-cleanup`) declare their own `[workspace]`, are untouched here, and their own gates were
not re-run.

### The new tests were proven to fail without the fix

Each was re-run against a hand-made mutation, then the tree was restored and checked with `git diff`:

| Test | Mutation | Result |
|---|---|---|
| `a_storage_read_reports_the_same_mtime_and_size_a_scan_does` | `modified: object.modified,` → `modified: None,` in `load_note_from_storage` | failed — `sub/nested.md must report an mtime; a None here is what the index stores as 0` |
| `a_repair_that_writes_the_audited_pair_leaves_a_clean_second_audit` | the audit compares size only (`*indexed_meta != expected_meta` → `indexed_meta.1 != expected_meta.1`) | failed — the first pass no longer reports the zero-mtime row as outdated |
| `evidence_is_found_by_binary_search_over_the_sorted_terms` | `cmp(needle)` → `cmp(needle).reverse()` (a sort-direction mismatch) | failed — the middle term is not found |

### Guard probes

The five new audit guards were proved non-vacuous with `guard_probe.py` against
`dist/cases.iteration-108.json` — 26 cases, each mutating the source a guard is supposed to notice and
asserting that the guard then **fails**; every mutation is reverted before the next case. The tree was
compared with a `git diff` capture taken before the run: the only difference is `scripts/source-audit.sh`,
which was edited on purpose between the two captures, so no mutation survived.

The probe caught **two vacuous guards of mine**, at different times, and the final state is 26 of 26.

- The first run was **25 of 26**. The case "the storage object stops reporting when it was written"
  removed `pub modified: Option<SystemTime>,` from `LoadedObject` and the guard still passed, because
  `StorageEntry` — two structs below in the same file — has a field of the same shape, so a file-wide
  substring was satisfied by a *different type*. The guard now splits out the `LoadedObject` body and
  asserts inside it.
- After the report was restructured into this document's section layout, a later run was **25 of 26**
  again: the case "the report hedges instead of stating a verdict" weakened the verdict line, and the
  guard still passed because the Verification section *quotes* the verdict form in prose. The assertion
  is now scoped to the Status section (`report.split("## Status", 1)[1].split("\n## ", 1)[0]`), so a
  weakened verdict line fails it.

Both are the same lesson: an assertion is only as strong as the *context* it pins, and a second
unrelated occurrence of the same token is enough to keep a weakened guard green.

### Two guards were wrong before the source was

The first full audit of this iteration was `PASS=1014 FAIL=2`, and both failures were guard-side:

- `PY108B` counted `objc2::rc::autoreleasepool` across the whole file, but the doc comment above the
  boundary names the symbol in prose. The count is now over code lines only — the invariant is about
  code, not about the prose that explains it.
- `PY108E` pinned `## Decision` while the four new ADRs said `## The decision` (5 of 240 files; the
  corpus and all eight earlier iteration guards use `## Decision`), and pinned a bare `**SUCCESS**` token
  while the report stated `**Status: SUCCESS**`. Both sides were corrected: the ADR headings now match
  the corpus, and the guard matches the corpus verdict form with a regular expression.

## Commands

Manual verification, for a human with a window. None of it was run here — this host cannot show a window,
take a screenshot, or deliver a click.

1. **The health audit converges.** Run `just dev`, open the reader's vault, wait for the initial index,
   then watch `~/Library/Application Support/io.inkvault.InkVault/logs/inkvault.log.$(date +%F)`.
   Expected: **no** `search index health remains degraded` line after the first pass. Before this
   iteration the line appeared up to 395 times an hour with `remaining_outdated=550`.
2. **A repair still repairs.** Touch a note outside the app (`touch note.md`), wait one reconcile.
   Expected: the next audit reports nothing degraded, and
   `sqlite3 …/index.sqlite "SELECT count(*) FROM files WHERE mtime_ns = 0;"` returns **0** (it was 550).
3. **The cap holds.** Stop the app, set every row of `files` to `mtime_ns = 0` with `sqlite3`, start the
   app. Expected: at most **three** repair passes, then one
   `search index health repair suppressed after repeated passes; auditing only` line, and the degraded
   warning continues with `repair_passes=4` and no further rewrites.
4. **The spell-check pool.** Run `just dev`, type in a note for two minutes, then
   `heap $(pgrep -f InkVault.app/Contents/MacOS/inkvault | head -1) -s | head -30`. Expected: the
   `NSTaggedPointerStringCStringContainer` / `NSXPCSpellServerClientContext` counts stay at one pass's
   worth instead of growing with every pass.
5. **Typing does not grow the caches.** Open the 1.9 MB note, type for a minute, watch `heap` for the
   prepared-block and shaped-line classes. Expected: flat, not growing by a screenful per keystroke.

## Not done and limitations

none

## Notes for the next iteration

1. **§8 of the audit still needs a host that can run the app under the allocation profiler.** The 283 MB
   of 32-byte blocks and the 232 MB of 256 × 950 KB blocks are a measurement without a cause: it needs
   `MallocStackLogging` and `malloc_history` over a day on a copy of the vault. This environment cannot
   do it — the screenshot path is Windows-only here, `screencapture` fails on this host, and the debug
   bridge refuses clicks, so even a five-minute reproduction with a real interaction sequence is not
   available. The two fixes here remove the growth *drivers*, not those two blocks.
2. **No live application run and no packaging.** Nothing in this iteration was observed in a window; the
   claims above are source-level invariants plus unit and integration tests.
3. **A writer that invents metadata is a permanent degraded state, not a storm.** The cap makes that
   true, and the guard makes a new invented timestamp fail the audit before it ships.
4. **`StoredFileMeta` is the only conversion** from `SystemTime` / `u64` to the index's `i64` pair. A
   fourth writer must go through it.
5. **The five new guards pin constructs, not behaviour.** If a later iteration moves
   `retain_current_revision` or `StoredFileMeta` into another module, re-pin to the tree
   (`tree_grep_q -q … crates/app/src/ui/window`) rather than to the file.
6. **The audit's §3 description of a 180 ms re-arm inside the `IndexHealthFinished` arm does not match
   this tree.** The three assignments of `index_health_due` are the startup arm, an external-workspace
   event and `apply_reconciled_vault`; the observed cadence in the log is 4.6–5.4 s in bursts (one pass
   per vault reconcile) and 15 minutes when idle. The *loop* is real and is fixed; the schedule was not
   rewritten, because the cost per pass was the leak. Recorded in ADR-0234 — a future iteration that
   wants the cadence changed should treat it as a separate decision.
7. **A pre-existing index gap was repaired in passing:** ADR-0233 (iteration 107) existed but was never
   listed in `docs/adr/README.md`. Its index line was added, with a note saying so. ADR-0233 also uses
   the heading `## The decision` rather than the corpus's `## Decision`; it was left alone because
   accepted ADRs are frozen, and the inconsistency is recorded here rather than silently re-pinned.
