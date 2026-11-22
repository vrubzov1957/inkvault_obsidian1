# ADR-0261: an SVG is an image, rasterised on the decode worker

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116

## Context

InkVault classified `.png`, `.jpg`, `.jpeg`, `.webp` and `.gif` as image nodes and decoded them with
the `image` crate. `.svg` was not in the scanner's list, not in the decoder's extension list, and
`image` cannot decode it at all. The reader asked for SVG to behave like every other picture, both as
an inline `![](file.svg)` and as a tab opened from the tree.

The dependency question was already answered by the graph: `gpui-pre 0.3.9` depends on
`resvg 0.46.0` (with `text`, `system-fonts`, `memmap-fonts`, `raster-images`) to draw its own icons.
Adding `resvg` directly at the same exact version therefore introduces no second renderer and no new
transitive family.

## Decision

**`.svg` is `ImageKind::Svg`.** The plain-folder scanner, the storage kind resolver and the encrypted
vault's name classifier all map the extension to the same variant. Tree rows can therefore label it,
tabs can open it, and `VaultNodeKind::Image(_)` matches it everywhere without a second code path.

**The shared image decoder recognises SVG from its opening.** `looks_like_svg` accepts a BOM, leading
whitespace and an XML declaration before `<svg`. `decode_svg_bytes` parses with `usvg`, rasterises
with `resvg` at the document's own size (capped at `MAX_IMAGE_DIMENSION` before allocation), and
converts tiny-skia's premultiplied RGBA into gpui's straight-alpha BGRA — the same single point where
every other container becomes a texture.

**The system font database is loaded once per process.** `usvg::Options::default()` has an empty
font database, so text inside a diagram would vanish silently. A `OnceLock<Arc<fontdb::Database>>`
loads the system faces on the first SVG and is shared by every later decode.

**SVG decoding runs on the existing inline-image worker.** It is CPU work, never the UI thread, and
the picture tab, editor rows, cache and eviction policy are unchanged.

## Alternatives

- **Render SVG through gpui's `Svg` element.** Rejected: that element is a themed icon primitive
  (asset path, current colour), not a decoded picture; the image tab paints a `RenderImage` and the
  editor cache is keyed by bytes.
- **Let the OS preview SVG tabs.** Rejected: an encrypted vault cannot hand a path to the OS, and the
  inline case has no OS surface at all.
- **Add `resvg` with a feature subset.** Rejected: gpui already enables the four features, so a
  subset would be a comment that does not reflect the graph. The exact pin keeps the lock honest.
- **A separate SVG cache.** Rejected: the raster is the same kind of object as a decoded PNG, and one
  cache already bounds memory.

## Consequences

- An SVG larger than 8192 px on either side is scaled down before its pixmap exists, so a crafted
  `width` cannot request an unbounded allocation.
- Text in an SVG follows the machine's fonts, not the note's configured fonts. That is what an SVG
  means as a standalone file, and it matches how the OS and browsers draw it.
- `cargo deny`/licences see `resvg` as a direct dependency at the version already present; its
  Apache-2.0/MIT licence is already accepted through gpui.
