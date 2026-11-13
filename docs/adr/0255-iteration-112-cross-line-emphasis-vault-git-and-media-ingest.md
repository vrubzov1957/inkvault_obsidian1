# ADR-0255: cross-line emphasis, Git overrides that travel with a vault, and the media ingest pipeline

- Status: accepted
- Date: 2026-11-13
- Iteration: 112
- Related: ADR-0254 (nested inline styles, vault spelling dictionary)

## Context

Three brief items needed representation decisions rather than a local fix.

1. **Cross-line emphasis.** The editing projection is line-addressable: one `VisualBlock` per source
   line, one `project_inline` per line. `**bold` on one line and `**` on the next therefore never
   met. Re-verified before changing anything: the single line `1.  **MVP: x**` already rendered
   bold, so the list marker's spacing was not the cause. CommonMark 0.31.2 §6.9 and Obsidian both
   treat consecutive non-blank lines as one inline context; a blank line ends the paragraph, while
   two trailing spaces or a backslash are hard breaks **inside** it.
2. **Git behaviour per vault.** Auto-commit interval and media scope lived only in `AppSettings`, so
   two vaults could not differ. The brief asks for the choice to travel with the vault (one vault
   every 15 minutes, another off).
3. **Image files.** Pasted pictures were written byte-for-byte, and a blocked remote image had no
   per-image action. Codec weight matters: the brief allows AVIF to be skipped when the dependency is
   heavy.

## Decision

### Cross-line emphasis

- A document-level pre-pass (`classify_carried_emphasis`) groups consecutive lines into paragraphs
  (blank line, heading, fence, table or frontmatter ends a group) and pairs `**` markers that hug
  their text and are not part of a `***` run. A pair that starts and ends on different lines records
  an opener on the first line, a continuation on the middle lines, and a closer on the last.
- Each affected line is projected with the carried style as its **default**, so nested constructs
  inside the span are still parsed, and the marker itself is hidden exactly like a same-line pair
  (revealed when the caret touches it).
- Only plain body lines are carried. Headings, quotes, tables and bullet lines are separate inline
  contexts in Markdown, and the reported case is a list item's body text. Reading mode keeps its own
  paragraph folding.
- An unclosed pair at a paragraph boundary stays literal, as CommonMark requires.

### Vault Git overrides

- `VaultMetadata.git: VaultGitSettings` with `Option<u32>` interval and `Option<bool>` media is
  additive and `#[serde(default)]`; `None` means "follow the app setting", `Some` means "this vault".
- The timer and commit scope read the effective value every tick, so a change applies immediately.
- Initialising a repository writes a **vault** override (60 minutes) rather than mutating the global
  app timer; declining for one vault must not change the next.
- Both Settings surfaces show the override with an explicit `App default (…)` state, because
  "inherited" and "set to the same number" must be distinguishable.
- Tabs are **not** included: `VaultSession` is still cache-scoped, and moving it is a separate schema
  migration.

### Media ingest

- Media copies are capped at 1536 px on the long side. Transparency → lossless WebP (PNG fallback);
  everything else → JPEG q82. A picture already inside the ceiling keeps its own bytes; any encoder
  failure falls back to the original bytes, because compression must never fail a paste.
- WebP is free here: `image`'s `webp` feature is `image-webp` (pure Rust, decode + lossless encode).
  Lossy WebP (libwebp, C) and AVIF (`avif-decode`/`zenavif` → rav1d; `ravif` for encoding) are not
  added. The brief permits skipping AVIF when the dependency is heavy; this is that case.
- A remote image's unavailable badge gains a download control that reuses the existing localisation
  worker (fetch into `media/`, rewrite the note's links). No second fetch path is introduced.

## Consequences

- A wrapped bold paragraph now renders bold without visible markers; hard breaks keep the span, and
  a blank line resets it. The pre-pass is document-linear and only runs for editing projections.
- Vault Git choices are visible in `vault.json`, survive opening on another machine, and never
  rewrite the app-wide setting. An older build ignores the key.
- Media files are smaller and named after the bytes actually written; AVIF files still show the
  badge. Adding AVIF later is one module and a format table entry, not a pipeline rewrite.
