# ADR-0100 — Iteration 80: the find panel is a composition row, three chrome rows become writable, and the tail padding stops lying to the scrollbar

**Status:** accepted

**Supersedes:** ADR-0050 §5, the width model, in one sentence only — quoted here so the replaced
rule cannot be misread: *"`FindState::width: FindBarWidth` is `Standard` (a fixed 560 logical px) or
`Full` (spans the editor between its left inset and the minimap-aware right inset)."* Everything
else ADR-0050 says stands: a query edit highlights without moving the viewport, the steppers stop at
the ends, the column template keeps both rows aligned, a regex replacement expands its captures, and
the active match keeps its own colour role. ADR-0052's grid and outline decisions are likewise
untouched — only where the bar *sits* changes. The counter strip's cross-fade (ADR-0053) survives as
a sibling column of the rows.

Three further decisions here are new rather than superseding: D2 (three chrome rows become
writable preferences, with the font filter exempt by construction), D3 (the spoken band is a theme
role the themes state, and red stays apart from blue in every family), and D4 (the tail padding
shrinks to a value the scrollbar can be honest about).

---

## Context

**1. The find bar hung over the editor instead of composing with it.** The bar was painted in an
overlay layer pinned near the editor's top edge, so it covered prose instead of displacing it, and
its two widths (`Standard`/`Full`) existed to manage exactly that collision — how much prose a
floating bar may cover. A reader who opened Find in a narrow window covered half the note. The
request named the model directly: a Sublime-Text-style bottom panel above the status bar that pushes
the whole content area — sidebars included — up. Once the bar is a composition row there is no
collision left to manage, and the width model is machinery for a problem the placement no longer
has.

**2. Three visibility groups had no switch, or a switch that could not work.** The name filters,
the panel action rows and the status bar were all either unconditionally painted or gated on
preferences that were hard-coded `true` in the resolver's Standard arm — so a Settings row for them
would have been inert. Meanwhile the font-picker filter sits in a different world: it is the only
text field in the Settings window, and a reader who hides every name filter still needs it to find a
font by name.

**3. The spoken band was a constant while the selection was a role.** The painter read
`READ_ALOUD_LINE_BG.rgba()` — yellow in every theme — although `read_aloud.line_background` already
existed as `ThemeColorRole::ReadAloudLineBackground` and nothing consumed it. The same iteration's
theme work added four families, and a role no theme states is a role the themes cannot disagree
about; the red/blue diagnostic underlines the reader asked to keep apart needed the inverse guarantee
— that every family states both roles and keeps them hue-separated.

**4. The tail padding made the scrollbar lie.** `EDITOR_BOTTOM_PADDING` was 140 px — roughly six
body rows — and because the padding is *content* it is part of the scroll extent: the thumb reached
the end of its track while the last line was still a sixth of a screen away. The minimap derives
positions from the same units, so the lie propagated to it too.

**5. The font filter was drawn rather than implemented.** A single label whose text was the query or
the placeholder, a caret appended unconditionally at the end, no selection, no blink, and a key
handler that swallowed every chord. The workspace's four filter fields already solve all of this in
one control.

**6. Enter inside a bullet left the last word uncorrected.** `inserted_text_closes_a_word` treated
the Enter edit — newline plus indent, arriving as one insertion — as a continuation, so the word
before the caret never hit the correction pass. A space closed the word; Enter did not.

**7. The player needed the mouse.** Opening the Read Aloud panel was a pointer-only act.

## Decisions

**D1 — the find surface is a bottom panel composed with the shell, not an overlay over the
editor.** `render_find_panel` returns a `flex_none` composition row that the window's root column
composes between the content row and the status bar:

```rust
let find_panel = self.find.open.then(|| self.render_find_panel(cx));
…
.when_some(find_panel, |root, panel| root.child(panel))
.when_some(status, |root, status| root.child(status))
```

Because it is a sibling of the content row, opening it pushes the note *and both sidebars* up and
closing it gives the space back — there is no coverage to size. With the collision gone, the width
model retires whole: `FindBarWidth` (enum, state field, default, toggle method, test), the four
width constants, the widen/narrow glyphs and their assets, and the minimap-aware right inset. The
rows, options, counter and column template keep their construction (`FIND_BAR_COLUMNS` still aligns
both rows; the test now proves the template against any panel width). The counter is a sibling
column of the rows instead of a floating attachment. The panel `occlude()`s and stops propagation on
press, so it keeps the overlay's input discipline.

**D2 — three chrome rows become writable preferences, and the font filter is exempt by
construction.** `AppSettings` gains `name_filters_visible`, `sidebar_actions_visible` and
`status_bar_visible` (all `true` by default; old settings files fill from the container's
`#[serde(default)]`). The resolver's Standard arm reads them — this is the part that makes the
switches real; leaving them hard-coded would have made the rows decoration. `set_shell_pref` writes
each, both Settings surfaces surface the rows, and `SidebarFilter`/`SidebarActions` are relabelled
("Name filter inputs" / "Panel action rows") to say what they now cover: tree + flat + outline
headings (the outline header falls back to a bare title when hidden), and the sidebar toolbar plus
the right pane's mode switcher. `StatusBar` gates the whole bar and stays separate from
`show_status_bar` (ADR-0054 §3) — the readouts row is a readout row, and its relabelled "Status
readouts" says so.

The font-picker filter is never hideable, and the reason is structural, not a flag: it is not a
`ShellKey`, so no profile, no policy and no row reaches it. The same fact keeps it out of
`FilterTarget` — a variant there would give `index()` a slot past the workspace's per-field arrays
and a match arm in `filter_field()` for a field the workspace never paints. `ALL`'s doc states why
the picker is absent.

**D3 — the spoken band is stated by every theme, and red stays apart from blue in every family.**
The painter reads the theme role; every built-in variant of every family names
`read_aloud.line_background` as a translucent colour in its own palette (one colour, not two: the
band is one visual row resolved from the shaped layout, there is no block-wide highlight, and a
second role would state a distinction the painter does not draw). The loader test asserts the alpha
range per variant. The diagnostic pair the reader asked to keep is pinned the same way:
`error`/`info` stated in every family with the loader test asserting red-leaning and blue-leaning
channels, so a palette that collapses the distinction names itself.

**D4 — the tail padding is one shrunken constant feeding every subsystem.** `EDITOR_BOTTOM_PADDING`
is 56 px: top padding plus one body row, so the caret on the last line sits clear of the bottom edge
at a quarter of what it was. It stays *content* — the authority rule from iteration 61 is unchanged
— and the minimap still converts the same constant through `minimap_bottom_padding_units`, so a
smaller tail cannot desynchronise the two. The honest thumb is the point: the padding exists so the
last line can be lifted off the edge, not so the scrollbar can end early.

**D5 — the font filter is the shared control's geometry, spelled locally.** The field keeps the
same construction as the workspace's four: text painted as two `StyledText` halves split at the
caret, a zero-width caret child between them (`div().w(px(0.0))` — a caret with a width of its own
pushes the text one glyph aside), a painted selection, one blink loop guarded by a flag that retires
when the field or the picker goes, and a key handler that answers the platform chords
(Cmd/Ctrl+A/C/X/V) instead of swallowing every modifier. Pointer interaction — click to place,
double-click word, triple-click all, drag selection driven from the window's mouse handlers — reads
the painted bounds. `close_font_picker` stands the field down with the picker, so focus and blink
cannot outlive their owner.

**D6 — what closes a word is the break at the front of the Enter edit.** Enter arrives as one
insertion (newline plus indent), so `inserted_text_closes_a_word` accepts a leading line break and
treats the indent unit as separators; the word before the caret reaches the correction pass exactly
as it does before a space. A bullet's marker is irrelevant to the rule — the break closes, whatever
follows it.

**D7 — the player answers a toggle chord.** `ToggleReadAloudPanel` is bound to Cmd+Alt+P (and
Ctrl+Alt+P elsewhere); the handler is a toggle — the same chord that opens the panel minimises it —
so the keyboard alone can put the player away again.

**D8 — a pending rename labels the row the way the committed row will.** `PendingRenamePreview`
already carried `stem`; `row_label` returns it for Markdown rows in the tree and the flat list, so
the committed `note` is never preceded by one or two frames of `note.md`.

## Consequences

* Opening Find costs layout: the note reflows to the shorter column every time the panel opens and
  closes. That is the requested behaviour, and the panel is `flex_none` precisely so it takes only
  its own height.
* A reader who turns the status bar off gets the find panel directly above the window's bottom edge
  — the composition order (`panel` before `status`) is what makes both cases fall out of the same
  code.
* Hiding the name filters does not hide the filter *marks* the matched rows wear; the row is about
  the inputs, not the results.
* The band colour now varies by theme, and the contrast the reader relies on is the loader's
  diagnostics' job: a translucent band that a family states too opaquely fails the alpha assertion
  by name.
* The width-model retirement deletes two icons and their assets; guards that pinned them are
  deleted with them — a guard whose subject is removed is not weakened.
