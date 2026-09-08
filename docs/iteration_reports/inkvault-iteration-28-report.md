# InkVault — Iteration 28 report

**Date:** 2026-09-08  
**Status:** PARTIAL

## Why PARTIAL

The requested follow-up was implemented against the supplied `obs_v28.zip` baseline. The repository now includes the missing persistent Loose-search setting, corrected Unicode search fixtures, the canonical `gjhn` → `порт` evaluation case, a deterministic fix for the host-dependent Git integration-test failure from `it28_test.md`, warning cleanup for the intentionally gated Automation preview, and a targeted minimap scroll hot-path optimization.

This environment still has no `cargo`, `rustc`, `rustfmt`, `clippy`, `rustup`, or `just`, and it is Linux rather than a supported macOS GPUI runtime. Therefore Rust compile/test/clippy/build and interactive GUI/performance verification are **not-run**, not passed. The repository source audit now reports **PASS=490 FAIL=1**; the only failure is the inherited Iteration-23 assertion that `.github/workflows/manual-packages.yml` is absent from the baseline.

The accepted Obsidian API compatibility research explicitly keeps the public interactive Automation ABI behind lifecycle/host-call conformance gates. This iteration does not bypass that architecture contract: the finite P2A host-side preview remains compiled/testable while production plugin activation stays on the existing `document-transform@0.1.0` boundary until those gates are satisfied.

## Inputs and roles

- **Primary baseline:** `obs_v28.zip` — factual current repository.
- **Target-host evidence:** `it28_test.md` — Rust test output showing 33 local warnings plus one Git integration test failing during `git init` because a Homebrew template hook copy reported `File exists`.
- **Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` and repository ADRs.
- **Normative search research:** `docs/architecture/inkvault-smart-search-research-v2.md`.
- **Normative plugin/API research:** `docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md`.
- **Search reference only:** supplied `bm25_v2.zip`; not mixed into the baseline and not copied as an alternate implementation authority.
- **Visual reference:** supplied current application screenshot.

## What was done

### 1. Persistent Loose search setting

Iteration 28 already had visible **Loose** controls in Spotlight and the Search Sidebar, but the state was session-local. That is why Settings did not contain the requested switch and why the mode did not represent a durable user preference.

- Bumped `AppSettings` schema from 3 to 4 and added `loose_search: bool` with a default of `true`.
- Workspace search state now initializes from the persisted setting.
- Toggling Loose mode from Spotlight/sidebar updates and persists `AppSettings`.
- Both Settings surfaces now expose **Loose search** under General.
- Applying Settings to an open workspace synchronizes the active `SearchState` immediately.
- Strict mode continues to force raw/literal search; Loose mode allows the already-implemented typo and RU/EN keyboard-layout intelligence.

### 2. Search fixture packaging bug and canonical `gjhn` case

The literal path `fixtures/search-eval/corpus/#U0440...` was **not intentional**. The labeled queries reference real Cyrillic paths such as `русский/архитектура.md`, and the ZIP contained Unicode-path metadata in addition to the escaped spellings. The escaped names were therefore a packaging/extraction artifact rather than search semantics.

- Replaced escaped `#Uxxxx` corpus paths with real Unicode paths.
- Added `fixtures/search-eval/corpus/русский/порт.md`.
- Added query `q117`: `gjhn` → relevant `русский/порт.md` as the explicit product acceptance example.
- Validated all 117 JSONL records parse and every referenced corpus path exists.
- Updated the fixture README to state that `#Uxxxx` path spellings are invalid packaging artifacts.

The search-index source already contains focused unit coverage for `gjhn` → `порт` and the reader-side fallback that can recover a current-vault term even when the typo-correction snapshot is stale. The new fixture makes that exact requirement visible in the end-to-end evaluation corpus as well.

### 3. `it28_test.md` warnings and Git integration-test failure

The reported 33 source warnings were concentrated in the staged `plugins::automation` preview: finite P2A types are deliberately compiled before the live ABI gate, so many production call sites do not exist yet. Rather than scattering fake usages through product code, the preview module now has one documented lint boundary for dormant `dead_code`/unused re-export noise. The actually unused `PluginRuntime` worker import was removed.

The failing Git test never reached InkVault rename behavior. `git init` failed while copying a host Homebrew template hook. Test Git commands now force an explicit empty per-test `GIT_TEMPLATE_DIR`, making repository initialization independent of system/global Git templates and hooks. A standalone Git smoke with the same environment override passes in this environment.

Cargo's future-incompatibility notices for transitive crates (`block`, `proc-macro-error2`) are dependency/toolchain notices rather than local unused/dead-code warnings. They were not hidden or papered over without a dependency-upgrade verification environment.

### 4. Scroll CPU regression: minimap raster hot path

The editor already contains revision-addressed source/projection caches, prepared-block and shaped-line caches, cached line-number shaping, virtualized rows, foreground-free minimap snapshot generation, and a child `EditorSurface` so ListState scrolling does not rebuild the whole workspace shell.

The remaining concrete scroll-specific recomputation found in the current code was the sticky minimap texture window. Its cache signature included the exact `window_start_visual_row`. Once the sticky window began following a long document, a one-row change in that start invalidated the texture and reran full minimap rasterization/image construction repeatedly during continuous scrolling. The viewport highlight itself does not require texture regeneration.

The sticky minimap window now moves in **16 visual-row quanta**. Small scroll deltas retain the same cached texture while the viewport highlight still moves every frame. New tests assert that small adjacent scroll positions reuse the raster window. This is a narrow cache-policy correction; it does not change minimap ownership, DisplayMap authority, source/visual mapping, or introduce another renderer.

Because GPUI/macOS profiling is unavailable here, the exact CPU reduction (90% → target range) must be measured on the target host before calling the performance issue fully closed.

### 5. Obsidian-compatible plugin/API research review

The required research document is present in `docs/architecture/` and the baseline implementation already contains the Iteration-28 P2A host primitives: opaque handles, revision-guarded edits, bounded dynamic commands/predicates, bounded provenance-aware events with resync, vault-scoped storage, versioned metadata DTOs, finite host UI requests and source-preserving frontmatter patches. Per-plugin bounded serial execution lanes are recorded in ADR-0016.

No P2B/P2C/P3 surface was activated because the accepted research explicitly defers it and requires host-call topology/lifecycle gates before a public interactive ABI freeze. Treating the research as permission to expose unfinished live imports would violate the repository's stated architecture constitution rather than “complete” it.

## Changed / new files

| Path | What and why |
|---|---|
| `crates/core/src/session.rs` | Settings schema 4; persisted `loose_search` preference. |
| `crates/app/src/ui/window.rs` | Initialize/synchronize/persist Loose search; add both Settings controls. |
| `crates/app/src/ui/minimap.rs` | Quantized sticky minimap raster window so small scrolls reuse cached texture; tests. |
| `crates/app/src/git/command.rs` | Test Git commands use an empty per-test template directory to remove host-template flakiness. |
| `crates/app/src/plugins/automation/mod.rs` | Documented lint boundary for intentionally dormant Automation preview types/re-exports. |
| `crates/app/src/plugins/worker.rs` | Removed unused `PluginRuntime` import. |
| `fixtures/search-eval/corpus/русский/архитектура.md` | Restored real Unicode fixture path. |
| `fixtures/search-eval/corpus/русский/перевод.md` | Restored real Unicode fixture path. |
| `fixtures/search-eval/corpus/русский/порт.md` | New canonical wrong-layout acceptance fixture. |
| `fixtures/search-eval/queries.jsonl` | Added q117 `gjhn` → `порт`. |
| `fixtures/search-eval/README.md` | Documents Unicode-path requirement and the new canonical case. |
| `scripts/source-audit.sh` | Updated settings-schema assertion and added Iteration-28 follow-up checks. |
| `CHANGELOG.md` | Iteration-28 follow-up summary. |
| `README.md` | Current vertical slice/status updated for persisted Loose search and minimap cache policy. |
| `docs/iteration_reports/inkvault-iteration-28-report.md` | This report. |

## Important architectural decisions

- **No second search engine.** Nucleo remains immediate navigation/path matching; SQLite FTS5 remains indexed full-text authority.
- **Loose vs strict is a durable user preference, not a second search pipeline.** Strict mode forces the existing raw path; Loose only enables bounded query intelligence/fallback.
- **Minimap performance fix is cache policy, not renderer replacement.** The same snapshot/raster/texture ownership remains; only sticky texture-window invalidation frequency changes.
- **Automation preview remains gated.** Dormant API types are not wired to fake call sites merely to silence warnings, and the public ABI is not frozen ahead of the research's lifecycle/conformance gates.
- No new Cargo dependency and no ADR were required for these narrow follow-up changes.

## Checks

| Command / check | Status | Reason |
|---|---|---|
| `python3` JSONL parse + corpus reference validation | **passed** | 117 valid records, 0 missing referenced files. |
| Standalone `git init` with empty `GIT_TEMPLATE_DIR` | **passed** | Confirms the host-template isolation mechanism initializes a repo successfully here. |
| `bash scripts/source-audit.sh` | **failed (inherited only)** | `PASS=490 FAIL=1`; sole failure is the pre-existing missing `.github/workflows/manual-packages.yml` Iteration-23 assertion. All Iteration-28 follow-up checks pass. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in this environment. |
| `cargo fmt --all --check` | **not-run** | Rust toolchain/rustfmt unavailable. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy unavailable. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain unavailable. Target-host prior evidence had 147 passed / 1 host-template failure; source was changed to isolate Git templates. |
| `cargo deny check` | **not-run** | Cargo/toolchain unavailable. |
| `cargo build -p inkvault-app --locked` | **not-run** | Cargo/toolchain unavailable. |
| GPUI manual rename/search/settings/minimap verification | **not-run** | This host is Linux and cannot run the supported macOS GPUI target UX. |
| macOS CPU profile while scrolling | **not-run** | Requires target build + Instruments/Activity Monitor on the affected machine. |

## Exact build / run / manual verify commands

Run from repository root on the target Rust 1.98/macOS host:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
bash scripts/source-audit.sh
cargo run -p inkvault-app --locked -- /absolute/path/to/test-vault
```

Manual acceptance:

1. **Loose setting persistence** — Settings → General → Loose search Off; close/reopen app/workspace; verify it stays Off. With Off, `gjhn` is literal and must not become `порт`. Turn On; `gjhn` should recover/search `порт`, while “Search as typed” still forces the raw query.
2. **Immediate search publication** — type quickly in Search Sidebar and Spotlight; filename/path tranche must update every keystroke, then indexed content may asynchronously supplement/replace provisional rows without stale-generation flashes.
3. **Rename no-history file** — rename an untracked/no-history note, switch to another note, then reopen the renamed note from the tree repeatedly. It must remain resolvable without performing a later Git rename.
4. **Long Git-rename modal** — use a long nested path/name and verify all action buttons remain inside/reachable in the modal.
5. **Git integration test on the prior failing Homebrew host** — rerun `cargo test --workspace --locked`; the `git_rename_commits_only_the_rename_and_history_follows_old_path` test must progress past `git init` and execute the actual rename/history assertions.
6. **Scroll performance** — reproduce the same long document/settings that previously reached ~90% CPU. Measure editor-only, line-numbers on/off, minimap Off/Auto/Always, and search highlight idle/active separately. Use Instruments Time Profiler for at least 15 seconds of continuous wheel/trackpad scrolling. Confirm minimap rasterization/image creation no longer appears for every tiny scroll step and record CPU before/after.

## Known limitations

- Native Rust compile/clippy/tests were not available in this artifact environment, so source-level changes still need the target-host gate.
- Exact GPUI CPU improvement cannot be claimed without a target macOS profile. The identified minimap raster invalidation is fixed, but any remaining hotspot revealed by Instruments must be addressed from measured stacks rather than guessed.
- The inherited missing `.github/workflows/manual-packages.yml` source-audit failure remains untouched because it is unrelated to this iteration and was already absent in the supplied baseline.
- Public live Automation host calls remain intentionally gated; P2B/P2C/P3 are not falsely presented as implemented.
- Transitive dependency future-incompatibility notices from the supplied test log remain pending a toolchain-equipped dependency review.

## What matters for the next iteration

- First run the full Rust 1.98 fmt/clippy/test/build gates on the target host and capture any compiler-level corrections.
- Re-run the previously failing Git test on the same Homebrew Git installation to verify the template isolation fixes the exact reported environment.
- Profile scrolling with Instruments and attach the top stacks plus CPU comparison for minimap Off vs Always, line numbers Off vs On, and long wrapped Markdown. If CPU is still materially above the earlier 30–40% range, use those stacks to drive the next narrow cache/layout change.
- Run the Smart Search evaluation/scale harness (including q117) and retain p50/p95/p99, indexing throughput, DB size and RSS for the research stop-point decision.
- Do not activate the public Automation ABI until ADR-0016/research lifecycle, cancellation, timeout and host-call conformance gates are demonstrated.
