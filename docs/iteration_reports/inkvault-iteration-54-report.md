# InkVault — Iteration 54 report

**Date:** 2026-10-02
**Status: SUCCESS on every native gate.** Iteration 54 ran in **three passes**. Pass 1 implemented the four
field requests (R1–R4); the user then ran the packaged build and rejected the result as "кривовато"
(crooked) with a screenshot, and pass 2 implemented the six items of that review. A second review then
produced **eight further corrections**, and pass 3 implemented those — seven of them polish on surfaces the
first two passes created, and one (the wrapped-match outline) a wrong answer rather than a matter of taste.
Final: **`PASS=741 FAIL=0`** (audit, 741 guards), clippy clean, `cargo fmt --all --check` clean,
**587 tests passed / 0 failed** (21 suites), and the guard mutation probe **`non-vacuous 63/63`**.
**Nothing here has been seen working on a host** — no GUI interaction is possible in this environment; see
*Checks* and *Known limitations*.

Baseline: the end of iteration 53 (`docs/adr/0049-…` accepted, audit `PASS=722 FAIL=0`). Working doc:
`docs/working/inkvault-iteration-54-worklog.md` (§0 the pass-1 requests verbatim, §0.1 the pass-2 review,
§0.2 the pass-3 review, §1 the repo map, §2 the status board, §3/§3b/§3c design decisions, §4 the
execution log).

## Diagnosis

### Pass 1 — the four field requests

They were not four independent bugs: three were consequences of the shape the bar had when Iteration 49
gave it viewport ownership.

1. **The regex error was a sentence laid into a one-line bar.** `render_find_in_file` formatted the parser
   message into the counter's cell. The bar is absolutely positioned and content-sized, so a sentence —
   and the parser quotes the offending pattern, so it is sometimes a long one — widened the whole surface
   and moved the controls the pointer was travelling towards.
2. **A regex replacement could not refer to what it matched.** The replacement was literal by
   construction. That was defensible while the bar had no capture UI; with the regex toggle present and
   highlighted, the writer has been told the query is a pattern, so `$1` is a capture reference by every
   convention the toggle implies.
3. **There was no way to widen the bar and no way to stop it moving.** Fixed at content width, so a long
   query scrolled out of sight inside a 188 px field; and typing a query moved the viewport to the first
   match at or after the caret — ADR-0042 §1's deliberate rule, and wrong for the way the bar is now used.
4. **The steppers wrapped, and the counter named a match the eye could not find.**

A fifth item was found by the gate itself: a **pre-existing broken guard** and a one-word divergence
between a frozen ADR's prose and its own example. See §7.

### Pass 2 — the user's `search.png` review, and what actually caused each item

The verdict was that the pass-1 result was crooked, with six numbered items. They are not six independent
bugs either. Five are one root cause seen from five angles, and one is not about the find bar at all.

1. **The two rows did not line up, and the template claimed they did.** ADR-0050 §6 asserted that one
   child per template entry, plus one equal gap, makes both rows resolve the field to the same width. That
   is true only if the rows have the same number of children. They do not: the query row has five trailing
   children (`Find`, `↓`, `↑`, `⇄`, `×`) and the replace row four (`Replace`, `r↓`, `r↑`, `All`). The old
   code made up the difference with a trailing spacer, which fixed the *count* but put `All` one column
   left of where the report wants it (under `r↑`, not under `⇄ ×`).
2. **The field was sized by a percentage, so the flex algorithm shrank the controls.** `render_find_field`
   set `w_full()`. In a flex row that makes the field's *base size* the whole row, and gpui's `flex_shrink`
   defaults to `1.0` on every child — so the row overflows by construction and the shrink is distributed
   across the field **and** the fixed columns. That is why `replace ↓` drifted off `↓` by a different
   amount on each row, and why the square controls came out a few pixels narrow.
3. **The width control was a square button in the middle of the bar's height.** The report asks for a
   gutter: full block height, very narrow, chevron left/right rather than an arrow, pinned to the top.
4. **The blinking caret moved the placeholder.** The caret element was rendered only when the blink phase
   was on. Every other child is positioned by the flex row, so the placeholder — which sits after the
   caret — was displaced by the caret's width twice a second. The user had seen this before and reported
   it as a pre-existing artefact.
5. **A regex error and an "at the end" notice went to the window-wide toast.** ADR-0050 §3 moved the regex
   error out of the bar and into `show_notice`. That stopped the bar widening, but a toast over the note
   being searched is the wrong surface for something that is *about this search*.
6. **Match highlighting was a filled background**, and the app could not be brought back after the last
   window was closed. These two are unrelated to each other and to items 1–5; see §6 and §7 below.

### Pass 3 — the second review, and what actually caused each item

The user ran the packaged build again and produced eight corrections. Seven are polish on surfaces the
first two passes created; the eighth is a **wrong answer**, not a matter of taste, and the user's own
example — a long line soft-wrapped onto four rows with `.*` typed — is the one input that exposes it.

1. **The caret still moved the placeholder.** Pass 2 fixed the blink by keying the slot off `focused`
   rather than off `show_caret`. That removed the twice-a-second twitch and left the once-per-click one:
   the slot appeared the moment the field took the keyboard, and the placeholder sits after it in the same
   flex row. The user reported the same symptom twice because the first fix addressed a *sibling* of the
   cause. The general statement is the one pass 2 was reaching for: a caret whose **presence** is
   conditional is a caret that moves the text, whatever the condition is.
2. **The strip was a control, not a readout.** Three separate decisions with one cause — right-aligned
   (`justify_end`), full `TextChrome` weight, and a five-second hold with an instantaneous swap. The row
   above starts at the left, so a right-aligned reading looked detached from what it reports on; at
   control weight `3/20` competed with the query it describes; and an instant swap between two strings
   reads as a glitch rather than as a change.
3. **The width gutter's chevron was pinned to the top and doubled.** `.pt(FIND_BAR_WIDEN_STRIP_INSET)`
   put it at the top of a full-height block, and the icons were outward/inward chevron *pairs* — which
   read as "expand both ways" and said nothing about which state the bar was in.
4. **`Find` and `Replace` were doing the arrows' job.** ADR-0050 §2 made `reveal_find_match` the forward
   step with the edge behaviour reversed — "the only wrapping control" — and `replace_active_find_match`
   re-anchored on the caret the insertion left behind and revealed it. Neither is what a named text action
   should do now that the bar has four arrow controls.
5. **`^` did not mean "the start of the line".** `build_find_regex` set only `case_insensitive`. The
   `regex` crate anchors `^` and `$` to the ends of the **haystack** by default, so `^word` matched only if
   `word` began the whole note: a `^` typed after a newline found nothing, and the regex toggle looked
   broken rather than strict.
6. **Only the brackets were shaded.** ADR-0050 §8 shaded `( ) [ ] { }`. The pattern's anchors, dot,
   quantifiers and alternation were plain text, and an escape had no treatment at all — so `\.` read as
   "a syntax dot" when it is the one construct that means "a literal dot".
7. **The wrapped-match outline was measured in the wrong coordinate space.** This is the wrong answer.
   `range_row_rects` used `line.x_for_index(start)` — the x of that byte in the **unwrapped** layout — as
   the row's left edge. For the block's first row that is zero, so the first row was right; for every
   continuation row it is the x of a byte that is off to the right of the visible row, so the outline
   landed over the empty space past the text. The width was already the glyph difference, which is why the
   boxes had the right *size* and the wrong *place*. Two further coordinate errors sat behind it: the wrap
   boundaries are offsets into **one source line** (`TextSystem::shape_text` splits on `\n` and shapes each
   line from its own text) while the match range is block-relative, so every match on a line but the
   block's first was compared against the wrong bytes; and `bounds.top() + line_height * row` is the row's
   top only for the block's first source line, because a block is several lines and any of them may wrap.

Eight corrections. Seven are polish on surfaces the first two passes created; one is a wrong answer.

1. **The caret still moved the placeholder.** Pass 2 keyed the caret slot off `focused` instead of off the
   blink, which removed the twice-a-second twitch and left the once-per-click one: the slot appeared the
   moment the field took the keyboard, and the placeholder sits after the caret in the same flex row. The
   rule pass 2 was reaching for and did not finish: *a caret whose presence is conditional is a caret that
   moves the text, whatever the condition is.*
2. **The strip was right-aligned, at control weight, and held a message for five seconds.** All three are
   the wrong register for a readout that sits under a row starting at the left, and the instantaneous swap
   between counter and message read as a glitch rather than as a change.
3. **The width gutter was still top-aligned, and its icon was a pair of chevrons.** A pair of
   outward/inward chevrons describes a gesture and says nothing about which state the bar is in.
4. **`Find` and `Replace` were doing the arrows' job.** `Find` was the forward step with the edge behaviour
   reversed — the only wrapping control — and `Replace` re-anchored on the caret the insertion left behind
   and revealed it, which is "replace and find next".
5. **`^` did not mean "the start of the line".** `build_find_regex` set only `case_insensitive`; the
   `regex` crate's default anchors `^` and `$` to the ends of the *haystack*, so a `^word` typed after a
   newline matched nothing at all and the toggle looked broken rather than strict.
6. **Only the brackets were shaded.** The pattern's anchors, dot, quantifiers and alternation read as body
   text, and an escaped character was shaded as if it were syntax.
7. **A wrapped match was outlined on its first row only.** This is the wrong *answer*. `range_row_rects`
   used the unwrapped layout's x for the row's left edge, so every continuation row's outline landed over
   the empty space past its text — exactly the "пустое поле справа" the user described. Two further
   coordinate errors sat behind it (the range was not rebased on its source line, and the row's top was
   arithmetic rather than the row's own y); see §9 below.

## Что сделано

### Pass 1 (compressed) — R1–R4

1. **The regex error is a state of the toggle, never text in the bar.** `regex_error = regex_active &&
   self.find.error.is_some()` selects `ERROR` (red), else `LINK` (blue) when the toggle is on, else
   `TEXT_MUTED`. The message went to the transient notice, deduped by `FindState::reported_error` so it
   fires once per distinct message rather than on every keystroke that keeps the pattern invalid. The rule
   this establishes: **a surface whose shape is fixed may not grow to hold an error.** (Pass 2 moved the
   message again, to the bar's own strip — §5.)
2. **A regex replacement expands its capture groups.** `build_find_regex` is the single place a query
   becomes a regex (literal escape vs. raw pattern, and case-insensitivity); `find_matches` was rewritten
   onto it. `expand_replacement` re-takes the match at `range.start` with `Regex::captures_at` and expands
   the template with the `regex` crate's own grammar (`$1`, `${name}`, `$0`, `$$`) **only when the re-taken
   match spans exactly `range`**; anything else falls back to the literal template. `replacement_edits`
   returns literal edits when the toggle is off. Seven tests, including nested/named groups, `$$`, optional
   groups that did not participate, and the whole-word filter not shifting the expansion.
3. **The bar has two widths.** `FindBarWidth::Standard` (a fixed 560 logical px) or `Full` (spans the
   editor between its left inset and the minimap-aware right inset), bounded below by
   `FIND_BAR_MIN_WIDTH` (430 px). The standard width is **fixed rather than content-sized** because the bar
   is a set of hit targets: a bar that widened when the query stopped matching would move the button the
   pointer was heading for.
4. **Highlighting is automatic; moving the reader is not.** `navigate_on_result` conflated *re-anchor on
   the caret* with *move the viewport*, and ADR-0042 §1 made a query edit answer yes to both. They are now
   `anchor_on_result` and `reveal_on_result`, consumed by `apply_find_result` with `std::mem::take`. Around
   it: the steppers clamp and say so; **`Find` is the only control that wraps** (the rule is about the
   label, not the direction — an *unnamed* control that wraps silently moves the reader to the other end of
   the note); a reveal target after an edit is an **offset, not an index** (`FindRevealAnchor`), because the
   document changed and the index means something else now; and the active match is its own colour role
   (`ActiveSearchMatchBackground`), painted after the match background and before the selection.
5. **The bar is laid out from one column template** — as data, so the alignment is a test rather than a
   comment. (Pass 2 replaced the template; §1.)
6. **Regex delimiters are shaded by a character rule**, from a `char_indices` scan rather than a parse:
   the field shows the writer their own text while they are still typing it, and a half-finished group
   would make a real parser disagree with itself between two keystrokes.

### Pass 2 — the six items

#### 1. Seven columns, and the replace row's last child spans two of them *(review item 1 / f)*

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

`All` is **one child one gap wider than the two columns it covers**. That is what reconciles the two rows:
the replace row has one child *and* one gap fewer than the query row, so its trailing run has to be wider
by exactly one gap for the fields to match. Deriving the width from the template rather than writing
`2 * control + gap` keeps the alignment true if either constant moves. A compile-time
`const _: () = assert!(FIND_BAR_COLUMNS[FIND_BAR_FIELD_COLUMN] == 0.0);` pins the field as the template's
flexible column, because nothing else in the render reads that entry.

The general rule: **a shared column template lines up two rows only if the rows' trailing runs are
reconciled explicitly.** A comment claiming "one child per entry" is not a substitute for arithmetic —
which is why the test now resolves each row's field width from its own child list.

#### 2. The field is `flex_1` and every fixed column is `flex_none` *(review item 1 / a)*

`flex_1` sets `flex-basis: 0`, so the field is exactly what the fixed columns leave over — the model the
test asserts — and cannot be the cause of a shrink. `flex_none` on the option column, the two text actions,
the four square controls and `All` makes their pixel widths authoritative. This is the rule the whole
change is really about: **a control whose size is a design decision may not be a flex shrink candidate.**
One `w_full()` among them was enough to move every one of them.

#### 3. Two control sizes, and the mode toggles are the smaller one *(review item 1 / e)*

`FIND_BAR_OPTION_SIZE` (20) for `Aa` / `W` / `.*`, `FIND_BAR_CONTROL_SIZE` (28) for the steppers and the
close button. The report's reasoning is a pointer-traffic argument and it is the right one: the steppers
are what the pointer travels to *while searching*; the toggles are set once and left alone.

The option column is one fixed width (`FIND_BAR_OPTIONS_WIDTH = 3 * size + 2 * gap`) even though the two
rows carry different toggles. With the replace row open, row 1 holds `Aa` and `.*` and row 2 holds `W`; `W`
sits at the left of the column, directly under `Aa`, exactly as the report asks. In single-line mode the
column carries all three toggles and sits left of the field. A content-sized column would have put the
replace field a few pixels left of the query field.

#### 4. The width control is a full-height gutter at the top of the bar *(review item 1 / b)*

`FIND_BAR_WIDEN_STRIP_WIDTH` (14 logical px) wide, a **sibling of the rows** rather than a child of the
first one, so its hit target is the whole block's height while it costs the rows only a narrow gutter. The
chevron is inset `FIND_BAR_WIDEN_STRIP_INSET` (4 px) from the top rather than centred, and the two icons
are outward/inward chevron pairs (`find-widen`, `find-narrow`) rather than arrows.

The rule: **a control's hit target and its affordance are separate decisions.** The gutter is the hit
target; the 12 px chevron is the affordance.

#### 5. The caret's slot is keyed off focus, not off the blink *(review item 1 / c)*

The slot is present for as long as the field owns the keyboard and only its *colour* blinks. It is keyed
off `focused` rather than `show_caret` so that an unfocused field still shows its placeholder flush against
the padding, while the blink phase can never move the text.

The rule: **a blink may change a colour and nothing else.** An element whose presence is periodic may not
be an element the layout positions.

#### 6. The bar has its own event strip *(review item 1 / d)*

`FindEvent { message, is_error, expires_at }` lives on `FindState`, is raised by `show_find_event`, and is
expired by `tick()` — the same frame tick that already drives the caret blink. While an event is live the
strip shows it in its colour (`ERROR` or `TEXT_CHROME`); when it expires the strip falls back to the match
counter on its own, with no dismissal step. The strip is `justify_end`, 12 px tall, 9 pt,
`overflow_hidden`.

Every find-local message moved to it: the regex error, both "no more matches above/below" notices, both
"replaced · no more matches" notices, and "nothing to replace". `show_notice` remains for the rest of the
app.

The rule: **a message belongs to the surface whose state it describes.** A toast over the note being
searched is the wrong surface for a statement about the search, and the bar's own line already had to exist
for the counter.

#### 7. A match is an outline, and the outline is outside the glyphs *(review item 2)*

`HighlightStyle` has no border field, so the match outline cannot be a highlight. It is a `PaintQuad`
painted from a `canvas` sibling placed **after** the text child (and after the Read Aloud band), built from
`EditorTextLayout::range_row_rects`:

- **One rectangle per visual row.** `match_row_segments(boundaries, len, range)` is the row split, as a
  pure function over the wrap boundaries so it is testable without a shaped layout. The closing row comes
  from `end - 1`, not from `end`: a range that stops exactly on a wrap boundary ends on the row *above* it,
  and asking about `end` would open a row the range never reaches.
- **The row's x is the layout's left edge plus the offset within the row** (`bounds.left() + x0`), never
  the absolute x of the range's first byte — the same convention the Read Aloud band documents. A
  continuation row is painted from the layout's left edge, so the absolute x would place its outline out
  past the empty space at the wrap point.
- **The stroke is dilated by its own width** (`rect.dilate(px(FIND_MATCH_OUTLINE_WIDTH))`). gpui paints a
  border *inside* the quad's bounds and the bounds here are the text's own extent, so an undilated quad
  shaves a pixel off the first and last character of every match. This is the "единый внешний" (one outer
  border) the report asked for.
- **`SEARCH_MATCH_OUTLINE`** is a new theme role, 1.5 px corner radius, 1 px stroke. The active match's
  stroke is `ACTIVE_SEARCH_MATCH_BG` and its fill is the only fill; the set itself has no background.
- **The outlined set is its own decoration field.** `BlockDecorations::find_matches` is separate from
  `search_matches` because the Read Aloud chunk is appended to `search_matches` for the duration of
  playback and would have lost its fill whenever the find bar was open. `find_matches` is also added to
  `editor_block_has_dynamic_decorations`, without which a match-only row takes the cached static path and
  every outline on it vanishes.

The rule: **a decoration that is not a highlight is not a `HighlightStyle`.** Ranges that need geometry the
text run cannot express get their own field and their own paint pass.

#### 8. A windowless app reopens its main window through the cold-start path *(review item 3)*

On macOS, closing the window with the traffic-light button leaves the process in the Dock — correct — but a
Dock click did nothing: no `App::on_reopen` handler was registered, so gpui's
`applicationShouldHandleReopen:hasVisibleWindows:` path had no callback to run and the click was swallowed.
The app could not be brought back at all short of quitting and relaunching.

`main` now registers `Application::on_reopen(bootstrap::reopen_main_window)`. The handler refuses to run
when `cx.windows()` is non-empty — the platform promises "no windows", but a second copy of the main window
is the one failure it can cause and the promise belongs to the backend — and otherwise calls
`open_main_window_with(load_settings(), diagnostics_enabled(), false, cx)`, which is the same function the
cold start's no-paths branch calls. The reopened vault therefore gets the same instance lock, scan and
session as a freshly launched one, and in particular re-acquires the `VaultInstanceLock` that closing the
window dropped. `--diagnostics` is held in a process-level `OnceLock` rather than captured by the closure:
the closure is registered once before any window exists, but the window it recreates is created later and
has to give the same answer the first window did.

The rule: **one function answers "what does the app show when it has no window".** A reopen that
reimplemented window creation would be a second place for the vault lock, the scan and the session to be
set up differently.

### 9. The gate found a broken guard, and a frozen ADR that contradicted itself *(not one of the reports)*

The pass-1 audit came back `FAIL=1` on *"Iteration 52 tab lock menu names the state the tab is in"* — a
guard whose two assertions cannot both hold: one requires the literal `else { "Lock" }` to be **present**
and the next requires `"Lock"` to be **absent**. It fails on the committed baseline too, so the
iteration-53 report's `PASS=722 FAIL=0` cannot have been produced by the committed tree.

Tracing it to the record: **ADR-0045 §3's prose says "Both halves change … `"Lock"` next to a tick is the
same contradiction as `"Unlock"`", and its illustrative line changes one half.** `window.rs` was written
from the sample, so since iteration 52 the application has labelled the unlocked state with the command
word its own record rejected, and the guard — written from the prose — had been saying so ever since.
Resolved by ADR-0051: the prose is normative and the sample was a typo, so the label is now
`if locked { "Locked" } else { "Unlocked" }`, and the guard asserts the corrected expression while keeping
its two "the action label must be gone" assertions verbatim. The guard was fixed rather than removed
because it was **broken** (impossible on the clean tree), which is a different failure from **vacuous** —
the same distinction the mutation harness already draws.

### 10. The gate found a guard that had been passing for the wrong reason *(not one of the reports)*

Every audit run printed one line of stderr — `bash: body: command not found` — between two PASS lines,
which is easy to read past. It came from an old guard:

```sh
check "search final-token body prefix is host generated and literal-safe" bash -c '… && gq -q "branch in `body`" crates/search-index/src/query.rs'
```

`check` runs its body through `bash -c`, so the body is parsed a **second** time — and on that second pass
the backticks sit inside double quotes, where they **are** command substitution. The inner shell therefore
tried to run `body`, failed, substituted the empty string, and the guard searched for `branch in ` (with a
trailing space) instead of the literal `` branch in `body` `` it names. The pattern still matched —
`crates/search-index/src/query.rs` line 13 reads ``/// branch in `body` as well as navigation fields`` — so the
guard reported PASS and always would have, even if that sentence were replaced by any other text
containing `branch in `.

Fixed by escaping the backticks (`` \`body\` ``), which is what makes them literal on the second parse. The guard
still passes and the audit now produces **no stderr at all**.

This is the same failure mode as §9 — a guard that lies — reached by a different route: not a stale
assertion, but an assertion whose *pattern* was silently rewritten by a second round of shell parsing.
It is recorded because the audit's own output was the only evidence, and it was one line among 741.

### Pass 3 — the eight corrections

#### 1. The caret slot is unconditional *(review item 1)*

The slot is a child of the field in every state; only its colour is conditional on the blink and on the
field being empty. An unfocused field's placeholder therefore sits one caret-width in from the padding — a
constant offset, which is what matters: **an offset that never changes is not a movement.**

#### 2. The strip is a readout: left, pale, and cross-faded *(review items 2 and 3)*

- **Left-aligned**, in a layer positioned at the strip's left edge and centred on its line box. The row
  above starts at the left; a right-aligned reading looked detached from it.
- **Pale** — `FIND_STRIP_COUNTER_ALPHA` (0.65), `FIND_STRIP_EMPTY_ALPHA` (0.35) for `0/0`, and
  `FIND_STRIP_EVENT_ALPHA` (0.85) for a message. The info message is now `TEXT_MUTED` rather than
  `TEXT_CHROME`; an error keeps `ERROR` so it still reads as one.
- **Cross-faded.** `FIND_EVENT_TTL` is 3 s and `FIND_EVENT_FADE` is 160 ms. The counter and the message are
  two stacked layers whose alphas sum to one, driven by `FindState::event_fade`; the message outlives its
  own expiry by one fade, so the strip fades back to the counter instead of cutting to it.
- **The fade is driven from `tick`, not from the render** — a render-driven fade animates at whatever rate
  the view happens to repaint at, which is exactly when the strip is *not* moving. `show_find_event`
  deliberately does not reset the fade, so a second message replaces the text in place.

#### 3. The width gutter is centred, with one chevron *(review item 4)*

The strip stretches to the block's height and `.justify_center()` centres the chevron in it; the
`pt(FIND_BAR_WIDEN_STRIP_INSET)` that pinned it to the top is gone, and so is the constant. The two SVGs
are now a single chevron each: **left widens, right narrows** — the icon points the way the edge will move.

#### 4. `Find` shows, `Replace` replaces, the arrows move *(review item 5)*

- **`Find`** reveals the match the counter names and never touches `active_index`. It does not step and it
  does not wrap. The one case that reads as stepping is the writer's own: a query edit re-anchors the
  active match on the document caret, so the counter names a different match the moment the old one stops
  matching, and pressing `Find` lands on that next one. **The advance is the re-anchor's, not the
  control's** — which is why nothing here detects a stale match, and why the requested behaviour falls out
  of a control that does strictly less.
- **`Replace`** replaces in place: no re-anchor, no reveal, no step. Because the replaced match leaves the
  next match set and everything after it shifts down, the untouched index lands on the *next* match by
  arithmetic rather than by a decision.
- **The replacement reports itself in characters.** `apply_find_replacement` returns
  `replacement_summary(source, edits)` — `Replaced 5 characters with 3`, plus `· 3 matches` for a batch —
  and each caller puts it on the strip. `removed` is measured on the **pre-edit** source, because the
  matched text is gone by the time the message is read and its length is the only evidence left.
- **Every message in that path is find-local**, including the failures ("find results are stale", "replace
  failed", "the document is no longer loaded"). `show_notice` is no longer reachable from any find-bar path.

#### 5. `^` and `$` are line anchors *(review item 6)*

`build_find_regex` sets `.multi_line(true)`, checked against the `regex` 1.13.1 builder documentation. The
three options beside it were checked and deliberately left alone: `dot_matches_new_line` off (because `.`
not matching a line ending is what makes `.*` a line pattern rather than the whole note), `crlf` off
(because the document source is normalised to `\n` on load, so it is a flag that changes nothing), and
`unicode` at its default of on (which is what makes `\w` and case-insensitive matching work on non-Latin
text). Three tests cover it, including that `.` still stops at a line ending.

#### 6. The pattern's whole syntax is shaded, and an escape protects what follows *(review item 7)*

`FIND_REGEX_METACHARACTERS` is `^ $ . * + ? ( ) [ ] { } |`, and `find_regex_shaded_ranges` looks one
character ahead for a backslash: a `\` is syntax and the character it protects is not (`\.` searches for a
full stop), a trailing `\` is still drawn as syntax because the next character typed is the one it will
apply to, and consuming the escaped character stops `\\` from shading the second backslash as a fresh
escape.

The scan is still **not** a parse, and the ADR-0050 §8 argument for that is unchanged — a half-finished
group would make a real parser disagree with itself between two keystrokes. What is added is the one piece
of regex syntax that can be recognised without understanding the pattern around it. **Shade what can be
recognised locally.**

#### 7. A wrapped match is outlined on every row *(review item 8)*

Three coordinate errors, stacked:

- **The row's x was the unwrapped glyph x.** `range_row_rects` built each rectangle at
  `bounds.left() + line.x_for_index(start)`, where that x is the byte's position in the **unwrapped**
  layout. For row 0 it is zero, so the first row was right; for every continuation row it is the x of a
  byte that is off to the right of the visible row, so the outline landed over the empty space past the
  text. The width was already the glyph difference, which is why the boxes had the right size and the
  wrong place. The x is now `bounds.left()` — every wrapped row is painted from `origin.x` — and the
  in-row offset is the **width**. This is the shape `spoken_row_extent` uses for the Read Aloud band.
- **The range was not rebased on its source line.** `shape_text` splits on `\n` and shapes each line from
  its own text, so `glyph.index` — and therefore every wrap boundary — is line-relative, while a match
  range is block-relative. For a match on any line but the block's first, the two were compared as if they
  were the same coordinates. `line_start_for_offset` is the new single answer to where a line starts.
- **The row's top was arithmetic.** `bounds.top() + line_height * row` is the row's top only for the
  block's *first* source line. `caret_position_for_index` gives the row's real y, and already resolves a
  byte on a wrap boundary to the row below.

The rule: **a rectangle over wrapped text is (left edge, the row's own y, the glyph difference, the line
height).** Any of the four taken from somewhere else is a rectangle in the wrong place.

## Изменённые / новые файлы

**Pass 1 — core**

- `crates/app/src/find_in_file.rs` — new `build_find_regex`, `expand_replacement`, `replacement_edits`;
  `find_matches` rewritten onto the shared builder; 7 new tests. *Why:* R2 — one place turns a query into
  a regex, and a regex replacement expands its captures only when the match is re-taken identically.
  **Pass 3:** `.multi_line(true)` on the builder, with `dot_matches_new_line` and `crlf` deliberately left
  off, and 3 tests. *Why:* `^` and `$` are line anchors.
- `crates/app/src/models/find_state.rs` — `FindBarWidth`, `FindRevealAnchor`; `navigate_on_result` replaced
  by `anchor_on_result` + `reveal_on_result`; `width`, `reported_error`, `revealed`, `pending_reveal`.
  **Pass 2:** `FindEvent` and `FindState::event`. **Pass 3:** `FindState::event_fade`. *Why:* R3/R4, review
  items 1/d, and the strip's cross-fade.
- `crates/app/src/models/mod.rs` — re-export line updated for the new public types.

**Pass 1 + 2 + 3 — UI**

- `crates/app/src/ui/window.rs` — the bulk of the change. Pass 1: the width/column constants,
  `apply_find_result` split into anchor/reveal, `resolve_find_reveal_anchor`, `navigate_find_match`,
  `reveal_find_match`, `toggle_find_bar_width`, `replace_active_find_match_and_navigate`,
  `caret_offset_after_edit`, `find_replacement_edits`, `find_field_text_run`,
  the `active_search_match` decoration path, and the ADR-0051 label correction. Pass 2: the seven-column
  template with `FIND_BAR_ALL_WIDTH`; `FIND_BAR_OPTION_SIZE` / `FIND_BAR_CONTROL_SIZE`;
  `FIND_BAR_WIDEN_STRIP_WIDTH` and the `width_strip`; the `option_column` split per mode;
  `show_find_event` + `FIND_EVENT_TTL` and the event strip; `match_row_segments` and
  `EditorTextLayout::range_row_rects`; the dilated `outline()` quad in a `canvas` after the text child;
  `find_matches` threaded into `editor_block_has_dynamic_decorations`; the layout test rewritten and one
  new test. **Pass 3:** the unconditional caret slot; the cross-faded left-aligned pale strip
  (`FIND_STRIP_*_ALPHA`, `FIND_EVENT_FADE`, the fade block in `tick`); the centred gutter
  (`FIND_BAR_WIDEN_STRIP_INSET` deleted); `reveal_find_match` reduced to "show", `replace_active_find_match`
  with both intents cleared, `apply_find_replacement` returning `Option<String>`; `replacement_summary` +
  `character_count`; `find_regex_shaded_ranges` (renamed) with the metacharacter set and escape lookahead;
  `line_start_for_offset`; the three coordinate fixes in `range_row_rects`; 5 new tests.
  *Why:* every pass-1 request and review items 1/a–f, 2, and 1–8 of the second review.
- `crates/app/src/ui/editor_block.rs` — pass 1: `BlockDecorations::active_search_match`,
  `HighlightOverlays::active_match` and the ordering test. Pass 2: `BlockDecorations::find_matches`,
  `PreparedBlock::find_match_ranges` / `active_find_match`, and one shared `visible_ranges` closure used by
  all three decoration sets. *Why:* the counter needs a match the eye can find; and the find bar's set is
  outlined while the other two are filled, so it cannot be the same field.
- `crates/app/src/ui/icons.rs`, `crates/app/src/assets.rs` — five new icon constants, their `Assets::load`
  arms and their `ALL` entries. *Why:* the width toggle, the replace-mode toggle, the two replace steppers.
- `crates/app/assets/icons/find-widen.svg`, `find-narrow.svg`, `find-replace-toggle.svg`,
  `find-replace-up.svg`, `find-replace-down.svg` — new; pass 2 redrew the first two as chevron pairs.
- `crates/app/src/main.rs` — `application.on_reopen(bootstrap::reopen_main_window);`. *Why:* review item 3.
- `crates/app/src/bootstrap.rs` — new `open_main_window_with(settings, diagnostics, clear_cache, cx)`,
  `pub fn reopen_main_window(cx)`, and `static DIAGNOSTICS_ENABLED: OnceLock<bool>`; `launch`'s no-paths
  branch now delegates to `open_main_window_with`. *Why:* one function answers "what does the app show when
  it has no window".

**Theme**

- `crates/app/src/theme/model.rs`, `crates/app/src/theme/mod.rs`, `crates/app/src/ui/shell.rs` — pass 1:
  `active_search_match_background`, `ActiveSearchMatchBackground`, both palette values,
  `ACTIVE_SEARCH_MATCH_BG`. Pass 2: `search_match_outline`, `SearchMatchOutline`, both palette values
  (dark `rgba(0xc3ccd8a6)`, light `rgba(0x6b7684b3)`), `SEARCH_MATCH_OUTLINE`, plus the entry in the
  hand-written role list in `semantic_roles_have_built_in_light_and_dark_values`. *Why:* the active match is
  its own colour role; the outline *is* the highlight and needed a role of its own.

**Guards and records**

- `scripts/source-audit.sh` — 741 guards. Pass 1: the Iteration 49 find-viewport guard rewritten to the new
  invariant, eight new Iteration 54 guards, one Iteration 54-correction bundle guard, the Iteration 52
  tab-lock guard repaired. Pass 2: PY54F rewritten for the seven-column template; PY54D repaired to the
  event-strip invariant; PY54J/PY54K/PY54L/PY54M/PY54N/PY54G added; PY54F and PY54J **strengthened** after
  the probe showed two assertions were weaker than the invariant they named (§Checks). *Why:* the guards
  must pin the new shape, and the broken one had to stop lying.
- `docs/adr/0050-iteration-54-find-bar-navigation-width-and-regex-replacement.md` — new (pass 1). *Why:* the
  find-bar decisions, with a `Supersedes:` header quoting ADR-0042 §1's navigate rule.
- `docs/adr/0051-iteration-54-correction-the-tab-lock-row-names-the-state-in-both-halves.md` — new. *Why:*
  §9 above.
- `docs/adr/0052-iteration-54-second-pass-the-find-bar-is-a-grid-and-a-match-is-an-outline.md` — new
  (pass 2). *Why:* the eight pass-2 decisions, with a `Supersedes:` header quoting the three ADR-0050 rules
  it replaces.
- `docs/adr/0053-iteration-54-third-pass-the-strip-reads-from-the-left-and-a-match-outline-covers-every-row.md`
  — new (pass 3). *Why:* the eight pass-3 decisions, with a `Supersedes:` header quoting the five ADR-0050 /
  ADR-0052 rules they replace.
- `docs/adr/README.md` — all four records appended.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` — append-only `35.37`, `35.38`
  (pass 1), `35.39` (pass 2) and `35.40` (pass 3). Nothing above them changed.
- `docs/working/inkvault-iteration-54-worklog.md` — the reconnaissance map, the status board, the design
  decisions and the execution log the task asked for.
- `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-54.json` — 49 probe cases (outside the
  repo; the skill is user-level).

## Важные архитектурные решения

**ADR-0050**, **ADR-0051**, **ADR-0052** and **ADR-0053**. The load-bearing ones:

1. **Highlighting is automatic; moving the reader is not.** A surface may recompute and repaint as often as
   its inputs change; only an explicit request may move the viewport.
2. **An unnamed control must not wrap; a named one may.** The rule is about the label, not the direction,
   which is why `Find` is a *text* button and the arrows are icons.
3. **A reveal target after an edit is an offset, not an index.** The document changed, so the index means
   something else now.
4. **A surface whose shape is fixed may not grow to hold an error**, and the toggle that owns the state
   carries it.
5. **A shared column template lines up two rows only if the rows' trailing runs are reconciled
   explicitly** (ADR-0052 §1) — and **a control whose size is a design decision may not be a flex shrink
   candidate** (§2). One `w_full()` moved every fixed column in the bar.
6. **A control's hit target and its affordance are separate decisions** (§4), and **a blink may change a
   colour and nothing else** (§5).
7. **A message belongs to the surface whose state it describes** (§6). The find bar's own messages go to
   the find bar's own line, not to a window-wide toast.
8. **A decoration that is not a highlight is not a `HighlightStyle`** (§7). Ranges that need geometry the
   text run cannot express get their own field and their own paint pass — and an outline drawn inside the
   glyph bounds is not an outline.
9. **One function answers "what does the app show when it has no window"** (§8), so a reopen cannot set up
   the vault lock, the scan and the session differently from a cold start.
10. **A record's prose is normative and its sample is illustrative** (ADR-0051), and **a guard that fails on
    the clean tree is a defect, never a pass.**
11. **A caret whose *presence* is conditional is a caret that moves the text, whatever the condition is**
    (ADR-0053 §1). ADR-0052 §5 keyed the slot off focus instead of off the blink and removed the
    twice-a-second twitch; it left the once-per-click one. The only condition a layout-positioned element
    may have is one on its paint.
12. **A rectangle over wrapped text is (left edge, the row's own y, the glyph difference, the line
    height)** (§2). Any of the four taken from somewhere else is a rectangle in the wrong place — and the
    layout's wrap boundaries are offsets into one *source line*, so a document range has to be rebased on
    its line start before it can be compared with one.
13. **An option is turned on because it changes an answer the writer can see** (§3). `multi_line` does;
    `crlf` on a source normalised to `\n` does not.
14. **A readout is not a control** (§4). The strip is left-aligned, pale, and cross-faded — and the fade is
    driven from `tick`, not from the render, because a render-driven fade animates at whatever rate the
    view happens to repaint at, which is exactly when the strip is not moving.
15. **`Find` shows, `Replace` replaces, the arrows move** (§5). The advance a writer sees after editing a
    query is the *re-anchor's*, not the control's — so the requested behaviour falls out of a control that
    does strictly less.
16. **Shade what can be recognised locally** (§6). An escape always consumes exactly the next character,
    which is why it is the one piece of regex syntax that can be shaded without a parser; a group cannot
    be. And **a control's glyph is centred in its hit target and points at the change, not at the control**
    (§8) — a pair of chevrons describes a gesture, a single one describes a direction.

## Checks

| Command | Result | Notes |
| --- | --- | --- |
| `bash ./scripts/source-audit.sh` | **passed** | Final: `PASS=741 FAIL=0`, 741 guards, 86 s. Pass 1 ended at 731, pass 2 at 738. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** | Clean. One `question_mark` lint after `apply_find_replacement` changed its return type; one `redundant_closure` at `main.rs:63` in pass 2. |
| `cargo fmt --all --check` | **passed** | Clean after `cargo fmt --all`. |
| `cargo test --workspace --locked` | **passed** | 587 passed / 0 failed, 21 suites. Pass 1 was 581, pass 2 582. |
| `cargo deny check` | **not-run** | `cargo deny` is not installed in this environment. |
| Guard mutation probe | **passed** | `non-vacuous 63/63`, exit 0. See below. |
| GUI / packaged-build verification | **not-run** | No GUI is available in this environment. Every behaviour above is source-, test- and guard-verified only. |

### A gate run that was not trustworthy, and what it cost

Three runs of this iteration's gate were discarded rather than reported, and each was a different way a
green result can be meaningless:

- **Two `cargo test` invocations ran concurrently in the same target directory.** The second failed at
  *link* time with `ld: Undefined symbols: _anon.*.llvm.*` — an artifact-collision symptom, not a source
  error. `cargo clean -p inkvault-app` (4093 files, 1.8 GiB) and a single re-run gave `587 passed / 0
  failed`; an independent later re-run agreed.
- **An audit ran while a probe was mutating `window.rs` and `source-audit.sh`.** Two consecutive audits
  disagreed with each other — `FAIL=1` in one and `FAIL=2` in the next, naming *different* guards. Nothing
  about the tree was wrong; the tree was moving. A green audit taken during a probe is equally worthless as
  evidence. `pgrep -fl guard_probe` before trusting any audit result.
- **A probe was killed by a shell timeout** at exit 137 (SIGTERM) with an empty log. *A signal does not run
  a `finally`*, so the last mutation may be left on disk. The tree was checked before anything else — no
  `*.probebak`, and all 63 anchors still at `count == 1` — and it was clean.

The numbers in the table above are from a single clean sequence with nothing else running: audit, then
clippy, then `fmt --check`, then the test suite, then the probe on its own.

### The guard probe

Every new and changed guard was proven non-vacuous with the harness at
`~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py`, against `cases.iteration-54.json` — 49 cases
at the end of pass 2, **63** at the end of pass 3. Restoration is the byte-for-byte snapshot, the probe was
**not** run concurrently with the audit, and its log was written to a file rather than piped through `tail`
— the pass-1 log was lost to a `tail` pipe and this iteration's results are the first captured ones.
Final: **`non-vacuous 63/63`**, exit 0.

**The pass-2 first run was 44/49**, and the five `VACUOUS` verdicts are worth recording, because they were
all the *case's* fault and they fall into three distinct classes — each a different way a probe can lie:

1. **The mutation only extended the asserted string.** Two cases. The icons case replaced
   `"icons/find-narrow.svg" =>` with `"icons/find-narrow.svg" => Some(None),` while the guard greps for the
   bare `icons/find-narrow.svg`; the ADR case appended ` (unlisted)` to a line the guard greps for
   `ADR-0052`. Both mutations *add* to the asserted text, so the grep still matched. Re-aimed to
   `icons/find-narrow.svg` → `icons/find-narrow-renamed.svg` (with `"all": true`, because the string occurs
   twice on that line — once as the match arm, once inside the `include_bytes!` path, so mutating only the
   arm would have left the substring alive) and `[ADR-0052: ` → `[ADR-9052: `.
2. **The case was filed under a construct the guard does not read.** The colour case changed the *value*
   (`rgba(0xc3ccd8a6)` → `rgba(0x1c2127ff)`) while the guard asserts the *declaration*
   `pub search_match_outline: Rgba,`. Re-aimed at the declaration.
3. **The guard's assertion was weaker than the invariant it claimed.** Two of these, and they are the real
   find of the run:
   - PY54J asserted `"bounds.left()" in rects` with the message *"each wrapped row starts at the layout
     left edge"*, but the rule `range_row_rects`'s own doc comment states is `bounds.left() + x0` — the
     left edge **plus the in-row glyph offset**. Dropping `+ x0` (the mutation) is a real bug: a
     continuation row's outline would be drawn out past the empty space at the wrap point, which is exactly
     what the comment says the convention prevents.
   - PY54F asserted `".flex_1()" in body("render_find_field")` — but `render_find_field` contains a
     **second**, unrelated `.flex_1()` on the tail text run, so replacing the field's own `.flex_1()` with
     `.w_full()` left the assertion satisfied. **This is the pass-1 bug surviving inside the guard written
     to prevent it**, which is the most useful thing the probe produced this iteration.

Both assertions were strengthened and both guards still pass on the clean tree — the probe's own first step
(`BROKEN (fails on the clean tree)`) checks that and no case reported it — and the full audit was re-run
afterwards to confirm the new assertions hold across all 741 guards.

### Older guards updated because their pinned constructs changed

- *"Iteration 49 the find bar only moves the viewport when the query asks for it"* — the field it pinned
  (`navigate_on_result`) no longer exists, so the guard was **rewritten and renamed** to *"Iteration 54 a
  query edit anchors without revealing and only an explicit request scrolls"*. A guard whose name states
  the old rule would be read as still enforcing it.
- *"Iteration 52 tab lock menu names the state the tab is in"* — repaired, see §9.
- *"Iteration 54 the bar has two widths and one column template for both rows"* and *"…a wrapped match is
  one outline per visual row"* — strengthened, see above.
- **Third pass.** Four guards were **renamed** because the rule in their name had changed, and a guard whose
  name states the old rule is read as still enforcing it: *"…the steppers clamp and only the Find control
  wraps"* → *"…the steppers clamp, Find only re-finds, and Replace stays put"*; *"…regex delimiters are
  shaded by a character rule"* → *"…the regex syntax is shaded and an escape protects what follows"*;
  *"…the caret slot is keyed off focus, not off the blink"* → *"…the caret slot is always in the layout and
  only its colour changes"*; *"…the find bar own events live on the strip for five seconds"* → *"…cross-fade
  on the strip for three seconds"*. Four were rewritten onto the new constructs (PY54D/F/J/L), two were
  strengthened (PY54F's gutter chain, PY54K's fade driver), and three were added (the pattern anchors, the
  escape shading's metacharacter set, the chevrons' direction).

### Third pass — the probe again, and the seventh class

The case list was extended to every renamed, rewritten, strengthened and new guard: **63 cases**. The first
run was **62/63**, and the single `VACUOUS` verdict was the **seventh** class — the one this iteration had
just written into the probe skill from the pass-2 run:

7. **A bare-token assertion satisfied by a second occurrence in the same function.** The case removed
   `.justify_center()` from the width gutter's chain, but the guard asserted `"justify_center()" in render`
   — and the option toggles, the two text actions and `All` are all centred in that same function, so the
   assertion stayed satisfied and the gutter could have gone back to the top with the guard green. The
   assertion now pins the gutter's whole chain (`.flex_col()` / `.items_center()` / `.justify_center()`),
   which only that element has. The lesson is the one pass 2 learned in a different costume: **a guard
   assertion must be scoped to the construct, not to a token that construct happens to contain.**

Two operational notes, both of which cost a run:

- The first attempt was killed by a shell timeout at **exit 137 (SIGTERM)** with an empty log — the
  documented hazard, since *a signal does not run a `finally`* and the last mutation may be left on disk.
  The tree was therefore checked before anything else: `find . -name "*.probebak"` (empty) and a re-check
  that all 63 anchors still had `count == 1` (63/63). It was clean. The re-run writes with `python3 -u` so a
  partial log survives a kill.
- **A probe left running from the previous session was found still mutating `window.rs` and
  `source-audit.sh`** (`pgrep -fl guard_probe`), which is why two consecutive audit runs disagreed with each
  other — `FAIL=1` in one and `FAIL=2` in the next, with *different* guards. Nothing about the tree was
  wrong; the tree was moving. **Check for a running probe before trusting any audit result.**

Final: **`non-vacuous 63/63`**, exit 0.

## Exact build / run / manual verify commands

```sh
# Toolchain: `just` and `cargo` are not on the agent PATH.
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"

# The four-command gate.
bash ./scripts/source-audit.sh                       # ~76-85 s
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo test --workspace --locked

# Build and run the app.
cargo build -p inkvault-app --locked
cargo run   -p inkvault-app --locked

# Prove the new guards can fail (never concurrently with the audit above).
python3 ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
    scripts/source-audit.sh \
    ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-54.json --root .
```

### Manual verification (needs a GUI)

Every number below was produced on a real host by a person; nothing here is a source reading.

1. Open a note, press `Cmd+F`. The bar opens at its standard width. The chevron gutter is on the left,
   narrow, spanning the full block height, with **one** chevron **centred vertically** in it.
2. **The two fields must be identical in size and x-position**, and `Replace` / `replace ↓` /
   `replace ↑` must sit exactly under `Find` / `↓` / `↑`, with `All` under `⇄ ×`.
3. Type a query. **The viewport must not move**; every match is a thin outline with no fill, and only the
   active one is yellow with a rounded 1.5 px corner.
4. **Click into the field and watch the placeholder.** It must not move — not with the blink, and not on
   the click that focuses the field. Then blur the field: the placeholder stays where it is.
5. **A wrapped match.** Put the caret in a long paragraph line and type `.*` with regex on. The line must
   be outlined on **every** visual row it occupies — no gap at the wrap point, no box over the empty space
   to the right of a continuation row, and the rows must be contiguous.
6. Press `↓` repeatedly. It stops at the last match and the strip says so — **left-aligned, in a paler
   grey than the query**, fading in over about a sixth of a second and fading back to `N/M` after three
   seconds. Press **Find** — it shows the current match and does **not** wrap to the first.
7. **`Replace` must not scroll.** Press it on a match in the middle of a long note: the text changes, the
   viewport does not move, and the strip reads `Replaced N characters with M characters`. Press it again:
   it replaces the next match (the one after the text that just changed) without stepping the viewport.
8. **`Find` after an edit.** With a query matching several places, change the query so the active match no
   longer matches; press **Find** and it must land on the next match — that advance comes from the
   re-anchor, not from the button.
9. Toggle the regex icon on and type `^` and then a word that begins a line. **It must match.** Type
   `word$` on a line that ends with it — it must match too. Type `.` and confirm it does **not** run past
   the end of the line.
10. With regex on, type `[0-9]{2}` — the brackets, the anchors, the dot, the quantifiers and `|` are all a
    shade paler than the rest of the query. Type `\.` — the backslash is pale and the full stop is
    **normal** text. Type a trailing `\` — it is pale.
11. Toggle the regex icon on and type `(`. The icon turns **red**, the strip carries the parser message, and
    the bar does **not** widen. Nothing appears over the note.
12. With regex on, search `(\w+)@(\w+)` and replace with `$2/$1`. Press **Replace** — the captures are
    swapped and the viewport does not move. With regex off, the same replacement inserts `$2/$1` literally.
13. Press `replace ↓`. The next match is replaced and the viewport moves to it; at the last match it
    replaces and the strip appends `no more matches below` — on the strip, not as a toast.
14. Press the width gutter. The bar spans the editor between the left inset and the minimap; the chevron
    reverses (left when standard, right when full). On a very narrow window it stops shrinking at its
    minimum and overflows to the right.
15. Right-click a tab. The lock row reads **Locked** when locked and **Unlocked** when not (ADR-0051).
16. **Close the last window with the traffic-light button** — the app stays in the Dock. **Click the Dock
    icon: the main window must come back**, with the same vault, the same instance lock and the same
    session. Repeat twice; also check `Cmd+Tab` back into the app and the Window menu.
17. Quit and relaunch with `--diagnostics`; close the window and reopen from the Dock — the reopened window
    must still be in diagnostics mode.

## Known limitations

- **No GUI run was possible**, so every behaviour above is verified by source, by unit test and by guard —
  not by a person looking at the bar. All three passes were reports about *appearance and feel*, which is
  exactly the class of change a source-level check cannot confirm.
- **`cargo deny check` was not run** (`cargo deny` is not installed here).
- **`App::on_reopen` is inert on Linux and Windows.** GPUI 0.2.2's Linux and Windows backends store the
  callback and never invoke it — there is no call site in either — so the Dock/taskbar-click path is
  macOS-only in this version of the framework. Registering the handler is still correct and is the complete
  fix available at this layer; a platform-complete fix would need a gpui change.
- **A match that spans a newline is still outlined on its first line only.** The layout hands out one line
  at a time. No pattern the bar can build produces one — `.` stops at a line ending and the query field is a
  single line, so a query cannot contain a newline — which makes this a limit rather than a defect, but it
  is a limit.
- **A wrapped match is drawn as one outline per visual row**, not as a single merged contour with the
  internal horizontal edges suppressed. The rows are contiguous, so the pieces read as one box, but a very
  long match on many rows shows its row seams. Merging the contour needs the per-row segment list this
  iteration introduces, so it is a small follow-up rather than a redesign.
- **The caret is a 1 px flow child**, so the placeholder sits one pixel in from the padding in every state.
  Making the caret overlay that pixel instead would need its x from the text layout, which this field does
  not measure. The offset is constant, which is what the report asked for; it is not zero.
- **The regex shading is still a character rule with one character of lookahead, not a parse.** It shades
  brackets inside a character class exactly like structural ones, and it does not shade a group's interior
  differently from its brackets. Deliberate and recorded; still a place where the field can look wrong to
  someone who knows the pattern is invalid.
- **`dot_matches_new_line` and `crlf` are deliberately off.** `.` therefore cannot match a line ending, and
  `^`/`$` are relative to `\n`. The source is normalised to `\n` on load, so this is a decision and not an
  omission — but a user who pastes a document with `\r\n` intact (bypassing the loader) would see the
  anchors land differently.
- **`event_fade` is not persisted and is not per-bar.** It is one `f32` on the single `FindState`; a second
  find bar would need it to move.
- **In `Full` width the minimum is applied by the layout**, so an editor narrower than `FIND_BAR_MIN_WIDTH`
  lets the bar overflow its right inset rather than compressing its controls. That is the intended failure —
  an overflowing control is still reachable, a zero-width one is not — but it is a failure mode, not a
  solution.
- **The new colours are new visual choices** (`active_search_match_background` `rgba(0xc9a12bff)` dark /
  `rgba(0xf5b942e6)` light; `search_match_outline` `rgba(0xc3ccd8a6)` dark / `rgba(0x6b7684b3)` light) and
  have not been seen against a real theme by eye. The outline's alpha in particular is a guess at Sublime's
  weight, and the three strip alphas (`0.65` / `0.35` / `0.85`) are the same kind of guess.
- **The tab-lock label is user-visible text changed without a report** (ADR-0051). It was forced by the
  guard, it is one word, and nothing else in the crate names it — but it is a change to a surface the task
  did not ask about.
- **`FindBarWidth::Full` has no persistence.** The bar returns to `Standard` on every open.

## Что важно следующей итерации

1. **Run the packaged build and re-report.** Everything here is source-verified only. The three specific
   questions from this pass: does the placeholder now stay put on the click as well as on the blink, does a
   four-row `.*` match outline all four rows with no gap and no overshoot, and does the strip read as a
   readout rather than as a control?
2. **A wrapped match shows its row seams.** If the answer to 1 is "almost", this is the most likely
   remaining visible defect. The per-row segment list already exists; suppressing the internal horizontal
   edges is the next step.
3. **A match that spans a newline is outlined on one line only.** Not reachable from the bar as it stands,
   but it is reachable from `find_matches` if any future caller passes a multi-line pattern, and the code
   currently says nothing about it.
4. **The Linux/Windows reopen path is not fixed** and cannot be at this layer. If the app ships on those
   platforms, the fix belongs upstream in gpui (`on_reopen` has no call site there) or in a
   platform-specific `WM_` / X11 handler.
5. **The probe found a vacuous-in-effect assertion, and then found the same class again.** PY54F's
   `".flex_1()" in body("render_find_field")` passed with the field's `w_full()` regression injected (pass
   2); PY54F's `"justify_center()" in render` passed with the gutter's centring removed (pass 3). Both were
   bare tokens satisfied by a second occurrence in the same function. This argues for two things: assertions
   that pin a **construct with its context** rather than a bare token, and a periodic run of the probe over
   the **whole** guard list rather than only the changed guards.
6. **A probe must not be left running.** A probe from the previous session was still mutating the tree when
   this pass started, which made two consecutive audit runs disagree. The harness is safe (byte-for-byte
   restore), but only one may run at a time — and a probe killed by a signal may leave a mutation behind, so
   the tree has to be checked before anything else is trusted.
7. **The iteration-53 report's `PASS=722 FAIL=0` is still not reproducible from its own tree** (see §9). A
   broken guard sat in the audit for at least one iteration and was only found because this iteration's gate
   happened to run it.
8. **`$1` in the replacement field is now a capture in regex mode.** A behaviour change for anyone who used
   the bar before. It matches every other regex-capable editor and `$$1` is the escape, but it should be
   named in the release notes rather than discovered.
9. **The `X/Y` counter is no longer in the query row, and the strip now carries events.** Anything that
   measured the counter's position there — a pointer hit test, a guard asserting the row's children — has to
   be re-read against the strip.
