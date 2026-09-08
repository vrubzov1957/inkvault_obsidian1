# InkVault — Iteration 27 report

**Date:** 2026-09-08  
**Status:** PARTIAL

## Why PARTIAL

The requested implementation is present in the repository, but this artifact environment has no `cargo`, `rustc` or `rustfmt`, and it is not a macOS/GPUI runtime. Therefore the native Rust compile/clippy/test gates and GUI manual verification cannot honestly be marked passed. The available source audit, standalone SQLite FTS5 smoke and standalone Git CLI rename/history smoke were run. Smart Search's required 50k/100k/200k stress/evaluation gates and the `symspell`-vs-local correction resource comparison also require a Rust-capable target host and remain not-run.

The supplied Iteration-26 baseline already fails one source-audit assertion for the absent Iteration-23 manual packaging workflow; Iteration 27 retains that same inherited failure and introduces no additional source-audit failure.

## Inputs and authority used

- **Primary baseline:** `obs_v26.zip`.
- **Search-specific research / decision basis:** supplied `inkvault-smart-search-research-v2.md`, copied byte-for-byte to `docs/architecture/inkvault-smart-search-research-v2.md`.
- **Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus existing ADR/research documents in the baseline.
- **Visual reference only:** supplied `obs_v26_screen.png`.
- Existing Git architecture remains authoritative: serialized **system Git CLI**, not libgit2/git2.

Primary upstream behavior rechecked for the implementation: `git mv`, path-limited `git commit --only`, `git log --follow --find-renames --find-copies`, and SQLite FTS5 prefix/`fts5vocab` behavior. References: <https://git-scm.com/docs/git-mv>, <https://git-scm.com/docs/git-commit>, <https://git-scm.com/docs/git-log>, <https://www.sqlite.org/fts5.html>.

## What was done

### 1. Rename lifecycle bug and long inline tree rename

- Found the post-rename lockout root cause: an app-known rename could be followed by a watcher snapshot that reported `Deleted(old) + Created(new)`. The external-delta path then marked the open document as missing before the later stable rename identity was applied. The missing save state survived path remapping, which explains why opening/renaming that note stopped working until restart.
- Added a narrow reconciliation helper that preserves the known rename identity and reinterprets the watcher delete/create echo as a stable rename **before** external missing/conflict handling.
- Added expected-self-rename state in the workspace, including a reverse allowance only for the Git rollback path. This avoids blanket watcher suppression and preserves real external changes.
- Added a core regression test for the watcher delete/create echo → stable rename transition.
- Tree inline rename now measures the shaped filename/caret position and horizontally offsets only the clipped rename text surface so the caret remains visible in long names. Existing hit testing and the rest of tree geometry remain unchanged.
- Added a unit test for the rename viewport offset calculation.

### 2. Git-aware rename decision and rename-following history

- For ordinary-vault regular files, when Git is Ready, rename now performs an async `HasHistory` preflight **before filesystem mutation**. This ordering is deliberate: a history-preserving action must still have the old path available to `git mv`.
- If no history exists, ordinary rename continues directly.
- If history exists, a centered host-owned modal offers:
  - Cancel;
  - Rename without Git history — normal filesystem rename, no Git operation;
  - Rename with Git — serialized Git rename path.
- History-preserving rename uses `git mv -- old new`, then `git commit --only ... -- old new`. This keeps unrelated staged changes staged and creates a focused rename commit.
- If the target file itself has uncommitted changes, the history-preserving path refuses to absorb them silently and asks the user to commit/discard first or choose the plain rename path.
- Commit failure performs a best-effort reverse `git mv`; the subsequent reconcile accepts both the forward and rollback watcher echoes.
- Git history now explicitly enables rename/copy detection and follows path history with `--follow --find-renames --find-copies`.
- `--numstat -z` rename/copy records are parsed as old/new path pairs. Each history entry remembers the path that was current at that commit, so historical preview reads the correct old path after a rename.
- Added Git parsing and integration tests, including preservation of unrelated staged state and history continuity across rename.

### 3. Smart Search v2 — lexical S0–S4 implementation

Implemented the research's shipping/core lexical path without introducing a second full-text engine or speculative semantic/provider architecture.

- FTS schema bumped to v2: `file_name`, `title`, `rel_path`, `body` with `unicode61`; old derived DBs rebuild through the existing version path.
- Starting BM25 field weights are `8.0 / 4.0 / 2.0 / 1.0`. Internal rank diagnostics normalize lexical direction and retain exact filename/title/path/coverage components.
- Literal-safe query builder keeps user text non-executable as FTS syntax. Only the final ordinary token, at >=3 Unicode characters, gets a **host-generated** prefix branch and only for `file_name/title/rel_path`; body prefix stays off.
- No `prefix=` FTS index was added without benchmark evidence.
- `QueryIntelligence` lives in `search-index`, not plugins/UI:
  - token classes for natural words vs code/path/mixed-script/number-like terms;
  - deterministic RU↔EN QWERTY/ЙЦУКЕН physical-key remap;
  - corpus evidence before auto-using a layout candidate;
  - conservative natural-word typo candidate generation;
  - Damerau–Levenshtein verification;
  - raw query always preserved;
  - at most one corrected FTS fallback in the same generation, and only after an empty lexical result in this implementation.
- Correction vocabulary is derived from FTS via `fts5vocab`; privileged fields can keep rare terms, while body-only typo candidates require non-trivial document frequency. Correction snapshots are immutable and rebuilt off the query path when the index data version changes; overflow/build failure fails open to raw/layout-only search.
- Implemented a small dependency-free symmetric-delete correction structure so the iteration does not add a crate before the mandated resource comparison can run. This implementation is **not** considered S4 acceptance-passed until it is benchmarked against the current Rust `symspell` option on the target corpus.
- Existing generation/cancellation/SQLite interruption remains authoritative. Spotlight Nucleo navigation stays immediate; content search debounce is aligned to the handbook/research 75 ms.
- Sidebar and Spotlight expose non-modal correction state plus one-action forced raw behavior.
- Spotlight tries raw Nucleo first and only uses a layout-remapped navigation query when raw path evidence is empty and mapped path evidence exists.
- Existing Temporary/external workspace behavior is preserved: FTS/Nucleo continue to use metadata-owned display names while opaque managed IDs/paths stay internal.
- Existing folder navigation targets are reused instead of adding a parallel folder index.
- Existing current-source jump and selection-by-identity behavior remain in place.

### 4. Evaluation, stress harness and architecture docs

- Added a labeled `fixtures/search-eval` corpus and **116** JSONL queries covering exact filename, prefix, path, body, typo, wrong layout, technical IDs, mixed RU/EN, long-tail, ambiguity, no-result, overlap paraphrase and explicitly separate zero-overlap semantic cases.
- Added a deterministic large-vault generator for 20k/50k/100k/200k fixtures.
- Extended the search benchmark to report indexing throughput/DB size and warm p50/p95/p99 query latency for representative query classes.
- Bundled the supplied Smart Search v2 research byte-for-byte in `docs/architecture/`.
- Added an Iteration-27 handbook amendment. It keeps FTS5/Nucleo/Git CLI authorities intact; therefore no new ADR was required.
- Semantic S5+ was **not** implemented. The supplied research explicitly requires the S0–S4 stop/evaluation point first, with Core Spotlight as an optional later spike only if measured lexical gaps justify it.

## Changed / new files

| Path | What and why |
|---|---|
| `CHANGELOG.md` | Iteration-27 summary and verification caveat. |
| `README.md` | Current vertical slice updated for stable rename, Git-aware rename and lexical Smart Search v2. |
| `crates/core/src/vault/reconcile.rs` | Known-rename watcher echo normalization plus regression test. |
| `crates/core/src/vault/mod.rs` | Re-export new reconcile helper. |
| `crates/app/src/git/command.rs` | History probe, Git rename+commit, rename/copy-following history, rollback/error handling, integration test. |
| `crates/app/src/git/parse.rs` | Parse rename/copy `--numstat -z` path pairs and keep historical path; tests. |
| `crates/app/src/git/worker.rs` | Serialized `HasHistory`/`RenameFile` requests and historical-path preview transport. |
| `crates/app/src/models/search_state.rs` | Search interpretation/forced-raw and Spotlight layout state; updated tests. |
| `crates/app/src/ui/window.rs` | Rename-race normalization, long-name caret scroll, Git preflight/modal/operation lifecycle, correction UI, 75 ms Spotlight content debounce and layout-aware Nucleo fallback. |
| `crates/search-index/src/schema.rs` | FTS schema v2 with `rel_path`. |
| `crates/search-index/src/query.rs` | Literal-safe exact + privileged final-token prefix builder and tests. |
| `crates/search-index/src/model.rs` | Rank diagnostics and query interpretation/forced-raw request/result types. |
| `crates/search-index/src/ranking.rs` | New typed internal rank components. |
| `crates/search-index/src/vocab.rs` | New `fts5vocab`-backed correction vocabulary snapshot build. |
| `crates/search-index/src/correction.rs` | New bounded local symmetric-delete candidates + Damerau–Levenshtein verification and tests. |
| `crates/search-index/src/query_intelligence.rs` | New token classification, RU/EN layout analysis, typo suggestion/fallback policy and tests. |
| `crates/search-index/src/reader.rs` | Correction snapshot lifecycle, layout pre-FTS policy and single corrected fallback after empty raw retrieval. |
| `crates/search-index/src/lib.rs` | v2 indexing/search fields, BM25 weights, snippets, path rename update and rank diagnostics. |
| `crates/search-index/tests/query_builder.rs` | Prefix/literal-safety integration coverage. |
| `crates/search-index/tests/ranking.rs` | Ranking/path schema expectations updated for v2. |
| `crates/search-index/examples/bench_search.rs` | Index throughput/size plus representative warm p50/p95/p99 query benchmark. |
| `crates/search-index/examples/generate_search_fixture.rs` | Deterministic 20k–200k stress corpus generator. |
| `fixtures/search-eval/README.md` | Evaluation classes and reproducible stress commands. |
| `fixtures/search-eval/queries.jsonl` | 116 labeled evaluation queries. |
| `fixtures/search-eval/corpus/**` | Small representative lexical/typo/layout/technical/long-tail/semantic evaluation corpus. |
| `docs/architecture/inkvault-smart-search-research-v2.md` | Exact supplied accepted Smart Search research. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Iteration-27 implementation delta/clarification. |
| `scripts/source-audit.sh` | Source invariants for rename/Git/Search v2 plus widened existing Iteration-25 reconcile context check. |
| `docs/iteration_reports/inkvault-iteration-27-report.md` | This report. |

`Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml` are unchanged from the supplied baseline; no runtime dependency was added.

## Important architectural decisions

1. **No `git2` dependency.** The baseline's Git research/implementation already chose a serialized system Git CLI. Iteration 27 extends that authority rather than creating a competing repository backend.
2. **Git decision happens before physical rename.** The product warning is conceptually “on rename”, but a `git mv` path must still have the old file available. Deferring the modal until after `std::fs::rename` would force fragile undo/restage logic and lose the clean Git move operation.
3. **Watcher fix is identity-aware, not an ignore window.** Only the expected known rename pair is normalized. Real external delete/create events still flow through the normal conflict/missing path.
4. **FTS5 remains the sole full-text authority.** Nucleo remains immediate navigation. Prefix behavior is generated inside the safe FTS builder; no second body engine or body trigram was added.
5. **No FTS `prefix=` index yet.** Research says to benchmark `none` vs `2 3`/`2 3 4` first. Without target-host measurements, adding index size/rebuild cost would be unjustified.
6. **QueryIntelligence is native search infrastructure.** Layout/typo logic is in `search-index`; UI only renders interpretation/actions. Technical identifiers are intentionally protected from aggressive correction.
7. **Local correction implementation is provisional pending the mandated resource gate.** No dependency was added before an A/B benchmark can be run; correction fails open if its bounded snapshot cannot be built.
8. **Semantic work stops at S0–S4.** The accepted research explicitly makes S5 Core Spotlight conditional on evidence after lexical evaluation. Adding a semantic/provider abstraction now would violate both the research and the handbook anti-speculation rule.
9. **Temporary/external display identity stays authoritative for presentation/search.** Managed opaque IDs are not promoted to user-visible search names.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `bash scripts/source-audit.sh` | **failed (inherited)** | Iteration-27 repo: `PASS=487 FAIL=1`. Sole failure: `Iteration 23 macOS packaging selects config explicitly and cross-platform release workflows stay manual`. Pristine supplied baseline: `PASS=476 FAIL=1` with the same assertion; `.github/workflows/manual-packages.yml` is absent in the baseline. |
| `cmp -s /mnt/data/inkvault-smart-search-research-v2.md docs/architecture/inkvault-smart-search-research-v2.md` | **passed** | Bundled research is byte-identical to the supplied document. |
| JSONL parse/count for `fixtures/search-eval/queries.jsonl` | **passed** | 116 valid records; all planned classes represented. |
| Standalone Python/SQLite FTS5 smoke | **passed** | SQLite 3.46.1: privileged name/title/path prefix works, body-only prefix does not, operator-looking input is not broadened, `fts5vocab` is available. |
| Standalone temporary-repo Git CLI rename smoke | **passed** | `git mv` + path-limited commit; unrelated staged file remains staged; `--find-renames` detects rename; `--follow --find-renames --find-copies` reaches the old-path commit; old blob remains readable; rename `--numstat -z` shape verified. |
| `cmp` of `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` against baseline | **passed** | All unchanged; no dependency/toolchain drift. |
| `cargo fmt --all -- --check` | **not-run** | `cargo`/`rustfmt` not installed in artifact environment. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` not installed. |
| `cargo check --workspace --all-targets --locked` | **not-run** | `cargo`/Rust 1.98 not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/clippy not installed. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/Rust 1.98 not installed. This includes the new Rust unit/integration tests. |
| `cargo deny check` | **not-run** | Cargo toolchain unavailable; no dependency changed. |
| Native `cargo run -p inkvault-app ...` + GPUI/manual UI verification | **not-run** | Artifact environment is not a macOS GPUI target and has no Rust toolchain. |
| 20k/50k/100k/200k Smart Search stress/eval | **not-run** | Benchmark/generator are included, but cannot compile here. |
| Rust `symspell` vs local correction RSS/build/lookup comparison | **not-run** | Requires Rust toolchain and representative built vocabulary; this is an explicit S4 acceptance gate. |

## Exact target-host build / verification commands

Run from the repository root on the supported Rust/macOS development host:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
bash scripts/source-audit.sh
cargo build -p inkvault-app --locked
```

Run the app with an ordinary test vault:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/test-vault
```

Smart Search baseline/stress examples:

```bash
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-20k 20000 26214
cargo run -p inkvault-search-index --example bench_search -- /tmp/inkvault-20k 60
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-50k 50000 512
cargo run -p inkvault-search-index --example bench_search -- /tmp/inkvault-50k 60
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-100k 100000 512
cargo run -p inkvault-search-index --example bench_search -- /tmp/inkvault-100k 60
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-200k 200000 512
cargo run -p inkvault-search-index --example bench_search -- /tmp/inkvault-200k 60
```

For the 50k/100k/200k runs also record process RSS externally while indexing/querying; the benchmark intentionally does not invent a platform-independent RSS sampler.

## Manual verification checklist

### Rename lifecycle

1. Open a note in a normal vault, rename it from the virtual title, switch to another note, then reopen the renamed note and rename it again. It must remain editable/openable without restart.
2. Repeat through tree rename and repeat several times quickly enough for watcher events to overlap the explicit operation.
3. Rename a different file externally while the app is open; verify the normal external reconcile/conflict behavior still works and is not suppressed as a self-rename.
4. Rename a very long tree filename; move the caret to the end/start with keyboard and click at positions inside the text. The clipped label should scroll horizontally just enough to keep the caret visible, without changing row width/actions.

### Git-aware rename

1. Use a Git-enabled vault with a clean file that has at least one committed revision. Stage an unrelated file before beginning the test.
2. Rename the historical file. The centered three-choice prompt must appear before disk mutation.
3. **Cancel:** old path remains, no Git state change.
4. **Rename without Git history:** ordinary filesystem rename occurs; no Git commit is made.
5. Reset and choose **Rename with Git:** the file moves, one focused rename commit is created, and the unrelated staged file remains staged.
6. Open Git history on the renamed file and preview a commit that predates the rename; the old-path content must load.
7. Make uncommitted edits to the target file and retry history-preserving rename; it must refuse rather than silently commit those content edits. Plain rename remains available.

### Smart Search

1. Sidebar: search a filename/title/path by an unfinished >=3-character final token such as `arch`; verify body-only prefix matches are not introduced.
2. Search a parent folder component and verify notes beneath that path are returned.
3. Spotlight: verify filename/folder Nucleo results appear immediately; content results join after the normal debounce without moving an explicitly selected identity unexpectedly.
4. Wrong layout: enter a natural RU word on the EN physical layout (for example `gthtdjl` for `перевод`) with corpus evidence. Confirm the remap status is visible and **Search as typed** restores raw behavior.
5. Typo: try a natural-word typo such as `archtecture`; verify suggestion or one corrected fallback only when raw lexical retrieval is empty.
6. Technical identifiers/API/error IDs, path-like and mixed-script tokens must remain raw rather than being aggressively autocorrected.
7. Open **Temporary files** and verify Spotlight/Sidebar display and search by the metadata-owned display name, not the opaque managed mirror ID.
8. During an index rebuild verify the incomplete-index status is visible and lexical search remains usable over the indexed subset.

## Known limitations

- Native Rust compilation, formatting, clippy, unit/integration tests and macOS GUI behavior are unverified in this environment. This is the primary reason for `PARTIAL`.
- The required 50k/100k/200k stress matrix has not been executed. The fixture generator and benchmark are included, but those sizes are not claimed as validated support.
- The correction implementation has not passed the research-mandated A/B resource/quality comparison against the current Rust `symspell` crate. Until that gate is measured, S4 is implementation-complete but acceptance-incomplete.
- History-preserving Git rename deliberately rejects a target file with uncommitted changes. This avoids silently mixing content edits into the rename commit; the user must commit/discard those edits first or choose the plain rename path.
- Semantic search/Core Spotlight/MiniLM/ANN/SearchProvider are not implemented in this iteration by design. The accepted research requires stopping after S0–S4 and activating S5 only if lexical evaluation shows a material semantic-recall gap.
- The inherited Iteration-23 source-audit packaging assertion remains failing because the supplied baseline does not contain `.github/workflows/manual-packages.yml`; it was not repaired as unrelated scope.

## What matters for the next iteration

1. Run the full Rust 1.98/macOS build/fmt/clippy/test/manual matrix and fix any compiler/GPUI API feedback before further feature expansion.
2. Run the 20k foundation benchmark plus 50k/100k/200k file-count stress; retain p50/p95/p99, DB/index size, indexing throughput, writer/query contention and RSS.
3. Run labeled search evaluation/ablations A→F and the correction false-positive breakdown for technical IDs/mixed RU/EN.
4. Benchmark the local correction snapshot against the current Rust `symspell` option on real vocabularies; keep the smaller/safer implementation only with evidence.
5. Benchmark FTS prefix behavior with no prefix index first; test `prefix='2 3'` / `prefix='2 3 4'` only if measured prefix latency requires it.
6. Only if zero-overlap semantic queries remain product-important after those gates, activate the research's macOS Core Spotlight P0 spike; do not pre-build a semantic/provider abstraction.
