# InkVault — Iteration 81 report

**Status:** **PARTIAL — eleven of fourteen reports implemented, two designed and deliberately not
built, one measured and only partly closed. Plus five corrections: the reader's runs found four
mistakes in this iteration's own code (§15–§16) and one refusal list that was a case short (§17),
and all are fixed.**

Read that status narrowly. Items 1–9, 11 and 14 are fixed in code with regression tests. Item 10 is a
measurement that **refuted** its own hypothesis and a tuning that follows from the measurement; the
remaining cost is named, not hidden. Items 12 and 13 are designs with their blocking facts stated —
neither has a line of code, and §11 says why shipping half of either would be worse than shipping
none.

**The one defect behind five of the reports.** Items 1, 3 and 4 were filed as three symptoms — a
half-second desync, a scrollbar that reaches the bottom early, a viewport that jumps on every
keystroke — and they are one defect: **a quantity computed from something other than the thing it
describes**. The editor shaped rows at the width it had *this* frame; the minimap's row model was
built at `settings.minimap_max_columns` on a worker ~400 ms later; the scrollbar's thumb length was
derived from that model; and the reveal asked for a *block* when the row it needed was a *line*. Four
answers to two questions, all of them late, none of them wrong in a way a single test could see.

**Task:** fourteen reports, numbered in the worklog (`docs/working/inkvault-iteration-81-worklog.md`).
Three decision records: ADR-0104 supersedes the wrap-aware extent of ADR-0084 and the settings-only
extent rule of ADR-0039/0065/0076; ADR-0105 extends ADR-0073 to the platform input path; ADR-0106
makes the correction underline a role of its own.

**Baseline:** clean tree at `86ee71f`. The audit was run in a separate worktree of that commit
(`git worktree add /tmp/iter81-base HEAD`): **PASS=874 FAIL=15**.

**After:** all four gates green — see §12.

---

## 1. One width, published by the surface that shaped it (item 1)

### 1.1 What was wrong

Three different answers to "how wide is a row of text":

* the editor shaped every row at `readable_width`, derived from `editor_list.viewport_bounds()` —
  the previous frame's layout, one frame old and therefore consistent with itself;
* the minimap's snapshot computed `visual_row_count` at `settings.minimap_max_columns` (83 by
  default — a *presentation* setting saying how wide the overview strip is drawn), on a worker
  thread, after `MINIMAP_UPDATE_DELAY` (400 ms);
* the scrollbar's thumb length came from that model through `wrap_aware_visible_units`.

So a toggle that changed the editor's width (sidebar, minimap, line counter) moved the text
immediately and the three readouts about half a second later — the report's 0.5 s — and the readouts
described a document shaped at a width the text never had.

### 1.2 The fix

`WorkspaceWindow` gained `editor_wrap_columns: Rc<Cell<usize>>`, and the editor's own render writes
it from the same two numbers it shapes with:

```rust
workspace
    .editor_wrap_columns
    .set(editor_wrap_columns(readable_width, ch_advance));
```

`editor_wrap_columns(readable_width, ch_advance)` is a pure helper (floor 16 columns, `0` for a
degenerate metric) and `minimap_effective_max_columns()` now answers it, falling back to the setting
only for a frame that has painted nothing at all. The snapshot is therefore requested at the width
the glyphs actually have, and — because the request signature includes the column count — a snapshot
computed at any other width is not adopted in the frame the width changed.

**What is not changed:** `settings.minimap_max_columns` still exists and still controls how wide the
strip is drawn. It stopped being a statement about the text.

---

## 2. The extent is measured, and both numbers are one function (item 3)

### 2.1 Two defects, one of arithmetic

**(a) The thumb reached the bottom while a page remained.** The extent was the settings estimate
(`viewport_height / nominal row height`), scaled by a wrap ratio taken from the minimap's row model.
On a wrapping note that ratio is wrong twice over — wrong width, late delivery — and because a
progress is `top / (total − visible)`, a too-small `visible` makes the denominator too large: the
thumb hits its track's end at a progress below 1 while the document still has a page to give.

**(b) The thumb jerked under uniform scrolling.** `editor_scrollbar_observed_units` walked the
captured rows and, for each partially visible row, multiplied the row's **hidden fraction** by its
**block's whole source-line span**. A captured row is one source line of a block, so on a ten-line
paragraph whose first line was half hidden the arithmetic reported the viewport as starting five
lines further down than it did — the thumb ran five times too fast until that paragraph scrolled
past, then settled. One jerk per paragraph, under perfectly uniform wheel input.

### 2.2 The fix

* `observed_line_contribution(row_top, row_height, viewport_top, viewport_bottom, line_source)`
  returns `(visible fraction, line_source + hidden_above)` — a row's fraction applied to the source
  line that row **starts at**, which is the only pairing that means anything.
* `editor_scrollbar_observed_units` passes each row's `line_index`, which is its block's first
  source line, and accumulates `visible_units` as the sum of visible fractions.
* `editor_scrollbar_frame(viewport_height, item_count)` is now **the** resolver: it reads the capture
  once and returns `EditorScrollbarFrameUnits { total_units, visible_units, top_units, at_real_bottom }`.
  The render, the drag target (`editor_scrollbar_target_offset`) and the minimap band
  (`minimap_viewport_rows`) all call it, so the three cannot disagree about one frame.
* The **extent** is the measured capture, adopted with hysteresis (§15.2); the **position** keeps
  ADR-0076's rule (the capture, unless a hand is dragging); `at_real_bottom` comes from the capture
  whichever authority names the position, because only a measurement can know the document's end is
  on screen.
* `wrap_aware_visible_units` is **deleted**. `editor_scrollbar_units` survives only as the documented
  answer for a frame that has painted nothing, and no caller reaches it after the first prepaint.

ADR-0104 records this and quotes the three clauses it supersedes, including the sentence from
ADR-0076 that said the extent stays on the settings estimate. ADR-0107 corrects ADR-0104's datum —
see §15.1, which is the part of this item that the first attempt got wrong.

---

## 3. The reveal refuses what it cannot see (item 4)

`reveal_active_caret` has a precise path (the shaped layout's caret y) and a coarse one. The coarse
one looks up the caret's block in the captured rows and compares the row's painted edges against the
viewport. That comparison is only meaningful when the row's **edges** say something about the caret,
and they do not in two cases:

* **A row taller than the viewport.** A long wrapped paragraph is one block and one row, so its top
  is above the viewport and its bottom below it while the caret sits comfortably inside. The old code
  answered "scroll up a screenful" on every keystroke, and the next frame's shaped pass pulled it
  back — the reported half-second jump, run twice for a multi-line paste.
* **A capture from another scroll offset.** Captured bounds are window coordinates from the previous
  prepaint; after a scroll they describe rows that have moved, and a delta computed from them lands
  on top of a scroll that already happened.

The pass now declines both: `coarse_reveal_scroll_delta` returns `None` for a row taller than the
viewport and for a row already inside, and the branch requires `editor_pointer_rows_are_current()`.
The one-row nudge survives only for a row the capture has never seen. The rule the old code broke is
kept: a source line is never substituted for a row (`unwrap_or(line)` is absent), and an unresolvable
or out-of-range row leaves the viewport alone.

**This item was wrong in its first attempt** — the row it asked for did not exist. §15.2 records what
that cost and what replaced it.

---

## 4. Floating sidebars (item 2)

`Settings → Interface → Floating sidebars` (a new row above Tabs) writes `floating_sidebars` in the
session settings (serde default `false`).

**On, and the editor is not in focus mode:** the two panels leave the body row — the editor gets the
whole width — and each becomes an overlay:

* two `FLOATING_REVEAL_EDGE` (6 px) strips at the window's left and right edges, each with an `id`
  (a GPUI element needs one before it can take `.on_hover`) whose hover sets `floating_panel`;
* `render_floating_panel` paints the revealed side as an absolute child inset by
  `FLOATING_PANEL_INSET` (8 px) at the panel's own width, `rounded_lg`, `border_1`, `shadow_lg`,
  `overflow_hidden`, and hides it on hover-out;
* the content is `render_sidebar` / `render_right_pane` unchanged — which is why **"shows its last
  mode" needed no new state**: `sidebar_panel_mode` and `right_pane_mode` already remember it, and the
  overlay is the same surface, not a copy of it.

**Off** (the default) the shell is byte-for-byte today's: the panels are ordinary children of the body
row, and neither the overlay nor the sensors is constructed.

**What is missing, and it is the one part of the report not delivered:** the reveal has **no
animation**. Zen slides and fades the panel in; this appears. GPUI can animate it, and the work is a
tween over the panel's offset with the tick pump turning frames — a change to the frame budget that
this iteration already spent on items 1/3/4. It is named here rather than left for the reader to
discover.

Two deliberate decisions worth stating: the panels are **hidden while the editor is in focus mode**
(focus mode owns the whole width by definition, and an overlay appearing because the pointer crossed
an edge while typing is a distraction, not a feature), and a side whose preference is off has **no
sensor at all** — a 6 px strip that reveals nothing would be a hit target with no outcome.

---

## 5. Three small contracts (items 5, 6, 8)

**Item 5 — the find field's border.** `find.rs` painted `border_color(if focused { LINK } else
{ BORDER })`. In the find bar the accent is already spoken for: it is the active match's colour and
the enabled option toggles'. A field that wears it on focus reads as "this match", not "you are
typing here". The border is now unconditional; focus stays legible through the blinking caret and the
selection, which are painted only in the field that owns the keyboard.

**Item 6 — the sticky status bar.** A search jump wrote `"Search match: <relative path>"` into
`status_message`, the slot that also carries "Saved", and nothing ever cleared it. It is now an
announcement through the notice channel, which retires itself, and it names the **file** rather than
the path — `file_name_from_relative_path` handles both separators, because a vault path is written
with `/` on every platform but can arrive from a session file written on Windows. The second message
on the same path (a file that changed on disk and was reopened) uses the same helper.

**Item 8 — the theme Apply button.** `control_button` was the only button shape in the block, so
Apply and Cancel looked alike. A `primary_control_button` shape now exists, and the theme block's
Apply is the only accent-filled control in it: the one decision in the block is the one that looks
like a decision.

---

## 6. The spinner means "the answer is still owed" (item 7)

The palette's glyph answered `search_in_flight`, which the worker clears when the first `Results` for
the current generation lands. Between the last keystroke and the dispatch there is a debounce window
(`SPOTLIGHT_CONTENT_DELAY`), and a scope or option change re-asks with the same text — in both states
nothing was in flight and the glyph was gone, so a slow query looked like a hang.

One predicate now answers for both surfaces:

```rust
fn search_is_busy(&self) -> bool {
    if self.search.search_in_flight { return true; }
    if self.search.changed_at.is_none() { return false; }
    let Some((_, scope)) = self.pending_search_dispatch() else { return false; };
    let (query, scope, forced_raw, options) = self.search_dispatch_signature(scope);
    query != self.search.last_dispatched_query
        || scope != self.search.last_dispatched_scope
        || forced_raw != self.search.last_dispatched_forced_raw
        || options != self.search.last_dispatched_options
}
```

`pending_search_dispatch` is the same function the dispatcher calls, so *what would I send* and *is
what I show still owed* cannot disagree about which queries exist. Both the sidebar panel and the
palette read it, and the tick pump that turns the glyph is gated on it for both surfaces.

**The index build is not a third leg of the predicate, deliberately.** `search.indexing` is already a
readout of its own in the status bar, and every index change clears `last_dispatched_query` before the
worker is spawned — so the next frame's signature comparison is true, the glyph turns again, and the
query is re-asked against the grown index. Keeping the glyph lit for the whole of a first-run index
would be a spinner that turns for minutes over rows that are already the best answer available.

---

## 7. A quote typed over a selection wraps it (item 9)

`Cmd+B` toggles a markdown wrap over the selection (`toggle_markdown_wrap`). The platform input path
did not: `replace_text_in_range` replaced the range it was given, and
`editor_platform_replacement_range` answers with the selection when there is one — so typing `"`
deleted the selected word.

* `EditorAdapter::wrap_selection_with_pair(open, close)` replaces the selection with
  `open + selected + close`, **keeps the word selected** (byte offsets inside the markers), and
  returns the ordinary `EditOutcome`, so undo is one step and the dirty state follows the same path as
  any other edit.
* `typed_pairs::wrap_pair_for_typed_text` is the table — `"`, `'`, backtick, `“`→`”`, `‘`→`’`,
  `«`→`»`, `‹`→`›` — and only **opening** characters appear in it. A closing quote, ordinary text and
  an IME composition all fall through to today's behaviour.
* `replace_text_in_range` tries the wrap first, and only when the platform is not composing.

ADR-0105 records the extension of ADR-0073. `crates/core/tests/selection_wrap.rs` pins the contract
from the core side: the wrap and the retained selection, the byte offsets for a guillemet (`8..13` —
`«` is two bytes, and the first version of the test asserted character offsets and failed), one undo
entry, a backwards selection, and a collapsed caret returning `Ok(None)` with no undo entry written.

---

## 8. The correction underline is a role; Horizon gets its light appearance (item 11)

`editor_block.rs` underlined a corrected word in `LINK`. In most palettes that is a cool blue —
wrong, but harmless. Horizon's link is `#E95378`, a red, so the same mark read as "this is an error",
which is the opposite of what a correction means: one token doing two jobs.

* `spelling.correction_underline` is a role in `ThemeColors` with a `CORRECTION_UNDERLINE` token in
  `ui/shell.rs`, stated as a **neutral** in every built-in family — the one cast that cannot be
  mistaken for a diagnosis in any palette.
* `Horizon Bright` is a second variant of the Horizon family, built from the repository's
  `horizon-light.json`, selectable like any other appearance. Its `text.muted`/`icon.muted` were
  darkened from `#7A716C` to `#6E655F`: the first attempt measured 4.28:1 against `#FDF0ED`, below
  the 4.5:1 floor the loader test enforces, and the test — not the eye — is what caught it.
* Two loader tests keep both facts: every variant states a `correction_underline`, and the family
  ships both appearances.

ADR-0106 records the role and restates (rather than deletes) the test that pinned the old rule.

---

## 9. The macOS spell checker, measured (item 10) — partial

The API was already right: the JXA script calls `NSSpellChecker.sharedSpellChecker`, disables
`automaticallyIdentifiesLanguages`, and intersects the misspellings of every configured dictionary
for a script run, which is what keeps a mixed Russian/English note from being checked as one language.
The debounce is 180 ms and the worker drains to the newest revision.

Timed against the extracted script on this machine:

| Input | `real` |
|---|---|
| 34-character note, script from a file | 0.12 s / 0.09 s / 0.10 s |
| the same, passed with `-e` as the app does | 0.12 s / 0.10 s |
| 14 KB mixed ru/en note | 0.27 s / 0.30 s |

**The hypothesis was refuted.** The reconnaissance blamed the `osascript` launch — a new process and a
fresh JXA compile per pass — and the plan was a persistent helper process. The measurement shows the
launch and the `-e` path cost the same ~0.10 s, so the persistent helper would have bought about a
tenth of a second while adding a long-lived child process, its own failure modes and its own lifecycle
in a GUI app. **The helper was dropped rather than built**, which is the useful result of the
measurement.

The variable cost is ~0.2 s per 14 KB and it is linear because the pass always starts at offset 0: on a
100 KB note that is ~1.4 s, which is the reported "sometimes 1–2 s".

Applied: the language lists are read once per pass instead of once per flagged word (a document with
ninety-six distinct typos was unwrapping eighty strings ninety-six times for an answer that cannot
change inside a pass).

Not applied, and named as the gap: an **incremental** pass. Scanning only the changed window and
rebasing the ranges outside it is a design change with its own traps (range rebasing, script-run
boundaries, the intersection over languages) and it belongs to an iteration that can give it the frame
budget. `platform/macos.rs` carries the measured numbers and the missing path in its own doc comment,
so the next reader does not re-derive them.

---

## 10. The punto switcher: what already existed, what was added (item 14)

The interaction the reader described is **already implemented** and was verified, not rebuilt:

* a word typed in the wrong layout is offered as a candidate from `keyboard_layout_token`, scored
  `EditKind::Structural` (ADR-0090/0093/0096);
* a replacement is triggered at a word boundary, not mid-word;
* undo after an accepted correction selects the word it replaced.

What was missing is a test that pins the layout candidate as the **only** thing that can rescue such a
word. `a_wrong_layout_word_is_rescued_only_by_the_layout_candidate`
(`crates/core/src/spelling/candidates.rs`) types `gthtdjl` — `перевод` on the wrong layout — and
asserts the candidate set is exactly one entry, of kind `Structural`. Its edit-one neighbourhood is
empty, so no substitution or transposition can reach it: if the layout token were ever dropped from
the candidate builder, that word would become uncorrectable and this test is what says so.

**What this iteration did not do:** there is no new platform integration, no per-application toggle
and no automatic switch of the input source. The report asked for the layout *fallback* inside the
existing autocorrect, and that is what exists.

---

## 11. Items 12 and 13 — designed, not implemented

Both designs are in the worklog §7 and are summarised here so the report stands alone.

### 11.1 The Git trash (item 12)

`.inkvault/trash/` inside the vault, mirrored under the note's own relative path — a dot-directory, so
the scanner and the index already skip it, and committed, so history follows the file. A delete is
`git mv` plus a commit carrying `InkVault-Trash:` / `InkVault-Trash-At:` trailers; a restore is the
`git mv` back with `InkVault-Restore:`; a purge is `git rm -r` with `InkVault-Purge:`. `git mv` stages
both sides so `git status --porcelain -M` reports one `R` rather than a `D` plus an untracked file —
the app's Git-changes panel is built from that output, and a delete that reads as two changes would be
a bug in the panel before it is a bug in the trash. Option-click on the sidebar icon enters *trash
mode*, which is a **reading of the commit trailers**, not of a directory. Limits: a 250 MB cap on the
trash's working-tree size with oldest-first eviction by `InkVault-Trash-At`, and a warning when `.git`
exceeds 500 MB **and** twice the live text, read from `git count-objects -vH` — a notice with a "run
`git gc`" hint, never an automatic `gc`.

**Why no code.** It changes what "delete" means, needs the trash-mode surface (a new list, two actions,
a mode on the sidebar icon), a commit-message contract other tools may read, and an eviction policy.
The move without the mode leaves notes in a folder the reader cannot see; the mode without the cap
grows without limit. Either half alone is worse than today.

### 11.2 Notes in their own windows (item 13)

`WorkspaceWindow` owns `vault: VaultModel`, and the document store, the adapters, the dirty state and
the save state all live inside it. A second window today would be a **second vault** — two document
stores over one directory, two dirty flags, two save paths — which is the divergence the single-writer
rule exists to prevent. `bootstrap.rs` already opens several kinds of window, so the plumbing exists;
what does not exist is a shared document model.

The shape: extract `VaultModel` into `Entity<VaultModel>` held by the app and handed to every window;
`WorkspaceWindow` keeps only what is per-window (its `ListState`s, layouts, scroll position, overlays)
and gains a `WindowRole` (`Vault` or `Note(document_id)`). A note window renders the editor and the tab
strip only, leaves the OS titlebar alone so the note's name is the window title (the reference is
`/Users/user/Dev/simplenote-macos`, which does exactly this), opens on Option+double-click in the tree
or the flat list, writes through the same adapter, and closes without asking.

**The blocker, named precisely:** the per-window caches (`editor_block_layouts`, `editor_pointer_rows`,
the projection, the shaped lines) are keyed by document and revision. Two windows on one document need
either two caches — two sets of measurements of the same rows — or one cache with two readers, which
is the borrow discipline the pointer-row capture already struggles with. That decision changes the
editor's ownership, which is the largest single refactor in this codebase, and it must not be attempted
in an iteration that is already changing the width authority underneath it.

---

## 12. Gates

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all -- --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **951 passed, 0 failed** (27 test binaries) |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=885 FAIL=15** |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain; reporting it as anything else would be a lie |
| plugin gates | `just fmt-check` / `just test` / `just build` in `plugins/*` | **not run** — no plugin file was touched this iteration |

### 12.1 The audit delta is measured against a baseline, not asserted

A failure count alone says nothing, so a clean worktree of `HEAD` (`/tmp/iter81-base`) runs the same
script: **PASS=874 FAIL=15**. The two `FAIL:` lists were diffed after every audit run; the run recorded
above leaves **only the fifteen baseline failures**, and the fifteen are identical by name.

The count moved by `+11` guards and `-0` removed, all of them accounted for in §13.

### 12.2 Two failures this iteration created, and what they taught

Both were **guards referencing code this iteration renamed or reshaped**, not behaviour regressions —
and both were found by the harness rather than by review:

* `Iteration 66 the caret reveal never substitutes a source line for a row` pinned
  `if let Some(item_ix) = item_ix`. The reveal now binds `Some((item_ix, line_in_block))`, so the
  guard failed. It was **re-pinned to the stronger statement** — the caret's own line inside its block,
  the `source_line_range_for_block` call, and the row matched on both coordinates — not weakened to
  whatever the code now says.
* `Iteration 55 the command palette shows a busy glyph…` pinned `.when(search_busy, |input| { input.pr(…) })`.
  When the predicate moved from `search_in_flight` to `search_busy` I collapsed the closure to the
  single-expression form the neighbouring rows use, and the guard caught the shape change. The
  assertion now pins the compact call. This one is worth recording as a cost of the harness's
  strictness: it pins *constructs*, so a cosmetic edit to a construct is a gate failure. That is the
  intended trade — the alternative is a guard that a mutation can walk through.

---

## 13. Guards

### 13.1 Added

| Guard | What it pins |
|---|---|
| Iteration 81 the wrap model reads the width the editor shaped at | `editor_wrap_columns` published from `readable_width`/`ch_advance`, read by `minimap_effective_max_columns`, and the setting demoted to the pre-first-paint fallback |
| scrollbar extent is measured from the painted rows and no wrap model sizes it | `observed_line_contribution`'s `(fraction, line)` pairing, and the absence of `wrap_aware_visible_units` |
| Iteration 81 the scrollbar position reads the block first line and is never held | the row's line is its block's first source line (no `range.start +`), and no hysteresis latch exists — a held extent re-adopts as a step, which is the jerk |
| Iteration 81 one resolver answers the render, the drag and the minimap band | `editor_scrollbar_frame` as the single call site for all three, and `editor_scrollbar_units` absent from each |
| Iteration 66 the caret reveal never substitutes a source line for a row | §3, including the current-capture requirement and the refusal helper |
| Iteration 81 a width change re-models the minimap in the same frame | the stale snapshot dropped and the request dispatched now on a `max_columns` change |
| Iteration 81 a width change re-measures the editor list in the same frame | `sync_editor_list` resets the list when the wrap width the cached heights belong to changes (ADR-0108 D2) |
| Iteration 81 the correction popup does not claim keys while the palette is open | `spelling_keys_armed` disarms the context while `SearchMode::Spotlight` is open (ADR-0108 D3) |
| Iteration 81 an edit does not re-pin the viewport while the caret is visible | the edit anchor's restore is skipped when the caret's row overlaps the viewport and nothing was renumbered, or when the row is strictly visible (ADR-0108 D4, narrowed by ADR-0109 D2) |
| Iteration 81 a row the viewport cuts is not revealable by its edges | `coarse_reveal_scroll_delta` refuses any row that overlaps the viewport (ADR-0109 D1), the restore keeps the stricter visibility test when the block count changed, and the cut-row refusal is one overlap test, not a height comparison |
| Iteration 81 floating sidebars leave the layout and reveal from the edge | the setting, the sensors' ids, the inset/rounded/shadow panel, the hover-out, and the panels' absence from the body row when on |
| Iteration 81 the find field's border does not answer focus | the unconditional border |
| Iteration 81 a search jump is an announcement that names the file | the notice call, `file_name_from_relative_path`, and the absence of the `status_message` write |
| Iteration 81 the busy glyph answers the one predicate on both surfaces | `search_is_busy`'s four-term comparison, both render sites, and the pump's gate |
| Iteration 81 the theme Apply button is the one decision in its block | `primary_control_button` and its single user |
| Iteration 81 an opening quote typed over a selection wraps it | the table's openings, the composition guard, and the adapter call |
| Iteration 81 every family states the correction underline and Horizon ships both appearances | per-variant JSON and the `Horizon Bright` variant |
| Iteration 81 Horizon Bright keeps its chrome white | white `background`/`sidebar`/`tab bar`/`editor`, the warm cast only where it marks something |
| Iteration 81 the punto switcher's layout candidate is the only rescue | the regression test and its `Structural` kind |
| Iteration 81 decision records, worklog and report are bundled | six ADRs, their README entries, their `Supersedes:` lines, the changelog, the worklog, this report |

### 13.2 Re-pinned, not weakened

| Guard | Was pinned | Now pinned | Why it had to move |
|---|---|---|---|
| Iteration 66 the caret reveal never substitutes a source line for a row | `if let Some(item_ix) = item_ix` | the `(item_ix, line_in_block)` binding, the range lookup, and the two-coordinate row match | the reveal now addresses a row, not a block |
| Iteration 55 the command palette shows a busy glyph while a query is outstanding | the braced `pr(…)` closure, `search_in_flight` | the compact `pr(…)` call, `search_busy` | predicate swap, and the closure was collapsed to the neighbouring style |
| Iteration 47 editor scroll chrome resolves one authority per quantity | `editor_scrollbar_units(` in the thumb branch | `editor_scrollbar_frame(` there, `editor_scrollbar_units(` absent from it | the resolver replaced the per-site reconciliation |
| Iteration 63 a hand drag is painted where it wrote and a block is as tall as it paints | the old capture shapes | the new capture shapes and the resolver | items 1/3 changed what the capture returns |
| Iteration 65 the editor scrollbar extent accounts for the editor wrap factor | `wrap_aware_visible_units` | its absence, and the measured extent | the wrap factor retired (ADR-0104) |
| tree and editor custom scroll thumbs use conditional logical metrics | the settings-only extent | the resolver's `frame.visible_units >= frame.total_units` early return | same |
| editor scrollbar thumb fraction is stable across measured-row churn | the per-site estimate | `editor_scrollbar_frame(` in the branch, `wrap_aware_visible_units` gone | same |
| Iteration 49 / Iteration 55 (palette floor) / Spotlight content search | `search_in_flight` sites | `search_is_busy()` / `pending_search_dispatch` | item 7 |
| newline edits preserve the editor logical top anchor | `-A130` of `fn sync_editor_list` | `-A160` | the width-change branch (ADR-0108 D2) grew the function past the old window |
| keyboard caret navigation keeps shaped caret inside the editor viewport | `-A70` of `fn ensure_active_caret_visible` | `-A150` | the row-geometry helpers (ADR-0109 D3) pushed `reveal_active_caret` out of the window |
| Iteration 38 vertical navigation does not swallow same-byte shaped moves or force reverse reveal snaps | `-A105` of `fn reveal_active_caret` | `-A125` | same growth |
| Iteration 66 the caret reveal never substitutes a source line for a row | the single-line `coarse_reveal_scroll_delta(row_top, …)` call | the helper name at its call site | rustfmt reflowed the call across lines; the refusal itself is pinned by the unit test and the new guard |

### 13.3 Pre-existing failures

Fifteen guards fail on a clean `HEAD`, before any change of this iteration, and fail identically after
it (§12.1). They are **not** fixed here: each names a surface this iteration did not touch, and a blind
re-pin would replace a guard with a description of whatever the code happens to say now. The list is
carried in the worklog's verification section, and the next iteration can triage it from there.

### 13.4 Non-vacuity

`guard_probe.py` with `dist/cases.iteration-81.json`: **15 cases, 15 non-vacuous, 0 failures**. Every case mutates a source
file in place, runs the specific guard it targets, and requires the guard to fail; the working tree is
restored between cases. Anchors are checked for uniqueness by the harness — a find-string that matches
more than once is refused rather than silently mutating the first match.

---

## 14. Risks and follow-ups

* **The extent is now a measurement, so it answers to painted row heights.** The protection is that a
  captured row is one *source line*, whose height does not change when the line is re-shaped — which is
  why the reason the extent used to be frozen no longer applies. If a future change makes a row taller
  for a reason other than text (a selection padding, a decorative line), the thumb will move by that
  much, and the honest fix is to keep that out of the row's height, not to freeze the extent again.
* **`editor_scrollbar_units` still exists.** It is reachable only before the first prepaint, and the
  audit pins that no painted path calls it. If a future surface needs an extent with no paint behind
  it, that surface inherits the estimate's errors — including the ones this iteration removed.
* **Floating sidebars have no animation**, and the reveal is hover-only (there is no keyboard way to
  summon a floating panel; the chords still toggle the ordinary sidebars, which is a different
  preference).
* **The macOS spelling pass is still whole-document.** On a 100 KB note it is ~1.4 s per pass. The
  debounce means the reader pays it once per burst, not once per keystroke, but a large note remains
  slower than Apple Notes and this iteration only made the constant part smaller.
* **The quote table is deliberately short.** `«` and `‹` are there because Russian typography uses
  them; adding a character is a promise that typing it over a selection cannot surprise the writer, so
  the table is not a place to be generous.
* **Item 12's commit-message contract is a public interface.** If the Git trash is built, other tools
  may read `InkVault-Trash:` trailers; the design's trailer names are therefore part of the decision,
  not an implementation detail.

---

## 15. Correction (same day, ADR-0107): the reader's first run found four mistakes

The reader ran the iteration and reported six things. Four were mistakes in **this iteration's own
code**, one was a regression of the same kind, and one was a decision they do not want. All six are
fixed; ADR-0107 records the two rules that changed and quotes the sentences it supersedes.

### 15.1 The datum was wrong: a captured row is a block (items 1, 3)

> "Рассинхрон коррекции ширины — как был так и остался."
> "Скроллбар вроде перестал дёргаться, сейчас высота почему-то его плавает."

`EditorPointerRowLayout::line_index` is assigned from `VisualBlock::line_index`, which is the block's
**first source line** — the value `block_index_for_source_line` partitions on. I read it as an
in-block offset and wrote `range.start + line_index`, placing the measured top of the viewport at
*twice* the line number it had. The measured top is now `row.line_index` alone.

The width half had a second cause: `maybe_dispatch_minimap` skipped its 400 ms debounce only when the
**document** changed, so a `max_columns` change kept a snapshot of a differently-wrapped document on
screen until the worker answered. That is the "desync as it was". A columns change now drops the
stale snapshot and dispatches immediately.

### 15.2 The row the reveal asked for did not exist (item 4, and the new drift)

> "Проблемы с редактированием стали ещё хуже … теперь даже не возвращается куда надо, а куда-то
> непонятно улетает."
> "Вводим символ где-то посреди файла и даже когда нет переноса каждый символ сдвигается вверх
> редактор на одну строку — это регрессия."

The first attempt resolved the caret's in-block line offset and matched `row.line_index` against it.
That matches **nothing** for every block except the first, because the field holds the block's start
line. So the coarse pass fell through to its one-row nudge on every keystroke — the drift — and a
long wrapped paragraph still had `row_top < viewport_top` true while the caret was inside it, which is
the "flies somewhere unknown".

The fix is to decline instead of guessing. `coarse_reveal_scroll_delta` returns `None` for a row
taller than the viewport (its edges say nothing about where the caret is inside it) and for a row
already fully inside; the pass additionally requires `editor_pointer_rows_are_current()`, because a
capture from another scroll offset describes rows that have moved and its delta lands on top of a
scroll that already happened. The shaped pass answers one frame later — which is the behaviour the
report asked for, not a new delay: that pass was already scheduled.

### 15.3 The thumb's length is held, because a line-denominated extent genuinely varies

> "Это в целом приемлемо, но почему-то в иных редакторах не видели такого — проверь почему так,
> верно ли всё."

It is not right, and the reason other editors do not show it is worth stating: their content height
is a **pixel total**, so the viewport's share of it does not depend on what is on screen. Our extent
is denominated in **source lines**, and a screen of long wrapped paragraphs shows fewer of them than a
screen of short ones — the fraction really does move. `adopt_scrollbar_extent` now holds the adopted
value while the measurement stays within a fifth of it, keyed by `(document, wrap columns)` so a new
note or a width change is answered by the new capture at once. The thumb therefore keeps its length
while scrolling, and still follows a document whose shape is genuinely different.

### 15.4 Three smaller reports

* **Escape in the palette.** Its branch sat near the end of `on_key_down`, behind the find bar's, so
  any surface open behind the palette took the key. The branch now comes before every other `Escape`
  consumer: the topmost surface owns the key.
* **Re-selecting the active file** ran the whole capture → re-create → restore cycle and landed the
  note at its first line. It is now a no-op that keeps the row selected — which is also the honest
  answer to "no feeling of seamlessness": re-selecting what you are already reading changes nothing.
* **Horizon Bright's chrome** was the palette's peach, which reads as tinted headers. `background`,
  `sidebar.background`, `tab_bar.background` and `editor.background` are now `#FFFFFF`; the warm cast
  survives only where it marks something (hover, selection, accent, link, the search washes).

### 15.5 What the reader still has to judge

Item 10 cannot be closed from this side. The measurement says ~0.10 s fixed and ~0.2 s per 14 KB, but
"faster while typing fast" is a question about the machine under load, not about the code. The
debounce is 180 ms and the worker drains to the newest revision, so a burst costs one pass. If a 1–3 s
lag remains, the next thing to measure is the queue depth at that moment; the fix is the incremental
pass named in §9, which is a design change and not a patch.

---

## 16. Second correction (same day, ADR-0108): what the second run found

The reader's follow-up was more precise than the first report, and each precision pointed at a cause
the first fix had missed. ADR-0108 records the rules.

### 16.1 "The width correction takes half a second" — the list's cached heights

> "Сначала пропадает какой-либо сайдбар и мгновенно изменяется позиция текста редактора (верно), но
> коррекция ширины идёт через полсекунды только."

Publishing a column count is not enough if nothing re-measures against it. The virtual list caches the
height it measured for every row, and nothing in a width change invalidated those heights — so the
text area widened at once and the re-layout happened lazily, row by row, as each row happened to be
re-painted. `sync_editor_list` now resets the list when the wrap width the cached heights belong to
differs from the one this frame shapes at; the content restore puts the viewport back the way an edit
does. The re-measurement is immediate and total.

### 16.2 "The scrollbar jerks again" — my own latch

The hysteresis added for the floating length was the jerk. A held extent re-adopts **as a step**, and
a step in `total − visible` is a step in progress. The latch is removed; the extent is the raw
measurement, whose variation is small and continuous.

**Why the length varies at all, and why that is correct here:** other editors' content height is a
*pixel total*, so the viewport's share of it — the thumb's length — cannot depend on what is on
screen. This editor's extent is denominated in **source lines**: a screen of long wrapped paragraphs
shows fewer of them than a screen of short ones, so the visible share genuinely moves. Making it
constant would require moving the whole scrollbar to pixel units, which is the architecture ADR-0039
and ADR-0074 exist to prevent (a `ListState` measures only painted rows; a pixel total is a guess
over the unpainted ones). Smooth breathing is the honest state; a step is not.

### 16.3 "Still jumps on every keystroke" — the forced re-pin, not the reveal

The reveal fixes held; the *other* edit-path writer still scrolled. `sync_editor_list` restored the
viewport by content on every edit — `scroll_to` to the pre-edit top line — which is not a no-op when
the just-invalidated rows answer with different heights. `active_caret_row_is_visible()` asks the
coarse reveal's question from the other side, and when the caret's own row is on screen the restore is
skipped: the list keeps its own position. An edit can now move the viewport only when the caret's row
is off screen, which is the done-criterion §3 states.

### 16.4 "Escape goes to the autocorrect" — it was a binding, not a branch

The reader's hypothesis was exactly right. The palette's `Escape` branch was already first in
`on_key_down`, but GPUI matches key **bindings** before dispatching key-down, and the editor root
carries `key_context("SpellingPopup")` whenever a word run sits under the caret — which it always
does while the reader types a query. The popup's `SpellingDismiss` binding therefore took the key
before the palette's handler ever ran. `spelling_keys_armed` now answers `false` while the palette is
open: the context is disarmed, the dismissal itself is untouched, and the palette's own branch remains
the second line of defence.

### 16.5 Item 10, unchanged

Nothing in this round touched the spelling worker. The measurement stands (~0.10 s fixed, ~0.2 s per
14 KB, 180 ms debounce, one pass per burst); "is it faster while typing fast" remains a question only
the reader's machine under load can answer, and §15.5 names the next measurement if the lag persists.

---

## 17. Third correction (same day, ADR-0109): insertion jumped, deletion did not

The reader's fourth run isolated the remaining item-4 defect to one half of editing:

> "пока еще скачет при редактировании при вводе каждого символа. Но! Заметили что при удалении
> символов ничего не скачет, скачет именно при добавлении символов."

### 17.1 The asymmetry was the diagnosis

Printable characters travel the **platform input path** (`replace_text_in_range` →
`platform_edit_applied`), which arms two movers deletion never arms: `capture_edit_scroll_anchor`
(one-shot `EditScrollAnchor` → a `scroll_to` restore in `sync_editor_list`) and
`queue_active_caret_reveal_after_layout`. Backspace travels `handle_editor_key`, which calls
neither — so deletion *could not* jump regardless of what the movers did. In the reported geometry
(a long wrapped line whose first row is above the viewport's top edge) both movers fired on every
typed character:

* **The coarse reveal yanked.** The frame an edit lands on has no shaped layout for the new
  projection (`require_current_projection` declines the stale map), so the coarse pass compared the
  row's painted edges. ADR-0107's refusal list covered a row *taller* than the viewport and a row
  *fully inside* — but a wrapped row that *fits* the viewport while being cut by its top edge fell
  to `row_top < viewport_top` → `Some(row_top - viewport_top)`: a screenful-scale upward yank that
  aligned the block's first row with the viewport's top. The shaped pass corrected a frame later;
  the next keystroke yanked again.
* **The restore re-pinned.** The visibility skip added after the second run asked
  `active_caret_row_is_visible()`, which answers "fully inside, or taller than the viewport". A row
  that fits but is cut counted as *not visible*, so the `scroll_to` restore ran anyway — a no-op
  *claim* (nothing above was renumbered) whose only possible effect was re-pinning the scroll offset
  against row heights the frame had just invalidated.

### 17.2 The fix is one refusal, not two special cases

ADR-0109:

* **D1** — `coarse_reveal_scroll_delta` refuses **any row the viewport cuts** (overlaps it at all).
  Taller-than-the-viewport is the worst case of the same refusal, not a separate rule. What remains
  is a row entirely outside the viewport, where edges are unambiguous. Declining is safe because the
  shaped pass has a frame budget: a caret genuinely in the hidden part is brought in next frame by
  the minimal caret-level distance, not by the row's full overflow.
* **D2** — the edit-anchor restore declines when the block count is unchanged and the caret's row
  merely overlaps the viewport (`active_caret_row_overlaps_viewport`); the stricter
  `active_caret_row_is_visible` test still governs when the count changed, because then the
  re-resolve of the anchor's source line against the new map is load-bearing (a paragraph inserted
  above the viewport must carry the view down with it).
* **D3** — both questions are asked by name over one shared lookup (`active_caret_row_edges`), so
  neither can mix coordinates from two frames.

`Enter` far off-screen keeps its animated reveal; count-changing edits keep restore-by-content;
navigation keeps the coarse reveal for unpainted rows. The keyboard path's shaped pass already
answered cut rows correctly, so no reported keyboard behaviour changed.

### 17.3 Verification of the third correction

| Gate | Result |
|---|---|
| format / clippy | clean, exit 0 |
| tests | all binaries 0 failed (the rewritten unit test pins the new refusal: cut rows → `None`, fully outside rows → the edge-aligned delta) |
| source audit | **PASS=885 FAIL=15** — the fifteen are the baseline failures, identical by name; four guards whose context windows the grown functions had outrun were re-pinned (§13.2), the caret-reveal guard was re-pinned to the helper name after rustfmt reflowed its call |
| probes | 15 cases, 15 non-vacuous, 0 failures — including two new cases: removing the cut-row refusal, and dropping the restore's visibility gate |

---

## 18. Handover — what remains from the original fourteen, and the tasking for the next iterations

This section is written for the developer of the *next* iterations, against the original fourteen
reports (quoted in the iteration brief). Items 1, 3, 4, 5, 6, 7, 8, 9 and 11 are implemented with
tests and guards; three of them needed the correction rounds of §15–§17, and the corrected state is
what stands. What follows is everything that is **not** done, stated as a task each.

### 18.1 Item 2 — the floating panel reveal has no animation (the one undelivered part of a delivered item)

The floating sidebars work: the setting, the edge sensors, the inset/rounded/shadowed overlay, the
remembered panel mode, the hover-out. But Zen **slides and fades** the panel in; ours appears in one
frame. There is also no keyboard way to summon a floating panel — only the pointer edge hover.

**Task.** Animate the reveal: a tween over the panel's offset (and opacity, if cheap) driven by the
same tick pump the scroll tween uses, with the panel sliding in from its window edge and out again
on hover-out. The frame budget this iteration spent on items 1/3/4 is the reason it was deferred;
an animation that costs a frame per tick is acceptable, one that re-layouts the editor is not — the
panel is an overlay and must stay out of the editor's layout path entirely. Pointers:
`render_floating_panel` and `FLOATING_PANEL_INSET` in `crates/app/src/ui/window/mod.rs`; the scroll
tween (`request_animated_editor_scroll`) is the existing animation pattern to copy. Second, smaller
part: decide whether a keyboard chord should summon the floating panel (the current chords toggle
the ordinary sidebars, which is a different preference) — if yes, the sensor state machine needs a
programmatic entry, not just hover.

### 18.2 Item 10 — the spelling pass is still whole-document (measured, deliberately deferred)

What is done: the constant cost is measured (~0.10 s `osascript` launch + JXA compile — the
persistent-helper plan was **refuted by measurement** and dropped), the language lists are read once
per pass, the debounce is 180 ms, and `platform/macos.rs`'s doc comment carries the numbers.

What is not done: the pass always starts at offset 0, so the cost is linear in document size —
~0.2 s per 14 KB, ~1.4 s on a 100 KB note. That is the reported "sometimes 1–2 s".

**Task.** An **incremental pass**: scan only the window around the edit, rebase the misspelling
ranges outside it, and keep the per-script-run language intersection. The traps are named in §9:
range rebasing across edits, script-run boundaries at the window edges, and the intersection
semantics when the window spans a language boundary. This deserves its own iteration with its own
frame budget — do not bolt it onto an unrelated change. After it lands, re-measure on the reader's
machine against Apple Notes; "is it faster while typing fast" (§15.5, §16.5) is still an open
judgement only real usage can close.

### 18.3 Item 12 — the Git trash is a design, not a build

Everything in §11.1 / worklog §7.2 is design: `.inkvault/trash`, deleted files extracted by the
auto-commit watcher via `git mv` so history stays linked, a flat list surfaced only in a special
trash mode (entry: Option+click on the sidebar toggle), a 250 MB trash cap, a `.git` > 500 MB
warning recommending re-initialisation (advice only, never automatic), and per-file history.

**Task.** Build it to that design. Two things the next developer must not improvise: the commit
message contract (`InkVault-Trash:` trailers) is a **public interface** other tools may read — the
trailer names are part of the decision (§14); and the limits are part of the contract — the 250 MB
cap and the warning thresholds belong in the settings surface with their numbers stated, not buried
in a constant. The auto-commit watcher is the natural insertion point: it already sees deletions
before they leave the working tree.

### 18.4 Item 13 — notes in their own windows: design only

The blocker is architectural and stated in §11.2 / worklog §7.3: `WorkspaceWindow` assumes it is the
only window over one `VaultModel`; a second window needs the per-window state (`ListState`s,
layouts, scroll positions, overlays) extracted so a model can be held by an entity two windows
share. The interaction spec is fixed: a plain editor surface — header for dragging, OS traffic
lights, no sidebars, no status bar; opened by a fast double-click in the file tree or the flat list.

**Task.** First extract the per-window state into a shared entity and prove the single-window
behaviour is byte-identical (the four gates + the audit must stay exactly where they are), *then*
add the window. `/Users/user/Dev/simplenote-macos` is the reference implementation the reader
named. Do not start from the window chrome — the entity split is the task; the chrome is a
consequence.

### 18.5 Item 14 — the punto switcher is a fallback candidate, not a switcher

What exists and is pinned by a test (`a_wrong_layout_word_is_rescued_only_by_the_layout_candidate`,
`crates/core/src/spelling/candidates.rs`): a word typed in the wrong layout is offered as a
`Structural` candidate from `keyboard_layout_token`, correction fires at word boundaries, and undo
selects the replaced word.

What is not done, and the constraint attached to each: no automatic switch of the input source (if
that is ever wanted, it must live **behind** the platform pipeline — the platform spell checker owns
the primary path, the autocorrect is the fallback, and the original brief forbids reshaping that
architecture); no per-application or global toggle; and nothing was borrowed from
`/Users/user/Dev/eva_search2` — deliberately, because its language detection leans on a clean
corpus plus index, which a note vault with typos is not; the original brief's own rule was "if it
differs fundamentally, do not rebuild ours". A cheap, honest completion is a **platform matrix**:
state in code and settings which engine runs where (macOS/Windows → platform checker; Linux → the
own engine as the fallback), so the fallback role is a fact of the architecture rather than an
accident of which engine answered first.

### 18.6 Judgements still open, and the standing method

Three things only the reader's machine and real usage can close, all named earlier: the width sync
and the editing stability of items 1/4 after the corrections of §15–§17 (including the multi-line
paste case of the original item 4), the acceptability of the thumb-length variance of item 3
(§15.3), and the spelling latency of item 10. If any resurfaces, it comes back **with** the
asymmetry detail that closed item 4 — "what exactly moves, when, and for which action" — because
that detail is what turned three vague reports into one precise fix.

The method does not change: reconnaissance before code; the worklog updated per step; the four
gates green with failures diffed against a clean-worktree baseline; a guard is not finished until a
probe proves it non-vacuous; docs are append-only and a rule change lands as a new ADR quoting what
it replaces. The correction rounds of this iteration are the argument for keeping it: every one of
the five defects the reader found was in code this iteration added, and every one was found by a
report more precise than the last.
