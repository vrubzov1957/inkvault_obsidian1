# ADR-0037: Iteration 46 TTS transport liveness and render control

- Status: Accepted
- Date: 2026-09-19

## Context

Read Aloud froze for roughly ten minutes at a time and then appeared to heal by itself twenty to
thirty minutes later. The same freeze reproduced on both the Edge WebSocket provider and the local
OpenAI-compatible HTTP provider, and render-to-file showed the same "the lane simply stopped asking
the server for more chunks" behaviour.

Two independent defects produced one symptom.

1. **The producer could block on the consumer.** `ReadAloudWorker` and `ReadAloudRecorder` published
   events through bounded `mpsc::sync_channel` values and used the blocking `send`. The consumer is
   the GPUI `tick` loop. Any stretch without frames - an occluded window, a throttled or suspended
   runloop, one slow tick - filled the buffer and parked the worker thread *inside* `send_event`.
   Playback then stopped mid-chunk, no further provider request was launched, the already-finished
   platform player process was never reaped, and the session silently continued minutes later when
   frames resumed. Because the consumer-side UI sends (`pause`/`stop`/`skip_to`) used the blocking
   `send` on the request mailbox as well, a wedged worker could also freeze the UI thread itself.
   Edge reproducing the freeze is what ruled out the transport as the cause: Edge requests are
   already bounded by the 20 s `DEFAULT_TIMEOUT_MS`.

2. **The local HTTP wall clock was so long that a stall was indistinguishable from patience.** The
   loopback provider asked for a 30-minute per-request ceiling (ADR-0035). A stalled request cannot
   be told apart from a slow one on the client side, so the ceiling did not buy patience - it bought
   a 30-minute frozen queue that only cleared when curl finally gave up. Retrying is not the
   expensive operation that decision assumed: the server keys its persistent raw-waveform cache on
   the full render identity and single-flights identical in-flight renders, so a timeout-driven
   retry is either an immediate cache hit or a join on the render that is already running.

Render-to-file had a third, narrower defect. `RecordingState::cancel` only reset visible state and
bumped a UI-local generation counter. The recorder kept rendering, kept issuing provider requests,
and still wrote the finished file into Downloads, so "cancel" was a no-op with a progress bar.

## Decision

1. Producer-to-UI channels in the Read Aloud worker and the render recorder are unbounded, and the
   producer never blocks. Backpressure stays where it is explicit and audible - the bounded prefetch
   window (`READ_ALOUD_BASE_PREFETCH_AHEAD` / `READ_ALOUD_SLOW_PREFETCH_AHEAD`) and
   `MAX_SYNTHESIS_IN_FLIGHT` - not in the event pipe.
2. Cancellation of render-to-file is owned by `ReadAloudRecorder::cancel`, which both advances the
   shared generation (so the worker abandons the job at its next boundary and never writes the file)
   and cancels the active transport token (so the in-flight request closes immediately). The UI
   adopts the recorder's generation through `RecordingState::cancel_at` instead of inventing one, so
   a late `Canceled` event from the still-unwinding worker cannot be mistaken for the next render.
3. Host-owned exponential backoff re-checks its cancellation token in bounded slices instead of
   sleeping a server-directed `Retry-After` in one uninterruptible call.
4. The bundled local OpenAI-compatible provider asks for a 180-second per-request ceiling, matching
   the WebSocket ceiling so both transports share one budget. The host runtime keeps its 30-minute
   *policy* ceiling; a guest is still allowed to declare a long request, the bundled guest no longer
   does. This supersedes the wall-clock part of ADR-0035.
5. Transport telemetry records the wall time the client actually paid alongside the server-reported
   `X-TTS-Queue-Wait-Ms` / `X-TTS-Generation-Ms` / `X-TTS-Encode-Ms` split, so a residual slow chunk
   can be attributed to a phase instead of being re-guessed.
6. Render-to-file gets an explicit, visible control surface: an active-render row with the job name
   and chunk progress, a Cancel action for the running job, a Clear-queue action, and a visible list
   of queued jobs. The hover tooltip remains as a summary.
7. The active Start control is marked by the link-coloured label alone. The previous accent-tinted
   fill rendered as a red error background behind blue "Running" text.

## Consequences

- A stalled or throttled UI frame can no longer wedge synthesis, playback or rendering. The worker
  keeps polling players, keeps launching lookahead, and keeps draining results.
- Stop/seek/pause gestures can no longer block the UI thread behind a busy worker mailbox.
- A local-provider stall is detected within the bounded ceiling and recovers on retry, usually from
  the server's raw-audio cache, instead of freezing the queue for the length of the old ceiling.
- Worst-case latency for one chunk is bounded by the per-request ceiling multiplied by the retry
  cap, instead of 30 minutes multiplied by the retry cap.
- Cancelling a render actually stops the render and no longer leaves an unwanted file in Downloads.
- No TTS provider WIT ABI change: the guest still declares `timeout-ms` per transport plan.
