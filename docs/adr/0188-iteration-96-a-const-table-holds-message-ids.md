# ADR-0188: Iteration 96 — a `const` table holds message ids, and a label is translated where it is drawn

- Status: Accepted
- Date: 2026-10-25
- Amends: [ADR-0180](0180-iteration-94-the-message-id-is-the-english-text.md)

## Context

The command palette's nine commands lived in a `const` table of `&'static str`:

```rust
const COMMANDS: &[SpotlightCommandSpec] = &[SpotlightCommandSpec {
    id: "note.new", title: "New note", keywords: "create file markdown note", …
}];
```

The reader saw `New note`, `New folder`, `Search current file`, `Toggle sidebar`,
`Toggle editor focus mode` — and the second line of every command row, which is the keyword string
(`create directory folder`) — in English inside a Russian interface.

The obstacle is the same one iteration 95 recorded for `FONT_FILTER_PLACEHOLDER`: **a `const` cannot
hold a message id.** `tr` hands back an entry of a table that is parsed at runtime, so a
`const`-initialized field can only ever hold the source text. There are three ways out, and two of
them are worse than the problem:

- call `tr` on a *variable* (`tr(spec.title)`), which `scripts/i18n_catalog.py` refuses on purpose —
  a computed id is invisible to the extractor and therefore to every translator;
- move the table into a `OnceLock` built at runtime, which trades a compile-time table for a lazy
  initialization on a path the palette runs on every keystroke;
- keep the table as the English text and translate at the point of use, arm by arm.

The third is what `SettingsSection::title` already does, and what iteration 95 did for five label
functions. This iteration is the first time the pattern has to carry a **search surface** as well as
a label, which is the part worth writing down.

## Decision

**The table stays a table of message ids; two accessors translate it, arm by arm.**

- `SpotlightCommandSpec::localized_title(language)` and `localized_keywords(language)` are `match`es
  over the command's `action`, one `tr_in(language, "…")` per arm. The `match` is exhaustive over the
  enum, so a new command fails to compile until both its title and its keywords are named, and every id
  stays a literal the catalog extractor can see.
- The language is a **parameter**, not the process-wide setting, for the same reason `tr_in` exists
  next to `tr`: the property worth testing is "a Russian query reaches a command that is only named in
  English", and a test that set the global would race every other test in the binary. `ranked()` keeps
  its signature and delegates to `ranked_in(…, language())`.
- `title` and `keywords` keep the English text. They are the message ids, the tie-breaker in
  `ranked()`, and the half of the search surface that must not move when the language does.
- `fuzzy_score` puts **both** languages in the haystack and treats an exact or prefix hit on either
  title as the same score. A Russian reader typing «создать папку» reaches "New folder"; an English
  reader keeps every English keyword; and a translated name is not a second-class match.
- A haystack part is added **only when it says something the earlier parts did not**. This is not
  tidiness. In the source language every translation *is* the message id, so an unconditional
  concatenation put every word in the haystack twice — and the search is a *subsequence* match, which
  is strictly more permissive over a longer string: `zzzzzz` reached the focus command through
  `zen … maximize … zoom`, counted twice. `spotlight::commands::tests::unrelated_commands_are_filtered`,
  a test that predates this iteration, is what caught it. The invariant the dedup keeps is worth
  stating plainly: **in the source language the haystack is exactly what it was before translations
  existed**, so adding a language cannot change English ranking.
- The same rule is applied to the two labels this iteration touched outside the table: the find bar's
  tooltips are `tr("…")` literals at the call site (passed into the control builders as a parameter,
  never as a bare literal inside them — a tip that is a bare literal is invisible to the extractor and
  reads English forever), and the editor header's focus control reuses the palette's own id,
  `Toggle editor focus mode`, so one command cannot acquire two sentences.

Rejected alternatives:

- **A second table of translated specs.** Two tables to keep in step, and the `const` one would still
  be the one `ranked()` reads.
- **Storing the id in the table and the English in a JSON file.** That is the key-based design the
  message layer rejected in ADR-0180: the source language is the key precisely so a missing
  translation falls back to a finished sentence.
- **Translating only the titles.** The keyword line is on screen under every command row; leaving it
  English is the defect the reader reported, half-fixed.

## Consequences

- 18 new message ids (`9` titles + `9` keyword lines) and one shared id reused by the header. All 56
  ids this iteration adds are translated, and `scripts/i18n_catalog.py --coverage` moved from 600 to
  656.
- Ranking in English is unchanged **by construction**: the dedup makes the haystack byte-identical to
  the pre-iteration one, and `the_source_language_haystack_is_not_counted_twice` asserts it over the
  whole table plus the `zzzzzz`/`zzz` pair. In Russian a command can now outrank another through its
  translated prefix, which is the intent.
- `scripts/i18n_catalog.py` had to learn the third spelling of a lookup: `TR_LITERAL` now matches
  `tr`, `tr_args` and `tr_in`, and the computed-id check gained a second pattern (`TR_IN_ANY`) because
  one pattern cannot tell "the first argument was skipped, so the next thing is the id" from "there was
  no first argument". Without it, 17 ids became invisible and `--check` reported them as dead
  translations — the extractor going blind, which is the failure iteration 95 documented and this
  iteration re-discovered the moment the lookup changed shape.
- The pattern now has three instances (`SettingsSection::title`, `FontSettingTarget::title`, the
  command table). A future `const`-driven surface should follow it rather than invent a fourth shape —
  and the tell that it was skipped is a row that reads English while the catalog reports 100 %.
