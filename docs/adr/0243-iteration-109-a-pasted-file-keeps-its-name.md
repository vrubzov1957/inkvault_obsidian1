# ADR-0243: A pasted file keeps its name; a same-name collision is the only dedupe question

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 7 (first correction)

## Context

The first version of the image prompt accepted only `ClipboardEntry::Image`. On macOS a file copied
in Finder puts its **name** on the pasteboard as `public.utf8-plain-text` and its paths in
`NSFilenamesPboardType`; GPUI reads the string first and never surfaces the image flavour. So a copied
`photo.png` arrived as the text `photo.png` and the app inserted that name instead of offering the
four choices.

The same review asked two naming questions that the first version answered poorly:

1. **What is the file called?** `pasted-171234-0.png` is unique but unreadable; the reader already
   knows the picture as `photo.png`.
2. **What happens when `media/photo.png` exists?** Blindly writing would overwrite; blindly suffixing
   would duplicate an identical paste forever.

The folder itself was also treated as new every time: `create_folder("media")` returns
`StorageError::Collision` for a folder that already exists, and the old code only forgave
`AlreadyExists`. A vault with a `media/` folder — the ordinary case — saw "Could not create the media
folder".

## Decision

A paste now has two sources of bytes, and both produce the same `PastedImage` value:

- a `ClipboardEntry::Image` (a browser bitmap), which has bytes and no path;
- a file path from the macOS pasteboard's file list, which is read, sniffed by magic bytes, and keeps
  its original name and absolute path.

The file list is read in `rich_clipboard::clipboard_file_paths` through `NSPasteboard`, because GPUI's
clipboard API cannot expose it. When both are present the file list wins: it is the same picture with
the better provenance.

Naming and deduplication are one rule:

- A file paste uses the original stem, sanitised for a path (`My Photo: final?.PNG` →
  `My-Photo-final.png`). A bitmap with no name uses `pasted-<stamp>-<index>-<blake3-prefix>.<ext>`.
- The exact target name is checked first. If it exists **and its bytes equal the pasted bytes**, the
  existing file is reused, no write happens, and a notice says so. If it exists with different bytes,
  the next `-2`, `-3`, … name is used; nothing is overwritten.
- There is deliberately **no folder-wide hash scan**. A vault can hold thousands of media files, and
  answering one paste by hashing all of them would get slower as the vault grows. Deduplication is
  the same-name case, which is the case a reader creates by pasting the same file twice.
- `media/` is created only when the tree snapshot does not already contain it. A `Collision` or
  `AlreadyExists` answer from the storage layer is still treated as success, because a folder can
  appear between the scan and the write.

## Consequences

- Finder copies now reach the centred card with the right name and a working `file://` choice.
- The original name is not merely cosmetic: it is what makes the vault legible after a paste.
- A same-name file that differs only in case is handled by the storage layer's collision check, which
  may cost one extra `-2` name on a case-insensitive filesystem. That is preferable to trusting the
  extension or the tree's case spelling.
- Binary files are still outside the prompt. The value now carries per-file bytes, name and path, so
  the future attachment path does not need a second clipboard reader; a non-image file currently
  falls back to the ordinary text paste.

## Alternatives considered

- **A content-addressed name for every paste (`<blake3>.png`).** Guarantees dedupe and uniqueness, but
  makes every vault row unreadable and loses the one name the reader chose.
- **Hash every media file on paste.** Exact global dedupe, linear in the folder on a user-driven
  gesture. Rejected for the reason above; the name-first rule is O(1) in the same cases.
- **Overwrite on collision.** Destroys a file the reader may still need.
- **Treat `Collision` as an error for the folder.** This was the reported defect: an existing
  `media/` is not a failure.
