# ADR-0189: Iteration 97 — a leading `---` block is an annotation, and the rule is derived once from the document

- Status: Accepted
- Date: 2026-10-26
- Relates to: [ADR-0126](0126-iteration-86-a-decoration-is-painted-not-a-text-run.md) (painted vs. projected)

## Context

The reader's report: "через `---` разделителя 2 когда вверху что-то типа аннотации-заголовка файла,
они выделяются в обсидиан и сублиме по-другому. это не обычная линия разделитель посреди строки, а
именно очерчивает границы аннотации и работает только когда определённый паттерн строго в начале
файла".

That is a precise description of YAML frontmatter, and it is a **structural** fact about a document,
not a rendering preference: `---` on the first line opens a block, `---` or `...` closes it, and any
`---` anywhere else is a CommonMark thematic break. The two cases are the same three characters.

InkVault already had half the rule. `markdown/non_prose.rs` carried a private `frontmatter_end`
scanner so the spelling pass would not flag YAML keys, and it answered a **byte offset**. Nothing in
the display map asked it anything, so `line_text_style("name: x")` answered `Body` and the annotation
was drawn as prose: `name: x` in the body colour, `---` on line 3 painted as a rule.

A second scanner in the projection would have been a second answer to "where does the annotation
end", and the two would drift — the spelling exclusion and the paint would disagree about the same
document, which is the defect class ADR-0187 had just closed for the spelling pass.

## Decision

**The rule lives in one function, and both readers ask it.**

- `crates/core/src/markdown/frontmatter.rs` holds `block_line_count(source)` and
  `part_at(source, line_index) -> Option<FrontmatterPart>`, with
  `FrontmatterPart::{OpeningDelimiter, Body, ClosingDelimiter}`. The opening `---` must be the
  document's first line; the closing one may be `---` or `...`; an unterminated opening delimiter is
  ordinary text.
- `non_prose.rs`'s `frontmatter_end` now delegates to `block_line_count` instead of scanning again.
- `display_map::builder` classifies each source line **once**, before any other classification, and
  the classification is a field on the intermediate `SourceLine`. Fenced-code and table detection
  skip frontmatter lines, so `- name: x` inside an annotation is never a list item and a `|---|`
  row inside it is never a table.
- `TextStyleId::Frontmatter` is the block's style. It emits exactly **one raw text run per line**,
  whatever the reveal state: the annotation is not Markdown, so `**x**` keeps its asterisks, `# x`
  is not a heading and `---` is not a rule. The delimiters are not a rule either — `is_rule`
  excludes the style.
- The renderer answers the new variant in every exhaustive match (`color`, `font_px`,
  `line_height_px`, `use_code_font`, `is_rule`, the minimap's ink kind), which is what makes a
  forgotten arm a compile error rather than a silently unstyled block.

Rejected alternatives:

- **A renderer heuristic** ("if the block is near the top of the file and looks like `k: v`"). The
  renderer cannot tell a leading `---` from a thematic break without re-deriving the document's first
  line, and a second derivation is a second answer.
- **Routing the annotation through the fenced-code machinery**, which already has a
  "not-Markdown" mode. It hides the fence rows when the caret is elsewhere and gives the block a
  copy button, a line-number gutter and a background. None of those belong to metadata, and the
  annotation has to stay visible and editable.
- **A collapsible properties panel** (what Obsidian grew later). That is a separate surface with its
  own state machine. This iteration only has to stop drawing metadata as prose.

## Consequences

- A note that opens with `---` on its first line and closes it draws those lines as a distinct
  annotation in the code font and the blockquote colour, in both editing and reading mode, and keeps
  one visual row per source line.
- A `---` on any other line is still a thematic break, and a document whose first line is not `---`
  has no annotation at all — the reader's "работает только когда определённый паттерн строго в
  начале файла".
- The annotation is still ordinary text for the caret, the selection, the clipboard and the spelling
  pass: the block is a *classification*, not a rendering trick. The spelling exclusion and the paint
  now read the same function, so they cannot disagree.
- `lone_embedded_image` and the rest of the image machinery are untouched: an annotation containing
  `![](x)` does not become a picture, because a frontmatter line is projected as one raw run.
