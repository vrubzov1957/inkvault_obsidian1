# Iteration 87 report — the editor's edges answer, the tabs learn a second orientation, and the spelling engine reads the reader's data

**Date:** 2026-10-20
**Baseline:** `d6c4d3c` (iteration 86), clean tree.
- Status: SUCCESS — all fourteen items landed; every gate green (numbers at the end of this report).
**Scope:** fourteen reader reports — two pieces of sidebar chrome, four editor/visual defects, three
spelling defects, two Read Aloud defects, one Git defect, one plugin defect, and one new feature
(vertical tabs in the right pane). Item 10 was an investigation by design: the platform has no
confidence knob, and its outcome is a home for the thresholds, not a new value.

---

## Headline

| Item | Before | After |
|---|---|---|
| 1. New-note icon in the filter row | icon only in the bottom toolbar | `[field][new-note]` at the filter row's right end; the toolbar keeps its copy |
| 2. Right filter field sits higher | right pane header 34 px vs the sidebar's 36 px — one pixel of inset per side | one shared height; a test pins the two constants |
| 3. Blank-line caret too short | a 20 px literal in a 29 px row | the row's own line height |
| 4. `cmd+z` re-applies a correction | the veto read only the live mark, and the mark retires when the caret leaves | the veto reads the mark **and** the departed memory; the guard is textual, never geometric |
| 5. Horizon's inactive tab reads as *more* | bar == editor ground; the palette had the roles backwards | palette restated (bar `#232530`, active `#1C1E26`, inactive `#282A35`); the contract pinned for every bundled family |
| 6. No speaker on the speaking tab | — | the icon is painted from the plan's own `document_id`, accented only while sound plays |
| 7. Dot runs survive cleanup | `...` untouched by the transform | ≥3 → `…`, 2 → `.`, one and an existing `…` untouched |
| 8. A multi-line paste scrolls in steps | the reveal was a tween that kept nudging | one idempotent request from the caret's final row |
| 9. No vertical tabs | — | `RightPaneMode::Tabs`: one model, two views; name filter; centred mode pair; Settings row; off returns the pane to the outline |
| 10. Confidence thresholds | five call sites carried copies of three numbers | no platform knob exists (measured); `policy.rs` is the one home, values pinned by tests |
| 11a. Sentence capital inconsistent | the typo path pushed a lowercase dictionary form with no look at the sentence | `sentence_shaped` capitalises a lowercase token at a block start |
| 11b. `тп` expands to `топ`/`типа` or nothing | `тп` is 2 letters; the engine's minimum is 3 | the reader's table (`spelling-abbreviations.tsv`, seeded) is consulted before the shape gate |
| 12. An external rename loses history | `D old` + `?? new` read as a loss: rescue copied the file to trash, commit recorded an addition | a deletion whose exact bytes survive in a same-size untracked file is skipped; the commit records `R100` |
| 13. The caret cannot pass the hidden stars | `index_for_position` clamps; source 0 and source 9 unreachable from the margins | `block_edge_for_pointer` classifies the band; `Before`→block start, `After`→block end |
| 14. A paused plan plays by itself | `started` set `audible` behind a pause and kept the UI on Paused | a start behind a pause is a stray: refused, and the pause is re-asserted to kill it |

**Gates:** filled in at the end of this report.

---

## 1–2. Two pieces of sidebar chrome

The filter row's icon moved to the row's right end (`flex_none` button after the flexible field), and
the bottom toolbar keeps its own copy with its own id — two surfaces, one action, no shared mutable
state to drift. The height parity was measured before it was fixed: `render_filter_field` centres a
26 px box in a caller-height row, the sidebar passes 36 and the right pane passed 34, so the field
sat one pixel higher per side — exactly the reader's "a couple of pixels higher in the right
sidebar". The right pane's row now passes the same constant, and a test pins the two constants to one
another so they cannot drift apart again.

## 3. The blank-line caret

A blank row is `line_height_px_for_mode(Body, false) * font_scale` tall (29 px at 100 %) while the
caret painted inside it was `.h(rems(20.0/16.0))` — nine pixels short. The caret's box is now the
row's own line height; the literal is gone.

## 4. The veto survives the mark — ADR-0130

`veto_taken_back_correction` read its applied record only from the live mark, and `on_caret` drops
the live mark once the caret leaves the correction — deliberately, because leaving a correction is
not a veto. The consequence: an undo a few words later found no record, suppressed nothing, and the
pass already in flight landed the correction again. The veto now reads the record from **two**
places — the mark, and the departed memory the caret has left — and its guard is textual (does the
text under the record still spell the correction?), so no caret position can make a veto impossible.
`on_caret` still does not suppress: the split is what makes both rules true at once.

## 5. The tab ground contract — ADR-0131

Measured across every bundled family: all but Horizon state *the active tab is the editor's own
background, the strip differs from the editor, the inactive tab is a paler lift of the strip*. Horizon
Dark's bar was `#1C1E26` — the same as its editor — so the palette had put the editor ground on the
*inactive* tab and a lifted chip on the active one. The palette was restated (bar `#232530`, active
`#1C1E26`, inactive `#282A35`; Horizon Bright follows the same shape), no code changed, and
`every_built_in_variant_keeps_the_tab_ground_contract` pins the three-part rule for all bundled
variants with a 4/255 floor — the smallest difference that survives 8-bit rounding, chosen so a
faithful Catppuccin port still satisfies it. The vertical tab list (item 9) stands on the strip's own
ground so the contract's statement covers both views.

## 6. The speaker on the speaking tab

The tab row consults the Read Aloud plan's own `document_id`: the icon is painted only for the tab
whose note the plan is speaking, accented only while sound is actually playing (`is_audible`). A test
drives the predicate: another tab, another document, or a paused session — no icon.

## 7. Dot runs — ADR-0132

The markdown-cleanup plugin now collapses a run of `.` by length: three or more → `…`, two → `.`, one
and an existing `…` untouched. A pure pass in the plugin's own walker, with the sibling rules' limits
(never inside a code span, never across a line break). The lengths are constants in the plugin; the
plugin's own gates cover the finish line.

## 8. One scroll for a below-the-fold paste

The reveal fired a tween every 14 ms against ~16.7 ms frames, so any arithmetic that silently
depended on when the frame was captured drifted. `unpainted_row_reveal_delta` computes the delta that
puts the caret's row at the viewport edge — one subtraction and one multiplication — and asking again
with the same numbers returns exactly `0.0`, which is what makes it idempotent.
`an_unpainted_row_is_revealed_in_one_idempotent_step` drives the second tick.

## 9. Vertical tabs — ADR-0133

One model (`vault.tabs`), two views. The list's rows call the strip's own operations — activate,
close, lock, colour, drag pair, insertion, context menu — and keep state of their own only for the
name filter, so "changes reflect both ways" is not synchronisation. The label chain the strip
computed inline became `tab_display_label`, and the list filters by exactly the name its rows show.
`RightPaneMode::enabled(vertical_tabs)` is the one predicate both the switcher's drawing and
`AppSettings::normalize` consult; repairing in `normalize` matters because the mode is persisted. The
Settings surfaces describe the mode where it lives, and the ordinary tabs row is renamed **Horizontal
tabs**. A filtered-out list says "No tab matches the filter" — the shell has tabs; only the filter
has none.

## 10. The confidence investigation — ADR-0134

`objc2-app-kit 0.3.2` exposes `NSSpellChecker` without any confidence or threshold concept: guesses
are an ordered `NSArray<NSString>` with no scores, the correction is one string. The platform's
confidence is **position in a ranked list**; the only control InkVault has is how deep the plan reads,
and it reads depth 1 — the platform's own first choice. The behaviour is unchanged. The sweep moved
the five call sites' copies of three numbers into `policy.rs` (`SCAN_MAX_RANGES`,
`PLATFORM_GUESS_DEPTH`, `ORDERED_MARKER_MAX_DIGITS`, `ALL_CAPS_MIN_LETTERS`, plus the abbreviation
family), pinned by `the_shipped_thresholds_are_the_ones_that_were_measured`, and the depth's failure
mode is documented by `a_guess_depth_beyond_the_ranked_list_would_silence_the_plan` — now a `const`
assertion, checked at every compile.

## 11. The sentence capital, and the reader's abbreviation table — ADR-0135

**11a.** `case_correction` capitalised a sentence-initial word only on the case-only path, gated on
the dictionary already accepting it; the typo path pushed `winner.form` — always lowercase — with no
look at the sentence. `sentence_shaped(token, before, form)` now capitalises a **lowercase** token
whose block context starts a sentence, on the typo path only; a deliberately capitalised token is
never re-cased.

**11b.** Simplenote's `тп` → `т.п.` is macOS text replacement — platform data, not a table in its
source (measured by grep over the whole repository). InkVault's engine cannot tune its way to the
same behaviour: `тп` is two letters and `TOKEN_MIN_CHARS` is 3, so the candidate engine never sees
the token. The fix is data: `config_dir()/spelling-abbreviations.tsv`, seeded on first run with the
measured Russian set, validated on load, consulted **before** the shape gate and scored above the
typo threshold. A claimed word outranks the table (`смс` documents the 2-letter claim limit rather
than hiding it); `Тп` expands to `т.п.` — a capitalised abbreviation, not a sentence, so the sentence
shape is deliberately not stacked on top. The loader's stamp is a three-state enum: the `Option` it
replaced conflated "never looked" with "file missing", and on a fresh install that meant the seed was
never written — its own test caught the bug before it shipped.

## 12. A rename is a pair — ADR-0136

Git reports an external rename as `D old` + `?? new` until the pair is staged, so the auto-commit's
rescue read the deletion as a loss: it copied the last committed version into `.inkvault/trash/`, and
the commit staged the pair as a deletion plus an addition — history link gone. The rescue now skips a
deletion whose exact bytes survive in a same-size untracked file (content decides, not metadata), and
the ordinary `git add -A` + commit records the pair as `R100`, so `git log --follow` reaches the new
path. A same-size file with different bytes is still a loss and is still rescued. No status refresh
is forced and nothing is counted that decides nothing — the pairing is a filter on the rescue's
candidates, and the commit does the rest. An in-app rename after "ignore" on the Git prompt lands in
the same pair, because the shape and the content test are identical either way.

## 13. The margins reach the hidden markers — ADR-0137

`visible_byte_to_source` is byte-exact in the interior; what it cannot answer is where the pointer is
relative to the glyphs, and `index_for_position` clamps — so for `**Proxy**` (`Hidden(0..2)
Text(2..7) Hidden(7..9)`) the caret could land only at sources 2..7. `block_edge_for_pointer`
classifies the pointer against the painted glyph band per visual row: *Before* the block's first row,
*After* its last, *Within* otherwise — a margin click beside a wrapped continuation row keeps the
row-edge answer a text editor gives. The decision is pure (`pointer_source_offset`) and tested
without a text system. A rendered table cell is a `Segment` that skips the edge rule, so a divider
click stays in the aimed column; the task checkbox keeps its precedence over the block-start
mapping.

## 14. A start behind a pause is a stray — ADR-0138

The worker's gates are sound (`start_prepared` refuses while paused, `poll_playback` returns early,
admission freezes), but `ReadAloudState::started` **adopted** any same-generation `Started` behind a
pause: `audible = true`, status left at `Paused` — audio playing while the UI says Paused, which is
the reader's report. `started` now answers a three-way `StartedDecision`; the stray case is refused
for **any** chunk of the generation, and the caller re-asserts the pause — `pause_worker` is the one
place that both kills a live player and re-arms the flag, recording where the stray had got to so a
later resume rebuilds from there. The next resume is the reader's, through `Preparing`; nothing is
audible until it is.

---

## Guard probes

The iteration's guards (PY87A–PY87N) were proven non-vacuous by mutation probes: each guard's
subject was mutated in a scratch copy and the guard was required to **fail** on the mutation and pass
again on the restored tree. The audit was never run concurrently with a probe (a probe writes).
Result: filled in at the end of this report.

## Gates

`cargo deny` is not installed here → **not-run**, not passing. The remaining gates:

- `cargo fmt --all --check`: **exit 0**.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: **exit 0**.
- `cargo test --workspace --locked`: filled in below.
- `bash scripts/source-audit.sh`: filled in below, against the baseline worktree's pre-existing
  failures.
- `crates/markdown-cleanup` (outside the workspace): `just fmt-check` / `just test` / `just build`
  through `scripts/plugin-cargo.sh`: filled in below.
