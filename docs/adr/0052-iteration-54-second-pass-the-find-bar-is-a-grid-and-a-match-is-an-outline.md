# ADR-0052: Iteration 54 second pass — the find bar is a grid, a match is an outline, and a windowless app reopens

- Status: Accepted
- Date: 2026-10-02
- Supersedes: three rules from **ADR-0050**. Quoted, in order:
  1. *"Both rows have one child per entry and one equal gap between neighbours, so the field — the only
     flexible column — resolves to the same width on both."* — together with the declaration
     `const FIND_BAR_COLUMNS: [f32; 8] = [ … ];` and the value `const FIND_BAR_FIELD_COLUMN: usize = 2;`.
     The rows do **not** carry the same number of children, so one entry per child is not what lines
     them up; the template is seven columns and the replace row's last child spans two of them.
  2. *"The message itself goes to the existing transient notice, and `FindState::reported_error` makes
     it fire once per distinct message rather than on every keystroke that keeps the pattern invalid."*
     — the find bar's own messages no longer go to the window-wide notice; they go to the bar's own
     event strip. `reported_error` and its dedupe remain, as the gate that decides *whether* a message
     is raised.
  3. *"`FindState::width: FindBarWidth` … A left-hand toggle switches between them, and the icon names
     the direction the edge will move."* — the control is now a narrow full-height gutter rather than a
     square button, and its icon is a pair of outward/inward chevrons rather than an arrow. The two
     states and the direction semantics are unchanged.

  Also supersedes the doc comment on `render_find_in_file` that quoted the eight-column ASCII grid.
  Nothing else is replaced. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.39`
  amendment section.

## Context

ADR-0050 shipped and the user ran it. The verdict, with a screenshot, was that the result was
"кривовато" — crooked — and the report enumerated six items. Five were about the bar's geometry and
one was not about the find bar at all.

> не одинаковые размеры и расположение инпутов ("заменить" текст должен быть под тем что ищем и
> идентичные размеры), а также заменить и к следующему/предыдущему по высоте не находятся с
> следующий/предыдущий

> стрелка развернуть во всю ширину — не по середине окна а вверху, а должен быть тут шеврон
> влево-вправо а не стрелка и поменьше, но высота области полная во весь блок, но узкая

> Небольшой артефакт (и раньше был) — курсор каретки мигающий сдвигает текст плейсхолдера — починить

> нижнее поле (сколько из скольких найдено), сделать поменьше по высоте … выровнять надо не по
> левому краю а по правому; а также превратить в полосу эвентов (ошибки о regex или что уперлись в
> край — писать там, изменяя текст и эвент пропадает через 5 секунд, оставляя матчингу счетчику)

> кнопки-иконки справа от инпута ты сделал побольше, а слева наоборот не оставил — нужно наоборот
> слева (переключатели режимов) слегка поджать размер а справа чуть побольше иконки

> должно быть так: Find — иконка вниз, иконка вверх; ровно под ними … Replace — иконка замен-низ,
> иконка замен-верх; правее во второй строке replace all (визуально ровно под кнопками крестика и
> включения режима поиска должны быть). в однострочном режиме надо чтобы иконки управления режимом
> (regex и т.п.) быть слева от поля ввода … в двухстрочном полном режиме — на первой строке регистр и
> regex иконки, а иконка полного слова переезжает вниз и должно быть ровно под иконкой учета регистра

> Подсветка найденных — сделать как в Sublime text контуром, с прозрачным фоном, и единым внешним для
> блока найденного. Только текущий активный блок на чем фокус-поиск и ожидает действие по сути —
> только он желтый. У блоков поиска минимальное скругление углов добавить в 1-2 пикселя как в sublime
> text

> Мы на макос закрыли по крестику приложение, оно осталось в нижней панели (верно), снова жмем на него
> — окно не открывается (не верно). Нужно доработать верно, убрав баги открытия/закрытия на всех
> платформах

### 1. The two rows did not line up, and the template said they did

ADR-0050 §6 asserted that one child per template entry, plus one equal gap, makes both rows resolve the
field to the same width. The assertion is only true if the rows have the same number of children. They
do not:

| | children after the field |
|---|---|
| query row | `Find`, `↓`, `↑`, `⇄`, `×` — five |
| replace row | `Replace`, `r↓`, `r↑`, `All` — four |

The old code made up the difference with a trailing spacer in the replace row, which fixed the *count*
but put `All` one column to the left of where the report wanted it (under `r↑`, not under `⇄ ×`). The
user's screenshot shows the consequence directly: the replace field starts a few pixels right of the
query field and the `Replace` button is not under `Find`.

### 2. The field was sized by a percentage, so the flex algorithm shrank the controls

`render_find_field` set `w_full()`. In a flex row that makes the field's *base size* the whole row, and
gpui's `flex_shrink` default is `1.0` on every child. The row therefore overflows by construction and
the shrink is distributed across the field **and** the fixed columns, so the square controls came out a
few pixels narrow and `replace ↓` drifted off `↓` by a different amount on each row.

### 3. The width control was a square button in the middle of the bar's height

The report asked for a gutter, not a button: full block height, very narrow, chevron left/right rather
than an arrow, and pinned to the top rather than vertically centred. A square button on the leading edge
also competed with the mode toggles for the same corner of the bar.

### 4. The blinking caret moved the placeholder

`render_find_field` rendered the caret element only when the blink phase was on. Every other child is
positioned by the flex row, so the placeholder — which sits after the caret — was displaced by the
caret's width twice a second. The user had seen this before and reported it as a pre-existing artefact.

### 5. A regex error and an "at the end" notice went to the window-wide toast

ADR-0050 §3 moved the regex error out of the bar and into `show_notice`. That stopped the bar from
widening, but the notice is a toast over the note being searched — the wrong surface for something that
is *about this search*. The report asks for the bar's own event line: the message replaces the counter's
text, expires after five seconds, and leaves the counter behind.

### 6. Match highlighting was a filled background

`SEARCH_MATCH_BG` filled every match. The report asks for Sublime Text's shape instead: a thin outline
with a transparent background, minimally rounded, and only the current match filled yellow.

### 7. Closing the last window left the app unreachable

On macOS, closing the window with the traffic-light button leaves the process in the Dock — which is
correct — but a Dock click did nothing. No `App::on_reopen` handler was registered, so gpui's
`applicationShouldHandleReopen:hasVisibleWindows:` path had no callback to run and the click was
swallowed. The app could not be brought back at all short of quitting and relaunching.

## Decision

### 1. Seven columns, and the replace row's last child spans two of them

```rust
const FIND_BAR_COLUMNS: [f32; 7] = [
    FIND_BAR_OPTIONS_WIDTH, // `Aa .*`          | `W`
    0.0,                    // query field      | replace field
    FIND_BAR_ACTION_WIDTH,  // `Find`           | `Replace`
    FIND_BAR_CONTROL_SIZE,  // `↓`              | `replace ↓`
    FIND_BAR_CONTROL_SIZE,  // `↑`              | `replace ↑`
    FIND_BAR_CONTROL_SIZE,  // replace-mode `⇄` | first half of `All`
    FIND_BAR_CONTROL_SIZE,  // `×`              | second half of `All`
];
const FIND_BAR_ALL_WIDTH: f32 = FIND_BAR_COLUMNS[5] + FIND_BAR_GAP + FIND_BAR_COLUMNS[6];
```

`All` is **one child that is one gap wider than the two columns it covers**. That is what reconciles
the two rows: the replace row has one child *and* one gap fewer than the query row, so its trailing run
has to be wider by exactly one gap for the fields to match. Deriving the width from the template rather
than writing `2 * control + gap` keeps the alignment true if either constant moves.

The general rule: **a shared column template lines up two rows only if the rows' trailing runs are
reconciled explicitly.** A comment claiming "one child per entry" is not a substitute for arithmetic,
which is why the test resolves each row's field width from its own child list.

### 2. The field is `flex_1` and every fixed column is `flex_none`

`flex_1` sets `flex-basis: 0`, so the field is exactly what the fixed columns leave over — the model the
test asserts — and cannot be the cause of a shrink. `flex_none` on the option column, the two text
actions, the four square controls and `All` makes their pixel widths authoritative.

This is the rule the ADR is really about: **a control whose size is a design decision may not be a flex
shrink candidate.** One `w_full()` among them was enough to move every one of them.

### 3. Two control sizes, and the mode toggles are the smaller one

`FIND_BAR_OPTION_SIZE` (20) for `Aa` / `W` / `.*`, `FIND_BAR_CONTROL_SIZE` (28) for the steppers and the
close button. The report's reasoning is a pointer-traffic argument and it is the right one: the steppers
are what the pointer travels to *while searching*, the toggles are set once and left alone.

The option column is one fixed width (`FIND_BAR_OPTIONS_WIDTH = 3 * size + 2 * gap`) even though the two
rows carry different toggles. With the replace row open, row 1 holds `Aa` and `.*` and row 2 holds `W`;
`W` sits at the left of the column, which is directly under `Aa`, exactly as the report asks. A
content-sized column would have put the replace field a few pixels left of the query field.

### 4. The width control is a full-height gutter at the top of the bar

`FIND_BAR_WIDEN_STRIP_WIDTH` (14 logical px) wide, a sibling of the rows rather than a child of the
first one, so its hit target is the whole block's height while it costs the rows only a narrow gutter.
The chevron is inset `FIND_BAR_WIDEN_STRIP_INSET` (4 px) from the top rather than centred, and the two
icons are outward/inward chevron pairs (`find-widen`, `find-narrow`) rather than arrows.

The rule: **a control's hit target and its affordance are separate decisions.** The gutter is the hit
target; the 12 px chevron is the affordance.

### 5. The caret's slot is keyed off focus, not off the blink

The slot is present for as long as the field owns the keyboard, and only its *colour* blinks. Keyed off
`focused` rather than `show_caret` so that an unfocused field still shows its placeholder flush against
the padding, while the blink phase can never move the text.

The rule: **a blink may change a colour and nothing else.** An element whose presence is periodic may
not be an element the layout positions.

### 6. The bar has its own event strip

`FindEvent { message, is_error, expires_at }` lives on `FindState`, is raised by `show_find_event`, and
is expired by `tick()` — the same frame tick that already drives the caret blink. While an event is
live the strip shows the event in its colour (`ERROR` or `TEXT_CHROME`); when it expires the strip falls
back to the match counter on its own, with no dismissal step.

Every find-local message moved to it: the regex error, both "no more matches above/below" notices, both
"replaced · no more matches" notices, and "nothing to replace". The strip is `justify_end`, 12 px tall,
9 pt, `overflow_hidden`.

The rule: **a message belongs to the surface whose state it describes.** A toast over the note being
searched is the wrong surface for a statement about the search, and the bar's own line already had to
exist for the counter.

### 7. A match is an outline, and the outline is outside the glyphs

`HighlightStyle` has no border field, so the match outline cannot be a highlight. It is a `PaintQuad`
painted from a `canvas` sibling placed **after** the text child, built from
`EditorTextLayout::range_row_rects`.

- **One rectangle per visual row.** `match_row_segments(boundaries, len, range)` is the row split, as a
  pure function over the wrap boundaries so it is testable without a shaped layout. The closing row comes
  from `end - 1`, not from `end`: a range that stops exactly on a wrap boundary ends on the row *above*
  it, and asking about `end` would open a row the range never reaches.
- **The row's x is the layout's left edge plus the offset within the row**, never the absolute x of the
  range's first byte — the same convention the Read Aloud band documents.
- **The stroke is dilated by its own width** (`rect.dilate(px(FIND_MATCH_OUTLINE_WIDTH))`). gpui paints a
  border *inside* the quad's bounds and the bounds here are the text's own extent, so an undilated quad
  shaves a pixel off the first and last character of every match.
- **`SEARCH_MATCH_OUTLINE`** is a new theme role, 1.5 px corner radius, 1 px stroke. The active match's
  stroke is `ACTIVE_SEARCH_MATCH_BG` and its fill is the only fill; the set itself has no background.
- **The outlined set is its own decoration field.** `BlockDecorations::find_matches` is separate from
  `search_matches` because the Read Aloud chunk is appended to `search_matches` for the duration of
  playback and would have lost its fill whenever the find bar was open. `find_matches` is also added to
  `editor_block_has_dynamic_decorations`, without which a match-only row takes the cached static path and
  every outline on it vanishes.

The rule: **a decoration that is not a highlight is not a `HighlightStyle`.** Ranges that need geometry
the text run cannot express get their own field and their own paint pass.

### 8. A windowless app reopens its main window through the cold-start path

`main` registers `Application::on_reopen(bootstrap::reopen_main_window)`. The handler refuses to run when
`cx.windows()` is non-empty — the platform promises "no windows", but a second copy of the main window is
the one failure it can cause and the promise belongs to the backend — and otherwise calls
`open_main_window_with(load_settings(), diagnostics_enabled(), false, cx)`, which is the same function
the cold start's no-paths branch calls. The reopened vault therefore gets the same instance lock, scan
and session as a freshly launched one, and in particular re-acquires the `VaultInstanceLock` that closing
the window dropped.

`--diagnostics` is held in a process-level `OnceLock` rather than captured by the closure: the closure is
registered once before any window exists, but the window it recreates is created later and has to give
the same answer the first window did.

The rule: **one function answers "what does the app show when it has no window".** A reopen that
reimplemented window creation would be a second place for the vault lock, the scan and the session to be
set up differently.

## Consequences

- **`FIND_BAR_COLUMNS` is seven entries, not eight, and `FIND_BAR_FIELD_COLUMN` is `1`.** A
  compile-time `const _: () = assert!(FIND_BAR_COLUMNS[FIND_BAR_FIELD_COLUMN] == 0.0);` pins the field
  as the template's flexible column, because nothing else in the render reads that entry and a non-zero
  value there would silently push the trailing controls out of the bar.
- **`BlockDecorations` grows `find_matches`, `PreparedBlock` grows `find_match_ranges` and
  `active_find_match`, and `editor_block_has_dynamic_decorations` grows a parameter.** The
  `BlockDecorations` literals in `editor_block`'s tests each gain a field.
- **One new theme role** (`SearchMatchOutline`), with a palette-only value in both palettes, like
  `ActiveSearchMatchBackground`. The hand-written role list in
  `semantic_roles_have_built_in_light_and_dark_values` gains an entry.
- **`SEARCH_MATCH_BG` keeps its other three users** — the two search-result previews and the Read Aloud
  chunk. It is no longer what the editor paints for the find bar's set.
- **The window-wide notice no longer carries any find message.** `show_notice` remains for the rest of
  the app.
- **`App::on_reopen` is inert on Linux and Windows.** GPUI 0.2.2's Linux and Windows backends store the
  callback and never invoke it — there is no call site in either — so the Dock/taskbar-click path is
  macOS-only in this version of the framework. Registering the handler is still correct and is the
  complete fix available at this layer; a platform-complete fix would need a gpui change. Recorded as a
  known limitation rather than presented as working everywhere.
- **Known limitation.** A match that soft-wraps is drawn as one outline per visual row, not as a single
  merged contour with the internal horizontal edges suppressed. The rows are contiguous, so the pieces
  read as one box, but a very long match on many rows shows its row seams. Merging the contour needs the
  per-row segment list this ADR introduces, so it is a small follow-up rather than a redesign.
