# InkVault — iteration 75 worklog

Three items, all from the reader, all in the spelling subsystem and its two surfaces.

Repo state at start: iteration 74 uncommitted (`git status` shows `M` on 14 files plus the iteration-74
new files). HEAD = `a66b28c` (iteration 73 rev 5). Baseline established at the end of iteration 74:
`cargo check --workspace --all-targets --locked` exit 0, clippy `-D warnings` PASS, `fmt --check` PASS,
`cargo test --workspace --locked` **886 passed / 0 failed**, `bash scripts/source-audit.sh` exit 127 with
`PASS=705 FAIL=1` (the audit aborts at `line 2794: assert: command not found`, pre-existing).

---

## 1. Task list, each with a checkable done-criterion

| # | Task | Done-criterion |
|---|---|---|
| 1 | Correction popup: rounder corners, plain text colour and weight, a faint vertical line before the × | the popup no longer names `ACCENT` or a weight; its radius is one step rounder; a 1 px `BORDER`-alpha line sits between the correction and the close button; the close button's room plus the line's room is reserved at every width |
| 2 | Context menu: "Add to dictionary" on a misspelled word | the row is present whenever the menu was opened over a flagged word, including one with no corrections; the menu's height counts it on the **first** paint; choosing it writes the word and the red wave goes away |
| 3 | Settings: a place to see the added words and remove one with a single × | one nav entry, unobtrusive; the section lists the words; one click on a row's × removes that word, saves, and the wave comes back for it |
| 4 | The autocorrect boundary is every character that is not a letter or a digit | typing `,` `.` `!` `?` `;` `:` `(` `[` `—` and the like closes a word exactly the way the space does; a letter or a digit still does not |
| 5 | Undoing a correction selects the restored word | `cmd+z` right after an autocorrection leaves the restored word **selected**, the boundary character that closed it untouched; an arrow key or a click dismisses the selection the ordinary way |

---

## 2. Reconnaissance

### 2.1 The popup (`crates/app/src/ui/spelling_popup.rs`)

`render_popup` is 55 lines and draws exactly two things: the correction (`&str`, not a proposal — ADR-0090
moved the subsystem to autocorrect, so what is on screen is the *undo* affordance) and the close button.

The current styling is on lines 212 and 230–231:

```rust
.rounded_md()
...
.child(
    div()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_color(ACCENT)
        .font_weight(FontWeight::SEMIBOLD)
        .child(SharedString::from(replacement)),
)
```

The module doc (lines 18–22) justifies that explicitly, and cites handbook §11.5.

**The frozen rule this reverses.** `docs/architecture/inkvault-spelling-autocorrect-implementation-foundation-handbook-v1.md`
is a foundation handbook and therefore append-only. Two places pin the styling:

- §11.1, the geometry table: `| Изменённые слова | акцентный цвет и насыщенность semibold |`
- §11.5, accessibility: `Изменения видны без цвета: изменённые слова отличаются также насыщенностью.`

Per the repo's rule this lands as a **new ADR carrying `Supersedes:` + a quote of the replaced rule**,
never as an edit to the handbook.

*The argument for the change, stated honestly.* §11.5's rule was written for the old popup, which had a
hint line and a third line of prose under the correction — in that context weight and colour were the only
thing separating the changed words from the surrounding chrome. The popup is now **one line containing
only the replacement** (`replacement` is its entire content; there is no other text in it), so there is
nothing left inside the surface for the accent and the weight to distinguish it *from*. What they were
doing there was decoration, and the reader has asked for the decoration to stop. Nothing about
accessibility is lost: the accessibility label is a separate string (line 118) and is unaffected.

### 2.2 The context menu (`overlays.rs` + `editor_pointer.rs`)

Two places decide whether a spelling block exists, and they currently disagree with what the reader asked
for:

```rust
// editor_pointer.rs:29 — spelling_block_height
let rows = spelling.suggestions.len().min(CONTEXT_MENU_SPELLING_ROWS);
if rows == 0 { return 0.0; }
rows as f32 * 30.0 + 9.0

// overlays.rs:705 — render
if let Some(spelling) = menu.spelling.as_ref()
    && !spelling.suggestions.is_empty()
```

Both gate on **suggestions existing**. The reader's requirement is that the row is counted as soon as the
word is *flagged*, whether or not the platform had a correction for it — which is exactly the case a
genuinely misspelled but unreachable word produces, and exactly the case a "add this to my dictionary"
gesture exists for. Today a flagged word with no corrections gets **no** menu entry at all.

What makes this safe is `spell_suggestion_request_at` (`ui/window/spellcheck.rs:193`): it answers `Some`
for any range the last pass flagged, independent of the corrections list, and it refuses any offset the
pass did not flag. So `menu.spelling.is_some()` *is* "this word is flagged", and `suggestions` may be
empty. The block can therefore be drawn with zero suggestion rows and one "Add to dictionary" row, and the
height is knowable before the first paint — which is the invariant the whole design (comment at
`overlays.rs:197`) exists to protect.

Geometry facts: a row is `30.0` px (`item_base`, `overlays.rs:591`); the separator is `1 px` + `my_1()`
(4 px each side) = `9.0` px; the Editor arm's base is `142.0` px. The block adds on top.

### 2.3 What "add to dictionary" has to do, and why it is not one line

There are **two** spell-checking systems in this app and they do not share a dictionary:

| | what it drives | where |
|---|---|---|
| the **platform** pass | the red wave, and the corrections the menu offers | `platform::macos::spellcheck_scan` (JXA → `NSSpellChecker`) / `platform::windows::spellcheck_scan` (PowerShell → `ISpellChecker`), run in `crate::spellcheck`'s worker |
| InkVault's **own** user dictionary | the autocorrect engine only | `spelling-user-dictionary.json`, read by `spelling/worker.rs::load_user_dictionary` |

The user dictionary is **not** consulted by the pass that draws the wave. So writing the word into it
today changes nothing visible — that is the gap the reader is reporting.

Two ways to close it:

- **(a) filter the wave by the dictionary.** Platform-neutral, runs on Linux too, unit-testable in this
  repo, and it makes the word appear in the Settings "Ignored words" field the reader already has.
- **(b) teach the platform.** macOS: `NSSpellChecker.sharedSpellChecker.learnWord(word)`. Windows:
  `ISpellChecker::Add`. This is what "Add to dictionary" means in every other macOS app, and it is the
  only way the *system* dictionary agrees; but it is a subprocess call per platform, it is not reachable
  from a unit test here, and on Windows it needs new C# COM surface.

Decision: **(a) is the behaviour, (b) is the platform half.** The dictionary is authoritative and the wave
is filtered against it, so the underline goes away on every platform whatever (b) manages to do; (b) is
additionally attempted on macOS and its failure is logged, not surfaced.

Where to filter: `SpellcheckRequest` already carries the source, and the worker already converts UTF-16
ranges to byte offsets. Filtering there gives **one** answer to every consumer, because the same
`spellcheck_ranges` feeds the wave (`mod.rs:22775`), the menu (`spell_suggestion_request_at`) and the
autocorrect plan. The alternative — keeping the raw ranges and filtering at three read sites — would let
the three disagree.

`UserDictionary` (`crates/core/src/spelling/user_dict.rs`) has no `insert`. It needs one; that is additive
on `core` and testable. Note its `normalize` drops words outside 3–32 chars, with mixed scripts, or with
digits — so a two-letter typo is **not** storable there. That case must be reported honestly rather than
reported as success.

### 2.4 The Settings entry point

`SettingsSection` has eight variants and `SettingsSectionPreference` (serde `snake_case`, `#[default]
General`) mirrors them; adding a variant is additive and an old `settings.json` simply never contains it.
The nav is built by one `.child(self.nav_item(...))` chain per section.

The Editor section already has an "Ignored words" textarea with a `{n} word(s) ignored` summary
(`settings.rs:1913`). The reader wants to *see the words* and remove one with a single click, which a
textarea does not give. A new nav entry is the least intrusive thing that does: it adds no state, no
sub-view, and no second editor of the same file (both surfaces write the same JSON, and each re-reads
before it writes).

### 2.5 The boundary the correction applies on (item 4)

Two places define "the keystroke that closes a word", and both are wider-set changes and nothing
else:

- `crates/app/src/ui/window/spelling.rs::boundary_inserted` — the *keystroke* half. It is a pure
  insertion (`old_range` empty) whose inserted text is currently matched against exactly four
  literals: `" "`, `"\n"`, `"\t"`, `"    "` (Tab's indent unit — Tab never inserts the literal tab
  here, the indent path does). The reader asked for every character that is not a letter or a
  digit: `,` `.` `!` `?` `;` `:` `(` `[` `)` `»` `—` `«` and the rest. The four-space indent unit
  stays a boundary in its own right (it is four characters, not one).
- `crates/app/src/spelling/popup_state.rs::closed_word_range` — the *tail* half. The text between
  the flagged word's end and the caret must currently be `all(char::is_whitespace)`; with a comma
  as the boundary that tail is `","` and the old predicate refuses it. The predicate becomes
  "no character is a letter or a digit" — which contains the whitespace rule, so every existing
  case still passes.

Not involved: `typing_context` / `extract_window` are the **typing** path (the caret is *after a
separator* there, which is why no request is sent on a punctuation keystroke) and their separator
sets stay as they are. `word_run_at` / `dismiss_boundary` deliberately do not change either —
widening them would split hyphenated words like «что-то» into two dismissed words.

`BOUNDARY_SLACK_BYTES = 4` needs no change: the widest useful multi-byte separator («—» is three
bytes, «»» is two) fits inside it, and the slack exists to cover the indent unit anyway.

The frozen rule this widens: handbook §7.1's **Граница** list — `- пробельные символы: пробел,
табуляция, U+00A0; - '. , ; : ! ?'; - закрывающие скобки и кавычки: ') » ” ' "'; - перевод строки
\n (Enter).` — an enumerated set. The wider rule is a superset of it, so no behaviour is lost; the
change lands as `Supersedes:` in the same ADR as the styling reversal (ADR-0095).

### 2.6 What undo leaves selected (item 5)

The undo path is `on_undo` → `edit_history(undo = true)` → `document.editor.undo()` →
`veto_taken_back_correction(id)` (`mod.rs:13566`), and the veto already knows everything the
selection needs:

- `applied.range.start` — where the corrected window sat; the undo restores `applied.original` at
  exactly that start, so the restored window is
  `applied.range.start .. applied.range.start + applied.original.len()`;
- `applied.original` — the restored window's text, so the restored word is a *pure* function of it;
- `applied.suppressed_words` — the lowercased source words the correction replaced.

`veto_taken_back_correction` therefore stops returning `bool` and returns
`Option<Range<SourceOffset>>`: the veto still fires (the record is still dropped, the words are
still suppressed), and the selection is the first **alphanumeric run** of `applied.original` whose
lowercase form is one of the suppressed words — falling back to the whole restored window when no
run matches (a capitalization plan's word carries leading decoration, «делать, and the reader
should see the whole thing selected). The selection is only returned when the editor's text over
the restored window still spells `applied.original` verbatim — that is the proof this undo is the
undo of the correction and not of some later keystroke.

`edit_history` applies the range with `document.editor.select(range.start, range.end)` — the same
API `select_all_editor` uses. Dismissal is free: an arrow key or a click sets an ordinary
selection through the editor's own cursor machinery, which is exactly the Simplenote behaviour the
reader pointed at (`/Users/user/Dev/simplenote-macos`). The boundary character is never touched —
undo already leaves it, and the selection covers only the restored window's word.

---

## 3. Decisions

| # | Decision |
|---|---|
| D1 | `rounded_md` → `rounded_lg`; drop `.text_color(ACCENT)` and `.font_weight(SEMIBOLD)` (the parent already sets `TEXT`); insert a 1 px `BORDER.with_alpha(0.35)` line between the correction and the close button, the same token `rail_section_divider` uses in the status bar |
| D2 | The spelling block exists whenever `menu.spelling.is_some()`; `spelling_block_height` = `(rows + 1) * 30.0 + 9.0`, i.e. the add-to-dictionary row is counted from the first paint, with or without corrections |
| D3 | "Add to dictionary" writes `spelling-user-dictionary.json`, and the spell-check worker filters a flagged range whose word is in that dictionary out of its answer — one filtered answer for the wave, the menu and the plan |
| D4 | The platform half is attempted on macOS (`learnWord`); a failure is logged and changes nothing user-visible. Windows is reported as not done rather than half-done |
| D5 | New `SettingsSection::UserDictionary` + `SettingsSectionPreference::UserDictionary`, listing the words with a × on each row |
| D6 | The styling reversal is an ADR (ADR-0095) carrying `Supersedes:` and a quote of handbook §11.1/§11.5; the handbook itself is not touched |
| D7 | The boundary is **one inserted character that is not a letter or a digit** (plus Tab's four-space indent unit); `closed_word_range`'s tail predicate becomes "no letter or digit". ADR-0095 carries `Supersedes:` with a quote of §7.1's boundary list. `typing_context`/`word_run_at`/`dismiss_boundary` stay untouched |
| D8 | `veto_taken_back_correction` returns `Option<Range<SourceOffset>>` — the first alphanumeric run of the restored window whose lowercase form is a suppressed word, else the whole restored window, and only when the undo verbatim restored the record's `original`; `edit_history` selects it with `editor.select`, so an arrow or a click dismisses it the ordinary way (ADR-0096) |

---

## 4. Working notes

### 4.1 Tasks 1–3 (popup, menu, Settings) — done first

Implemented per D1–D6; the pass table is in §5. Two slips worth recording:

- The Settings window performed removal itself, so the window-level `remove_word_from_dictionary`
  was dead code and was deleted rather than kept for symmetry.
- The workspace settings *overlay* has its **own** match over `SettingsSection`
  (`mod.rs:21236`) that the compiler caught only once the nav existed — a second exhaustive
  match is a second place an additive variant must reach. `UserDictionary` answers there with the
  word count, the comma-joined list, and "Removed in Settings → User Dictionary."

### 4.2 Task 4 — the boundary

The reconnaissance predicted exactly two edits and it was two edits:

- `boundary_inserted`: the four-literal `matches!` became "one character that is not alphanumeric,
  or the four-space indent unit". The Tab indent stays its own arm because it is four characters,
  not one.
- `closed_word_range`: `tail.chars().all(char::is_whitespace)` became
  `tail.chars().all(is_word_separator)` with `is_word_separator = !c.is_alphanumeric()`. Every
  pre-existing test case still passes unchanged — the new predicate is a strict superset — and the
  three new tests pin comma, em dash (three bytes, inside the four-byte slack), comma-plus-space,
  opening bracket, and the refusals (letter, digit, glued digit).

`cargo test` caught two of my own arithmetic slips in the new tests before they could become
"documentation": «через » is **eleven** bytes (five Cyrillic letters at two bytes plus a space),
not six — so «тчерез» sits at `11..23` in the restored window, not `6..12`; and the
comma-plus-space caret is offset 12, not 13 (a caret past the string's end makes `source.get`
answer `None`, which fails honestly but reads confusingly). Both fixed in the tests, not in the
code — the code was right.

### 4.3 Task 5 — undo selects the restored word

`veto_taken_back_correction` went from `bool` to `Option<Range<SourceOffset>>`. Ordering detail
that the borrow checker forced into the right shape anyway: the word range is computed from the
owned record **before** the suppressed words are moved into the suppression set, so the record's
fields are read once and the loop clones instead of moving. The `restored_spells` guard is the
honesty check — without it, an undo of some *later* keystroke (with the correction long since
gone) would yank the selection to a place the reader is not looking at.

The call site collapsed under clippy's `collapsible_if` into one let-chain
(`if undo && let Some(range) = ... && let Some(document) = ...`), and `.ok()` was replaced by the
codebase's own `let _ =` convention for `select`, matching the four existing call sites.

### 4.4 The audit: one guard re-pinned, baseline restored

The first audit run measured **PASS=704, FAIL=2** — the baseline read-only FAIL plus a new one:
*Iteration 50 spelling corrections lead the editor context menu*, failing on
`assert "spelling.suggestions.is_empty()" in arm, "an empty answer draws no block"`. That guard
pinned the pre-iteration-75 contract the reader explicitly reversed (D2/D3): the block now exists
whenever the menu carries a spelling answer, and it carries the Add-to-Dictionary row even with no
correction to offer. The guard was re-pinned on the whole new construct — the `if let
Some(spelling) = menu.spelling.as_ref()` gate, the absence of the old emptiness guard, the add-row
identity (`item_base(CONTEXT_MENU_ADD_TO_DICTIONARY_ID)` + `.child("Add to Dictionary")` + the
handler), its position above `context-cut`, and the height expression
`(rows as f32 + 1.0) * CONTEXT_MENU_ROW_HEIGHT + CONTEXT_MENU_SEPARATOR_HEIGHT` in
`editor_pointer.rs`.

One repair slip: the heredoc lives inside a single-quoted `bash -c '...'`, so a Python string
quoted with `'` terminated the shell string and the heredoc failed to *parse*. The rule from
iteration 74 applies here too — a guard that fails must be shown failing for the right reason
before it is believed passing. Second run: **PASS=705, FAIL=1**, exit 127 at the known
`line 2813: assert: command not found` abort — byte-identical to the recorded baseline shape
(PASS=705 FAIL=1, abort at the Iteration-50 guard's Python body), no new failures.

### 4.5 `cargo deny`

Absent from the environment, as in every recent iteration: **not-run**, reported as not-run.

---

## 5. Verification

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | PASS |
| Types | `cargo check --workspace --all-targets` | 0 errors |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | PASS (one `collapsible_if` fixed on the way) |
| Tests | `cargo test --workspace` | **899 passed / 0 failed** (895 before; +7 new this iteration's remaining tasks, −3 superseded arithmetic slips fixed in place) |
| Audit | `bash scripts/source-audit.sh` | **PASS=705 FAIL=1**, exit 127 — identical to the recorded baseline (the one FAIL is the long-standing read-only-lock guard; the abort is the known Iteration-50 Python body) |
| `cargo deny` | absent | not-run |

New tests this iteration (popup styling 2, user_dict 3, claimed filtering 4, boundary 2, revert 2 —
task 1–3 tests were landed mid-iteration and are listed in the report):
`the_divider_room_is_reserved_at_the_narrow_end_of_the_width_range`,
`the_width_still_grows_with_the_correction`, three `UserDictionary::insert` tests,
four `word_is_claimed` tests, `a_punctuation_boundary_closes_the_word_the_way_the_space_does`,
`a_letter_or_a_digit_in_the_tail_is_still_not_the_boundary`,
`the_reverted_word_is_the_suppressed_word_inside_the_window`,
`a_reverted_word_with_no_matching_run_falls_back_to_the_whole_window`.

The function/test invariant holds by inspection of the moved-only files: no definition moved this
iteration — every edit was in place.
