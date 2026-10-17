# InkVault — Iteration 79 report

**Status:** **thirteen of fourteen reports fixed, one reported as not done with its reasoning.**
Every item is a change to existing code — no new dependency, no new subsystem, no restructure. The
iteration's centre of gravity is not any single item but a class of defect the reports kept naming in
different clothes: **a value that is computed in one place and read from another place that lags it**.
Capitalisation was computed twice by two rules that disagreed. A Settings row painted a cached shell
that refreshes asynchronously. A rename preview was armed one transaction too late. A Git list
re-derived its scroll position on every repaint. Four of the fourteen items are that same shape, and
each one is fixed at the place that *decides*, not at the place that shows.

**Task:** fourteen reports, numbered in the worklog. One decision record (ADR-0099) supersedes one
sentence of ADR-0091; the rest of the iteration changes no recorded rule.

**Baseline:** clean tree. `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets
--locked -- -D warnings` exit 0, `cargo check --workspace --locked` exit 0.

**After:** all four gates green — see §7.

---

## 1. Capitalisation: one newline, one list marker, one rule (item 1)

### 1.1 Two functions answered the same question, differently

Iteration 73 taught two code paths to ask "does this word open a block":

| Path | Function | Answer for a single `\n` |
|---|---|---|
| the underline pass | `core::spelling::case::starts_sentence` | **yes** |
| the boundary apply | `app::models::spelling_state::capitalization_plan` | **no** |

The boundary side required a blank line (`\n\n`). The pass side accepted one `\n`. Both are visible at
the same moment: the reader types `слово. ` `Enter` `делать` `space`, the underline pass flags
«делать» and the autocorrect pass does not correct it. That is worse than either answer alone,
because the two disagree in front of the reader.

The reader's rule is the correct one for a Markdown editor: a single newline ends a sentence. A
Markdown "paragraph" is separated by a blank line, but a *line* is still a line, and prose that
starts a new line starts a new sentence.

### 1.2 The fix is a shared predicate, not a second copy of the rule

`core::spelling::case::line_prefix_opens_block(&str) -> bool` is the rule, exported and called by
both paths. It answers `true` for an empty prefix, a bullet (`*`, `-`, `+`, `•`) that is the *whole*
prefix, and an ordered marker (`1.`, `1)`) of at most three digits. A marker with content after it is
not a block start — the prefix `* item` asked about the word that follows it is not a marker.

`starts_sentence` checks it before its whitespace skip (a newline is also whitespace, and the skip
would eat the very character being tested). `capitalization_plan` computes the line start and asks the
same function about the text between it and the word.

### 1.3 The decimal veto moved, and that is why list markers now work

`2. пункт` was refused because the old rule saw a digit before the period and read `2.` as a decimal.
The veto is right in prose and wrong at the start of a line. It now lives inside the marker test: a
prefix is a marker only if it is digits followed by *one* terminator and nothing else, so `2.` is a
marker at the start of a line and `2.5` is not a marker anywhere. The mid-line terminator branch keeps
its own digit veto, because there `2.` really can be a decimal.

Tests: `a_single_line_break_and_a_list_marker_open_a_block`,
`a_line_prefix_is_a_block_start_only_when_it_is_empty_or_a_marker` (core),
`the_first_word_of_the_document_a_line_and_a_paragraph_is_capitalized`,
`the_first_word_of_a_list_item_is_capitalized` (app). ADR-0099 supersedes the one sentence of
ADR-0091 that stated the old rule, quoting it.

---

## 2. The sidebar: a scrollbar, a gap, and two lists that jumped (items 2, 3, 4)

### 2.1 No scrollbar on the flat list

`render_flat_files` composed a list and a surface and nothing else. `ScrollbarKind` is an exhaustive
`match` at five sites (metrics, drag arm, drag progress, drag end, ids), which is the useful part of
the fix: adding the `Flat` variant made every site a compile error until it answered. The flat list's
metrics use `flat_row_height()`, so the two-line mode's taller rows get the right thumb.

### 2.2 The gap under the header

Both lists used `.py_2()`. Eight pixels at each end read as the filter field's own margin while the
field was visible, and as an unexplained gap when it was not (a `Code`/`Notes` profile, or the filter
row turned off). The two ends answer different questions, so they are two constants:
`SIDEBAR_LIST_TOP_INSET = 4.0` keeps the first row off a rule, `SIDEBAR_LIST_BOTTOM_INSET = 8.0` keeps
the last row off the actions toolbar.

### 2.3 The Git list jumped to the top every few seconds

Two independent causes, both in `render_git_changes_sidebar`:

* the follow-active-file reveal ran on **every render**, and a 2 s status refresh repaints, so the
  list was re-revealed continuously. It now reveals once per path (`git_changes_revealed_path`), and
  remembers nothing when follow is off;
* any change in row count reset the list, which drops the scroll offset. The count change now captures
  `logical_scroll_top()`, resets, and restores the same logical position clamped to the new length.

### 2.4 The Settings font list jumped after the catalog landed

`font_picker_list.reset(len)` on an asynchronous catalog arrival threw the reader back to row 0. It is
now `reset_named_list_keeping_top`, which anchors on the **name** at the viewport top: an index is not
stable across an insertion, and the catalog is exactly a list that grows in the middle.

---

## 3. Settings: a filter, a rename that does not flicker, cyclic rows that agree with themselves (items 5, 6, 7, 8)

### 3.1 A filter above the font picker

`render_font_filter_field` is a hand-painted field (the same shape the sidebar filter uses) above the
list: case-folded substring match, `SEARCH_MATCH_BG` on the match, `Enter` applies the first hit,
`Escape` clears and then closes. Clicking a font name opens the catalog with the filter already
focused, because that is the moment the reader has decided they want to search rather than scroll.

### 3.2 The rename flicker

`arm_pending_rename_preview` ran at the **end** of the transaction. Between `rename_edit.take()` and
the dispatch that lands the new name, the row painted `node.relative_path` — the old name — for one
to several frames. The preview is now armed as soon as the new name validates, before the Git request
is sent, and every refusal path (`begin_file_operation`'s three refusals, Escape on a pending Git
rename, the Git rename cancel button) clears it. A refused rename therefore cannot leave a name on
screen that the vault does not have.

### 3.3 Cyclic rows

The rows painted `target_shell`, which `refresh_target_shell` updates **after** the spawned write
lands. A two-state toggle reads as a lag; a cycle (Off → Auto → Always) reads as an inverted control,
because the next click advances from a value the label never showed.

The rule is stated once, in `shell_row_bool` / `shell_row_minimap`: a locked row paints the profile's
answer (the value the reader cannot change from here), a free row paints the preference this window
is about to write. Every free row now uses it. The minimap row additionally writes through the
workspace's own `set_shell_pref`, which refuses a locked row and says why — and that setter now
re-arms the minimap pump, because `Off → Auto` is the transition that leaves `minimap_dispatch_due`
disarmed and the strip blank until some unrelated event wakes it.

### 3.4 The theme section

One decision block at the top of the section:

```
┌───────────────────────────────────────────────────────────────┐
│ Color scheme                          [System] [Light] [Dark] │
│ Previewing Aurora Day — not applied yet                       │
│ [Apply] [Cancel]      [Install JSON…] [Reload] [Reset defaults]│
└───────────────────────────────────────────────────────────────┘
```

`Apply` and `Cancel` exist only while a preview is pending, they sit on the left of the row, and
`Reset defaults` sits on the right in the same row. The block wears the accent border while a preview
is pending, and the sentence above the chips says what is actually true — a preview is not an
applied choice. The trailing actions strip is gone; there is nothing to scroll past to find `Apply`.

---

## 4. Paste: what the source said about its own whitespace (item 9)

VS Code publishes the clipboard's HTML flavour as

```html
<div style="…; white-space: pre;"><div>{</div><div>    "name": "vault",</div>…</div>
```

— not as `<pre>`. The reader only recognised the `<pre>` tag, so:

* every run of spaces was collapsed, losing the indentation;
* every `<div>` opened a **paragraph** break, so every pair of lines was separated by a blank line.

`style_preserves_whitespace` reads the element's own `white-space` declaration (`pre`, `pre-wrap`,
`break-spaces`; deliberately not `pre-line`, which collapses spaces), a depth counter tracks how many
such elements are open, and `block_boundary` answers with a **line** break while the depth is non-zero.
Text inside a preserved block is pushed raw — escaping would double every backslash, which is the one
thing a JSON or YAML payload cannot afford.

Two details worth stating because they are easy to get wrong:

* the depth is withdrawn **after** the element's own closing boundary is written, so
  `<div style="white-space: pre">line</div>` closes on a line break rather than a paragraph break;
* the stack (`pre_style_stack`) exists because `close` has no attributes — a bare counter would let
  the first `</div>` decrement a depth some other element raised.

Eight tests, including the exact VS Code shape, the inner-div variant, `pre-wrap`, `pre-line`,
a backslash surviving, and a preserved block inside a quote with a `<script>` in it.

---

## 5. Chrome: the hover card switch, four palettes, the preview filter, and the rename keys (items 10–13)

### 5.1 The hover card is one soft row (item 10)

`ShellKey::FileTooltips` is the eighteenth shell row and the third **soft** one: `Soft` in all three
profiles, `soft.file_tooltips.unwrap_or(true)` in Standard and `unwrap_or(false)` in Code and Notes.
`Soft` rather than `Locked` because a lock would say "the reader may not turn this off", which is the
opposite of what a switch means; `Soft` says "the card is on by default and an explicit per-vault
choice always wins".

`begin_file_tooltip` is the single gate. The tree, the flat list, the Git list, the note header and
the tab strip all funnel through it, so a surface that forgot to ask cannot paint a card the profile
suppressed. A refusal cancels a hover already in flight by bumping the generation, and turning the row
off in Settings takes a card that is *already on screen* with it — otherwise the row would appear not
to work until the pointer moved.

### 5.2 Four palettes (item 11)

| Family | Variants | Note |
|---|---|---|
| Horizon | `Horizon Dark` | the palette in `horizon.md`, credited to its author |
| Simplenote | `Simplenote Light`, `Simplenote Dark` | monochrome: one grey family, status tones by weight |
| Catppuccin | `Catppuccin Mocha`, `Catppuccin Latte` | dark/light pair |
| Rosé Pine | `Rosé Pine Moon`, `Rosé Pine Dawn` | dark/light pair |

Each is one file under `crates/app/assets/themes/` and one `include_bytes!`. Every variant keeps
`text/background`, `text.muted/background` and `editor.foreground/editor.background` at ≥ 4.5:1, which
is what the loader's `diagnostics.is_empty()` assertion means; a new test states it per variant so a
failing palette names itself. Two values had to move to get there and are worth recording: Catppuccin
Latte's `subtext0` measures 4.36:1 on its own base, so `text.muted` uses `subtext1` (5.52:1); Rosé
Pine Dawn's `muted` measures 2.73:1, so it uses `#6E6A86` (4.76:1).

The Simplenote family is genuinely monochrome, including the status roles. That is a deliberate
trade-off rather than an oversight: an error rendered in grey is less legible than one rendered in
red, and a monochrome palette is a request for exactly that loss. The alternative — a "monochrome"
theme with four saturated status colours — would not be the thing the report asked for.

### 5.3 The filter also matches the preview (item 12)

The preview is the note's first line, so matching it answers "find the note that starts with …" — the
question a reader has when the title is not the word they remember. It is behind
`FLAT_FILTER_MATCHES_PREVIEW`, and the second line is marked with the same highlight the name gets,
computed against the **clipped** preview because a range measured in the untruncated body would point
past what is painted.

The cost is honest and bounded: a preview match needs a file read, so one active query reads at most
`FLAT_FILTER_PREVIEW_SWEEP_MAX` (512) bodies in the reader's own sort order, off the UI thread. The
sweep walks `flat_unfiltered_ids` rather than the filtered list — a row the name alone hides is
exactly the row whose preview has to be read — and the cache prune keeps those entries alive so the
next tick cannot re-read them for ever. A vault larger than the bound gets a name-only answer for the
tail; the alternative is reading every note on every keystroke, which is what the full-text index
exists to avoid.

### 5.4 Shift+Up / Shift+Down in a rename (item 13)

`rename_select_toward(edit, to_end, extend)` moves the caret to the start or the end of the name and
extends the selection from the existing anchor, so the gesture is one function on every surface that
renames. Three tests: the shift gesture selects toward each end, the unshifted gesture only moves the
caret, and a repeated shift gesture keeps its anchor.

---

## 6. Not done: a letter stuck to the wrong word (item 14)

**Not implemented, and this is the honest answer rather than a partial one.**

The report is «таког овизуального» → «такого визуального»: a space landed inside a word, so one word
became two. Every correction the engine can make today is **token-scoped**. A split-word repair is a
different shape:

* it consumes two tokens and the separator between them, so its candidate set is pairs, not words;
* its confidence cannot come from the per-token formula, which is calibrated on one token against a
  dictionary and an edit distance. `таког` and `овид` are both plausible-looking fragments, and their
  *join* being a word is evidence the formula has no term for;
* the eval gate measures per-token precision against a corpus. A cross-token rule changes what a
  "token" means in that measurement, so the gate would have to be rebuilt before the rule could be
  trusted — and a rule that cannot be measured is a rule that will quietly start merging words the
  reader meant to keep apart.

That is a new engine path, not a local fix. Doing it inside this iteration would mean either shipping
it unmeasured or shipping a heuristic that fires on legitimate two-word sequences («в общем», «то
есть»). Both are worse than the bug. The worklog records it as deferred, with this reasoning, so the
next iteration that owns the engine has the analysis rather than the report.

---

## 7. Gates

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **932 passed, 0 failed**, across 26 test targets |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=866 FAIL=14** |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain, and reporting it as anything but absent would be a lie |

### 7.1 The audit's fourteen failures are not this iteration's

A failure count on its own says nothing, so it was measured against a baseline. A clean worktree of
`HEAD` (`git worktree add /tmp/iter79-base HEAD`, no changes of this iteration in it) runs the same
script: **PASS=854 FAIL=14**. `diff` of the two `FAIL:` lists is **empty** — the same fourteen guards,
by name, in both runs.

So the delta is exactly the twelve guards this iteration added (854 → 866, all passing) and nothing
regressed. Those fourteen are listed in §8.3 as debt. The first pass of this iteration did add a
fifteenth: the iteration-47 guard used fixed `-A30`/`-A60` windows after a function name, and the flat
list's new metrics arm pushed the call past the window. That one was a real regression, it was found by
the baseline comparison rather than by the count, and it is fixed in §8.2.

The audit runs above were taken alone, with `pgrep -fl "source-audit.sh|guard_probe.py"` empty before
each, and the probe ran after both — never beside one. A third, final run on the settled tree (after
the last documentation edit) reproduces `PASS=866 FAIL=14` and the same identical failure set.

## 8. Guards

### 8.1 Added

| Guard | What it pins |
|---|---|
| a single newline and a list marker open a block through one shared rule | both callers ask `line_prefix_opens_block`, and the superseded sentence is gone from the docs |
| the marker table covers bullets and ordered markers and nothing else | the bullet arm, the digit bound, the single terminator |
| the flat file list has a scrollbar of its own | the variant, the metrics arm, the ids, and the composition |
| both file lists end on a stated inset | the two constants, both renderers, and the absence of `py_2` |
| a rename previews its new name from the moment it is dispatched | the arm call, the computed name, and the clearing |
| a Settings shell row paints the value its own handler writes | the two helpers and the cyclic write path |
| the file hover card has exactly one gate | the 18th row, the policy table, the gate, the cancellation, the Settings row |
| pasted whitespace that the source marked as preserved survives | the CSS test, its value list, the line boundary |
| the flat list filter can also match the preview line | the constant, the bound, the branch, the mark |
| four colour-scheme families ship as data and meet the contrast floor | the files, the registrations, the test |
| the theme decision block carries Apply and Reset defaults in one row | the block, the order, the pending sentence |
| decision record, worklog and report are bundled | the four documents and the changelog |

### 8.2 Re-pinned, not weakened

Three older guards pinned text this iteration changed. Each was re-pinned onto the new construct while
keeping the invariant it exists for; none was deleted, shortened or turned into a substring check.

| Guard | Was pinned | Now pinned | Why it had to move |
|---|---|---|---|
| Iteration 47 editor scroll chrome resolves one authority per quantity | `gq -A30 "fn minimap_viewport_rows"` and `gq -A60 "fn scrollbar_metrics"` | each function body, sliced from its own name | the flat list's metrics arm sits between `scrollbar_metrics` and the call, so the window stopped reaching its subject. A character window measures the layout of a file, not the invariant — the next arm would break it again |
| Iteration 67 the preview reads happen on the pump, in one bounded batch, against the tree stamp | `if !self.effective_flat_two_line() \|\| !self.sidebar_paints_flat_files() {` | the surface early return with its `return;`, the mode binding, the decision expression | item 12 makes an active query a second, mode-independent reason to read a body, so one condition became two |
| Iteration 77 the preview read asks the surface the sidebar paints, not the runtime panel | the same single condition | the same three pins, plus its own `sidebar_panel_mode` pin-out | same cause; the runtime field is still pinned *out* of the function, which is the defect that guard exists for |

### 8.3 Pre-existing failures (debt, recorded rather than fixed)

Fourteen guards fail on a clean `HEAD`, before any change of this iteration, and fail identically
after it. They are **not** fixed here: each names a surface this iteration did not touch, and a blind
re-pin would replace a guard with a description of whatever the code happens to say now. They are
listed so the next iteration can triage them instead of rediscovering them:

`the read-only lock refuses every editor change and shows the lock in the chrome` ·
`Iteration 52 right pane is resizable, host-shaped and outline-first` ·
`Iteration 54 a wrapped match is one outline per visual row` · `Iteration 55 the spelling block is
resolved before the menu is sized` · `Iteration 55 the sidebar name filter is a real field over the
names on screen` · `Iteration 55 a find hit is centred on its own row and only scrolls when it is off
screen` · `Iteration 58 one filter builder serves both list surfaces with distinct ids and slots` ·
`Iteration 59 a manual scroll of the file list ends the follow` · `Iteration 59 following centres the
list and the reader own position survives it` · `Iteration 63 an editor drag names a source-line
position and its round trip is the identity` · `Iteration 63 the breadcrumb toggles reading mode and a
locked tab wears the accent padlock` · `Iteration 64 a tab carries a persisted colour label and its
ground is a wash of it` · `Iteration 66 a tab context menu reveals its file in the file manager` ·
`Iteration 66 a Git operation announces itself through the notice channel`

That is fourteen, and it is the whole list: the iteration-47 guard is **not** among them — it passed at
`HEAD`, this iteration broke it (§7.1), and §8.2 fixes it. A guard that was already red is a different
problem from one this iteration made red, and the baseline comparison is what keeps the two apart.

### 8.4 Non-vacuity

A guard that cannot fail is worse than no guard, so every guard touched here was mutated and observed
to fail: `guard_probe.py` with `cases.iteration-79.json`, **15 cases, 15 non-vacuous, 0 failures**
(`non-vacuous 15/15`, exit 0). Twelve cases cover the twelve guards added above, three cover the
re-pinned ones in §8.2.

Two things the harness caught that a hand check would not have:

* **four anchors were not unique** and it refused them rather than silently mutating the first match.
  `let two_line = self.effective_flat_two_line();` occurs twice — once in the pump under test and once
  in the flat renderer — so a first-match mutation would have left the guard green and the case would
  have reported a *vacuous* guard that is in fact live. Each was rewritten with the following line as
  context. The same applied to `.pt(rems(SIDEBAR_LIST_TOP_INSET / 16.0))` (both renderers) and to
  `let frame = editor_scrollbar_frame_units(` (the minimap and the scrollbar each call it);
* **`Iteration 47` needed two cases**, one per surface, because its two pins are different functions
  and a single mutation only proves one of them.

## 9. Risks and follow-ups

* **A single newline capitalises every hard-wrapped line.** That is the rule the reader asked for and
  the rule the underline pass already used. A note whose prose is wrapped at 80 columns by hand will
  get a capital on each line. `cmd+z` and the popup's close button remain the way back.
* **The preview half of the filter is bounded.** 512 bodies per query; a larger vault matches on the
  name for the tail. If that turns out to be the wrong trade, the constant is the single knob.
* **The Simplenote family's status roles are grey.** Deliberate, and stated above; if it proves
  unusable in practice, the palette is data and one file to change.
* **The split-word correction is deferred** with its analysis in §6. It is the only item of the
  fourteen that is not done.
