# InkVault — Iteration 55 report

**Date:** 2026-10-02
**Status: SUCCESS on every native gate.** Iteration 55 implemented the four field requests (R1–R4); a
second pass then applied five corrections the user asked for after looking at the first build (a sidebar
name filter, the rail's readout / cap / background, the expand-collapse direction glyph, and the vault
switcher's field position); a third pass applied four more the user asked for after looking at the second
(the sidebar filter row's geometry and its clear control, the plugin chooser's bound and fill, the find
hit's centring and off-screen-only scrolling, and the match counter's redesign); and a fourth pass applied
three more the user asked for after looking at the third (the plugin chooser's command card being *shrunk*
rather than clipped — the same defect reported twice — the find outline's geometry on marker lines and
wrapped rows, and the centred scroll landing on the hit's row rather than its block). A launch crash the
fourth pass introduced was then found and fixed (the outline read its text layout before GPUI had shaped
it); see *Regression fix*. Final: audit
**`PASS=763 FAIL=0`** (763 guards), `cargo clippy --workspace --all-targets --locked -- -D warnings`
clean, `cargo fmt --all --check` clean, **`cargo test --workspace --locked` 595 passed / 0 failed** (21
result blocks), and the guard mutation probe **`non-vacuous 27/27`** on the second pass's new guards,
**`22/22`** on the third pass's five, **`33/33`** on the fourth pass's two new guards plus the two the pass
repointed and the two the crash fix added, and **`86/86`** on the full iteration-55 list once its
stale anchors were repaired (the first run of that list surfaced seven holes; see *Checks*).
**`cargo deny` is not installed in this environment and was NOT run.**
**Nothing here has been seen working on a host** — no GUI interaction is possible in this environment; see
*Checks* and *Known limitations*.

Baseline: the end of iteration 54 (`docs/adr/0053-…` accepted, audit `PASS=741 FAIL=0`, 587 tests).
Working doc: `docs/working/inkvault-iteration-55-worklog.md` (§0 the four requests verbatim, §1 the terrain
map, §2 the status board, §3 design decisions D1–D13, §4 execution log, §5 guard impact table, §6/§6b/§6c
the corrections' decisions C1–C12).
Decision records: `docs/adr/0054-…` and the corrections `docs/adr/0055-…`; handbook amendments
`35.41. Iteration 55` and `35.42. Iteration 55 (corrections)`.

## Diagnosis

The four requests are not four independent bugs. R1 and R3 are the same edit seen twice, and R2 and R4 are
both cases of a surface answering a question it did not have to ask.

### R1 — the mode rail becomes a horizontal strip in a full-width bar

The rail was the sidebar's first column (`render_sidebar` built `rail + tree` as one shell, `RAIL_WIDTH`
wide), so **hiding the sidebar hid the modes**, and the status bar was the editor column's last child, so
it stopped where the sidebar did. Three consequences fell out of the reconnaissance:

1. **The band of nothing between the top command bar and the sidebar (R3) is the tab strip's spacer.** The
   tab strip was a child of the window root and stood in for the sidebar's width with a `BG_SIDEBAR`
   spacer, so the sidebar had to start below it. Moving the strip into the editor column removes the spacer
   *and* frees the sidebar's top edge — R1 and R3 are one edit.
2. **`show_status_bar` was load-bearing for reachability.** The rail is the only entry point to the
   flat-files and git-changes panels; the command palette has entries for `note.new`, `folder.new`,
   `nav.search_all`, `nav.search_current_file`, `note.save`, `app.toggle_sidebar`, `editor.toggle_focus`,
   `app.settings` and `app.open_vault_manager` — and nothing else. A preference whose own description names
   the readouts would have taken two surfaces off the screen. Recorded as ADR-0054 §3.
3. **The vault selector had to leave the sidebar footer.** It is the only way to change vaults, so it
   cannot live in a panel that can be hidden. The footer was deleted and its settings gear moved into the
   panel's action toolbar.

### R2 — three palette defects with three different causes

- **No busy state.** The frame pump's gate was `self.search.mode == SearchMode::Global`, i.e. the palette
  was excluded *because it had no spinner to turn*. A slow query therefore looked exactly like a query that
  matched nothing.
- **The badge was an ordinal that was not an ordinal.** `hit.match_index` / `hit.match_count` are per-file
  occurrence numbers; `3 / 22` never meant "file 3 of 22", but that is what it reads as and only
  `crates/search-index` says otherwise.
- **Short queries were sent to the indexed search.** One and two characters match nearly every note, so the
  worker built a result set nobody could read and the surface looked hung while it did.
- A fourth, unrequested but in scope: a file-name row was the only row kind in the palette with no match
  marking at all.

### R4 — the spelling menu's height was decided after it opened

`spell_suggestion_request_at` refuses any offset that is not inside a `spellcheck_ranges` entry, so the set
of words the menu can be opened on is **exactly** the set the last completed spell-check pass flagged. The
menu nonetheless queued a worker request on demand, which meant it had to open a row whose height it did
not know and take that row away when the answer arrived — the jump in the report.

The fix is to make the pass answer for the words it already flagged. Asking a platform for a correction
costs a process launch (macOS JXA/`osascript`, Windows PowerShell + COM) and the lookup itself is a
dictionary hit, so a pass that has already paid for the launch answers for every word it flagged at
essentially no extra cost. The corrections ride in with the ranges, the menu reads that cache, and its
block is either exactly the rows it will keep or nothing at all.

## What was done

### R1 — the shell

- The root is now `topbar` / `body row (flex_1)` / `bar (flex_none)`. The body row holds the sidebar, the
  editor column and the right pane, so the bar spans the window and both side surfaces stop at its top
  edge.
- `render_activity_rail` is a **row** (`flex`, `items_center`, no `flex_col`) that keeps `BG_RAIL`; the
  controls are 22 px buttons with 14 px glyphs in a 28 px bar, built by one `rail_button` with `flex_none`,
  the `ACCENT`/`ICON_MUTED` pair, and a **left** insertion border (a top border would draw a line across
  the bar). The rail keeps its identity, its persisted order and its drag-reorder gesture.
- The section rule is a one-pixel vertical element (`RAIL_SECTION_DIVIDER_WIDTH` ×
  `RAIL_SECTION_DIVIDER_HEIGHT`) emitted only when plugin commands follow it.
- The search entry calls `on_quick_open(&QuickOpen, …)`; `SearchAll` and `cmd-shift-f` still exist, so the
  sidebar panel kept its own entry points.
- The vault selector (`top_vault_selector`, id `vault-switcher-trigger`) is the top-left chrome control,
  spanning the strip left of the sidebar toggle; the folder button is gone and the traffic-light pad stays
  an explicit child rather than left padding (padding is not a hitbox).
- The tab strip is a child of the editor column; the `BG_SIDEBAR` spacer is gone, which is R3.
- `show_status_bar` gates the readouts child alone. `render_status` never returns early. `status_bar_inset`
  answers "is the bar on screen" from `editor_focus_mode_active()` instead of from the setting.

### R2 — the palette

- `render_spotlight` reserves room for the busy glyph only while `search.search_in_flight`, and emits
  `loading_spinner_glyph()` after the query text so it paints above it. The frame pump's gate is now
  `matches!(self.search.mode, SearchMode::Global | SearchMode::Spotlight)`.
- The content row's badge is `match_count` alone, pluralised at one (`1 match` / `22 matches`).
- `SEARCH_MIN_INDEXED_QUERY_CHARS = 3` floors the indexed query **inside the palette's own arm** of
  `maybe_dispatch_search`, after the current-file scope and the empty query have both returned. Rows a
  longer query left behind are cleared. The sidebar's search panel is deliberately not floored (its
  correction strip and keyboard-layout remap are built for short queries), and the palette's file-name rows
  are not floored either (they are ranked in process from an in-memory path index).
- `spotlight_title_text` marks a candidate file name with the same `snippet_highlights` finder as a content
  snippet, against `SEARCH_MATCH_BG`; its terms come from `spotlight_highlight_terms`, i.e. from
  `spotlight_navigation_layout` when the keyboard-layout remap fired.

### R4 — the warm spelling cache

- `spellcheck.rs` gained `SpellcheckScan { ranges, suggestions }`, `SpellcheckResult::suggestions`, and the
  platform-neutral `dedupe_suggestions` / `normalize_suggestions`. A correction list drops blanks, the word
  itself (case-insensitively) and duplicates, and stops at `MAX_SUGGESTIONS` (10).
- Both backends were renamed `spellcheck_utf16_ranges` → `spellcheck_scan` and now return the corrections
  with the ranges: macOS via a new JXA `documentSuggestions(checker, text, ranges)`, Windows by refactoring
  the C# `SuggestWord` into a reusable `SuggestionsForWord(factory, checkers, preferred, supported, word)`
  and appending `#suggestions` + `word<TAB>guess…` lines to `CheckFile`'s output. Both cap at 96 words and
  skip a malformed suggestion line rather than failing the pass, so the two platforms cannot diverge on what
  a correction list is.
- `WorkspaceWindow` gained `spellcheck_suggestions: HashMap<String, Arc<[String]>>`, filled wholesale by
  `apply_spellcheck_result` and dropped together with the ranges by the new `clear_spellcheck_pass`.
  `ContextMenuSpelling::suggestions` became a non-optional `Arc<[String]>`.
- `request_context_menu_spelling` reads the cache and never queues a request; `spelling_block_height` has no
  pending allowance and returns `rows * 30.0 + 9.0` or zero; `render_context_menu`'s editor arm draws the
  block only when `!spelling.suggestions.is_empty()`. `apply_context_menu_spelling_result` and the routing
  function that chose between the two worker answers were deleted — the `Alt+Enter` popup still asks the
  worker directly, so the worker answer has exactly one destination.
- `rebase_spellcheck_cache_after_edit` moves the ranges and deliberately does **not** touch the cache: a
  rebase cannot change what a word spells.

## Corrections (iteration 55, second pass)

The user looked at the first build and asked for five changes. All five are recorded as ADR-0055 and
handbook `35.42`; the rules they establish are listed under *Architecture decisions*.

1. **A name filter at the top of the sidebar, in both file views.** The left panel gained a fixed,
   always-visible text field above the tree and above the flat list. It is a **filter of the names on
   screen, not a search**: it never reaches `maybe_dispatch_search` and never touches the index. It is a
   real `ElementInputHandler` field, so hotkeys, copy/cut/paste, select-all, double-click word selection
   and IME behave as in every other field, with an `×` on the right that clears it. In the tree the filter
   is applied **on top of** the cached projection (keying the cache on the query would throw the cached
   tree away on the first keystroke); it projects with every folder open, so it sees inside collapsed
   folders, and one reverse pre-order pass keeps a match's ancestors so the match still has a path back to
   the root. In the flat list it is a plain retain over the ordered file list. A new `matching_rows_with_manual_order`
   projection in `ui/file_tree.rs` implements the tree case and carries three unit tests.
2. **The rail carries no index readout, and the plugin modes are bounded.** The permanently displayed
   `indexed 259/259` left the bar; `IndexFinished` now calls `show_notice`, the TTL channel that floats
   over the content. The readout strip is `.justify_end()`, so nothing sits immediately right of the mode
   icons. Plugin modes are capped at `MAX_ACTIVITY_RAIL_PLUGIN_MODES` (16) and split at
   `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` (8): the first eight are inline, the surplus lives behind one
   `CHEVRON_UP`/`CHEVRON_DOWN` arrow that opens a derived popup (Bartender-style), mutually exclusive with
   the vault switcher.
3. **One uniform colour across the bar.** The rail's icons sat on a different ground from the bar. `BG_RAIL`
   is deleted from `ui/shell.rs`; the bar's single ground is `BG_TAB` and the rail is a transparent child of
   it. `ThemeColorRole::RailBackground` is deliberately kept (it still resolves) so a theme that names it is
   not broken.
4. **The expand/collapse-all control shows the direction it will take.** It now reads the tree's real state
   and paints `COLLAPSE_ALL` (chevrons facing each other) or `EXPAND_ALL` (chevrons pointing away). Two new
   SVGs, `assets/icons/collapse-all.svg` and `assets/icons/expand-all.svg`, are registered in `assets.rs`
   and declared in `icons.rs`; the old single `collapse.svg` and the `COLLAPSE` constant are gone.
5. **The vault switcher's name field is the menu header, not its footer.** The field body moved verbatim
   into `render_vault_switcher_search_field` and is now rendered as the popup's **first** child, above the
   list it filters, ahead of the rule and the two management rows.

The focus discipline is the one cross-cutting rule: the app now has four text surfaces that each want the
platform input session (vault switcher, sidebar search, find bar, sidebar name filter) and exactly one may
hold it. `focus_sidebar_filter` clears the other three, and every other surface clears `sidebar_filter.focused`
in return; `editor_accepts_platform_input` and the `*_targets_editor` gates exclude the filter so a keystroke
typed into it can never reach the editor.

## Corrections (iteration 55, third pass)

The user looked at the second build and asked for four more. All four are recorded as ADR-0055 §12–§15 and
handbook `35.42`; the rules they establish are listed under *Architecture decisions*.

1. **The sidebar filter row is the tab bar's height, with its `×` on the field.** The row was a few pixels
   short of the tab strip above it and drew a rule and a right gutter under the field. It is now
   `SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT` with a 26 px field, **no** bottom border, left-only padding, and
   the clear control painted absolutely **inside** the field at its right edge — appearing only while
   `!query.is_empty()`, and no longer the old `.invisible()`-but-present button, so an empty field uses the
   whole width and a filled one reflows by exactly the control's box.
2. **The plugin chooser fits the window and paints no fill.** Its bound is `max_h(relative(1.0))` — the
   padded overlay's own box, i.e. the window less one margin — instead of `relative(0.85)`, which came out
   shorter than the header plus two command cards and clipped the last card. The grey `rgba(0x00000088)`
   scrim is gone. The fill was never a decision: the picker had been folded into the iteration-21 "do not
   build fully occluded surfaces" skip, and the skip was the only thing painting anything behind it. The
   skip is now the full-pane transform preview **only**, so the editor is built behind the chooser; the two
   leaks that opening introduces are closed — `editor_accepts_platform_input` gains
   `&& self.plugin_command_picker.is_none()` and `on_key_down` stops every key at the dialog except Escape.
3. **A find hit is centred, and the viewport moves only when the hit is off screen.** The hit is queued as
   `EditorScrollRequest { source_line, centred: true }` and lands centred (scroll to top, then pull up by
   half the **measured** viewport, clamped at the document start). `editor_source_line_is_on_screen` skips
   the scroll entirely when the block is already visible, so the canvas is not nudged on every tick.
4. **The match counter left the bar and hangs off it.** It was the bar's bottom-left row, fused with it; it
   is now a sibling in a positioned wrapper (`find-in-file-block`, right-aligned), its own `BG_TAB` surface,
   only as wide as its reading, and the bar is shorter by the row it vacated. `find_count_label` reads
   `1 of 72 matches` — a sentence, not `1/72` — with `No matches` at a fainter alpha and a unit test pinning
   the wording and the stale-index clamp.

## Corrections (iteration 55, fourth pass)

The user looked at the third build and reported two more. Both are recorded as ADR-0055 §16–§19 (the ADR
numbers review rounds from the first correction, so its "third review round" is this pass) and handbook
`35.42`; the rules they establish are listed under *Architecture decisions*. The second item is the **same
defect reported for the second time**, and its description was the diagnosis.

1. **The plugin chooser's bottom card was still short.** The third pass widened the bound
   (`relative(0.85)` → `relative(1.0)`), which could never have fixed it, and measuring the new screenshot
   (`55-p-m2.png`, 2× scale) showed why: the second card was **50.5 logical px against the first card's
   68.5 px**. Nothing was clipped by `overflow_hidden`; the card had been **shrunk by the flex algorithm**.
   A command card is a flex item with the default `flex_shrink: 1` inside a shrinking viewport, so it was the
   child that gave way. The card is now `.flex_none()` — its height is its content and nothing above it may
   take a slice — and the scroll viewport is the only child that can shrink. The dialog's fixed chrome was
   compacted one step (`.p_5`→`.p_4`, `.gap_4`→`.gap_3`, and the card's `.py_2`), measured to reclaim 32 px
   against the 17.5 px the content overflowed, so the content now *fits* the cap (234 px in a 248.5 px box)
   rather than the cap trimming the content. The rule: **when a bounded dialog has to fit its content,
   compact the fixed chrome and make the content non-shrinkable — never let a content row be the child that
   gives way.**
2. **The find highlight was geometrically wrong on marker lines and wrapped rows, and the centring was
   "not quite right".** Three separate mechanisms, all in the same pipeline:
   - **The outline was built only on the *unsplit* render path.** Every row whose Markdown marker hangs —
     every list item, every indented row — is shaped as **two** layouts (the marker, then the text after
     it), and that path produced **no outline at all**. The outline is now built by one function,
     `find_match_outline_overlay(layout, visible_offset, ranges, active)`, called for the prefix layout at
     offset 0 and for the body layout at the prefix byte, both from the *same* row-relative range set; each
     overlay clamps a range to its own span and rebases it, so a range is drawn by the half of the row that
     actually holds it.
   - **The range was rebased on a line start the caller passed as a string.** `line_start_for_offset(row_text,
     offset)` could only ever be the identity — a row's visible text has no line ending — and it was wrong by
     construction on a two-layout row. `range_row_rects` lost its `text` parameter and now states the rule it
     depends on: **the range is in the layout's own byte space.** The premise is asserted rather than assumed
     by a new test, `a_rows_visible_text_never_contains_a_line_ending`, over all three projections. This
     retires ADR-0053 §2's rebase bullet.
   - **A collapsed run answered with its whole label for any match that merely touched it.** A collapsed run
     (`• ` for a list marker, the label of an embed, the ` ` a soft break becomes) draws *one* visible token
     for a whole source range, so a partial match has no per-byte rendering to map onto. `visible_ranges` now
     answers with the label **only when the match covers the whole source token** — which is how a `#` or `•`
     came to be outlined on its own while the text beside it stayed plain.

   The centring, §14's half-viewport rule, placed the **block's first row** in the middle. A line is not a
   row: a soft-wrapped line is several rows, so a hit on the third of them landed low — "some are centred
   correctly" was exactly the unwrapped ones. The request now carries the hit's **byte**
   (`pending_centred_scroll_offset`, replacing the line) as well as the line the tween interpolates, and the
   pull-up is shortened by the row's offset inside its block. That offset is the difference of two
   measurements from **one captured snapshot** — the row's own y from `spoken_row_extent` (the helper the
   Read Aloud band already uses to name a row) and the block's top from the geometry the editor already keeps
   — which makes it **scroll-invariant**. The byte is resolved to its block through the projection, never
   through `EditorAdapter::source`, because that accessor materialises the whole rope and this runs once per
   tween frame. Everything it cannot measure answers zero, i.e. the plain half-viewport rule — what the
   tween's travelling frames get, and what every non-find centred scroll gets always.

## Regression fix — the find outline read its layout before it was shaped

The fourth pass's outline overlay asked `EditorTextLayout::len()` **while the row was being built**, and
`TextLayout::len` unwraps the *shaped* inner, which does not exist until `prepaint` — one phase after
`render`. The first editor block therefore panicked (`called Option::unwrap() on a None value`, inside
`gpui::elements::text`), and because a hanging-prefix row is outlined through **two** layouts the panic
was reached on the very first block: the app opened and closed immediately. The crash report the user
supplied reads as a deep recursion, and it is one — the panic unwinding back through GPUI's recursive
`prepaint`/`layout_items` stack, which is why it was first mistaken for a stack overflow.

The overlay now asks the one question that does not need the layout — *are there any ranges at all* — at
build time, and resolves the span, the clamp and the row rectangles inside the paint closure, where the
layout is shaped. That is exactly where `range_row_rects` already read it on the unsplit path before this
iteration, which is why no unit test saw the regression: it needs a real window, a real `prepaint`, and a
block.

**Verified by running the built binary** against the vault that crashed it (`/Users/user/Desktop/1212`):
before the fix it aborted ~1.4 s after launch with the panic at `window.rs:34659` in
`find_match_outline_overlay` reached from `render_editor_block`; after the fix the window stays up. The
guard `Iteration 55 a find outline is drawn in the layout that holds the range` gained two assertions —
the empty-range check is the only build-time decision, and `layout.len()` must appear *after* the paint
closure opens — and its probe list gained two cases (**33/33** non-vacuous).

## Changed / new files

| File | Change |
|---|---|
| `crates/app/src/ui/window.rs` | The whole shell restructure, the rail as a strip, the vault selector, the palette busy glyph / badge / floor / name highlight, and the spelling cache + menu geometry. Corrections: `SidebarFilterState` and its semantics/renderer/dispatch, `split_activity_rail_plugins` + the overflow arrow and popup, the `IndexFinished` notice, the right-aligned readout strip, `render_vault_switcher_search_field`, and the state-dependent `collapse_tree_button`. Third pass: the filter row's height / divider / padding and the in-field clear control, the picker's `relative(1.0)` bound + scrim removal + shell-skip split, `EditorScrollRequest`/`pending_centred_scroll_source_line` + the centring helpers, and the `find-in-file-block` wrapper with `find_count_label`. Fourth pass: the card's `.flex_none()` and the compacted chrome, `find_match_outline_overlay` on both render paths, `range_row_rects` without `text` (`line_start_for_offset` deleted), the byte-based `centre_offset` on `EditorScrollRequest` with `centred_scroll_row_offset` / `editor_row_offset_in_block` / `editor_block_for_offset`, and the new `a_rows_visible_text_never_contains_a_line_ending` test. |
| `crates/app/src/models/editor_view_state.rs` | **Third/fourth pass.** `EditorViewState::pending_centred_scroll_offset` — the centred-scroll slot a find hit uses instead of `pending_scroll_line`; it holds a **byte**, not a line, because a line is not a row. |
| `crates/app/src/ui/editor_block.rs` | **Fourth pass.** `visible_ranges`'s collapsed-run arm answers with the label only when the match covers the whole source token; the new `a_collapsed_run_answers_with_its_label_only_when_the_match_covers_it` test pins all three cases. |
| `crates/app/src/ui/file_tree.rs` | **Corrections.** New `matching_rows_with_manual_order` name-filter projection (all folders open, ancestors kept) and three unit tests. |
| `crates/app/src/ui/shell.rs` | **Corrections.** `BG_RAIL` deleted, replaced by a comment; the theme role is kept. |
| `crates/app/src/ui/icons.rs` | **Corrections.** `COLLAPSE` removed; `EXPAND_ALL` / `COLLAPSE_ALL` declared and added to the test `ALL` list. |
| `crates/app/src/assets.rs` | **Corrections.** Two new arms: `icons/expand-all.svg`, `icons/collapse-all.svg`. |
| `crates/app/assets/icons/expand-all.svg`, `collapse-all.svg` | **New (corrections).** A pair of chevrons — pointing away vs facing each other. |
| `crates/app/src/spellcheck.rs` | `SpellcheckScan`, `SpellcheckResult::suggestions`, `dedupe_suggestions`, `normalize_suggestions`, the worker loop, and three new unit tests. |
| `crates/app/src/platform/macos.rs` | `documentSuggestions` in the JXA pass; `spellcheck_scan` replaces `spellcheck_utf16_ranges`; test extended to assert corrections exist. |
| `crates/app/src/platform/windows.rs` | `SuggestionsForWord` extracted; `#suggestions` section in the `CheckFile` payload; `spellcheck_scan`; an `in_suggestions` parser flag. |
| `crates/app/src/ui/sidebar.rs` | `RAIL_WIDTH` removed; the constant now points at `STATUS_BAR_HEIGHT` / `RAIL_BUTTON_SIZE` in `ui::window`. |
| `scripts/source-audit.sh` | 22 new Iteration 55 guards (PY55D–PY55W + two bundle guards), 8 guards renamed/repointed, the Iteration 30 rail guard repointed at `inline_plugins`, PY54J repointed away from the deleted `line_start_for_offset`, and three guards strengthened (see *Checks*). |
| `docs/adr/0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md` | **New.** 14 numbered decisions; `Supersedes:` two quoted ADR-0012 rules. |
| `docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md` | **New (corrections).** 19 numbered decisions (§12–§15 from the third pass, §16–§19 from the fourth); `Supersedes:` the "only its axis changes" half of ADR-0054 §1, the `BG_RAIL` clause of its rail validation bullet, and ADR-0053 §2's rebase bullet. |
| `docs/adr/README.md` | ADR-0054 and ADR-0055 appended. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Append-only amendments `35.41. Iteration 55` (15 rules) and `35.42. Iteration 55 (corrections)` (20 rules). |
| `docs/working/inkvault-iteration-55-worklog.md` | **New** (composed before the work; status board updated). |
| `docs/iteration_reports/inkvault-iteration-55-report.md` | **New** — this file. |

Not in the archive: `target/`, `dist/`, `plugins/*/target`, `sdk/*/target`, `node_modules`, caches, secrets.

## Architecture decisions

`docs/adr/0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md` (Status
Accepted) replaces two rules from ADR-0012 — quoted in its `Supersedes:` header:

1. *"File-tree visibility owns the whole left workspace sidebar (activity/plugin rail plus tree)."*
2. *"The root workspace renders the tab bar only when enabled and renders the activity rail/tree from the
   same sidebar visibility condition."*

The rules that are new, in one line each:

- **A mode rail cannot live inside the surface it switches.** It is a strip in the bar, so it is on screen
  in every state but editor focus mode.
- **A preference about a readout must not gate a surface.** `show_status_bar` gates the readouts only.
- **A strip that spans the window forces every surface it spans to stop at its top edge.**
- **A glyph that changes with the wall clock only moves when the window redraws** — the pump covers the
  palette now.
- **A badge is a count, not an ordinal, unless the number is an ordinal.**
- **A floor on a query belongs to the surface the floor was asked for** — the sidebar panel and the
  palette's path rows are deliberately outside it. This divergence is recorded as a cost in the ADR's
  *Consequences* and is a candidate for a later decision.
- **The set of words a spelling menu can be opened on is exactly the set the last pass flagged, so the pass
  should answer for all of them.** The menu's height is known before it opens.
- **The cache is keyed by the word lowercased, and an empty list is an answer rather than a miss.**
- **A guard whose name states a rule that has changed is renamed, not kept.**

`docs/adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md`
(Status Accepted) records the second, third and fourth passes. It retires the "only its axis changes" half of
ADR-0054 §1, the `BG_RAIL` clause of ADR-0054's rail validation bullet, and ADR-0053 §2's rebase bullet —
all three quoted in its `Supersedes:` header. ADR-0054 §3 (`show_status_bar`) and its `render_spotlight`
bullet are explicitly unaffected and remain in force. Its new rules, in one line each (the middle four are
§12–§15, from the third pass; the last four are §16–§19, from the fourth):

- **A surface that is a child of a painting surface paints no ground of its own.** The rail is transparent;
  the bar owns the ground. A theme role is not a shell token: `ThemeColorRole::RailBackground` is kept so a
  theme that names it is not broken.
- **A readout is not an event log.** `IndexFinished` reports itself once through the notice channel, and the
  readout strip is right-aligned so the space to the right of the mode icons stays empty.
- **A strip of chrome that can grow without bound is bounded by a display rule and one arrow** — 16
  installed, 8 inline, the surplus behind one arrow, no arrow when there is no overflow.
- **A popup's contents are derived, never stored.** Only the open bit is state.
- **A control that opens something shows the direction it will open.**
- **A name filter is not a search.** It narrows the names on screen and never reaches the index.
- **A filter must see inside collapsed folders, and it must keep a match's ancestors.**
- **A filter is applied on top of a cache, never folded into the cache key.**
- **A button that toggles between two states draws the direction it will take.**
- **A field belongs at the top of the list it filters.**
- **Claiming the keyboard means clearing the other claimants.**
- **The filter row is the tab bar's height, and its clear control rides inside the field.** No rule of its
  own, left-only padding, and the `×` claimed by the same `!query.is_empty()` condition that reserves its
  slot — never `.invisible()`.
- **A dialog is bounded by the window it floats in, and a modal need not grey the content it asks about.**
  `max_h(relative(1.0))` on the padded overlay, no scrim, the overlay still occluding the pointer; the
  workspace stays built behind the chooser and the editor yields the keyboard to it.
- **A found hit is centred, and the viewport moves only when the hit is off screen.**
- **The match counter is an attachment to the bar, not a row of it, and it reads as a sentence.**
- **A content row is never the child that gives way.** When a bounded dialog must fit its content, compact
  the fixed chrome and make the content non-shrinkable (`flex_none`); the scroll viewport is the one child
  that may shrink, and only when the window genuinely cannot hold the list.
- **A find outline is drawn in the layout that holds the range, and the offset that puts it there is applied
  once.** A range is in the layout's own byte space; the offset comes from the layout's `visible_offset`, not
  from a line start the caller passes.
- **A collapsed run answers with its label only when the match covers the whole source token.** A run that
  collapses a source range draws one visible token, so a partial match has no visible counterpart.
- **A scroll that centres a hit centres the row the hit is on, and it measures that row rather than assuming
  the block's first.** The row's offset inside its block is the difference of two measurements from one
  captured snapshot, which makes it scroll-invariant.

## Checks

All four native gates were run on the final tree, alone (no probe and no audit running concurrently).

| Check | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | **PASS=763 FAIL=0** (763 guards) |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **pass**, 0 warnings |
| Formatting | `cargo fmt --all --check` | **pass** |
| Tests | `cargo test --workspace --locked` | **595 passed / 0 failed**, 21 result blocks |
| Guard mutation probe (second pass's new guards) | `python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py scripts/source-audit.sh …/cases.iteration-55-corrections.json --root .` | **non-vacuous 27/27** (first run — no holes) |
| Guard mutation probe (third pass's five guards) | `… …/cases.iteration-55-corrections-2.json --root .` | **non-vacuous 22/22** (first run — no holes) |
| Guard mutation probe (fourth pass's two new + two repointed guards, plus the crash fix's two) | `… …/cases.iteration-55-corrections-3.json --root .` | **non-vacuous 33/33** (after three *case* repairs; see below) |
| Guard mutation probe (full iteration-55 list) | `… …/cases.iteration-55.json --root .` | **non-vacuous 86/86** (after repair; the pre-repair run named 7 holes — see below) |
| `cargo deny check` | — | **NOT RUN** — not installed in this environment |

The audit's only stderr is 32 pre-existing `fatal: unable to resolve revision: <path>` lines. They come from
the `gq` helper truncating its arguments to exactly one path (`local path="${!#}"`), so a guard that passes
two paths makes `git grep` read the first as a revision; the plain-`grep` fallback then runs and the check's
return code is still correct. Every affected check passes. This is a pre-existing harness wart, not a
regression, and it is recorded here rather than "fixed" by rewriting a helper ~700 guards depend on.

### What the corrections probe found

The second pass's 27 new-guard cases were non-vacuous on the first run, and so were the third pass's 22
cases (`cases.iteration-55-corrections-2.json`): both lists were built with every anchor pre-checked for
uniqueness and every mutation chosen to destroy the construct its guard reads (a constant's value, a
divider injected into the row slice, the format string itself, a `child(counter)` moved into the bar), so
neither surfaced a hole. The fourth pass's cases (`cases.iteration-55-corrections-3.json`) took **two** runs: the first was `28/31`, and all three misses
were *case* bugs, caught by the harness, not guard holes —

1. **VACUOUS on `self.editor_list.item_count() != map.blocks.len()`** — the mutation
   `!= map.blocks.len() + 1` only *extended* the asserted string, so the guard's substring test still
   matched. Fixed by mutating to `== map.blocks.len()` (destroy the sense, not lengthen the token).
2. **`mutation target not found` on `if self.editor.pending_centred_scroll_offset.take()`** — the source
   reads `if let Some(offset) = self.editor.pending_centred_scroll_offset.take()`. Fixed by anchoring the
   full `if let` form.
3. **`mutation anchor is not unique (5x)` on the card's `.flex_none()`** — the two-token anchor
   `.flex_none()\n.px_3()` occurs on several cards. Fixed by anchoring on the preceding comment line plus
   the two tokens.

The second run was **`31/31`**, and the tree was verified pristine afterwards (no `.probebak` left, only the
intended changes in `git status`). The crash fix then added two more cases to the same list — the build-time
empty-range check mutated away, and a length read hoisted back above the paint closure — and both were
non-vacuous on the first run, for **`33/33`**. The full 86-case iteration-55 list was not
non-vacuous on its first run after the corrections: it surfaced **seven holes** (the run was cut off by a
shell timeout before its tally, which is why the holes are quoted from its failure log rather than from a
number), all in *cases*, not guards, and all repaired (a seventh of the same kind was fixed proactively,
making eight cases touched):

1. **Three cases whose anchors no longer existed** — two mutating `.bg(BG_RAIL)` (the token is deleted) and
   one mutating `.justify_between()\n…gap_3()` (the readout strip is `.justify_end()`/`.gap_4()` now).
   `PROBE BUG: mutation target not found`.
2. **Two anchors that had *become* ambiguous**: `rems(RAIL_BUTTON_SIZE / 16.0)` and
   `.size(rems(RAIL_BUTTON_SIZE / 16.0))\n.flex_none()` are now used by the overflow arrow as well as the
   mode button. `PROBE BUG: mutation anchor is not unique`. Repaired by pinning the mode button with
   `.id(id)` — a neighbour unique to it.
3. **One VACUOUS case whose mutation only rewrote the line *after* the asserted text:**
   `self.spellcheck_suggestions = result\n.suggestions` → `….ranges` left the asserted
   `self.spellcheck_suggestions = result` intact. The mutation now replaces the asserted part itself.
4. **One VACUOUS case (and one caught proactively) where the guard greps a bare name in a file that holds
   it six times:** renaming only the `pub` field left five other occurrences matching. Both now use
   `"all": true` and a replacement with no overlapping prefix.

Two of the seven pointed at shapes the probe skill did not state explicitly — a mutation that only rewrites
the line after the asserted prefix, and a guard that greps a bare name the file holds many times — and both
were added to it. The lesson generalises: a change that deletes a token or adds a second user of a shared
constant invalidates probe anchors, so the case list has to be re-run with the guards, not just the guards.

`just`/`cargo` are not on the agent PATH; the gate was run with
`export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"`.

### What the guard work actually found

Three real defects were found by the audit and the probe in the first pass rather than by the compiler (the
correction passes added eleven more case-list findings, listed under *Checks* — eight from the full-list
repair and three from the fourth pass's probe):

1. **`gq` is `git grep`, i.e. POSIX BRE, so a pattern with metacharacters is a regex.** The new spelling
   guard searched for `spellcheck_suggestions: HashMap<String, Arc<[String]>>,`; `[String]` is a character
   class, so the guard reported "not found" on a clean tree. Fixed with `gq -Fq`. This is a rule the probe
   skill did not state and now does.
2. **A guard whose message is broader than its assertion is a guard that certifies nothing.** Three
   Iteration 55 assertions were rewritten to pin the construct with its context: the frame pump's *whole*
   gate instead of a bare `changed = true;` (which a dozen other blocks in `tick` also carry), the floor
   block instead of a bare `spotlight_content.clear()` (the palette arm has three earlier ones), and the
   call site of `request_context_menu_spelling` instead of its signature.
3. **An assertion that an `or` makes unconditionally true.** The Iteration 50 guard asserted
   `"editor_offset_for_pointer" in body("request_context_menu_spelling") or "SourceOffset" in
   body("request_context_menu_spelling")` — the second disjunct is the parameter's own type, so the
   assertion could never fail. It now pins the call site that resolves the offset from the painted rows.

Two guards were also repointed from `render_sidebar` to `render_activity_rail` (Iterations 30 and 31) and
one from a fixed 45-line window to a structural one (the sidebar shell), and the two root-assembly guards
had their slice tightened: `let quick_open =` … `\n    fn ` ran to the free functions and the test module
(2 500 lines for a four-line rule) and now stops at `render`'s own closing brace.

## Commands

Build, run, and verify by hand (a host with a display is required for the last group):

```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"

cargo build --workspace --locked
cargo run -p inkvault --locked -- --vault /path/to/a/vault      # opens the main window

bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Manual verification checklist:

1. **R1** — hide the sidebar. The mode rail stays on screen and the bar still spans the window; the sidebar
   and the right pane both stop at the bar's top edge. Click each mode in turn; drag one mode past another
   and confirm the left-edge insertion line. The divider is between the system modes and the plugins and is
   absent when no plugin contributes a mode.
2. **R1** — the top-left control is the vault selector, spanning the strip left of the sidebar toggle; the
   folder button is gone; clicking the selector opens the vault switcher.
3. **R1** — the search mode icon opens the command palette (not the sidebar panel); `cmd+shift+f` still
   opens the sidebar search.
4. **R1/R3** — with tabs visible, the sidebar's top edge meets the top command bar; there is no band of
   background between them.
5. **R2** — type a query in the palette that forces a content search: a glyph turns in the field while the
   query is outstanding. Each content row's badge reads `N matches`. Type one and two characters and
   confirm the CONTENT section says "Type at least three characters…" rather than "Searching…". Type a
   file-name fragment and confirm the matched part of the name is marked.
6. **R4** — right-click a misspelled word: the menu's height is fixed from its first paint and the
   corrections are at the top, above Cut/Copy/Paste. Right-click a word with no corrections: no block at
   all, and no jump. Right-click plain text: a plain Cut/Copy/Paste menu.
7. **R4** — `Alt+Enter` on a misspelled word still opens the popup and still asks the worker.
8. **Correction 1** — with a long tree, type in the sidebar filter: the tree narrows to matching names and
   keeps the ancestors of each match, reaching inside collapsed folders; a folder kept only by its own name
   shows no children. Switch to the flat list and confirm the same field narrows the file list. Use
   `cmd+A` / `cmd+C` / `cmd+V` and a double-click in the field; confirm the text never appears in the
   editor or the search field, and that `×` clears it. An empty query restores the full list.
9. **Correction 2** — the bottom bar's left end shows only the mode icons; nothing sits immediately to their
   right, and there is no `indexed …` readout. Trigger a reindex: the completion appears once as a floating
   notice and does not stay in the bar. Install more than eight plugin modes: the ninth and later move behind
   a single arrow; click it and confirm the popup lists exactly them, that the arrow flips, that clicking a
   mode closes the popup, and that a click outside dismisses it.
10. **Correction 3** — in the classic theme, the strip of icons is the same colour as the rest of the bar
    across the whole width; there is no darker rectangle under the icons.
11. **Correction 4** — with folders expanded, the sidebar's expand/collapse control shows chevrons facing
    each other; collapse everything and confirm it flips to chevrons pointing away.
12. **Correction 5** — open the vault switcher: the name-search field is at the **top** of the menu, above
    the vault list, with the rule below it.
13. **Correction 6** — the sidebar filter row is exactly the tab bar's height and there is no line under the
    field. With the field empty, nothing sits at its right and the field reaches the panel edge; type one
    character and the `×` appears on the field's right edge; clear it and the `×` goes.
14. **Correction 7** — open a plugin command chooser on a note with two or more commands: the editor stays
    visible behind the dialog (no grey fill), the **last** command card is fully on screen, and typing does
    not reach the editor.
15. **Correction 8** — with a long note, step through find hits: each hit lands in the **middle** of the
    viewport, and a hit that is already on screen does not move the canvas at all.
16. **Correction 9** — the match counter is a narrow block under the bar's right corner reading
    `1 of 72 matches` (never `1/72`), and the bar has no bottom row holding it.
17. **Correction 10** — open a plugin command chooser with two commands: **both** cards are the same
    height and the second is whole, with no scrollbar. Shrink the window until it genuinely cannot hold
    the two cards: the list scrolls, and the cards keep their height while they scroll.
18. **Correction 11** — search for a word that appears in a **list item** and in an **indented/heading
    line**: the outline is over the matched text and never over the leading `-`, `*` or `#`. Search for a
    term that also occurs at the start of a line next to a marker: no duplicate box, and no box the size of
    the match sitting on the line's first characters. Search for a term on the **third row of a soft-wrapped
    paragraph** and step to it: it lands in the middle of the viewport, not its first row.

## Known limitations

- **Nothing was seen working on a host.** No display, no GUI interaction, and no accessibility harness is
  available in this environment, so every claim above is source-level plus unit-test evidence. In
  particular the *visual* results of R1 (does the bar read as one strip? is 22 px/14 px the right weight?),
  R2 (is the glyph where the eye expects it?) and R4 (is 30 px per row right?) are unverified by eye, as
  are the third pass's three visual corrections: whether the filter row now meets the tab strip with no
  seam, whether the chooser's last card is genuinely on screen at the user's window size, and whether a
  centred hit reads as centred against the note. The fourth pass is *less* dependent on the eye than the
  third was — the card's height is a flex fact (68.5 px vs 50.5 px) and the outline's geometry is asserted
  — but whether the compacted chrome (`p_4`/`gap_3`/`py_2`) reads as too tight, and whether the outline's
  1 px stroke reads cleanly on a wrapped row, still need a host.
- **The find outline's geometry is asserted at the row-rect level, not the pixel level.** `range_row_rects`
  is pinned by unit tests and the guard, and `find_match_outline_overlay` is pinned by the guard, but the
  *rendered* stroke (dilated by `FIND_MATCH_OUTLINE_WIDTH`) was not sampled on a host; the Read Aloud band
  shares the same row-extent vocabulary and was seen working in an earlier iteration.
- **The Windows suggestion path is unexercised.** `SuggestionsForWord` and the `#suggestions` payload are
  written and parsed but cannot run here; only the macOS pass has an in-process test.
- **`cargo deny check` was not run** (not installed). No dependency was added, so the committed
  `Cargo.lock` is unchanged.
- **The sidebar panel and the palette no longer share one short-query rule.** This is deliberate (ADR-0054
  §10) and recorded as a cost; a future iteration may want to revisit whether the panel should floor its
  indexed query too.
- **The rail's reorder gesture was not exercised.** Its geometry moved from a column to a row, so the
  insertion line's *rendering* is asserted but its hit-testing under a real pointer is not.
- **The corrections' pointer and IME paths are source-level only.** The sidebar filter is a real
  `ElementInputHandler`, and its key/clipboard/caret/drag branches are asserted and unit-tested where they
  are pure, but IME composition, double-click word selection and drag selection were not exercised under a
  real pointer. The overflow popup's backdrop dismissal and the arrow's hit area are likewise asserted, not
  clicked.
- **The 16 / 8 cap numbers are a product choice, not a measured limit.** `MAX_ACTIVITY_RAIL_PLUGIN_MODES`
  (16) is the user's stated maximum and `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` (8) is where the arrow appears;
  neither was tuned against a real rail width, because the rail's width on a host was not measured.

## What matters next

1. **See it on a host.** R1 is a change of place, and a change of place is the kind of thing that is right
   in the source and wrong on the screen. The two numbers most likely to need a second pass are the rail's
   button size (22 px / 14 px glyphs) and the spelling block's row height (30 px). The corrections add three
   more to look at: where the inline/overflow boundary falls at eight, whether the notice is the right weight
   for "indexing finished", and whether the sidebar filter reads as a filter rather than a search box. The
   third pass adds three of its own: whether the filter row now meets the tab strip with no seam, whether the
   chooser's last card fits at the window sizes in use, and whether a centred hit reads as centred. The fourth
   pass is where two of those three were answered by measurement rather than by eye — the card was *measured*
   short (50.5 px) and the fix is structural — but the compacted chrome is the one new thing to look at, and
   the outline's stroke weight on a wrapped row is the other.
2. **The Windows correction path needs a real run** before the spelling cache can be called cross-platform.
3. **Watch the palette's floor.** If the CONTENT section now feels empty for two-character queries, the
   answer is a *different* empty-state affordance, not removing the floor: the cost the floor avoids (a
   worker spending its whole budget on a result set nobody can read) is real and measured.
4. **Two surfaces, two short-query rules.** If the divergence recorded in ADR-0054 §10 turns out to be
   visible to the writer, it should become its own ADR rather than drift.
5. **One more text surface is one more focus discipline.** The sidebar filter is the fourth field that
   claims the platform input session. If a fifth is added, the guard's floor of fifteen
   `sidebar_filter_accepts_platform_input()` call sites and the reciprocal `sidebar_filter.focused = false`
   clears are the pattern to copy — and the guard will need its own count raised deliberately.
