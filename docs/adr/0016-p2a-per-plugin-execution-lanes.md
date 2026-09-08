# ADR-0016: P2A uses bounded per-plugin execution lanes

**Status:** Accepted for the experimental plugin platform; public Automation ABI remains gated
**Date:** 2026-09-08

## Context

`DocumentTransform` v0.1 used one global serial Wasmtime worker because every invocation was pure value-in/value-out. The accepted Obsidian API compatibility research requires P2A host calls that may wait on foreground operations or a user prompt. Reusing one global serial lane would let one slow/waiting plugin head-of-line block every other plugin.

## Decision

- Keep one bounded dispatcher off GPUI foreground.
- Route accepted work into one bounded, serial execution lane per plugin id.
- Each lane owns its mutable `PluginRuntime` and component cache; lanes share immutable Wasmtime engine configuration through `PluginRuntimeFactory`.
- Queue overflow returns a typed busy error for a run request; warm-up work may be skipped. No unbounded queue is introduced.
- One plugin remains ordered with respect to itself, while unrelated plugins can progress independently.
- Guest execution still never owns a GPUI/core mutable borrow or domain lock.

## Consequences

This removes the global-serial topology blocker and is backward-compatible with current document transforms. It does **not** by itself freeze `inkvault:automation@0.1`: cancellation while blocked on host/user work, disable/vault-close/quit semantics, prompt suspension and timeout accounting still require live host-call conformance before the installed-plugin gate accepts Automation components.

The iteration-28 Automation WIT is therefore kept in `sdk/wit/automation-preview.wit`, outside the runtime bindgen directory, until those gates pass.
