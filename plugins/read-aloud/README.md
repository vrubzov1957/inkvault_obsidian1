# Read Aloud Providers (WASM)

Buildable/installable provider component for `inkvault:tts-provider@0.1.0`, beside
`plugins/markdown-cleanup`. It contains mock, Edge Read Aloud, Gemini, OpenAI and loopback
OpenAI-compatible profiles. The guest has no GPUI/editor/filesystem/process/socket/audio-device or
secret authority; it returns bounded declarative transport plans to the host.

## Build/test/install

```bash
cd plugins/read-aloud
just setup     # only if pinned Rust/wasm32-wasip2 is missing
just test
just build
```

`dist/` contains the component, `plugin.toml` and the host-tinted `icon.svg` illustration.

Install `plugins/read-aloud/dist` from **Settings → Plugins → Install local plugin**, review the
origin/secret disclosure, enable it, then select a profile under **Settings → Read Aloud**.

Secrets are entered in host UI and stored in OS credentials, never in plugin memory or settings
JSON. Edge uses a private, unsupported service and may break; Gemini uses
`POST /v1beta/interactions` with `gemini-3.1-flash-tts-preview`; OpenAI and local servers use
`POST /v1/audio/speech`. Clear HTTP is accepted only for loopback and private local-network hosts.
Speech projection is planned centrally by the host at roughly 1,000 Unicode characters per
provider chunk, with an 800-character preferred minimum and a 1,200-character hard planning cap.
Playback and background recording consume the same `SpeechPlan`, so they cannot drift into separate
chunking rules. A provider that advertises or enforces a lower text limit is not silently given a
different recording splitter; that provider must expose a compatible limit/capability before larger
chunks can be used safely. The host still bounds response/queued-audio sizes. HTTP synthesis plans may
use up to a 30-minute wall timeout so an old local GPU is not cancelled near completion; WebSocket
plans keep the 180-second safety ceiling. The bundled loopback OpenAI-compatible profile requests the
30-minute HTTP window while curl keeps a short 5-second connect timeout and remains cooperatively
cancellable by Stop/seek.

Request concurrency is a **host policy**, not part of the provider ABI or waveform cache identity. In
**Settings → Read Aloud → Request Mode**, `Auto` serializes `loopback-openai` (the next synthesis is not
started until the previous HTTP response has been prepared as playable audio) while remote providers
retain bounded parallel lookahead. `Sequential` and `Parallel` explicitly override that admission
policy for unusual providers.

The provider guest SDK hard cap is **1200 Unicode characters**, matching the host planner's hard maximum so playback and background recording cannot diverge at the plugin boundary.

Read Aloud keeps the existing `style` string in `inkvault:tts-provider@0.1.0`; the host sidebar
exposes Auto by default plus Narrator, Neutral, Calm and Expressive presets. OmniVoice receives no
free-form prose instruction in Auto mode and only receives a valid comma-separated native tag set
when one is explicitly configured. Changing style during active playback stops the current
generation first so prefetched audio with the old instruction is not mixed into the new delivery.

Provider-neutral cleanup happens in the shared host `SpeechPlan` before Edge/OpenAI selection and is
also reused by render-to-file: Markdown syntax/excluded code is removed, colon and semicolon become
period boundaries, and a spoken unit ending in a letter or digit receives a period.

## Pointing a profile at a TTS server on the local network

The `loopback-openai` profile talks to a local OpenAI-compatible server through the `loopback`
origin declared in `plugin.toml` (looped back to `http://127.0.0.1:8000` by default). It uses
`POST /v1/audio/speech` with an optional `loopback-api-key` bearer secret. To use a server running
on another machine on your LAN, change the origin there and rebuild/reinstall the plugin:

```toml
[[network.origins]]
id = "loopback"
origin = "http://192.168.1.50:8000"
```

The host accepts cleartext HTTP/WS only for loopback and private LAN hosts
(`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, and IPv6 unique-local `fc00::/7`); any other
host must be served over HTTPS/WSS. Update `[[providers]]` voices/models for the server if it uses
different names than the defaults (`model = "current"`, `voice = "default"` fit a Higgs Audio v3
Studio instance).

When the selected loopback model is exactly `voxcpm2`, the plugin also sends two deliberately local
extensions: a conservative `language="ru"` hint when Cyrillic strongly dominates the segment, and a
stable non-zero `seed` derived from model/voice/style/language but **not** from segment text. That
keeps independently planned InkVault chunks on one stochastic anchor. These extensions are not sent
to public OpenAI and are not sent to other local models such as OmniVoice/Kokoro/Qwen/Higgs.
OmniVoice keeps the reviewed stochastic seed declared by the server voice profile.
