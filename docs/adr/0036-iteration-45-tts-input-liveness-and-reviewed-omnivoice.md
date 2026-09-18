# ADR-0036: Iteration 45 TTS input, liveness and reviewed OmniVoice ownership

- Status: Accepted
- Date: 2026-09-18

## Context

Read Aloud already owned bounded admission, retry and playback-ready buffering, but the launch UI did
not make `Preparing` visibly busy and still rendered Start as an ordinary clickable action. External
player processes also had no completion deadline, so a platform player that stopped reporting exit
could hold the logical segment forever even though its audio file was valid.

The speech projection removed most Markdown syntax but did not consistently terminate every spoken
line/chunk and treated semicolons as provider-specific prose. The loopback provider also sent a
synthetic seed and free-form narrator instruction to OmniVoice, overriding a reviewed stochastic
voice or violating OmniVoice's closed instruction vocabulary.

## Decision

1. Speech cleanup remains host-owned in the shared `SpeechPlan`, before provider selection. Reading
   projection removes Markdown markers and excluded blocks; colon and semicolon become sentence
   boundaries; a unit ending in a letter or digit receives a period. Playback and file rendering
   therefore send the same clean text to Edge and OpenAI-compatible providers.
2. While the current segment is `Preparing`, the launch panel continuously renders a spinner and a
   highlighted `Loading` state. Start has no click handler until the session is idle/finished.
3. Prepared external audio playback receives a deadline derived from known audio duration, with a
   two-minute minimum and generous multiplier. Formats whose duration is not inspectable (including
   Edge MP3) receive a conservative five-minute boundary. Pause time extends either deadline. A
   wedged player is killed and becomes an explicit recoverable playback error instead of silently
   blocking forever.
4. Keep provider-aware admission, priority retry, cooperative HTTP cancellation and the bounded
   session LRU from ADR-0034/0035. No second retry loop or persistent client audio cache is added.
5. OmniVoice is the bundled loopback default. Auto reading style sends no arbitrary prose
   instruction to it, and InkVault sends no synthetic continuity seed; the server's reviewed voice
   profile owns that stochastic anchor. VoxCPM2 retains its stable client continuity seed.

## Consequences

- Text cleanup is consistent across providers and cannot drift between live playback and render-to-file.
- A waiting session is visible and cannot be double-started.
- Platform player failure is bounded without treating Pause as elapsed playback time.
- Network timeouts/retries still operate at the transport boundary; the player watchdog covers the
  distinct post-download process boundary.
- The TTS provider WIT ABI remains unchanged.
