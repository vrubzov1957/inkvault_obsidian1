# InkVault — Iteration 45 report

**Status: PARTIAL**

Iteration 45 completes provider-neutral speech cleanup, visible/bounded Read Aloud liveness and the
reviewed OmniVoice client contract. Source-level implementation and audit guards are complete. Native
Rust compile/tests and long Windows/macOS playback cannot run in this environment because the pinned
Rust toolchain, `cargo` and `just` are absent.

## Что сделано

- Kept Iteration 44 host-owned scheduling: local Auto remains sequential through playback-ready
  preparation; remote providers retain bounded lookahead; retry/backoff and session LRU remain single
  authorities.
- Made OmniVoice the bundled local default and Auto the default style. InkVault sends neither a
  synthetic seed nor arbitrary narrator prose to OmniVoice; VoxCPM2 retains its continuity seed.
- Moved final text cleanup into the shared core `SpeechPlan`, so Edge, local OpenAI and render-to-file
  receive identical text. Markdown presentation syntax/excluded blocks are removed, `:` and `;`
  become periods, and spoken units ending in letters/digits receive a terminal period.
- `Preparing` now renders an animated spinner. Start is highlighted as busy and has no click handler
  for every active state, preventing duplicate starts.
- Added a deadline to external player processes: measured audio uses a minimum 120 seconds,
  generous 2× duration + 30 s allowance capped at two hours; compressed/unknown-duration output
  (including Edge MP3) uses five minutes. Pause time extends the deadline. Exceeding it kills the
  child and publishes an explicit recoverable playback error.
- Updated provider docs/changelog, added ADR-0036 and handbook §35.24, and added source-audit guards.
  The `tts-provider@0.1.0` WIT ABI remains byte-identical across all three copies.

## Изменённые / новые файлы

- `crates/core/src/speech.rs` → provider-neutral punctuation/terminal cleanup and regression test.
- `crates/app/src/ui/window.rs` → animated Preparing indicator and disabled/highlighted active Start.
- `crates/app/src/plugins/read_aloud.rs` → pause-aware bounded player-process deadline.
- `crates/app/src/platform/macos.rs` → null-safe bridge environment lookup; repairs the staged
  spellcheck contract that the supplied archive documented but did not actually implement.
- `plugins/read-aloud/src/lib.rs` → OmniVoice default/instruction/seed behavior already staged in the
  supplied baseline and retained as the provider half of the reviewed-anchor contract.
- `plugins/read-aloud/README.md`, `CHANGELOG.md` → current behavior and operator guidance.
- `docs/adr/0036-iteration-45-tts-input-liveness-and-reviewed-omnivoice.md` → ADR.
- `docs/adr/README.md` → ADR index.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.24 amendment.
- `scripts/source-audit.sh` → Iteration 45 invariant guards plus synchronization of older guards
  with the archive's schema-13/read-aloud baseline.
- `docs/iteration_reports/inkvault-iteration-45-report.md` → this report.

## Важные архитектурные решения

1. Cleanup is speech-plan semantics, not an OpenAI adapter quirk; live playback and file rendering
   cannot diverge.
2. Busy/duplicate-start prevention is encoded in element ownership: active Start has no handler.
3. Network request timeout and player-process timeout are separate boundaries. The new watchdog does
   not create another synthesis retry loop and excludes paused time.
4. OmniVoice stochastic identity belongs to the server's reviewed profile. The client only sends a
   continuity seed to VoxCPM2.
5. Existing cancellation/backpressure/retry/session-cache architecture is preserved; no ABI change.

## Checks

- `bash -n scripts/source-audit.sh` → **passed**.
- `cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit` → **passed**.
- `bash scripts/source-audit.sh` → **passed**: 642 passed / 0 failed (65 s); all Iteration 45 and
  baseline guards are green.
- `cargo fmt --all --check` → **not-run**: `cargo`/`rustfmt` absent.
- `cargo test --workspace --locked` / `cargo clippy ... -D warnings` → **not-run**: Rust toolchain absent.
- `just check` and standalone WASM provider tests → **not-run**: `just` absent.
- Windows/macOS player watchdog, long Edge session and real local OmniVoice session → **not-run**:
  target platform/audio/GPU runtimes unavailable.
- Final ZIP integrity/exclusion scan → **passed**.

## Точные команды build / run / manual verify

```bash
just bootstrap
just check
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build
just dev
```

Manual matrix:

1. Select Local OpenAI-compatible / OmniVoice / Chernyak / Auto / Request Mode Auto.
2. Read a Markdown note with headings, emphasis, underscores, colon/semicolon and unpunctuated lines;
   inspect server JSONL and confirm only cleaned, terminated text is sent.
3. While the first chunk prepares, verify animated `Loading`, highlighted Start and no duplicate POST
   after repeated clicks.
4. Run at least 30 minutes through local and Edge modes; exercise Pause/Resume, previous/next and Stop.
5. For a watchdog fault injection, replace the platform player with a process that never exits;
   verify an explicit error after the bounded deadline and immediate Stop/seek cancellation.

## Известные ограничения

- Native compilation and platform audio behavior are not validated in this container.
- The player deadline starts only after playable audio exists; provider/network liveness still belongs
  to its own transport timeout/cancellation/retry path.
- The two-minute measured-audio minimum and five-minute unknown-duration fallback deliberately favor
  false-negative latency over killing valid playback; target traces may justify smaller values later.

## Что важно следующей итерации

- Run `just check` with the pinned Rust toolchain and fix any target-only GPUI type/lint issue.
- Capture a 30+ minute trace for Edge and local OmniVoice, including request IDs, player start/exit and
  buffer state; classify any remaining stall by boundary before changing retry counts/timeouts.
- Validate the player deadline on Windows WPF, macOS `afplay` and the selected Linux player.
