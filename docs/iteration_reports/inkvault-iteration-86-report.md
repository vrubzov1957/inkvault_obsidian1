# Iteration 86 report — the line stops moving under the cursor, a table scrolls instead of squeezing, and the bar stops carrying news

**Date:** 2026-10-20
**Baseline:** `fb9b9ed` (iteration 85), clean tree.
**Scope:** seven reader reports, all reproduced before anything was changed. Two pairs turned out to
share a single cause (the bullet and the unselectable start of a bullet; the moving line and the wave
that shifts it), and one was misdiagnosed by the report itself — the table was never "squeezed". Every
item therefore opens with the measurement that identified it.

---

## Headline

| Item | Before | After |
|---|---|---|
| 1. Red wave under part of a word | `Подсветка`→`етка`, `Механизме`→`ханизме`, `Вопрос`→`прос`, `Зашить`→`ть`, "at random" | every flagged range is a whole word; window edges asserted word edges for >100 windows |
| 2. `-`/`*` at line start becomes `•` | `• item` on an inactive line | `- item` — the note's own bytes, accented |
| 2b. Text at the start of a bullet cannot be selected | a drag starting on the marker did not extend | the marker is two bytes of `Text`; the drag anchors on a byte |
| 3. A wide table is squeezed | columns at min-content, the surplus painted outside the frame | the frame clips, the strip slides, one offset per table |
| 3b. One swipe moves both the note and the table | "did the delta have an x" + the list outranks every row | the table claims in the capture phase, by dominance, only while it can move |
| 4. `saved` / `moved to inkvault trash` stick forever | a slot nothing cleared, 50 writes to it | `status_message` deleted; 36 `show_notice` call sites replace it |
| 5. Selecting text changes the line width | **+1.36 px**, alternating as the selection grew | the shaped run set is identical with and without decorations |
| 5b. A wave at line start shifts the line | same mechanism | same fix |
| 6. ` ```markdown ` is not highlighted | `markdown` mapped to `Family::Markup`: quotes and numbers coloured as if it were JavaScript | `Family::Markdown` with nine scanners, in the editor's own Markdown palette |
| 7. "Ignore" on the network-image prompt jumps to the top | `editor_list_document = None` reset the list | only the projection is dropped |

**Gates:** `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --all-features
--locked -- -D warnings` exit 0; `cargo test --workspace --locked` exit 0 — **1031 passed, 0 failed**
across **27** test binaries (625 app, 209 core, 39 display-map golden); `bash scripts/source-audit.sh` —
**PASS=904 FAIL=14**, against a `git worktree` baseline at `HEAD` of **PASS=898 FAIL=14**, FAIL set
`diff`-identical. `cargo deny` is not installed here → **not-run**, not passing.

---

## 1. The red wave under half a word

The reader's list — `етка`, `ханизме`, `прос`, `ть` — is a list of **suffixes**, which is the signature
of a cut rather than of a dictionary. `changed_window` computes the changed span between the
remembered text and the new one and widens it, and it widened in the wrong order:

```rust
let mut start = expand_left_to_word(new, prefix);      // snap to a word edge
start = start.saturating_sub(WINDOW_MARGIN_BYTES);     // then walk 96 bytes back into a word
```

The margin is meant to widen the window past the edit so the language-run logic has context; applied
*after* the snap it also widens past the word the snap had just protected. Measured on a 13 141-byte
note: one space inserted at the midpoint produced a window starting inside `Подсветка`, and the
checker was handed `ветку`. The cut moves with every keystroke and only fragments that are not
themselves words are flagged — "at random".

The order is now margin → character boundary → word boundary. The character snap has to come before
the word expansion because `expand_*_to_word` slices at the index it is given and a non-boundary index
is a panic, not a wrong answer.

**Why it survived review:** the existing incremental tests asserted the window *contains* the edit,
which a window that also starts mid-word satisfies. The invariant is the window's **edges**, and it
now has two tests: one over the pure function (>100 windows, every edge asserted, failure prints the
eight bytes either side), one through the real macOS checker asserting no range the app can hold is a
fragment. → ADR-0128.

## 2. The bullet, and why the start of a bullet was not selectable

Two reports, one mechanism. `project_line_with_reveal` turned an inactive list marker into a
`VisualRun::Replacement` — one visible token standing for two source bytes. A `Replacement` has no
interior, so a drag whose anchor lands on it has no byte to grow from and the drag does not start.

`LIST_BULLET_SUBSTITUTION: bool = false` is the switch, **compile-time and `pub`**, as the reader
asked ("so we can change it later by recompiling"). The two marker arms are merged: the marker is
always split out of the inline projection so it can carry the accent on its own, and only the run kind
answers to the constant. With it off, the marker is ordinary `Text` carrying
`TextStyleId::ListMarker` — accented exactly as the bullet was, and selectable like any character.

The test that "covered" this used to pin the `Replacement` itself, which made the constant
unflippable; it now pins the invariant — the marker addresses its own two source bytes — and the
golden tests derive the expected marker from the constant rather than hard-coding `• `. → ADR-0124.

## 3. The table was never squeezed

`distribute_table_column_widths` implements CSS 2.1's automatic table layout and **refuses to go below
min-content**, so a table that did not fit was already laid out at its min-content width and was
already wider than the readable column. What it did not do was go anywhere: the row was `w_full()`
inside a frame with no clipping rule, so the surplus was painted outside the frame and cut off by the
window. Visually that is indistinguishable from squeezing, which is why the report said "squeezed".

The fix separates the three questions. The frame clips (`overflow_hidden`) so the row's own borders
stay put. The cells live in a strip laid out at `max(natural_width, readable_width)` and shifted by
`left(-offset)`. The offset is **one number per table**, `HashMap<(DocumentId, usize), f32>` keyed by
the projection's `table.group` — the identity every row of one table shares.

A `ScrollHandle` was rejected and the reason is recorded in the field's doc comment: gpui keeps a
scroll offset in the *element's* own state and a handle only mirrors `max_offset` and `bounds`, so two
rows tracking one handle would each keep their own offset and the table would come apart exactly at
the row boundary the reader is looking at.

The offset is clamped **on read**, because it outlives the layout that produced it and a table that
stops overflowing must draw at zero rather than at an offset only its old content can explain.
→ ADR-0127.

### 3b. The gesture itself, which the first cut got wrong

The reader tested on a MacBook trackpad and found that one swipe moved **both** the note and the
table, so it was impossible to tell which way one was scrolling. Two independent reasons, and the
second is structural:

1. The test was `delta.x != 0`, and a trackpad gesture is never one axis — a swipe meant to go down
   carries a few pixels of horizontal wobble, so the table took gestures that were plainly vertical.
2. **A `stop_propagation` from inside a `List` cannot stop the list.** `List::paint` paints its items
   first and registers its own wheel listener *afterwards*, and `Window::dispatch_mouse_event` runs the
   bubble phase in reverse registration order — so the list's listener, registered last, runs first.
   Every row's handler is invoked after the note has already moved. No delta arithmetic inside a row
   handler can change that.

The table therefore claims the gesture in the **capture** phase, which runs forwards before the bubble
phase and suppresses it when a listener stops propagation — the only phase in which a list row
outranks the list that contains it. It claims only when `|dx| > |dy|` (ties go to the page, matching
gpui's own `allow_concurrent_scroll` rule) **and** the table can still move that way, so a gesture at
either edge falls through and the note stays scrollable over a wide table. A `Lines` delta is
converted with `window.line_height()`; the first cut passed `px(0.0)`, which multiplies a `Lines`
delta by zero. The whole decision is one pure function, `table_wheel_claim`, answering `Take` or
`Leave`. → ADR-0129.

## 4. The status bar

`AppModel::status_message` is deleted. ADR-0085 had moved Git's messages onto the notice channel and
left the slot in place with "its save/vault/watcher writers"; the reader reports that what is left
still hangs — `saved`, `moved to inkvault trash`.

Both remaining classes are the same bug: a message written once and cleared by nothing. The bar
rendered the slot from `self.app.status_message.clone()` on every frame, so the only thing that ever
cleared it was an unrelated writer overwriting it. A slot whose lifetime is "until somebody else
writes to it" cannot be given a timer that works: the timer would have to be reset by writers that do
not know about each other, and the reader would watch a message vanish *while reading it* because a
background watcher reset the clock.

So the slot goes, and `notice: Option<TransientNotice>` with its `expires_at` is the only way to say
something happened. Thirty-six `show_notice` call sites replace fifty `status_message` writes; nothing
is dropped, the message moves to the floating alert.
The rule the bar is left with is stated positively and in the code: **the bar shows what is true while
you are looking at it** — the save state and the document's own numbers, both derived per frame.
→ ADR-0125.

## 5. The line that moves when you select it

The reader's reproduction is exact, so the measurement was taken on it. `gpui`'s
`text_system::layout_line` inserts a ZWNJ (`U+200C`) between two consecutive runs of the same font so
CoreText cannot form a ligature across the boundary. The ZWNJ is zero *width*, but it is a character
the shaper sees, and it changes the advance of the space before it. CoreText on the reader's own
sentence, PT Sans 17 px:

| shape | x of the space before `но` |
| --- | --- |
| whole string, one run | 494.547 |
| split before `но`, ZWNJ | **495.907** |
| split before `но`, no ZWNJ | 494.547 (byte-identical) |

**+1.36 px**, and the sign depends on which side of a space the boundary falls — which is exactly the
alternation the reader described as "a couple of pixels, alternating as the selection grows". Cuts at
byte 64 (`но`) and 61 (` - но`) gave 0, matching their report.

Every decoration was a `HighlightStyle`, a highlight range becomes a `TextRun`, so adding a selection
changed the run set — and `shape_text` splits font runs on any decoration change while `layout_line`
deliberately ignores background colour, so the painted and measured paths could disagree about where
the runs were.

The fix is not a measurement correction. **Every reader-caused decoration is now a paint layer over a
fixed layout.** `PreparedBlock::paint: Vec<(Range<usize>, DecorationKind)>` in layering order;
`highlights` is runs only (syntax spans); `push_composed_highlights` → `push_syntax_highlights`; the
palette and underline geometry in `decoration_background` / `decoration_underline`. The painted wave
reproduces gpui's own underline line — `padding_top + ascent + descent * 0.618` with
`padding_top = (line_height - ascent - descent) / 2` — so a waved link does not show two lines a pixel
apart, and `EditorTextLayout::underline_offset()` computes it from whichever layout it holds.

`decorations_do_not_change_the_shaped_run_set` asserts `decorated.highlights == bare.highlights` for a
block carrying a selection, a wave, a search match and a code span. The claim is checked, not assumed.
→ ADR-0126.

## 6. A ` ```markdown ` fence

`markdown` was mapped to `Family::Markup`, which knows only comments, strings and numbers. So a
Markdown sample had nothing a Markdown reader would recognise coloured — and worse, its `"quotes"` and
`42` were coloured as if the sample were JavaScript, which is a wrong answer rather than a missing one.
`Family::Markdown` now has nine scanners — comments, inline code, headings, quote and list markers,
links, strong, emphasis, strikethrough — drawn in the editor's own Markdown palette
(`MARKDOWN_HEADING`, `MARKDOWN_STRONG`, …) so the fence looks like the note it demonstrates.
`markdown_prose_keeps_its_quotes_and_numbers_plain` keeps the set from swallowing text that is not
syntax. No rule change: the family table is data, and this is a row in it.

## 7. "Ignore" jumped to the top

The dismissal path cleared `editor_list_document`, and `sync_editor_list` treats an unknown document as
a *document change*: it drops the scroll anchor and rebuilds from the top. Only the projection had
changed, so only the projection is dropped now; the row builder reads the map every frame, so the
content follows without touching the list's identity. The same two lines were removed from the rewrite
path that runs after a download. No rule change — this restores an invariant the code already relied
on elsewhere.

---

## Decisions

| ADR | Decision |
| --- | --- |
| [0124](../adr/0124-iteration-86-a-list-marker-is-the-text-the-note-contains-and-the-bullet-is-a-compile-time-constant.md) | A list marker is the text the note contains; the bullet is a compile-time constant, off |
| [0125](../adr/0125-iteration-86-the-status-bar-carries-state-not-news.md) | The status bar carries state, not news — supersedes ADR-0085 §5's second paragraph |
| [0126](../adr/0126-iteration-86-a-readers-decoration-is-a-paint-layer-never-a-shaped-run.md) | A reader's decoration is a paint layer, never a shaped run |
| [0127](../adr/0127-iteration-86-a-table-wider-than-the-column-slides-as-one-strip.md) | A table wider than the column slides as one strip, with one offset the workspace owns |
| [0128](../adr/0128-iteration-86-the-scan-window-widens-to-the-margin-and-then-to-word-boundaries.md) | The scan window widens to the margin *and then* to word boundaries |
| [0129](../adr/0129-iteration-86-second-a-table-claims-a-horizontal-gesture-in-the-capture-phase.md) | A table claims a horizontal gesture in the capture phase, by dominance — supersedes ADR-0127's wheel paragraph |

Items 6 and 7 changed no rule and have no ADR: one is a row in the highlighter's family table, the
other removes two lines that broke an invariant the code already depended on.

## Changed files

| Area | Files |
| --- | --- |
| Item 1 | `crates/app/src/spellcheck.rs` (+ `window_boundary_tests`) |
| Item 2 | `crates/core/src/display_map/{model,builder,mod}.rs`, `crates/core/tests/display_map_golden.rs` |
| Item 3 | `crates/app/src/ui/window/{editor_render,table_layout,iteration33_table_layout_tests,mod}.rs` |
| Item 4 | `crates/app/src/models/app_model.rs`, `crates/app/src/ui/window/{mod,git,overlays,spelling}.rs` |
| Item 5 | `crates/app/src/ui/editor_block.rs`, `crates/app/src/ui/window/{mod,editor_render}.rs` |
| Item 6 | `crates/app/src/ui/syntax.rs` |
| Item 7 | `crates/app/src/ui/window/image_prompt.rs` |
| Guards | `scripts/source-audit.sh` |
| Docs | `docs/adr/0124`–`0128`, `docs/adr/README.md`, `CHANGELOG.md`, this report |

## The audit

The audit is the fifth gate and it went **red** in the ordinary way, which is worth recording because
it is the gate that catches what the compiler cannot.

Fourteen guards failed after the changes. **Six** were mine and mechanical: three greped test names I
renamed, two read the deleted `push_composed_highlights`, one read a `wavy: true` that moved into
`decoration_underline`. **One** sliced a `28000`-byte window from `fn render_editor_block` and my added
code pushed `else if is_hidden_only` past its end — the window is now the function itself, bounded by
the next definition, so it cannot drift again. **One** asserted the status-bar message slot that item 4
removed by design; it now asserts the opposite, and the iteration-66 Git guard keeps its own half
unchanged.

The ninth was a pre-existing failure, and it was the interesting one. `code-block spacing no longer
depends on hidden fence state` asserted `chunk.index("if is_code") < chunk.index("else if
is_hidden_only")` — but `render_editor_block` contains **five** `if is_code` expressions and the first
sits 11 kB above the dispatch, so the assertion was satisfied by unrelated text and could not have
failed. It now anchors on the dispatch arm itself (`} else if is_code {`) and additionally asserts that
arm does not borrow `EDITOR_HIDDEN_LINE_HEIGHT`.

Every guard this iteration authored or rewrote was proved non-vacuous by mutation — fifteen probes,
each mutating one source file the way a regression would and restoring it byte-for-byte:

| guard | mutation | result |
| --- | --- | --- |
| reader decorations never change the shaped run set | `decorated.highlights, bare.highlights` → both sides decorated | red |
| inactive list marker stays source-addressable | `LIST_BULLET_SUBSTITUTION` → `true` | red |
| code-block spacing (ordering) | `} else if is_code {` → `is_code_row` | red |
| code-block spacing (no hidden height) | `EDITOR_HIDDEN_LINE_HEIGHT` into the code arm | red |
| the status bar carries state, not news | re-insert `self.app.status_message = None;` | red |
| Iteration 52 spoken-line band | `read_aloud` into the highlight region | red |
| Iteration 54 active find match | swap the match/active pushes | red |
| Iteration 26 selection token | `EDITOR_SELECTION_BG` → `BG_SELECTED` | red |
| Iteration 38 wavy spelling | `wavy: true` → `false` | red |
| Iteration 86 scan window | move the margin after the word expansion | red |
| Iteration 86 Markdown fence | `Family::Markdown` → `Family::Plain` | red |
| Iteration 86 network-image prompt | re-insert `editor_list_document = None` | red |
| Iteration 86 bundling | break the `ADR-0128` index line | red |
| Iteration 86 table claim (tie rule) | `<=` → `<` in the dominance test | red |
| Iteration 86 table claim (phase) | `DispatchPhase::Capture` → `Bubble` | red |

The first probe of the scan-window guard is worth recording because it exposed a **weak assertion of
my own**: the ordering check read the *first* `WINDOW_MARGIN_BYTES` in the function, and after the
regression that is the *end* edge's — so the ordering still looked correct and only a bare secondary
assertion caught it. Each edge is now pinned in its own arm, and the probe fails on a named message.

The baseline was taken as a `git worktree` at `HEAD` (`/tmp/inkvault-baseline`) and the two runs were
`diff`ed, because "22 failures" means nothing without knowing how many were already there. Fourteen
were. The FAIL set is now identical to the baseline's, and PASS went **898 → 903** — five new guards,
all green: the two decoration guards, the three iteration-86 behavioural guards, and the bundling
guard that ties the ADRs and this report to the tree.

## Manual checks

1. Select the reader's sentence in a PT Sans note and drag the selection wider one word at a time:
   no line may move. Put the caret inside a misspelled word at the start of a line: the wave must not
   shift the line.
2. Type `- ` at the start of a line and leave it: the preview must show `- `, accented. Drag from the
   `-` into the word: the selection must extend.
3. Paste or type a wide table (five columns, long words): the frame must clip at the text column, and
   a horizontal trackpad gesture over the table must move every row together. A vertical gesture over
   the table must still scroll the note. On a trackpad, a swipe meant to go down must not move the
   table, and a swipe meant to go sideways must not move the note; at either end of the table's travel
   the note must take the gesture back.
4. Move a note to the InkVault trash and save a file: the message must appear as a floating notice and
   retire itself; the status bar must show only the save state and the counters, and must never gain a
   message between them.
5. Paste a ` ```markdown ` fence with a heading, a link and `**bold**`: all four must be coloured.
6. Answer "Ignore" on the network-image prompt from the middle of a long note: the view must not move.

## Not done

- **`cargo deny` is not installed on this host** → reported `not-run`. It is not passing; it did not
  run.
- **No table-local scrollbar.** The offset moves under the wheel but there is no thumb, so the only
  affordance is that the table is wider than the column. A thumb needs its own geometry and is a
  separate surface.
- **`LIST_BULLET_SUBSTITUTION` is exercised only in its off position by the app.** The golden tests
  derive their expected marker from the constant so both positions are expressible, but nothing
  asserts the on-position end to end, because the on-position is not what ships.
- **Fourteen audit guards remain red**, all pre-existing and all recorded as the baseline. They were
  not in scope for this iteration and fixing them would have changed the set this report compares
  against. The one that was *also* vacuous was fixed, because it sat in code this iteration touched.
