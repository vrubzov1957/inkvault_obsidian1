# ADR-0218: An anchor link resolves through the heading slug, in core, before any other link rule

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 103, item 2

## Context

A note links to its own heading:

```markdown
[Часть 4. Мягкие тела и физика уровня BeamNG](#часть-4-мягкие-тела-и-физика-уровня-beamng)
```

Clicking it did nothing. The link machinery answered two questions — "is this an internal note
target?" and "is this an external URL?" — and `#…` is neither: `is_internal_target` rejects it
because there is no note name before the `#`, and `is_external_target` needs a scheme. So the click
fell through every branch and the editor simply moved the caret.

The heading the link names is the reader's own, so the rule that maps the fragment to the heading
has to be the rule that produced the fragment in the first place. GitHub's slug rule is: lowercase,
keep letters, digits, spaces and hyphens, then turn spaces into hyphens. Obsidian applies the same
rule to a Markdown-style `[…](#…)` link. For the reader's pair it answers exactly
`часть-4-мягкие-тела-и-физика-уровня-beamng`.

## Decision

**The rule lives in `inkvault-core`, next to the other link rules, and is pure.** `heading_anchor`
turns heading text into an anchor; `heading_offset_for_anchor` scans the source for the first ATX
heading whose anchor matches and answers its byte. `anchor_link_at` recognises a `#fragment`
target — both as a Markdown destination and as the target of a wikilink-style link — and
percent-decodes it, because a fragment written by a browser may carry `%20` where a space belongs.

**One comparison accepts both spellings.** A fragment matches when it equals the heading's slug
*or* the heading's own text with its whitespace collapsed. The second spelling is what a wikilink
carries (`[[Note#Heading text]]`), and accepting it costs one `to_lowercase`. A wikilink and a
Markdown link to the same heading therefore land on the same line.

**The click order is anchor first, then note, then URL.** `open_link_at` asks `anchor_link_at`,
then `openable_link_at`, then `external_link_at`, and `openable_link_at` now answers `None` for a
`#`-prefixed target so the two rules cannot both claim it. The anchor branch jumps with
`activate_outline_heading`, which is the same call the outline panel makes — a heading reached by a
link and a heading reached from the outline are the same destination, so they scroll the same way
and leave the same caret. A fragment that names no heading says so
(`No heading matches this link: {anchor}`) instead of moving the caret somewhere plausible.

Fenced code is skipped: a `#` inside a fence is a comment, not a heading. Only ATX headings count —
a setext underline is not produced by any editor this project targets, and a `---` under a
paragraph is already a thematic rule and a table delimiter.

## Consequences

- The reader's link works, in both spellings, without a new dependency and without a second
  Markdown parser: the scan is one pass over the source, run on the click.
- Duplicate headings resolve to the first, which is what a browser does. GitHub's `-1`
  disambiguation is **not** reproduced; it is named in the iteration report rather than silently
  half-implemented, because a wrong jump is worse than the sentence that says why.
- An anchor into another note (`[[Note#Heading]]`) is not this feature: the wikilink resolver opens
  the note and the fragment is dropped. Stated in the report.
- Pinned by `links::tests` — `the_readers_anchor_link_finds_its_heading` (the exact pair, and the
  percent-decoded form), `an_anchor_is_found_encoded_and_as_a_wikilink` (both spellings, plus a
  fragment that matches no heading), and `a_heading_anchor_ignores_tags_fences_and_underlines`
  (a `#` inside a fence and a `#tag` are not headings).
