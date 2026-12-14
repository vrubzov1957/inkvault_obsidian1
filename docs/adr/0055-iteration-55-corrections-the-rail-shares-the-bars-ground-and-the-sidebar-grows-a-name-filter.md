# ADR-0055: Iteration 55 corrections — the rail shares the bar's ground and is bounded, indexing reports itself, the sidebar grows a name filter, the find bar centres its hit and hangs its counter off the bar, and a find outline is drawn in the layout that holds it

- Status: Accepted. The indexing-readout clause (§2) is superseded by ADR-0289 (iteration 122): the
  save/indexing slot again shows live `Indexing files {indexed}/{total}` progress while indexing.
  Extended twice in the same uncommitted iteration-55 change set. A second review
  round added the four decisions §12–§15, which correct the sidebar filter's row geometry, the plugin
  chooser's bound and fill, and the find bar's scroll target and counter. A third round added §16–§19,
  which make the chooser's command cards non-shrinkable, put the match outline in the layout that owns
  the range, narrow a collapsed run's answer, and centre the hit's *row* rather than its block. Nothing
  in §1–§11 is retired; §11's closing sentence about the clear control is replaced by §12, and §13's and
  §14's bounds are tightened rather than replaced by §16 and §19. §17 was then extended once more, in the
  same change set, with the clause that makes the outline read its layout at *paint* time: its first build
  read the length while the row was being built, and that panicked on launch.
- Date: 2026-10-02
- Supersedes: two rules from **ADR-0054** and one from **ADR-0053**. Quoted, in order:

  1. *"The rail keeps its identity, its persisted order and its drag-reorder gesture; only its axis
     changes."* (ADR-0054, Decision §1). The rail's axis was not the only thing that had to move: a
     strip that used to be a column with its own ground now shares the bar's, and a strip that could be
     as long as the plugin list is now bounded, with the surplus behind one arrow. Identity, persisted
     order and the drag-reorder gesture all survive — the second half of the sentence does not.
  2. *"The rail renderer is a row (`flex`, `items_center`, no `flex_col`) that keeps `BG_RAIL`…"*
     (ADR-0054, Validation, first clause of the third bullet). The row shape is still the rule; the
     `BG_RAIL` half is retired, because the rail no longer paints a ground of its own. The rest of that
     bullet — one `rail_button` with `flex_none`, the accent/muted pair and a left insertion border —
     is unaffected.
  3. *"**`range` is rebased on its line.** `line_start_for_offset(text, offset)` finds the byte after
     the last `\n` before the offset, and the range is shifted by it before `match_row_segments` sees
     it."* (ADR-0053, Decision §2, first bullet). There is no line start to rebase on: a visual row is
     one source line and a row's visible text never contains a line ending, so the rebase was the
     identity — and it read its line start out of a **string the caller passed**, which is the wrong
     answer on a row shaped as two layouts (the Markdown marker and the text after it). The range is now
     stated to be in the layout's own byte space, and the offset that puts it there is applied once, by
     the overlay, from the layout's own `visible_offset`. ADR-0053 §2's other two bullets — `bounds.left()`
     as the row's x, and the row's own y as its top — are unaffected and remain the rule.

  ADR-0054 §3 (the `show_status_bar` rule) and its `render_spotlight` validation bullet are unaffected
  and remain in force; the busy glyph still reads `search.search_in_flight` twice and the frame pump's
  gate still covers `SearchMode::Spotlight`.

  This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.42`
  amendment section. Nothing else is replaced.

## Context

Iteration 55 shipped in one pass and then the user looked at it. Five corrections came back, all of
them about the surfaces iteration 55 had just built or touched:

1. The left panel had no way to narrow a long list. The user asked for a fixed, always-visible
   **name-filter** input at the top of both the tree and the flat list — a real text field, with the
   keyboard and clipboard semantics every other field in the app has — that filters the **names on
   screen** and performs no file search of any kind.
2. The bottom-left of the mode rail carried a permanently displayed `indexed 259/259`. The user asked
   for it to go, for `indexed` to become a one-shot system notice when indexing finishes, for nothing
   at all to sit immediately right of the mode icons, and — separately — for the plugin modes to be
   capped (16 installed) with a Bartender-style overflow arrow once there are more than 8.
3. The rail's icons did not share the bar's background: in the classic theme the icons sat on black
   while the bar was grey. The user asked for one uniform colour across the full width.
4. The sidebar's expand/collapse-all control drew the same glyph in both states. The user asked for it
   to show the direction it will take — chevrons pointing outward versus inward.
5. The vault switcher's name-search field was the **last** child of its popup. The user asked for it at
   the top.

A second review round, after those five landed, added four more — again all about surfaces this iteration
had just built or touched:

6. The sidebar's name-filter row was a few pixels shorter than the tab bar above it, drew a rule across
   the panel under the field, kept a right gutter, and showed its clear `×` only when a character had been
   typed — by which point it was no longer the control the pointer met. The user asked for the row to be
   the tab bar's height, the field correspondingly taller, no divider, no extra right padding, and the `×`
   to sit **on top of the field at its right**, appearing only while there is something to clear.
7. The plugin command chooser opened with a grey fill over the whole editor, hiding the note it was asking
   about, and its height bound came out a few pixels shorter than its own header plus two command cards, so
   the **bottom card was clipped**. The user asked for everything to fit and for the fill to go — the fill
   *provided* it had been a deliberate decision; it had not.
8. A found hit landed against the **top** of the viewport, and the canvas was nudged on **every** tick. The
   user asked for the hit to be **centred**, and for the viewport to move **only** when the next hit is
   outside the visible editor.
9. The match counter sat in the find bar's **bottom-left**, fused with it, and read `3/20`. The user asked
   for it to leave the bar (the bar shrinking by the row it vacated) and return as a **narrow, right-aligned
   block with its own background, stuck to the bar**, reading `1 of 72 matches`.

Reconnaissance found that 2 and 3 are the same surface seen twice, and that 2 is really two rules: a
readout is not an event log, and a strip of chrome that can grow without bound will eventually break. It
also found that 7's fill was not a decision at all: the picker had been folded into the perf doc's
"do not build fully occluded surfaces" skip in iteration 21, and the skip was the only reason anything was
painted behind it — the grey was the *absence* of the editor, not a scrim that had been chosen.

A third review round, after those four landed, added two more — one of them the same defect reported for
the second time:

10. The plugin chooser **still** clipped its bottom card. The user's description is the diagnosis: the two
    Full/Partial cards read "as if they were made into a list that does not fit, and you can scroll them a
    little". The bound widened in §13 was the wrong fix for this, and measuring the screenshot showed why:
    the second card was **50.5 px tall against the first card's 68.5 px**. Nothing was clipped; the card had
    been *shrunk* by the flex algorithm, which is a defect no bound can widen away.
11. The find highlight was wrong in a way the user could describe but not localise: "if there is a `#` or a
    `*` at the start of a line, they can light up instead of the text in the line, or both the real found
    block and the line's start — sized like the found text — light up, duplicated". And the centring was
    "not quite right — some are centred correctly". Both are the same mistake seen from two sides: a line
    is not a row, and a range is not in the byte space of the layout it is drawn in.

Reconnaissance for 10 and 11 found the two mechanisms. For 10: the command card is a flex item with the
default `flex_shrink: 1` inside a shrinking viewport, so it was the child that gave way. For 11: the
outline was built **only on the render path that does not split a hanging Markdown prefix**, so every list
item and every indented row got no outline at all; the range was rebased on a line start the caller passed
as a string, which is the identity on a one-layout row and wrong on a two-layout one; and a collapsed run
answered with its whole label for any match that merely touched it, which is how a `•` or a `#` came to be
outlined on its own.

## Decision

### The rail and the bar

1. **The rail paints no ground of its own; the bar owns the ground.** The vertical rail was a column
   that had to paint behind itself, so it carried `BG_RAIL`. As a strip inside the bar it is a child of
   a surface that already paints, and a second ground on the child is what made the icons read as a
   darker band under a lighter bar. `BG_RAIL` is deleted from `shell.rs`. `ThemeColorRole::RailBackground`
   is deliberately **kept** — it still resolves, to the sidebar colour — so a theme that names it is not
   broken; the shell simply has no surface left that reads it. The bar's single ground is `BG_TAB`, and
   the rail's own children are transparent except for the one-pixel section rule and the hover/active
   fills of individual buttons.

2. **A readout is not an event log.** The status strip says what is true *right now* — save state,
   document statistics, the selection count — and it is right-aligned as a group so the space to the
   right of the mode icons stays empty. "The index finished" is true for a moment and then is simply the
   state of the world; parking it in the strip put a changing number in the first place the eye lands
   after the icons and left it there forever. `IndexFinished` now calls `show_notice`, which is the
   channel that already has a TTL and already floats over the content rather than sitting beside the
   rail. The strip is `.justify_end()` and carries no indexing child at all.

3. **A strip of chrome that can grow without bound is a strip that will break, so it is bounded by a
   display rule and one arrow.** `split_activity_rail_plugins` truncates the plugin entries to
   `MAX_ACTIVITY_RAIL_PLUGIN_MODES` (16) and then splits them at `ACTIVITY_RAIL_INLINE_PLUGIN_MODES`
   (8): the first eight are inline, the rest live behind a single overflow arrow. The truncation is a
   *safety* bound, not a display one — 16 is the number the user set as the maximum that may be
   installed, and the arrow is what keeps the eight-to-sixteen range on screen. A rail with no
   overflow renders no arrow.

4. **The overflow popup is derived, never stored.** Only `activity_rail_plugin_overflow_open: bool` is
   state; the popup's *contents* are recomputed every render by the same `split_activity_rail_plugins`
   call the rail itself uses, so an entry can be inline or in the popup and never both, and uninstalling
   a plugin simply makes its entry stop being listed. Storing the list would create a second copy of a
   fact the rail already derives, and the copy that goes stale is always the one that is not on screen.
   The popup is anchored above the bar's bottom-left corner, lays its entries out in
   `ACTIVITY_RAIL_OVERFLOW_COLUMNS` (4) columns, dismisses through an explicit full-window backdrop, and
   is mutually exclusive with the vault switcher — the two left-anchored popups never stack.

5. **The arrow shows what it will open.** The overflow control points up when it will open a popup
   above the bar and down once that popup is open, and takes the accent colour while open. It is
   deliberately not a `rail_button`: every entry that helper builds is a *mode* with a persisted
   position in the rail's order, and this control is chrome with no position that must never become a
   reorder drop target.

### The sidebar name filter

6. **A name filter is not a search.** The field narrows the names already on screen and does nothing
   else: it never reaches `maybe_dispatch_search`, never touches the index, and never changes which
   vault or which files exist. In the tree it filters the projected rows; in the flat list it retains
   the ordered file list. A query that matches no name shows an empty list, which is the honest answer
   to "show me the names containing this".

7. **A filter must see inside collapsed folders, and it must keep a match's ancestors.** A name filter
   that honoured the collapsed state would hide a match that is inside a collapsed folder, which is
   exactly the case a filter exists to rescue. The projection is therefore taken with **every** folder
   open, and then a single reverse pre-order pass keeps a row when its own name matches or when
   something below it survived. One pass, read backwards, is what makes "something below me survived"
   exactly "the deepest survivor is deeper than I am" — no recursion, no second walk. A folder that is
   kept only by its own name shows no children (`expanded` false), because nothing below it matched.

8. **The filter sits on top of the cached projection, it is not a term in the cache key.** The tree
   projection cache exists to avoid rebuilding an expensive ordering; keying it on the query as well
   would throw the cached tree away on the first keystroke, which is the cost the cache exists to avoid.
   The filter is applied to the cached rows, and the cache is rebuilt on the ordinary conditions only.

### The remaining three

9. **A button that toggles between two states draws the direction it will take.** The sidebar's
   expand/collapse-all control reads the tree's actual state (`any_expanded`) and paints
   `COLLAPSE_ALL` (a pair of chevrons turned to face each other) when there is something to collapse,
   `EXPAND_ALL` (the same pair pointing away) when there is not. Two new SVGs, `expand-all.svg` and
   `collapse-all.svg`, are registered in `assets.rs` and declared in `icons.rs`; the old single
   `collapse.svg` and the `COLLAPSE` constant are gone, because a glyph that means "collapse" in one
   state and "expand" in the other is a glyph that lies in one of them.

10. **A field belongs at the top of the list it filters.** The vault switcher's name-search field was
    the popup's last child, which put the one control that narrows the menu below every row it narrows.
    It is now the popup's first child — the menu header — followed by the rule and the two management
    rows. The field body moved verbatim into `render_vault_switcher_search_field`, so its caret,
    selection, placeholder and `ElementInputHandler` wiring are unchanged.

11. **Claiming the keyboard means clearing the other claimants.** The app now has four text surfaces
    (vault switcher, sidebar search, find bar, sidebar name filter) that each want the platform input
    session, and exactly one may hold it. `focus_sidebar_filter` sets the filter's own focus bit and
    clears the sidebar search's, the find bar's and the vault switcher's; every other surface that takes
    focus clears `sidebar_filter.focused` in return. The filter's own field is a real
    `ElementInputHandler`, so hotkeys, copy, cut, paste, select-all, double-click word selection and
    IME composition all behave as they do in every other field, and `editor_accepts_platform_input` and
    the `*_targets_editor` gates exclude the filter so a keystroke typed into it can never reach the
    editor. The clear control's slot and its painting are one condition, which is §12's rule: an empty
    field keeps its whole width, and a filled one gives up exactly the control's box.

### The second review round

12. **The filter row is the tab bar's height, and its clear control rides inside the field.** The row that
    meets the tab strip above the sidebar is `SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT` — not a height of its
    own — because a row a few pixels shorter leaves a seam where the sidebar's top edge steps in under the
    strip. The row draws **no rule** of its own: a divider under it separates the field from the list it
    filters rather than from the chrome above it, and the field already draws its own border. The field pads
    on the **left only** (`.pl_2()`): its right edge belongs to the clear control, so the field reaches the
    panel's edge instead of stopping short for a control that is not there yet. The control is painted
    **absolutely inside the field and last**, after the input handler, so it is what the pointer meets first;
    it is claimed by the same `!query.is_empty()` condition that reserves its slot, and it is **not**
    `.invisible()` — an unpainted control that still claims layout space is the defect this replaces. The
    reserved slot and the painted control share one condition, so an empty field uses the whole width and a
    filled one reflows by exactly the control's box.

13. **A dialog is bounded by the window it floats in, and a modal need not grey the content it asks
    about.** The chooser's height bound is `max_h(relative(1.0))` — the overlay's own box, which the
    overlay's `p(px(12.0))` turns into "the window less one margin" — rather than a fraction of the window
    (`relative(0.85)` came out a few pixels shorter than the dialog's own header plus two command cards, and
    the last card was clipped). The overlay carries **no fill**: a scrim that greys the whole editor hides
    the note the dialog is asking about, and the choice it offers is a choice about that note. The dialog
    reads as a window over the editor from its own border and shadow, and the overlay still `.occlude()`s the
    pointer, which is the part of a modal the user acts on. Because the fill was the *only* thing the
    iteration-21 occlusion skip was producing for this dialog, the skip was split: the workspace is built
    behind the chooser (the full-pane transform preview keeps its skip), and the two leaks that opening
    introduces are closed — `editor_accepts_platform_input` gains `&& self.plugin_command_picker.is_none()`
    and `on_key_down` stops every key at the dialog except Escape, which is handled above it.

14. **A found hit is centred, and the viewport moves only when the hit is off screen.** The editor's own
    scroll already puts a line against the top edge, which is the wrong place for a search result the eye
    is trying to land on. A find hit is queued as `EditorScrollRequest { source_line, centred: true }` — the
    same animation path every editor scroll takes, so the "no tween starts inside a render" rule still holds
    — and lands centred by scrolling the line to the top and then pulling up by **half the measured
    viewport** (`scroll_by(px(-half_viewport))`, which the list clamps at the document start, so a hit near
    the top of a note stays on screen). The viewport is **not** moved when the hit is already on screen:
    `editor_source_line_is_on_screen` is a hit test of the block's measured bounds against the viewport on
    screen now, and a match it can already show is left where it is. The centred request is carried by its
    own field (`pending_centred_scroll_source_line`) rather than by `pending_scroll_line`, so the two kinds
    of scroll never contend for one slot.

15. **The match counter is an attachment to the bar, not a row of it, and it reads as a sentence.** As a row
    across the bottom of the bar it read as a third field and made the bar tall enough to cover a line of
    the note it was reporting on; it is now a sibling of the bar inside a positioned wrapper
    (`find-in-file-block`, `items_end`), hung off the bar's bottom-right corner, so the rows above it keep
    their full height and the bar shrinks by the row it vacated. The block is **its own surface** (`BG_TAB`,
    `rounded_md`, `border_1`) and only as wide as its own reading — the wider of the counter and the
    transient event message, sized by an invisible copy of both, so it does not resize the moment a message
    replaces the count. It reads as a sentence, `find_count_label` → `"1 of 72 matches"` (and `"No matches"`
    when there are none, at a fainter alpha), never the slash form `1/72`, which reads as a fraction or an
    ordinal and is neither.

### The third review round

16. **A command card is never the child that gives way.** The chooser's bound (§13) is the window, and the
    window is what it is, so *something* has to yield when the content is taller than the cap. With the
    default `flex_shrink: 1` the thing that yielded was the card: on the reported window the second card
    of a two-command plugin came out **50.5 px against the first card's 68.5 px**. It was not clipped by
    the dialog's `overflow_hidden` — it had *shrunk*, which is why the same defect survived a round of
    bound-widening. The card is now `flex_none()`, so its height is its content and nothing above it may
    take a slice; the scroll viewport is the only child that can shrink, and it shrinks only when the
    window genuinely cannot hold the list. The fixed chrome is one step tighter (`p_4` + `gap_3` + a
    card's `py_2`, measured to reclaim 32 px against the 17.5 px the content overflowed), which is what
    makes the content *fit* the cap rather than the cap trim the content. The rule: **when a bounded
    dialog has to fit its content, compact the fixed chrome and make the content non-shrinkable — never
    let a content row be the child that gives way.**

17. **A match outline is drawn in the layout that holds the range, and the offset that puts it there is
    applied once.** The outline was built only on the *unsplit* render path, so every row whose Markdown
    marker hangs — every list item, every indented row — was shaped as two layouts (the marker and the
    text after it) and got **no outline at all**. It is now built by one function,
    `find_match_outline_overlay(layout, visible_offset, ranges, active)`, called for the prefix layout at
    offset 0 and for the body layout at the prefix byte, both from the *same* row-relative range set:
    each overlay clamps a range to its own span and rebases it, so a range is drawn by the half of the
    row that actually holds it and a range wholly in the other half contributes nothing. This is also
    what retires ADR-0053 §2's rebase: the mapping now comes from the layout's own `visible_offset`
    rather than from `line_start_for_offset(row_text, offset)`, which could only ever be the identity
    (a row's visible text has no line ending) and was wrong by construction on a two-layout row.
    `range_row_rects` loses its `text` parameter and states the rule it depends on: **the range is in
    the layout's own byte space.** The premise is asserted rather than assumed —
    `a_rows_visible_text_never_contains_a_line_ending` checks all three projections.

    **And that layout is read at *paint* time, never while the row is being built.** `TextLayout::len`
    unwraps the inner that `prepaint` creates, and `prepaint` runs one phase after `render`, so asking for
    the length while the row was built panicked — on the very first block, because a hanging-prefix row is
    outlined through two layouts — and took the window with it. The only decision the overlay may take
    without the layout is whether there is anything to draw at all; the span, the clamp and the row
    rectangles belong inside the paint closure, which is also where `range_row_rects` already read the
    layout on the unsplit path.

18. **A collapsed run answers with its label only when the match covers the whole source token.** A
    collapsed run draws *one* visible token for a whole source range — the `• ` a list marker becomes,
    the `IMAGE · x` an embed becomes, the ` ` a soft line break becomes — so there is no per-byte
    rendering of it to map a partial match onto. `visible_ranges` used to answer `0..label.len()` for
    **any** range that touched the run, which put an outline over a Markdown marker the writer never
    matched: the `*` or `#` at the start of a line lighting up while the text beside it stayed plain. A
    match that covers the token *is* the token and still answers with the label; a match that only
    touches it has no visible counterpart and answers nothing. The rule: **a range set is mapped run by
    run, and a run that collapses a source range can only answer for the whole of it.**

19. **The centred hit is centred on its row, not on its block.** §14 centred by scrolling the line to the
    top and pulling up by half the viewport, which places the line's **first** row in the middle. A line
    is not a row: a soft-wrapped line is several rows, so a hit on the third of them landed low on the
    screen — "some are centred correctly" was exactly the unwrapped ones. The request now carries the
    hit's **byte** (`pending_centred_scroll_offset`, replacing the line) as well as the line the tween
    interpolates, and the pull-up is shortened by the row's offset inside its block. That offset is the
    difference of two measurements taken from **one captured snapshot** — the row's own y from
    `spoken_row_extent` (the same helper the Read Aloud band uses to name a row) and the block's top from
    the hit-testing geometry the editor already keeps — which is what makes it **scroll-invariant**: the
    row and its block move together, so their difference does not grow with the correction it causes.
    Everything it cannot measure answers zero, i.e. the plain half-viewport rule, which is what the
    tween's travelling frames get and what every non-find centred scroll gets always. The byte is
    resolved to its block through the projection rather than through `EditorAdapter::source`, because
    that accessor materialises the whole rope and this runs once per tween frame. The rule: **a scroll
    that centres a hit centres the row the hit is on, and it measures that row rather than assuming the
    block's first.**

## Consequences

The bar is one uniform colour end to end, and the space to the right of the mode icons is empty until
something is actually true. Indexing announces itself once, over the content, and then is silent. The
plugin modes are safe to install up to sixteen; past eight the rail grows one arrow instead of growing
wider. The sidebar can be narrowed by name in both views, and the narrowing reaches inside collapsed
folders and keeps the ancestors of what it finds. The expand/collapse-all control tells the truth about
what it will do. The vault switcher's field is where a menu's filter belongs. The filter row is the tab
bar's height with no seam under it and its `×` sits on the field's own right edge, appearing only when
there is something to clear. The plugin chooser fits its own content and floats over a live editor that
still shows the note it asks about. A find hit lands in the middle of the viewport, and the viewport stays
still until the next hit is somewhere it cannot show. The counter is a narrow readout stuck to the bar's
corner, saying `1 of 72 matches`. The chooser's second command card is whole again — a card is never the
child that gives way, so the reported window shows both cards at full height and the list does not have
to scroll. A find hit on a list item or an indented row is outlined at all, and the outline is over the
matched text rather than over the `•` or `#` that precedes it. A match that only reaches into a Markdown
marker no longer lights the marker up. And a hit that lands on the third row of a wrapped line is put in
the middle of the screen, not just its first row.

The cost is one more shared vocabulary to keep straight: a *row* is addressed by `spoken_row_extent`
whether it is the Read Aloud band, a find outline or the centred scroll, and the three must agree about
where the wrap boundaries are. They already did; what changed is that the third one now asks instead of
assuming. The second cost is that `range_row_rects` no longer protects a caller who passes a range in the
wrong byte space — the premise is asserted by
`a_rows_visible_text_never_contains_a_line_ending`, so a projection that ever put a line ending in a row's
visible text fails a test rather than silently drawing a box in the wrong place.

The cost is one more text surface to keep disciplined: every new focusable field must clear the filter's
bit and be cleared by it. That discipline is the one rule in §11 and the reason the filter's guard
asserts the fifteen call sites rather than the field's existence.

## Validation

- `render_activity_rail` contains no `.bg(` of its own (the only background token in it is the section
  rule's `BORDER.with_alpha(...)`), `shell.rs` declares no `BG_RAIL`, and `render_status` paints
  `BG_TAB` and is `.justify_end()` with no `.justify_between()` and no `self.search.indexing` child.
- `apply_event`'s `IndexFinished` arm calls `self.show_notice(if failed == 0 { … })` and does not assign
  `self.app.status_message`.
- `split_activity_rail_plugins` truncates to `MAX_ACTIVITY_RAIL_PLUGIN_MODES` and `split_off`s at
  `ACTIVITY_RAIL_INLINE_PLUGIN_MODES`; `render_activity_rail` emits the arrow only when
  `!overflow_plugins.is_empty()`; `render_activity_rail_plugin_overflow` calls the same split, chunks by
  `ACTIVITY_RAIL_OVERFLOW_COLUMNS`, anchors at `STATUS_BAR_HEIGHT` and dismisses through
  `activity-rail-plugin-overflow-backdrop`; `activity_rail_plugin_overflow_open: bool` exists and there
  is no stored `activity_rail_plugin_overflow: Vec<…>`.
- `rail_plugin_overflow_button` renders `CHEVRON_UP`/`CHEVRON_DOWN` by `open` and calls
  `close_vault_switcher` when it opens; `rail_plugin_button` clears the overflow flag before running.
- `matching_rows_with_manual_order` exists in `file_tree.rs`, projects with all folders open, and keeps
  a row when its name matches or a deeper row survived; `render_tree` applies it on top of the cache and
  `render_flat_files` retains by name; `sidebar_filter` appears nowhere in `maybe_dispatch_search`.
- `render_sidebar_filter` carries the three ids (`sidebar-filter`, `sidebar-filter-input`,
  `sidebar-filter-clear`), an `ElementInputHandler`, `icons::CLOSE` and `begin_sidebar_filter_pointer`;
  `focus_sidebar_filter` clears the search, find and vault-switcher focus bits; the four platform-input
  actions and the seven `EntityInputHandler` methods all branch to the filter; `editor_accepts_platform_input`
  is gated on `!self.sidebar_filter.focused`.
- `collapse_tree_button` branches on `any_expanded` between `icons::COLLAPSE_ALL` and `icons::EXPAND_ALL`;
  `expand-all.svg` and `collapse-all.svg` both exist, differ, and are registered in `assets.rs` and
  declared in `icons.rs`; `icons::COLLAPSE` no longer exists.
- `render_vault_switcher` calls `self.render_vault_switcher_search_field(cx)` before
  `vault-switcher-scroll` and before `vault-switcher-open-local`; the field body lives in the extracted
  method and uses `.mb_1()` rather than `.mt_1()`.
- `SIDEBAR_FILTER_HEIGHT` is `TABBAR_HEIGHT` and `SIDEBAR_FILTER_INPUT_HEIGHT` is 26; the filter row draws
  no `.border_b_1()`/`.border_color(BORDER)`; the field pads `.pl_2()` and not `.px_2()`; the clear control
  is painted after the `ElementInputHandler` and is `.absolute()` inside the field; the slot and the control
  are claimed by the same `.when(!query.is_empty(), |field| {`; the field contains no `.invisible()`; the
  text run gives up `SIDEBAR_FILTER_CLEAR_RESERVE`.
- `render_plugin_command_picker` bounds its dialog with `.max_h(relative(1.0))` and contains no
  `relative(0.85)` and no `.mx(px(28.0))`/`.my(px(24.0))`; the overlay carries `.p(px(12.0))` and no
  `rgba(0x00000088)`; the overlay still `.occlude()`s. The shell skip is `if transform_preview_open {`
  alone (`plugin_command_picker_open` appears nowhere), `editor_accepts_platform_input` carries
  `&& self.plugin_command_picker.is_none()`, and `on_key_down` handles Escape for the chooser **before** the
  `if self.plugin_command_picker.is_some() { … cx.stop_propagation(); }` arm that stops every other key.
- `scroll_to_active_find_match` returns through `editor_source_line_is_on_screen(line)` before it sets
  `pending_centred_scroll_offset` (never `pending_scroll_source_line`) and clears `pending_scroll_line`;
  `editor_source_line_is_on_screen` tests `bounds_for_item(item_ix)` against `viewport_bounds()`;
  `scroll_editor_to_source_line_centred` calls `scroll_editor_to_source_line`, then
  `centre_editor_list_on_top(row_offset)` and `sync_editor_top_anchor`, where `row_offset` comes from
  `centred_scroll_row_offset`; `centre_editor_list_on_top` scrolls by `half_viewport - row_offset` of the
  **measured** `viewport_bounds().size.height`; `centred_scroll_row_offset` answers zero unless
  `block_index_for_source_line(source_line)` is the hit's own block; `editor_row_offset_in_block` reads the
  row's y from `spoken_row_extent`, subtracts the block's top from the **same captured snapshot**, and
  refuses to read captured rows unless `editor_list.item_count()` equals the projection's block count;
  `editor_block_for_offset` resolves the byte through the projection and never calls `source()`;
  `prepare_editor_surface` consumes `pending_centred_scroll_offset.take()` through
  `request_animated_editor_scroll_centred(source_line, Some(offset))` and resolves the byte the same way on
  the frame that does not tween; `EditorScrollRequest` carries `centre_offset` and
  `start_pending_editor_scroll_tween` passes it to the centred scroll.
- `render_plugin_command_picker` gives each command card `.flex_none()` and `.py_2()`, keeps the scroll
  viewport at `.flex_initial()`/`.min_h(rems(0.0 / 16.0))`/`.overflow_y_scroll()`, and compacts its own
  chrome to `.p_4()`/`.gap_3()` under the `.max_h(relative(1.0))` cap.
- `find_match_outline_overlay` exists, takes `visible_offset: usize`, clamps every range with
  `range.start.max(span.start)`/`range.end.min(span.end)`, and calls `layout.range_row_rects(range.clone())`;
  `render_editor_block` builds it on **both** paths — `(prefix_layout.clone(), 0, find_ranges, active_find)`
  and `(layout.clone(), prefix_byte, find_ranges, active_find)` from one
  `prepared.find_match_ranges.as_slice()` — and the unsplit path's `match_outlines` uses the same builder;
  the overlay's only build-time decision is `if ranges.is_empty()` and `layout.len()` appears **after** the
  paint closure opens, so the layout is shaped by the time it is read;
  `range_row_rects` contains no `line_start_for_offset` and hands the range to `match_row_segments`
  unchanged; `a_rows_visible_text_never_contains_a_line_ending` asserts the premise over the editing,
  Reading and plain projections; the collapsed-run arm of `visible_ranges` requires
  `match_start == source_range.start.0 && match_end == source_range.end.0` before answering with the label,
  and `a_collapsed_run_answers_with_its_label_only_when_the_match_covers_it` pins all three cases.
- `find_count_label` returns `"No matches"` for zero and `"{} of {total} {}"` otherwise (no `/` in its
  body); `render_find_in_file` calls it, wraps the bar and the counter in `find-in-file-block`
  (`.items_end()`, `child(counter)`), no longer appends the counter to `rows`, keeps the counter out of the
  `bar.child(…)` chain, and gives the counter block (`id("find-count")`) its own `BG_TAB`/`rounded_md`
  surface with no `.w_full()`, sized by an invisible `.flex_col()` copy of both readings.
