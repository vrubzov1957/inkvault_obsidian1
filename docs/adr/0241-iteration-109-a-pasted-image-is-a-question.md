# ADR-0241: A pasted image is a question, asked once, in the centre of the window

- Status: Accepted, corrected by ADR-0243
- Date: 2026-11-09
- Scope: iteration 109, item 7

## Context

`Cmd/Ctrl+V` on the clipboard already routed text and rich text through one path
(`on_paste` → `paste_editor_clipboard`). A clipboard item can also carry
`ClipboardEntry::Image(Image { format, bytes })`, and until now that branch was dropped: the paste
was a no-op.

The same pixels can reasonably become four different things:

1. a copy under `<vault>/media/` plus a link (the vault owns the picture);
2. a `data:` URI in the note (the note is self-contained);
3. a `file://` link to where the picture already lives (no copy at all);
4. just the generated file name (the reader will wire it up themselves).

Choosing for the reader would be wrong in at least three of those cases, so the paste has to ask.
The network-image prompt is not the model: it sits above the editor and stays as a per-note policy,
because it answers "what should this note do with remote pictures". This question is about one
gesture and must be answered before the text is inserted.

## Decision

A clipboard paste that carries at least one supported image opens a centred, occluding modal with
four rows; the chosen row applies to every image on the clipboard, and the inserted text is one
editor transaction.

- **Centred and blocking.** The card covers the window with a dimmed backdrop, takes every key, and
  Escape cancels. It is the same shape as the external-file close prompt and the Git rename prompt,
  which are the window's other one-shot questions.
- **`file://` is enabled only when there is a file.** A bitmap on the pasteboard has no path. The row
  is enabled only when the clipboard item also named an existing image file; otherwise it is greyed
  out and its sentence says the clipboard holds pixels, not a path. An enabled link may point outside
  the vault, and the sentence says so.
- **Only formats the editor can draw are offered.** PNG, JPEG, WebP and GIF pass through. BMP, TIFF
  and SVG are refused at the prompt rather than inserted as a link that would only ever paint
  "preview unavailable".
> **Correction (ADR-0243):** a file copied in Finder is a second source of bytes, the original name
> is kept when there is one, and a same-name identical paste reuses the existing file. A bitmap with
> no name still falls back to `pasted-<stamp>-<index>-<hash>.<ext>`.

- **Media copies are named `pasted-<stamp>-<index>.<ext>`** under the existing `media/` directory,
  created through `VaultStorage` so encrypted vaults work the same way. The link is computed relative
  to the note, as Obsidian resolves it.
- **Base64 is encoded locally.** The app crate does not depend on a base64 crate, and a dozen lines
  for one call site is cheaper than a dependency edge; the reading side already has a decoder.
  The choice is disabled when any image is larger than 2 MB: a note is text, and a multi-megabyte
  base64 line is paid for by every frame and every save. Those images still have the media/ copy.
> **Correction (ADR-0243):** the 2 MB check was added in the correction pass; the first build offered
> the row unconditionally.
- **Revision-guarded.** If the note changed while the card was open, nothing is inserted and the
  notice says why. Read-only and historical previews refuse through the ordinary edit guards.

## Consequences

- A paste of pixels can no longer silently do nothing.
- `file://` links are the one choice that can outlive the vault; the card names that cost, and the
  other three choices keep the note portable.
- The modal is a new surface in the overlay stack. It must stay above the editor and below nothing
  else, which is why it is pushed after the Git rename prompt and before the image viewer.

## Alternatives considered

- **A top-of-editor row like the network-image prompt.** Cheaper to draw, but it does not block and
  it reads as a policy for the note. The reader explicitly asked for an interrupting, centred card.
- **Default to `media/` and offer Undo.** The other three uses are not repairs of a wrong default;
  they are different intents, and `file://` cannot be recovered by Undo once the note is saved.
- **Ask per image.** A multi-image paste would become a stack of modals for one gesture.
