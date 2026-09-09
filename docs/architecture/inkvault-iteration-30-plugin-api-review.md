# InkVault Iteration 30 — plugin/API compatibility review

**Date:** 2026-09-09  
**Baseline:** `obs_v29.zip`  
**Authority:** `inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs, and
`inkvault-obsidian-api-compatibility-research-v2.md` for the staged compatibility plan.

## 1. What the Iteration-28 “plugin demonstration” was

It was not a search plugin. Iteration 28 kept the native Automation/P2A surface as a host-side
preview behind the Host-Call Topology gate and used the Markdown Cleanup `document-transform@0.1.0`
component as the installed-plugin demonstration. Search remains host-owned (path/Spotlight plus the
existing search-index crate); there is no separate search plugin to implement from that remark.

Accordingly Iteration 30 does **not** invent a search plugin or publish the gated Automation ABI.
ADR-0016 and the compatibility research still require lifecycle/host-call conformance before public
P2A imports are frozen.

## 2. Review of the already-expanded compatibility API

The current source still follows the accepted P2A direction rather than exposing raw core objects:

- opaque/runtime-scoped handles instead of durable `FileId`/`DocumentId` storage;
- revision/version guarded document and metadata mutation plans;
- bounded dynamic command/predicate plans;
- bounded lifecycle/file/metadata event DTOs with generation/resync semantics;
- vault-scoped plugin storage outside the user vault;
- finite host-rendered UI requests rather than arbitrary GPUI/widget access;
- source-preserving frontmatter mutation support;
- per-plugin bounded serial lanes recorded by ADR-0016.

Those are appropriate preparations, but they remain an **internal preview**, not a promise that all
Obsidian JS API calls are live. P2B/P2C/P3 and a JavaScript façade remain deferred exactly as the
research stages them. Iteration 30 does not weaken that gate merely to make TTS work.

## 3. TTS is a separate narrow provider profile

`inkvault:tts-provider@0.1.0` is not an Automation escape hatch. It is a value-in/value-out provider
adapter profile:

1. host derives a revision-bound plain-text speech segment;
2. guest returns a bounded declarative local/HTTP/WebSocket request plan;
3. host applies origin/secret/consent/size/timeout policy and performs transport;
4. guest parses the bounded response into playable audio;
5. host owns playback, highlight, follow-scroll and stale-result suppression.

The guest never receives mutable editor/vault objects, raw network sockets, OS credential handles,
process authority, filesystem authority or an audio-device handle.

## 4. Wasmtime Component Model binding layout

The correct pattern is one generated Rust module per exact WIT world:

- `document_transform_bindings` → `world: "document-transform-plugin"` +
  `path: "../../wit/document-transform.wit"`;
- `tts_provider_bindings` → `world: "tts-provider-plugin"` +
  `path: "../../wit/tts-provider.wit"`.

The manifest `api` selects the typed instantiation path. This prevents generated `exports` and world
symbols from different profiles from colliding and makes future profiles explicit. A future plugin
API world should receive its own binding module and validator; it should not be appended as optional
methods to one mega-world unless an ADR intentionally versions that world.

TTS enablement now invokes typed `providers()` and cross-checks the exported provider metadata with
`plugin.toml`. Merely compiling a component or parsing a manifest is no longer enough to mark a TTS
plugin compatible.

## 5. Read Aloud UI/permission implication

TTS providers do not need document-transform commands to appear in InkVault. The host now exposes a
Read Aloud Activity Rail surface, provider/voice/model/speed/follow controls, a first-use network
consent prompt, Community Plugins configuration/credential controls, and the floating playback
controller. This preserves the compatibility research rule that plugin UI is host-rendered and
bounded.

## 6. Remaining compatibility gates

This iteration intentionally leaves the following outside the public API:

- generic plugin HTTP/socket access;
- arbitrary plugin process execution;
- arbitrary GPUI/DOM surfaces;
- live Automation/P2A host imports before topology/lifecycle conformance;
- P2B metadata collections/query UI, P2C privileged external/network capabilities and P3 JS
  fallback.

Those are not required to implement Read Aloud safely and should remain separate decisions.
