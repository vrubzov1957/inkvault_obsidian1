# ADR-0183: Iteration 95 — the palette opens a new tab when the current one is locked, and a leading slash makes the whole query one phrase

- Status: Accepted
- Date: 2026-10-24

## Context

Two unrelated defects in the `cmd-p` palette, both of which made the field do something other than
what the reader asked.

**The commit target was hard-coded.** All four ways to commit a row — a path result, a content
result, a global path hit and a global content hit — called `navigate_to_file(.., CurrentTab)`. That
is right when the current tab is a scratch view of the file the reader is browsing. It is wrong in
two cases the reader hit: a **locked** tab, which by definition refuses to switch the file it shows,
and **no tab at all** (an empty workspace, or a vault opened with nothing restored). In both, the
commit either did nothing or replaced the one thing the reader had pinned.

**There was no way to search a phrase.** A loose query is a set of terms joined with `AND`: `/`-free
text like `alpha beta` matches `alpha and then beta`, and matches `beta alpha`, because the order and
adjacency of the words are not part of the query. That is the right default — it is what finds a note
when you half-remember the wording — but it cannot find *a quotation*.

## Decision

**A locked or absent tab is a new tab, decided once; a leading `/` is a phrase, carried as a field.**

*The commit target.* `palette_navigation_disposition()` answers `NewTab` when
`active_tab_is_locked()` or `active_tab.is_none()`, and `CurrentTab` otherwise. It is computed **once**
in `activate_search_selection` and used at all four commit sites, so the four cannot drift and a fifth
cannot be added with the old behaviour by copying a neighbour.

*The phrase.* `SearchOptions` gains `phrase: bool`. `SearchState::phrase_mode()` is
`!regex_search && query.trim_start().starts_with('/')` — one predicate, so the marker and the behaviour
cannot disagree — and `dispatch_query()` strips the marker before dispatch, because the `/` is a mode
switch and not part of the text to find. `literal_fts_query_with_options` then returns one
`quoted_literal` for the whole trimmed query, and `literal_match_ranges` disables the trailing-prefix
branch, so `/alpha bet` is a phrase rather than a prefix search.

Phrase mode also switches **off** the two paths that would answer with something else: the command and
path sections are cleared in `refresh_spotlight_fast`, and the global search is skipped in
`refresh_global_search_fast`. A phrase is a content question; a command row whose *name* happens to
contain the words is not an answer to it, and offering it is how the reader concludes the mode does
not work. The section header says `CONTENT · EXACT PHRASE` so the mode is visible in the surface it
changes.

Rejected alternatives:

- **A separate phrase flag on `SearchState` consumed at dispatch.** It would be a second source of
  truth beside the query text, and the debounce compares the options slice — a flag outside it would
  change the answer without changing the comparison, which is a stale result the spinner never covers.
- **Detecting "looks like a quotation"** (quotes in the query). Ambiguous: a note about quoting
  contains quotes, and the reader cannot tell which behaviour a given query will get.
- **Splitting the phrase on the client and re-joining with `NEAR`.** SQLite's `NEAR` takes a distance,
  and any distance other than adjacency answers the loose question again. One quoted string *is* a
  phrase query in FTS5, with no distance to get wrong.
- **A "new tab" button in the palette.** A second control for a decision the app can make, and the
  reader would have to notice the lock before choosing it.

## Consequences

- The four commit sites share one disposition, so "the palette respects a locked tab" is a property
  of the palette rather than of four code paths.
- Phrase mode is an *option*, so the debounce, the spinner, the "answer is owed" bookkeeping and the
  result generation all keep working unchanged — a phrase query and a loose query are the same
  machinery with a different option.
- `a_phrase_matches_adjacent_words_in_order_only` pins the three-way distinction over three documents
  (apart / reversed / adjacent) and asserts the loose query matches all three twice, which is what
  makes the difference between the modes a fact rather than a claim.
  `a_phrase_does_not_match_a_longer_final_word` pins that a phrase is not a prefix search.
- The mode is discoverable only through its marker and its header. That is a real cost, accepted
  because the reader asked for Obsidian's own convention, and Obsidian's convention is the marker.
