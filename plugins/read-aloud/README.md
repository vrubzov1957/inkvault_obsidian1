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
`POST /v1/audio/speech`. Clear HTTP is accepted only for loopback. Speech projection is planned centrally by the host at roughly 1,000 Unicode characters per
provider chunk, with an 800-character preferred minimum and a 1,200-character hard planning cap.
Playback and background recording consume the same `SpeechPlan`, so they cannot drift into separate
chunking rules. A provider that advertises or enforces a lower text limit is not silently given a
different recording splitter; that provider must expose a compatible limit/capability before larger
chunks can be used safely. Transport limits remain 4 MiB per response, 16 MiB queued audio, two
requests in flight, 20 s default/60 s hard.

The provider guest SDK hard cap is **1200 Unicode characters**, matching the host planner's hard maximum so playback and background recording cannot diverge at the plugin boundary.
