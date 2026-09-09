# Iteration 29 plugin API review — Read Aloud

The live provider package is `plugins/read-aloud`, beside `plugins/markdown-cleanup`. It exports
`inkvault:tts-provider@0.1.0`; canonical WIT is in `wit/tts-provider.wit`, with SDK/plugin copies.

Profiles included: deterministic offline mock WAV, Edge Read Aloud WSS, current Gemini Interactions
TTS (`gemini-3.1-flash-tts-preview`), OpenAI `/v1/audio/speech`, and loopback OpenAI-compatible
(Qwen/Kokoro/Higgs-style servers). The component owns request encoding/response decoding only.
Host policy owns origin approval, secrets, bounded transport, playback and stale-result checks.

Build: `cd plugins/read-aloud && just setup && just test && just build`. Install the generated
`dist` directory from Settings → Plugins. The manifest declares every origin and secret slot.

Rechecked primary APIs on 2026-09-09: Google Gemini speech generation/model/changelog; OpenAI
speech guide/reference; curl/libcurl WebSocket documentation; supplied edge-tts 7.2.8 protocol.
Command-line curl is not used for WSS. Edge GEC/version mechanics are isolated in the guest and may
need maintenance when the private service changes.
