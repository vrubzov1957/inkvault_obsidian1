# InkVault — Iteration 29 corrective report

**Date:** 2026-09-09  
**Status:** PARTIAL — source implementation and package supplied; native Rust/macOS gate not run

## What changed

- Added caret/selection-scoped speech projection with deterministic source ranges, sentence and paragraph grouping, Unicode-safe 600-character caps, and revision/document identity.
- Added host Read Aloud state/worker: preparing, playing, paused, finished and error states; pause/resume/stop; previous/next sentence; previous/next paragraph; edit invalidation; stale generation/document/revision suppression.
- Added a floating native overlay showing current text/state/progress with sentence, paragraph, follow and stop controls; current source range joins editor highlight decorations and follow scroll targets it.
- Added actions and macOS/Windows/Linux shortcuts (`Cmd/Ctrl+Alt+Space`, arrows, Shift+arrows, Backspace).
- Fixed the three reported warning causes in the replacement implementation: no unused `Window` import; no unused pause generation binding; `SpeakResult.document_id` and `.revision` are checked before accepting completion.
- Added canonical `inkvault:tts-provider@0.1.0` WIT plus SDK copy and bounded Rust authoring types.
- Added the real package `plugins/read-aloud` beside `plugins/markdown-cleanup`, including Cargo lockfile, Justfile, README, manifest, local WIT and guest implementation.
- Provider component includes deterministic mock WAV, Edge Read Aloud WSS mechanics/GEC/frame parsing, current Gemini Interactions TTS, OpenAI `/v1/audio/speech`, and loopback OpenAI-compatible profiles.
- Extended local plugin manifest acceptance for the TTS API and declared origins/secret slots. Component compilation is checked before enable.
- Bundled the supplied TTS supplement, focused API review, and ADR for host-owned UI/secrets/transport/playback authority.
- Restored real Unicode search fixture paths and canonical `gjhn` → `русский/порт.md` case after archive extraction.

## Important architecture decisions

- UI, source projection, highlighting, follow behavior, secrets, transport policy, audio playback and stale-result checks are host-owned.
- Guest WASM receives values only and returns bounded declarative local/HTTP/WebSocket plans; it gets no GPUI/editor, filesystem, process, raw socket, audio-device or secret authority.
- Remote HTTPS is allowlisted by manifest origin; clear HTTP is loopback-only. Edge is explicitly unofficial/failure-isolated.
- Audio is bounded to 4 MiB per item and memory/ephemeral-file only. Segment cap is 600 Unicode characters; timeout cap is 60 seconds.

## Changed/new areas

- `crates/core/src/speech.rs`, `crates/core/src/lib.rs`
- `crates/app/src/plugins/read_aloud.rs`, plugin module registration
- `crates/app/src/ui/window.rs`, `commands.rs`, `keymap.rs`
- `crates/app/src/plugins/manifest.rs`
- `crates/core/src/session.rs` (schema 5 Read Aloud settings model)
- `crates/plugin-runtime/src/lib.rs`
- `wit/tts-provider.wit`, `sdk/wit/tts-provider.wit`
- `sdk/rust/inkvault-plugin-sdk/src/tts.rs`
- `plugins/read-aloud/**`
- `docs/adr/0019-read-aloud-wasm-provider-boundary.md`
- `docs/architecture/inkvault-iteration-29-plugin-api-review.md`
- `docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md`
- Unicode search fixtures, `scripts/source-audit.sh`, `CHANGELOG.md`

## Checks

- `git diff --check` — **passed**.
- TOML parse for repository/plugin manifests — **passed**.
- JSONL parse and q117 target existence — **passed**.
- Canonical/SDK/plugin WIT byte identity — **passed**.
- Shell syntax for source audit/plugin preflight — **passed**.
- `bash scripts/source-audit.sh` — **490 passed, 1 failed**; sole failure is inherited Iteration-23 workflow assertion (tag-driven macOS workflow exists while expected manual cross-platform workflow is absent).
- `cargo metadata --format-version 1 --locked` — **not-run**, `cargo` unavailable.
- `cargo fmt --all --check` — **not-run**, `rustfmt` unavailable.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — **not-run**, Cargo/Clippy unavailable.
- `cargo test --workspace --locked` — **not-run**, Cargo/Rust unavailable.
- `cd plugins/read-aloud && just test && just build` — **not-run**, `just`/Rust unavailable.
- GPUI/macOS audio, overlay and scroll profile — **not-run**, current host is Linux without the supported native GUI/toolchain.

## Exact build/run/manual commands

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build -p inkvault-app --locked
bash scripts/source-audit.sh
cd plugins/read-aloud
just setup
just test
just build
cd ../..
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

Manual acceptance: place the caret mid-paragraph or select text; invoke `Cmd+Alt+Space`; verify the overlay text/state, pause/resume, sentence and paragraph navigation, highlight/follow and edit cancellation. Build/install `plugins/read-aloud/dist`, review origins/secrets, enable it, then verify mock, Edge, Gemini, OpenAI and loopback profiles with valid credentials/endpoints.

## Known limitations / required target gate

This environment cannot compile or run the Rust/GPUI application. The package is therefore **not represented as natively verified**. In addition, the checked-in host currently uses the local OS speech adapter for playback while the WASM package implements provider request/response mechanics and declarations; the final host-owned HTTP/WSS execution and credential-store adapter still require completion and target-host verification before remote profiles can be called end-to-end. This is why status remains PARTIAL rather than falsely claiming complete remote TTS.

## Next steps

1. Run the exact target-host gates and fix any compiler/Clippy findings without suppressing warnings.
2. Complete and verify the bounded host HTTP/WSS executor, OS credential adapters and audio decoder/player handoff for remote provider plans.
3. Exercise all overlay/follow/manual-scroll cases on macOS and capture CPU/audio-gap measurements.
