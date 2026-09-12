# InkVault iteration 37 report

**Status: PARTIAL**

Iteration 37 uses `obs_v36.zip` as the only project baseline. `obs36_comp.md` and
`obs36_perf1.md` are target diagnostics, `edge_tts.zip` is a protocol/reference implementation, and
the supplied screenshot is UI reference material. No files from those auxiliary inputs were treated
as alternate repository baselines.

The implementation covers the compile cleanup, file/breadcrumb/Git hover/chrome defects, active-file
highlighting, Read Aloud navigation lifetime, background render queue and the concrete Edge
WebSocket reliability failure. Status remains **PARTIAL** for two reasons: this environment does not
contain Cargo/Rust/rustfmt/just or a macOS GPUI/audio runtime, and physically gapless Edge playback
still requires the versioned streaming-provider ABI + persistent player queue identified below. This
iteration deliberately does not label deeper prefetch as a true gapless fix.

## What was done

### 1. `obs36_comp.md`: target compile diagnostics

- Kept the breadcrumb conditional text color type-stable by returning `Hsla` from both branches; this
  addresses the reported `ThemeColorToken` versus `Rgba` `E0308` surface.
- Removed the reported unused `CHEVRON_RIGHT` and `GIT_HISTORY` icon constants.
- Added source-audit guards for both regressions.

### 2. `obs36_perf1.md`: performance assessment

The supplied trace is healthy in cadence but is **not uniformly better** than the Iteration-36
optimized reference. During active scrolling the capture reports approximately 53-60 editor frames/s
with CPU samples around 32.1%, 37.7%, 34.0%, 39.9%, then 14.7%; the final idle sample is about 0.4%.
The prior Iteration-36 report described roughly 29-31% CPU during fast scrolling and a warm-cache
sample around 19.4%, so the new run contains both a better late interval and several worse active
intervals.

The important architectural signal did not change: workspace build, tree row materialization,
editor row materialization and viewport paint occupy only small fractions of each 4 s interval, and
warm intervals can reach zero shape/prepare misses. No second renderer, GPUI entity rewrite or new
cache was introduced without an attributable frame/jank trace.

### 3. Edge TTS reliability and buffering

The reported failure
`TTS network request failed: WebSocket response exceeded the bounded host cap` was traced to an
independent **512-WebSocket-message** ceiling in both the host collector and plugin-runtime
validator. It could reject an otherwise valid Edge response even when the existing 4 MiB response
byte cap was not reached.

The supplied Python `edge_tts` source and current upstream behavior were reviewed. Its Edge path
consumes text/binary frames until `turn.end`, yields audio frames as they arrive, keeps MUID/GEC
protocol handling in the Edge client, and does not impose the same 512-message cutoff. Current
`edge-tts` 7.2.8 also uses CBR byte-count math for long-stream offset compensation.

Iteration 37 therefore:

- keeps the byte cap as the resource/security authority;
- raises the separate WebSocket message ceiling from 512 to 8192 in both host and runtime;
- increases ordinary lookahead from 1 to 2 successors, slow-provider lookahead from 2 to 3, and the
  synthesis concurrency ceiling from 2 to 3;
- keeps the Edge protocol inside the TTS plugin boundary rather than hard-coding a second Edge client
  in the app host.

This directly addresses the supplied reliability failure and gives transient provider stalls more
headroom.

### 4. TTS seam / physically continuous playback

The supplied boundary log has the next segment already ready for tens of seconds, while the audible
join still starts another `prepared-audio` platform player process. That means network starvation is
not the remaining seam root cause. The current `tts-provider@0.1.0` contract returns a complete
bounded audio payload per logical segment, and the host launches a new platform player for each
payload.

The correct physical solution is a persistent/native playback stream or queue fed by a **versioned
streaming TTS provider ABI**, with bounded backpressure and logical chunk-boundary events layered on
top so Follow/Next/Previous/source highlighting remain correct. A host-side Edge-only WebSocket
bypass would violate the existing plugin constitution and was not introduced.

Iteration 37 improves readiness/reliability but does **not** claim that the per-process encoded-audio
join is physically gapless. This is the main reason the iteration remains PARTIAL.

### 5. File Tree / Flat Files hover and active-file behavior

- Replaced the full-width centered metadata tooltip layout with a compact left-aligned surface. This
  removes the huge empty vertical field caused by the old full-width children.
- File hover shows full name, created timestamp and modified timestamp.
- Folder hover no longer repeats the folder name; it shows only immediate child counts:
  `<N> files · <M> folders`, without recursively counting descendants.
- Tree and Flat Files now style the **actual active editor file** independently from
  `selected_node`. Selection remains a secondary hover-like state.
- Existing `Follow active file` reveal logic remains authoritative: in Tree it expands ancestors and
  reveals the row; in Flat Files it reveals the active row.

### 6. Read Aloud lifetime across navigation

- Speech-plan validity is now checked against the **spoken document's** revision, not whichever file
  happens to be visible in the editor.
- Switching to another file no longer closes the Read Aloud panel, stops playback or invalidates a
  valid plan.
- When visible and spoken files differ, Follow is automatically disabled and `To file` is
  emphasized in blue.
- `To file` now navigates to the spoken document first and then reveals the current speech chunk.
- Editing the spoken document still stops the stale plan, preserving source-range correctness.
- The floating Read Aloud panel now calls GPUI `.occlude()`, preventing clicks inside the panel from
  falling through and moving the editor caret.

### 7. Background TTS render queue and Downloads naming

- Replaced the previous single toggle/cancel behavior with a FIFO render queue.
- One render is active at a time; additional requested files remain queued while the user navigates.
- `Render file` turns blue while work exists and shows a count such as `Render file (1)`.
- Hovering the render action shows active/queued files with Finder-style middle elision and
  completed/total chunk counts.
- Queue completion automatically starts the next item.
- Final output names are derived from the source note stem plus sanitized provider id, e.g.
  `My Note_edge-<timestamp>.mp3`; filename components are bounded and invalid path characters are
  sanitized.
- Existing private temporary assembly + final Downloads copy is retained so an incomplete render is
  not presented as a valid final output file.

### 8. Breadcrumb and Git chrome

- Hovering the filename component in the breadcrumb now shows the full filename plus exact modified
  timestamp in the same compact metadata surface.
- Git history popup anchoring is derived from the right-side document-control cluster and uses a
  right offset, so it no longer reappears over the legacy left/sidebar region.
- The active/blue Git control no longer paints a black/selected fill; active state uses a subtle blue
  outline while preserving the icon emphasis.

## Changed / new files

- `CHANGELOG.md` -> Iteration-37 summary.
- `crates/app/src/plugins/read_aloud.rs` -> deeper bounded lookahead; recording request carries output
  stem/provider suffix.
- `crates/app/src/plugins/tts_host.rs` -> Edge WebSocket frame-cap fix; sanitized source/provider
  output naming; filename helper test.
- `crates/app/src/ui/icons.rs` -> removes the two unused constants from the target diagnostic.
- `crates/app/src/ui/window.rs` -> compact file/folder/breadcrumb tooltips, active-file highlight,
  Read Aloud navigation lifetime, To-file state/navigation, occlusion, render FIFO/hover progress,
  Git right anchor and active styling.
- `crates/plugin-runtime/src/lib.rs` -> bounded 8192-message WebSocket response ceiling while keeping
  the 4 MiB byte limit.
- `docs/adr/0028-iteration-37-tts-continuity-file-hover-and-active-file.md` -> accepted architectural
  decision and explicit streaming/player boundary.
- `docs/adr/README.md` -> ADR-0028 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` -> Iteration-37 amendment.
- `scripts/source-audit.sh` -> supersedes the old centered-tooltip/exact-prefetch/Git-anchor invariants and adds Iteration-37 regression guards.
- `fixtures/search-eval/corpus/русский/*.md` -> restores the intended Unicode fixture paths that were escaped as literal `#Uxxxx` names in the supplied archive, so the existing canonical wrong-layout search fixture is packaged in the path its tests/reference data require.
- `docs/iteration_reports/inkvault-iteration-37-report.md` -> this report.

## Important architecture decisions

1. **Speech-plan identity is not active-editor identity.** Navigation cannot invalidate audio that
   still references an unchanged spoken document.
2. **Active file and selected tree node are distinct states.** Active styling comes from the
   navigation model; selection is not allowed to impersonate it.
3. **Edge reliability stays bounded by bytes.** Frame count remains bounded but is no longer the
   accidental dominant limit for small Edge frames.
4. **No host-side Edge protocol fork.** Endpoint/GEC/MUID/response parsing remains provider-plugin
   responsibility.
5. **Prefetch is resilience, not gapless playback.** A persistent player + streaming ABI is the
   architectural requirement for a physical no-seam guarantee.
6. **Background render is a queue, not editor state.** Navigation and playback UI do not own the
   lifetime of an independent export job.
7. **No renderer rewrite from this profile.** The supplied numbers do not attribute a new dominant
   hot path to InkVault-owned rendering work.

## Checks

- `bash ./scripts/source-audit.sh` -> **passed**: 584 PASS / 0 FAIL.
- `bash -n ./scripts/*.sh` -> **passed**: 5 shell scripts parsed.
- structural TOML/JSON/YAML/SVG parse -> **passed**: 15 TOML, 4 JSON, 5 YAML and 42 SVG files parsed.
- repository Rust delimiter/source scan -> **passed**: 152 Rust files; supplementary lexical delimiter scan only.
- `cargo fmt --all -- --check` -> **not-run**: `cargo`/`rustfmt` are unavailable in this container.
- `cargo test --workspace --locked` -> **not-run**: Rust/Cargo unavailable.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> **not-run**:
  Rust/Cargo unavailable.
- `cargo build --workspace --locked` -> **not-run**: Rust/Cargo unavailable.
- `just perf-dev` / macOS GPUI visual profiling -> **not-run**: `just`, Rust and target macOS GUI
  runtime unavailable.
- macOS Read Aloud/Edge seam smoke -> **not-run**: requires `/usr/bin/afplay`, real audio output and
  provider connectivity on the target machine.
- final result archive integrity (`unzip -t`) -> **passed**.
- final archive forbidden-output/secrets scan -> **passed**: no `target`, top-level `build`/`dist`,
  `node_modules`, caches, `.git`, `.env*` or `.log` payloads.
- standalone report parity with the copy under `docs/iteration_reports/` -> **passed**.

## Exact build / run / manual verification commands

On the target macOS development machine:

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --locked

INKVAULT_RENDER_TELEMETRY=1 \
INKVAULT_RENDER_TELEMETRY_INTERVAL_MS=4000 \
cargo run -p inkvault-app --profile profiling --locked -- --diagnostics
```

Manual verification:

1. Re-run the exact `obs36_comp.md` target build path. Confirm the breadcrumb `E0308` is gone and no
   `CHEVRON_RIGHT` / `GIT_HISTORY` dead-code warning remains.
2. Fast-scroll the same large note used for `obs36_perf1.md`. Compare 4 s CPU/cadence/stage windows;
   do not compare a debug build to the profiling build.
3. Start Edge Read Aloud, then open several other files. Audio and panel must continue. Follow must
   switch off, `To file` becomes blue, and clicking it returns to/reveals the spoken chunk.
4. Click inside the Read Aloud panel over editor text. The underlying editor caret must not move.
5. Queue renders for at least three notes while navigating. Verify `Render file (N)`, hover progress,
   automatic FIFO start and final Downloads names with `_edge` (or the selected provider id).
6. Reproduce the former Edge cap case. The 512-frame false failure must be absent. Capture retry /
   prepare/start telemetry if a genuine network failure still occurs.
7. Listen specifically at segment joins with telemetry. With successors ready, any remaining audible
   gap is the known per-segment player/encoded-stream boundary; do not classify it as provider
   starvation without evidence.
8. Hover long Tree and Flat filenames: tooltip must remain compact near the pointer and show name +
   created/modified. Hover folders: only immediate file/folder counts. Hover breadcrumb filename:
   full name + modified timestamp.
9. Enable Follow active file, navigate from editor/back/forward/quick-open and verify Tree/Flat both
   reveal and highlight the active file; clicking/selecting a different sidebar row must not erase
   the actual active-file highlight until navigation changes.
10. Open Git history with sidebar visible/hidden and focus mode on/off. Popup must stay under the
    right-side Git control; active blue Git icon must not gain a black fill.

## Known limitations

- Native compilation, Rust tests, Clippy and rustfmt could not be executed in this environment.
- True physically gapless Edge audio remains unresolved at the current complete-payload/per-process
  ABI. Deeper prefetch fixes readiness and reliability, not that playback boundary.
- The current render queue is in-process and not restart-persistent; quitting InkVault cancels queued
  work. This matches the existing background-render lifetime and avoids introducing a second durable
  job database without product requirements.
- GPUI tooltip placement is framework-managed; this iteration fixes the erroneous huge layout and
  keeps the surface pointer-anchored through the supported `.tooltip(...)` API rather than adding a
  custom hover-window state machine.

## Important for the next iteration

- First run native fmt/test/clippy/build on Rust 1.98 and repair any target-only type/API diagnostics.
- Capture an Edge trace after the 8192-frame fix. If failures remain, classify them by HTTP/WS status,
  timeout or provider response instead of treating all retries as the former cap bug.
- For the remaining audible seam, spike `tts-provider@0.2` streaming output + bounded backpressure
  and a persistent/native playback queue. Preserve consent/origin policy, cancellation, pause/resume,
  current logical chunk events and source-range Follow semantics before migrating the default path.
- Re-run the exact Iteration-36 performance workload in the profiling profile before any renderer
  work; the current trace does not justify a speculative architecture change.
