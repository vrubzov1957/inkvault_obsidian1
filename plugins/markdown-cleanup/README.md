# Markdown Cleanup — InkVault example plugin

This is the maintained minimal example for InkVault's experimental `DocumentTransform` plugin API.
It intentionally has no filesystem, network, editor-object or GPUI access: InkVault sends one
immutable Markdown string and the plugin returns UTF-8 byte-range edit proposals. The transform
logic implements the tiny Rust SDK, while `wit-bindgen` is only the generated guest adapter.

## Build

Requirements: InkVault's pinned Rust toolchain (`1.98.0`) and `just`.

```sh
cd plugins/markdown-cleanup
just setup
just test
just build
```

The installable package is `dist/`: it contains `plugin.toml`, `icon.svg` and
`markdown-cleanup.wasm`. You can also choose the `.wasm` file directly; InkVault resolves the
adjacent manifest/illustration and copies the validated package assets into its own plugin store.

## Install and run manually

1. Open **Settings → Community Plugins**.
2. Click **Install local plugin** and choose `plugins/markdown-cleanup/dist` (or the compiled WASM).
3. The plugin is installed **disabled**. Click **Enable**; InkVault validates/instantiates the
   component through the plugin runtime before enabling it.
4. Open a Markdown note. The plugin card still exposes **Clean Markdown: Partial** and
   **Clean Markdown: Full** directly. Its left activity-rail icon opens a small host-owned chooser
   first, so the cleanup mode is selected before any WASM transform is executed.
5. Inspect the host-rendered, synchronously scrolling complete-file before/after preview and click **Apply**. InkVault rechecks the document
   revision and applies all edits as one undo transaction.
6. Use **Disable** to remove command registrations without deleting the plugin, or **Remove** to
   delete the installed app-owned copy.

## What the example demonstrates

`Partial` removes base64 image embeddings, rewrites links to numbered annotations, removes leading indentation, collapses horizontal whitespace, and normalizes unordered bullets to `-` while preserving Markdown presentation and code. `Full` performs the same base cleanup and additionally removes headings, emphasis/strong/strikethrough/highlight presentation markers. Fenced/inline code, frontmatter, tables and non-base64 raw HTML stay protected. Both commands are preview-required.

The reusable engine is in `crates/markdown-cleanup`; the author-facing value types and bounds are in
`sdk/rust/inkvault-plugin-sdk`; the canonical WIT contract is in `sdk/wit/document-transform.wit`.


For external authors, see `docs/plugins/quickstart.md` for the supported authoring model and non-Rust WIT path.

## Large documents

Cleanup remains one whole-document `DocumentTransform` invocation. The engine merges protected ranges once and coalesces nearby micro-edits into bounded transport batches before returning through WIT, while the host derives the complete preview on a background executor and virtualizes only visible rows. The current developer-preview runtime still uses Pulley per ADR-0006; engine-level Cranelift activation remains a separate macOS packaging/security gate.
