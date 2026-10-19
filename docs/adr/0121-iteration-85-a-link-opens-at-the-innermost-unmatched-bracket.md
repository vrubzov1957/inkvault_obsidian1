# ADR-0121: Iteration 85 second — a link opens at the innermost unmatched bracket

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. This pins a rule the display map's hand-written inline scanner had been
  getting wrong since it was written; no earlier record states the opposite.

## Context

The reader reported that a citation list displays its last square bracket in body colour instead of
link colour:

```
source:  [[1](https://spdx.org/licenses/BUSL-1.1.html)]
shows:   [1]   <- the second bracket is not painted as part of the link
source:  [[1](url1), [2](url2)]
shows:   [1, 2]
```

`crates/core/src/display_map/builder.rs::project_markdown_link_or_image` is a hand-written scanner
that runs on every visible line instead of the syntax tree, for speed. It took the **first** `[` as
the opener and then the first `](` and the first `)` as the boundaries, so for `[[1](url)]` it read
the label as `[1`, hid `](url)`, and left the trailing `]` as ordinary text. The visible text is
`[1]` either way, which is why the defect survived: only the styling differs, and only the styling
was wrong.

CommonMark opens a link at the **innermost unmatched** bracket — the `]` after `1` closes that inner
opener, and the `(` that follows makes it a link, leaving the outer `[` unmatched and literal. The
grammar this workspace already depends on agrees; dumping `tree-sitter-md` over the same text:

```
"["           0..1
"inline_link" 1..25   "[1](https://example.com)"
  "link_text" 2..3    "1"
"]"          25..26
```

So the display map was the only component that disagreed, and it disagreed in exactly the direction
the reader described.

## Decision

A `[` whose candidate label contains an **unmatched `[` of its own** is not a link opener.

`label_brackets_are_balanced` scans the candidate label (`text[open..label_close]`) and the scanner
returns `None` when the brackets do not balance. The scan then advances one byte and finds the inner
bracket, which is the one CommonMark would have used.

The rule is a property of the label, not of the character before it, so it also covers the general
case: `[a [b] c](url)` keeps working because its brackets *are* balanced, and `[[1](url)]` does not
because they are not.

## Consequences

- **`[[1](url)]` paints `[` text, `1` link, `]` text.** The same holds for every `[[1](url),
  [2](url)]` citation list a browser produces, which is where the reader met it.
- **Balanced brackets in a label still work**, so nothing that rendered as a link before stops
  rendering as one.
- **The visible text does not change.** `[1]` stays `[1]`; this is a styling fix, which is why the
  regression test asserts the *runs*, not `visible_text()` — a test on the text alone would have
  passed before the fix.
- **No cost.** The check is a single pass over the label, which the scanner had already located, and
  it only runs where a `[` is followed by `](` on the same line.

## Verification

- `crates/core/tests/display_map_golden.rs` gains three tests: the single link inside literal
  brackets (asserts the link-styled run is exactly `1` and the leading bracket is `Body`), two links
  inside one bracket pair (asserts the link runs spell `12`), and a balanced-bracket label that must
  still be a link.
- Probed by removing the check: the first two go red, the third stays green — the probe distinguishes
  the fix from an over-fix.
