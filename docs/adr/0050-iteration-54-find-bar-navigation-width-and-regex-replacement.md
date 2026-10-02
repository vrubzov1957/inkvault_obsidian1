# ADR-0050: Iteration 54 — a query edit highlights without moving the viewport, the steppers stop at the ends, the bar has two widths, and a regex replacement expands its captures

- Status: Accepted
- Date: 2026-10-02
- Supersedes: one rule from **ADR-0042 §1**. Quoted: *"Only the `navigate` branch re-anchors
  `active_index` and calls `scroll_to_active_find_match()`. … A result that arrived because the
  document changed under an open bar therefore refreshes the match set in place and never moves the
  viewport."* — together with the field it names, `FindState::navigate_on_result`, its initialiser
  `navigate_on_result: false,`, and the guard line
  `let navigate = std::mem::take(&mut self.find.navigate_on_result);`. ADR-0042 §1 kept the
  *document*-change half of its rule; what this record replaces is the other half, where a **query**
  edit was one of the three paths that moved the viewport. Also supersedes a rule that had no ADR:
  the doc comment on `replace_active_find_match` in `crates/app/src/ui/window.rs`, quoted in the
  Context below, which made every replacement literal. Nothing else is replaced. This record amends
  the frozen `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only
  `35.37` amendment section.

## Context

Four field reports against the in-note find bar, from the packaged build.

> В окошко поиска по файла если ошибка в regex — сообщение раздувается раздувая окошко поиска по
> файлу. Нужно доработать — убрать это сообщение, а когда regex включена и неверный синтаксис то
> иконку regex включения просто делаем красной — а если изменится на нормальное то обычной синей
> становится если включена (а белое обычное когда выключено).

> Также проверить и доработать нормальный полноценный механизм замены — замену regex что
> организована: то что в скобочках, то по всем правилам regex могло копироваться при нажатии
> заменить и вставляться/подставляться по `$1` `$2` и т.п.

> На левой кнопке добавить иконку, какая будет управлять состоянием ширины окошка поиска — во всю
> ширину редактора её сделать (влево) и вернуть к стандартной ширине (вправо).

> нужно отключить автоматический переход к найденному; автоматическая работает только подсветка
> найденного жёлтым. … чтобы перейти к найденному, справа от поля ввода добавляем кнопку **Find**
> текстом. Она по сути дублирует кнопку-иконку поиска «вниз», за исключением того что имеет
> циклический эффект … в то время как «вниз» и «заменить и вниз» не могут перейти далее — а если
> нажаты «вниз» или «заменить и вниз» и внизу, то показывать всплывашку, что достигли низа, нажмите
> Find чтобы перейти к первому.

### 1. The regex error was a sentence laid into a one-line bar

`render_find_in_file` formatted the parser message into the counter's cell:

```rust
let count_label = if let Some(error) = self.find.error.as_ref() {
    format!("Regex: {}", single_line_snippet(error))
} else { … };
```

The bar is absolutely positioned and content-sized, so a parser message — which is a sentence, and
sometimes a long one, because it quotes the offending pattern — widened the whole surface. The
controls the pointer was travelling towards moved out from under it, and the wider bar covered the
text being searched.

### 2. A regex replacement could not refer to what it matched

The replacement was literal by construction, and the doc comment on `replace_active_find_match` said
so:

> The replacement is inserted literally, never as a regex expansion: `$1` in the replacement field is
> text a writer typed, not a capture reference, and this bar has no capture UI to explain the
> difference.

That was defensible while the bar had no capture UI. With the regex toggle present and highlighted,
the writer *has* been told the query is a pattern, so a `$1` in the replacement is a capture
reference by every convention the toggle implies. The bar was the only surface in the app that
disagreed with its own switch.

### 3. There was no way to widen the bar, and no way to stop it moving

Two separate shape problems:

- The bar was fixed at the width of its content. A long query or a long replacement scrolled out of
  sight inside a 188 px field, with no way to give the bar more room.
- Typing a query moved the viewport to the first match at or after the caret. That is the behaviour
  ADR-0042 §1 wrote down deliberately, and it is wrong for the way the bar is now used: the writer
  types to *see* what matches, and the note jumps out from under the caret that is editing it. The
  same complaint that produced ADR-0042 §1 — "typing in the note yanked the viewport" — applies to
  typing in the *query* field, which ADR-0042 §1 had exempted.

### 4. The steppers wrapped, and the counter named a match the eye could not find

`navigate_find_match` wrapped at both ends:

```rust
self.find.active_index = if forward { (self.find.active_index + 1) % len } else if … { len - 1 } …;
```

A wrap is indistinguishable from a failed search: the writer presses `↓` at the last match and the
viewport jumps to the top of the note with no sign that it went round. And with every match painted
the same colour, the `X/Y` counter named a match that could not be picked out of its neighbours.

## Decision

### 1. Anchoring and revealing are two questions, asked separately

`FindState::navigate_on_result` conflated *re-anchor the active index on the caret* with *move the
viewport*. ADR-0042 §1 made a query edit answer yes to both. The two are genuinely independent, and
both can be pending for the same result — type a query, then press `Find` before the worker answers —
so they become two flags:

```rust
pub anchor_on_result: bool,   // query edit, option change
pub reveal_on_result: bool,   // Find, ↑, ↓, replace ↑, replace ↓, a replacement
```

`apply_find_result` consumes both with `std::mem::take`, anchors first, clamps, then reveals. A
document-revision re-dispatch sets neither, so ADR-0042 §1's other half is kept verbatim: **a
re-application triggered by the data a surface is displaying must not change where the reader is
looking.**

The rule this establishes: **highlighting is automatic, moving the reader is not.** A surface may
recompute and repaint as often as its inputs change; only an explicit request may move the viewport.

`FindState::revealed` records whether the active match has been shown since the query last changed.
The first stepper press after a query edit *reveals* the match the counter already names rather than
stepping past it, so the counter and the stepper never disagree about which match is current.

### 2. The steppers clamp and say so; `Find` is the only control that wraps

`navigate_find_match` stops at either end and raises a transient notice naming the control that
wraps. `reveal_find_match` — the `Find` button — is the forward step with the edge behaviour
reversed, and it is the only wrapping control.

The distinction is between an *unnamed* control and a *named* one. An arrow that wrapped silently
moved the reader to the other end of the note; a control the reader pressed by name can be expected
to keep going. `replace_active_find_match_and_navigate` follows the same rule: at an edge the
replacement still happens, and the notice says the stepper cannot go further.

The reveal target after a replacement is an **offset**, not an index:

```rust
pub enum FindRevealAnchor {
    FirstAtOrAfter(SourceOffset),  // replace ↓, anchored on the caret the insertion left behind
    LastBefore(SourceOffset),      // replace ↑
}
```

A replacement rewrites the document, so the match set that arrives afterwards is a different list:
the replaced match may be gone and every later match has moved by the length difference. An index
chosen before the edit names a different match after it; an offset survives the edit for the cases
that matter, because text before the replaced match is untouched. Resolving an offset to an index is
`apply_find_result`'s job, because that is where the new set exists.

### 3. The regex error is a state of the toggle, not text in the bar

The message is gone from the bar. The regex toggle carries the state: **red** when the pattern does
not compile, **blue** (`Link`) when it compiles and is on, muted when it is off. The message itself
goes to the existing transient notice, and `FindState::reported_error` makes it fire once per
distinct message rather than on every keystroke that keeps the pattern invalid.

The general rule: **a surface whose shape is fixed may not grow to hold an error.** The bar is a row
of hit targets; an error belongs in a place that can be read without moving them.

### 4. One regex builder, and a replacement that expands its captures

`build_find_regex(query, options)` is the single place a query becomes a regex — the literal escape
vs. the raw pattern, and the case-insensitivity — and `find_matches` now calls it. A second builder
is how a matcher and a replacer come to disagree about whether `(` opens a group.

`expand_replacement(regex, source, range, template)` re-takes the match at `range.start` and expands
the template with the `regex` crate's own substitution grammar (`$1`, `${name}`, `$0`, `$$`) **only
when the re-taken match spans exactly `range`**. Anything else falls back to the literal template,
which is the safe direction — it inserts what the writer typed. The equality check is what keeps the
expansion honest for a range that came from a *filtered* match set (whole-word) or from a superseded
revision.

Literal mode never expands. `$1` is then two characters a writer typed, with no group for it to name.

### 5. Two widths, chosen by an explicit control

`FindState::width: FindBarWidth` is `Standard` (a fixed 560 logical px) or `Full` (spans the editor
between its left inset and the minimap-aware right inset). A left-hand toggle switches between them,
and the icon names the direction the edge will move.

The standard width is **fixed rather than content-sized** because the bar is a set of hit targets: a
bar that widened when the query stopped matching would move the button the pointer was heading for.
It is also what lets the two rows share one column template. `Full` is bounded below by
`FIND_BAR_MIN_WIDTH`, so a narrow editor stops the bar at a usable width and lets it overflow rather
than squeezing its own controls to nothing.

### 6. One column template for both rows

R4 asks for `replace ↓` to sit exactly under `↓`. This gpui version has no grid builder, so the
alignment is a shared constant:

```rust
const FIND_BAR_COLUMNS: [f32; 8] = [ … ];
```

Both rows have one child per entry and one equal gap between neighbours, so the field — the only
flexible column — resolves to the same width on both. The template is data rather than two inline
builder chains so the invariant is a test
(`find_bar_columns_leave_a_usable_field_width_on_both_rows`) instead of a comment. The counter moved
out of the query row into its own full-width strip, which is what let the columns be fixed at all.

### 7. The active match is its own colour role

`ThemeColorRole::ActiveSearchMatchBackground` is added to both palettes. The plain match colour says
"this text matches"; the active one says "and this is the one you are on". Borrowing the plain colour
for both left the `X/Y` counter naming a match the eye could not find — and with §1 removing the
automatic scroll, the counter and the highlight are now the *only* cues for which match is current.

`BlockDecorations` gains `active_search_match: Option<Range<SourceOffset>>`, painted after the match
background and before the selection, so the writer's own selection still outranks every search
decoration. It is populated only when the painted ranges are the *find bar's* set — the sidebar
search highlight is a set with no position, and taking an index from it would mark a match the
counter never named.

### 8. Regex delimiters are shaded by a character rule, not by parsing

The query field draws `( ) [ ] { }` a shade lighter (`TextMuted`) than the rest of the query, and only
while the regex toggle is on: with regex off a `[` is a literal `[`, and shading it would claim a
meaning it does not have. The ranges come from a character scan, not from a parse — the field shows
the writer their own text while they are still typing it, and a half-finished group would make a real
parser disagree with itself between two keystrokes.

Each field segment is rendered as one `StyledText` with per-range highlights rather than as one
element per character: the text layout is what preserves the spaces inside a query, and a layout seam
next to every shaded character would let them collapse.

## Consequences

- **`navigate_on_result` is gone.** The Iteration 49 guard that pinned it
  (`source-audit.sh`, "Iteration 49 the find bar only moves the viewport when the query asks for it")
  is rewritten to the new invariant: a query edit anchors without revealing, and only the reveal
  branch scrolls. The guard's name changes with it, because a guard whose name states the old rule
  would be read as still enforcing it.
- **A replacement is no longer always literal.** `$1` in the replacement field now means a capture in
  regex mode. A writer who wants a literal `$1` writes `$$1` — the `regex` crate's escape — which is
  the same convention as every other regex-capable editor.
- **`FindState` grows three fields** (`revealed`, `pending_reveal`, `reported_error`) and splits one
  into two. The state is still flat; no new type carries behaviour.
- **One new theme role.** `ThemeColors` gains a field, `ThemeColorRole` gains a variant, and both
  palettes gain a value; `semantic_roles_have_built_in_light_and_dark_values` covers the new role
  automatically because it enumerates the variants by hand — that list is the thing to update when a
  role is added, and a missing entry there is a compile error rather than a silent gap.
- **Five new icons** (`find-widen`, `find-narrow`, `find-replace-toggle`, `find-replace-up`,
  `find-replace-down`). `assets::tests::every_bundled_icon_file_is_registered` walks the directory, so
  an SVG added without a `Assets::load` arm fails the build.
- **The `X/Y` counter is no longer in the query row.** Anything that measured its position there — a
  pointer hit test, a guard asserting the row's children — has to be re-read against the strip.
- **Known limitation.** In `Full` width the bar's minimum is applied by the layout, and an editor
  narrower than `FIND_BAR_MIN_WIDTH` therefore lets the bar overflow its right inset rather than
  compressing the controls. That is the intended failure: an overflowing control is still reachable,
  a zero-width one is not.
