# ADR-0018 — Host-owned Read Aloud with bounded WASM providers

**Status:** Accepted (Iteration 29)  
**Date:** 2026-09-09

> **Iteration 32 amendment:** the 600-character segment limit below is historical. ADR-0023 raises the current guest/host hard segment cap to 1200 Unicode characters and centralizes normal speech planning at target 1000 / preferred minimum 800 / hard maximum 1200.

## Decision

InkVault owns speech projection, caret/selection scope, session generation, highlight/follow UI,
secrets, network transport, response limits and audio playback. A trusted local user plugin may
export `inkvault:tts-provider@0.1.0`; it receives one bounded plain-text segment and provider values,
then returns a declarative local/HTTP/WebSocket plan and parses the bounded response.

The guest never receives GPUI/editor objects, raw vault/filesystem/process/socket/audio-device
handles, or secret values. Remote plans name a manifest origin and secret slot. The host validates
exact origin/path/header/method/timeout/size policy, asks first-use consent, injects host-held
credentials, disables redirects and drops stale document/revision/generation results.

Limits are 600 Unicode characters per segment, 256 KiB request, 4 MiB response/audio item, 64 KiB
continuation, two synthesis requests in flight, two-item prefetch, 16 MiB memory-only queued audio,
20 s default and 60 s hard timeout. No persistent audio cache is created.

Edge Read Aloud is an explicit community-grade exception using only host-owned bounded WSS. It is
unofficial and failure-isolated. HTTPS is mandatory remotely; clear HTTP is accepted only for
loopback OpenAI-compatible servers. OS speech remains a local recovery provider.

## Consequences

Provider packages are Obsidian-like user-trusted extensions but execute as Zed-like Wasm
components with value-only authority. UI remains native and consistent. Provider protocol changes
cannot mutate documents, and editing invalidates active speech immediately.
