# ADR-0053: Iteration 54 third pass — the strip reads from the left and cross-fades, Find stops stepping, and a match outline covers every wrapped row

- Status: Accepted
- Date: 2026-10-02
- Supersedes: five rules from **ADR-0050** and **ADR-0052**. Quoted, in order:

  1. *"The steppers clamp and say so; `Find` is the only control that wraps"* — together with
     *"`reveal_find_match` — the `Find` button — is the forward step with the edge behaviour reversed,
     and it is the only wrapping control."* (ADR-0050 §2). `Find` no longer steps at all: it shows the
     match the counter already names. The arrows are the only controls that step, and none of them
     wraps.
  2. *"The query field draws `( ) [ ] { }` a shade lighter (`TextMuted`) than the rest of the query,
     and only while the regex toggle is on"* (ADR-0050 §8). The shaded set is now the pattern's whole
     syntax — the anchors, the dot, the quantifiers and the alternation as well as the brackets — and
     a backslash takes the shading onto itself instead of onto the character it protects.
  3. *"The row's x is the layout's left edge plus the offset within the row, never the absolute x of
     the range's first byte"* (ADR-0052 §7). The implementation read "the offset within the row" as
     the unwrapped glyph x of the row's first byte, which *is* the absolute x. The rule is now stated
     without the ambiguity: **the row's x is `bounds.left()`**, and the offset within the row is the
     row's *width*, not its x.
  4. *"The caret's slot is keyed off focus, not off the blink"* and *"The slot is present for as long
     as the field owns the keyboard and only its **colour** blinks."* (ADR-0052 §5). The slot is now
     unconditional: keying it off focus still moved the placeholder once, on the click that focused
     the field.
  5. *"The width control is a full-height gutter at the top of the bar"*, *"the chevron is inset
     `FIND_BAR_WIDEN_STRIP_INSET` (4 px) from the top rather than centred"*, and *"The strip is
     `justify_end`, 12 px tall, 9 pt, `overflow_hidden`."* (ADR-0052 §4 and §6). The chevron is
     centred in the block and is a single chevron pointing the way the edge will move; the strip is
     left-aligned, paler, and cross-fades between the counter and a message over a 3 s lifetime.

  This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.40`
  amendment section. Nothing else is replaced.

## Context

ADR-0052 shipped and the user ran it. The verdict was a list of eight corrections, and — as with the
previous pass — most of them are one mistake seen from several angles, plus one that was a genuine
wrong answer rather than a matter of taste.

> каретка когда видна все также визуально сдвигает текст плейсхолдера на пару пикселей — не должно
> такого быть

> вид внизу сколько из скольки найдено нужно выровнять по левому краю а не по правому

> оповещения снизу и сколько найдено — более серым/бледным текстом пишем. время таймера эвентов
> поиска внизу панели уменьшаем с 5 до 3х секунд. желательно с fade переключением между счетчиком и
> евентом

> боковая кнопка расширения все также не выровнена по высоте блока (находится вверху а не в
> середине). и сейчас шевроны двойные а должны быть шеврон влево чтобы расширить, а шеврон вправо
> чтобы уменьшить ширину

> немного модифицируем действия find и replace написанные текстом — они не должны переключение-скрол к
> следующему проводить а просто заменять и оставаться, внизу в евентах поискового блока пишем заменено
> X символов на Y символов. скроллами должны заниматься кнопки наши. find нажатие переходит к
> следующему если мы старый изменили и теперь не находит

> regex нужна полная реализация (сейчас не находит области типа ^слово (где ^ — начало строки)).
> изучи в интернете все правила и верное использование rust библиотек и дореализовать

> давай реализуем подсветку regex активных элементов — например в regex ^.[]() и всё иное должны быть
> бледными как скобки сейчас, но если мы ставим перед этим символом экран \ то становятся обычным
> цветом а экран \ становится системным бледным

> подсветка блоков не до конца верно работает — например длинная строка перенесена визуально на 4
> строки а мы вводим `.*` — то есть все символы в строке — у нас неверно блок выделяется — только
> визуально первая строка, а на второй строке из четырех неверно вообще выделение — пустое поле справа
> от второй строки выделяется, а должны быть выделены контуром найденного все 4 визуальные строки так
> как это одна текстовая строка и подходит под `.*`

### 1. The caret slot still moved the text, because its *presence* was conditional

ADR-0052 §5 fixed the blink by keying the slot off `focused`. That removed the twice-a-second twitch
and left the once-per-click one: the slot appeared the moment the field took the keyboard, so the
placeholder — which sits after the caret in the same flex row — stepped sideways by the caret's width
whenever the writer clicked into the field. The user had reported this before, and correctly reported
it again.

The general statement is the one ADR-0052 §5 was reaching for and did not finish: **a caret whose
presence is conditional is a caret that moves the text, whatever the condition is.** The only
condition that cannot is one on the paint.

### 2. The match outline was drawn from the unwrapped layout's coordinates

This is the one wrong *answer* in the list. A long line soft-wrapped onto four rows, with `.*` typed
to match the whole line, outlined only the first row correctly; the second row's outline landed over
the empty space past its text, and the remaining rows were off-screen to the right.

`range_row_rects` computed each row's rectangle as

```rust
Point::new(bounds.left() + x0, bounds.top() + line_height * row as f32)
```

where `x0 = line.x_for_index(start)` is the x of that byte **in the unwrapped layout**. For row 0 that
is zero, so the first row was right; for every continuation row it is the x of a byte that is
*off to the right of the visible row*, because the unwrapped line is one long line and the row is a
slice of it. The width was already computed correctly as `x1 - x0`, which is why the rectangles had
the right size and the wrong place.

The rule ADR-0052 §7 stated — "the row's x is the layout's left edge plus the offset within the row" —
was ambiguous in exactly the place that mattered, and the code resolved the ambiguity the wrong way.
`spoken_row_extent` next door had it right and documented why: the band takes `bounds.left()` as its x
and the *difference* of the two glyph x values as its width.

Two further coordinate errors sat behind that one:

- **The wrap boundaries are offsets into one source line, and the range was not rebased on it.**
  `TextSystem::shape_text` splits on `\n` and shapes each line from its own text, so `glyph.index` —
  and therefore every boundary — is line-relative, while `range` is block-relative. For a match on any
  line but the block's first, the two were compared as if they were the same coordinates.
- **The row's top was arithmetic rather than the row's own y.** `bounds.top() + line_height * row`
  is the row's top only for the block's *first* source line: a block is several lines and any of them
  may wrap, so the rows above contribute height that this expression does not count.

### 3. `^` did not mean "the start of the line"

`build_find_regex` set only `case_insensitive`. The `regex` crate's default is to anchor `^` and `$` to
the ends of the *haystack*, so `^word` matched only if `word` began the whole note: a writer typing
`^` after a newline got no matches, and the regex toggle looked broken rather than strict. The crate
documents `multi_line` as the flag that changes this, and it is off by default.

The other builder options were checked at the same time and deliberately left alone — see §4 below.

### 4. The strip's alignment, weight and lifetime were all a control's, not a readout's

The strip was right-aligned, drawn at `TextMuted`/`TextChrome` full strength, and held a message for
five seconds. All three are the wrong register for a readout that sits under a row which starts at the
left: it looked detached from what it reports on, competed with the query it describes, and stayed
long enough to be read as a state rather than as an event. The swap between counter and message was
also instantaneous, which reads as a glitch rather than as a change.

### 5. `Find` and `Replace` were doing the arrows' job

`Find` was the forward step with the edge behaviour reversed — the only wrapping control — and
`Replace` re-anchored on the caret the insertion left behind and revealed it, which is "replace and
find next". Neither is what the two text buttons should do now that there are four arrow controls:
`Find` and `Replace` are named actions, and the arrows are the movement.

## Decision

### 1. The caret slot is unconditional

The slot is a child of the field in every state; only its colour is conditional on the blink and on
the field being empty. An unfocused field's placeholder therefore sits one caret-width in from the
padding — a constant offset, which is what matters: an offset that never changes is not a movement.

The rule: **a caret whose presence is conditional is a caret that moves the text.** Extending
ADR-0052 §5 from the blink to every condition is what finishes that rule rather than replacing it.

### 2. A wrapped row's rectangle is `bounds.left()` wide by the glyph difference

```rust
let x0 = line.x_for_index(start);
let x1 = line.x_for_index(end);
Bounds::new(
    Point::new(bounds.left(), top),
    size((x1 - x0).max(px(0.0)), line_height),
)
```

The x is the layout's left edge, full stop. The offset within the row is the **width** — the
difference between the two glyph x values in the unwrapped layout — because every wrapped row is
painted from `origin.x` (`WrappedLine::paint` resets the glyph origin at each boundary). This is the
same shape `spoken_row_extent` returns, and for the same reason.

Around it, the two coordinate errors above are fixed by construction rather than by care:

- **`range` is rebased on its line.** `line_start_for_offset(text, offset)` finds the byte after the
  last `\n` before the offset, and the range is shifted by it before `match_row_segments` sees it.
  The function is pure, clamps past the end, and walks back to a `char` boundary — it runs inside a
  paint closure, where a panic is a dead window.
- **The top is the row's own y.** `caret_position_for_index(line_start + start).y` is the real
  position of the row the segment starts on, and it resolves a byte sitting exactly on a wrap boundary
  to the row below — which is the row that boundary opens, the convention the whole file already uses.
  `bounds.top() + line_height * row` survives only as a fallback for an unmeasured layout.

The rule: **a rectangle over wrapped text is (left edge, row's own y, glyph difference, line height).**
Any of the four taken from somewhere else is a rectangle in the wrong place.

### 3. `^` and `$` are line anchors, and nothing else changes

`build_find_regex` sets `.multi_line(true)`. The three options that could be set beside it are
deliberately not:

- **`dot_matches_new_line` stays off.** `.` not matching a line ending is what makes `.*` a line
  pattern; turning it on would make `.*` swallow the whole note and match text the writer cannot see.
- **`crlf` stays off.** It only moves where `^`/`$` land relative to a `\r`, and the document source is
  normalised to `\n` on load (`core::document::encoding`), so there is no `\r` for it to disagree about.
- **`unicode` keeps its default of on**, which is what makes `\w` and case-insensitive matching work on
  the non-Latin text this app is used for.

The rule: **an option is turned on because it changes an answer the writer can see.** `multi_line`
does; `crlf` on a normalised source does not.

### 4. The strip is a readout: left, pale, and cross-faded

- **Left-aligned**, in a layer positioned at the strip's left edge and centred on its line box. The
  row above starts at the left; a right-aligned reading looked detached from it.
- **Pale.** `FIND_STRIP_COUNTER_ALPHA` (0.65), `FIND_STRIP_EMPTY_ALPHA` (0.35) for `0/0`, and
  `FIND_STRIP_EVENT_ALPHA` (0.85) for a message. A readout at control weight competes with the query
  it describes.
- **Cross-faded.** The counter and the message are two stacked layers whose alphas sum to one, driven
  by `FindState::event_fade` from the frame pump. `FIND_EVENT_TTL` is 3 s and `FIND_EVENT_FADE` is
  160 ms; the message outlives its expiry by one fade so the strip fades back to the counter instead
  of cutting to it.
- **The fade is driven from `tick`, not from the render.** A render-driven fade runs at whatever rate
  the view happens to repaint at — which is exactly when the strip is *not* moving — so it would
  animate at the wrong speed precisely when it matters.

The rule: **a readout is not a control.** It gets a control's line only when it has to share one.

### 5. `Find` shows; `Replace` replaces; the arrows move

- **`Find`** reveals the match the counter names and never touches `active_index`. It does not step
  and it does not wrap. The one case that reads as stepping is the writer's own: a query edit
  re-anchors the active match on the document caret, so the counter names a different match the moment
  the old one stops matching, and pressing `Find` lands on that next one. **The advance is the
  re-anchor's, not the control's** — which is why nothing here detects a stale match, and why the
  behaviour the user asked for falls out of a control that does strictly less.
- **`Replace`** replaces the active match in place: no re-anchor, no reveal, no step. Scrolling to the
  text that was just rewritten would move the note under the writer's eyes, and re-anchoring would
  make a second press replace a match they never saw.
- **The arrows** are the only controls that step, and none of them wraps.

Because the replaced match is gone from the next match set and everything after it shifts down, the
active index — which `Replace` deliberately leaves alone — lands on the *next* match by arithmetic
rather than by a decision. That is the behaviour the writer wants from "replace and stay", and it
needs no code.

### 6. A replacement reports itself in characters

`apply_find_replacement` returns `replacement_summary(source, edits)` — `"Replaced 5 characters with
3"`, plus `" · 3 matches"` for a batch — and each caller puts it on the strip. `removed` is measured on
the **pre-edit** source, which is why the summary is built before the transaction is applied: the
matched text is gone by the time the message is read, so its length is the only evidence left of what
was there.

The three callers word it differently — the two steppers append which edge they ran into — which is
why the function returns the sentence rather than raising it.

Every message in this path is find-local and goes on the strip, including the failures: "find results
are stale", "replace failed" and "the document is no longer loaded" are statements about the search,
and the window-wide notice drops a toast over the note being searched. `show_notice` is no longer
reachable from any find-bar path.

### 7. The pattern's whole syntax is shaded, and an escape protects what follows

`FIND_REGEX_METACHARACTERS` is `^ $ . * + ? ( ) [ ] { } |`, and `find_regex_shaded_ranges` looks one
character ahead for a backslash:

- a `\` is syntax and the character it protects is **not** — `\.` searches for a full stop, so the `.`
  has to read as text while the `\` reads as the escape it is;
- a `\` at the end of the field escapes nothing yet and is still drawn as syntax, because the next
  character the writer types is the one it will apply to.

Consuming the escaped character also stops `\\` from shading the second backslash as a fresh escape.

The scan is still **not** a parse, and the ADR-0050 §8 argument for that is unchanged: a half-finished
group would make a real parser disagree with itself between two keystrokes. What is added is the one
piece of regex syntax that *can* be recognised without understanding the pattern around it — an escape
always consumes exactly the next character — and nothing more. Group matching, class ranges and
quantifier bodies are still deliberately out of scope.

The rule: **shade what can be recognised locally.** An escape is local; a group is not.

### 8. The width gutter is centred, and its icon points where the edge will go

The strip stretches to the block's height and the chevron is centred in it. Pinning the chevron to the
top left a control whose hit target is the whole block reading as misaligned against the rows it sits
beside.

The icon is a single chevron: **left to widen, right to narrow**. The pair of outward/inward chevrons
it replaces read as "expand both ways" and said nothing about which state the bar was in.

The rule: **a control's glyph is centred in its hit target, and it points at the change, not at the
control.** A pair of arrows describes a gesture; a single one describes a direction.

## Consequences

- **`range_row_rects` takes the block text.** Its signature is
  `range_row_rects(&self, range: Range<usize>, text: &str)`; the caller clones `prepared.text` once
  outside the paint closure rather than asking the layout per rectangle, which would rebuild the whole
  block's text on every match.
- **`line_start_for_offset` is a new free function**, with its own test.
- **A match that spans a `\n` is still outlined on its first line only.** The layout hands out one line
  at a time. No pattern the bar can build produces one — `.` stops at a line ending and the query field
  is a single line, so a query cannot contain a newline — so this is a limit rather than a defect, and
  it is recorded as one.
- **`apply_find_replacement` returns `Option<String>` instead of `bool`.** All three callers changed,
  and the success message moved from `show_notice` to the strip.
- **`FIND_EVENT_TTL` is 3 s, `FIND_EVENT_FADE` is 160 ms**, and `FindState` gains `event_fade`.
  `show_find_event` deliberately does not reset the fade, so a second message replaces the text in
  place instead of flashing the counter back.
- **`FIND_REPLACED_LAST_NOTICE` / `FIND_REPLACED_FIRST_NOTICE` are gone**, replaced by the lower-case
  fragments `FIND_NO_MORE_BELOW` / `FIND_NO_MORE_ABOVE`, because the replacement's own summary is now
  the first half of that sentence. `FIND_END_OF_MATCHES_NOTICE` / `FIND_START_OF_MATCHES_NOTICE` no
  longer name `Find` as a wrapping control, because it is not one.
- **`FIND_BAR_WIDEN_STRIP_INSET` is gone** (the chevron is centred), and `find-widen.svg` /
  `find-narrow.svg` are single chevrons.
- **`FIND_REGEX_DELIMITERS` and `find_regex_delimiter_ranges` are renamed** to
  `FIND_REGEX_METACHARACTERS` and `find_regex_shaded_ranges`, and `find_field_text_run`'s second
  parameter is `shade_pattern_syntax`. The old names stated a rule that is no longer the rule.
- **The window-wide notice is no longer reachable from any find-bar path.** `show_notice` remains for
  the rest of the app.
- **Known limitation.** The caret is a 1 px flow child, so the placeholder sits one pixel in from the
  padding in every state. Making the caret overlay the first pixel instead would need the caret's x
  from the text layout, which this field does not measure.
