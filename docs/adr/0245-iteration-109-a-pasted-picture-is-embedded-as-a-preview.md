# ADR-0245: A pasted picture is embedded as a 480-pixel preview

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 3

## Context

The base64 paste path put the clipboard's own bytes into the note as a `data:` URI. A two-megabyte
photograph therefore became about 2.7 MB of base64 **inside a Markdown file**, and every projection,
save, search pass and Git diff afterwards paid for bytes the editor never draws: the readable column
is a few hundred pixels wide, so everything above that is stored to be thrown away at paint time. The
reader measured the result as a note that runs at 2 fps.

The same report asked for the picture to be **reduced** before it is embedded, with a ceiling of 480
pixels on the long side, and left the container choice to the implementer.

## Decision

`image_preview::preview_for_embedding(bytes, format)` answers the bytes that actually go into the
note, and the ladder is decided by the picture:

1. **Nothing to do.** A picture whose long side is already at most `PREVIEW_MAX_EDGE` (480) keeps its
   own bytes and reports `reencoded: false`. Re-encoding a 200×100 diagram to save nothing adds a
   generation loss, and it is also the only way an animated GIF stays animated.
2. **Transparency.** A picture with an alpha channel is written as **lossless WebP** (`image` 0.25's
   `WebPEncoder::new_lossless`, VP8L), with **PNG** as the fallback when the encoder writes nothing.
   Lossless is what alpha needs, and it is smaller than PNG at this size.
3. **Everything else.** JPEG at quality 82, capped at 480 on both axes by one `resize` call.

Constraints that travel with the decision:

- The preview decodes under the **inline-image worker's own ceilings** (`MAX_IMAGE_DIMENSION`,
  `MAX_DECODED_IMAGE_BYTES`), not a second set of numbers: the paste runs on the foreground thread
  and a crafted payload must not ask for an unbounded bitmap there.
- Every failure answers `None` and the caller keeps the original bytes. A preview is an optimisation
  of what the reader asked for; failing it must not fail the paste.
- The 2 MB embed ceiling (`MAX_BASE64_EMBED_BYTES`) is measured on the **preview**, which is what
  really enters the note, and the modal row says so: "Embed a 480 px preview as base64".
- When a conversion happened the reader is told: "Embedded a 480 px preview (38.2 KB)". The note does
  not hold the picture they copied, and that difference is the feature.

## Consequences

- A note with a pasted photograph is a note, not an image archive: the payload is a few tens of
  kilobytes instead of megabytes, and the projection cost that follows is proportional to that.
- A GIF larger than 480 px becomes a still. This is not a loss the editor can avoid: `RenderImage`
  is built from one RGBA buffer, so the animation was never drawn in the note in the first place.
- A picture that already fits is byte-identical to what was copied, so a screenshot of a dialog is
  not re-compressed for nothing.
- Lossy WebP would be smaller than JPEG, but `image`'s WebP encoder is lossless-only and `libwebp`
  is a new dependency for one call site.

## Alternatives considered

- **Embed the original and let the painter scale it.** The status quo: the cost is not in painting
  but in everything that reads the note afterwards.
- **Always convert, even below the ceiling.** Uniform, and a generation loss on every diagram; it
  also drops GIF animation for pictures that were never large enough to need it.
- **Always PNG.** Lossless for photographs too, at several times the size of the JPEG — the opposite
  of what the report asked for.
- **Add `libwebp` for lossy WebP.** One dependency and a C toolchain in the build for a saving of a
  few kilobytes per preview.
