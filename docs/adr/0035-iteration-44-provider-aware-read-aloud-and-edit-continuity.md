# ADR-0035: Iteration 44 provider-aware Read Aloud admission and edit continuity

- Status: Accepted
- Date: 2026-09-16

## Context

Iteration 43 fixed retry priority and made local HTTP work cancellable, but the synthesis scheduler
still admitted up to three requests for every provider. That is useful for remote TTS services, yet it
is counterproductive for `loopback-openai` when the endpoint is a single-GPU VoxCPM server: the
client can put several expensive chunks into the server FIFO before the first response is downloaded.
A later transient failure/retry then competes with already-enqueued lookahead and makes a renderer
that is physically about 0.5x realtime appear closer to 0.25x.

The local provider also used a three-minute wall timeout. Pascal-class hardware can legitimately need
longer for one bounded chunk, so a healthy render could be disconnected just before completion and
then retried from the beginning. Merely increasing the guest timeout is insufficient because both the
SDK and component runtime enforced the same three-minute ceiling.

Two playback-state problems remain adjacent to this scheduling issue. Pause can race with an already
queued terminal player event and advance the logical chunk while the UI is paused. Editing the note
whose immutable speech plan is being played currently invalidates playback without allowing the user
to choose whether to rebuild from the new revision or finish the text they already started.

## Decision

1. Add a persisted host-side `TtsRequestMode` with `Auto`, `Sequential`, and `Parallel` values.
   `Auto` is the default. This is an admission policy only; it is not part of waveform/cache identity
   and does not change `inkvault:tts-provider@0.1.0`.
2. In `Auto`, `loopback-openai` is strictly single-flight at the InkVault worker boundary. A second
   synthesis does not start until the first HTTP response has completed and `prepare_audio` has
   produced playback-ready audio. Other providers keep the existing bounded parallel lookahead.
   `Sequential` and `Parallel` are explicit user overrides.
3. Keep queued lookahead metadata even for sequential mode. Admission, not plan generation, is
   serialized; this preserves current/next ordering and allows prepared/cache state to remain visible
   without creating network/GPU work early.
4. Give local OpenAI-compatible HTTP requests a 30-minute wall-clock ceiling. The runtime and Rust SDK
   raise the cancellable HTTP plan ceiling to the same value. WebSocket retains the previous
   three-minute ceiling because that transport does not share curl's cooperative cancellation path.
   HTTP connect timeout remains at most five seconds; Stop/seek/preemption still terminate curl.
5. Pause owns both physical playback and logical segment completion. The worker does not poll a
   paused player toward `Finished`, and the UI defers a terminal event that raced ahead of the Pause
   control until Resume. Chunk/index advancement therefore cannot happen while status is Paused.
6. On Windows, prepared-audio playback uses one private control file per PowerShell MediaPlayer
   process so Pause/Resume calls WPF `MediaPlayer.Pause()` / `Play()` instead of relying on POSIX
   signals that do not exist on Windows. The control file is removed on completion/reset.
7. Treat a source revision change during active Read Aloud as a user decision boundary. Pause before
   progressing and show three choices:
   - **Update & Continue**: rebuild `SpeechPlan` from the latest document snapshot using the current
     segment source start as the resume anchor;
   - **Keep Old Text**: resume the immutable existing plan and remember only the currently accepted
     live revision so a later edit can prompt again;
   - **Stop**: stop the generation and release its transient/session state.
8. Do not silently patch the old plan with new document text. Speech plans remain revision-bound
   immutable snapshots; rebuilding creates a new generation through the existing start path.

## Consequences

- A default local Vox session cannot have two InkVault synthesis HTTP requests in flight. Server FIFO
  depth is therefore no longer inflated by client lookahead, while Edge/hosted providers retain
  latency-hiding parallelism.
- A slow but healthy old-GPU render is not restarted at the former three-minute client boundary.
  Cancellation remains responsive because the larger timeout is not used as the Stop mechanism.
- Session LRU and Vox persistent/single-flight cache remain complementary: InkVault reuses
  playback-ready audio within one generation; Vox owns cross-request/process render reuse.
- Pause semantics are deterministic even at the player-exit race boundary and on Windows prepared
  audio.
- Editing while listening is explicit rather than destructive. The user can choose newest text,
  immutable old text, or termination without hidden source mixing.
- `Parallel` can still overload a single-GPU local backend if selected manually; the setting is an
  expert override and the UI documents that trade-off.

## Rejected alternatives

- **Always serialize every provider.** This would unnecessarily remove useful remote lookahead.
- **Move all chunk planning into Vox.** InkVault must retain source ranges, follow/seek state and
  provider portability; the server should not own editor semantics.
- **Retry a three-minute timeout indefinitely.** Re-rendering a slow healthy chunk burns more GPU time
  and is exactly the failure mode this iteration removes.
- **Mutate the active SpeechPlan after edits.** It would destroy revision/source-range invariants and
  make cache/seek identity ambiguous.
