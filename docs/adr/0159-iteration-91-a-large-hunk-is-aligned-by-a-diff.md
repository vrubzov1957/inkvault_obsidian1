# ADR-0159: Iteration 91 — a large hunk is aligned by a diff, and the cell limit bounds the diff

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0110 (one row per change in the transform preview)

## Context

The reader: in the `markdown-cleanup` plugin's side-by-side Git preview the pairing of changes is
sometimes "completely inappropriate" — ask how VS Code does it, which algorithms, and implement it
properly.

The preview pairs each "before" line with the "after" line it became. It had two alignments:

- **Myers** (`lcs_matches`) for hunks under `PREVIEW_ALIGNMENT_CELL_LIMIT = 250_000` cells, where a
  cell is `before.len() * after.len()`.
- **Positional** for anything larger: `emit_positional_rows` paired index for index.

The positional fallback is the defect. A document-wide cleanup — one that rewrites the spacing of
every line — crosses the cell limit, and index-for-index pairing then puts *every* pair one line out
of phase from the first deletion onward: a deleted line's half-empty row is followed by pairs that
show line *n* against line *n+1*, and the reader sees a diff of a document against itself.

## Decision

**A hunk is aligned by a real diff; the limit bounds the diff's cost instead of replacing it.**

- `align_middle`'s large branch is `myers_matches(before, after, PREVIEW_ALIGNMENT_MAX_EDITS)`.
  `myers_matches` is the linear-space Myers search over the middle hunk with the standard `v` diagonal
  and a per-step trimmed trace, and it answers `None` once the edit distance passes
  `PREVIEW_ALIGNMENT_MAX_EDITS = 1_024`.
- `None` means "this is a rewrite, not a diff": the hunk falls back to the positional pairing, which
  is honest for a hunk with no structure left to recover. The bound is on the *trace*, so memory stays
  bounded on a document-wide rewrite instead of growing with the square of its length.
- `PREVIEW_ALIGNMENT_CELL_LIMIT` keeps its meaning — "this hunk is too big for the exact
  long-common-subsequence table" — but it no longer decides the *answer*, only which algorithm
  computes it.

## Consequences

- A deletion in a large hunk no longer shifts every later pair. Pinned by
  `a_large_hunk_is_aligned_by_myers_and_a_deletion_does_not_shift_the_pairs`: 600 lines, one line
  removed, one whole-document edit, asserting that the deleted line owns a half-empty row and that
  `line 301` and `line 599` still pair with themselves.
- The preview stays a *preview*: the bound is a few hundred milliseconds of work at worst, and the
  fallback is reachable only for hunks that genuinely have no alignment to find.
- This is the host's alignment, not the plugin's: the pairing is what the preview *draws*, and the
  plugin supplies a list of before/after lines with no opinion about which became which. A plugin
  that wants a different alignment is a second preview, not a second algorithm.
