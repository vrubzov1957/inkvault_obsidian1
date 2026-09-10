# ADR-0023: Playback-ready TTS preparation and Iteration-32 editor/search corrections

**Status:** Accepted  
**Date:** 2026-09-11  
**Refines:** ADR-0005 Live Preview reveal policy, ADR-0017 progressive search publication,
ADR-0018 bounded TTS provider contract, ADR-0020 host-owned TTS playback, ADR-0021 Read Aloud
buffering, and ADR-0022 editor scroll hot-path policy.

## Context

Iteration 32 combines several target-observed correctness problems whose local symptoms crossed
existing subsystem boundaries:

- pipe-table source was projected only as ordinary Markdown lines, so an inactive table never had a
  semantic rendered form;
- Enter could move the source caret onto a newly-created row before GPUI `ListState` knew that row,
  leaving the caret below the visible viewport;
- Spotlight's FTS model correctly ranked one row per file, but file-scoped search needs occurrence
  identity rather than another copy of the same file row;
- Read Aloud called a provider result `Prepared` while PCM conversion, private-file creation and
  platform-player setup still happened synchronously at the audible boundary. Target observation
  showed a CPU spike and an extra inter-chunk pause at exactly that transition;
- the virtual filename header used the rename selection model for keyboard operations but did not
  extend that selection during a mouse drag;
- the editor scrollbar deliberately used stable source-line estimates to avoid Iteration-26/31
  thumb jitter, but the same estimate was also used as the progress denominator. Wrapped/tall rows
  therefore allowed the thumb to reach its visual bottom before the real list did.

Current Obsidian releases expose richer Live Preview table interaction, including table row/column
operations. That is useful compatibility evidence, but InkVault's foundation handbook still defers a
full cell-editor/WYSIWYG table subsystem. The minimal compatible step is therefore rendered tables
while inactive, with whole-table source reveal while the caret is inside the table.

For macOS media controls, Apple's supported application integration is `MPNowPlayingInfoCenter` plus
`MPRemoteCommandCenter` (and playback-state publication on macOS). InkVault currently plays provider
audio through a host-spawned platform process and forbids unsafe Rust. Adding real system Now Playing
controls would therefore require a native MediaPlayer bridge/lifecycle rather than a small `afplay`
flag or GPUI decoration. It is outside the user's "if cheap/simple" condition for this iteration.

Primary compatibility references rechecked for this decision:

- Obsidian changelog: https://obsidian.md/changelog/
- Apple `MPNowPlayingInfoCenter`:
  https://developer.apple.com/documentation/mediaplayer/mpnowplayinginfocenter
- Apple `MPRemoteCommandCenter`:
  https://developer.apple.com/documentation/mediaplayer/mpremotecommandcenter

## Decision

### Markdown tables

- The core `DisplayMap` recognizes conservative pipe-table groups from a header row plus a valid
  delimiter row. Escaped pipes and inline-code pipes do not split cells.
- Outside the active table, header/body rows expose semantic cell metadata and the delimiter row is
  rendered structurally. Header alignment markers drive left/center/right presentation.
- If the caret enters any row in the group, the **whole table group** reveals source. This preserves
  semantic editability without inventing an independent table-cell document model.
- Full Obsidian-style cell navigation, row/column drag controls and WYSIWYG structural mutation stay
  deferred until a dedicated table-editing design is justified.

### Caret reveal after newline

- Enter/newline editing queues a physical source-line reveal request **after** mutation.
- The request is consumed only after the updated projection and `ListState` item count are
  synchronized, then `scroll_to_reveal_item` makes the new caret row visible.
- Source/caret remains authoritative; no pixel-scroll mutation is mixed into the document edit.

### Spotlight occurrence model

- FTS5 remains one indexed/ranked row per file. Global and folder search therefore remain one
  candidate per file.
- Global/folder rows may carry the first exact body occurrence plus the total literal occurrence
  count for presentation/jump fast-path purposes.
- Exact file scope expands the confirmed FTS file hit into source-ordered literal occurrences. Each
  candidate has a stable exact byte range, one-based occurrence index and total count, so candidates
  can share the same filename while differing by context.
- The UI shows filename once, an optional occurrence-count badge on the right, and a single-line
  highlighted context row beneath it. File scope shows all occurrence candidates; unscoped Spotlight
  stays bounded to the existing ranked tranche.

### TTS chunking and audible-boundary work

- Provider-agnostic speech planning has one centralized policy:
  `TARGET_SPEECH_SEGMENT_CHARS = 1000`, `MIN = 800`, `MAX = 1200`.
- The Rust guest SDK hard segment validation is raised from 600 to 1200 Unicode characters so
  the provider boundary accepts every segment the host planner is allowed to emit. The reported
  `segment must contain 1..=600 characters` failure is therefore traced to InkVault's own stale
  SDK contract, not treated as evidence of an upstream server limit. This supersedes only the
  segment-size value in ADR-0018; request/response/timeout/security bounds remain unchanged.
- Packing prefers complete paragraph boundaries when they fit the hard cap and avoids consuming only
  a short opening sentence from a long next paragraph merely to pad the previous chunk. Oversized
  paragraphs still split at safe sentence/word units. Playback and background recording consume the
  same `SpeechPlan`; they do not own separate splitters.
- `Prepared` now means **host playback-ready audio artifact**, not merely provider response bytes.
  PCM-to-WAV conversion and private temporary-file materialization happen on the synthesis worker
  before the prepared item is published. Starting a prepared plugin item performs only the bounded
  platform-player spawn; the private artifact is owned by RAII for the playing child's lifetime.
- This removes known conversion/file I/O from the audible handoff. It does not claim zero gap: an
  external provider can contain trailing/leading silence, and spawning a fresh platform player per
  chunk still has measurable startup cost. Target audio/CPU traces remain the evidence gate.
- If a remote provider independently enforces a lower text limit, it cannot simultaneously receive
  800-1200-character requests. InkVault will not hide that external conflict by letting recording
  silently use a divergent splitter. Provider limit negotiation/manifest capability is a follow-up
  compatibility change only if target testing finds such a real upstream limit.
- Floating Read Aloud text is whitespace-flattened and one-line bounded; controls have larger icons
  and host-rendered tooltips. Re-enabling Follow during active playback immediately reveals the
  current chunk.
- Native OS Now Playing/remote-control integration is deferred under the explicit cheap/simple gate;
  it requires a MediaPlayer bridge and lifecycle design.

### Header selection and scrollbar position

- Header rename uses the existing UTF-8-safe `RenameEdit.selection_anchor` for mouse press/drag as
  well as keyboard selection. A non-drag click collapses the temporary pointer anchor on release;
  a real drag keeps the selected range.
- `ListState` remains the only scroll owner. Stable source-unit estimates continue to determine
  whether the editor scrollbar exists and the **thumb extent**, preserving the no-jitter invariant.
- Previous completed materialized-row prepaint bounds may correct the thumb's **progress** by
  estimating the actually visible source-unit overlap. This geometry is observational only: it does
  not become minimap authority, cannot own scroll state and is refreshed by the next prepaint.
- Dragging the thumb to its terminal position targets the final `ListState` item and lets GPUI apply
  its real bottom clamp instead of stopping at a source-height estimate.

## Consequences

Iteration 32 gains a useful rendered-table state without constructing a second editor, exact
file-scoped Spotlight occurrence navigation without changing FTS schema/ranking authority, and a
narrower audible handoff whose expensive conversion/file work is overlapped with current playback.
The scrollbar keeps stable sizing while no longer treating an estimated viewport height as proof of
real bottom.

The trade-offs are explicit: table rendering is not yet a full Obsidian table editor; any independently
verified upstream text limit below the new central policy would need capability negotiation; and macOS system media controls
remain a separate native-integration task rather than an unsafe or ad-hoc process-control shortcut.
