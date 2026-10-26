# ADR-0191: Iteration 97 — the frame handed to gpui is BGRA, swapped once at decode

- Status: Accepted
- Date: 2026-10-26
- Relates to: the vendored `gpui` 0.2.2 contract (`RenderImage::as_bytes`)

## Context

The reader's screenshot (`tmp/portrait-ink.png`) showed a portrait with blue skin, a beige wall
reading as cyan and a wooden frame reading as slate — while the same file in Obsidian
(`tmp/portrait-obsidian.png`) was a normal photograph. White in the picture stayed white.

That pattern is the signature of a channel swap and nothing else: an R↔B exchange turns skin blue and
a warm wall cold, and leaves every grey and every white exactly where it was. It is not a decode
error (the decoder would have refused or produced noise) and not a colour-management problem (a
profile would shift every hue, including the neutrals).

The cause was one line of plumbing. gpui 0.2.2 documents `RenderImage` as "A cached and processed
image, in **BGRA** format", and `as_bytes` hands the frame's raw buffer to the sprite atlas, which
samples it as `bgra8unorm`. `decode_image_bytes` produced RGBA — `image::DynamicImage::to_rgba8` —
and handed it over unchanged. Nothing failed; the bytes were simply read in the wrong order.

## Decision

**The swap happens once, at the single point where bytes become a texture.**

- `decode_image_bytes` reverses the red and blue channels of every pixel immediately after
  `to_rgba8`, and `DecodedInlineImage::pixels` documents itself as BGRA.
- Nothing downstream swaps. Every image row reads `InlineImageState::Ready { image }` from one cache,
  so one swap at decode covers the editor's rows and the fullscreen viewer; the minimap is a separate
  rasteriser that already writes its own bytes.

Rejected alternatives:

- **Swapping at paint**, in the `paint_image` closure. It is a per-frame cost for a per-decode fact,
  and it would put the same knowledge in a second place — a renderer that swapped and a decoder that
  swapped would cancel out to the bug it was fixing.
- **Building the texture from an `RgbaImage` and trusting the name.** The type name says RGBA; the
  atlas says BGRA. The type is a container, and the contract is about the bytes inside it, which is
  why the doc comment on `pixels` states the channel order rather than the container.

## Consequences

- Photographs render with the colours they were encoded with: skin is skin, and a warm wall is warm.
- The invariant is testable without a screenshot, and it is tested that way: a one-pixel image of a
  **known** colour is encoded, decoded and read back, and pure red must arrive as `[0, 0, 255, 255]`.
  A known-answer probe rather than an assertion about the shape of the swap, because the shape is
  what a refactor may legitimately change.
- Any future image source — a plugin, a thumbnailer, a clipboard paste — must produce BGRA or call
  the same decoder. The rule is stated at the decoder, which is the only door.
- The cache key is unaffected: it hashes the source identity, not the bytes, so a swap does not
  invalidate a single entry.
