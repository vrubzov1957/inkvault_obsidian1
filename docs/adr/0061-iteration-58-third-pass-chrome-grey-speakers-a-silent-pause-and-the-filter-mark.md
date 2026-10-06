# ADR-0061 — Iteration 58 third pass: the speakers wear the chrome grey, a pause silences the status speaker, and the filters mark what they matched

**Status:** accepted

**Supersedes:** ADR-0060, in two places — the accent treatment of the two speaker indicators, and the
statement that `ReadAloudState::is_audible()` is by itself the answer to "is sound playing". Everything else in
ADR-0060 stands, as does every rule in ADR-0059.

ADR-0060 decided that

> "The glyph is the Read Aloud plugin's own speaker, painted in the accent, appended **after** the read-only
> lock so it is the breadcrumb's last element"

and that

> "`read_aloud_is_audible()` defers to `ReadAloudState::is_audible()`, the worker's own answer to 'a chunk is
> playing', so it is true only while audio is actually produced: `Preparing` is silent, a pause is silent, and
> a finished session is silent."

The second sentence was **wrong about the implementation**: the player's flag records that the chunk has
*started*, and a pause preserves it. Both statements are replaced below; the indicators' positions, their
gating questions, the copy confirmation and the follow-on-click behaviour are unchanged.

## Context

Three requests arrived after the second pass, all of them corrections to what that pass had just built.

1. **The two new speakers were painted in the accent, and they should be grey like the other icons.** The
   breadcrumb glyph and the status-bar glyph both used `ACCENT`. The bar already carries one accent — the mark
   for the control the reader is acting on — and two more competed with it; the read-only lock beside the
   breadcrumb speaker is drawn in the muted chrome, so the pair read as two different kinds of statement when
   they are the same kind.
2. **Pressing pause left the status-bar speaker on screen, and it must go.** A pause produces no sound, so the
   indicator that says "sound is playing" has to disappear. It did not. The window's predicate deferred to
   `ReadAloudState::is_audible()`, and that flag is **not** cleared by a pause.
3. **The filtered lists did not show which text matched.** The sidebar's name filter and the right pane's
   heading filter narrowed their lists, but a row arrived with no indication of *why*: the reader had to scan
   the label and guess which characters the query had hit.

## Decision

### The speakers wear the chrome grey

Both speaker glyphs are painted with `ICON_MUTED` — the same token the read-only lock and the rest of the
bar's chrome use. The accent is the shell's mark for the control the reader is acting on; these two glyphs are
statements *about* the file, so they belong with the lock and not with the accent. Nothing else about them
changes: the breadcrumb speaker is still the trail's last element, to the right of the lock, and the status-bar
speaker still leads the strip immediately left of `Saved`.

### The status speaker asks the player *and* the status

`read_aloud_is_audible()` is now

```rust
self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing
```

The player's flag alone is not the answer, and the reason is structural rather than incidental. In
`ReadAloudState`:

* `started()` sets `audible = true` — "this chunk has begun";
* `pause()` sets `status = Paused` and **leaves `audible` alone**, deliberately: `resume()` reads `audible` to
  choose between returning to `Playing` and going back to `Preparing`, so clearing it would make a resume
  re-prepare a chunk that was already playing;
* `completed()` while paused clears `audible` and defers the terminal event.

So `audible` means "the current chunk has started", which a pause preserves — it is the resume's input, not the
speaker's. The question the indicator asks is "is sound coming out right now", and the status is the half that
knows about the pause. The fix is therefore at the **question**, not at the flag: changing `pause()` to clear
`audible` would have silenced the icon and broken the resume's status transition in the same edit.

The other callers of `ReadAloudState::is_audible()` are untouched, and deliberately so: the editor's
spoken-chunk highlight (`read_aloud_highlights`) keeps using the flag directly, so a paused session still shows
the passage it is reading. The in-chunk band was already silent on pause, because `pause_read_aloud_clock`
freezes the anchor and `estimate_read_aloud_offset` returns `None` without it.

### The filters mark the text that matched

**One rule, asked two ways.** `FilterField::match_range(&self, text) -> Option<Range<usize>>` returns the byte
range of the first case-insensitive occurrence of the folded query in `text`, and `matches()` is written in
terms of it. A row the filter kept is therefore a row the highlighter can mark; two implementations of "does it
match" would be two chances to mark a row the filter kept for a different reason.

The range is measured in `text`'s own bytes, which is the space a highlight needs. A lowercased copy is not
usable as an index space: lowercasing can change a character's byte length — `İ` (U+0130) folds to `i` +
U+0307 — so an offset found in the copy can land inside a character of the original. The implementation folds
one character at a time and compares as it goes, with an ASCII fast path that compares bytes and allocates
nothing, because the sidebar asks this once per row per frame over every file in the vault.

**One look for the three surfaces.** `filter_match_highlights(filter, text)` builds the highlight — the
matched span in the primary text colour over `SEARCH_MATCH_BG` — which is the *same* look the search palette
already puts on its matched terms, because both answer the same question. The sidebar's tree, the sidebar's
flat view and the outline all call it, each with the field it filtered with, so a mark cannot point at text the
filter never looked at. The outline marks the label it **painted**, because the ellipsis may have cut the match
off and a range past the visible text would mark nothing at best.

## Consequences

* The two speakers and the read-only lock are one family of chrome marks; the accent is reserved for the thing
  the reader is acting on.
* `read_aloud_is_audible()` is stricter than `ReadAloudState::is_audible()`, and the difference is the whole
  point. A reader who sees the breadcrumb speaker and no status-bar speaker is looking at a paused or preparing
  session — the breadcrumb says "this note is being read", the status bar says "sound is playing".
* The pause now removes the status glyph. Because the predicate reads the status, the same edit also covers
  `Preparing` (never sounded) and any future status that is not `Playing`, without a second list of states to
  keep in step.
* `FilterField::matches` now costs one fold and one scan rather than one fold and a `contains`, and the ASCII
  fast path keeps the scan allocation-free. The Unicode path allocates per candidate start, which is bounded by
  the label's length and only reached by a non-ASCII query.
* A row matched only by a character the label does not show — a Markdown file whose label is its stem while the
  filter reads the whole file name, or a folder kept because a file *below* it matched — shows no mark. That is
  the honest answer: the label has no substring to mark. It is a pre-existing divergence between what the
  filter reads and what the row displays, recorded in "Known limitations" rather than papered over.
* The mark is the same mark the search palette uses, so the app has one visual language for "this text matched
  a query" across three surfaces that are otherwise unrelated.

## Verification

* `scripts/source-audit.sh` guard `Iteration 58 the breadcrumb shows the speaker while the voice is on this
  note` (amended): now pins the speaker in `ICON_MUTED`, that the accent form is **absent** from the
  breadcrumb, that the speaker is still painted after the read-only lock, and the gate and its predicate.
* `scripts/source-audit.sh` guard `Iteration 58 the bottom bar shows the player speaker while sound is playing`
  (amended): pins the status speaker in `ICON_MUTED` with the accent form absent, and the whole predicate
  `self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing`.
* `scripts/source-audit.sh` guard `Iteration 58 the filtered rows mark the text that matched` (new): pins
  `match_range`'s signature and the `matches`-delegates-to-`folded_match` shape; the ASCII byte comparison and
  the character-boundary start; the per-character fold; `filter_match_highlights` asking `.match_range` and
  painting `SEARCH_MATCH_BG`; all three surfaces calling it; each surface cloning the field it filtered with;
  and the outline marking the label it painted.
* All three guards were proven able to fail with `guard_probe.py` (`cases.iteration-58.json`, 76 cases over 12
  guard labels), including the two regressions this pass fixes: the status speaker painted in the accent, and
  `read_aloud_is_audible` dropping its status term.
* New `filter_field` unit tests: `a_match_range_marks_the_text_the_filter_matched`,
  `an_empty_query_marks_nothing_but_still_matches`, `a_match_range_survives_multibyte_text`,
  `a_match_range_is_measured_in_the_original_not_in_a_lowercased_copy` (the `İ` case, which a lowercased copy
  cannot index), and `matches_and_match_range_answer_the_same_question`.
* `cargo test --workspace --locked` (621 tests), `cargo clippy --workspace --all-targets --locked -- -D
  warnings` and `cargo fmt --all --check`.
