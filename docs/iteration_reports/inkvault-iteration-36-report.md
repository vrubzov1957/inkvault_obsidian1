# InkVault iteration 36 report

**Status: PARTIAL**

Iteration 36 is implemented from `inkvault-iteration-35-result.zip` as the baseline. The supplied
`obs35_comp.md`, `obs35_perf1.md`, `obs35_tts1.md` and `edge_tts.zip` were treated as target evidence/reference material, not as alternate project baselines. The status is PARTIAL because this
container does not provide Rust/Cargo or macOS GPUI/audio runtime, and the current bounded TTS ABI
still cannot promise truly continuous Edge audio across provider segments. Static/source checks pass;
native target checks remain required.

## What was done

### 1. Target compile/runtime follow-up

- Removed `tooltip_show_delay(...)`: the target error is real for GPUI 0.2.2; importing
  `StatefulInteractiveElement` does not add that method. File rows use the supported `.tooltip(...)`
  API instead.
- Removed the unused `TTS_STOP` and `TTS_RECORD` constants reported by the target build.
- Preserved one `.hover(...)` per draggable tree/flat row, so the GPUI `hover style already set`
  panic fix from iteration 35 remains intact.
- Kept dynamic settings-button labels as `impl Into<SharedString>`.

### 2. Performance assessment: no speculative renderer rewrite

The optimized target profile is materially healthier than the old unoptimized capture. During fast
scrolling it reports roughly 29-31% CPU at about 56-57 editor frames/s. In one representative 4 s
window, 5,299 editor rows cost ~88.6 ms, 5,152 tree rows ~57.0 ms, workspace build ~44.8 ms and
viewport paint ~33.8 ms total. A later warm-cache interval reaches 19.4% CPU with zero preparation/
shape/number misses. Flat Files is around 15.9% CPU in its sample.

This is not evidence for another editor/minimap cache or a GPUI entity rewrite. The remaining gap
between process CPU and InkVault-owned scope totals is still mostly framework/layout/composition
work, but the app is already close to display-rate cadence in the supplied workload. Iteration 36
therefore leaves the renderer architecture unchanged and records this decision in ADR-0027.

### 3. Header / breadcrumbs / Git icon

- Added a new `git-branch.svg` and use it both in Source Control on the Activity Rail and in the
  header.
- Moved the header Git control to the right document-control cluster, after scroll-to-top and before
  Reading mode.
- Replaced the old flexible header area with breadcrumbs derived from the active vault-relative
  path: parent components are muted, filename is normal-emphasis, overlong paths compact to a
  macOS/Finder-style first / … / parent / filename form, and the filename itself is middle-elided.
- Added a muted relative modified-time suffix such as `(изм. 15 мин. назад)` / `(изм. 2 дн. назад)`.
  The breadcrumb region remains a window drag area.

### 4. Read Aloud UI consolidation

- Removed the second playback overlay. Read Aloud now owns one bottom floating panel containing the
  provider selector, Start/Stop/Render-file, settings, status/preview and active transport controls.
- The Activity Rail action is open-only; clicking it again no longer hides/stops an active session.
- Added an explicit close button. Close stops playback and hides the panel.
- Playback navigation/pause/follow icons are rendered only while the session is active.
- Added `To file`, visible only when an active current chunk exists; it reveals the current speech
  location in the editor.
- Opening Tree/Flat/Search/Git sidebars no longer implicitly closes the Read Aloud floating panel.
- The optional draggable-panel idea was intentionally not added: it would introduce pointer/drag
  state unrelated to the audio issue and is not needed for the requested unified lower surface.

### 5. TTS seam architecture and telemetry

`obs35_tts1.md` rules out the main earlier hypotheses for the supplied Edge run. Segment 4 starts
with the successor already prepared for ~41.7 s and host handoff/spawn under 1 ms; another boundary
shows ~34.6 s prepared age and ~10 ms host handoff/spawn. Network rendering is therefore far ahead
of playback and is not starving the boundary.

The supplied Python `edge-tts` reference also shows a different architectural shape: WebSocket
`audio/mpeg` frames are yielded as they arrive and `save()` appends those successive audio frames to
one output stream. InkVault's current `tts-provider@0.1.0` ABI instead returns one complete bounded
segment payload and the host starts a platform player per segment. A provider-specific Edge bypass
inside the host would violate the plugin boundary, so it was not introduced.

A concrete seam improvement was implemented for the fully local macOS system voice: `/usr/bin/say`
is no longer started at the audible boundary. The bounded synthesis lane now uses `say -o` ahead of
time to create a private AIFF; the boundary launches only the already-prepared platform audio.
Non-macOS platforms retain the direct speech-process fallback. TTS telemetry now labels starts as
`mode=prepared-audio` or `mode=live-system-process`, so the target run can prove which path executed.

This should remove system speech-engine startup/render work from chunk joins. Edge can still expose a
player/encoded-segment seam. Fully streaming Edge playback requires a future versioned provider ABI
and persistent/native player queue that preserves bounded capabilities plus current-chunk follow
semantics; that migration is explicitly documented rather than hidden as a local protocol special
case.

### 6. Newly added file body search

The filesystem watcher/reconcile path already discovered created/changed Markdown files and queued
FTS upserts, but the UI could dispatch a search before the asynchronous writer transaction committed.
There was no post-commit publication event, so the same active query could remain stale until the
user typed again.

- Added an explicit `IndexCommand::Flush` writer barrier with acknowledgement.
- `IndexWriter::flush()` waits until the current batch mutations are applied.
- Watcher/reconcile delta reindexing now flushes after delete/upsert work and only then emits
  `AppEvent::IndexChanged`.
- `IndexChanged` invalidates the last dispatched FTS generation and re-dispatches a non-empty active
  query.
- Added a regression test that queues a new body, flushes, opens a fresh reader and verifies that the
  body term is immediately searchable.

This keeps FTS5 as the single body-search authority and does not add a second in-memory body index.

### 7. Files/tree and defaults polish

- Added dedicated SVGs for tree folder, tree file, expanded/collapsed triangles and flat Files rail.
- Folder disclosure now uses filled triangles rather than chevrons.
- A single click on a folder name toggles expansion/collapse; the disclosure button remains an
  independent target.
- Flat Files uses the new dedicated list/document icon rather than the prior book-like glyph.
- New/default settings now enable `show_markdown_source`; persisted explicit user settings are not
  overwritten.
- File detail tooltips soft-break long names (including otherwise unbroken names), center the
  content and allow natural vertical growth instead of overflowing horizontally.

## Changed / new files

- `CHANGELOG.md` → Iteration 36 summary.
- `crates/app/assets/icons/git-branch.svg` → shared Source Control Git icon.
- `crates/app/assets/icons/files-flat.svg` → flat Files rail icon.
- `crates/app/assets/icons/tree-folder.svg` → tree folder icon.
- `crates/app/assets/icons/tree-file.svg` → tree file icon.
- `crates/app/assets/icons/triangle-down.svg` → expanded-folder disclosure.
- `crates/app/assets/icons/triangle-right.svg` → collapsed-folder disclosure.
- `crates/app/src/assets.rs` → registers the new SVG assets.
- `crates/app/src/ui/icons.rs` → exposes new icon constants; removes unused TTS constants.
- `crates/app/src/ui/window.rs` → compile fix, wrapped file tooltips, breadcrumbs/header control
  placement, unified Read Aloud panel, tree/flat icon polish, folder single-click behavior and
  committed-index search refresh handling.
- `crates/app/src/app_events.rs` → adds `IndexChanged` post-commit search publication event.
- `crates/app/src/plugins/read_aloud.rs` → system speech participates in the existing lookahead
  synthesis lane; prepared-audio/live-system playback-mode diagnostics.
- `crates/app/src/plugins/tts_host.rs` → macOS system `say -o` pre-render to private AIFF.
- `crates/core/src/session.rs` → Markdown source display default enabled.
- `crates/search-index/src/model.rs` → `Flush` writer command.
- `crates/search-index/src/writer.rs` → flush barrier plus fresh-reader regression test.
- `docs/adr/0027-iteration-36-continuity-search-and-workspace-chrome.md` → accepted architecture
  decision and correction of the prior delayed-tooltip assumption.
- `docs/adr/README.md` → ADR-0027 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → Iteration 36 amendment.
- `scripts/source-audit.sh` → supersedes obsolete guards that assumed the removed overlay/
  unsupported GPUI method and adds Iteration 36 invariants.
- `docs/iteration_reports/inkvault-iteration-36-report.md` → this report.

## Important architecture decisions

1. **No renderer rewrite from this profile.** Optimized target numbers are substantially better and
   measured InkVault stages are not a dominant 4 s cost. Future render architecture work requires a
   reproducible visual-jank trace, not CPU percentage alone.
2. **Search publishes after commit.** Watcher deltas may trigger active-query refresh only after the
   FTS writer barrier; the filesystem and FTS remain authoritative in their existing roles.
3. **System TTS becomes playback-ready before the seam.** macOS local synthesis moves to lookahead;
   provider streaming is not faked through host protocol special cases.
4. **True Edge streaming is a versioned ABI problem.** The supplied reference demonstrates streaming
   frames, but adopting that shape requires a bounded host/player queue and provider API revision.
5. **GPUI 0.2.2 delayed tooltip API is unavailable.** Supported framework tooltip behavior wins over
   a custom hover timer state machine in this iteration.

## Checks

- `bash ./scripts/source-audit.sh` → **passed**: 575 PASS / 0 FAIL.
- `bash -n ./scripts/*.sh` → **passed**.
- structural TOML/JSON/YAML/SVG parse → **passed**: 15 TOML, 4 JSON, 5 YAML, 42 SVG files parsed.
- repository Rust delimiter/source scan → **passed**: 152 Rust files; supplementary gross-syntax delimiter scan only.
- `cargo fmt --all -- --check` → **not-run**: `cargo`/`rustfmt` are unavailable in this container.
- `cargo test --workspace --locked` → **not-run**: `cargo`/Rust toolchain unavailable.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **not-run**:
  `cargo`/Rust toolchain unavailable.
- `cargo build --workspace --locked` → **not-run**: `cargo`/Rust toolchain unavailable.
- `just perf-dev` / macOS GPUI visual profiling → **not-run**: `just`, Rust and target macOS GUI
  runtime unavailable.
- macOS TTS system/Edge seam smoke → **not-run**: requires macOS `/usr/bin/say`, `/usr/bin/afplay`
  and real audio output/provider connectivity.
- final archive `unzip -t inkvault-iteration-36-result.zip` → **passed**: no compressed-data errors.
- final archive forbidden-path scan → **passed**: no target/build/dist/node_modules/cache/.git/.env/log entries.
- standalone report vs `docs/iteration_reports/inkvault-iteration-36-report.md` in final ZIP → **passed**: byte-identical.

## Exact build / run / manual verification commands

On the target macOS development machine:

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --locked

# Optimized diagnostics run used for render + TTS telemetry
just perf-dev
# or explicitly:
INKVAULT_RENDER_TELEMETRY=1 \
INKVAULT_RENDER_TELEMETRY_INTERVAL_MS="${INKVAULT_RENDER_TELEMETRY_INTERVAL_MS:-4000}" \
cargo run -p inkvault-app --profile profiling --locked -- --diagnostics
```

Manual verification:

1. Open a 300-400 KiB Markdown note with line numbers/minimap/TTS UI visible; fast-scroll the editor
   and Tree/Flat Files. Confirm no regression from the ~19-33% CPU optimized reference and inspect
   frame cadence visually.
2. Verify the header order: Back, Forward, breadcrumbs, optional scroll-to-top, Git, Reading mode,
   More/Focus. Resize narrow/wide and confirm the path compacts without pushing right controls out.
3. Click the Read Aloud rail icon repeatedly while playback is active: the lower panel must stay
   open and audio must continue. Confirm the X stops and closes it. Before Start, transport icons
   must be absent; during playback `To file` must reveal the current chunk.
4. With system voice on macOS and telemetry enabled, confirm `segment-prepared` occurs ahead of the
   boundary and `segment-start ... mode=prepared-audio`. Compare joins against iteration 35.
5. Repeat with Edge. Capture `segment-finished`/`segment-start` plus audible seam notes. A remaining
   seam with next_state=ready and low handoff time is the evidence for the future streaming/player
   ABI migration, not for more network backoff.
6. Add a new Markdown file containing a unique token while that token is already present in the
   active Search Sidebar query. After watcher reconciliation/index commit, the new file must appear
   without changing the query.
7. Verify single-click folder-name expansion, triangle/file/folder SVGs, Flat Files icon and long
   filename tooltip wrapping at narrow sidebar widths.
8. Reset settings to defaults/new profile and verify `Show Markdown source` starts enabled; an
   explicitly persisted preference must survive restart.

## Known limitations

- Native compilation and Rust tests were not executable in the artifact environment; source/static
  checks cannot substitute for Rust 1.98 target compilation.
- Edge/provider audio is still whole-segment at the current WASM boundary and still starts a platform
  player per segment. Iteration 36 does **not** claim physically gapless Edge audio.
- System pre-render is implemented only for macOS. Windows/Linux retain direct local speech process
  playback until a similarly dependable render-to-file path is designed/tested.
- The unsupported GPUI two-second tooltip delay is removed. Tooltips wrap correctly but use the
  framework's normal show timing.
- The floating Read Aloud panel is not draggable; this was explicitly optional and was skipped to
  keep input state simple.

## Important for the next iteration

- First run the native fmt/test/clippy/build gates and fix any target-only API/type diagnostics.
- Capture a new `obs36_tts*.md` showing the system `mode=prepared-audio` path and Edge boundaries.
  If Edge still stutters with prepared successor and low handoff, spike a **versioned** streaming TTS
  ABI + persistent/native playback queue rather than another process-poll/backoff tweak.
- If visual viscosity is still reproducible despite the optimized CPU result, record a specific
  gesture/window and add frame-time/jank instrumentation before changing GPUI entity ownership.
- Verify the new-file active-query regression on real watcher events (create + external copy + edit)
  and keep FTS5 as the sole body-search authority.
