# ADR-0250: The preview ceiling is 960 pixels on the long side

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 3 (amendment)
- Amends: [ADR-0245](0245-iteration-109-a-pasted-picture-is-embedded-as-a-preview.md) — its ceiling of
  **480** pixels on the long side, everywhere that number appears: the "nothing to do" test, the
  JPEG resize, the modal row and the notice.

## Context

ADR-0245 was accepted and committed with a ceiling of 480 px. The reader then looked at the result
on a retina display and asked for 960: *"давай превью base64 ограничим не 480 а 960 пикселями по
большей стороне"*.

The reason is the one ADR-0245 itself gives for reducing at all. The editor draws a picture at up to
the readable column's width, and the readable column at 2× scale is around 900–1100 physical pixels
on the hosts this app runs on. A 480-pixel preview is therefore enlarged by the painter on exactly
the displays the reader uses — the bytes were reduced past the point where the picture is drawn, so
the note holds a preview that is soft at its natural size. The saving between 480 and 960 px is real
but small at quality 82 (tens of kilobytes), and the ceiling that matters is the note's own 2 MB
embed limit, which is measured on the preview either way.

## Decision

`image_preview::PREVIEW_MAX_EDGE` is **960**.

- The ladder is unchanged: a picture that already fits keeps its own bytes (`reencoded: false`),
  alpha goes to lossless WebP (PNG fallback), everything else to JPEG at quality 82.
- The two numbers that reach the reader follow the constant rather than repeating it: the modal row
  ("Embed a {edge} px preview as base64") and the notice ("Embedded a {width} px preview (…)").
- The 2 MB ceiling still measures the preview, which is what enters the note.

## Consequences

- A pasted photograph is drawn at its own resolution on a 2× display instead of being enlarged by
  the painter, and the note still holds tens of kilobytes rather than megabytes.
- A 12-megapixel photograph now costs about four times the JPEG encode of a 480-pixel one, on the
  paste thread. A paste is a one-shot action, so this is not a frame-budget risk — the same statement
  ADR-0245 makes, with a larger constant in it.
- A picture between 480 and 960 px on its long side is now left byte-identical where it used to be
  re-encoded: fewer generation losses, slightly larger notes.

## Alternatives considered

- **Keep 480 and let the painter scale.** It is what ADR-0245 chose, and it is visibly soft on the
  display the reader actually uses.
- **Make the ceiling follow the readable column's pixel width.** Architecturally the most honest
  ("store what you draw"), and it makes the note's bytes depend on the window size at paste time and
  on the reader's zoom — a document whose content depends on a viewport.
- **Store the original and generate the preview at paint time.** Moves the cost to every frame and
  every reader of the note, which is the cost ADR-0245 exists to remove.
