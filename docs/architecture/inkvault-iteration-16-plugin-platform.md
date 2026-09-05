# InkVault Iteration 16 — local plugin platform implementation note

**Date:** 2026-09-05  
**Scope:** warning cleanup + experimental native InkVault `DocumentTransform` plugin slice + Markdown Cleanup reference plugin.

## Baseline and authority

Iteration 15 is the implementation baseline. The implementation follows the existing handbook and accepted ADRs, with `inkvault-plugins-markdown-cleanup-supplement-v2.md` as the plugin-specific research basis. ADR-0006 records the narrow execution-surface exception: the local developer-preview path is implemented now, while production activation still requires the supplement's P0 signed/notarized macOS gates.

## Implemented topology

```text
GPUI foreground
  ├─ SettingsWindow / activity rail (host-rendered contributions)
  ├─ PluginStore (install / enable / disable / uninstall)
  ├─ trusted TransformInvocation / TransformPlan
  └─ bounded PluginWorker request channel
            │
            ▼
      crates/plugin-runtime
        Wasmtime Component Model + WIT
        default engine: Pulley
        empty-authority WASIp2 context
            │
            ▼
      .wasm DocumentTransform component
            │
            ▼
      untrusted edit proposal
            │
            ▼
      host validation → preview → revision recheck
            │
            ▼
      core EditorAdapter::apply_batch_as_transaction
      exactly one undo transaction
```

`plugin-runtime` does not depend on GPUI/core/search-index. The guest never receives `DocumentId`, `Revision`, editor/vault handles or raw filesystem/network authority.

## Local package contract

A v0.1 install package is deliberately only two files:

```text
plugin.toml
<one component>.wasm
```

Users may select the `.wasm` itself (with `plugin.toml` beside it) or the package directory. InkVault rejects symlink inputs and size/manifest violations, copies the validated files into app-owned plugin storage, and executes only that installed copy. Enabling additionally instantiates the component against the exact WIT v0.1 world before the enabled marker is written.

There is no marketplace, remote download, update service, arbitrary plugin settings schema or generic permissions UI in this iteration.

## WIT / host boundary

The repository WIT is `wit/document-transform.wit`. The guest receives immutable source and returns bounded UTF-8 byte edits. The app attaches the current document/revision from trusted invocation state and rejects stale previews. Output caps match the supplement: 8 MiB input, 50,000 edits, 8 MiB total replacement, 2 MiB single replacement, bounded summary/warnings.

All v0.1 transforms use the same host preview. Apply is one core transaction and normal Dirty/autosave/conflict behavior continues afterward.

## Rust mini-SDK and Markdown Cleanup reference plugin

The experimental Rust authoring SDK lives in `sdk/rust/inkvault-plugin-sdk`. It is intentionally a small value-type/trait/validation crate with no host authority and no runtime dependency; the canonical contract remains `wit/document-transform.wit`, mirrored byte-for-byte in `sdk/wit/document-transform.wit`. External stability is not promised in v0.1.

`plugins/markdown-cleanup` is intentionally buildable as a small community-style plugin. It dogfoods the SDK and the same WIT contract, has its own `Justfile`, README and manifest, and pins `wit-bindgen = 0.59.0` for generated component bindings. The semantic engine is `crates/markdown-cleanup` and has no GPUI/editor/runtime dependency.

`Normalize` is conservative: parser-confirmed prose horizontal-space cleanup and unordered list marker normalization while protecting code, YAML metadata, tables, raw HTML, math and hard-break semantics. `Simplify` is explicitly lossy/previewed and only implements the bounded v0.1 subset documented in the plugin README.

Build:

```bash
cd plugins/markdown-cleanup
just setup
just test
just build
```

Then open InkVault → Settings → Community Plugins → Install local plugin, select `dist/markdown-cleanup.wasm`, enable it, and run Normalize from the left activity rail or the plugin card.

## Warning cleanup from native Iteration 15 test

The three unused minimap source/visual ratio helpers were removed because Iteration 15 now uses exact visual-row APIs. The unused `PreparedImage.source` field was also removed; the exact image source range already lives in the display/projection run used for reveal/hit-testing. No `#[allow(dead_code)]` suppression was added.

## Remaining P0 evidence

The production activation gate is intentionally not papered over. On macOS Apple Silicon, run the complete workspace checks and then the signed/notarized application smoke with the built sample component. Measure Pulley warm/no-op/1 MiB/5 MiB behavior, memory/fuel failure behavior and release binary/build cost. Only that evidence can close the production P0 decision described in the supplement.
