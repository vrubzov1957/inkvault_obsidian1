# Markdown Cleanup — InkVault example plugin

This is the maintained minimal example for InkVault's experimental `DocumentTransform` plugin API.
It intentionally has no filesystem, network, editor-object or GPUI access: InkVault sends one
immutable Markdown string and the plugin returns UTF-8 byte-range edit proposals. The transform
logic implements the tiny Rust SDK, while `wit-bindgen` is only the generated guest adapter.

## Build

Requirements: InkVault's pinned Rust toolchain (`1.99.1`, `rust-toolchain.toml`) and `just`.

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

`Partial` removes base64 image embeddings, rewrites the destination of a local link in place, and normalizes
whitespace and list markers while preserving Markdown presentation and code. `Full` performs the same base
cleanup and additionally removes headings, emphasis/strong/strikethrough/highlight presentation markers.
Fenced/inline code, frontmatter, tables and non-base64 raw HTML stay protected. Both commands are
preview-required.

> **Public links are no longer turned into annotations (iteration 101).** The rule that pulled an inline
> public link out of its sentence and listed it as a numbered entry in a `Links:` appendix at the bottom of
> the note still exists, but it is switched off behind `LINK_ANNOTATIONS_ENABLED` in
> `crates/markdown-cleanup/src/lib.rs`. With it off, a public link stays exactly where the author wrote it,
> nothing is appended, and a `[ref]:` definition stays because the reference-style link that points at it is
> no longer rewritten. When the branch is switched back on, the appendix is separated from the prose by a
> `---` thematic break. See ADR-0207.

### Whitespace and structure rules

The whitespace half follows the published Markdown lint rule set rather than an ad-hoc list, so each behaviour
has a citable rule behind it:

| Rule | Behaviour |
| --- | --- |
| MD009 `no-trailing-spaces` | No line keeps trailing whitespace, except the two spaces the parser actually reads as a hard break. That run is kept as two spaces — the ordinary CommonMark spelling — instead of being rewritten to the backslash form (iteration 116). |
| MD012 `no-multiple-blanks` | Consecutive blank lines collapse to one, except inside a code fence. |
| MD030 `list-marker-space` | Two to four spaces after a list marker tighten to one. Five or more are *not* padding -- CommonMark reads them as an indented code block -- and are left alone. |
| MD047 `single-trailing-newline` | The document ends with exactly one newline. |
| MD064 `no-multiple-consecutive-spaces` | Runs of spaces inside a line collapse to one. Leading indentation belongs to the indentation rule instead. |
| MD004 `ul-style` | Unordered markers normalize to `-`. |

Two further decisions are this plugin's own, because no published rule covers them:

- **Indentation.** Pasted HTML arrives uniformly indented, so the artifact is the document's *common*
  indentation. That amount is removed from every line the rules may touch, which is a uniform shift and therefore
  cannot change the relative indentation that decides nesting. A line that is not part of a list then loses
  whatever indentation is left; a line inside a list keeps its own, because there indentation *is* structure.
- **Empty list items.** A line holding nothing but a list marker renders as a stray empty bullet and is almost
  always a paste artifact, so the whole line is removed -- deleting the line rather than blanking it keeps the
  surrounding list's tight/loose shape. An item whose next content line is indented to its own content column is
  the *parent* of that content, and removing the marker would re-parent it, so that one is kept.

The reusable engine is in `crates/markdown-cleanup`; the author-facing value types and bounds are in
`sdk/rust/inkvault-plugin-sdk`; the canonical WIT contract is in `sdk/wit/document-transform.wit`.


For external authors, see `docs/plugins/quickstart.md` for the supported authoring model and non-Rust WIT path.

## Large documents

Cleanup remains one whole-document `DocumentTransform` invocation. The engine merges protected ranges once and coalesces nearby micro-edits into bounded transport batches before returning through WIT, while the host derives the complete preview on a background executor and virtualizes only visible rows. The current developer-preview runtime still uses Pulley per ADR-0006; engine-level Cranelift activation remains a separate macOS packaging/security gate.
