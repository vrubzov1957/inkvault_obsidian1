# ADR-0028: Iteration 37 TTS continuity, file-hover surfaces and active-file state

- Status: Accepted
- Date: 2026-09-12
- Supersedes: narrow parts of ADR-0027 concerning Read Aloud navigation lifetime and file tooltip presentation

## Context

Iteration 37 is driven by target evidence from `obs36_comp.md`, `obs36_perf1.md`, Read Aloud
telemetry and the supplied `edge_tts` reference source.

Three defects share a state-boundary problem rather than a renderer problem:

1. Read Aloud treated the currently opened editor document as the speech-plan identity. Navigating
   to another file therefore invalidated a perfectly valid speech plan and stopped playback.
2. File-row visual selection was used as a proxy for the active editor file. That is not stable when
   keyboard/context-menu selection and navigation differ, and it made Follow active file appear
   broken even though the reveal machinery already existed.
3. The iteration-36 metadata tooltip was laid out as a full-width centered surface. On GPUI's
   pointer-anchored tooltip surface this could expand into a very tall empty-looking panel.

The Edge reliability failure has a separate transport cause. The host and runtime limited a bounded
WebSocket response to 512 messages even when the byte limit had not been reached. Edge Read Aloud
can emit more than 512 small metadata/audio WebSocket messages for a perfectly ordinary bounded
speech segment. The current Python `edge-tts` reference instead consumes frames until `turn.end`,
with byte-oriented audio streaming and no equivalent 512-message cutoff. `edge-tts` 7.2.8 also
keeps the Edge endpoint/MUID/GEC flow and computes long-stream offsets from 48 kbps CBR audio bytes.

The supplied playback telemetry shows another important distinction: the successor may be prepared
for tens of seconds while the audible boundary still creates a new platform player process. More
lookahead can improve resilience against provider stalls, but it cannot make a per-segment process
handoff physically gapless.

## Decision

### Speech-plan lifetime

- A live Read Aloud plan is owned by `SpeechPlan.document_id` and `revision`, not by the currently
  visible editor document.
- Navigation to another file does not stop playback or background rendering.
- If the visible file differs from the spoken file, Follow is disabled automatically. `To file`
  becomes emphasized and navigates back to the plan's file before revealing the current chunk.
- Editing the actual spoken document still invalidates the plan, because its source ranges are no
  longer trustworthy.

### Background rendering

- File rendering is a FIFO host queue, independent of editor navigation.
- One recording worker renders at a time; additional jobs remain bounded in the in-process queue.
- The panel shows the number of active/queued jobs and exposes a compact hover summary containing
  middle-elided file names and completed/total chunk counts.
- Completed files use the source note stem plus a sanitized provider suffix (for example `_edge`)
  in Downloads. The existing private temporary assembly and atomic final copy are retained; partial
  provider output is not exposed as a valid final file.

### Edge WebSocket compatibility

- The response byte cap remains the security/resource authority.
- The independent message-count ceiling is increased from 512 to 8192 in both the host transport
  collector and plugin-runtime validator. This is still bounded, but no longer rejects normal Edge
  streams solely because the service chose smaller frames.
- Playback lookahead increases to two ordinary successors and three successors for slow synthesis,
  with at most three synthesis jobs in flight. This is resilience headroom, not a gapless claim.
- No provider-specific Edge socket implementation is added to the application host. The guest
  remains responsible for Edge protocol details inside the existing TTS provider boundary.

### Gapless playback boundary

The correct physical solution for Edge remains a persistent/native playback stream or queue fed by
streaming provider audio, with logical chunk-boundary events layered on top for Follow/Next/Previous.
The current `tts-provider@0.1.0` ABI returns one complete bounded payload per segment, and the host
starts a platform player per payload. Pretending that extra prefetch removes that encoded/player
boundary would hide the root cause.

Therefore Iteration 37 fixes the false WebSocket-cap failures and increases lookahead, but does not
claim true gapless Edge playback. A versioned streaming provider ABI plus persistent player queue is
required before that claim can be made. That migration must preserve byte/backpressure limits,
provider consent/origin enforcement, cancellation, pause/resume and current-chunk source mapping.

### File/sidebar UI state

- Tree and Flat Files rows derive the active highlight directly from `vault.active_file()`;
  selection remains a separate secondary state.
- Existing Follow active file reveal/ancestor expansion remains authoritative.
- File hover surfaces are compact, left-aligned and pointer-anchored by GPUI. Files show full name,
  creation time and modification time. Folder hovers show only immediate child file/folder counts.
- The breadcrumb filename reuses the compact metadata surface for full name + modified timestamp.

### Floating panels and Git

- The Read Aloud panel is an occluding input surface so clicks do not fall through into the editor.
- Git history is anchored from the right document-control cluster rather than legacy sidebar
  geometry. The active Git icon uses an outline/emphasis state without a filled black background.

## Consequences

- Navigation and speech/render state are no longer accidentally coupled.
- Edge synthesis failures caused only by >512 response frames should disappear while the 4 MiB
  response cap remains intact.
- More successors can be ready during transient Edge stalls at the cost of up to three concurrent
  bounded synthesis requests.
- File rendering becomes composable across navigation and multiple files.
- True Edge seam elimination remains a known architectural migration, not a hidden host bypass.
- No new dependency is introduced.

## Verification

Static guards pin the new ownership, queue, active-highlight, tooltip, Git anchor and bounded Edge
transport invariants. Native Rust fmt/test/clippy/build and macOS audio/GPUI verification remain
required on a target machine because the artifact environment has no Rust toolchain or macOS GUI /
audio runtime.
