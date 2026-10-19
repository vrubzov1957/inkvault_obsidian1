# ADR-0120: Iteration 85 — a pasted emphasis writes only what the text does not already carry

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. [ADR-0038](0038-in-process-rich-clipboard-paste.md) decides *where* the
  conversion runs and what the fallback is; this decides what an inline emphasis element is allowed
  to write. It also refines the emphasis-whitespace rule the module has carried since iteration 15.

## Context

The reader pasted the same rich clipboard into Obsidian and into InkVault and put both results in
the repository root (`ins-obsidian.md`, `ins-ink.md`), with a third conversion by bare Sublime Text
(`ins-sublime.md`) for reference. Everything matched except inline emphasis:

| Obsidian | InkVault (before) |
| --- | --- |
| `**Да, вы абсолютно…**` | `****Да, вы абсолютно…****` |
| `**[Godot AI (by dlight)](url)**` | `[******Godot AI (by dlight)](url)******` |
| `…/Godot_\(game_engine\)` | `…/Godot_(game_engine)` |

The converter opened one delimiter per *element*: `<strong>` contributed `**`, and a `<span>` whose
CSS says `font-weight: 700` contributed another `**`. Google Docs and several other editors write
both around the same text —

```html
<strong><span style="font-family: Arial; font-weight: 700">Да, вы абсолютно…</span></strong>
```

— so the output carried two pairs. Three sources nested around one anchor produced
`[******label](url)******`, which is not merely ugly: the label swallows the delimiter and the line
stops being valid Markdown, so the bold is lost as well.

The second defect is an ordering one. Delimiters are written lazily, at the first real content, so
that whitespace inside the tag stays outside the delimiter (iteration 15). The anchor's `[` was
written *eagerly*, at the tag, so every opener still pending at that moment landed **inside** the
label and closed after `](url)`:

```
[******Godot AI (by dlight)](url)******     // what we wrote
**[Godot AI (by dlight)](url)**             // what Obsidian writes
```

## Decision

An inline emphasis element writes **only the part of its style that is not already in force**.

- `HtmlMarkdown` keeps the resolved style (`highlight`, `strike`, `bold`, `italic`) alongside the
  frame stack. `InlineStyle::added_over(outer)` is what an element contributes; `resolved_over`
  computes the state after it opens.
- A frame stores the resolved style from before it opened and restores it on close, so an element
  that added nothing still pops in order without disturbing its parent's style.
- An element whose contribution is empty pushes a frame that writes no delimiter at all. It is not
  skipped, because skipping it would desynchronise open/close for every ancestor.
- The pending opener is flushed **before** an anchor's `[` — and after the held-back space, exactly
  like the text path — so an emphasis that is already open around a link wraps the whole link rather
  than starting inside its label.

`==` (highlight) becomes a member of the same model instead of a literal marker pair, because
`<mark><strong>…</strong></mark>` is a real nesting and has to resolve like the others. Inline code
stays a literal marker: `` ` `` is not a style that can be re-stated by CSS, and a redundant
`<code>` inside `<code>` is not a shape any publisher emits.

## Consequences

- **`<strong><strong>x</strong></strong>` pastes as `**x**`.** Redundant nesting collapses, which is
  the only reading that survives a round trip: `****x****` re-parses as bold-inside-bold in some
  engines and as literal asterisks in others.
- **A bold link is valid Markdown again.** `**[label](url)**` wraps the link; the old output did not
  even close the delimiter where a reader would expect it.
- **The whitespace rule is preserved.** Openers are still written lazily, so `<strong> bold </strong>`
  still becomes `**bold**`; the flush before `[` places the held-back space first, so
  `one / <strong><a>B</a></strong>` becomes `one / **[B](url)**` and not `one /** [B](url)**`.
- **Link destinations escape their parentheses.** `[x](https://…/Godot_(game_engine))` ends the
  destination at the first `)`, so the link points at a truncated URL and the remainder becomes text.
  `escape_link_destination` escapes `(` and `)` — the only difference between the two outputs for
  this payload that was not about emphasis. Only the destination is escaped: parentheses in the
  label are ordinary text.
- **Nothing else about paste changes.** Lists, rules, tables, blockquotes, the fenced block and its
  indentation, and the `[[1](url), [2](url)]` citation lists were already byte-identical to Obsidian
  and stay untouched — the code-block path in particular, which the assignment asked about, needed no
  change at all.

## Verification

- `rich_clipboard::obsidian_parity_tests` — eight tests, one per shape in the payload: a restated
  bold, a restated bold between two runs, a bold link, a space before a bold link, emphasis *inside*
  a label (the fix must not push it out), parentheses in a link destination, parentheses in an image
  destination, and a `<pre>` block's padding and line count.
- Each of the three fixes was probed by reverting it alone: `added_over`, the flush before `[`, and
  the destination escaper each turn exactly their own test red and nothing else.
- End to end: the captured payload (`tmp/clip-iteration85.html`, 62 480 bytes, the reader's own
  clipboard) converts to a file that is `diff`-identical to `ins-obsidian.md`.
