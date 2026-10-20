# InkVault — iteration 87 working notes

**Date:** 2026-10-20
**Baseline:** `d6c4d3c` (iteration 86), clean tree.
**Scope:** fourteen reader reports — two pieces of sidebar chrome, four editor/visual defects, three
spelling defects, two Read Aloud defects, one Git defect, one plugin defect, and one new feature
(vertical tabs in the right pane).

This file is the iteration's memory. It records what is **measured**, not what is assumed; every
claim below carries the command or the file that produced it.

---

## The assignment, numbered, with a verifiable finish line

1. **The "new file" icon moves next to the sidebar's name filter**, at the right end of that row, and
   the field shortens to make room. The icon stays in the bottom toolbar too.
   *Finish line:* the filter row paints `[field][new-note]`; the field is the flexible child and the
   button is `flex_none`; the toolbar still carries its own copy with its own id.
2. **The left and right filter fields sit at the same distance from the top of the window.**
   *Finish line:* both rows are the same height, so the centred 26 px box has the same inset in both
   panels; a test pins the two constants to one another.
3. **The caret on an empty line is the same height as the caret in text.**
   *Finish line:* the blank-line caret's box is the row's own line height, not a 20 px literal.
4. **`cmd+z` after an autocorrection does not re-apply it a moment later.**
   *Finish line:* a vetoed word is never corrected again in that document for the session, whatever
   path the plan arrives on; the veto no longer depends on the mark still being on screen.
5. **An inactive tab reads as *less* than the active one in every bundled theme**, and a colour label
   is a tint of that ground.
   *Finish line:* for every bundled variant, the active tab's ground is the editor's own background
   and the inactive ground differs from the tab bar and is never the more prominent of the two.
6. **A tab whose note is being read aloud shows a speaker**, and only that tab does.
   *Finish line:* the icon is painted from the plan's own `document_id`, accented only while sound is
   playing; a test drives the predicate.
7. **The markdown-cleanup plugin collapses runs of dots**: three or more to `…`, two to `.`.
   *Finish line:* `...`, `....`, `.....` → `…`; `..` → `.`; a single `.` and an existing `…` are
   untouched; the plugin's own gates pass.
8. **A multi-line paste that lands below the fold scrolls to the caret in one step.**
   *Finish line:* one scroll request per edit, computed from the caret's final row, and idempotent —
   a second tick with the same state moves nothing.
9. **Vertical tabs in the right pane**, duplicating the horizontal strip.
   *Finish line:* the same list, order, close, lock, colour, drag-reorder and context menu, driven by
   the same model operations; a name filter in the header; a mode icon beside the outline's; a
   Settings row that turns the mode off and says it lives in the right pane.
10. **The autocorrect confidence thresholds are named constants**, gathered where they can be tuned.
    *Finish line:* every threshold the subsystem consults is one `const` with a doc comment; the
    shipped values are unchanged.
11. **A correction at the start of a line gets its capital**, and `тп`-style abbreviations expand.
    *Finish line:* a typo corrected at a sentence/line start is capitalized; an abbreviation the
    engine knows is offered instead of an edit-distance neighbour, from a data file the reader can
    edit.
12. **The timed auto-commit links an externally renamed file's history.**
    *Finish line:* a delete + untracked pair with identical content is committed as a rename (both
    paths staged together, nothing rescued into the trash), and the rescue never fires for a pair.
13. **A click past the rendered end of `**Proxy**` can put the caret after the closing markers**, and
    a click inside the word still lands on the exact byte.
    *Finish line:* a pointer before the first glyph maps to the block's start, past the last glyph to
    the block's end, and anywhere between to the byte under it.
14. **A paused Read Aloud session never starts speaking by itself after the network returns.**
    *Finish line:* a `Started` that arrives while the app is paused is treated as a stray — killed,
    not adopted — and the UI keeps saying Paused.

Process as usual: this worklog, an ADR per decision that changes a rule, CHANGELOG, an iteration
report, and all four gates.

---

## 0. Evidence first

### 0.1 Item 2 — measured, one pixel

`render_filter_field` centres a 26 px box in a row whose height is the caller's. The sidebar passes
`SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT = 36` (`ui/window/mod.rs:211`, `:353`); the right pane passes
`RIGHT_PANE_HEADER_HEIGHT = 34` (`ui/right_pane.rs:37`). Centred insets: `(36-26)/2 = 5` against
`(34-26)/2 = 4`. The reader's "a couple of pixels higher in the right sidebar" is exactly this one
pixel per side, and the fix is the right pane's row, as they asked.

### 0.2 Item 3 — measured, a literal against a metric

A blank row is `line_height_px_for_mode(Body, false) * font_scale` tall — 29 px at 100 % (`ui/
editor_block.rs:252-280`) — while the caret painted inside it is `.h(rems(20.0 / 16.0))` at
`top(4px)` (`ui/window/editor_render.rs:1222-1232`). The text caret is
`size(px(1.0), caret_layout.line_height())` (`:1000`). So the empty-line caret is 20 px in a 29 px
line: nine pixels short, which is what the reader sees.

### 0.3 Item 5 — measured across every bundled theme

`tab_ground(active, label)` (`ui/window/chrome_helpers.rs:157`) reads
`ThemeColorRole::TabActiveBackground` / `TabInactiveBackground` verbatim. Every bundled family except
Horizon states the rule the palette was designed around — **the active tab is the editor's own
background** (`tab.active_background == editor.background` in classic, aurora, catppuccin, rosé pine,
simplenote) and **the inactive tab is a paler, less saturated lift of the bar** (iteration 73's
comment in `theme/model.rs:254-259`). Horizon inverts both:

| variant | editor bg | tab bar | active | inactive |
|---|---|---|---|---|
| Horizon Dark | `#1C1E26` | `#1C1E26` | `#232530` | `#1C1E26` |
| Horizon Bright | `#FFFFFF` | `#FFFFFF` | `#FBF1EE` | `#FFFFFF` |

So in Horizon the *inactive* tab is the darkest thing on the strip and the active one is a raised
chip — the reader's "the active tab is the colour of the background and the inactive one is darker".
Nothing in the code says which role means what, so a ported theme can (and did) assign them the other
way round.

### 0.4 Item 4 — the hole in ADR-0093's veto

`veto_taken_back_correction` (`ui/window/spelling.rs:229`) is the undo veto, and it reads
`self.spelling.applied`. That record is dropped by **caret movement** as well as by an edit:
`popup_state::on_caret` (`spelling/popup_state.rs:370-375`) clears `applied` once the caret is more
than `CARET_SLACK_BYTES` (4) past the correction, **without** adding its words to the suppression set
— deliberately, because leaving a correction is not a veto (ADR-0093 D1). The consequence is the
hole the reader hit: if the record is gone by the time they press `cmd+z`, the undo still reverts the
correction, but nothing is suppressed, so the pass that was already in flight lands it again
(`ui/window/spellcheck.rs:207-211` and `:247-251` — ADR-0092's deferred apply, which fires on the
tick). The second `cmd+z` then sticks because no pass is left in flight.

### 0.5 Item 11a — measured in the engine

`case::case_correction` capitalises a sentence-initial word only on the **case-only** path, and only
when the dictionary already accepts the word (`core/src/spelling/proposal.rs:212-225`). The typo path
that follows pushes `winner.form` — a dictionary form, always lowercase — with no look at the
sentence start (`:251-263`). So a typo at the start of a line is corrected to lowercase while a
correctly-spelled word at the start of a line is capitalised: exactly "sometimes it capitalises and
sometimes it does not, and mostly at the start of a line".

### 0.6 Item 11b — where Simplenote gets its abbreviations

`/Users/user/Dev/simplenote-macos/Simplenote/SPTextView.swift` is a plain `NSTextView`; there is no
autocorrect table anywhere in that repository (`grep` for `autocorrect`, `AutomaticTextReplacement`,
`NSSpellChecker` over the whole tree finds nothing). The `тп` → `т.п.` expansion the reader sees is
**macOS's own text replacement**, i.e. platform data. InkVault runs its own engine (handbook rule S2),
so it has no such table at all: `тп` is out of vocabulary, and the DL-1 neighbourhood offers `топ`,
`типа`, `тп.`… The engine's own rule is that data a reader may want to change does not live in Rust
source (`core/src/spelling/case.rs:12-17`), so the table has to be a file.

### 0.7 Item 12 — the rescue is why a rename looks like a loss

`commit_all` (`git/command.rs:507`) runs `rescue_deleted_into_trash` **before** the scope filter. An
external rename reaches `git status` as a plain `D old` plus `?? new` (Git only reports a rename
record when the rename is in the index), so the rescue treats the deletion as a loss, extracts the
last committed version into `.inkvault/trash/`, and the new path is committed as an addition. The
history link is gone and the trash gains a copy of a file nobody deleted.

### 0.8 Item 13 — the mapping is byte-exact; the edges are not

`visible_byte_to_source` (`core/src/display_map/hit_test.rs:6`) maps a visible byte to a source byte
and is correct in the interior: for `**Proxy**` projected as `Hidden(0..2) Text(2..7) Hidden(7..9)`,
visible bytes 0..5 map to sources 2..7. What it cannot answer is *where the pointer is* relative to
the glyphs, and `source_offset_for_pointer` (`ui/window/editor_pointer.rs:167`) asks it with
`index_for_position`, which clamps: a click past the last glyph and a click on the last glyph are the
same visible byte, so the caret can never reach `block.source.end` (source 9) — the position after
the closing `**`. Symmetrically, a click in the left margin can never reach source 0.

### 0.9 Item 14 — the pause gate exists; the stray start is silently adopted

`start_prepared` refuses while `state.paused` (`plugins/read_aloud.rs:1365-1368`) and
`poll_playback` returns early (`:957`), so the worker should never start audio behind a pause. What
the app does with a `Started` that arrives anyway is the hole: `ReadAloudState::started`
(`:624-641`) sets `audible = true` and **deliberately leaves the status at `Paused`**. Any path that
produces a start behind a pause — a resume that raced a stop, a worker reset that clears `paused`,
a platform player that outlives its kill — therefore plays audio while the UI says Paused, which is
the reader's "it starts playing a plan nobody asked to resume".

---

## Plan and progress

| # | Item | State |
|---|------|-------|
| 1 | New-note icon in the sidebar filter row | **done** |
| 2 | Filter row height parity | **done** |
| 3 | Blank-line caret height | **done** |
| 4 | Undo veto survives the mark | **done** |
| 5 | Tab ground contract | **done** |
| 6 | Speaker on the speaking tab | **done** |
| 7 | Plugin dot collapsing | **done** |
| 8 | Paste reveal in one step | **done** |
| 9 | Vertical tabs | **done** |
| 10 | Confidence constants | **done** |
| 11 | Sentence capital + abbreviations | **done** |
| 12 | Git rename pairing | **done** |
| 13 | Caret past hidden markers | **done** |
| 14 | Paused TTS never self-starts | **done** |

## Log

### Item 2 — one row height, owned by the control (done)

`FILTER_ROW_HEIGHT = 36.0` and `FILTER_INPUT_HEIGHT = 26.0` now live in
`crates/app/src/ui/filter_field.rs`, beside `FILTER_TEXT_SIZE`, and **the row height stopped being a
parameter**: `render_filter_field(target, cx)` reads it itself. That is the actual fix — the old
signature is what let the surfaces disagree, and it turned out to be worse than the reader reported:
there were **three** heights, not two. `grep` after the change found a fourth call site in
`ui/window/git.rs:1578` passing `GIT_CHANGE_ROW_HEIGHT` (34, borrowed because the git panel's *change
rows* are 34 — a coincidence, not a contract). So the same control was painted in rows of 36, 34 and
34.

- `SIDEBAR_FILTER_HEIGHT` (= `TABBAR_HEIGHT`) and `SIDEBAR_FILTER_INPUT_HEIGHT` (= 26) deleted from
  `ui/window/mod.rs`; `right_pane::RIGHT_PANE_HEADER_HEIGHT` (= 34) deleted from `ui/right_pane.rs`,
  with a comment there saying where the number went and why it is not the pane's to own.
- The tab-strip seam is now a **test**, not a const expression: `the_filter_row_is_the_tab_strips_height`
  in `ui/window/tests.rs` asserts `FILTER_ROW_HEIGHT == TABBAR_HEIGHT`, and
  `one_row_height_centres_every_field` in `filter_field.rs` asserts the inset is 5 px.
- Consequence, recorded because it is visible: the git changes panel's header strip grows 34 → 36, so
  its commit button and list start 2 px lower. The strip is chrome above the list, not one of the
  list's rows, so nothing inside the list re-aligns.
- Audit guards repaired, since they pinned the old shape: PY55P (`render_sidebar_filter` delegate),
  PY55Q (the two consts' new home and `.h(rems(FILTER_ROW_HEIGHT / 16.0))`, plus `row_height: f32`
  now asserted *absent*), PY58A (`FILTER_ROW_HEIGHT` in the pane header, and the retired
  `RIGHT_PANE_HEADER_HEIGHT` asserted absent from both the header and the pane), PY58B (the sidebar
  delegate call, and the `ALL` array's iteration-76 length of 4 — that assertion had been failing at
  baseline).

### Item 1 — the create control joins the filter row (done)

`render_sidebar_filter` now composes the row: `render_filter_field(Sidebar).child(div().flex_none()
.ml_1().child(new_note_button("sidebar-filter-new-note")))`. The field is `flex_1` inside that row,
so the button takes its 26 px and the field absorbs the loss; the row is only painted in the tree and
flat-list surfaces, so both get it from one place. The bottom toolbar's copy is untouched under
`sidebar-new-note`, which is what the reader has when the filter row is switched off.

Composed at the call site rather than passed as a `trailing: Option<AnyElement>`: the field is the
control, and what sits beside it belongs to the surface. Three of the four callers have nothing to
put there.

### Item 3 — the caret is the row's height, twice (done)

The blank-line caret was `.h(rems(20.0 / 16.0))` at `top(4px)` in a row of 29 px. The text caret is
`caret_layout.line_height()`, and every text row sets `.line_height()` to
`line_height_px_for_mode(style, reading_mode) * font_scale` — so the two are the *same quantity* and
were never the same number. The blank row now names its height once (`row_height`) and uses it for
both the row and the caret, so they cannot disagree.

The same defect was in the **empty code line**, which the reader did not mention but which is the same
caret: `.top(px((round_top ? 11.0 : 4.0) * ui_zoom))` against a row whose own top padding is
`(round_top ? 10.0 : 3.0) * ui_zoom`, and `.h(rems(20.0 / 16.0))` against a `line_height` computed
three lines above it. The padding is now `pad_top`, read by the row and by the caret, and the height
is `line_height`. The 11/4 literal had already drifted one pixel from the 10/3 it copied.

### Item 4 — the mark is presentation, the veto is memory (done)

`on_caret` cleared `applied` when the caret moved past `CARET_SLACK_BYTES`, and
`veto_taken_back_correction` read only `applied` — so a `cmd+z` a few words later reverted the
correction with nothing suppressed, and ADR-0092's deferred apply landed it again. Suppressing on the
way out was not the fix: leaving a correction is not a rejection (ADR-0093 D1), and a word suppressed
on a caret move could never be corrected again in that document.

The record had two jobs and one slot. Split:

- `SpellingState::departed` — a new field, **memory only**. `on_caret` moves the record there instead
  of dropping it; nothing is suppressed.
- `applied` keeps its meaning exactly: the mark the reader can see, the one `Escape` reverts
  (`dismiss`, `spelling_keys_armed`, `applied_correction_ranges` are all unchanged, so a caret parked
  three words away still does not arm `Escape`).
- `on_edit` vetoes and clears **both** slots; `reset` clears both.
- `popup_state::correction_for_veto` + `CorrectionSlot` + `take_correction` are the one place the
  order is stated (mark first, then the memory, same document only), and the veto calls them.

**A latent bug found on the way:** `reset` was a single `||` chain of `take().is_some()`, which
short-circuits — with an applied correction present the dismissed-word record was never taken, so a
mode change or an IME composition left a dismissal alive. Every `take` now runs before the answer is
combined, and a test asserts the dismissal is gone too.

Tests: `the_caret_leaving_the_correction_drops_the_mark_and_keeps_the_memory`,
`an_edit_inside_the_departed_record_vetoes_and_clears_it`,
`the_veto_reads_the_mark_then_the_departed_memory_and_only_its_own_document`,
`a_reset_drops_the_applied_correction_and_its_departed_memory`.

### Item 5 — one tab-ground contract, stated as a test (done)

The measured table (twelve bundled variants, `tab_bar` / `active` / `inactive`):

- **eleven** state `active == editor.background`; Horizon is the exception (Dark `#232530` vs editor
  `#1C1E26`, Bright `#FBF1EE` vs `#FFFFFF`) — it put the editor's ground on the *inactive* tab and a
  raised chip on the active one, which is the inversion the reader reported;
- **nine** state `inactive == tab_bar.background`, i.e. the inactive tab is literally the strip: the
  reader's "the inactive one is darker" is the same defect seen from the other side;
- Horizon additionally states `tab_bar == editor`, which is what *forced* the inversion — a strip the
  same colour as the note cannot show which tab is the note.

The contract, now a test over every bundled variant
(`theme::loader::every_built_in_variant_keeps_the_tab_ground_contract`):

1. `active == editor.background` — the note continues into its tab;
2. `bar != editor.background` — otherwise (1) makes the active tab invisible;
3. `luminance(inactive) > luminance(bar)` — the inactive tab is a **lift off the strip** (paler, which
   on a light theme means lighter too), iteration 73's rule for the classic palette generalised;
4. `max_channel_delta(inactive, active) >= 4/255` — a tab the reader cannot tell from the note is a
   tab they cannot find. The floor is deliberately tiny: Catppuccin Mocha's bar and editor are nine
   units apart, so a stricter floor is a rule no faithful port of that palette could satisfy.

Data fixed accordingly (`inactive` lifted +5 from the bar unless a family already stated a lift;
Horizon's strip moved to its own `surface`/`element.selected` tones and its active tab returned to the
editor's ground):

| variant | bar | active | inactive |
|---|---|---|---|
| Aurora Night / Day | (unchanged) | = editor | `#252C3A` / `#EDF2FA` |
| Catppuccin Mocha | (unchanged) | = editor | `#232333` |
| Rosé Pine Moon / Dawn | (unchanged) | = editor | `#242233` / `#F7EEE6` |
| Simplenote Light / Dark | (unchanged) | = editor | `#F7F7F7` / `#2B2B2B` |
| Horizon Dark | `#232530` (was `#1C1E26`) | `#1C1E26` (was `#232530`) | `#282A35` |
| Horizon Bright | `#F3E4E0` (was `#FFFFFF`) | `#FFFFFF` (was `#FBF1EE`) | `#F8EFEC` |

Classic Dark/Light and Catppuccin Latte already satisfied it and are untouched.

**Probed, twice, on the data rather than the code:** setting Horizon Dark's bar back to `#1C1E26`
fails with *"the tab strip is the editor's own colour, so no tab can be seen against it"*; setting
Simplenote Dark's inactive back to its bar fails with *"the inactive tab is not paler than the strip
it sits on"*. Both reverted.

The colour-label half of the contract is the tint, and it lives with the tinting function:
`ui/window/chrome_helpers.rs::a_label_tints_the_inactive_tab_more_weakly_than_the_active_one` pins
`TAB_LABEL_TINT_ALPHA (0.14) < TAB_LABEL_TINT_ALPHA_ACTIVE (0.30)`, so a labelled inactive tab can
never be the most saturated thing on the strip.

### Item 6 — the tab asks about its *own* note (done)

The tab strip's label closure asked `file_to_document` for the tab's own file and then read the
active document — which is the one thing that would have made the feature useless: the reader needs
to see *which* of several tabs is speaking while looking at another one. The marker is now a free
function over four plain values:

```rust
read_aloud_tab_marker(plan_document, status, audible, document_id) -> Option<bool>
```

`None` when the plan is not this document's, or when the status is `Idle`/`Finished`/`Error` — a
plan that exists is not a plan that is speaking, and a finished one is a `Finished` plan whose tab
must not keep a glyph. `Some(audible)` otherwise, so the glyph is drawn in `ACCENT` while sound is
actually playing and in `ICON_MUTED` while a plan is paused or preparing. The padlock/speaker/cross
order is `[name] [padlock] [speaker] [×]`: the speaker is painted after the label so a narrow tab
clips the name rather than the mark.

Test: `the_tab_speaker_names_only_the_spoken_note_and_only_a_live_session`.

### Item 7 — dot runs, with the range exception (done)

`collect_dot_run_edits(source, range, edits)` runs next to `collect_horizontal_space_edits` in the
`Event::Text` arm, so it is applied to the *prose* the same way horizontal space is: three or more
dots become `…`, exactly two become `.`. Two dots between two alphanumerics are left alone, because
`1..2` and `a..b` are ranges, not punctuation — the only case where the rule would destroy meaning.
Code spans and fenced blocks are untouched, as the rest of the plugin's rules already were, and the
pass is a fixed point (a second application changes nothing).

Test: `dot_runs_become_one_ellipsis_or_one_full_stop` — both modes, code spans, and the fixed point.

### Item 8 — one whole-row delta instead of three (done)

`reveal_active_caret` had a fallback for a caret whose row was not yet painted: it corrected by one
*guess* row height at a time and relied on the next frame to notice it was still off screen, which is
the "~3 stepped corrections" the reader saw on a multi-line paste. Replaced with one function whose
answer is a property of the *state*, not of the frame:

```rust
unpainted_row_reveal_delta(target_ix, top_ix, row_height, viewport_height) -> f32
```

The caret's row is `target_ix - top_ix` rows below the viewport's first row, so the delta that puts
the caret's row at the bottom edge is one subtraction and one multiplication — and asking again with
the same numbers returns exactly `0.0`, which is what makes it idempotent rather than a tween that
keeps nudging. Test: `an_unpainted_row_is_revealed_in_one_idempotent_step` (ten rows, then a second
tick that must compute `0.0`).

### Item 9 — the vertical list is the strip's second orientation (done)

**One model, two views.** Every row in `render_vertical_tabs` calls the operations the strip's rows
call — `activate_tab_flow`, `request_close_tab`, `toggle_tab_lock`,
`begin_tab_drag_candidate`/`finish_tab_drag`, `set_tab_drag_hover`, `tab_insertion_before`,
`ContextMenuTarget::Tab`, `tab_ground(active, colour)`. Nothing in the list keeps state of its own
except the name filter, so "changes reflect both ways" is not synchronisation: there is one
`self.vault.tabs`, and a change in either view is a change to it.

**The label was extracted, not copied.** `tab_display_label(file_id)` now holds the three-source
name the strip's closure used to compute inline (external-workspace entry + ` •`/` !` disk mark, else
`tab_label(document)`, else the tree node's stem or an image's whole name, else `"New tab"`). Two
copies of that chain would have been two chances for the strip and the list to disagree — and the
list's *filter* narrows by exactly the name its rows show.

**The ground.** The list stands on `BG_TAB` — the strip's own ground — rather than on the pane's
`BG_SIDEBAR`, because `tab_ground`'s contract (item 5) is stated about the bar: the active tab is the
editor's colour and the inactive one is a paler lift off the strip. Painting these rows on the
sidebar's darker surface would put them on a fourth ground the contract says nothing about.

**The mode is gated by a predicate, not by a filter written at each site.**
`RightPaneMode::enabled(vertical_tabs)` is asked twice — the switcher draws only the modes it admits,
and `AppSettings::normalize` moves a stored `tabs` back to `outline` when the feature is off. One
predicate, so the button that is drawn and the mode that is stored cannot disagree; repairing it in
`normalize` rather than at the switcher matters because the mode is *persisted*, and a value on disk
has to mean the same thing on the next launch. Test:
`a_mode_whose_feature_is_off_falls_back_to_the_outline`.

**The rest of the chrome.** `RightPaneMode::Tabs` (`ALL`, `label() = "Tabs"`, serde `"tabs"`),
`RightPaneContent::Tabs` (carrying no rows, deliberately), `FilterTarget::VerticalTabs` (four ids,
`"Filter tabs…"`, `"Clear the tab filter"`, slot 2, and the same row height as every other field),
`AppSettings::vertical_tabs` (default off), `icons::TABS_VERTICAL` + `assets/icons/tabs-vertical.svg`,
`mode_icon`/`mode_button_id`/`empty_message` arms. The switcher is a centred pair
(`justify_center` + `gap_1`), so the outline's icon moved by half a button rather than the pair
growing to one side.

**Settings, both surfaces.** A `Vertical tabs` row in the in-window Interface section and in the
Settings window, whose description says it is a mode of the right pane and how to reach it; and the
existing `Tabs` row is renamed **Horizontal tabs** with a sentence pointing at the pane, which is the
other half of the same instruction.

A filtered-out list says `"No tab matches the filter"` rather than `"No open tabs"` — the second is a
statement about the shell, and the shell has tabs; only the filter has none.

### Item 10 — the investigation, and the sweep it justified (done)

`objc2-app-kit 0.3.2` exposes `NSSpellChecker` as `checkSpellingOfString…`, `guessesForWordRange…`
(an ordered `NSArray<NSString>` — **no scores**) and `correctionForWordRange…` (one string). A grep
over the whole binding for `confidence`, `threshold`, `auto[Uu]p` finds nothing: the platform has no
confidence dial to turn. The only control InkVault has is **how deep into the ranked guess list it
reads**, and the engine's plan takes the first guess — which is the platform's own confidence
ordering, expressed as position rather than as a number.

So the behaviour is unchanged, and the constant got a home. `policy.rs` (handbook §8.1: every
threshold in one file) gained `PLATFORM_GUESS_DEPTH = 1` plus the constants five call sites had been
inlining (`SCAN_MAX_RANGES`, `ALL_CAPS_MIN_LETTERS`, `ORDERED_MARKER_MAX_DIGITS`, the abbreviation
table's bounds, `ABBREVIATION_SCORE_PERMILLE`), each with a comment recording the measured origin.
Tests pin the shipped values (`the_shipped_thresholds_are_the_ones_that_were_measured`) and the
guess-depth semantics (`a_guess_depth_beyond_the_ranked_list_would_silence_the_plan`). If a future
platform binding grows a confidence knob, it lands next to these — one home, so the sweep never has
to run twice.

### Item 11a — the typo path learns where the sentence starts (done)

`sentence_shaped(token, before, form)` in `proposal.rs`: a **lowercase** token whose block context
starts a sentence gets `capitalize(form)`; anything else keeps the dictionary form. The shape is
applied only on the typo path — the case-only path already had its own, dictionary-gated rule — and
only to a lowercase token, so a word the reader deliberately wrote with a capital is never re-cased
by the table. Tests: `a_typo_at_a_block_start_gets_the_capital_and_one_mid_sentence_does_not` and
`the_sentence_shape_applies_only_to_a_lowercase_token_at_a_block_start`.

### Item 11b — the reader's abbreviation table (done)

New file `core/src/spelling/abbreviations.rs`: a `BTreeMap<String, String>` seeded from a TSV
constant (`тп→т.п.`, `тд→т.д.`, `тк→т.к.`, `др`, `ул`, `рис`, `стр`, `см`, `напр`), loaded at
`config_dir()/spelling-abbreviations.tsv`. Keys are validated (2–8 letters of one script,
lowercased), malformed lines and comments are skipped, and `to_text` round-trips the file.

Two ordering rules carry the design:

* **The table is consulted before the shape gate.** `тп` is 2 letters and `TOKEN_MIN_CHARS` is 3, so
  the ordinary candidate engine never sees the token at all — waiting for the typo path would wait
  forever. An expansion is scored `ABBREVIATION_SCORE_PERMILLE` (980, above the typo threshold).
* **A claimed word outranks the table.** The user dictionary check runs first (`смс` cannot be a
  2-letter claim — `UserDictionary::normalize` refuses words under 3 letters — which the test
  documents rather than hides), so a reader who claims an abbreviation-looking word is never
  overruled by the seed.

The expansion applies **whatever the token's case** and keeps the written form: `Тп` expands to
`т.п.` (the reader capitalised an abbreviation, not a sentence — the sentence shape of 11a is
deliberately not stacked on top).

The loader lives in the worker (`app/src/spelling/worker.rs::AbbreviationsFile`) and its stamp is a
**3-state enum** (`Unseen`/`Missing`/`Present`): an `Option` conflates "never looked" with "file
missing", and on a fresh install that conflation meant the seed was never written at all — the
`the_abbreviation_file_is_seeded_then_followed` test caught it before it shipped. An unreadable file
keeps the last good table (`an_unreadable_abbreviation_file_keeps_the_previous_table`).

### Item 12 — a rename is a pair, not a loss (done)

The rescue (`git/trash.rs::rescue_deleted_into_trash`) now recognises the other half of an external
rename **in the same status snapshot**: for each deletion candidate, an untracked file of the same
byte size whose contents match the deleted blob exactly means the deletion is one half of a rename —
the rescue leaves it alone, and the ordinary `git add -A` + commit that follows records it as `R100`
(`git mv` semantics), so `--follow` reaches the new path. The comparison is content, not metadata:
a same-size file with different bytes is still a loss and is still rescued
(`a_deletion_whose_bytes_survive_nowhere_is_still_rescued`).

Two deliberate non-changes. The pairing counts nothing (`paired` would be read once, to decide
nothing — the rescue skips the candidate and the commit does the rest), and no status refresh is
forced: the rescue works from the snapshot `commit_all` already holds, because a refresh between the
rescue and the commit is exactly how the two could disagree. A rename done in-app after "ignore" on
the Git prompt lands in the same pair — the prompt's ignore leaves the deletion uncommitted, the
rename makes the same `D`+`??` shape, and the pairing is content-based either way. Tests:
`an_external_rename_commits_as_a_rename_and_rescues_nothing`.

### Item 13 — the margins reach the hidden markers (done)

`EditorTextLayout::block_edge_for_pointer` classifies a pointer against the painted glyph band:
[`PointerEdge::Before`] left of every glyph on the **first** visual row, [`PointerEdge::After`]
right of every glyph on the **last**, `Within` otherwise — including a margin click beside a
*continuation* row, where the interior hit test's own row clamping is already the answer a text
editor gives. A shaped row is one visual row by construction, so it is both first and last; a
wrapped row's band ends at the difference of its two boundary x values, the geometry
`range_row_rects` already paints outlines with.

The decision itself is a pure function (`pointer_source_offset`) tested without a text system:
`Before` → `block.source.start`, `After` → `block.source.end`, `Within` → the ordinary
`visible_byte_to_source` path. So for `**Proxy**` a click in the left margin finally lands on
source 0 and one past the word on source 9 — the positions the clamped hit test could never
produce.

Rendered table cells are measured with [`PointerScope::Segment`], which skips the edge rule: a
pointer outside a cell's glyphs is still *between* the block's glyphs (the neighbouring cells are
painted beside it), and a divider click must stay inside the column the reader aimed at. The
task-marker rule keeps its precedence — a click left of a task body still reaches the checkbox,
because that earlier rule was requested for exactly that region.

### Item 14 — a start behind a pause is a stray, not a resume (done)

`ReadAloudState::started` used to set `audible = true` and leave the status at `Paused` for a
`Started` that arrived behind a pause — the exact shape of "the paused plan starts playing by
itself". It now returns a [`StartedDecision`]: `Adopted` only when the reader actually has audio
going; `StrayWhilePaused` when a same-generation start arrives while the status is `Paused` —
**any** chunk of that generation, because audio the reader never asked for is stray wherever in the
plan it claims to be; `Ignored` for everything stale.

The caller answers the stray by **re-asserting the pause** (`read_aloud_worker.pause()`): the
worker's paused flag lost a race somewhere, and `pause_worker` is the one place that both kills a
live player and re-arms the flag — recording where the stray had got to, so a later resume rebuilds
from there. The UI keeps saying Paused throughout, and the refusal never arms a silent resume: the
next resume is the reader's, and it goes through `Preparing` because nothing is audible yet. Tests:
`a_start_behind_a_pause_is_refused_not_adopted`,
`a_stray_start_of_any_chunk_behind_a_pause_is_refused`.



## Check log

Filled in as the gates run.
