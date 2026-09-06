# ADR-0006 — Experimental local `DocumentTransform` plugin runtime

**Status:** Accepted for the Iteration 16 developer-preview slice; production/community release activation remains gated by the P0 macOS feasibility evidence in `inkvault-plugins-markdown-cleanup-supplement-v2.md`.

## Context

The handbook deliberately deferred plugin/script execution and treats a new runtime/scheduler as an ADR-level change. Iteration 16 needs a real end-to-end plugin path that a 1–2 person team can maintain: build one plugin, install its compiled component from disk, enable/disable/remove it, run a document transform, preview the proposal, and apply it as one revision-guarded undo transaction.

The reconciled plugin research selects a deliberately narrow first contract: immutable source value in, bounded source edits out. It explicitly does not authorize live editor objects, arbitrary GPUI/DOM UI, vault/filesystem/network authority, background callbacks, marketplace/update machinery, or an Obsidian JavaScript compatibility runtime.

## Decision

1. Add one isolated `crates/plugin-runtime` crate. It may depend on Wasmtime/WASIp2, but must not depend on GPUI, `inkvault-core`, or `inkvault-search-index`.
2. The app owns plugin discovery/install/enable/disable/uninstall and the worker queue. Wasmtime/component execution occurs only on one bounded dedicated worker thread, never on the GPUI foreground thread.
3. The first ABI is experimental `inkvault:document-transform@0.1.0`. The guest receives only `{ command-id, source, preferred-line-ending }` and returns a proposal `{ edits, summary, warnings }`.
4. `DocumentId`, expected `Revision`, plugin identity, preview policy, and mutation authority remain host-owned. Guest output can never select a target document or revision.
5. The host validates byte ranges, UTF-8 boundaries, overlaps and bounded output, then creates a trusted `TransformPlan`. Apply rechecks revision and uses the generic core `apply_batch_as_transaction` primitive so the change is exactly one Undo transaction.
6. All v0.1 transforms are previewed before Apply. A stale preview is rejected rather than rebased.
7. Local install treats the selected `.wasm`/directory as input only. The manifest/component are validated, copied into app-owned plugin storage under a path-safe manifest id, and only the installed copy executes. Symlink inputs, oversized packages and malformed manifests are rejected.
8. Enabling validates that the component can instantiate against the exact WIT world first. Disable removes registrations immediately; uninstall removes the app-owned installed copy.
9. The v0.1 manifest is intentionally tiny: plugin identity plus declarative document-transform commands and an optional activity-rail contribution. No generic capability/settings/event abstraction is added before a concrete need.
10. Pulley is the default developer-preview engine. This is not a claim that the production macOS P0 packaging/performance gate passed. Cranelift is not an automatically accepted fallback.
11. WASIp2 support is scoped to `plugin-runtime`. A transitive Tokio dependency introduced by `wasmtime-wasi` is allowed only inside that dependency graph; InkVault application code must not import or run Tokio.
12. In-process Wasmtime is a capability/data-authority boundary for ordinary plugins, not a promise of process isolation against a runtime exploit.
13. The WIT profile remains experimental/internal in this iteration. There is no public ABI compatibility promise until the later P2 gate.

## Why this is the smallest maintainable slice

There is one runtime crate, one app-side plugin module, one serial worker, one WIT world, one package format, one generic preview surface and one generic core transaction primitive. The bundled/example Markdown Cleanup plugin uses the same public-shaped path as a manually installed plugin; it has no privileged API.

The pure cleanup engine remains runtime-independent, so the project can keep the transform semantics even if the production runtime decision is later deferred or changed.

## Production activation gate remains open

This ADR authorizes the implementation and local developer-preview path only. Before calling the plugin platform production-activated, P0 still requires the supplement's evidence, including the exact release build, dependency/license audit, measured Pulley/conditional Cranelift performance, memory/fuel failure behavior, and Developer ID + hardened runtime + notarization + stapling + Gatekeeper execution on macOS Apple Silicon.

The current artifact environment is Linux and has no Apple signing/notarization path, so Iteration 16 cannot close that gate.

## Iteration 21 clarification — host-owned derived diff

Iteration 21 makes the generic preview surface Git-like without changing this ADR's authority boundary. After a guest proposal has passed host validation, the app may derive and cache before/after preview rows and changed byte ranges from the trusted `TransformPlan`. This derived diff is host UI state only. It is computed once per accepted proposal and virtualized for painting; it is not a new guest capability, is not serialized into the WIT ABI, and does not move Apply/Undo or preview policy into the plugin.

The reference Markdown Cleanup plugin therefore remains an ordinary v0.1 document-transform guest: it selects cleanup semantics and returns edits; the app owns how those edits are reviewed.

## Iteration 22 clarification — complete preview and transport batching

Iteration 22 removes the old preview character cutoff and moves complete trusted-plan diff construction to the background executor. This does not enlarge guest authority: the WIT request is still one immutable whole-document value and the guest still returns only bounded source edits. Host preview construction uses a linear source/edit sweep and the UI virtualizes the resulting rows. The reference Cleanup guest may merge nearby equivalent micro-edits into bounded replacement batches to reduce WIT allocation/serialization and host validation overhead on large notes.

The runtime engine decision is unchanged. Pulley remains the default developer-preview engine; this performance correction is not evidence that the production macOS gate has passed and does not silently opt the application into Cranelift/JIT entitlements.

## Consequences

- `core` gains a plugin-neutral batch transform transaction seam but no Wasmtime types.
- app settings can manage local plugins without becoming a marketplace.
- plugin traps/invalid plans happen before source mutation; normal vault open/save/search/Git remain usable when plugins are disabled or faulted.
- runtime/dependency/binary-size cost is now measurable in the real repository instead of remaining a paper design.
- future capabilities, arbitrary plugin UI, AI/network/secrets, Obsidian compatibility, hot reload and marketplace/update services remain deferred.

## Rollback

Remove/disable the app plugin registrations and `plugin-runtime`; vault files do not depend on plugin state or a plugin-specific storage format. The generic `TransformPlan`/batch edit seam and pure Markdown Cleanup engine can remain useful natively.
