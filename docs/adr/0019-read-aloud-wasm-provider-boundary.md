# ADR-0019 — Host-owned Read Aloud with bounded WASM providers

**Status:** Accepted (Iteration 29), activated by ADR-0020 (Iteration 30)  
**Date:** 2026-09-09

## Decision

InkVault owns speech projection, caret/selection scope, session generation, highlight/follow UI,
secrets, network transport, response limits and audio playback. A trusted local user plugin may
export `inkvault:tts-provider@0.1.0`; it receives one bounded plain-text segment and provider values,
then returns a declarative local/HTTP/WebSocket plan and parses the bounded response.

The guest never receives GPUI/editor objects, raw vault/filesystem/process/socket/audio-device
handles, or secret values. Remote plans name a manifest origin and secret slot. The host validates
exact origin/path/header/method/timeout/size policy, requires host-side consent and host-held credentials before a network profile may be activated.
The concrete bounded transport/UI activation is specified by ADR-0020.

The public WIT and runtime limits are bounded independently from provider-specific service limits.
No persistent audio cache is created. Edge Read Aloud is a community-grade provider candidate
because its consumer WebSocket protocol is unofficial and failure-isolated. HTTPS/WSS is required
for remote origins; clear HTTP/WS is limited to loopback origins. OS speech remains a local recovery
provider.

## Consequences

Provider packages are Obsidian-like user-trusted extensions but execute as Zed-like Wasm
components with value-only authority. UI remains native and consistent. Provider protocol changes
cannot mutate documents, and editing invalidates active speech immediately.
