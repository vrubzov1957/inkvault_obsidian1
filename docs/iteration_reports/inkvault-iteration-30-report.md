# InkVault — Iteration 30 report

**Date:** 2026-09-09  
**Status:** **PARTIAL** — all compiler/Clippy diagnostics supplied so far, including the later private `ReadAloudState::audible` construction error, are repaired in this current tree. The reported Edge one-sentence/stalled-session behavior, synthesis-wait visibility, speech cleanup and Activity Rail section/reorder requirements are implemented in source with focused tests/audits. This artifact host still has no Rust 1.98/Cargo/rustfmt/Clippy toolchain and cannot run the target GPUI/audio/network UI, so a fresh native compile/Clippy run and real Edge smoke cannot honestly be marked passed here.

## Inputs and authority

| Input | Role in this iteration |
|---|---|
| `obs_v29.zip` | **Original Iteration-30 baseline.** The first Iteration-30 implementation was derived from this repository. |
| prior `inkvault-iteration-30-result.zip` | **Current for this same-iteration test/fix pass.** The follow-up changes below amend that artifact rather than starting Iteration 31. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, existing ADRs | **Architecture constitution.** |
| `docs/architecture/inkvault-foundation-research-v2.md` | Foundation research/reference inside the baseline. |
| `docs/architecture/inkvault-obsidian-api-compatibility-research-v2.md` | Normative plugin/API compatibility research for the requested review. |
| `nexus_v130.zip` | **Reference only** for GPUI list/render hot-path comparison; no Nexus architecture/code was merged wholesale. |
| `render_research1.md` | **Reference only** for the editor hot-path/root-cause direction. |
| `edge_tts.zip` | **Reference only** for the Edge Read Aloud protocol mechanics used by the provider adapter. |
| `inkvault-tts-read-aloud-plugin-supplement-v1.md` | TTS architecture decision basis/reference. The copy in `docs/architecture/` is preserved byte-for-byte in the result. |
| `obs29_ci_logs.zip` | CI failure evidence/reference. |
| `obs_v26_screen.png` | Visual reference only. |
| `it30errors.md` | **Target-host compiler/Clippy evidence for the Iteration-30 repair pass.** It reports the GPUI stateful-element API mistakes, two warnings, and Rust 1.98 Clippy findings fixed below. |

I also read the recent iteration reports before changing the tree. The Iteration-28 “plugin demonstration” was **not a search plugin**: it referred to the bounded Automation/P2A preview and the existing Markdown Cleanup sample. Search remains a native InkVault subsystem. Therefore this iteration deliberately **does not add a fake/search demo plugin**.

## What was done

### 0. Target-host compiler/Clippy repair pass

The user's real Rust 1.98 run exposed issues that the source-only validation in the first Iteration-30 package could not catch. This pass fixes every diagnostic present in `it30errors.md` while keeping the same architecture and dependency graph:

- The four clickable Read Aloud setting rows now receive stable GPUI element IDs before `.on_click`. In this pinned GPUI surface, that transition turns the plain `Div` into the stateful element type that owns click behavior.
- The Read Aloud sidebar scrolling container likewise receives a stable ID before `.overflow_y_scroll`, matching the repository's existing scroll-surface convention.
- Removed the unused `Window` import from `editor_viewport_paint.rs`.
- `spawn_audio_player` explicitly consumes the Linux-only `extension` parameter on non-Linux targets, eliminating the macOS/Windows unused-variable warning without weakening warnings globally.
- PCM alignment validation uses Rust 1.98's `usize::is_multiple_of`, as required by `clippy::manual_is_multiple_of`.
- Speech chunk splitting uses a single let-chain, eliminating both `clippy::collapsible_if` findings without changing the segmentation condition.

No `#[allow]` was added for the reported Clippy findings, no dependency changed, and no unrelated renderer/TTS behavior was rewritten. Because Cargo is still absent from this artifact host, the corrected tree requires a target-host rerun of the native gates; the report does not claim that rerun as passed.

### 0.1. Second target-host/runtime follow-up — Read Aloud and Activity Rail

The next target test exposed one additional compiler error plus product/runtime behavior that source-only validation had not exercised. This same Iteration-30 tree now addresses all of it:

- The `ReadAloudState` construction in `WorkspaceWindow` no longer uses struct update syntax across the module-private `audible` field. A `ReadAloudState::with_follow` constructor preserves that invariant and fixes `E0451` without widening field visibility.
- `ReadAloudState::start` validates the requested segment before mutating the live session. A failed/empty restart therefore cannot leave an old plan in a false `Preparing` state. Caret-at-end/trailing-blank starts fall back to the last readable sentence rather than producing `start_index == segments.len()`.
- Root cause of the one-sentence behavior was the old worker contract: every new `Speak` request called `stop_current`, so attempting to queue the next sentence necessarily cancelled the active/pending one. Read Aloud now uses an ordered bounded queue, allows **2 provider syntheses in flight**, and keeps **2 following segments prefetched**. Prepared audio is stored by segment index and only the expected segment may start, so network completion order cannot reorder speech. Stop/new generation discards waiting/prepared work and worker controls are serviced before late synthesis publication.
- The existing `Preparing` surface is now explicit user feedback: sidebar and floating controls show **“TTS request in progress · waiting for <provider> synthesis…”** until an audio child actually starts. Highlight/follow still starts only from the audible `Started` event. Pausing while synthesis is pending pauses future playback instead of restarting the plan.
- Speech projection now reuses the existing Reading `DisplayMap` rather than maintaining a second ad-hoc Markdown stripper. YAML, fenced code, hidden link destinations, image syntax and Markdown delimiters are not sent to TTS; escaped formatting markers and simple inline HTML tags are cleaned. List/task/ordered items remain independent speech segments but their visual bullet/number/task markers are not pronounced. Prose colons are normalized to `.` for a clearer pause while clock separators (`12:30`) and URI schemes (`https://`) are preserved.
- Activity Rail rendering is now structurally split: built-in/System actions render first, then a subtle horizontal separator, then Community Plugin commands. Reordering is drag-based and section-local; a system item can never be dropped into Community Plugins or vice versa. Stable system and `plugin-id::command-id` order keys are stored separately in app settings (schema 7), normalized/deduplicated, and restored after restart; disabled plugin contributions retain their relative persisted slot while other visible items are reordered.

This is a minimal completion of the existing ADR/supplement direction: it does not move playback/UI/network authority into WASM and does not add another parser or async runtime.

### 1. Editor scroll render hot path: move ordinary shaped rows behind one viewport paint boundary

The Iteration-29 baseline still rebuilt row-level GPUI paint trees for materialized rows while scrolling. The supplied Nexus/reference and render research point to the same narrow optimization: keep virtualization/list ownership, but stop giving already-shaped static rows their own paint boundary every frame.

Iteration 30 wires the previously non-authoritative/dead batching direction into the real editor surface:

- `ListState` remains the scrolling/virtualization authority.
- `EditorSurface` owns a retained `ViewportScene`; its row-record vector is cleared while retaining capacity instead of being recreated each scroll render.
- Eligible ordinary, single-line, already-shaped text rows register geometry + `Arc<ShapedLine>` in prepaint-only placeholders.
- Ordinary physical line numbers use the same retained viewport scene.
- One sibling viewport canvas paints those recorded text/number runs under an explicit content clip/mask.
- Code rows, wrapping/dynamic rows, caret, selections, search highlights, Read Aloud highlight, images and other rich paths remain on the existing row-owned path.
- No second scroll state, coordinate system, text shaper or document authority was introduced.

This is intentionally the minimum architecture-compatible transfer of the Nexus technique rather than a renderer rewrite. It removes repeated **per-static-row paint construction** from the scroll hot path, but the target 30–40% CPU number is **not claimed** until the same target-machine profile is rerun.

### 2. Obsidian-compatible plugin API review and Wasmtime binding model

The compatibility review is recorded in `docs/architecture/inkvault-iteration-30-plugin-api-review.md`.

Key conclusions/actions:

- The existing P2A/Automation surface remains gated by ADR-0016 and the compatibility research's lifecycle/topology gates. TTS is a separate bounded provider profile, not a back door to generic Obsidian APIs.
- Search remains native; no search plugin was added because the Iteration-28 demo was not search.
- Wasmtime component bindings are now explicitly split by **public WIT world**:
  - private `document_transform_bindings` → `document-transform-plugin`;
  - private `tts_provider_bindings` → `tts-provider-plugin`.
- The runtime has an API-aware component validator rather than assuming every component exports the document-transform world.
- Enabling a TTS component invokes typed `providers()` metadata and cross-checks exported provider IDs/names/defaults/capabilities against `plugin.toml`; the manifest cannot silently claim a different provider surface than the component actually exports.
- Future public plugin profiles should follow the same pattern: their own WIT world, private bindgen module, typed validator and bounded host authority. A mega-world/mega-bindgen namespace was not introduced.

The explicit `world: "document-transform-plugin", path: "../../wit/document-transform.wit"` form reported by the user is therefore valid for that world; what was missing was an equivalent **separate** binding/profile for TTS, not removal of the explicit world.

### 3. Read Aloud is now a real host-integrated TTS plugin surface

The Iteration-29 guest component already had provider request/response mechanics, but the host could not invoke those providers end-to-end and the UI exposed no useful provider/settings surface. Iteration 30 completes the host-side product path in source.

#### Typed TTS runtime and declarative transport

`crates/plugin-runtime` now exposes typed TTS provider discovery, `prepare` and `finish` calls with bounded DTOs and validation. The canonical WIT/SDK/sample-plugin copies are kept byte-identical.

The host executor in `crates/app/src/plugins/tts_host.rs` owns authority:

- validates relative paths and exact manifest origin selection;
- HTTP is host-executed through a bounded platform `curl` subprocess, no redirects, explicit timeout/body caps, and secrets/headers go through a private temporary config/header file rather than command-line arguments;
- WebSocket is host-executed with `tungstenite` + rustls native roots, no redirects, bounded frame/message/result sizes and a completion marker;
- guest WASM receives no raw socket, filesystem, audio device or credential-store handle;
- credentials are stored/read through host OS facilities (macOS Keychain, Linux Secret Service via `secret-tool`, Windows PasswordVault bridge);
- generated audio is ephemeral and handed to a platform player; no persistent note-derived audio cache is introduced.

The Edge adapter uses the supplied `edge-tts` mechanics (trusted token/GEC request shape, speech config + SSML framing, `Path:turn.end` completion). It is explicitly treated as an unofficial provider whose protocol may change. Gemini request/response handling is scoped to the current Interactions TTS audio response shape; OpenAI and loopback OpenAI-compatible profiles remain bounded provider adapters.

#### User-facing UI independent of plugin commands

Read Aloud no longer depends on a plugin having commands:

- Activity Rail has a permanent host-owned **Read Aloud** entry.
- A Read Aloud sidebar lets the user choose System vs enabled TTS provider, provider voice/model, speed and Follow, and start/pause/resume/stop playback.
- A floating playback surface remains visible while reading.
- Community Plugins cards expose TTS provider contribution details, **Configure Read Aloud**, declared origins, credential slots with **Set from clipboard / Clear**, and **Forget TTS consent**.
- First outbound provider use opens explicit provider/origin consent before note text is sent; consent can be revoked.
- Disabling/removing the selected TTS provider stops it and falls back to System voice rather than leaving a dangling component identity.

#### Playback/highlight lifecycle correction

Remote synthesis is not treated as audible playback. The worker now emits a distinct `Started` event only after the system/audio child actually exists. The host:

- remains `Preparing` while provider synthesis is pending;
- begins current-sentence highlight/follow only after audible start;
- drops stale-generation synthesis completion so Stop/replacement cannot later start orphan audio;
- clears highlight on completion/edit invalidation;
- manual editor/minimap/scrollbar scrolling disables Follow instead of fighting the user.

Persistent Read Aloud settings originally moved the app settings schema from 5 to 6 for provider/voice/model/speed/style/follow/approved origins. This same-iteration follow-up moves schema 6 to 7 only to persist separate System and Community Plugin Activity Rail order keys. All stored strings/order keys are normalized without splitting UTF-8.

### 4. CI / packaging repair from the supplied Iteration-29 logs

The supplied logs showed both dependency/build drift and an old source-audit/manual-packaging mismatch. The current baseline already uses the compatible tree-sitter 0.26.13 line, so Iteration 30 does not re-upgrade it; instead CI now makes lockfile drift fail earlier and covers the plugin components that were previously outside the normal gate.

Changes:

- PR CI runs `cargo metadata --format-version 1 --locked` before native matrix work.
- A dedicated `plugin-components` job installs `wasm32-wasip2`, byte-compares canonical TTS WIT copies, tests SDK + Markdown Cleanup + Read Aloud, then builds both plugin components in release/locked mode.
- macOS release workflow is manual-only and uses explicit `cargo packager --config packager.json --release` plus locked metadata preflight.
- Added manual cross-platform packaging workflow for Linux, Windows and macOS portable/package outputs.
- Updated release docs and source-audit expectations to match the actual workflow policy.
- Restored real Unicode search fixture paths (`русский/...`) instead of the escaped archive artifact so the existing `gjhn` → `порт` acceptance data is valid again.

## Changed / new / renamed files

| Path | What and why |
|---|---|
| `.github/workflows/ci.yml` | Locked metadata preflight; dedicated SDK/sample/read-aloud WASIp2 component gate. |
| `.github/workflows/manual-packages.yml` | New manual Linux/Windows/macOS packaging workflow that source policy expected. |
| `.github/workflows/release-macos.yml` | Manual-only signed/package path; explicit packager config and locked preflight. |
| `CHANGELOG.md` | Iteration-30 summary. |
| `Cargo.lock` | Lock entries for bounded host WebSocket/TLS and macOS credential dependency. Must still be verified by Cargo on a Rust host. |
| `crates/app/Cargo.toml` | Adds bounded `tungstenite` TLS client and macOS `security-framework`. |
| `crates/app/src/plugins/manifest.rs` | TTS origins/secrets/providers schema + cross-profile validation. |
| `crates/app/src/plugins/mod.rs` | Registers host TTS integration. |
| `crates/app/src/plugins/read_aloud.rs` | Plugin/system playback state machine; fixes private-state construction via `with_follow`, transactional restart, ordered two-in-flight/two-ahead synthesis prefetch, control priority, stale-generation suppression and distinct audible-start lifecycle. |
| `crates/app/src/plugins/store.rs` | Enabled TTS-provider discovery/resolution. |
| `crates/app/src/plugins/tts_host.rs` | New host-owned bounded HTTP/WSS, credentials and ephemeral audio executor; repair pass also removes the target-specific unused `extension` warning without suppressing warnings globally. |
| `crates/app/src/ui/editor_viewport_paint.rs` | Retained viewport scene, static row/line-number placeholders, single overlay painter; repair pass removes the compiler-reported unused `Window` import. |
| `crates/app/src/ui/mod.rs` | Exposes the active viewport-paint module. |
| `crates/app/src/ui/window.rs` | Wires viewport painter and TTS UI; later repair adds synthesis-wait status, bounded prefetch dispatch, safe repeated start/pause behavior, fixed System/Community Activity Rail sections, drag reorder and persisted section-local order. Also retains the earlier GPUI stateful-element fixes. |
| `crates/core/src/session.rs` | Settings schema 7; existing Read Aloud preferences plus separate persisted System/Community Activity Rail orders with bounded UTF-8-safe normalization/deduplication. |
| `crates/core/src/speech.rs` | Replaces the ad-hoc TTS Markdown stripping path with Reading `DisplayMap` semantics; removes non-speakable Markdown/code/link/image syntax, preserves list-item boundaries, cleans escaped markers/inline HTML, normalizes prose colons, adds caret-at-end restart behavior and focused projection tests. Retains the Rust 1.98 clippy-clean chunk split. |
| `crates/plugin-runtime/src/lib.rs` | Separate document-transform/TTS bindgen worlds; typed TTS provider discovery/prepare/finish and API-aware validation. Repair pass uses `is_multiple_of` for PCM frame alignment per Rust 1.98 Clippy. |
| `plugins/read-aloud/src/lib.rs` | Mock, Edge, Gemini, OpenAI and loopback provider adapters + focused protocol/schema tests. |
| `plugins/read-aloud/wit/tts-provider.wit` | Canonical bounded TTS provider transport/profile contract copy. |
| `sdk/rust/inkvault-plugin-sdk/src/tts.rs` | Author-facing TTS DTO/helpers updated to current contract. |
| `sdk/wit/tts-provider.wit` | Canonical SDK WIT copy. |
| `wit/tts-provider.wit` | Canonical host WIT contract. |
| `docs/adr/README.md` | Correct ADR index and Iteration-30 activation decision. |
| `docs/adr/0019-read-aloud-wasm-provider-boundary.md` | Renamed from the duplicate-numbered old `0018-read-aloud-wasm-provider-boundary.md`; preserves the Iteration-29 provider-boundary decision under a unique number. |
| `docs/adr/0020-bounded-tts-provider-transport-and-host-ui.md` | New accepted decision activating bounded TTS transport/credentials/consent/UI/audio and per-world bindings. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Iteration-30 amendment for viewport paint boundary, bounded Read Aloud authority and section-local persisted Activity Rail ordering. |
| `docs/architecture/inkvault-iteration-30-plugin-api-review.md` | Requested Obsidian API / plugin binding review and search-demo conclusion. |
| `docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md` | **Preserved**, not rewritten; supplied research remains byte-identical and is included in the result archive. |
| `docs/iteration_reports/inkvault-iteration-29-report.md` | Historical ADR link corrected after resolving duplicate ADR numbering. |
| `docs/iteration_reports/inkvault-iteration-30-report.md` | This report. |
| `docs/release/cross-platform-packaging.md` | Aligns documented policy with PR CI + manual packaging/release workflows. |
| `fixtures/search-eval/corpus/русский/*.md` | Replaces escaped `#Uxxxx` archive paths with the intended Unicode fixture paths. |
| `scripts/source-audit.sh` | Iteration-30 architecture/UI/WIT/CI guards; updates schema/rail expectations and additionally guards private-state restart, bounded TTS prefetch, Reading-based speech cleanup and fixed Activity Rail section ordering. |

Removed/renamed artifacts are limited to the duplicate-numbered ADR path and the invalid escaped Unicode fixture directory; no alternate project archive was mixed into the baseline.

## Important architecture decisions

1. **Viewport optimization is a paint-boundary change, not a new editor/list architecture.** `ListState`, DisplayMap, source offsets, row layout and rich dynamic rendering remain authoritative.
2. **One WIT world → one private Wasmtime binding module + typed validator.** TTS does not reuse or widen the document-transform world.
3. **TTS plugin is a provider adapter, not a UI/network/audio authority.** Host owns source mapping, permissions, secrets, transport, playback, highlight and follow.
4. **Remote note text is consent-gated and origin-scoped.** A plugin cannot return an arbitrary destination outside its approved manifest origin.
5. **Provider manifest claims are checked against component-exported typed metadata at enable time.** This closes a manifest/component mismatch class without exposing a generic reflection surface.
6. **Automation/P2A gates stay in force.** TTS does not activate P2B/P2C/P3 or a generic Obsidian API surface. Search stays native.
7. **Audible state is distinct from synthesis state.** Highlight/follow publication occurs at actual player start, not request dispatch. Preparing is a visible provider-request wait state.
8. **Sentence synthesis is bounded and ordered, not serial.** Up to two provider requests run concurrently and two following segments are prefetched; only the expected segment may start playback, and generation changes invalidate old queued/prepared results.
9. **Speech projection reuses Reading semantics.** TTS does not create a second Markdown authority; it derives speakable source ranges from the Reading `DisplayMap` and applies only narrow speech-specific cleanup.
10. **Activity Rail sections are separate authorities.** System and Community Plugin order is persisted independently and the renderer always places the Community section below a fixed separator, so drag preferences cannot intermix the sections.
11. **No persistent TTS audio cache in this iteration.** Generated audio remains transient/private.

## Checks

| Command / check | Status | Reason / result |
|---|---|---|
| `bash scripts/source-audit.sh` | **passed** | `PASS=513 FAIL=0`; includes Iteration-30 render/WIT/TTS/CI guards plus the later private-state restart, two-ahead prefetch, speech-projection cleanup and Activity Rail section/order invariants. |
| Target-host `just dev` evidence from supplied `it30errors.md` | **failed on prior Iteration-30 artifact; repaired in current tree** | Reported 5 GPUI E0599 errors plus unused `Window`/target-specific `extension` warnings. The current repair adds required stateful IDs and removes both warnings; rerun is required on the Rust host. |
| Later target-host `just dev` `E0451` (`ReadAloudState::audible` private) | **failed on prior repair artifact; repaired in current tree** | `WorkspaceWindow` now calls `ReadAloudState::with_follow` instead of cross-module struct-update syntax; `audible` stays private. Native rerun is required. |
| Reported Edge one-sentence/stalled-session behavior | **source fix implemented; runtime re-smoke not-run here** | Ordered 2-in-flight/2-ahead synthesis queue, transactional restart, control prioritization and explicit Preparing/wait UI are implemented; real Edge/audio verification requires the target app/network. |
| Target-host `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` evidence from supplied `it30errors.md` | **failed on prior Iteration-30 artifact; repaired in current tree** | Reported `manual_is_multiple_of` and two `collapsible_if` findings. The current tree applies the compiler-suggested idioms without lint suppression; rerun is required on the Rust host. |
| Python `tomllib` parse of repository TOML | **passed** | 15 TOML files parsed. |
| PyYAML parse of `.github/workflows/*` | **passed** | 4 workflow YAML files parsed. |
| `bash -n` over repository/plugin shell scripts | **passed** | No shell syntax error. |
| `python3 -m py_compile` over repository Python scripts | **passed** | No Python syntax error; generated `__pycache__` is removed before packaging. |
| `cmp wit/tts-provider.wit sdk/wit/tts-provider.wit` + plugin WIT | **passed** | All three canonical TTS WIT copies are byte-identical. |
| `cmp docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md <supplied-file>` | **passed** | Supplied supplement is preserved byte-for-byte. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed on this artifact host. This is especially important because `Cargo.lock` was updated without native Cargo regeneration here. |
| `cargo fmt --all --check` | **not-run** | `rustfmt` / Rust toolchain absent. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Cargo/Clippy absent. |
| `cargo test --workspace --locked` | **not-run** | Cargo/Rust absent. |
| `cargo deny check` | **not-run** | Cargo/toolchain absent. |
| standalone SDK/Markdown Cleanup/Read Aloud `cargo test --locked` | **not-run** | Cargo/Rust absent. CI now runs these. |
| Markdown Cleanup + Read Aloud `wasm32-wasip2 --release --locked` builds | **not-run** | Rust/target unavailable here. CI now runs these. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | Cargo/Rust unavailable. |
| GPUI Read Aloud UI/manual audio/network/credential smoke | **not-run** | No compiled GPUI app, target OS UI, credentials or provider network session on this host. |
| target scroll CPU profile against the same long note | **not-run** | Requires the user's target build and the same Activity Monitor/Instruments scenario; no 30–40% claim is made without measurement. |

No compiler result is being substituted with the source audit: the audit proves repository invariants/textual wiring only, not Rust type correctness or runtime behavior.

## Exact build / run commands

Run from repository root on a target development machine with Rust 1.98:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup target add wasm32-wasip2 --toolchain 1.98.0

cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
bash scripts/source-audit.sh

cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml --locked
cargo test --manifest-path plugins/markdown-cleanup/Cargo.toml --locked
cargo test --manifest-path plugins/read-aloud/Cargo.toml --locked
cargo build --manifest-path plugins/markdown-cleanup/Cargo.toml --target wasm32-wasip2 --release --locked
cargo build --manifest-path plugins/read-aloud/Cargo.toml --target wasm32-wasip2 --release --locked

cargo build -p inkvault-app --release --locked
```

Or use the plugin-native task after `just` is installed:

```bash
just --justfile plugins/read-aloud/Justfile setup
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build
```

The plugin `build` task creates `plugins/read-aloud/dist/read-aloud.wasm` and a matching `plugin.toml`. Generated `target/` and `dist/` directories are intentionally **not** part of the delivered repository archive.

Run the app, for example:

```bash
target/release/inkvault /absolute/path/to/test-vault
# or during development:
cargo run -p inkvault-app --locked -- /absolute/path/to/test-vault
```

## Manual verification

### Read Aloud

1. Build the Read Aloud component, then install/enable its `dist` package in **Settings → Community Plugins**.
2. Verify the card shows TTS contributions, declared origins, **Configure Read Aloud**, consent reset, and secret controls even though the plugin has no command list.
3. Open **Read Aloud** from the Activity Rail. Select `Offline test voice` first; start reading and verify the floating controls.
4. Confirm no sentence highlight appears during preparation; highlight/follow begins when audio actually starts.
5. Pause/resume, next/previous, Stop; edit the note during playback and verify playback/highlight are invalidated.
6. Scroll manually with editor wheel/trackpad, minimap or scrollbar and verify Follow turns off.
7. Select Edge. The first outbound use must ask for provider/origin consent before source text is sent; test a Russian voice (`ru-RU-SvetlanaNeural`) on a note containing at least 5 sentences. While the first request is pending, verify the floating panel visibly says that TTS synthesis is in progress rather than looking hung.
8. During the same Edge run, verify sentence 2 starts automatically after sentence 1 without pressing Next, and that requests for the following two segments are already allowed to synthesize while the current sentence is audible. Let the note finish, then immediately press Start again and verify the session restarts instead of remaining in a stale Finished/Preparing state; repeat with the caret after trailing blank lines at EOF.
9. Use a Markdown fixture containing a heading, `**bold**`, escaped `\*` punctuation, a Markdown link, fenced code, unordered/ordered/task-list items and prose colons. Verify raw Markdown/code/link destinations are not spoken, a prose colon becomes a sentence-like stop, time/URI colons remain intact, and every list item's text is still present as its own speech unit without speaking the list marker/task box.
10. For Gemini/OpenAI: copy the API key, use **Set from clipboard**, select the provider, approve its explicit origin consent, and run a short note. Verify the secret value is never rendered back in Settings.
11. Use **Forget TTS consent** and verify the next remote start asks again.
12. Disable the currently selected TTS plugin and verify reading stops/falls back to System rather than retaining a dead provider identity.

### Activity Rail

1. Confirm the built-in System controls render above a subtle horizontal separator and every Community Plugin rail contribution renders below it.
2. Drag two built-in rail controls to reorder them, restart InkVault, and verify the order persists.
3. Drag two Community Plugin rail controls to reorder them, restart InkVault, and verify that order persists independently of the System order.
4. Attempt to drag a System control onto a Community Plugin control and vice versa. The drop must be rejected and neither section may cross the separator.
5. Disable a Community Plugin after reordering it, restart, re-enable it and verify its stable `plugin-id::command-id` preference is retained.

### Scroll performance

Use the **same machine, same long document and same scroll gesture/window size** as the 70–80% Iteration-29 measurement:

1. Release build; close profiler-heavy/debug tooling in the app itself.
2. Measure 10–15 seconds of continuous fast scroll with Read Aloud/search inactive and record process CPU + frame-time samples.
3. Repeat at least 3 times and compare median with the prior Iteration-29 run.
4. Profile the editor hot path. Expected architectural change: ordinary already-shaped rows should no longer each perform their own text paint; a single viewport overlay should dominate static text paint.
5. Recheck code blocks, wrapped lines, caret/selection/search, minimap and Read Aloud decorations for visual regressions, because those intentionally remain on the rich path.

The project target remains the user's ~30–40% reference range; this report does not assert that target before target-host measurement.

## Known limitations

- **Native Rust verification is still required after this repair pass.** The supplied target-host run exposed and this tree repairs every compiler/Clippy diagnostic in `it30errors.md`, but this environment still lacks Cargo/Rust 1.98/rustfmt/Clippy, so a fresh target-host run is required before marking native gates passed. The lockfile must still be confirmed by `cargo metadata --locked` first.
- **Performance target is unmeasured.** The architecture now removes a concrete per-row paint cost, but CPU 30–40% is an acceptance measurement, not a source-code property.
- **Remote prefetch is implemented but still needs target timing measurement.** The worker now permits two provider syntheses in flight and keeps the next two segments queued, but first-segment provider/Wasmtime/audio startup latency and any remaining inter-sentence gap are real runtime measurements, not something this artifact host can certify. Sentence-by-sentence synthesis can also still expose provider prosody limitations.
- **Follow positioning is functional but not yet the supplement's 35–45% “comfortable band”.** Manual scroll disables Follow; when following, the current implementation uses the existing source-line scroll request rather than a polished viewport-band controller.
- **WebSocket physical cancellation is best-effort.** Generation/stale suppression prevents late audio from publishing, but a helper can live until the blocking I/O returns/timeout.
- **Platform TTS smoke is mandatory.** Linux depends on installed `curl`, `secret-tool` and an available audio player; macOS/Windows use their platform helpers. These paths were not executed here.
- **Windows process-level pause/resume is not yet equivalent to Unix signal pause.** Stop/generation invalidation works, but the current Windows audio child signal path remains a platform UX gap requiring target-specific work if Windows Read Aloud parity is required now.
- **Edge Read Aloud is unofficial.** The protocol was implemented from the supplied/current mechanics, but it can change independently of InkVault and must fail as a provider, not destabilize core Read Aloud.
- No generic plugin WebSocket/network API, arbitrary UI, SearchProvider, P2B/P2C/P3 or model-runtime supervisor was added.

## What is important for the next iteration

1. Rerun `cargo metadata --locked`, `just dev`/release build, fmt, Clippy, workspace tests and both WASIp2 component builds on Rust 1.98 against this repaired package; treat any new diagnostic as a continuation of Iteration 30 rather than suppressing it.
2. Repeat the exact high-speed editor profile on the user's machine. If CPU is still materially above 30–40%, use the profile to decide whether the remaining cost is rich-row construction, layout/prepaint capture, minimap, shaped-line churn or overlay draw-call density before another optimization.
3. Run the real Edge multi-sentence smoke above and record first-request latency, synthesis overlap and audible segment-gap timings. If startup remains material, profile provider-runtime/bootstrap cost before considering a persistent provider lane; do not add another runtime speculatively.
4. Refine Follow to a comfortable viewport band instead of line-to-top behavior.
5. Target-smoke credential, HTTP, WebSocket and audio adapters on macOS/Windows/Linux; close the Windows pause parity gap if Windows is in the immediate supported acceptance set.
6. Verify Activity Rail drag persistence and cross-section rejection on the target GPUI build, including disable/re-enable restoration of Community Plugin positions.
7. Keep the compatibility API gates intact: only activate further Obsidian-like host calls after the existing topology/lifecycle/conformance gates, not because TTS needed a narrow host capability.
