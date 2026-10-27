# ADR-0196: Iteration 98 — a comment is hidden and a formula hides its dollars

- Status: Accepted
- Date: 2026-10-27

## Context

Item 8 points at `tmp/обс-маркдаун-спецификации-1.md` (Obsidian Flavored Markdown) and asks for the
**cheap** paths only, with the expensive ones recorded as not done. Reading the projection
(`display_map::builder`) against the reference document showed these implemented already:
emphasis/strong/strike/inline-code, Markdown links and images, wikilinks and embeds, and
`==highlight==`. Missing were the two cheapest structural constructs:

- `%%…%%` — a comment, invisible in the note but kept in the file.
- `$…$` / `$$…$$` — a LaTeX formula.

## Decision

**Both are marker-level constructs, handled in `project_inline` like every other inline run.**

- `project_comment` hides **the whole construct** — delimiters and body — while the caret is away, and
  shows it while the caret touches it. That is Obsidian's reading-mode behaviour and needs no second
  colour; a comment the reader can edit but never has to read past is the whole point.
- `project_math` hides the `$` / `$$` delimiters and gives the body a new
  [`TextStyleId::Math`](../../crates/core/src/display_map/model.rs), drawn in the code font. A `$` only
  opens when its content does not begin or end with whitespace, which is what keeps
  `costs $5 and $6 total` from becoming one long formula.
- Both are registered with `next_special` and `construct_end_at`, so a caret crossing into or out of
  them reprojects exactly as crossing a `**` pair does.

`TextStyleId::Math` is its own id rather than `Code` because a formula is machine text but not a code
span, and sharing `Code` would make the editor's "is this whole row code" logic claim a formula row.

## Consequences

- A note reads without its comments, and a formula reads as one run in the code font instead of a run
  of dollar signs — the structural half of Obsidian's formula support.
- **Not typeset.** Rendering the formula as real math needs a math engine (MathJax-class) in the paint
  path, which is the expensive half this iteration deliberately left out. Also not done, and recorded
  in the report: **multi-line `$$…$$` blocks** (they need the fenced-code block machinery), **callouts**
  (`> [!note]`), **tags**, **block ids** (`^id`) and **`[[note#heading]]`** anchors.
