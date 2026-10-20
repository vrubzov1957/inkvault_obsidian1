# InkVault — iteration 86 working notes

**Date:** 2026-10-20
**Baseline:** `fb9b9ed` (iteration 85: smart paste + link bracket), clean tree.
**Scope:** seven reader reports — five rendering/editor defects, one spell-check defect, one
notification-lifetime defect.

This file is the iteration's memory. It records what is **measured**, not what is assumed; every
claim below carries the command or the file that produced it.

---

## The assignment, numbered, with a verifiable finish line

1. **A pasted / typed note gets only *part* of a word underlined as a misspelling**, and the
   fragment is often on a word more than ten words back, chosen seemingly at random.
   *Finish line:* no spell-check range the app ever holds starts or ends inside a word; a test drives
   an incremental pass at many edit positions and asserts every range is a whole token.
2. **The `-`/`*` at the start of a line is replaced by a `•` in the editor**, and the substituted
   bullet cannot be selected from its left edge (a drag over it does not extend).
   *Finish line:* one constant decides the substitution; with it off the literal marker is ordinary
   text (selectable), with it on the bullet is still a replacement. The reader asked for the
   constant to be **off**.
3. **A table wider than the column is squeezed** instead of scrolling horizontally.
   *Finish line:* a table whose min-content widths do not fit keeps its widths and scrolls sideways;
   a table that fits is unchanged.
4. **Status-bar notifications stick forever** (`Moved … to the InkVault trash`, `Saved …`).
   *Finish line:* the bottom bar no longer carries transient messages at all; every one of them
   goes through the notice channel, which retires itself.
5. **Selecting text changes the line's width by a couple of pixels**, and a spell-check wave
   appearing at the start of a line shifts the whole line.
   *Finish line:* the shaped run set of a row does not change when a selection or a wave appears;
   measured glyph positions are identical before and after.
6. **A ```markdown fence is not highlighted as Markdown.**
   *Finish line:* a fenced Markdown block gets heading/emphasis/code/link/list spans.
7. **Pressing *Ignore* on the network-image prompt jumps the view to the top of the note.**
   *Finish line:* none of the three buttons moves the scroll position.

Process as usual: this worklog, an ADR per decision that changes a rule, CHANGELOG, an iteration
report, and all four gates.

---

## 0. Evidence first

### 0.1 Item 1 — reproduced, root cause found

`SpellcheckMemory::changed_window` (`crates/app/src/spellcheck.rs`) is the incremental shortcut: a
pass re-scans only the edited window instead of the note. Its own doc comment states the invariant —

> widened to word boundaries and by `WINDOW_MARGIN_BYTES`, because a window that cuts a word in half
> asks the checker about a word that does not exist.

— and the code does not keep it. The order is:

```rust
let mut start = expand_left_to_word(new, prefix);
...
start = start.saturating_sub(WINDOW_MARGIN_BYTES);   // <-- cuts the word the line above just found
```

A probe over a 13 141-byte Russian note, one space inserted at the midpoint:

```
window Some(ScanWindow { start: 6474, end: 6685 })
window start context "бавляет подс" | "ветку текста м"
```

The window begins inside `Подсветка`. `check_run` then hands `ветку` to `NSSpellChecker`, which
judges the fragment, not the word. `ветку` happens to be a word, so nothing was flagged there — but
the reader's list (`Подсветка` → `етка`, `Механизме` → `ханизме`, `Вопрос` → `прос`, `Зашить` → `ть`)
is exactly the set of suffixes that are **not** words. That is the whole defect, and it explains the
"random, ten words back" behaviour: the cut moves with every keystroke, 96 bytes plus the current
word before the edit, and the suffix it produces is a word or is not by accident.

The `end` side has the same shape (`expand_right_to_word(..) + WINDOW_MARGIN_BYTES`), so the last
word of a window can be truncated to a prefix.

### 0.2 Item 5 — reproduced, root cause measured

GPUI shapes a line as **one CTLine** with a zero-width non-joiner inserted between two consecutive
font runs that use the same font (`gpui-0.2.2/src/platform/mac/text_system.rs:451`,
`needs_zwnj`). A `TextRun` is split wherever a `HighlightStyle` changes, so any decoration — the
selection background, a wavy underline — adds a ZWNJ, and a ZWNJ changes the **advance of the space
before it**. Measured with CoreText, PT Sans 17 px, on the reader's own sentence:

```
whole                    space x=494.547  н x=499.086  о x=508.266
split before "но" + ZWNJ space x=495.907  н x=500.446  о x=509.626   (+1.36 px on the space)
split before "но", no ZWNJ  identical to whole
```

and, over the same sentence cut at three positions:

| cut | selected text | width delta |
|---|---|---|
| 63 | `" но"` | **−1.36 px** |
| 64 | `"но"` | 0 |
| 61 | `" - но"` | 0 |

which is precisely the reader's alternating report ("selecting the space widens it, one more
character and it is normal again"). A second inconsistency compounds it: `shape_text` (the painted
path) splits on a background-only change, while `layout_line` (the measured path) explicitly does
not (`// we do not consider differing background color relevant, as it does not affect glyphs`), so
a selection makes the painted glyphs disagree with the layout that was measured.

Consequence for the design: **the run set of a row must not change while the reader interacts.**
Backgrounds and underlines that appear and disappear (selection, wave, correction) have to be
painted, not expressed as runs. `Window::paint_underline` is public and takes the same
`UnderlineStyle` the shader draws, so the wave can be reproduced exactly.

---

## 1. Item 1 — the window keeps its word boundaries

Fix in `changed_window`: the margin is applied first and the result is expanded to word boundaries
afterwards, on both sides. `expand_left_to_word`/`expand_right_to_word` already exist and already
walk by `char.len_utf8()`, so they cannot land inside a character.

Tests:
* `an_incremental_window_starts_and_ends_on_word_boundaries` — for every insertion position in a
  long Russian note, the window's start and end are word boundaries (fails before the fix at the
  majority of positions).
* `a_window_pass_never_reports_a_fragment_of_a_word` — the scan-level form: every range is a whole
  token of the text, asserted through `SpellcheckMemory::scan` on the real macOS checker.

## 2. Item 2 — one constant decides the bullet

`LIST_BULLET_SUBSTITUTION: bool` in `crates/core/src/display_map/model.rs`, `false` (the reader's
choice). With it off, `project_line_with_reveal` emits the literal marker as a `Text` run carrying
`TextStyleId::ListMarker` — the same accent colour, but real bytes, so a drag from the left of the
bullet selects it like any other text. The replacement path stays behind the constant so turning it
back on is one edit.

## 3. Item 3 — a wide table scrolls, it does not squeeze

`distribute_table_column_widths` already refuses to go below min-content; the squeeze the reader sees
is the *row* being `w_full()` inside the readable column, so every cell wraps down to its narrowest
token. Change: when Σ min does not fit, the row is laid out at Σ max-content and wrapped in a
horizontal scroll container whose `ScrollHandle` is **shared by every row of that table**, so the
rows move together.

## 4. Item 4 — the bottom bar carries state, not news

`AppModel::status_message` is written by ~40 sites and cleared by a handful; `OperationSucceeded`
and `ItemsTrashed` write it *and* `show_notice`, so the floating notice retires and the bar text
does not. The bar stops rendering the slot; every writer routes through `show_notice`, which carries
its own `expires_at`.

## 5. Item 5 — decorations are painted, runs are stable

Split the row's styling into two sets:
* **runs** — what shapes glyphs or changes their colour: colour, weight, italic, and the *stable*
  underlines that are part of the text (links).
* **paint** — what appears and disappears: selection background, search/match background,
  misspelling wave, correction underline. Painted from the row's own layout through
  `range_row_rects` (`paint_quad` behind the text, `paint_underline` in front).

Then selecting text, or a wave landing, cannot change the run set, and the measured positions stay
identical.

## 6. Item 6 — Markdown inside a Markdown fence

`ui/syntax.rs` maps `markdown` to `Family::Markup`, which only knows comments/strings/numbers.
Add a `Markdown` family with heading / emphasis / strong / inline-code / link / list / quote spans in
the editor's own Markdown palette.

## 7. Item 7 — the prompt does not move the page

`set_image_network_policy` clears `editor_list_document`, which drops the list's scroll offset.
Re-arm it the way `apply_to_workspace` does (`pending_scroll_line = logical_scroll_top().item_ix`).

---

## Check log

All four native gates were run after the last source change, with the toolchain exported
(`export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`) because `cargo` is
not on this host's PATH.

| Gate | Command | Result |
| --- | --- | --- |
| fmt | `cargo fmt --all --check` | **exit 0** |
| clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **exit 0** |
| test | `cargo test --workspace --locked` | **exit 0** — 1034 passed, 0 failed, 27 `test result: ok` lines (625 app, 209 core, 39 display-map golden) |
| audit | `bash scripts/source-audit.sh` | **PASS=904 FAIL=14** |
| deny | `cargo deny check` | **not-run** — not installed on this host; not passing |

**The audit needed a baseline to mean anything.** `PASS=904 FAIL=14` says nothing on its own, so the
same script was run in a `git worktree` at `HEAD` (`git worktree add /tmp/inkvault-baseline HEAD`):
**PASS=898 FAIL=14**. The two FAIL sets were sorted and `diff`ed — identical, fourteen lines each — so
no failure in the tree was introduced by this iteration, and the six extra passes are the six new
guards.

The fourteen pre-existing failures, recorded so a later iteration does not have to rediscover them:
Iteration 44 Vox handoff · Iteration 52 right pane · Iteration 54 wrapped match outline · Iteration 55
spelling block · Iteration 55 sidebar name filter · Iteration 55 find hit centring · Iteration 58
filter builder · Iteration 59 manual scroll ends follow · Iteration 59 following centres the list ·
Iteration 63 editor drag source-line · Iteration 63 breadcrumb reading mode · Iteration 64 tab colour
label · Iteration 66 tab context menu reveals file · Iteration 66 a Git operation announces itself.

**Probes.** Fifteen guards were proved non-vacuous by mutation, one file at a time, each restored
byte-for-byte (`git diff --stat` re-checked afterwards). `pgrep -fl "cargo|source-audit"` was run
before the probe session and returned nothing, because a probe writes and must never overlap an audit.
The one probe that came back **vacuous on the first attempt** was mine: `code-block spacing` used a
mutation (`if is_code` → `if is_code_row`) that the guard could not see, because the needle is a
prefix of the replacement — and investigating that exposed the *real* defect, that the guard's needle
had been matching an unrelated `if is_code` 11 kB above the dispatch all along.

**One trap hit twice.** Two of the new guards were first written with an apostrophe inside the
`bash -c '…'` single-quoted body, and `bash -n` reported a syntax error at the *next* `(` rather than
at the apostrophe. That is ADR-0098's trap exactly: the body is a single-quoted shell string, so any
`'` in a Python comment or message closes it. Both were reworded.

**The two plugin crates were not touched**, so their separate gates (`just fmt-check` / `just test` /
`just build` inside `plugins/read-aloud` and `plugins/markdown-cleanup`, routed through
`scripts/plugin-cargo.sh`) were not re-run.

