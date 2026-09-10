# InkVault — Iteration 32 report

**Date:** 2026-09-11  
**Status:** **PARTIAL**

Iteration 32 is implemented against the supplied `obs_v31` repository baseline. The requested editor,
Spotlight, TTS, inline-title and scrollbar changes are present in the source. Status is `PARTIAL`, not
`SUCCESS`, because this artifact host has no Rust 1.98/Cargo/rustfmt/Clippy/just toolchain and no macOS
GPUI runtime, so native type-check/build/tests and target UI/audio verification could not be run here.
The optional macOS system Now Playing controls were also deliberately deferred after checking Apple's
supported integration path: correct integration requires a native MediaPlayer lifecycle bridge rather
than a cheap `afplay` switch.

A notable root-cause finding closes the reported intermittent recording error: the exact
`segment must contain 1..=600 characters` message comes from InkVault's own Rust plugin SDK
`validate_input`, not from the remote TTS server. The stale SDK hard cap is now raised to 1200 to match
the host speech planner's hard cap, so playback and recording share one valid segment contract.

## Inputs and authority

| Input | Role |
|---|---|
| `obs_v31(1).zip` | **Authoritative baseline** for Iteration 32. |
| `obs_v26_screen(1).png` | UI/reference screenshot only; not a code baseline. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Architecture constitution. |
| Accepted `docs/adr/*` decisions | Architecture constitution. |
| `docs/architecture/inkvault-foundation-research-v2.md` and other research/supplements | Supporting/reference material. |
| Iteration reports 29–31 | Recent implementation history used to establish what was already present and why. |
| Current Obsidian changelog | External compatibility reference for Live Preview table behavior; not source code. |
| Apple MediaPlayer documentation | Primary reference for macOS Now Playing/remote-command integration. |

No alternate archive/patch was merged into the baseline.

## What was done

### 1. Markdown tables now have a rendered inactive state

- Added semantic table metadata to `DisplayMap`: row kind, cells and per-column alignment.
- Conservative pipe-table recognition requires a header plus valid delimiter row.
- Escaped pipes and pipes inside inline code do not split cells.
- When the caret is **outside** a table, header/body rows render as cells and the delimiter is shown as
  structural table chrome instead of raw `---` syntax.
- When the caret enters any row, the **whole semantic table** reveals source so editing remains on the
  existing document model instead of introducing a second WYSIWYG cell editor.
- Reading mode preserves table rows instead of soft-joining them into an ordinary paragraph.
- Added focused core tests for inactive projection/alignment, whole-table reveal, escaped pipes and
  inline-code pipes.

This follows the foundation handbook's semantic-block reveal rule while intentionally stopping short
of Obsidian's richer row/column manipulation UI.

### 2. Enter/newline now queues caret reveal after the new layout exists

The old failure was timing-related: Enter could create a new source/list row, but the immediate reveal
attempt still addressed the pre-edit `ListState`. A new source-line reveal request is stored after the
edit and consumed only after the updated `DisplayMap` and virtual-list item count have been
synchronized. `scroll_to_reveal_item` then reveals the real post-edit row.

### 3. Cmd/Ctrl+P Spotlight content results were reworked

- Global/folder FTS ranking remains one row per file; no search schema migration was introduced.
- Content hits now carry an exact body-range hint and total occurrence count when available.
- Exact **file scope** expands the confirmed FTS hit into one candidate per source-ordered occurrence.
- Occurrence candidates keep distinct stable item identity even though they share a filename.
- The content row shows the filename only once at top-left.
- Top-right shows a compact count badge (`N` globally, `current / total` for expanded file scope).
- Bottom line is a one-line context snippet with matching terms highlighted.
- Unscoped result tranches remain bounded; file-scoped occurrence results are not collapsed back to a
  single file row.
- Exact range hints are revalidated against the current document before selection; if disk content
  changed, the existing literal-match fallback is used.
- Spotlight result area was reduced from 520 px-equivalent to 360 px-equivalent and the modal is
  centered slightly above the viewport midpoint.
- Added search-index tests for one-row global behavior and stable per-occurrence file scope.

### 4. TTS chunking and inter-chunk transition were corrected at the root causes

#### One shared chunk policy

Core speech planning now owns the single tuning point used by both playback and file recording:

- target: **1000 Unicode characters**;
- preferred minimum: **800**;
- hard maximum: **1200**.

Packing is paragraph-aware: if a nearby whole paragraph fits, it is preferred; a long next paragraph
is not started just to steal its short first sentence for the previous chunk; oversized paragraphs
still split at safe sentence/word boundaries. Existing hard exclusion/caret boundaries remain hard.

#### The 600-character recording error

The repository contained a second, older hard limit in
`sdk/rust/inkvault-plugin-sdk/src/tts.rs`: `MAX_SEGMENT_CHARS = 600`. The sample Read Aloud plugin calls
that validator before creating transport requests, which explains why only some previous
600–650-character chunks failed and why the error was especially visible in background recording.
The SDK cap is now **1200**, with a regression test accepting 1200 and rejecting 1201. ADR-0018 is
annotated so its historical 600 value cannot be mistaken for the current contract.

#### Transition CPU/gap

Before Iteration 32 a provider result could be marked `Prepared` while PCM→WAV conversion and private
temp-file creation still happened at the audible boundary. That work is now moved into the synthesis
worker **before** a chunk is published as prepared. A prepared plugin item owns a playback-ready
private audio artifact; the boundary path only spawns the platform player. Artifact lifetime and
cleanup use RAII, including cancellation/discard paths.

This removes the known conversion/file-I/O CPU spike from the handoff. It does **not** claim a proven
zero-gap result: provider leading/trailing silence and starting a fresh `afplay`/platform process for
each chunk can still contribute latency and must be measured on the target Mac.

#### Floating Read Aloud controls

- Preview text collapses newlines/whitespace into one bounded line and the floating panel has a fixed
  height.
- Control SVGs are larger.
- Previous/next chunk, previous/next paragraph, play/pause/retry, Follow, Record and Stop have hover
  tooltips using GPUI's native tooltip API.
- Switching Follow from off→on during active playback immediately reveals the current chunk.

#### macOS system media controls

Not implemented in this iteration under the user's “if cheap/simple” condition. Apple's supported
path is `MPNowPlayingInfoCenter` + `MPRemoteCommandCenter` with a real MediaPlayer lifecycle. InkVault
currently owns playback through spawned platform processes and the workspace forbids unsafe Rust, so
pretending this is an `afplay` option would create the wrong architecture. ADR-0023 records this as a
dedicated native-integration follow-up rather than a stub.

Primary references checked:

- https://obsidian.md/changelog/
- https://developer.apple.com/documentation/mediaplayer/mpnowplayinginfocenter
- https://developer.apple.com/documentation/mediaplayer/mpremotecommandcenter
- GPUI 0.2.2 tooltip/AppContext API: https://docs.rs/gpui/0.2.2/

### 5. Virtual top filename supports mouse drag selection during rename

The header now reuses the existing UTF-8-safe rename selection model for mouse interaction. Press sets
a temporary selection anchor, drag updates the rename cursor, release collapses a plain click but
preserves a real selection. The inactive-title element also handles the same in-progress gesture so a
repaint into rename mode does not lose pointer selection.

### 6. Editor scrollbar progress no longer treats the height estimate as real bottom

The previous stable source-line estimate was useful for keeping thumb size from jittering, but it was
also used for progress and could therefore report 100% before tall/wrapped content had actually
reached the end.

Iteration 32 keeps the old stable estimate for **scrollbar visibility and thumb extent**, while the
thumb **position/progress** may use previous completed materialized-row bounds to estimate the source
units genuinely visible in the viewport. This observation is one-frame-late by design and never
becomes scroll authority. `ListState` remains the only owner of editor scroll state. Terminal thumb
drag targets the final list item so GPUI performs its real bottom clamp.

## Changed / new files

| Path | What and why |
|---|---|
| `crates/core/src/display_map/model.rs` | Added table row/cell/alignment semantic model and `VisualBlock.table_row`. |
| `crates/core/src/display_map/mod.rs` | Re-exported table display-map types. |
| `crates/core/src/display_map/builder.rs` | Added conservative Markdown table recognition/projection and semantic whole-table reveal. |
| `crates/core/src/display_map/hit_test.rs` | Updated `VisualBlock` test fixture for table metadata. |
| `crates/core/tests/display_map_golden.rs` | Added table rendering/reveal/escaped-pipe regression tests. |
| `crates/app/src/ui/editor_block.rs` | Updated `VisualBlock` fixtures for the new table field. |
| `crates/app/src/models/editor_view_state.rs` | Added deferred post-layout caret-reveal source-line state. |
| `crates/app/src/models/search_state.rs` | Added exact search-range hint to pending search navigation and updated fixtures. |
| `crates/app/src/spotlight/model.rs` | Content result key now includes occurrence start so repeated file hits stay distinct. |
| `crates/app/src/ui/window.rs` | Rendered tables; deferred Enter reveal; compact occurrence-aware Spotlight; TTS tooltips/preview/Follow; title drag selection; observed scrollbar progress correction. |
| `crates/search-index/src/model.rs` | Added occurrence range/index/count metadata to `SearchHit`. |
| `crates/search-index/src/lib.rs` | Added body occurrence summarization and exact file-scope expansion while preserving FTS ranking authority. |
| `crates/search-index/tests/ranking.rs` | Added global-one-row and file-occurrence expansion tests. |
| `crates/core/src/speech.rs` | Centralized 1000/800/1200 policy and paragraph-aware robust chunk packing. |
| `crates/app/src/plugins/tts_host.rs` | Split provider audio preparation from playback spawn; added RAII `PreparedAudio`. |
| `crates/app/src/plugins/read_aloud.rs` | Prepares playback-ready audio before publication and owns its lifetime through playback. |
| `sdk/rust/inkvault-plugin-sdk/src/tts.rs` | Raised stale guest hard cap 600→1200 and added boundary regression test. |
| `sdk/rust/README.md` | Documented the TTS authoring contract/current segment cap. |
| `plugins/read-aloud/README.md` | Documented central speech policy and matching guest SDK hard cap. |
| `docs/adr/0018-read-aloud-wasm-provider-boundary.md` | Marked the historical 600-character segment value as superseded by ADR-0023. |
| `docs/adr/0023-playback-ready-tts-and-iteration-32-editor-corrections.md` | New accepted decision covering table reveal, search occurrences, TTS contract/preparation, media-control deferral, title selection and scrollbar correction. |
| `docs/adr/README.md` | Registered ADR-0023. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Added Iteration-32 architecture amendment and current TTS contract root cause. |
| `docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md` | Marked old 400–600/600 guidance as historical and records the ADR-0023 1200 cap. |
| `scripts/source-audit.sh` | Updated stale guards and added Iteration-32 invariants, including the SDK 1200 regression guard. |
| `docs/iteration_reports/inkvault-iteration-32-report.md` | This report. |

## Important architecture decisions

1. **Tables are a semantic projection, not a second editor model.** Inactive table rows render;
   entering the table reveals the whole source block until a dedicated cell-editor design exists.
2. **Post-edit layout owns caret reveal timing.** Document mutation stays source-authoritative and
   scrolling waits for the new virtual-list shape.
3. **FTS ranking remains file-level.** Per-occurrence candidates are a file-scope presentation/jump
   expansion, not a new index schema.
4. **One TTS `SpeechPlan` serves playback and recording.** No second record-mode splitter is allowed.
5. **The provider ABI bound must contain the planner bound.** The SDK hard max is 1200 so a valid host
   chunk cannot be rejected by InkVault's own guest validation.
6. **`Prepared` means playback-ready.** Conversion/private-file I/O must happen before the audible
   boundary; only platform-player startup remains there.
7. **No fake macOS media-control shortcut.** Proper MediaPlayer integration is deferred to a scoped
   native bridge rather than adding unsafe/ad-hoc process logic.
8. **Scrollbar measurements remain observational.** GPUI `ListState` is still the single scroll
   authority; observed materialized geometry may correct progress but not thumb extent/minimap state.
9. **No new dependency and no FTS migration** were required for this iteration.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `TERM=dumb bash scripts/source-audit.sh` | **failed (inherited baseline fixture issue)** | **538 PASS / 1 FAIL**. The only failure is Iteration 28's real-Unicode fixture-path guard. The supplied v31 archive stores those fixture filenames as literal `#U....` spellings. Baseline itself reports **527 PASS / 2 FAIL**; the second baseline failure was the brittle Iteration-31 row-prepaint guard, which the current audit now expresses structurally. All Iteration-32 guards pass. |
| `bash -n scripts/source-audit.sh` | **passed** | Audit script syntax valid. |
| `bash -n` over every repository `*.sh` | **passed** | 5 shell scripts parsed successfully. |
| Python `tomllib` over repository `*.toml` | **passed** | 15 TOML files parsed successfully before the report/package step; no manifest parse errors. |
| PyYAML over repository `*.yml` / `*.yaml` | **passed** | 5 workflow/config YAML files parsed successfully. |
| Python `json` over repository `*.json` | **passed** | 4 JSON files parsed successfully. |
| `xml.etree.ElementTree` over repository `*.svg` | **passed** | 35 SVG assets parsed as well-formed XML. |
| Secret/log/temp scan | **passed** | No `.env`, `.env.*`, `*.pem`, `*.key`, `*.log`, backup/reject/temp files found. |
| `cargo fmt --all --check` / `just fmt-check` | **not-run** | `cargo`, `rustfmt` and `just` are not installed on this host. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` / `just clippy` | **not-run** | Cargo/Clippy unavailable. |
| `cargo test --workspace --locked` / `just test` | **not-run** | Cargo/Rust unavailable. This includes the new DisplayMap/search/speech tests. |
| `cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml` | **not-run** | Cargo/Rust unavailable; this is the native check for the new 1200/1201 SDK boundary test. |
| Read Aloud plugin host tests and `wasm32-wasip2` build | **not-run** | `cargo`, `just`, Rust 1.98 and WASI target unavailable. |
| `cargo build --workspace --release --locked` / `just build-release` | **not-run** | Cargo/Rust unavailable. |
| GPUI/macOS smoke and mouse/scroll verification | **not-run** | Target macOS GUI runtime unavailable. |
| TTS inter-chunk audio/CPU trace | **not-run** | Requires the target provider, `afplay` path and Activity Monitor/Instruments/audio capture. |

The static/source checks above are intentionally **not** represented as proof of Rust type
correctness, GPUI behavior or target audio timing.

## Exact build / run commands

Run from the repository root on the target development Mac after restoring the baseline font assets
noted under Known limitations:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
rustup target add wasm32-wasip2 --toolchain 1.98.0

cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh

# Explicit SDK regression test, including the TTS 1200/1201 boundary:
cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml --locked

just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build

# Normal application smoke:
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
# or:
just dev /absolute/path/to/disposable-vault

# Optional existing render telemetry while reproducing long-scroll behavior:
just debug-dev /absolute/path/to/disposable-vault

cargo build --workspace --release --locked
just build-release
# macOS only, with packaging prerequisites installed:
just package-macos
```

## Manual verification on target macOS

1. **Markdown tables:** open a table with left/center/right alignment, escaped `\|` and `` `a|b` ``.
   Confirm it renders while caret is elsewhere; click/keyboard into any table row and confirm the full
   table source becomes editable; leave the table and confirm projection returns.
2. **Enter reveal:** place the caret on the last visible line near the viewport bottom and press Enter
   repeatedly, including list items and a long wrapped note. The new caret row must stay visible.
3. **Spotlight global:** search a term appearing multiple times in one note. Confirm one file candidate,
   filename only once, total-count badge and one highlighted context line.
4. **Spotlight file scope:** Tab/narrow into that file and repeat the query. Confirm every occurrence is
   its own candidate, badges advance `1 / N`, `2 / N`, etc., and selecting one lands on that exact
   occurrence.
5. **Spotlight geometry:** verify the panel is visibly shorter and centered slightly above the middle,
   including on small windows.
6. **TTS contract:** rebuild/reinstall the bundled Read Aloud plugin. Render/play chunks longer than
   600 characters and confirm the old `1..=600` guest-validation error is gone in both playback and
   background record paths.
7. **TTS transition:** play at least 4 consecutive provider chunks. Capture Activity Monitor/Instruments
   plus audio. Confirm PCM/file-preparation CPU work occurs before the boundary and compare the
   remaining audible gap. If a gap remains, inspect encoded head/tail silence versus per-chunk player
   process startup separately.
8. **TTS UI:** confirm preview is one line, overlay height does not grow, each control tooltip appears,
   icons are larger, and turning Follow on immediately scrolls to the current chunk.
9. **Header rename:** drag-select part of the virtual top filename before/after rename mode appears;
   replace/delete the selection and confirm UTF-8 names behave correctly.
10. **Scrollbar:** use a note with many soft-wrapped/tall rows. Scroll near the bottom and confirm the
    thumb no longer reaches its terminal position while additional content remains. Drag the thumb to
    the bottom and confirm GPUI lands at the real end.

## Known limitations

1. **Native Rust/GPUI correctness is unverified on this host.** Any compiler/Clippy/test failure from
   the target toolchain must be treated as real evidence and fixed rather than waived.
2. **macOS Now Playing/system remote controls are deferred.** Proper support needs a scoped
   MediaPlayer bridge (`MPNowPlayingInfoCenter`/`MPRemoteCommandCenter`) and lifecycle/cancellation
   design.
3. **A genuine upstream provider cap below 1200 is not negotiated yet.** The observed `1..=600`
   message was traced to the local SDK and fixed. If a remote provider separately proves a lower
   limit, add an explicit provider capability rather than diverging playback/record splitting.
4. **Table rendering is intentionally minimal.** No cell-by-cell WYSIWYG editing, keyboard cell
   navigation, row/column drag controls or structural mutation UI is added.
5. **Scrollbar correction uses previous-frame materialized geometry.** It is intentionally
   observational and should be target-tested for one-frame visual lag during extreme fast scroll.
6. **The single remaining source-audit failure is inherited from the supplied archive:** Iteration-28
   fixture filenames are escaped as `#U....` instead of stored as real Unicode paths. This unrelated
   baseline fixture was not silently rewritten in Iteration 32.
7. **Font binaries are not included in the handoff ZIP.** Artifact-sharing policy forbids exporting
   font files. Before compiling the delivered repository, restore `crates/app/assets/fonts/` from the
   original user-supplied `obs_v31` baseline, for example:

   ```bash
   rsync -a /path/to/original-obs_v31/crates/app/assets/fonts/ crates/app/assets/fonts/
   ```

   The pre-packaging source audit was run with the original baseline font assets present; the
   font-redacted delivery archive itself will naturally fail any audit guard that expects those
   binaries until they are restored locally.

## What matters for the next iteration

- First run Rust 1.98 fmt/Clippy/workspace tests plus the standalone SDK/read-aloud plugin tests on the
  target Mac and return the complete first error, if any.
- Rebuild/reinstall the Read Aloud plugin before judging the 600-character fix; an old `.wasm` still
  contains the old SDK validation.
- Measure the remaining TTS transition after this preparation change. If CPU spike is gone but audible
  silence remains, separate provider audio padding from fresh-player startup before changing the
  queue again.
- Only if target evidence proves an upstream text cap should the provider manifest/API gain a bounded
  max-text capability.
- Treat macOS system media controls as a dedicated native bridge task rather than mixing it into TTS
  chunk timing work.
