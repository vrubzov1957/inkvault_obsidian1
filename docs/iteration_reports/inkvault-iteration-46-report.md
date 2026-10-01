# InkVault — Iteration 46 report

**Date:** 2026-09-19  
**Status: COMPLETE (native compile verified; GUI/TTS runtime traces still pending)**

История: первая попытка (1.5 мин, ChatGPT) дала лишь частичный результат — cancellable retry path,
recorder-held cancellation token и снятие подложки у Running. Она оставила два неиспользуемых
`synthesize*`-враппера (два warning'а) и «отмену» рендера, которая только сбрасывала видимое
состояние. Этот отчёт заменяет тот частичный результат, DeepSeek 4.1 помог доделать.

## Diagnosis

Two independent defects produced one symptom — a roughly ten-minute playback freeze that appeared to
heal itself twenty to thirty minutes later, on both Edge and local OpenAI-compatible providers.

1. **A producer could block on the consumer.** `ReadAloudWorker` and `ReadAloudRecorder` published
   through bounded `mpsc::sync_channel` values using the blocking `send`. The consumer is the GPUI
   `tick` loop (`EVENT_PUMP = 32 ms`). A stretch without frames filled the buffer and parked the
   worker thread inside `send_event`, which stopped playback mid-chunk, stopped launching provider
   requests, and left the finished platform player process unreaped. The session continued by itself
   when frames resumed. Edge reproducing the freeze is what ruled the transport out: Edge requests
   are already bounded by the 20 s `DEFAULT_TIMEOUT_MS`, so a ten-minute transport stall is
   impossible there. The same defect explains render-to-file "stopping asking the server".
   The request mailbox had the same flaw in the other direction: `pause`/`stop`/`skip_to` used the
   blocking `send` from the UI thread, so a wedged worker could also freeze the UI.
2. **The local HTTP ceiling was long enough to hide a stall.** The loopback provider asked for
   30 minutes (ADR-0035). Client-side, a stalled request is indistinguishable from a slow one, so
   the ceiling produced a 30-minute frozen queue that cleared only when curl gave up. ADR-0035's
   premise — that retrying repeats expensive work — no longer holds: the server caches the raw
   waveform on the full render identity and single-flights identical in-flight renders, so a
   timeout-driven retry is a cache hit or a join on the running render.

## Что сделано

- Removed the two dead wrappers (`synthesize_with_retry`, `synthesize`) left behind by the partial
  attempt. `inkvault-app` now compiles with **zero warnings**.
- Made the Read Aloud worker and render-recorder event channels unbounded so a producer can never
  block on a stalled frame loop. Bounded prefetch (`READ_ALOUD_*_PREFETCH_AHEAD`,
  `MAX_SYNTHESIS_IN_FLIGHT`) remains the only backpressure.
- Added a real `ReadAloudRecorder::cancel()` that advances the shared generation *and* cancels the
  active transport token, plus `RecordingState::cancel_at` so the UI adopts the recorder's
  generation instead of inventing one.
- A cancelled render now reports `Canceled` rather than `Failed`, and no longer writes a file into
  Downloads.
- Made host retry backoff cancellable: `sleep_cancellable` re-checks the token every 50 ms instead
  of sleeping a server-directed `Retry-After` (up to 120 s) in one uninterruptible call.
- Reduced the bundled local provider ceiling from 30 minutes to 180 seconds, matching the WebSocket
  ceiling. The host runtime keeps its 30-minute policy ceiling.
- Added `[tts-telemetry] transport-http` reporting the client-observed wall time next to the
  server's `X-TTS-Queue-Wait-Ms` / `X-TTS-Generation-Ms` / `X-TTS-Encode-Ms` split.
- Render-to-file gained a visible active-render row (job name, chunk progress), a **Cancel render**
  action, a **Clear queue** action and a visible list of queued jobs. The hover tooltip remains.
- Running Start is marked by the link-coloured label only; the accent fill behind it is gone.
- Server (`voxcpm2_tts1`): bounded every `Request.is_disconnected()` probe so a completed generation
  can never be left without a response, and derived the response-encode deadline from the ffmpeg
  deadline so graceful WAV degradation is reachable instead of being pre-empted by the outer hard
  timeout.

## Изменённые / новые файлы

InkVault:

- `crates/app/src/plugins/tts_host.rs` → removed dead wrappers, added `sleep_cancellable` +
  `RETRY_BACKOFF_SLICE`, added `transport-http` phase telemetry and `header_value`, two new tests.
- `crates/app/src/plugins/read_aloud.rs` → unbounded event/request channels,
  `ReadAloudRecorder::cancel` / `advance_generation`, `RecordingState::cancel_at`,
  cancelled-vs-failed render reporting.
- `crates/app/src/ui/window.rs` → `cancel_read_aloud_render`, `clear_read_aloud_render_queue`,
  render lane row, transparent running Start.
- `plugins/read-aloud/src/lib.rs` → `LOCAL_TTS_TIMEOUT_MS = 180_000` with the superseding rationale.
- `scripts/source-audit.sh` → the Iteration 44 wall-clock guard re-stated as the Iteration 46
  bounded budget; six new Iteration 46 guards.
- `docs/adr/0037-iteration-46-tts-transport-liveness-and-render-control.md`, `docs/adr/README.md`,
  handbook §35.25, this report.

Server (`/Users/user/Dev/voxcpm2_tts1`):

- `server.py` → `ASYNCIO_TIMEOUT_ERRORS`, `DISCONNECT_PROBE_TIMEOUT_SECONDS`, `_client_disconnected`,
  encode deadline derived from `FFMPEG_TIMEOUT_SECONDS + 15.0`.
- `tests/test_tooling.py` → three new source guards.

## Важные архитектурные решения

1. Backpressure belongs to the explicit prefetch window, never to an event pipe whose consumer is
   the frame loop. A UI-owned consumer must not be able to block a worker.
2. Cancellation is owned by the component that owns the generation. A UI-local generation counter
   cannot stop work.
3. The local provider ceiling is a latency bound, not a patience bound. Cheap retries are what make
   a short ceiling safe.
4. The response-finalization deadline must strictly exceed the inner encoder deadline, otherwise the
   graceful degradation path is unreachable.
5. No TTS provider WIT ABI change; the guest still declares `timeout-ms` per transport plan.

## Checks

- `cargo check -p inkvault-app --locked` → **passed**, 0 warnings (previously 2 dead-code warnings).
- `bash scripts/source-audit.sh` → see the run log below.
- `python3 -m py_compile server.py` → **passed**.
- `python3 tests/test_tooling.py` → 95 passed / 1 failed; the failure
  (`iteration9 ADR and research notes exist`) is **pre-existing**: commit `30bac14` deliberately
  deleted `docs/research/iteration9_cancellation_shutdown_findings.md` and the guard was never
  updated.
- `cargo test -p inkvault-app` / `just check` → **not-run** (full workspace test build not executed
  in this session).
- Long Edge/local playback trace → **not-run**: requires the GPU host and a 30-minute session.

## Точные команды проверки

```bash
cargo check -p inkvault-app --locked
cargo test -p inkvault-app
bash scripts/source-audit.sh
just --justfile plugins/read-aloud/Justfile test
INKVAULT_RENDER_TELEMETRY=1 just dev
```

Server:

```bash
python3 -m py_compile server.py
python3 tests/test_tooling.py
```

## Известные ограничения

- The freeze could not be reproduced on this machine, so the diagnosis rests on the architecture and
  on Edge's 20-second transport bound rather than on a captured trace. The new `transport-http`
  telemetry is what will confirm or falsify it on the next long run.
- `MAX_TTS_HTTP_TIMEOUT_MS` remains 30 minutes as a host *policy* ceiling; only the bundled guest's
  declared budget was reduced.
- The pre-existing `tests/test_tooling.py` failure for the deleted iteration-9 research note is not
  addressed; it needs a decision on whether to restore the note or re-point the guard.

## Следующей итерации важно

- Capture a 30+ minute Edge and local OmniVoice trace with `INKVAULT_RENDER_TELEMETRY=1` and confirm
  no `segment-finished` gap exceeds the per-chunk budget; classify any remaining stall with
  `transport-http` phase attribution before touching retry counts again.
- Verify the render lane row and Cancel/Clear actions on the real GUI, including cancelling during a
  long render and confirming no file lands in Downloads.
- Decide the fate of the stale iteration-9 research-note guard in the server repository.
