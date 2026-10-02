# ADR-0054: Iteration 55 — the mode rail becomes a horizontal strip in a full-width bottom bar, and the spelling block is resolved before its menu opens

- Status: Accepted
- Date: 2026-10-02
- Supersedes: two rules from **ADR-0012**. Quoted, in order:

  1. *"File-tree visibility owns the whole left workspace sidebar (activity/plugin rail plus tree)."*
     (ADR-0012, Decision). The rail is no longer the sidebar's first column: it is a strip inside the
     bottom bar, so it is on screen whether or not the sidebar is, and `sidebar_visible` no longer
     decides whether the modes are reachable.
  2. *"The root workspace renders the tab bar only when enabled and renders the activity rail/tree from
     the same sidebar visibility condition."* (ADR-0012, Validation). The rail's condition is now the
     bar's, and the tab strip is no longer a child of the root at all — it belongs to the editor
     column, which is what removes the band of nothing that stood between the top command bar and the
     tree.

  This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.41`
  amendment section. Nothing else is replaced.

## Context

Iteration 55 is a workspace-chrome request with four parts, and the first of them is a change of
*place* rather than of behaviour: the user asked for the mode rail to stop being a vertical column on
the left and become a Zed-style horizontal strip, taking the existing bottom status bar as its base
and stretching that bar across the whole window. Three smaller asks ride along: the command palette's
busy state and its two misleading readouts, a band of dead space between the top command bar and the
sidebar, and a right-click spelling menu whose height changes after it opens.

Reconnaissance found that the first request and the third are the same edit seen twice. The tab strip
was a child of the window root with a sidebar-coloured spacer standing in for the panel's width, and
the sidebar had to start below the strip because the strip was drawn over it. Lifting the strip into
the editor column removes the spacer *and* frees the sidebar's top edge to meet the top command bar.
The status bar was the editor column's last child, which is why it stopped at the sidebar's right
edge; making it a sibling of the body row makes it span the window and puts the two side surfaces
above it.

The fourth request has one cause, and it is not a matter of taste. `spell_suggestion_request_at`
refuses any offset that is not inside a `spellcheck_ranges` entry — so the set of words the menu can be
opened on is *exactly* the set the last completed spell-check pass flagged. The menu nonetheless asked
the worker for the corrections on demand, which meant it had to open a row whose height it did not know
and take that row away when the answer arrived.

## Decision

### The shell

1. **The mode rail is a strip inside the bottom bar, and the bottom bar is a sibling of the body row.**
   The root is `topbar`, `body row (flex_1)`, `bar (flex_none)`; the body row holds the sidebar, the
   editor column and the right pane. The bar therefore spans the window and the two side surfaces stop
   at its top edge — which is what the request means by "the sidebar and the right pane are above it".
   The rail keeps its identity, its persisted order and its drag-reorder gesture; only its axis
   changes.

2. **The tab strip belongs to the editor column.** A strip that spans the window needs a spacer to
   stand in for the sidebar, and that spacer *is* the empty band the report describes. As a child of
   the column it needs none, and the sidebar's top edge meets the top command bar.

3. **The bar is not optional chrome, so `show_status_bar` gates the readouts and never the bar.** The
   rail is now the only way to reach the flat-files and git-changes panels — the command palette has no
   entries for them — so a preference about readouts would take two surfaces off the screen entirely.
   The setting's own description already names the readouts ("save/indexing state and document
   statistics"). Editor focus mode is the one thing that hides the bar, and it hides the sidebar and
   the tab strip with it.

4. **The rail's controls are smaller than the vertical rail's, and the active treatment is unchanged.**
   22 px buttons with 14 px glyphs in a 28 px bar; `ACCENT` for the active icon, `ICON_MUTED` for the
   rest. The active state was always carried by the colour rather than by the size, so nothing is lost
   by shrinking it.

5. **The section rule is a one-pixel vertical element, and it is only emitted when something follows
   it.** A rule with nothing after it is a line the eye reads as a separator from nothing. The rail
   reads left to right, so a reorder insertion point is a *left* edge; the vertical rail's top border
   would draw a line across the bar.

6. **The search entry opens the command palette.** The palette is the one surface that searches
   commands, file names and note content from a single field, so it is what a search button should
   mean. The sidebar panel keeps its own entry points (its field and `cmd-shift-f` / `SearchAll`), so
   nothing became unreachable.

7. **The vault selector is the top-left chrome control and the folder button is gone.** The selector
   took the width the folder button and the drag area shared, and the sidebar toggle stays its right
   neighbour. The selector is the only way to change vaults, so it has to outlive the panel — which is
   exactly what the sidebar footer could not do. The footer is deleted and its settings gear moves into
   the panel's action toolbar. The traffic-light pad stays an explicit child rather than left padding,
   because padding is not a hitbox and a drag region overlapping a button swallows the button's clicks.

### The palette

8. **A busy glyph is shown while a query is outstanding, and the frame pump turns it.** The glyph is a
   function of the wall clock, so it only moves when the window redraws; the pump already wakes at
   `EVENT_PUMP`, and it reported a change for the sidebar's spinner alone. The palette used to be
   excluded on the grounds that it had no spinner to turn — which is exactly what made a slow query
   look like a hang. The field reserves room for the glyph only while it is on screen, and the glyph is
   emitted after the query text so it paints above it.

9. **The badge is the number of matches the file has, not the ordinal of the match inside it.**
   `match_index`/`match_count` are per-file occurrence numbers, so `3 / 22` never meant "file 3 of 22" —
   but that is what it reads as, and only `crates/search-index` says otherwise. The count alone is also
   the number that does not change between two rows of the same file, which is what makes the badge
   legible while scrolling a file's matches.

10. **The floor for the indexed query belongs to the palette.** The palette does not ask the indexed
    content search for a query shorter than three characters: one and two characters match nearly every
    note, so the worker spends its whole budget building a result set nobody can read and the surface
    looks hung while it does. The floor sits inside the palette's own arm of `maybe_dispatch_search`,
    after the current-file scope and the empty query have both returned, so neither of those is gated by
    it. Rows a longer query left behind are dropped rather than left on screen as answers to a query
    that is no longer typed, and the surface says which of the two reasons it is empty for. **The
    sidebar's search panel is deliberately not floored with it** — that surface is built around short
    queries, its correction strip offers "did you mean" and a keyboard-layout remap for exactly them,
    and the request that produced the rule was about the palette. The palette's file-name rows are not
    floored either: they are ranked in process from an in-memory path index, which is not the cost the
    floor exists to avoid.

11. **A candidate file name is marked with the same range finder as a content snippet, against the
    effective query.** A candidate found by its file name is exactly as much a match as one found by
    its body, and it was the only row kind in the palette with no mark at all. The terms come from
    `spotlight_navigation_layout` when the keyboard-layout remap fired, because the rows were found by
    the remapped query and marking the typed text would mark nothing on them.

### The spelling block

12. **The menu's height is known before it opens, because the pass that flags a word also asks for its
    corrections.** The corrections ride in with the ranges: asking a platform for a correction costs a
    process launch and the lookup itself is a dictionary hit, so a pass that has already paid for the
    launch answers for every word it flagged at essentially no extra cost. The menu reads that cache
    and never queues a request of its own, so its block is either exactly the rows it will keep or
    nothing at all. A word the pass could not answer for — a backend's own per-pass cap, or a backend
    that does not compute corrections in its document pass — draws no block rather than a row that
    vanishes.

13. **The cache is keyed by the word, and an empty list is an answer rather than a miss.** A document
    that spells one typo `Smaple` in one place and `smaple` in another has one entry. The rebase an
    edit performs moves the ranges and cannot change what a word spells, so it never invalidates an
    entry; the ranges and the cache are dropped together when the pass they came from is dropped. The
    map is replaced wholesale by each applied pass and the backend answers for a bounded number of
    words, so it needs no eviction policy of its own.

14. **The `Alt+Enter` popup is unchanged.** It is an explicit request about the word under the caret
    and it still asks the worker directly; only the right-click menu stopped asking. The worker answer
    therefore has exactly one destination, and the routing function that chose between two is gone.

## Consequences

The mode rail is reachable in every state except editor focus mode, and hiding the sidebar no longer
hides the modes. The bar is always 28 px of the window's height, and every floating surface that
reserved room for the old 24 px one now asks the bar for its inset rather than reading the setting.
The palette gains a busy state, loses an ordinal that was never an ordinal, and stops issuing an
indexed query it cannot answer. The right-click spelling menu has a fixed height from its first paint.

The cost is that the sidebar's search panel and the palette no longer share one short-query rule, which
is a deliberate divergence recorded in §10 and a candidate for a later decision.

## Validation

- The bottom bar is a sibling of the body row at the root, and the sidebar and the right pane are its
  earlier siblings inside that row; the tab strip is a child of the editor column and the
  sidebar-coloured spacer is gone.
- `show_status_bar` is read once in `render_status`, into a local, and the gate is on the readouts child
  alone; the rail is built outside it and the renderer never returns early.
- The rail renderer is a row (`flex`, `items_center`, no `flex_col`) that keeps `BG_RAIL`, and every
  entry is built by one `rail_button` with `flex_none`, the accent/muted pair and a left insertion
  border.
- `rail_search_button` calls `on_quick_open(&QuickOpen, …)` and does not call `activate_global_search`;
  `SearchAll` and its `cmd-shift-f` binding still exist.
- `render_spotlight` reads `search.search_in_flight` twice (the reserved room and the glyph) and the
  frame pump's gate covers `SearchMode::Spotlight`.
- The three-character floor is inside the palette arm of `maybe_dispatch_search`, clears
  `spotlight_content`, and is absent from the `Global` arm; `render_spotlight` names both empty-state
  reasons.
- The content row's badge is built from `match_count` alone and pluralises at one.
- `spotlight_title_text` uses `snippet_highlights` and `SEARCH_MATCH_BG`, and its terms come from
  `spotlight_highlight_terms`.
- `apply_spellcheck_result` fills `spellcheck_suggestions`, `request_context_menu_spelling` reads it and
  never touches `suggestion_requests`, `clear_spellcheck_pass` drops the ranges and the cache together,
  and `spelling_block_height` has no pending allowance.
