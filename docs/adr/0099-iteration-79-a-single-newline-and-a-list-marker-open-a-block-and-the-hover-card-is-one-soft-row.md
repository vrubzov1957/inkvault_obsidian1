# ADR-0099 — Iteration 79: a single newline and a list marker both open a block, and the hover card is one soft row

**Status:** accepted

**Supersedes:** ADR-0091, D4, in one sentence only — quoted here so the replaced rule cannot be
misread: *"A single `\n` is a hard-wrapped line of the same paragraph and capitalizes nothing."*
Everything else D4 says stands: the rule is local, it lands through the system plan's machinery, it
strips closing quotes and brackets, the first *letter* behind any decoration is the one that
capitalizes, a non-prose range vetoes, `cmd+z` and the popup's close button remain the way back, and
a real misspelling still wins over casing.

Two other decisions in this record are new rather than superseding: D2 (a soft row is a *default*,
and Standard may have one) and D3 (the hover card has exactly one gate).

---

## Context

**1. The boundary rule and the pass rule disagreed about one newline.** Iteration 73 taught two
functions to answer "does a word open a block": the pass-side `spelling::case::starts_sentence`
(core) and the boundary-side `models::spelling_state::capitalization_plan` (app). The pass side had
always accepted a single `\n`; the boundary side required a blank line. So a note whose lines are
one newline apart capitalized its first word in the *underline* pass and never in the *autocorrect*
pass — the reader sees the underline agree with the rule and the correction disagree with it, which
is the worst of the two possible failures because both are visible at once.

The reader's report names the rule directly: pressing Enter once ends a sentence. That is also what
a Markdown editor means by a newline — a single `\n` is a **line**, and a line that follows a line of
prose starts a new sentence, not a continuation of the previous one. The old rule was inherited from
a word processor's notion of a paragraph, which Markdown does not have.

**2. A list marker was excluded by a decimal rule.** `2. пункт` was refused because the rule read the
digit before the period as the tail of a decimal. The decimal veto is correct in prose and wrong at
the start of a line: at the start of a line, `2.` is a marker.

**3. The hover card had no switch.** The card over a file row is chrome, it covers the row under the
pointer, and a reader who works in a minimal shell (Code, Notes) is exactly the reader who does not
want it. There was no way to turn it off.

**4. A cyclic Settings row painted a value the workspace had not applied yet.** `target_shell` is
refreshed *asynchronously* — `apply_to_workspace` spawns the write and re-reads afterwards — so a row
painted from it always showed the previous click. With a two-state toggle that reads as a lag; with a
cycle (Off → Auto → Always) it reads as an inverted control, because the next click advances from a
value the label never showed.

## Decisions

**D1 — one function answers "does this prefix open a block", and both callers ask it.**
`spelling::case::line_prefix_opens_block(&str) -> bool` is the rule, exported from core. A prefix
opens a block when it is empty, or is a bullet (`*`, `-`, `+`, `•`), or is `N.` / `N)` with up to
three digits. `starts_sentence` and `capitalization_plan` both call it; neither keeps its own copy of
the answer. A single `\n` therefore ends a sentence, and a list item's first word is capitalized,
while the *second* word of a list item is not — the prefix is not empty and is not a marker.

The decimal veto survives where it belongs: `2.5 пункта` is not a marker because `2.5` is not
`N.` followed by a space. The veto now lives in the marker test rather than in a separate
"digit before the period" branch, so a reader who writes `1)` gets the same treatment as `1.`.

**D2 — a profile may hold a *soft* opinion in Standard, and a soft row is a default, not a lock.**
Standard is the ordinary shell and every other row on it is free. `FileTooltips` is `Soft` there, and
`Soft` is the weakest of the three policies: the profile supplies the value used when the vault has
no explicit choice, and an explicit choice always wins. This is the only way to say "the card is on
by default" without saying "the reader may not turn it off", which a lock would say. The three soft
rows (`Spellcheck`, `CorrectionPopup`, `FileTooltips`) are the only rows an override can be stored
for; the policy table test states all eighteen rows for all three profiles.

**D3 — the hover card has one gate.** `begin_file_tooltip` refuses when the resolved
`EffectiveShell::file_tooltips` is false, and it is the only place any surface can start a card: the
tree, the flat list, the Git list, the note header and the tab strip all funnel through it. A gate per
surface would be five places to forget; one gate is a single line a test can pin. The refusal is
silent — the reader asked for no card, and a notice per hover would be the card in another shape —
and it cancels anything already in flight by bumping the generation, so a hover that started while
the row was on cannot paint after it is turned off.

**D4 — a free Settings row paints the preference, not the composed shell.** `shell_row_bool` /
`shell_row_minimap` return the profile's answer when the row is locked (that is the value the reader
cannot change from here) and the preference this window is about to write otherwise. A soft row
writes its value into the cached shell *and* the preference before spawning the write, so the frame
between the click and the landing write shows the value that was asked for. A cyclic row goes through
the workspace's own `set_shell_pref`, which is the one place that refuses a locked row and says why.

## Consequences

* Capitalizing after a single newline means a note whose lines are hard-wrapped prose gets a capital
  on every line. That is the rule the reader asked for, and it is what the pass side has always done;
  the alternative is the disagreement this record exists to remove. `cmd+z` and the popup's close
  button remain the way back, per ADR-0091.
* A list item's second word is not capitalized, because the prefix before it is neither empty nor a
  marker. A line that begins with a marker and continues across a hard break inside the same item
  capitalizes the continuation line — accepted, and consistent with D1.
* The theme work of the same iteration adds four families; they are data, not policy, and change no
  rule. The contrast floor (≥ 4.5:1 for `text/background`, `text.muted/background` and
  `editor.foreground/editor.background`) is enforced by the loader's diagnostics and stated again per
  variant by a test, so a palette that fails names itself.
