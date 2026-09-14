# ADR-0034: Iteration 43 priority-aware Read Aloud recovery and bounded session buffer

- Status: Accepted
- Date: 2026-09-14

## Context

Read Aloud already owned the speech plan, playback state and bounded lookahead while the WASM
provider owned only request/response adaptation. That separation is sound, but the previous retry
implementation slept inside independent synthesis helper threads. With a FIFO TTS backend, a failed
current chunk could therefore retry behind speculative future chunks. A future chunk could become
ready while the chunk required for audible progress reached `Error`, which made the player look
stalled even though the server was still working.

Dropping the worker receiver also did not stop the blocking `curl` transport. Seek/stop could abandon
a client-side future while the HTTP connection and server generation remained alive. Finally,
prepared audio was owned only by the immediate playback handoff: there was no bounded session cache
to support cheap backward/forward seeking or to expose which speech-plan sections were already
buffered.

## Decision

1. Keep `inkvault:tts-provider@0.1.0` and the OpenAI-compatible speech request schema unchanged.
   Scheduling, retry and caching remain host concerns; no server-side priority/job protocol is added.
2. Interpret standard OpenAI retry signals at the host HTTP boundary: connection failures plus
   HTTP 408, 409, 429 and 5xx are retryable unless `x-should-retry` explicitly overrides them.
   Positive numeric `retry-after-ms`/`Retry-After` values up to two minutes override local backoff;
   a longer requested delay is treated as non-retryable for the interactive request.
3. Move playback retry timing into the Read Aloud scheduler. The chunk required for audible progress
   always wins over lookahead. Prefetch gets at most two background attempts; later attempts become
   foreground-only until that chunk is actually needed. A current-chunk retry blocks additional
   speculative launches during its backoff.
4. When the current chunk fails transiently, cooperatively cancel in-flight future HTTP synthesis and
   requeue it. The cancellable curl boundary closes the socket on seek/stop/preemption, allowing a
   conforming server such as VoxCPM Iteration 11 to drop the disconnected waiter/job instead of doing
   stale work ahead of playback.
   Pause/resume/stop/seek control messages are delivered reliably rather than via best-effort
   mailbox writes; provider/network work remains outside the scheduler thread so control delivery
   never waits for synthesis itself.
5. Keep successful prepared audio in a per-generation, file-backed session LRU capped at 24 entries
   and 64 MiB. `PreparedAudio` is shared by `Arc`, so cache/playback references do not duplicate audio
   bytes. Eviction or session reset drops the last reference and removes the private temp file; a
   best-effort startup sweep removes crash leftovers older than 48 hours.
6. Seeking is segment-granular and stays inside the immutable current `SpeechPlan` generation. The
   player timeline visualizes up to 120 contiguous segment buckets, distinguishes active/rendering,
   ready and cached ranges, and seeks by clicking a bucket. It does not pretend to provide
   millisecond seek inside an externally spawned player process where no reliable playhead exists.
7. Retrying from the Error state retries the exact current plan segment. It must not rebuild the plan
   from the editor's current caret, because editor navigation may have moved since playback started.

## Consequences

- A current transient failure no longer competes with speculative future requests for a FIFO local
  renderer. Already completed future audio remains reusable instead of being discarded.
- Stop/seek/preemption can release local server work promptly without any Vox-specific API field.
- Backward and forward segment seeking is fast when the section remains in the bounded session cache;
  cross-session reuse still belongs to the server's persistent render cache.
- The bounded client cache consumes temporary disk, not an unbounded in-memory audio vector. The
  renderer still keeps only small request/state metadata in memory.
- System TTS preparation is platform-native and is not fully cooperatively cancellable; the network
  provider path used by local OpenAI-compatible/Vox synthesis is cancellable.

## Rejected alternatives

- **Custom server priority/job IDs.** They would couple InkVault to one backend and are unnecessary
  when cancelling stale HTTP and scheduling the current segment first solves the FIFO problem.
- **Persistent InkVault audio cache.** Vox already owns a content-addressed persistent render cache;
  duplicating it would create two invalidation/retention authorities.
- **Unbounded lookahead or cache.** It improves hit probability at the cost of disk/memory leaks and
  makes a slow current chunk compete with work the listener may never reach.
- **Time-based waveform seek.** The current external-player abstraction does not expose a trustworthy
  cross-platform playhead. Segment seek is deterministic and matches the speech-plan ownership model.
