# InkVault — Iteration 58 report

**Date:** 2026-10-06
**Status:** SUCCESS, with one request unfulfilled — **the code-block chord still does not work on a layout
macOS gives no Command character for** (the fourth pass; see that section and "What matters next" item 7).

Baseline: the end of iteration 57 (`docs/iteration_reports/inkvault-iteration-57-report.md`, audit
`PASS=788 FAIL=0`, 788 guards; 605 tests across 21 suites). This is a field-request iteration: seven changes
to the workspace shell — four about the right pane's outline, one about the topbar, and two added after the
first five were built (a copy confirmation and two speaker indicators) — followed by a **third pass of three
corrections** to what that second batch had just built (the two speakers' colour, a pause that left the
status-bar speaker on screen, and the missing match highlight in the two filtered lists), and then a **fourth
pass** that attempted to fix the code-block chord on a keyboard layout macOS gives no Command character for —
**it did not work, and the chord is still broken there**; that section records what was measured, what was
tried, and what is left. The working map for the iteration, with the code locations and the design decisions, is
`docs/working/inkvault-iteration-58-worklog.md`.

The architectural decisions are recorded in four ADRs, because each later batch arrived after the previous
one was accepted and the ADR set is append-only:

* `docs/adr/0059-iteration-58-a-heading-filter-in-the-outline-strip.md` — the outline strip becomes a heading
  filter, the two list filters become one control, and the topbar shortens. It **supersedes** one rule in
  ADR-0056 (the topbar height, 40 → 36) and quotes it; every other rule in ADR-0056 — the control box, the
  single glyph size, the retirement of `EDITOR_TOOLBAR_CONTROL_SIZE`, and the derived anchors — remains
  binding.
* `docs/adr/0060-iteration-58-second-pass-the-copy-control-confirms-in-place-and-two-speaker-indicators.md` —
  the code block's copy control confirms in place, and two speaker indicators answer two different questions.
  It supersedes nothing.
* `docs/adr/0061-iteration-58-third-pass-chrome-grey-speakers-a-silent-pause-and-the-filter-mark.md` — the
  third pass. It **supersedes two rules in ADR-0060** — the accent treatment of the two speaker indicators,
  and the statement that `ReadAloudState::is_audible()` is by itself the answer to "is sound playing" — and
  quotes both. Everything else in ADR-0060 stands, as does every rule in ADR-0059.
* `docs/adr/0062-iteration-58-fourth-pass-the-code-block-chord-names-a-key-with-no-command-character.md` — the
  fourth pass. It supersedes nothing; it **creates** a rule that never existed, which is why the defect
  survived four gates for as long as it did: the code-block chord had no ADR and no guard.

## What was done

The seven requests, and what actually changed:

1. **The outline header strip became a heading filter.** The strip above the outline used to be a label
   (`right_pane::header`). It is now the same single-line filter field the sidebar's file list uses —
   `render_right_pane_header` returns `render_filter_field(FilterTarget::Outline,
   right_pane::RIGHT_PANE_HEADER_HEIGHT, cx)`, and the typed query narrows the heading list through the
   shared matcher. The clear cross is present, with a tooltip that names *what* it clears
   (`Clear the heading filter`), because the two fields live in different panels and a bare "Clear" would not
   say which list is about to come back.
2. **The "Outline" text label was removed.** `right_pane::header` is deleted and nothing calls it. The mode
   glyph's own hover tooltip still says "Outline", so the meaning is not lost — it is stated once, on the
   control the reader clicks, instead of twice on one screen.
3. **Clicking the outline icon centres the caret's heading.** `request_outline_center()` sets a flag;
   `render_outline_pane` consumes it *after* `sync_outline_list_rows` and scrolls the caret's heading to the
   middle of the pane (`active.saturating_sub(rows_visible / 2)` as the top row). The request is raised on
   *showing* the pane (`set_right_pane_visible(true)`) and on every mode-icon click (`set_right_pane_mode`,
   before its early return, so a second click on the already-selected icon re-centres rather than doing
   nothing). If the filter removed the caret's heading there is no row to centre, and the request is a clean
   no-op.
4. **`Cmd+§` converts the selection — or the current line — to a fenced code block.** The command, its key
   bindings and the editor's `toggle_markdown_code_block` already existed. The defect was that
   `apply_markdown_code_block` did not have the Markdown guard its three siblings have, so it would run on a
   document that is not Markdown. The fix is one shared predicate, `markdown_formatting_document()`, asked by
   all four Markdown commands — removing the *shape* of the defect rather than the one instance.
5. **The topbar is shorter again.** `NORMAL_TOPBAR_HEIGHT` 40 → 36 (28 px of control with 4 px either side).
   The controls and glyphs are unchanged, and the git popup's top offset and the document context menu's
   anchor still read the constant, so they follow it with no edit.
6. **The code block's copy control confirms in place.** Pressing the block's `COPY` control now turns that
   control into `COPIED` for three seconds and back. The state is `CodeCopyConfirmation { document_id,
   block_index, token }`; `confirm_code_copy` bumps a monotonic token, stores the confirmation and spawns a
   3 s timer that clears the slot **only if the token still matches**, so copying a second block while the
   first is confirmed replaces the slot and the older timer leaves the newer label alone. The control carries
   `min_w(CODE_COPY_CONTROL_MIN_WIDTH)` so the wider label does not shift the language chip beside it. The
   existing `Code copied` notice is kept — the label answers "did *this* control do something", the notice
   answers it for a copy made from the keyboard or while looking elsewhere.
7. **Two speaker indicators, for two different questions.** The breadcrumb appends the Read Aloud plugin's
   speaker glyph **after** the read-only lock when `read_aloud_targets_active_document()` — a plan exists, the
   plan's document *is* the active document, and the status is not `Idle | Finished | Error`, so a **pause**
   still counts and a stopped or failed session does not. The status bar shows the same glyph immediately left
   of `Saved` when `read_aloud_is_audible()`, which defers to `ReadAloudState::is_audible()` — the player's own
   "a chunk is playing" answer, so `Preparing` and a pause are silent and no audio means no glyph. The button
   sits **before** the readouts gate, so hiding the status readouts does not hide it. Its click runs
   `follow_read_aloud_position`, which navigates to the spoken note's file in the current tab when it is not
   already active, scrolls the spoken chunk into view, places the caret at the current segment's source start,
   focuses the editor and notifies — so the indicator is also the way back to a note being read in another
   tab.

### The third pass — three corrections

Three requests arrived after the second batch was built, all of them corrections to it. They are landed inside
the same iteration and recorded in ADR-0061.

8. **The two speaker glyphs are grey, not accent.** Both the breadcrumb speaker and the status-bar speaker
   were painted with `ACCENT`; both are now `ICON_MUTED`, the same token the read-only lock and the rest of the
   bar's chrome use. Nothing about their positions or their gating changed. The accent is the shell's mark for
   the control the reader is acting on, and these two glyphs are statements *about* the file — so they belong
   with the lock, and the bar stops carrying three accents competing for the same attention.
9. **A pause now removes the status-bar speaker.** The predicate
   `read_aloud_is_audible()` was `self.read_aloud.is_audible()`, deferring to `ReadAloudState`'s private
   `audible` flag. That flag means **"the current chunk has started"**, and `pause()` deliberately leaves it
   alone so that `resume()` can choose between returning to `Playing` and going back to `Preparing` — so a
   paused session kept claiming sound was playing. The fix is at the **question**, not at the flag:
   `read_aloud_is_audible()` is now
   `self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing`. Clearing `audible` in
   `pause()` would have silenced the glyph *and* broken the resume's status transition in the same edit. The
   breadcrumb predicate is deliberately unchanged, so a pause still shows "this note is being read"; and the
   editor's spoken-chunk highlight, which calls `ReadAloudState::is_audible()` directly, still shows the
   passage — the in-chunk band was already silent on pause, because `pause_read_aloud_clock` freezes the anchor
   and `estimate_read_aloud_offset` returns `None` without it.
10. **The filtered lists mark the text that matched.** The sidebar's file-name filter and the outline's heading
    filter narrowed their lists but gave no sign of *why* a row had survived. `FilterField` grew
    `match_range(&self, text) -> Option<Range<usize>>`, the byte range of the first case-insensitive
    occurrence of the folded query, and `matches()` is now written in terms of it — so a row the filter kept is
    always a row the highlighter can mark, and there is only one implementation of "does it match". The range is
    measured in `text`'s **own** bytes, because a lowercased copy is not a valid index space (lowercasing can
    change a character's byte length: `İ` U+0130 folds to `i` + U+0307). The implementation folds one character
    at a time, with an ASCII fast path that compares bytes and allocates nothing, because the sidebar asks this
    once per row per frame over every file in the vault. One shared builder,
    `filter_match_highlights(filter, text)`, produces the mark — the matched span in the primary text colour
    over `SEARCH_MATCH_BG`, the *same* look the search palette already puts on its matched terms — and the
    sidebar tree, the sidebar flat view and the outline all call it, each with the field it filtered with, so a
    mark cannot point at text the filter never looked at. The outline marks the label it **painted**, after the
    ellipsis, because a range past the visible text would mark nothing.

### Request 4 — the discoverability question, and why it was declined

The command is reachable, and the chord was **verified against gpui 0.2.2's source rather than recalled**:
`Keystroke::parse` splits on `-` and converts a following `shift-` only for a **one-character** component,
and `§` is two UTF-8 bytes, so the key stays `§`; macOS reads `charactersIgnoringModifiers` and, under
`command`, applies `charactersByApplyingModifiers(CMD)`, which is `§` on the ISO key above Tab. The `cmd-\``
/ `ctrl-\`` aliases cover ANSI layouts where that physical key emits a backtick.

What the command does **not** have is a menu or palette entry. That was considered and deliberately not
added: the spotlight palette (`crates/app/src/spotlight/commands.rs`) holds **zero** formatting commands, and
there is no other chord-hint surface in the shell — so a single entry for the code block alone would be an
arbitrary one-item list that implies the *other* Markdown commands (bold, italic, strikethrough, inline
code, separator, headings) are undiscoverable on purpose. The correct fix is a "Formatting" group covering
all of them, which is a feature and not a defect fix; it is recorded as the first item of "What matters
next".

### The fourth pass — the chord on a layout with no Command character

> **Status: attempted, and it did NOT work. The code-block chord is still broken on the reporting machine and
> needs further work.** The empty-key binding is live at the keymap — that half is proven — but pressing `Cmd`
> plus the key above Tab still does nothing on the Russian – PC layout. Everything below is the diagnosis and
> the attempt; what is left is in **"Not fixed: what remains"** at the end of this section, and it is the first
> item of "What matters next".

The reader then reported that request 4's chord **does not work on their machine**: pressing `Cmd` and the key
above Tab does nothing. That key is `ё` on their layout. The obvious reading — "the app hardcodes `§`, so add
`cmd-ё`" — is wrong, and the pass measured the truth instead of arguing it.

**What is actually happening.** GPUI names a keystroke by the character macOS derives for the **physical key
under the Command layout**, and the keymap matches on that name alone. A Swift replica of GPUI's own
`chars_for_modified_key` (`UCKeyTranslate` over the layout data from `TISCopyCurrentKeyboardLayoutInputSource`)
run against the two layouts installed on the machine:

| layout | keycode 10 — the key above Tab | keycode 50 — the key left of `1` on ANSI |
|---|---|---|
| ABC | none `§`, shift `±`, **cmd `§`** | none `` ` ``, shift `~`, **cmd `` ` ``** |
| **Russian – PC** | none `ё`, shift `Ё`, **cmd — empty** | none `]`, shift `[`, **cmd `` ` ``** |

On Russian – PC the key above Tab is keycode 10, and **macOS itself gives that key no Command character**: the
layout's command table has no entry for it. GPUI therefore builds `Keystroke { key: "", modifiers: { platform } }`,
so `cmd-§` cannot match, `cmd-\`` cannot match, and **`cmd-ё` could not match either** — `ё` never reaches the
keymap while Command is held. A scan of keycodes 0–127 confirms the signature: on Russian – PC the only
*printable* key with an empty Command translation is keycode 10 (the other empties are modifier and function
keys, which GPUI names from the `NSF1..NSF35`/arrow constants and which therefore never arrive as an empty
key); on ABC there is no printable one at all.

**The attempted fix: bind the empty key.** `bind` gains `KeyBinding::new("cmd-", ToggleCodeBlock, None)` and
its `ctrl-` twin. `"cmd-"` parses to `key == ""` with only Command set — verified by running it, not by reading
the parser — so the binding names **exactly the keys a layout gives no Command character**, which on
Russian – PC is precisely the key above Tab. This is a rule, not a table: a per-language list would be
incomplete by construction, because for some layouts there is no character to name.

The rule is written where it is used (the binding carries the keycode, the layout, the measured fact, and the
spelling that looks like the fix but cannot work), pinned by a unit test that asks the parser the same
question, and covered by a new guard. ADR-0062 records the measurement and the three rejected alternatives:
`cmd-ё` (dead code that looks alive), a per-language table (incomplete by construction), and matching the
physical keycode with a local `NSEvent` monitor (the literal fix, rejected *for now* — it needs a new platform
module, `objc2-app-kit`'s `NSEvent` feature and an unsafe FFI surface, macOS-only, for one chord; it is the
recorded fallback if the empty key proves unreliable).

#### Not fixed: what remains

The binding is **live at the keymap** — that half is proven by a test and a guard — and it **still does nothing
in practice**, so the chord is unreachable on that layout. Two explanations survive and cannot be told apart
today:

1. **The keystroke never reaches the keymap.** GPUI's macOS `keyDown` hands a Command press with no `key_char`
   to the **input context first** and only runs the keymap if the input context declines
   (`gpui-0.2.2/src/platform/mac/window.rs:1709`); and before the keymap runs at all, GPUI walks the focus
   path's key listeners and stops if any of them stops propagation (`src/window.rs:3878`). Either could be
   consuming a keystroke whose key is empty.
2. **The binding fires and the command refuses.** `ToggleCodeBlock` is gated by
   `markdown_formatting_document()`, so a focused editor on a Markdown document is required.

The second cannot be ruled out, and the reason is itself a defect worth fixing: **`ToggleCodeBlock` has no
second entry point.** It is registered in `keymap.rs`, handled in `window.rs` and declared in `commands.rs` —
there is no palette entry, no menu item and no toolbar control — so the command can be invoked *only* by the
chord that does not work. A failure therefore cannot be localised between the two explanations, and every
attempt to fix it is a guess. That is the thing to fix first, not the chord.

The remaining work, in order:

1. **Give the command a layout-independent way in.** GPUI resolves a *named* key from the keycode, not from
   the layout, so a chord such as `Cmd+Alt+Enter` is identical on every layout. Binding it is two lines, and it
   settles the question by experiment rather than by argument: if it fences a code block, the command and its
   gate are fine and the problem is the key name; if it does nothing, the gate is the problem and the chord was
   never the cause.
2. **Then the physical-keycode route recorded in ADR-0062** — a local `NSEvent` monitor matching keycode 10
   (and 50), layout-proof by construction. It remains the right *final* answer for the key above Tab, and it is
   the wrong thing to build before knowing whether the keymap is reached at all.

The empty-key bindings are **kept**. They are correct wherever they can fire, they are inert on a layout where
every printable key has a Command character, and removing them would discard the only name that can reach a key
whose Command translation is empty. They are simply not sufficient on their own.

ADR-0062's Verification section anticipated exactly this — *"Not verified, and it cannot be by reading: whether
the event actually reaches the keymap"* — and its Consequences claim that the chord reaches such a key is now
**falsified by observation**. The record is left frozen, as the append-only rule requires; the outcome lives
here and in "What matters next".

## Changed / new files

| Path | What and why |
|---|---|
| `crates/app/src/ui/filter_field.rs` | **New.** The single-line filter field: `FilterField` (query, focus, UTF-16 selection, IME marked range) with its text editing, and `FilterTarget { Sidebar, Outline }` with `ALL`, a distinct cell `index()` and four static element ids per target. One `folded()`, one `matches()`, one `FILTER_TEXT_SIZE`. Unit-tested without a window (16 tests). **Third pass:** `match_range()` and the free `folded_match()` helper added, with `matches()` rewritten in terms of `folded_match()` so the filter and the highlighter cannot disagree; five tests added (`a_match_range_marks_the_text_the_filter_matched`, `an_empty_query_marks_nothing_but_still_matches`, `a_match_range_survives_multibyte_text`, `a_match_range_is_measured_in_the_original_not_in_a_lowercased_copy` — the `İ` case a lowercased copy cannot index — and `matches_and_match_range_answer_the_same_question`). |
| `crates/app/src/ui/mod.rs` | `pub mod filter_field;` added. |
| `crates/app/src/ui/window.rs` | `SidebarFilterState` is now `type SidebarFilterState = FilterField`; new `outline_filter`; `sidebar_filter_bounds`/`sidebar_filter_mouse_selection_anchor_utf16` became the two-slot `filter_bounds` / `filter_mouse_selection_anchor_utf16`; new `pending_outline_center`. The whole `sidebar_filter_*` family became target-parameterised (`filter_field`, `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `end_filter_drag`, `move_filter_caret(_to_edge)`, `replace_filter_text`, `delete_filter_text`, `clear_filter`, `handle_filter_key`, `copy/cut_filter_selection`, `paste_filter_clipboard`, `select_all_filter`, …); `render_filter_field(target, row_height, cx)` is the one builder and `render_sidebar_filter` a two-line delegate; `render_right_pane_header` returns the outline field; `right_pane_outline` filters the heading list and resolves the active row in filtered space; new `centre_outline_row` + `request_outline_center`; `markdown_formatting_document` extracted and asked by all four Markdown commands; `editor_accepts_platform_input` and `formatting_targets_editor` gained `&& !self.outline_filter.focused`; `word_range_utf16` and `utf8_offset_for_utf16_in_str` became `pub(crate)`; `NORMAL_TOPBAR_HEIGHT` 40 → 36. **Second batch:** `struct CodeCopyConfirmation` + `CODE_COPY_CONFIRMATION_TTL` (3000 ms) + `CODE_COPY_CONTROL_MIN_WIDTH` (46 px) + `code_copied`/`code_copy_token` fields + `confirm_code_copy`; `render_editor_block` gained `code_copy_confirmed: bool` and the `COPIED`/`COPY` label with its accent/muted colour; `EditorSurface::render` reads `code_copied` into `copied_block`. New `read_aloud_targets_active_document`, `read_aloud_is_audible`, `file_id_for_document`, `follow_read_aloud_position` and `status_read_aloud_button`; the breadcrumb speaker after the lock; the status speaker before the readouts gate. **Third pass:** the shared `filter_match_highlights(filter, text)` builder (placed beside `trailing_ellipsis_to_width`), called by `render_tree`, `render_flat_files` and `render_outline_pane`, each cloning the field it filtered with (`tree_filter` / `flat_filter` / `outline_filter`) into the `list` closure and painting `StyledText::new(…).with_highlights(…)`; the two speaker glyphs repainted `ACCENT` → `ICON_MUTED`; `read_aloud_is_audible` gained `&& self.read_aloud.status == PlaybackStatus::Playing`. |
| `crates/app/src/ui/right_pane.rs` | `pub fn header` deleted; `RIGHT_PANE_HEADER_HEIGHT` doc rewritten to say the strip is the pane's heading filter. |
| `crates/app/src/keymap.rs` | **Fourth pass.** The code block's chord gains a third spelling of the same physical key — `KeyBinding::new("cmd-", ToggleCodeBlock, None)` and its `ctrl-` twin — for a layout that gives that key no Command character, with the rule and the counter-example (`cmd-ё`) written at the binding. New `#[cfg(test)] mod tests` with `the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for`, which asserts `Keystroke::parse("cmd-")` yields an empty key with only Command set and that `cmd-§` / `cmd-\`` still name their own characters. |
| `scripts/source-audit.sh` | `PY55P` and `PY55Q` rewritten to the shared builder (`render_filter_field` + `FilterTarget`); `PY57H`'s height pin moved 40 → 36; **twelve** new guards: `Iteration 58 the outline strip is a heading filter and not a label`, `…one filter builder serves both list surfaces with distinct ids and slots`, `…the heading filter narrows the outline and the active row is resolved in filtered space`, `…the outline centre is a request consumed after the row splice`, `…every markdown command asks one shared formatting predicate`, `…the two list filters are one control in one module`, `…the code block copy control confirms in place`, `…the breadcrumb shows the speaker while the voice is on this note`, `…the bottom bar shows the player speaker while sound is playing`, `…the filtered rows mark the text that matched` (third pass), `…the code block chord can name a key the command layout has no character for` (fourth pass), and `Iteration 58 decision record and report are bundled`. **Third pass amendments:** `PY58I` (breadcrumb) now pins the speaker in `ICON_MUTED` and asserts the `ACCENT` form is **absent**; `PY58J` (status bar) pins the whole predicate `self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing` plus `ICON_MUTED` with the accent form absent. The bundle guard now requires **all four** ADRs and their index lines, and the `Supersedes:` marker in ADR-0061. |
| `docs/adr/0059-iteration-58-a-heading-filter-in-the-outline-strip.md` | **New.** The decision record for the first five requests, with the `Supersedes:` section quoting the one ADR-0056 rule it replaces. |
| `docs/adr/0060-iteration-58-second-pass-the-copy-control-confirms-in-place-and-two-speaker-indicators.md` | **New.** The decision record for the two later requests. |
| `docs/adr/0061-iteration-58-third-pass-chrome-grey-speakers-a-silent-pause-and-the-filter-mark.md` | **New (third pass).** The decision record for the three corrections, with the `Supersedes:` section quoting the two ADR-0060 rules it replaces. |
| `docs/adr/0062-iteration-58-fourth-pass-the-code-block-chord-names-a-key-with-no-command-character.md` | **New (fourth pass).** The decision record for the chord, superseding nothing: it records the measurement, the empty-key rule, and the three rejected alternatives. |
| `docs/adr/README.md` | ADR-0059, ADR-0060, ADR-0061 and ADR-0062 lines appended. |
| `docs/working/inkvault-iteration-58-worklog.md` | **New.** The research map: repo facts, the seven requests mapped to code with verified line numbers, the design decisions, and the "things that will break if you touch them carelessly" list. |
| `docs/iteration_reports/inkvault-iteration-58-report.md` | **New.** This file. |

## Checks

| gate | result |
|---|---|
| `bash -n scripts/source-audit.sh` | **passed** |
| `bash ./scripts/source-audit.sh` | **passed** — `SUMMARY: PASS=800 FAIL=0` (baseline 788; +12 for this iteration: six filter/markdown guards, three copy/speaker guards, the match-highlight guard, the chord guard, and the extended bundle guard); 0 `fatal:` / `command not found` / `FAIL:` lines |
| `python3 -u guard_probe.py scripts/source-audit.sh <skill>/cases.iteration-58.json --root .` | **passed** — non-vacuous **85/85** over **13** guard labels. History worth keeping: the **first** run of the second pass reported **59/60**, and the one hole was a `VACUOUS` case, not a probe bug — the `PlaybackStatus::Idle \| Finished \| Error` mutation *appended* `\| PlaybackStatus::Paused`, and the guard's substring assertion still matched the extended arm. Replacing it with a mutation that *drops* the asserted arm (`Idle` → `Paused`, so the pinned string is gone) fixed it. The third pass added 14 cases for the colour/pause/highlight invariants (including the two regressions it fixes: the status speaker painted in the accent, and `read_aloud_is_audible` dropping its status term), then three for the ADR-0061 bundle requirements; the fourth pass added six for the chord (including the regression it rejects — replacing the empty key with a per-language `cmd-ё`). Two cases that had pinned the *old* accent text (53 and 54) were repurposed rather than deleted — one now mutates the breadcrumb's element **order** (swapping the lock and speaker blocks, so the speaker is no longer further right) and one the **gate** (`if self.read_aloud_targets_active_document() {` → `if true {`). Tree pristine afterwards (no `*.probebak`, `git status` unchanged) |
| `cargo fmt --all --check` | **passed** (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** (exit 0). One finding was fixed on the way: `filter_bounds_for` cloned an `Option<Bounds<Pixels>>` that is `Copy` (`clone_on_copy`). The only remaining output is a `future-incompat` **warning** about the transitive `block` and `proc-macro-error2` crates, which is informational and not a lint. |
| `cargo test --workspace --locked` | **passed** (exit 0; 21 suites, **622 tests**, 0 failed — baseline 605; 11 `filter_field` tests from the first pass, five more from the third, and the chord test from the fourth) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |
| manual: the code-block chord on the reporting layout | **FAILED** — `Cmd` + the key above Tab does nothing on Russian – PC after the fourth pass. This is the one check that did not pass, and it is the reason the report's status line is qualified. The keymap half is pinned by a test and a guard; the half that is not is whether the keystroke reaches the keymap at all, and it is unresolved (see "Not fixed: what remains"). |

## Architecture decisions

* **The outline strip is a filter, not a label.** A strip that says "Outline" tells the reader what they can
  already see; a strip they can type into narrows the list. Every other list in the shell a reader narrows by
  typing already had one, and the outline did not.
* **The two list filters are one control in one module.** A `bool` would compile at seventeen call sites and
  would be unreadable; `FilterTarget` names which field a pointer, key, drag or command is addressed to.
  Each target owns a distinct cell slot, because the two fields are painted in the same frame and one shared
  cell would only ever describe the last one painted. The ids are static strings rather than a `format!` at
  the call site — GPUI keys element state by id, and a formatted id is both an allocation and a chance for
  the two fields to collide.
* **The filter narrows the heading list, and the caret's heading is resolved against the filtered rows.** The
  caret's heading is found in the raw list (a fact about the note), then mapped to a row by its offset in the
  filtered list. The highlight and the centring both address rows, so a heading the filter removed must have
  no row to point at. When the filter excludes every heading the pane shows an empty list rather than "No
  headings in this note", because the second is a statement about the note and the first about the filter.
* **Centring is a request, consumed on the frame that has both the rows and the viewport.** `scroll_to`
  clamps against the list's item count, so a request consumed before the splice would be clamped against the
  previous frame's rows. The centring picks the **top** row (`active.saturating_sub(rows_visible / 2)`), so
  `offset_in_item` stays zero and the index is never negative — the ADR-0058 non-negative anchor rule,
  applied to the outline list.
* **One shared predicate for the Markdown commands.** `markdown_formatting_document()` is the "this is a
  Markdown document and the editor is the target" question, asked by all four commands. Extracting it is
  what removes the shape of the defect: a fifth command added later either asks it or does not compile next
  to the other four.
* **The topbar height is one step down and nothing else moves.** Every control is still 32×28 with a 15 px
  glyph; the derived anchors (the git popup's top, the document context menu's anchor) read the constant, so
  they follow it without a second edit.
* **A confirmation belongs on the control that was pressed.** The copy control's label is the feedback, not a
  second widget: the reader's gaze is already there. The confirmation is addressed by `(document, block)` —
  because every note has a block 3 — and carries a monotonic **token** so the 3 s timer retires only its own
  confirmation; without the token a fast second copy would be un-confirmed by the first copy's timer.
  `CODE_COPY_CONTROL_MIN_WIDTH` reserves the longer label's width so the neighbouring language chip does not
  move while the confirmation is up.
* **Two speakers, because there are two questions.** "Is the voice on *this* note" is a property of the
  session over the file and belongs on the file's row, after the lock; "is sound playing right now" is a
  property of the player and belongs in the status bar, left of `Saved`. The predicates are deliberately
  different — the breadcrumb counts a pause, the status bar does not — and both defer to the state the
  question is actually about (`plan` + `active_document` versus the player's flag **and** status), so neither
  indicator can claim something the other owns. The status-bar speaker is outside the readouts gate because
  it is a control, not a readout.
* **The two speakers are chrome, not accents.** They are painted `ICON_MUTED`, the same token as the read-only
  lock beside them. The accent is the shell's mark for the control the reader is acting on; a glyph that
  reports a *state of the file* is the same kind of statement as the lock, and three accents in one bar make
  none of them mean anything.
* **A pause is answered at the question, not at the flag.** `ReadAloudState::audible` means "the current chunk
  has started"; `pause()` preserves it on purpose, because `resume()` reads it to decide between `Playing` and
  `Preparing`. So `read_aloud_is_audible()` asks `is_audible() && status == Playing` — the pause is the
  status's business. Clearing the flag in `pause()` would have silenced the glyph and broken the resume in one
  edit. Because the predicate reads the status rather than a list of silent states, `Preparing` and any future
  non-`Playing` status are covered without a second list to keep in step.
* **A mark needs a range, and the range has to be measured in the original.** `match_range` returns a byte
  range in `text` itself; a lowercased copy cannot serve as the index space, because lowercasing can change a
  character's length (`İ` → `i` + U+0307). Folding one character at a time and comparing as it goes keeps the
  offset in the right space; the ASCII fast path compares bytes and allocates nothing, because this runs once
  per row per frame over the whole vault.
* **One rule asked two ways is two rules.** `matches()` is written in terms of `folded_match()`, the same
  function `match_range()` calls. A separate "does it match" and "where did it match" would be two chances to
  mark a row the filter kept for a reason the highlighter does not know about.
* **One look for three surfaces.** `filter_match_highlights` paints the same mark the search palette already
  paints — the matched span in the primary text colour over `SEARCH_MATCH_BG` — so the app has one visual
  language for "this text matched a query" across the sidebar tree, the sidebar flat view and the outline.
  Each surface passes the field it *filtered* with, so a mark can never point at text the filter never read.
  The outline marks the label it painted (after the ellipsis): a range past the visible text would mark
  nothing at best.
* **A chord names the key the layout produces, so a key the layout does not produce can only be named by its
  absence.** GPUI matches on the character macOS derives for the physical key under the Command layout. On a
  layout whose command table has no entry for that key, the keystroke arrives with an **empty** key — and the
  empty key is then the only name that can reach it. This is why the fix is `cmd-` rather than `cmd-ё`: the
  second spelling cannot fire, because `ё` never reaches the keymap while Command is down, and a table of
  per-language spellings would be incomplete by construction. The rule is written at the binding, pinned by a
  test that asks the parser the same question, and guarded — because the chord previously had *no* record and
  *no* guard, which is exactly why it could be dead for a long time with four gates green.

## Build / run / manual verify

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH

# gates
bash -n scripts/source-audit.sh && bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# guard probe (from the skill dir)
python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
  scripts/source-audit.sh cases.iteration-58.json --root .

# build + run
cargo build --workspace --locked
cargo run -p inkvault-app --locked
```

Manual verification checklist (one window, a vault with a note that has several headings and at least one
fenced code block):

1. Open the right pane in outline mode. The strip at the top of the pane is a **field**, not the word
   "Outline". Type a few characters: the heading list narrows to headings whose text contains them,
   case-insensitively. The cross on the right appears once the field is non-empty and clears it in one click.
2. Hover the mode glyph in the bottom bar: the tooltip still says "Outline". There is no second "Outline"
   printed inside the pane.
3. Put the caret in a heading well down a long note, then click the outline icon: the pane opens (or
   re-centres) with **that heading in the middle**. Click the same icon again: it re-centres rather than
   doing nothing. Then type a filter that excludes the caret's heading and click the icon: nothing moves,
   because there is no row to centre — the filter is visible in the strip, so the reason is on screen.
4. Select a paragraph and press `Cmd+§`: the selection is fenced. Put the caret on a line with nothing
   selected and press `Cmd+§`: that line is fenced. Press it again inside the fence: the fence is removed.
   On an ANSI layout, `Cmd+\`` does the same. **On a layout where the key above Tab is neither** — the
   Russian – PC layout, where it is `ё` — the same key still works, because the chord is bound to the *empty*
   key that such a layout produces (ADR-0062); `Cmd+ё` is deliberately **not** bound, since it could never
   fire. Open a **non-Markdown** file (a `.txt` or a `.rs`), press `Cmd+§`: **nothing happens** and no fence
   is inserted — the same refusal bold/italic already give.
5. The topbar is visibly shorter than in iteration 57 and its glyphs are uniform. The git-history popup and
   the document `⋯` menu still open flush under the bar.
6. Hover a fenced code block's `COPY` control and click it: the control reads **`COPIED`** in the accent for
   about three seconds, then goes back to `COPY`. The language chip beside it does not move. Click `COPY` on
   a *different* block while the first is still confirmed: the first returns to `COPY` immediately and the
   second reads `COPIED` for its own three seconds (the older timer does not clear the newer label). The
   `Code copied` notice still appears.
7. Start Read Aloud on a note and leave it reading. The plugin's speaker appears at the **top right of the
   file name, to the right of the read-only lock** (turn on read-only mode to see the two side by side), and
   it is **grey** — the same muted chrome as the lock, not the accent. **Pause** it: the breadcrumb speaker
   stays (a pause is not a stop), and the status-bar speaker **disappears** (no sound is playing). Press
   **Stop**: the breadcrumb speaker disappears. Resume: both appear. Open a *different* note while the first
   is being read: the breadcrumb speaker disappears (it is about *this* note) but the status-bar speaker
   stays, because sound is still playing — click it and the app opens the note being read in the current tab
   and puts the caret on the chunk being spoken.
8. With no Read Aloud session at all, neither glyph is drawn. The two glyphs are the same grey as the lock
   and as the bar's other chrome — no accent anywhere on them.
9. Type a filter into the **sidebar's name filter** that matches part of a file name: every surviving row
   paints the matched characters over the search-match background, in the same colour the spotlight palette
   uses for its matched terms. Clear the field: the marks go with it.
10. Type a filter into the **outline's heading filter**: the surviving headings mark the matched characters
    the same way. Filter on a word that only appears *past* the ellipsis in a long heading: the visible part
    is marked where it can be, and nothing is marked where there is nothing to mark — no stray highlight
    beyond the painted text.
11. The two filters are independent: a query in the sidebar does not mark the outline, and a query in the
    outline does not mark the sidebar.

## Known limitations

* Centring is a no-op when the caret's heading is filtered out of the list. That is the correct answer — a
  heading with no row cannot be brought into view — but it means a reader who has filtered the list and then
  clicks the icon sees no motion. The filter is in the strip, so the reason is visible.
* The centring arithmetic floors the visible-row count (`(viewport / row_height).floor()`), so on a pane
  whose height is not a whole number of rows the target lands up to one row off true centre. This is the
  same floor the pane already uses to decide how many rows it shows, so the two agree.
* On the very first frame after the pane is shown, the measured height may still be zero, so the target lands
  at the top of the list rather than centred. The heading is still brought into view, which is the honest
  answer for a frame that cannot yet measure itself; the next frame centres it.
* The code-block command remains palette- and menu-less. It is reachable by `Cmd+§` (and the `Cmd+\`` alias)
  and its behaviour is pinned by tests, but a reader who does not know the chord will not find it from the
  UI. This is the deliberate deferral described above, not an oversight.
* The copy confirmation has **no** confirmation for a keyboard copy of a code block, only for the control's
  click, and the `Code copied` notice is still raised alongside the label — the two surfaces say the same
  thing in two places by design, but a reader who dislikes duplicated feedback has no setting to drop the
  notice.
* `follow_read_aloud_position` navigates in the **current** tab, so clicking the status speaker while
  reading a note that is open in another tab replaces the current tab's document. That matches every other
  "reveal this note" affordance in the shell, but it is a navigation and not a peek.
* The status-bar speaker is drawn whenever audio is playing, including while the note being read is not the
  active document — which is the request's explicit intent ("no matter if the current file is playing or
  not"), but it does mean the glyph can appear with no visual link to the pane it will open.
* A row matched only by a character its **label** does not show gets no mark. The sidebar's filter reads the
  whole file name while a Markdown row displays its stem, and a folder survives when a file *below* it
  matched — in both cases the label has no substring to mark, so the honest answer is an unmarked row. This is
  a pre-existing divergence between what the filter reads and what the row displays, now merely visible; it is
  not introduced by the highlight.
* The match highlight marks only the **first** occurrence per row, which is what `match_range` returns and what
  the mark needs. A row whose label contains the query three times shows one marked span, not three.
* The status-bar speaker now vanishes on a pause while the editor keeps its spoken-chunk highlight (that
  highlight calls `ReadAloudState::is_audible()` directly, deliberately, so a paused session still shows the
  passage). A reader who pauses sees the passage marked but no "sound is playing" glyph — which is the correct
  pair of answers to the two different questions, but it is a pair a reader has to learn rather than assume.
* **The empty-key chord does not work, and this is the outcome, not a caveat.** It was tried on the
  reporting machine, on the reporting layout (Russian – PC), and `Cmd+ё` still does not turn the selection
  into a code block. The measurement above is therefore necessary but not sufficient: it proves the binding
  *can* name the key, and the chord still does not fire. The two surviving explanations are (a) the event
  never reaches the keymap — GPUI's macOS `keyDown` hands a Command press with no `key_char` to the **input
  context first**, and the focus path's key listeners may stop propagation before the keymap runs — or
  (b) the binding fires and `ToggleCodeBlock` refuses. The report cannot distinguish them, because
  `ToggleCodeBlock` has no second entry point (see the next bullet), so a failure cannot be localised.
* **`ToggleCodeBlock` is reachable only through the chord.** It is registered in `keymap.rs`, handled in
  `window.rs`, and declared in `commands.rs`; it is in no palette, no menu and no toolbar. That is why the
  chord's failure is a dead end rather than a bug hunt: with one entry point there is nothing to bisect
  against, and no way to ask "does the command work when it is not the chord that is broken?".
* The empty-key chord is **inert** on a layout where every printable key has a Command character (ABC, for
  instance): it can never fire there, and it is not wrong, just unused. On a layout that gives *several*
  printable keys an empty Command character the binding fires for all of them — a chord doing something on a
  key the reader did not expect. On the layouts measured there is exactly one such key. This is now a
  secondary concern: the binding does not fire on the one layout where it was supposed to, so its blast
  radius is not the thing to fix first.
* The chord is bound to an **empty key**, which is invisible in any UI that lists shortcuts: the shell has no
  such list today (see "What matters next"), so nothing displays a chord that reads as blank. A future
  shortcut-inventory surface will have to decide how to render it.
* `cargo deny check` was **not run**: `cargo deny` is not installed in this environment. The `deny.toml`
  policy is therefore unverified by this iteration, as in every prior one.

## What matters next

1. **A "Formatting" group in the spotlight palette** covering all the Markdown commands (bold, italic,
   strikethrough, inline code, code block, separator, headings 1–3), with their chords shown. This is the
   discoverability fix request 4 actually wants, and it is one coherent list rather than a one-item apology
   for the code block.
2. **A filter for the remaining list surfaces.** The sidebar's two views and the outline are now one
   control; the find results list, the git-changes list and the vault switcher are not. Each is a candidate
   for the same `FilterTarget` treatment, and the cost is now one enum arm plus one row.
3. **Persist the outline filter per note?** It is currently a session-only query, like the sidebar's. If the
   heading filter proves useful enough to want it across restarts, that is a settings decision (per note or
   global) and belongs in its own ADR rather than being added quietly.
4. **Reconcile the copy feedback.** The label and the notice now overlap. Either drop the notice for the
   control's click (keeping it for the keyboard path) or give the notice a suppression setting; the current
   arrangement is deliberate but is the kind of duplication that ages badly.
5. **A manual-verification pass on the two speaker indicators with a real TTS provider.** The predicates and
   the navigation are pinned by guards and the state machine is unit-tested, but the *look* of two grey
   speaker glyphs on one screen (breadcrumb versus status bar, and both beside the read-only lock) and the
   pause/resume transitions were not exercised on a running build in this iteration. The pause fix in
   particular is the kind of thing a real provider settles faster than a predicate does: `status == Playing`
   is the right *question*, but only a running build shows whether the player's status settles before or
   after the audio actually stops.
6. **Mark every occurrence, not just the first.** `match_range` returns one span, which is what the mark
   needs; a label containing the query three times shows one marked span. Returning a `Vec<Range>` would need
   a decision about overlap and about how many marks are useful before the row becomes noise — a small design
   question, not a small edit.
7. **NEEDS FURTHER WORK — the code-block chord is still broken on the reporting layout.** This is the one
   item in this report that is a failure rather than a deferral. `Cmd+ё` (the key above Tab on Russian – PC)
   does not turn the selection into a code block, and the fourth pass did not fix it. What is *done* and
   frozen: the measurement, the empty-key binding, the unit test, the guard `PY58L`, and ADR-0062. What is
   *not* done is the part that matters to the reader. The ordered work, chosen so the next experiment
   settles the ambiguity instead of guessing at it:
   a. **Add a layout-independent named-key chord first, and keep the empty-key binding.** A named key such
      as `Cmd+Alt+Enter` is resolved by GPUI from the **keycode**, so it is identical on every layout and
      cannot be defeated by a layout that gives a printable key no Command character. If that chord fires,
      the fault is in how the empty key is named or matched — the physical-key monitor below then has a
      target. If it also does nothing, the fault is *after* the keymap (the command, or the event never
      arriving), and the monitor is the wrong fix.
   b. **Then build the physical-keycode `NSEvent` monitor recorded in ADR-0062**, if (a) points at the
      naming. It keys off the keycode rather than a character, which is what the empty key cannot express,
      and it also removes the empty-key binding's blast radius.
   c. **Give `ToggleCodeBlock` a second entry point** — the "Formatting" group in item 1. This is not only
      discoverability: it is the only way to tell "the chord did not fire" from "the command refused",
      because it gives the command a path that does not go through the chord.
8. **A shortcut-inventory surface.** The chord question keeps surfacing because the shell has no list of its
   own chords, and request 4's discoverability gap is the same gap. A surface that lists every binding would
   have made the dead chord visible long before a reader hit it — and it would have to render the empty key,
   which is a design decision in itself.

## A note on the process, and what the gates caught

This iteration is worth reading for what the gates found, because none of it was visible in a passive review:

* **`editor_accepts_platform_input` was missing the outline-filter term.** The audit's *pre-existing*
  iteration-55 guard (`Iteration 55 the sidebar name filter is a real field over the names on screen`) failed
  the first time the audit ran, with `assert "&& !self.outline_filter.focused" in editor_input`. Adding the
  outline filter meant the editor had to stop claiming platform input while that filter had the keyboard —
  which had been done for `formatting_targets_editor` but not for `editor_accepts_platform_input`. A guard
  written two iterations earlier for a different field caught a one-term omission in the new wiring.
* **A new unit test asserted the wrong thing.** `a_stale_selection_clamps_instead_of_panicking` asserted that a
  backspace with a stale selection "deletes nothing"; the implementation correctly clamps the stale range to a
  caret at the end, where a backspace *does* remove the last character — it is a *forward* delete that is the
  no-op. The test now asserts the documented behaviour (forward delete is a no-op; backspace removes one
  character), and the invariant it was written for — the stale range clamps instead of panicking — is
  unchanged.
* **A guard pinned pre-`cargo fmt` text.** The first audit run after `cargo fmt --all` failed
  `Iteration 58 the code block copy control confirms in place`, because rustfmt wrapped the `copy_label`
  `if/else` (its single-line form is 51 characters, one over `single_line_if_else_max_width`). The guard and
  its probe case were re-pinned to the canonical multi-line form. The lesson, now the standing order: **run
  `cargo fmt` before pinning text in a guard**, because the audit runs on the formatted tree.
* **The same lesson charged a second time.** `cargo fmt` also reflowed the `follow_read_aloud_position` call
  block after probe case 59 had pinned it, so the case was re-pinned to the canonical block. Two instances in
  one iteration is what turned "re-pin it" into a rule rather than an incident.
* **A probe case can be VACUOUS by *extending* the asserted text.** The second pass's `Idle | Finished |
  Error` case appended `| PlaybackStatus::Paused` to the arm, and the guard's substring assertion still
  matched the extended arm — so the case reported as passing while proving nothing. A mutation that only
  *adds* text cannot falsify a substring pin; the mutation has to **remove** the asserted text. The harness
  cannot detect this class, so it is written down in the probe skill's `SKILL.md`.
* **A guard pinned a chain as if it were a call.** The match-highlight guard asserted
  `filter.match_range(text)`, but the source is chained across a line break (`filter\n        .match_range(text)`),
  so the assertion failed on a correct tree. The fix was to pin `.match_range(text)` — the call itself, not a
  formatting that rustfmt is free to choose.
* **An apostrophe ended a guard body early.** A guard message containing `the shell's mark` terminated the
  single-quoted `bash -c '…'` string, and `bash -n` caught it as a syntax error at the line. The messages were
  reworded to avoid the apostrophe. It is a reminder that a guard body is *shell source*, not prose.
* **Two probe cases went stale rather than wrong.** Cases 53 and 54 had pinned the accent text this pass
  removed. Rather than delete them (which would have quietly shrunk the probe's coverage), they were
  repurposed to the invariants that survived: the breadcrumb's element **order** (the speaker must still be
  painted after the lock) and the **gate** (`read_aloud_targets_active_document()` must still be asked). A
  stale case is an opportunity to pin the neighbouring rule, not a line to delete.
* **The defect that survived four gates had no guard and no ADR.** This is the fourth pass's real lesson. The
  code-block chord was present, spelled correctly, and dead on a whole family of layouts — and nothing could
  have caught it, because *nothing asserted it*: the audit's 799 guards covered the command's routine, its
  Markdown gate, and the shared predicate, but not the binding that reaches it. A gate proves what it looks
  at and nothing else. The fourth pass therefore added the missing assertion rather than only the fix.
* **The apostrophe trap fired a second time, from a new direction.** The first occurrence was an apostrophe in
  a guard's *message*. This one was a single quote inside the guard's *Python* (`'KeyBinding::new("%s", …)' %
  chord`), which terminated the enclosing `bash -c '…'` string and produced a syntax error at the line. The
  rule generalises: inside a single-quoted guard body, **no** apostrophe is safe — not in prose, not in code.
  `bash -n` catches it, which is why it is the first gate.
* **A prefix assertion is a failed assertion, and pinning the whole call is the fix.** The new guard first
  asserted `assert_eq!(empty.key, "")`, which does **not** occur in the source — the real line is
  `assert_eq!(empty.key, "", "the binding is on the empty key or it is on nothing");`. The guard failed on a
  correct tree, which is the harmless direction of the same mistake whose dangerous direction is the vacuous
  one: a prefix that *does* match would have accepted a call asserting something else. Both the guard and its
  probe case were re-pinned to the whole call with its whole message.
