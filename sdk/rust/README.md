# InkVault Rust plugin SDK (experimental 0.1)

This SDK is deliberately small. It models the pure `DocumentTransform` value contract plus the
host-independent `tts` authoring contract and their bounded values. It does **not** grant filesystem, network, editor, GPUI, Git, database, or vault handles.

The canonical SDK copy of the WIT contract is `../wit/document-transform.wit` (kept byte-identical
to the repository root `wit/document-transform.wit`). A Rust guest uses `wit-bindgen` to export
that world and keeps its transform logic expressed with these SDK value types so the same logic can
be unit-tested on the host target without starting InkVault or Wasmtime.

A complete authoring/build/install example lives in `plugins/markdown-cleanup`.

For `inkvault:tts-provider@0.1.0`, the TTS guest input hard cap is **1200 Unicode characters** per segment (ADR-0023). Normal host planning targets 1000 and prefers not to emit chunks below 800 when semantic boundaries allow it.
