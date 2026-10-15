# ADR-0095 — Iteration 75: the correction popup is quiet type, the boundary is every character that is not a letter or a digit, and Add to Dictionary puts the reader's own vocabulary in the menu

**Status:** accepted

**Supersedes:** three rules from the spelling autocorrect implementation foundation handbook
(`docs/architecture/inkvault-spelling-autocorrect-implementation-foundation-handbook-v1.md`). The
replaced rules, quoted:

> *"| Изменённые слова | акцентный цвет и насыщенность semibold |"* (§11.1, the popup geometry table)

> *"Изменения видны без цвета: изменённые слова отличаются также насыщенностью."* (§11.5,
> accessibility)

> *"**Граница** (символ, при вставке которого запускается запрос): - пробельные символы: пробел,
> табуляция, U+00A0; - `. , ; : ! ?`; - закрывающие скобки и кавычки: `) » ” ’ "`; - перевод строки
> `\n` (Enter)."* (§7.1)

Everything else in the handbook stands: the confidence formula, the window, the guarded
transaction, the suppression semantics, and §7.1's *window* character classes (the transparent
separators and hard breaks the **engine** works over are not touched — what is replaced is only
the **keystroke** set that closes a word at the app layer, and the popup's *type treatment*).

No ADR is superseded. ADR-0090/0091/0092 (the plan, the boundary apply, the pass) and ADR-0093
(the reader's no) all stand and are built upon.

---

## Context

Four field reports arrived together.

**1 — the popup shouts.** The correction word was painted in the accent colour at semibold weight.
That treatment was written for the old popup, which carried a hint line and a third line of prose
under the correction — in that context weight and colour were the only thing that separated the
changed words from the explanation around them. Iteration 73 removed all of that: the popup is now
one row of corrected text plus a close button. A single line of text needs no emphasis to be
readable — the emphasis reads as noise, and the accent colour implies the text is interactive in
the accent sense (a link, a selected item) when it is not. The reader asked for plain text colour,
no weight, rounder corners, and a barely-visible vertical line between the correction and the
close button, "the way the status bar separates plugins from system items".

**2 — the boundary is narrower than the reader's hands.** The reader types `,` after a word and
expects the correction to land exactly as it does on a space. §7.1 enumerated a boundary set that
stops at sentence punctuation and closing brackets: a comma lands a correction, but an opening
bracket, a dash, a quote mark do not. The reader's request is the superset: *every* character that
is not a letter or a digit — punctuation, brackets, dashes, quotes — closes a word the way the
space does. Every character the old list named is inside the new rule, so nothing is lost.

**3 — the reader cannot claim a word from the menu.** The context menu on a flagged word offers
corrections and nothing else. The reader's own dictionary existed since iteration 72
(`spelling-user-dictionary.json`) but was reachable only by typing the word into a Settings
textarea. The natural gesture — right-click the red word, "Add to Dictionary", the red wave
disappears — did not exist, and the platform half (`learnWord` on macOS) cannot be undone, so
add and remove had to stay symmetric through the file the reader owns.

**4 — the claimed words were invisible.** A dictionary the reader cannot see is a dictionary the
reader cannot trust: a claimed word can never be flagged again, so it must be listable and
removable in one click. The Settings sections were the right home — a new nav entry, not a second
editor of the same JSON.

## Decisions

**D1 — the popup's correction is quiet type.** `rounded_md` → `rounded_lg`; the correction child
loses `.text_color(ACCENT)` and `.font_weight(FontWeight::SEMIBOLD)` and keeps the parent's
ordinary `TEXT` colour; a 1 px `BORDER.with_alpha(0.35)` divider of 72 % of the content height
stands between the correction and the close button — the same token the status bar uses for its
plugin/system separators. The width computation reserves the divider's room at the narrow end.
The §11.5 accessibility intent — the change is visible without colour — is served by the popup's
*shape*: it exists at all only when a correction stands, and its text *is* the correction.

**D2 — the boundary is one inserted character that is not a letter or a digit**, plus Tab's
four-space indent unit (which is four characters, not one, and keeps its own arm).
`boundary_inserted` replaces its four-literal `matches!` with the predicate;
`closed_word_range`'s tail predicate becomes "no letter or digit" from "no non-whitespace" — a
strict superset, so every existing case still passes. `BOUNDARY_SLACK_BYTES = 4` stays: the widest
honest multi-byte separator («—», three bytes) fits. The *typing* path
(`typing_context` / `word_run_at` / `dismiss_boundary`) is deliberately untouched — widening it
would split hyphenated words and re-arm requests the reader dismissed.

**D3 — "Add to Dictionary" writes the reader's file, and the wave is filtered against it.** The
menu row exists whenever the menu carries a spelling answer — including the flagged word with no
correction to offer — and the block's height counts the row from the first paint, so the menu
never jumps. Adding writes `spelling-user-dictionary.json` (atomic, capped — `insert` refuses to
evict, and a word the normaliser rejects is reported as such, honestly); the spell-check worker
then filters any flagged range whose word is claimed, so the wave, the menu and the autocorrect
plan all see the same filtered answer. The macOS `learnWord` half is attempted additionally and
its failure is logged, never surfaced: the file is authoritative, and the platform half cannot be
undone — which is exactly why the symmetric file path is the behaviour.

**D4 — the claimed words get a Settings section.** `SettingsSection::UserDictionary` lists the
words with a × on each row (one click, one removal), states the count, and explains that a removed
word returns to the wave. The section writes the same JSON the menu writes; each surface re-reads
before it writes.

## Consequences

- A correction now lands after `.`, `(`, `—`, `«`, an emoji, or any other non-word keystroke —
  which is what the reader's hands already assume. A pasted single separator character is
  indistinguishable from a typed one and is accepted; the plan's own guards make a misfire a
  no-op, not a wrong correction.
- The popup's type treatment is no longer an accessibility *weight* signal. The trade is accepted:
  the popup is a single-line affordance whose existence, position and text already carry the
  information, and the reader's report is that the emphasis was the defect.
- Words of 1–2 characters, mixed-script words and digit-bearing words still cannot be claimed —
  the normaliser refuses them, and the menu row reports the refusal instead of lying with success.
- Windows still has no platform `learnWord` half. The file path covers the wave on every platform;
  the system dictionary itself (e.g. other apps) is not taught on Windows. Reported as not done
  rather than half-done.
