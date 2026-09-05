# InkVault Iteration 16 Report

**Status: PARTIAL**

**Baseline:** `inkvault-iteration-15-result.zip` (Iteration 15 current).  
**Iteration date:** 2026-09-05.  
**Scope:** fix the reported Iteration 15 warnings; implement a maintainable local plugin platform slice, Rust mini-SDK, local install/enable/disable/uninstall UX, host-rendered plugin commands, and a Markdown Cleanup reference plugin following `docs/architecture/inkvault-plugins-markdown-cleanup-supplement-v2.md`.

`PARTIAL` is intentional. The requested source implementation is present, but this artifact environment has no `cargo`, `rustc`, `rustfmt`, `rustup` or `just`, is Linux rather than the release-driving macOS Apple Silicon environment, and cannot perform Developer ID signing/notarization. In addition, the root `Cargo.lock` is still the Iteration 15 lockfile and is known stale after adding the new workspace crates/Wasmtime/pulldown-cmark dependencies. Native compile/test/build claims would therefore be false; the exact follow-up commands are listed below.

## Что сделано

### 1. Мини-фиксы по `obs15-warn.md`

- Removed the obsolete `MinimapSnapshot::visual_start_ratio_for_source_line`, `visual_end_ratio_for_source_line`, and `source_line_for_visual_ratio` wrappers. Iteration 15 now consumes the exact visual-row/source mapping directly, so retaining unused ratio wrappers only created dead-code noise.
- Removed unused `PreparedImage.source`. Exact source-range ownership remains in the display/projection run used for reveal/hit-testing; duplicating it on the prepared render DTO was unnecessary.
- No `#[allow(dead_code)]` suppression was added.

### 2. Plugin-neutral host safety seam

- Added public `SourceTextEdit` and typed `BatchEditError` in core.
- Added `EditorAdapter::apply_batch_as_transaction(expected_revision, edits)`:
  - checks the expected revision before mutation;
  - validates range order, bounds and UTF-8 boundaries;
  - rejects overlap/unsorted plans before mutation;
  - applies the complete plan as one editor transaction and therefore one Undo step;
  - preserves/moves the existing cursor/selection deterministically;
  - leaves normal Dirty/autosave/conflict ownership in the existing document/app path.
- Added regressions for exact Undo, stale plans, overlapping plans and non-UTF-8 boundaries.

This seam is useful even if the WASM runtime is later disabled or replaced.

### 3. Experimental `DocumentTransform` plugin core

- Added canonical `wit/document-transform.wit` implementing the supplement's one-shot v0.1 contract: immutable source value in, bounded edit proposal out.
- Guest does **not** receive `DocumentId`, `Revision`, editor/vault handles or direct mutation authority.
- App creates trusted `TransformInvocation` and `TransformPlan`; document identity/revision/plugin command provenance comes from host state, never guest output.
- All v0.1 transforms go through a generic preview and revision check before apply.

### 4. Isolated plugin runtime

Added `crates/plugin-runtime`:

- depends on Wasmtime/WASI only; no GPUI, `inkvault-core`, `inkvault-app`, or search-index dependency;
- pins Wasmtime/wasmtime-wasi `48.0.1` in the workspace;
- uses Component Model generated bindings for the exact v0.1 WIT world;
- defaults to a Pulley target for the developer-preview path; `NativeCranelift` remains an explicit alternative, not an automatically accepted production fallback;
- creates a fresh Store per invocation;
- finite Store memory/resource limits;
- compute fuel and Component hostcall fuel;
- bounded input/output/edit/warning sizes matching the v2 starting caps;
- empty-authority WASIp2 context: no inherited environment, preopened vault/filesystem, stdio, TCP/UDP or name lookup;
- component cache for repeat command execution;
- typed runtime failure mapping for load/link/trap/compute/memory/policy/guest errors;
- validation/instantiation is available before a plugin is marked enabled.

Execution is owned by a bounded, serial `inkvault-plugin-runtime` worker thread. GPUI foreground only snapshots/enqueues and later validates/applies the result. This intentionally keeps P0/P1 scheduling simple for a 1–2 person team.

Important threat-model limitation: in-process Wasmtime is a capability/data-authority boundary for normal plugin faults; it is not claimed as process isolation against a runtime exploit. Also, fuel/epoch-style compute interruption is not a complete wall-clock guarantee if guest execution blocks in a host/WASI call. V0.1 has no custom live host RPC, but the standard WASIp2 linker still exists and must be part of native P0 verification.

### 5. Local plugin package/install lifecycle

Added the app-owned plugin store and catalog:

- user can select either a compiled `.wasm` component with adjacent `plugin.toml`, or a package directory containing one component;
- strict small manifest subset: id/name/version/API/kind and document-transform command contributions;
- exact API profile `inkvault:document-transform@0.1.0`;
- bounded manifest/component sizes;
- WebAssembly magic validation before copy;
- source symlinks rejected, including manifest/component inputs;
- path-safe plugin IDs prevent installed-root escape;
- package is copied into InkVault app-data through a staging directory and atomic rename;
- installed bytes are immutable until explicit uninstall/reinstall;
- new installs are disabled by default;
- enable first validates/instantiates the **installed copy** against the runtime/WIT world, then writes the enabled marker;
- disable immediately removes host contributions from the active catalog;
- uninstall renames out of the installed location before recursive removal;
- malformed installed packages are skipped with catalog warnings rather than blocking the app/vault.

### 6. Settings and activity-rail UX

The existing Settings plugin mocks are now functional:

- **Core Plugins** explains the experimental host/runtime boundary;
- **Community Plugins** has **Install local plugin**;
- installed plugins show version/state/commands;
- Enable / Disable / Remove are wired to the real store;
- enabled commands can be run from the plugin card;
- manifest commands with `activity-rail = true` become host-rendered buttons in the left activity rail;
- no guest-controlled GPUI/DOM/custom view is exposed;
- only one document transform is accepted at a time for the first version;
- result is discarded if the plugin was disabled/removed while it ran;
- result is discarded if the target document/revision is stale;
- three repeated failures trip a session circuit breaker; explicit disable → enable clears it;
- a pending preview is invalidated if the corresponding contribution disappears.

### 7. Rust mini-SDK

Added standalone `sdk/rust/inkvault-plugin-sdk`:

- deliberately small value types (`TransformInput`, `TextEdit`, warnings/errors/output), line ending enum and `DocumentTransform` trait;
- author-side bounded output/range/UTF-8/overlap validation helper;
- no InkVault core/app/GPUI/runtime authority types;
- no dependency required by the SDK itself;
- `sdk/wit/document-transform.wit` is byte-identical to the canonical WIT;
- README explains the authoring boundary and points to the reference plugin.

The SDK/WIT profile is experimental v0.1, not an external ABI compatibility promise yet.

### 8. Markdown Cleanup reference plugin

Added a complete community-style example under `plugins/markdown-cleanup`:

- its own `Cargo.toml`, `Justfile`, README, `plugin.toml`, WIT copy and guest source;
- standalone workspace so a new plugin author can build it independently from the host workspace;
- pins `wit-bindgen = 0.59.0`;
- dogfoods `inkvault-plugin-sdk` rather than private app/core APIs;
- exposes `markdown.cleanup.normalize` and `markdown.cleanup.simplify`;
- Normalize is contributed to the left activity rail;
- `just setup`, `just test`, and `just build` produce the manually installable `dist/markdown-cleanup.wasm` plus manifest when run in a Rust-equipped environment.

Added runtime-independent `crates/markdown-cleanup` using `pulldown-cmark 0.13.4` source ranges. It does not become InkVault's authoritative Markdown parser.

Current v0.1 behavior:

- **Normalize:** conservative prose horizontal-space cleanup and unordered-list marker normalization;
- preserves hard-break semantics;
- protects fenced/inline code, YAML metadata, tables, raw HTML and math;
- idempotence regressions included;
- **Simplify:** explicitly lossy and always previewed; bounded first subset includes heading/emphasis/strong/strikethrough/highlight delimiter cleanup, inline Markdown link label preservation, and Markdown data-URI image removal;
- data URI handling is syntax/range based: raw HTML and protected regions are not scanned/re-written.

The reference plugin is intentionally small. It proves the install → enable → run → preview → one-Undo → disable/remove chain without expanding v0.1 into vault/network/settings/arbitrary-UI APIs.

### 9. Architecture/docs/audit integration

- Added ADR-0006 for the experimental developer-preview activation boundary.
- Added an Iteration 16 plugin implementation note.
- Bundled the supplied v2 plugin research unchanged under `docs/architecture/`.
- Updated README, CHANGELOG, ADR index, root Justfile and source audit.
- Updated cargo-deny's allowed SPDX expressions for Wasmtime's pinned `Apache-2.0 WITH LLVM-exception` license.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `Cargo.toml` | Adds `markdown-cleanup` and `plugin-runtime` workspace crates plus pinned Wasmtime/WASI/pulldown-cmark dependencies. |
| `Justfile` | Adds author-facing SDK/sample plugin test/build recipes. |
| `README.md` | Documents Iteration 16 plugin status and reference-plugin build/install path. |
| `CHANGELOG.md` | Iteration 16 change record and native-verification limitation. |
| `deny.toml` | Allows pinned Wasmtime's SPDX license expression. |
| `crates/app/Cargo.toml` | Adds app dependency on `inkvault-plugin-runtime`. |
| `crates/app/src/main.rs` | Registers the app plugin module. |
| `crates/app/src/minimap/model.rs` | Removes the three reported obsolete dead-code ratio helpers. |
| `crates/app/src/ui/editor_block.rs` | Removes the reported unused `PreparedImage.source`. |
| `crates/app/src/platform/paths.rs` | Adds a user path prompt suitable for selecting a local plugin file/directory. |
| `crates/app/src/plugins/mod.rs` | Plugin app-layer exports. |
| `crates/app/src/plugins/manifest.rs` | Strict bounded v0.1 manifest parser/validator and tests. |
| `crates/app/src/plugins/store.rs` | App-owned install/discover/enable/disable/uninstall lifecycle and path/symlink/immutability tests. |
| `crates/app/src/plugins/transform.rs` | Trusted invocation/plan DTOs plus guest-output safety validation/preview helpers. |
| `crates/app/src/plugins/worker.rs` | Bounded serial plugin runtime worker and diagnostics boundary. |
| `crates/app/src/ui/window.rs` | Functional plugin Settings UX, activity-rail contributions, execution lifecycle, stale/fault/preview/apply handling. |
| `crates/core/src/document/transform.rs` | Generic source-edit and batch-error types. |
| `crates/core/src/document/mod.rs` | Exports the transform seam. |
| `crates/core/src/document/editor_adapter.rs` | Revision-guarded one-transaction batch apply + Undo/stale/range tests. |
| `crates/plugin-runtime/Cargo.toml` | Isolated runtime dependency boundary. |
| `crates/plugin-runtime/src/lib.rs` | Wasmtime Component host, resource/fuel/output caps, empty-authority WASI state and typed errors. |
| `crates/markdown-cleanup/Cargo.toml` | Runtime-independent transform engine crate. |
| `crates/markdown-cleanup/src/lib.rs` | Source-range Normalize/Simplify engine and protected-range/idempotence/data-URI regressions. |
| `wit/document-transform.wit` | Canonical experimental v0.1 one-shot DocumentTransform contract. |
| `sdk/wit/document-transform.wit` | Exact SDK copy of canonical WIT. |
| `sdk/rust/README.md` | Rust authoring instructions. |
| `sdk/rust/inkvault-plugin-sdk/Cargo.toml` | Tiny standalone Rust SDK manifest. |
| `sdk/rust/inkvault-plugin-sdk/src/lib.rs` | Public author-side value types/trait/validation helper. |
| `plugins/markdown-cleanup/Cargo.toml` | Standalone example plugin manifest/dependencies. |
| `plugins/markdown-cleanup/Justfile` | `setup` / `test` / `build` / `clean` author workflow. |
| `plugins/markdown-cleanup/README.md` | Build, manual install, enable/run/disable/remove instructions. |
| `plugins/markdown-cleanup/plugin.toml` | Example plugin identity and command/activity-rail contributions. |
| `plugins/markdown-cleanup/src/lib.rs` | SDK implementation and WIT guest adapter. |
| `plugins/markdown-cleanup/wit/document-transform.wit` | Exact plugin-local WIT copy. |
| `docs/adr/0006-experimental-document-transform-plugin-runtime.md` | Records developer-preview scope, safety ownership, runtime choice and remaining production gate. |
| `docs/adr/README.md` | Adds ADR-0006 to index. |
| `docs/architecture/inkvault-iteration-16-plugin-platform.md` | Concise implemented topology/package/SDK/manual-flow note. |
| `docs/architecture/inkvault-plugins-markdown-cleanup-supplement-v2.md` | Supplied plugin research kept with the repo as iteration authority/reference. |
| `docs/build/verification.md` | Prepends the current Iteration 16 native lock/compile/plugin/P0 verification commands so the repo verification entrypoint is no longer stale. |
| `scripts/source-audit.sh` | Adds Iteration 16 structural regressions and updates an older rail declaration guard for the now-mutated rail builder. |
| `docs/iteration_reports/inkvault-iteration-16-report.md` | This bundled iteration report. |

`Cargo.lock` is deliberately **not** listed as changed: it remains byte-identical to the Iteration 15 baseline and is therefore stale for the newly added manifests. It must be regenerated and reviewed in the native connected verification environment.

## Важные архитектурные решения

1. **Core owns truth and safety; plugins own optional behavior.** No plugin can mutate the editor directly.
2. **One mutation path.** Guest output is only a proposal; host validates it, creates trusted plan state and applies one revision-guarded editor transaction.
3. **One-shot v0.1 WIT.** No live `document` resource, no `snapshot()` host callback, no `apply-edits()` import, no core object handles.
4. **Separate runtime crate, but no crate theater.** Wasmtime is isolated in one `plugin-runtime`; app owns orchestration/UI, core owns generic transaction correctness.
5. **Simple P0/P1 scheduler.** One bounded serial worker is deliberate until measured community workloads justify more complexity.
6. **Host-rendered UI only.** Manifest commands and rail buttons are declarative. No arbitrary GPUI/DOM/CSS surface.
7. **App-owned installed copy.** Selected Downloads/dev files are input only; the app executes its validated copied artifact and requires remove/reinstall for byte replacement.
8. **All document transforms preview in v0.1.** Guest cannot assert that its operation is safe/non-destructive.
9. **Cleanup semantics are runtime-independent.** The pure engine can be tested without Wasmtime and avoids making a plugin runtime the Markdown authority.
10. **Developer preview != production P0 PASS.** Pulley is the current first candidate, but signed/notarized/Gatekeeper and performance evidence remain required before claiming production activation. Cranelift/JIT entitlement is not pre-approved.
11. **In-process WASM is not a hostile-code process sandbox.** Marketplace/hostile-input promises remain out of scope until a separate threat-model review.
12. **No general capability framework yet.** The first useful contract is only `document.transform(current immutable input)`; storage/network/vault/workspace/settings APIs wait for concrete workloads.

## Checks

| Команда / проверка | Статус | Причина / результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | passed | Shell syntax valid. |
| `./scripts/source-audit.sh` | passed | `SUMMARY: PASS=335 FAIL=0`. Structural/source-level audit only; not a Rust compiler/runtime substitute. |
| canonical WIT `cmp` against SDK + sample copies | passed | All three WIT files are byte-identical. |
| supplied supplement `cmp` against bundled architecture copy | passed | Bundled v2 research file is byte-identical to the supplied document. |
| Python `tomllib` parse of root/new Cargo manifests, plugin TOML and `deny.toml` | passed | Static TOML syntax check only. |
| Rust delimiter/lexical structural scan | passed | 121 Rust files scanned; no unmatched delimiter/string/comment structure found. This is not a compiler. |
| direct Tokio source dependency scan outside docs/lock | passed | No direct Tokio use in application/plugin source/manifests. `wasmtime-wasi` may still bring Tokio transitively, as the research permits only if actual WASIp2 authoring/runtime requires it. |
| warning-symbol source scan | passed | Reported minimap helpers and `PreparedImage.source` no longer exist in their warning-producing locations. |
| changed/new source/config trailing-whitespace scan | passed | 31 changed/new source/config/WIT files checked; no trailing spaces/tabs. Historical/reference Markdown hard-break whitespace was intentionally not globally normalized. |
| root `Cargo.lock` consistency | **failed** | Static check: lock is unchanged from Iteration 15 and contains no `inkvault-plugin-runtime`, Wasmtime or pulldown-cmark package entries. It must be regenerated before any `--locked` native check. |
| `cargo generate-lockfile` | not-run | `cargo` is absent in this artifact environment. |
| `cargo fmt --all --check` | not-run | `cargo`/`rustfmt` absent. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | not-run | Rust toolchain absent; current lock is known stale. |
| `cargo test --workspace --locked` | not-run | Rust toolchain absent; current lock is known stale. |
| `cargo deny check` | not-run | `cargo`/`cargo-deny` absent; new dependency graph cannot be resolved here. |
| `cargo build -p inkvault-app --release --locked` | not-run | Rust toolchain absent; current lock is known stale. |
| `cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml` | not-run | Cargo absent. |
| `just --justfile plugins/markdown-cleanup/Justfile test` | not-run | `just`/Cargo absent. |
| `just --justfile plugins/markdown-cleanup/Justfile build` | not-run | `just`, Rust target and Cargo absent. |
| real local plugin install/enable/run/Undo/disable/remove | not-run | Requires compiled sample component and GPUI/macOS runtime. |
| `just package-macos` + signing/notarization/Gatekeeper | not-run | Environment is not macOS and has no Apple signing credentials/toolchain. |

## Точные команды build / test / run

Run these first on the project macOS Apple Silicon verification machine from the repository root:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0

# Iteration 16 added dependencies; repair the intentionally stale artifact lock first.
cargo generate-lockfile
cargo fetch --locked

git diff -- Cargo.lock

./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --release --locked
```

Build and test the Rust SDK/reference plugin:

```bash
cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml

cd plugins/markdown-cleanup
just setup
just test
just build
file dist/markdown-cleanup.wasm
cd ../..
```

Run InkVault against a disposable test vault:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-test-vault
```

For release/P0 packaging evidence after normal checks are green:

```bash
cargo install cargo-packager --version 0.11.8 --locked
MACOSX_DEPLOYMENT_TARGET=15.0 cargo packager --release

APP_PATH="$(find target/packages -maxdepth 2 -name '*.app' -print -quit)"
DMG_PATH="$(find target/packages -maxdepth 2 -name '*.dmg' -print -quit)"
test -n "$APP_PATH"
test -n "$DMG_PATH"
codesign --verify --deep --strict --verbose=2 "$APP_PATH"
spctl --assess --type execute --verbose "$APP_PATH"
xcrun stapler validate "$APP_PATH"
```

The existing release workflow additionally imports the Developer ID identity and invokes the configured packager notarization flow. Do not count an unsigned developer build as closing P0.

## Manual verify — exact UX path

Use a disposable vault and the built `plugins/markdown-cleanup/dist` package.

1. Open **Settings → Community Plugins**.
2. Click **Install local plugin** and select either:
   - `plugins/markdown-cleanup/dist/markdown-cleanup.wasm`, or
   - the `plugins/markdown-cleanup/dist` directory.
3. Verify the plugin appears **Disabled** immediately after install and no Markdown Cleanup rail action is exposed yet.
4. Click **Enable**. Expected: installed component validates against v0.1 WIT; status becomes Enabled; Normalize rail contribution appears.
5. Open a Markdown fixture containing prose with repeated spaces, `*`/`+` list markers, code, raw HTML, a table, math, a Markdown link and a Markdown data-URI image.
6. Run **Clean Markdown: Normalize** from the left activity rail. Expected: no immediate mutation; a generic before/after plugin preview appears.
7. Cancel once. Expected: source remains byte-identical.
8. Run Normalize again and Apply. Expected: only conservative Normalize edits are applied and the note becomes Dirty through the normal path.
9. Press Undo once. Expected: the complete plugin transformation returns to the exact pre-apply source in one Undo step.
10. Run **Clean Markdown: Simplify** from the plugin card. Verify raw HTML/code/table/math remain protected and Markdown-only data-URI behavior is shown only in the lossy preview.
11. Start a transform, edit the note before its result is accepted/applied, and verify the stale result/preview cannot mutate the newer revision.
12. Start a transform and disable/remove the plugin before it finishes; verify its returned result is discarded and rail contribution disappears.
13. Disable the plugin normally; verify commands are unavailable and rail contribution disappears without affecting note open/save/search/Git.
14. Re-enable; verify contribution returns.
15. Remove the plugin; verify installed entry/contributions disappear and the app/vault remains usable.
16. Negative package checks: try a symlinked `.wasm`, path-like/invalid plugin id, >32 MiB component, wrong WIT world and malformed Wasm; all must fail closed without blocking vault startup.
17. Trigger a plugin fault three times; verify session circuit breaker blocks further runs until explicit Disable → Enable.

## P0 measurements still required before production activation

On the actual M2-class/macOS release host, record at minimum:

- Pulley cold component load/compile/instantiate;
- warm no-op p50/p95;
- 1 MiB cleanup p50/p95;
- 5 MiB cleanup p50/p95;
- peak RSS / guest linear memory;
- output-copy/lift cost;
- intentional infinite compute loop interruption;
- memory-limit trap and successful subsequent invocation;
- signed/notarized/Gatekeeper execution of no-op and cleanup component;
- release binary-size and clean-build-time delta;
- actual component import graph / WASIp2 need / transitive Tokio graph.

Only after those measurements should ADR-0006 be promoted from the current developer-preview boundary to a production P0 PASS.

## Известные ограничения

- **Root `Cargo.lock` is stale.** This is the largest immediate verification blocker in the artifact. Regenerate/review it before `--locked` commands.
- No Rust compiler was available here, so Wasmtime/wit-bindgen/GPUI API usage still needs real compiler validation even though the code was checked against current upstream API documentation and static structure.
- No real `.wasm` was produced in this environment; no generated `target/` or `dist/` artifacts are bundled.
- No macOS GPUI manual run was possible.
- No signed/notarized/Gatekeeper P0 smoke or performance budget measurement was possible.
- Standard WASIp2 synchronous host surface can contain blocking operations. V0.1 deliberately has no custom live host imports, but the current in-process worker/fuel model is not advertised as a hard end-to-end wall-clock timeout.
- V0.1 supports only document-transform plugins. There is intentionally no marketplace, remote update, arbitrary plugin UI, generic plugin settings/storage, vault/filesystem API, network/secrets, event subscriptions or Obsidian JS adapter.
- The manifest parser is intentionally a tiny strict profile, not a general TOML configuration framework.
- The Rust SDK/WIT v0.1 is experimental and can change with the app before an external compatibility profile is declared.
- Markdown Cleanup Simplify intentionally implements a bounded first lossy subset; reference-style link/endnote rewriting and broader wikilink flattening are not silently guessed in v0.1.
- The P0/P1 scheduler is one serial worker. It should only become a pool after measured community workloads justify the complexity.

## Что важно следующей итерации

1. **First priority:** regenerate/commit `Cargo.lock` and run compiler/fmt/clippy/workspace + standalone SDK/sample tests on macOS; fix any exact Wasmtime/wit-bindgen/GPUI compile diagnostics rather than expanding the API surface.
2. Build the sample component and exercise the complete Settings/rail install → enable → preview → one-Undo → disable → remove chain with a disposable vault, including stale/fault/symlink cases.
3. If those are green, collect the supplement P0 Pulley packaging/performance/memory/import-graph evidence. Do not add marketplace/Obsidian/arbitrary UI before this gate is understood.
