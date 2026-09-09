# ADR-0020: Activate bounded TTS provider transport and host-owned Read Aloud UI

**Status:** Accepted  
**Date:** 2026-09-09  
**Supersedes:** the Iteration-29 activation gate in ADR-0018; implements the provider boundary from ADR-0019.

## Context

Iteration 29 established host-owned speech projection/session/highlight/follow behavior and a
`tts-provider@0.1.0` proposal, but installed TTS components still had no typed host invocation,
credential/consent surface, transport, or provider-independent UI. The result was misleading:
an enabled Read Aloud plugin could be discovered, but users could neither configure it in Community
Plugins nor select it from the Activity Rail.

TTS is also a different Component Model world from `document-transform-plugin`. Generating both
worlds into one unqualified bindgen namespace would couple otherwise unrelated ABIs and makes future
profiles collision-prone.

## Decision

- Each public WIT world has its own private generated bindings module in `plugin-runtime`. The
  manifest `api` selects the exact world used for enable-time instantiation. Future API profiles add
  another module/world rather than extending one mega-binding.
- Enabling a TTS plugin calls its typed `providers()` export and compares identity, defaults,
  catalog IDs, network requirement, and capability flags with `plugin.toml`. A manifest is not
  trusted to describe a different component.
- TTS guests only return declarative `local`, HTTP, or WebSocket transport plans. The host validates
  the declared origin ID, relative path, headers, method, request/response caps and timeout before
  transport. Guests receive no raw socket, process, filesystem, editor, audio-device, or credential
  handles.
- Remote origins must be HTTPS/WSS. Clear HTTP/WS is accepted only for loopback origins. Redirects
  are not followed. The WebSocket path is bounded and exists for provider-specific protocols such
  as Edge Read Aloud; it is not a generic plugin networking capability.
- Secrets are keyed by `(plugin_id, secret_slot)` and stored through the OS credential facility.
  Community Plugins only offers set-from-clipboard/clear controls; secret values are never rendered
  back into app state or plugin metadata.
- The first transmission to a selected provider+origin requires explicit host UI consent. Consent
  is persisted as a bounded provider/origin key and can be revoked from Community Plugins.
- Read Aloud configuration and playback controls are host-rendered and independent of plugin
  commands: Activity Rail entry, source/voice/model/speed/follow sidebar and the existing floating
  playback controller. Manual editor/minimap/scrollbar scrolling disables follow while speech is
  active.
- Audio playback remains host-owned. Provider audio is ephemeral; the host does not create a
  persistent TTS cache. The worker reports an explicit audible-start event, and highlight/follow
  publication begins from that event rather than from request dispatch/synthesis start.
- Speech synthesis is a bounded ordered pipeline: at most two provider syntheses are in flight and
  the host keeps the next two sentence segments queued ahead of the audible segment. Playback still
  advances strictly by segment index; prefetched failures are published only when that segment
  becomes current, and Stop/new-generation controls invalidate all queued/prepared old work.

## Transport implementation note

Iteration 30 deliberately keeps transport scoped to the Read Aloud service rather than introducing a
second application-wide async runtime. HTTP uses the platform `curl` executable with no redirects,
no proxy inheritance, bounded output files and private temporary header/body files so credentials do
not appear in argv. WSS uses blocking `tungstenite` + rustls native roots on a dedicated helper
thread. Timeout/stale generation prevents late playback; physical cancellation of a blocked WSS
socket is best-effort and is a known limitation until measurements justify a dedicated async runtime.

## Consequences

Installed TTS providers now have an actual host invocation path and native configuration UI without
weakening the Automation ABI gate from ADR-0016 / the compatibility research. `document-transform`
plugins continue to use their existing world. A future provider/API profile must choose a dedicated
world and enable-time validator instead of adding optional fields to unrelated generated bindings.

The external `curl`/OS credential/audio helper availability and the unofficial Edge protocol require
target-platform smoke tests. Failure is typed and isolated to Read Aloud; note/editor authority is not
transferred to the plugin.
