# InkVault — Iteration 28 report

**Date:** 2026-09-08
**Status:** PARTIAL

## Why PARTIAL

The requested source changes are implemented against `obs_v27.zip`, including the rename root-cause fix, modal containment, progressive/optional Smart Search correction, the host-side Automation API preview, and the supplied Obsidian API compatibility research document. However, this artifact environment has no `cargo`, `rustc`, `rustfmt`, `rustup`, or `just`, and it is not a supported macOS/GPUI runtime. Native Rust compilation, clippy, tests, release build, SDK test, and GUI verification therefore remain **not-run** and are not presented as passed.

The Obsidian API research itself also keeps the public Automation ABI behind explicit host-call topology/lifecycle gates. Iteration 28 removes the global-serial plugin execution bottleneck and implements finite app-side P2A primitives plus a preview WIT/SDK surface, but it intentionally does **not** bypass those gates by activating live vault/workspace/UI imports in the installed-plugin manifest. P2B/P2C/P3 remain deferred exactly as the accepted research requires.

The repository source audit still has one inherited failure from Iteration 23: `.github/workflows/manual-packages.yml` is absent in the supplied baseline. Current result is `PASS=487 FAIL=1`; no new source-audit failure is introduced by Iteration 28.

## Inputs and roles

- **Primary baseline:** `obs_v27.zip` — factual repository baseline for this iteration.
- **Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus existing ADRs in the baseline.
- **Normative search research:** supplied `inkvault-smart-search-research-v2.md`; the baseline already contained the same bytes and it remains the search-specific authority.
- **Normative plugin/API research:** supplied `inkvault-obsidian-api-compatibility-research-v2.md`; copied byte-for-byte to `docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md`.
- **Reference only:** `bm25_v2.zip` and its `docs/SEARCH_ARCHITECTURE_RESEARCH-20260802.md` / `docs/ARCHITECTURE_AND_ALGORITHMS-20260802.md`. It was used to confirm the progressive publication/cancellation shape, not copied into InkVault and not treated as an alternate baseline.
- **Test evidence from the target host:** supplied `it27_test.md` — one failing Git numstat rename parser test and one `clippy::if_same_then_else` error; both sites were corrected in source in this iteration.
- **Visual reference only:** supplied current application screenshot.

## What was done

### 1. Fixed the post-rename file-tree lockout at its root cause

The observed symptom — a directly renamed untracked/no-history file becoming unopenable until another Git-history rename happened — came from **two independent tree snapshot producers reusing the same numeric snapshot version**.

The local rename reconciliation and filesystem watcher reconciliation can each publish a new `VaultTreeSnapshot` whose scan-local `FileId`s differ while the numeric `tree.version` is equal. `VaultModel::replace_tree` already remaps open document/tab identity correctly by path, but `WorkspaceWindow::render_tree` cached projected tree rows using only the numeric version/sort/epoch tuple. That allowed an old projected row closure to survive while carrying a stale `FileId`. Clicking that row could no longer resolve the node in the current tree. A later rename/reconcile advanced the version and rebuilt the projection, which explains why the first file appeared to “repair itself”.

The tree projection cache now binds to the **actual backing `Arc<[VaultNode]>` snapshot identity** in addition to the numeric version. Same-version/different-snapshot publication is therefore a cache miss. A regression test covers this exact collision.

### 2. Fixed the Iteration-27 Git history parser failure

`git --numstat -z` uses a trailing tab with an empty path as the marker that rename/copy source and destination paths follow in separate NUL-delimited fields. The parser previously called a generic ASCII-whitespace trim, which stripped that trailing tab and destroyed the marker. It now removes only the leading CR/LF inserted after the pretty-format header and preserves the trailing tab.

The existing failing `history_parser_tracks_destination_path_for_numstat_rename` path is fixed in source, and an additional regression test preserves the zero-length numstat path marker.

### 3. Kept the Git rename decision modal inside its bounds

The Git rename decision modal now has a bounded/scrollable body for long paths and a non-shrinking action row. Long path text is clipped to one line inside the body instead of pushing the action buttons below the modal. The modal has a larger but bounded maximum height, so the buttons remain reachable when names/path text is long.

### 4. Smart Search: optional Loose mode, working layout fallback, immediate first publication

The persistent Search Sidebar and Spotlight now expose a **Loose** toggle. It is session-local:

- **Loose ON:** layout correction and conservative typo intelligence may participate; the raw query remains available via the existing “Search as typed” action.
- **Loose OFF:** the request is forced raw/literal, preserving strict behavior from before Smart Search intelligence.

The `gjhn` → `порт` failure had two practical causes: correction vocabulary intentionally excludes rare body-only terms from the typo candidate map, and the correction snapshot can lag the latest FTS writer generation. Layout correction is deterministic and should not depend on a term being admitted to the typo map. The reader now performs the raw FTS query first and, only when it is empty and Loose mode permits it, performs **at most one** deterministic keyboard-layout-remapped FTS fallback in the same generation. If that fallback hits, the result carries `LayoutCorrection`; forced raw/strict mode bypasses it. The correction snapshot separately marks terms that are eligible typo candidates so broader evidence cannot turn rare technical/body terms into aggressive typo corrections.

Search publication is now progressive:

1. every Global query mutation invalidates the previous generation, clears stale authoritative FTS rows immediately, and synchronously publishes a small Markdown-only Nucleo path/name tranche from the already-loaded quick-open catalog;
2. after the normal 75 ms debounce, FTS5 publishes authoritative content/name/title/path hits asynchronously;
3. provisional path rows duplicated by FTS are removed, and selection is restored by stable relative path where possible.

This preserves FTS5 as the sole full-text authority while making the visible list respond on every keystroke. The intentional Search Sidebar presentation change is recorded in ADR 0017 and the handbook amendment.

The Iteration-27 clippy failure in `query_intelligence.rs` is also rewritten as one combined condition rather than two identical branches.

### 5. Plugin runtime topology: per-plugin bounded serial lanes

The previous plugin worker had one global serial runtime thread. That topology is acceptable for the current pure transform profile, but it is a blocker for the Automation research because one future prompt/user wait could head-of-line block every plugin.

Iteration 28 introduces a cloneable `PluginRuntimeFactory` that shares immutable Wasmtime `Engine` configuration while each plugin lane owns its own mutable `PluginRuntime`, linker/component cache, and bounded serial queue. A bounded dispatcher routes requests by `plugin_id`; ordering is preserved within a plugin, while unrelated plugins can proceed independently. Lane overload returns typed `RuntimeError::Busy` for a run request and may skip a warm-up instead of allocating unbounded work. GPUI foreground still never executes Wasmtime/guest code.

ADR 0016 records the accepted topology step and, importantly, the remaining gates before a public interactive Automation ABI can freeze: prompt suspension, cancellation on disable/vault close/quit, timeout accounting while waiting, no host/guest wait cycle, and live host-call conformance.

### 6. Implemented the finite host-side Automation API preview without violating the activation gate

A new `crates/app/src/plugins/automation/` host module implements the safe semantic primitives from the research without creating a giant runtime service or leaking core/GPUI/SQLite handles:

- session-scoped opaque `FileRef`/`DocumentRef` translation with explicit invalidation/remap behavior;
- revision-guarded document edit commit through the existing editor transaction authority;
- bounded whole-set dynamic command registry with host-evaluable predicates and no guest callback on palette/key paths;
- bounded plugin event queue with provenance, coalescing, and `ResyncRequired` overflow semantics;
- vault-scoped small JSON storage in app support with quota, namespace validation, atomic writes, and collision fail-closed envelope identity;
- versioned metadata DTOs whose source ranges are meaningful only against `SourceVersion`;
- finite host-rendered UI request types (`notice`, `confirm`, `prompt_text`, `choose`, `progress`) with explicit bounds;
- a source-preserving frontmatter patch preview limited to top-level scalar keys. Existing comments/order/unrelated bytes are preserved; arrays/objects/nested paths/block mappings/complex YAML fail with typed `Unsupported` instead of being reserialized or corrupted.

The preview contract is mirrored in `sdk/wit/automation-preview.wit` and host-independent Rust SDK value types. It is deliberately **outside** the production bindgen/manifest gate: `API_VERSION` remains `inkvault:document-transform@0.1.0` until the remaining lifecycle/topology gates pass. Live vault/workspace/UI imports are therefore not falsely presented as production-ready.

### 7. Architecture/docs/source audit alignment

- Added ADR 0016 for per-plugin execution lanes.
- Added ADR 0017 for progressive Search Sidebar publication and strict/Loose behavior.
- Added an Iteration-28 handbook amendment covering tree snapshot identity, numstat parsing, progressive search, correction fallback, and staged Automation API boundaries.
- Bundled the supplied Obsidian API compatibility research byte-for-byte in `docs/architecture/`.
- Updated `scripts/source-audit.sh` to recognize the new bounded per-plugin plugin execution topology rather than the previous single global serial worker assertion.
- No `Cargo.toml`, `Cargo.lock`, or `rust-toolchain.toml` change was made; Iteration 28 adds no dependency.

## Changed / new files

| Path | What and why |
|---|---|
| `CHANGELOG.md` | Iteration-28 summary and verification caveat. |
| `crates/app/src/git/parse.rs` | Preserve Git `--numstat -z` trailing empty-path marker; regression test for rename history parsing. |
| `crates/app/src/models/search_state.rs` | Immediate Global navigation tranche and session-local `loose_search` state. |
| `crates/app/src/plugins/mod.rs` | Expose the new staged app-side Automation host module. |
| `crates/app/src/plugins/worker.rs` | Replace one global execution bottleneck with bounded per-plugin serialized lanes and typed overload handling. |
| `crates/app/src/plugins/automation/types.rs` | Opaque refs, versioned snapshots/edit DTOs and typed Automation errors. |
| `crates/app/src/plugins/automation/handles.rs` | Session-scoped core identity translation/remap/invalidation. |
| `crates/app/src/plugins/automation/document.rs` | Revision-guarded edit transaction adapter through existing editor authority. |
| `crates/app/src/plugins/automation/commands.rs` | Bounded atomic dynamic commands and host-evaluable predicates. |
| `crates/app/src/plugins/automation/events.rs` | Bounded/provenanced/coalesced events with resync overflow. |
| `crates/app/src/plugins/automation/storage.rs` | Small vault-scoped app-support storage with quota and atomic writes. |
| `crates/app/src/plugins/automation/frontmatter.rs` | Source-preserving top-level scalar frontmatter patch subset; complex YAML fails typed. |
| `crates/app/src/plugins/automation/metadata.rs` | Versioned semantic metadata snapshot DTOs. |
| `crates/app/src/plugins/automation/ui.rs` | Finite bounded host-rendered UI request types. |
| `crates/app/src/plugins/automation/mod.rs` | Module/re-export surface for the staged app host. |
| `crates/app/src/ui/window.rs` | Tree cache snapshot-identity fix, rename modal containment, progressive Global results, Loose toggle, strict/raw flow and stable selection/dedup. |
| `crates/plugin-runtime/src/lib.rs` | `PluginRuntimeFactory`, shared engine/per-lane runtime creation, and typed `Busy`. |
| `crates/search-index/src/correction.rs` | Split correction evidence from typo-candidate eligibility. |
| `crates/search-index/src/query_intelligence.rs` | Remove clippy-identical branches; correction tests including layout case. |
| `crates/search-index/src/reader.rs` | Data-version correction refresh and retrieval-aware single layout-remapped FTS fallback. |
| `crates/search-index/src/vocab.rs` | Mark typo-eligible vocabulary separately while keeping conservative body thresholds. |
| `docs/adr/0016-p2a-per-plugin-execution-lanes.md` | Accepted narrow topology step and remaining public-ABI blockers. |
| `docs/adr/0017-progressive-global-search-publication.md` | Progressive Global Search publication, FTS authority, Loose/strict policy. |
| `docs/adr/README.md` | Register ADR 0016 and 0017. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Iteration-28 constitutional amendment. |
| `docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md` | Exact supplied plugin/API research document bundled in repo. |
| `scripts/source-audit.sh` | Audit assertions updated for per-plugin execution lanes/current Pulley factory site. |
| `sdk/rust/inkvault-plugin-sdk/src/automation.rs` | Host-independent preview Automation value types for native port/conformance work. |
| `sdk/rust/inkvault-plugin-sdk/src/lib.rs` | Export the staged preview module without changing production transform `API_VERSION`. |
| `sdk/wit/automation-preview.wit` | Explicitly non-activated finite Automation preview contract. |
| `docs/iteration_reports/inkvault-iteration-28-report.md` | This report, also delivered separately. |

## Important architectural decisions

1. **Tree projection cache identity is a snapshot identity problem, not a Git special case.** Numeric tree versions remain useful sequencing metadata but are not a globally unique identity across independent snapshot producers. Any cache that closes over scan-local `FileId`s must bind the actual backing snapshot.
2. **FTS5 remains the full-text authority.** The new immediate Global tranche is navigation/path feedback from the already-loaded Nucleo catalog; it is replaced/deduplicated as asynchronous FTS results arrive. No second body engine or query syntax was added.
3. **Loose search is an explicit policy switch.** Turning it off forces literal/raw FTS and disables layout/typo adaptation. Turning it on permits conservative intelligence while preserving one-action raw fallback.
4. **Wrong-layout recovery is bounded and retrieval-aware.** Raw FTS runs first; an empty result may trigger at most one deterministic remapped FTS query. Typo correction remains a separate candidate policy.
5. **One semantic host, not one giant service.** Product semantics live in app-side small modules; `plugin-runtime` owns Wasmtime/runtime mechanics. Runtime IDs, GPUI objects, SQL handles, and mutable core objects never cross the preview boundary.
6. **Per-plugin lanes are necessary but not sufficient for P2A activation.** They remove global head-of-line blocking while retaining bounded queues and per-plugin ordering. Public interactive imports remain gated on cancellation/user-wait/lifecycle/no-cycle evidence.
7. **Every preview document mutation is revision-guarded.** No unguarded `replace_selection` wire primitive was introduced.
8. **Frontmatter mutation fails closed.** The preview supports only source-preserving top-level scalar changes; unsupported YAML shapes produce typed errors instead of whole-map serialization.
9. **No new dependency was justified.** Cargo manifests/lock/toolchain are byte-identical to the Iteration-27 baseline.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| Supplied target-host `cargo test --workspace --locked` from `it27_test.md` | **failed (baseline evidence)** | 131 passed / 1 failed at `git::parse::tests::history_parser_tracks_destination_path_for_numstat_rename`; the parser root cause is fixed in source here, but cannot be rerun in this environment. |
| Supplied target-host `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` from `it27_test.md` | **failed (baseline evidence)** | `clippy::if_same_then_else` in `query_intelligence.rs`; rewritten in source here, but cannot be rerun in this environment. |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `bash scripts/source-audit.sh` | **failed (inherited)** | `PASS=487 FAIL=1`. Sole failure is the pre-existing Iteration-23 packaging assertion because `.github/workflows/manual-packages.yml` is absent. |
| Exact-byte compare: supplied Obsidian API research → `docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md` | **passed** | Byte-identical copy. |
| Exact-byte compare: supplied Smart Search research → baseline/repo Smart Search v2 document | **passed** | Already byte-identical; no alternate search document was introduced. |
| `cmp` of `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` against `obs_v27.zip` baseline | **passed** | All three are byte-identical; no dependency/toolchain drift. |
| Iteration-28 targeted static invariant scan | **passed** | Confirmed rename parser marker, tree snapshot cache guard/test, Loose search + layout fallback, correction split, per-plugin lanes/factory, Automation modules/frontmatter failure test, preview WIT, ADRs, handbook/changelog. |
| Changed/new Rust/source trailing-whitespace and `diff --check` scan | **passed** | Code/source files clean. The byte-identical supplied research Markdown intentionally retains its source Markdown hard-break trailing spaces. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed. |
| `cargo check --workspace --all-targets --locked` | **not-run** | Rust toolchain is not installed. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Cargo/clippy are unavailable. |
| `cargo test --workspace --locked` | **not-run** | Cargo/Rust 1.98 are unavailable; new and repaired Rust tests have not executed here. |
| `cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml` | **not-run** | Cargo is unavailable. |
| `cargo deny check` | **not-run** | Cargo/cargo-deny are unavailable; dependency files did not change. |
| `cargo build --workspace --release --locked` | **not-run** | Cargo/Rust toolchain unavailable. |
| `just check` | **not-run** | `just` and Rust toolchain unavailable. |
| Native `cargo run -p inkvault-app --locked -- /path/to/vault` + GPUI manual verification | **not-run** | This container is not the supported macOS GPUI runtime and has no Rust toolchain. |

The Rust dependencies that the supplied target-host log warns may be rejected by a future Rust version (`block 0.1.6`, `proc-macro-error2 2.0.1`) are transitive/currently locked. Iteration 28 does not update them without a separate dependency/upstream compatibility decision.

## Exact build / run / verification commands

Run from repository root on the supported Rust 1.98/macOS development host:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml
cargo deny check
bash scripts/source-audit.sh
cargo build --workspace --release --locked
```

Run the application with a disposable ordinary vault:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/test-vault
```

Or use the repository recipes:

```bash
just fmt-check
just clippy
just test
just check
just build-release
just dev -- /absolute/path/to/test-vault
```

## Manual verification

### Rename/file tree

1. Create a new Markdown file with no Git history, rename it directly from the tree/title, then immediately click/open the renamed row. Wait for filesystem watcher reconciliation and repeat; the file must remain openable without a second rename.
2. Repeat with several no-history files and then interleave a Git-history rename. The first renamed file must not require the later Git rename to “repair” it.
3. Repeat while another external filesystem event happens so local/watcher tree snapshots can interleave.
4. Verify open tabs/history still follow the remapped path and no stale row opens the wrong file.

### Git rename modal/history

1. Use a Git-tracked file with history and choose rename.
2. Test a very long filename/path that would wrap the explanatory body. The action buttons must remain fully inside the modal and clickable; body content may scroll/clip rather than displacing actions.
3. Test Cancel, plain rename, and history-preserving rename as in Iteration 27.
4. Open history across a rename and confirm the old-path commit reads correctly; this specifically verifies the repaired `--numstat -z` parser.

### Smart Search

1. Open the persistent Search Sidebar and type rapidly. On every keypress the visible stale result list should change/clear immediately; path/name candidates may appear at once, then authoritative FTS rows join after the debounce.
2. While the FTS tranche arrives, move selection manually and verify identity/path-based restoration does not unexpectedly jump to an unrelated row.
3. With a note whose body contains `порт`, enable **Loose** and search `gjhn`. The result should be recovered through layout mapping and the correction strip should indicate the effective query; choose **Search as typed** and verify raw `gjhn` behavior.
4. Disable **Loose** and repeat `gjhn`: search must be strict/literal and must not layout-remap or typo-correct.
5. Try a common natural-language typo and confirm suggestion/corrected fallback is conservative. Try crate/API/error/path identifiers and confirm they are not aggressively rewritten.
6. Rename a file while Global Search is open and verify the immediate Nucleo tranche refreshes rather than retaining a stale `FileId`.

### Plugin/runtime preview

1. Re-run the existing installed `document-transform@0.1.0` plugin flow and confirm enable/warm/execute/preview/commit behavior is unchanged.
2. Exercise two different plugin IDs with deliberately slow transforms in a test fixture. Same-plugin requests must remain ordered, while the second plugin should no longer wait behind the first plugin's lane.
3. Fill one plugin's bounded lane and verify a run receives the typed Busy result rather than growing unbounded memory or blocking GPUI.
4. Run the new Automation host unit tests. In particular verify stale document revisions reject edits, old session handles do not become valid after clear, duplicate dynamic commands fail atomically, event overflow emits resync, storage remains vault-scoped, and complex/block YAML is rejected.
5. Do **not** expect `automation@0.1` plugins to install yet; the preview WIT is intentionally not activated in the manifest/runtime binding path.

## Known limitations

- Native Rust compile/fmt/clippy/tests/release build and macOS GPUI behavior remain unverified in this environment. This is the main reason for `PARTIAL`.
- The inherited Iteration-23 manual packaging source-audit assertion remains failing because the supplied baseline does not contain `.github/workflows/manual-packages.yml`; this unrelated release-policy issue was not changed.
- The Automation preview is **not** a public runtime promise yet. Live host calls for vault/workspace/UI are not wired into the installed-plugin ABI until prompt suspension, disable/vault-close/quit cancellation, timeout accounting, no-cycle/no-lock behavior, and conformance tests pass.
- P2B metadata query/collection UI, P2C network/secrets/external grants/scheduler, and P3 Obsidian JS/QuickJS are deferred by the supplied research and were not silently added.
- Frontmatter writes deliberately support only a source-preserving top-level scalar subset. Complex YAML returns `Unsupported` until the dedicated mutation spike justifies a broader safe subset.
- Loose mode is session-local in this iteration; no new persisted setting was added without an established preferences/product contract.
- The immediate Global Search tranche is filename/path navigation feedback, not a second full-text authority. FTS5 remains authoritative for note content.
- Semantic Smart Search S5+ remains deferred by the Smart Search v2 stop-point; this iteration does not add Core Spotlight/MiniLM/ANN/provider abstractions.

## What matters for the next iteration

1. First run Rust 1.98/macOS `fmt`, `clippy -D warnings`, full workspace tests, SDK test, release build, and the manual rename/search/modal matrix. Any compiler/GPUI feedback should be fixed before expanding the Automation surface.
2. Add target-host concurrency tests around per-plugin lanes and complete the P2A topology gate: prompt/user wait suspension, cancellation on plugin disable/vault close/quit, timeout accounting, and no host/guest wait cycle.
3. Only after that topology evidence passes should the smallest real Automation imports be wired to existing app/domain workers; do not create parallel filesystem/editor truth or expose raw runtime IDs.
4. Exercise the five representative native ports from the research against the preview primitives and use the failures to decide the next API delta. Keep P2B/P2C/P3 separately gated.
5. Run the existing Smart Search evaluation/stress/correction resource gates from Iteration 27, including technical-token false positives and high-cardinality behavior, before further ranking/correction expansion.
