# Iteration 81 — worklog

Fourteen reports. They are not fourteen local fixes: five of them (1, 3, 4, 10, and the frame
budget behind 7) are the **same defect wearing five hats** — a quantity that is computed from
something other than the thing it describes, and therefore arrives late or unevenly. The rest are
new surfaces (2), new roles (11), and small contract fixes (5, 6, 8, 9).

## 1. Reports, as given

| # | Report | Verifiable done-criterion |
|---|---|---|
| 1 | Toggling anything that changes the editor's width (sidebars, minimap, line counter) desynchronises the text reflow from the minimap/scrollbar/line counter by ~0.5 s | after a toggle, the text, the minimap band, the scrollbar thumb and the line counter describe the **same width in the same frame**; no timer or worker delay sits between them |
| 2 | Floating sidebars: the left one remembers its last panel (tree / flat list / git), the right one its last (outline). Zen-browser reveal: pointer to the window edge → animated panel, inset and rounded, hides when the pointer goes right/down/up | a setting switches it on; with it off the sidebars behave exactly as today; the panel appears on an edge hover and hides on leaving the band |
| 3 | The scrollbar reaches the bottom while the editor still scrolls almost a page; and the thumb moves in jerks under uniform scrolling | at progress 1 the last line is on screen; uniform wheel scrolling moves the thumb uniformly |
| 4 | Editing a long wrapped line whose start is off-screen: every keystroke the view jumps for ~0.5 s and the typed text leaves the viewport; a multi-line paste corrects twice, visibly in steps | an edit never moves the viewport unless the caret's own visual row is outside it; a paste settles in one frame |
| 5 | The find/replace field takes the accent border on focus | the field's border colour does not change on focus |
| 6 | The status bar's sticky slot keeps "Search match: <long path>" forever | a search jump announces itself transiently, like Git outcomes do |
| 7 | Cmd+P may still be searching while the spinner has gone | the spinner means "the answer is still incomplete" and stays while a dispatch is pending, a request is in flight, or the index is still building |
| 8 | Settings → theme: the Apply button must be visually distinct (inverted / accent) | the primary decision button is the only accent-filled control in the block |
| 9 | Typing a quote with a selection must wrap the selection, like Cmd+B | the selection is surrounded, stays selected, one undo step |
| 10 | macOS spelling is sometimes 1–2 s behind Apple Notes (~100 ms) | measured per-pass latency, one process for the session, and the debounce stated |
| 11 | Horizon: the correction underline is red; no light variant | the correction underline is its own theme role; `Horizon Bright` exists and is selectable |
| 12 | Git trash | design + limits + a commit story (see §7 — not implemented this iteration) |
| 13 | Notes in their own windows | (see §7 — not implemented this iteration) |
| 14 | Punto switcher | what already exists is verified, the gap is named, and a test pins the layout candidate |

## 2. Reconnaissance

### 2.1 The width authority (items 1, 3, 4)

`crates/app/src/ui/window/mod.rs:23258` reads the editor's width from
`workspace.editor_list.viewport_bounds()` — the **previous** frame's layout — and derives
`readable_width`, which is the wrap width every row is shaped at. That is one frame, and it is
consistent, so it is not the report.

The ~0.5 s is the **minimap snapshot**. `minimap_effective_max_columns()` returns
`settings.minimap_max_columns` — a *presentation* setting (how wide the overview strip is drawn) —
and the snapshot's `visual_row_count` is computed from it on a worker thread after
`MINIMAP_UPDATE_DELAY` (400 ms). `editor_scrollbar_units` then divides by that count
(`wrap_aware_visible_units`) to size the thumb. So:

* the thumb's **extent** is derived from a wrap factor measured at the wrong column count (a fixed
  83 by default, whatever the editor's real width is) and delivered ~0.5 s late — item 1;
* the thumb's **position** is a source-line number divided by a source-line extent while the scroll
  itself is uniform in *pixels over wrapped rows* — so a document whose wrap density varies moves
  the thumb unevenly, and `(total − visible)` is not the real remaining distance — item 3.

`editor_scrollbar_observed_units` already measures the truth from the painted rows, but it is used
only for the position and only as a one-frame-old capture; the extent deliberately stays in the
stable units (ADR-0074/0076) because GPUI's own summary counts unmeasured rows as zero height.

### 2.2 The edit-driven reveal (item 4)

`reveal_active_caret` has two paths. The precise one asks the shaped layout for the caret's y and
calls `caret_visibility_scroll_delta` — correct. The **fallback** (no shaped layout for the line,
which is exactly the case on the frame an edit lands) uses the *block's* painted bounds:

```rust
if row_top < viewport_top { scroll_by(row_top - viewport_top) }
else if row_bottom > viewport_bottom { scroll_by(row_bottom - viewport_bottom) }
```

A block is one source line and may be ten wrapped rows tall. When the reader is inside such a block,
both conditions are true, and the first one wins: the view is pulled to the **block's top** — a jump
of up to a screenful — and the next frame's precise pass pulls it back. That is the reported
"jumps for half a second, then returns". A multi-line paste runs the same fallback twice (the coarse
frame, then the precise frame), which is the visible two-step.

### 2.3 The rest, in one line each

* **5** — `find.rs:1005`: `border_color(if focused { LINK } else { BORDER })`.
* **6** — `mod.rs:8799` writes `status_message = "Search match: <path>"`; nothing clears it. The bar's
  own comment (`mod.rs:20138`) already states the rule: outcomes are *announcements*, and they go
  through the notice channel, which retires itself.
* **7** — `search_in_flight` is cleared by the first `Results` for the current generation. The
  palette's spinner therefore stops while (a) the query is still in the debounce window and (b) the
  index is still building.
* **8** — `control_button` is the only button shape in the block; Apply and Cancel look alike.
* **9** — `replace_text_in_range` always replaces. `toggle_markdown_wrap` in the editor adapter
  already wraps a selection, but it is chord-driven and symmetric-marker only.
* **10** — `platform/macos.rs:spellcheck_scan` writes a temp file and **launches
  `/usr/bin/osascript` with the whole 5 KB JXA script as an argument** on every pass: process
  launch + JXA compile + file IO per keystroke burst. The worker's debounce is 180 ms, which is
  right; the launch is what costs 1–2 s.
* **11** — `editor_block.rs:754` underlines a corrected word in `LINK`. Horizon's link is
  `#E95378` (red), so a correction reads as an error. There is no light variant in
  `assets/themes/inkvault-horizon.json`, and `horizon-light.json` sits unused in the repo root.
* **14** — the punto-switcher *interaction* already exists (ADR-0090/0093/0096: a boundary-triggered
  replacement, undo that selects the word), and the layout alternative is already a candidate in
  `core::spelling::candidates` (`keyboard_layout_token`, scored as `Structural`). What is missing is
  a test that pins it and a statement of what the platform path takes precedence over.

## 3. Plan

Statuses: `not started` → `partial` → `done`.

| # | Step | Status |
|---|---|---|
| 1 | one per-frame content-width authority; minimap request carries the editor's columns; scrollbar extent from the same factor | done |
| 2 | floating sidebar state, edge-reveal, setting, render | done (no animation — see §7) |
| 3 | scrollbar extent/position in painted-row units | done |
| 4 | reveal fallback uses the caret's row, never the block's bounds; one settle pass | done |
| 5 | find field border | done |
| 6 | search jump → notice | done |
| 7 | `search_is_busy()` for both surfaces | done |
| 8 | primary button variant | done |
| 9 | quote wrapping on selection | done |
| 10 | persistent macOS helper + measured latency | partial — measured, one tuning applied, whole-document rescan named as the gap (§7.1) |
| 11a | `spelling.correction_underline` role | done |
| 11b | Horizon Bright variant | done |
| 12 | design note + ADR; no code | done (design only, §7.2) |
| 13 | not implemented; reason recorded | done (design only, §7.3) |
| 14 | verify + test + document | done |

## 4. Risks / must not break

* The scrollbar's round trip (`progress → offset → progress`) is ADR-0076's invariant; a new unit
  space has to keep the two directions on the same function.
* `ListState` measures only what it paints. Any total built from it is a lower bound.
* The audit harness aborts on a stray apostrophe inside a guard body.
* One writer at a time: never run two cargo commands in one target dir.

## 5. Verification log

* **items 5, 6, 7, 8, 11a, 11b** — `cargo check -p inkvault-app --locked` → exit 0; `cargo test -p
  inkvault-app --locked theme::` → 17 passed, 0 failed (after `Horizon Bright`'s `text.muted` was
  darkened from `#7A716C` to `#6E655F`: the first attempt measured 4.28:1 against `#FDF0ED`, below
  the 4.5:1 floor the loader test enforces).
* **item 9** — `cargo test -p inkvault-core --locked --test selection_wrap` → 5 passed. The first run
  failed on the guillemet case because I expected char offsets; `«` is two bytes, and the adapter's
  retained selection was right (`8..13`). The expectation was wrong, not the code — and the failure
  is the reason that assertion now states the byte-versus-character fact instead of a bare number.
  `cargo check -p inkvault-app --locked` → exit 0 with the typed path wired.

## 6. Gates

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all -- --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **951 passed, 0 failed** |
| source audit | `bash ./scripts/source-audit.sh` | see §8.5 (re-run after the corrections) |

The audit is measured against a clean worktree of `HEAD` (`/tmp/iter81-base`): **PASS=874 FAIL=15**
there, and the fifteen are identical by name in every later run.

## 7. Items that are not code, and one that is partial

### 7.1 Item 10 — the macOS spell checker, measured

The API was already the right one: the JXA script calls `NSSpellChecker.sharedSpellChecker`, disables
`automaticallyIdentifiesLanguages`, and intersects the misspellings of every configured dictionary for
a script run, which is what keeps a mixed Russian/English note from being checked as one language. The
debounce is 180 ms and the worker drains to the newest revision, so a keyboard burst costs one pass.

Timed directly against the extracted script on this machine:

| Input | `real` |
|---|---|
| 34-character note, script from a file | 0.12 s / 0.09 s / 0.10 s |
| the same, passed with `-e` as the app does | 0.12 s / 0.10 s |
| 14 KB mixed ru/en note | 0.27 s / 0.30 s |

So the fixed cost is the `osascript` launch plus the JXA compile (~0.10 s), and the variable cost is
~0.2 s per 14 KB — linear in the document, because the pass always starts at offset 0. On a 100 KB note
that is ~1.4 s, which is the reported "sometimes 1–2 s". **The hypothesis that the launch dominated was
refuted by the measurement** (file and `-e` are the same), so the persistent-helper design was dropped
rather than built.

Applied: the language lists are read once per pass instead of once per flagged word (a document with
ninety-six distinct typos was unwrapping eighty strings ninety-six times for an answer that cannot
change inside a pass).

Not applied, and named as the gap: an **incremental** pass. Fixing the remaining 0.2 s/14 KB means
scanning only the changed window and rebasing the ranges outside it, which is a design change with its
own correctness traps (range rebasing, script-run boundaries, the intersection over languages). It is a
separate iteration's work, not a patch inside this one.

### 7.2 Item 12 — the Git trash, designed

**Where.** `.inkvault/trash/` inside the vault, mirrored under the note's own relative path. A
dot-directory, so the vault scanner and the search index already skip it; it is committed, so history
follows the file. (A visible `.Trash` note folder would need a rule in the index saying "these notes
are not notes", which is the same rule with more ways to get it wrong.)

**How a delete is committed.** `git mv <path> .inkvault/trash/<path>` plus a commit whose message
carries a trailer:

```
Delete note: <name>

InkVault-Trash: <original relative path>
InkVault-Trash-At: <RFC 3339 timestamp>
```

`git mv` stages both sides, so `git status --porcelain -M` reports one `R` rather than a `D` plus an
untracked file — the app's own Git-changes panel is built from that output, and a delete that reads as
two changes would be a bug in the panel before it is a bug in the trash.

**How a restore is committed.** `git mv` back to the recorded path, with `InkVault-Restore: <path>`.
If the path is taken, the restore is refused with a notice rather than overwriting. The directory is
recreated with `create_dir_all` first, because a folder whose last file was trashed no longer exists in
the working tree.

**How a purge is committed.** `git rm -r` plus `InkVault-Purge: <path>`. Purge is the only operation
that destroys anything, and it is the only one that is not reversible from the working tree.

**Visibility.** Option-click on the sidebar icon enters *trash mode*: the same list, read from the
trailers of the trash commits rather than from the index, with rows offering Restore and Purge. Leaving
trash mode returns to the ordinary list. Trash mode is a *reading* of git history, so it cannot show a
file the repository never saw.

**Limits.**

* **250 MB** cap on the trash's working-tree size, computed as the sum of the blobs the trash commits
  name (not a directory walk, which would miss files that are in history but not checked out). On the
  delete that would cross the cap, the oldest entries are purged first — by `InkVault-Trash-At`, oldest
  first — until the trash fits, and the reader is told how many entries went.
* **A warning when `.git` exceeds 500 MB and is more than twice the size of the live text.** Read with
  `git count-objects -vH` (`.git` size) and the sum of the indexed notes' byte lengths (live text). The
  warning is a notice with a "run `git gc`" hint, not an automatic action: `gc` rewrites the object
  store and the app does not own that decision.
* A vault that is **not** a git repository keeps today's deletion. The trash is a property of a
  git-backed vault, and pretending otherwise would mean a second storage mechanism with its own
  history.

**Why not implemented now.** It changes what "delete" means, needs the trash-mode surface (a new list,
two actions, a mode on the sidebar icon), a commit-message contract that other tools may read, and an
eviction policy. Shipping half of it — the move without the mode, or the mode without the cap — would
leave notes in a folder the reader cannot see, which is worse than today.

### 7.3 Item 13 — notes in their own windows, designed

**The blocking fact.** `WorkspaceWindow` owns `vault: VaultModel`, and the document store, the editor
adapters, the dirty state and the save state all live inside it. A second window today would be a
*second vault*: two document stores over one directory, two dirty flags, two save paths — the
divergence the single-writer rule exists to prevent. `bootstrap.rs` already opens several kinds of
window (`open_window` for the settings surface and the plugin surfaces), so the *plumbing* exists; what
does not exist is a shared document model.

**The shape.** Extract `VaultModel` into an entity (`Entity<VaultModel>`) held by the app and handed to
every window. `WorkspaceWindow` keeps only what is per-window: its `ListState`s, its layouts, its
scroll position, its overlays, and a `WindowRole` (`Vault` or `Note(document_id)`). A note window:

* renders the editor and the tab strip only — no sidebar, no right pane, no status bar, no activity
  rail, and `WindowOptions.titlebar` left at the OS default so the note's name is the window title
  (the reference is `/Users/user/Dev/simplenote-macos`, which does exactly this);
* is opened by a double-click on a file row in the tree or the flat list when the reader holds Option
  (a plain double-click keeps today's behaviour of focusing the note in the main window);
* writes through the same adapter as the main window, so the two surfaces are one document, one undo
  stack per window and one revision;
* closes without asking: the document stays open in the vault, and the window is a view of it.

**What is not designed yet, and why the work is not in this iteration.** The per-window caches are keyed
by document and revision (`editor_block_layouts`, `editor_pointer_rows`, the projection, the shaped
lines). Two windows on one document need either two caches (memory, and two sets of measurements of the
same rows) or one cache with two readers (the borrow discipline the pointer-row capture already
struggles with). That decision changes the editor's ownership, which is the largest single refactor this
codebase has, and it must not be attempted inside an iteration that is already changing the width
authority.

## 8. Corrections after the reader's first run

The reader ran the iteration and reported six things. Four were mistakes **in this iteration's own
code**, one was a regression of the same kind, and one was a design decision I made that they do not
want. Every one is fixed here; ADR-0107 records the two rules that changed.

### 8.1 The datum was wrong: a captured row is a block (items 1, 3)

`EditorPointerRowLayout::line_index` is assigned from `VisualBlock::line_index`, which is the block's
**first source line**. I read it as an in-block offset and wrote `range.start + line_index`, so the
measured top of the viewport was placed at *twice* the line number. That is the "height floats /
position is odd" half of the scrollbar report. The measured top is now `row.line_index` alone.

The reader also asked why other editors do not show a floating thumb height. They do not, because
their content height is a **pixel total** and the viewport's share of it does not depend on what is on
screen. Our extent is denominated in **source lines**, so a screen of long wrapped paragraphs shows
fewer of them than a screen of short ones — the fraction genuinely moves. The extent is now adopted
with hysteresis (`adopt_scrollbar_extent`, a fifth of the extent) and keyed by
`(document, wrap columns)`, so the thumb keeps its length while scrolling and still follows a
document whose shape is different.

### 8.2 The row the reveal asked for did not exist (item 4, and the new drift)

Matching `row.line_index == line_in_block` matched **nothing** for every block except the first, so
the coarse pass fell through to the one-row nudge on every keystroke — the "each character moves the
editor up a line" regression. It also meant a long wrapped paragraph (one block, one row, taller than
the viewport) still had `row_top < viewport_top` true while the caret was inside it.

Both are answered by declining instead of guessing: `coarse_reveal_scroll_delta` returns `None` for a
row taller than the viewport and for a row already inside, and the pass requires
`editor_pointer_rows_are_current()` — a capture from another scroll offset describes rows that have
moved, and applying its delta on top of a scroll that already happened is exactly a one-row drift.

### 8.3 The width change still waited 400 ms (item 1)

`maybe_dispatch_minimap` skipped the debounce only when the **document** changed. A `max_columns`
change kept the old snapshot on screen — a band for a document wrapped at the old width — until the
worker answered 400 ms later. That is the "desync as it was". A columns change now drops the snapshot
and dispatches immediately, exactly like a document change.

### 8.4 Three smaller reports

* **Escape in the palette.** The palette's `Escape` was reachable only through the search branch near
  the end of `on_key_down`, so any surface open behind it (a find bar is the ordinary case) took the
  key. The branch now sits before every other `Escape` consumer: the topmost surface owns the key.
* **Re-selecting the active file.** `navigate_to_file` ran the whole capture → re-create → restore
  cycle and landed the note at its first line. When the tab already shows that file it is now a
  no-op that keeps the row selected.
* **Horizon Bright.** The light appearance shipped with the palette's peach as its chrome, which
  reads as tinted headers. `background`, `sidebar.background`, `tab_bar.background` and
  `editor.background` are now `#FFFFFF`; the warm cast survives only where it marks something
  (hover, selection, accent, link, the search washes).

### 8.5 Verification of the corrections

* `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --locked -- -D
  warnings` exit 0; `cargo test --workspace --locked` → **951 passed, 0 failed** (two new tests:
  `the_coarse_reveal_declines_a_row_taller_than_the_viewport`, `the_scrollbar_extent_is_held_within_a_fifth`).
* Five new guards, each naming the mistake it prevents:
  `Iteration 81 the scrollbar position reads the block first line and the extent is held`,
  `Iteration 81 a width change re-models the minimap in the same frame`,
  `Iteration 81 the command palette owns Escape while it is open`,
  `Iteration 81 re-selecting the active file is not navigation`,
  `Iteration 81 Horizon Bright keeps its chrome white`.
* The caret-reveal guard was re-pinned a second time (its first re-pin described the wrong fix) and
  now asserts the *refusal* rules rather than a binding.

### 8.6 What the reader still has to judge

Item 10 cannot be closed from this side: the measurement says the fixed cost is ~0.10 s and the
variable cost ~0.2 s per 14 KB, but "is it faster while typing fast" is a question about the machine
under load, not about the code. The debounce is 180 ms and the worker drains to the newest revision,
so a burst costs one pass; if the reader still sees a 1–3 s lag, the next measurement to take is the
queue depth at that moment, and the fix is the incremental pass named in §7.1.

## 9. Second run — the reader's follow-up report

Four of the five points were still open, and each had a cause the first fix missed. ADR-0108 records
the rules; this section records the reasoning.

### 9.1 The width correction really did take half a second (item 1)

The reader's detail was the key: the text *moves* at once, the *re-layout* comes later. The virtual
list caches the height it measured for every row, and **nothing in a width change told it those
heights were wrong** — publishing a column count that nothing re-measures against is not an
authority. `sync_editor_list` now compares the wrap width this frame's rows are shaped at with the
one the cached heights belong to, and resets the list when they differ; the existing content restore
puts the viewport back, exactly as an edit does. The re-layout is now immediate and total instead of
lazy, row by row, as each row happened to be repainted.

### 9.2 The jerk was mine: a held extent re-adopts as a step (item 3)

The hysteresis added for "the thumb's length floats" is what made the thumb jerk again. A held extent
does not change frame to frame, so when the measurement finally left its band the extent changed **as
a step** — and a step in `total - visible` is a step in progress. The latch is removed; the extent is
the raw measurement, whose variation is small and continuous. Why the length varies at all is now
written down (a line-denominated extent; other editors use a pixel total) rather than smoothed over.

### 9.3 The per-keystroke jump was the forced re-pin, not the reveal (item 4)

Two fixes were already in (the coarse pass declines; the capture must be current), and the jump
remained — because the *other* edit-path writer still scrolled: `sync_editor_list` restored the
viewport by content on every edit, re-pinning the offset against whatever heights the just-invalidated
rows answered with. `active_caret_row_is_visible()` now asks the coarse reveal's question from the
other side, and when the caret's own row is on screen the restore is skipped: the list keeps its own
position. An edit can now move the viewport only when the caret's row is off screen — which is the
done-criterion the report stated.

### 9.4 Escape was a *binding*, not a branch (item 7)

The palette's own `Escape` branch was already first in `on_key_down`, and the key still went to the
autocorrect — because GPUI matches key **bindings** before dispatching key-down, and the editor root
carries `key_context("SpellingPopup")` whenever a word run is under the caret. A caret parked in a
word (which it always is while typing a query) armed the popup's `SpellingDismiss` over the palette's.
`spelling_keys_armed` now answers false while the palette is open: the context is disarmed, the
dismissal itself is untouched. The reader's hypothesis ("обработчик отмены автозамены") was exactly
right.

### 9.5 Verification

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --locked -- -D warnings`
exit 0; `cargo test --workspace --locked` → 950 passed, 0 failed. Three new guards pin the fixes
(list re-measure, popup disarm, edit re-pin skip) and the position guard now pins that the extent is
**never** held.

## 10. Third run — the reader's insert-only observation

The fourth report finally isolated the item-4 defect to one half of editing: typing a character
into a long wrapped line whose first row is above the viewport still jumped per character, while
deleting characters never jumped. That asymmetry *was* the diagnosis. Printable characters travel
the platform input path (`replace_text_in_range` → `platform_edit_applied`), which arms two movers
the backspace key path never arms: `capture_edit_scroll_anchor` (a one-shot `EditScrollAnchor`
consumed as a `scroll_to` restore by `sync_editor_list`) and `queue_active_caret_reveal_after_layout`.
Deletion could not jump no matter what those movers did — and in the reported geometry both of them
did:

* the **coarse reveal** ran (no shaped layout exists for the frame an edit lands on) and, for a row
  that fits the viewport but is cut by its top edge, returned `row_top - viewport_top` — the
  ADR-0107 refusal list covered a row *taller* than the viewport and a row *fully inside*, and the
  cut row fell through to the edge-aligned delta;
* the **restore** ran because the mid-course skip (`active_caret_row_is_visible`) answers
  "fully inside or taller than the viewport"; a cut row counted as not visible, so the viewport was
  re-pinned against row heights the frame had just invalidated.

### 10.1 The fix (ADR-0109)

`coarse_reveal_scroll_delta` now refuses **any row the viewport cuts** — one overlap test that
subsumes the taller-than-the-viewport case — leaving only a row entirely outside the viewport to be
revealed by its edges. The edit-anchor restore declines when the block count is unchanged and the
caret's row overlaps the viewport; the stricter visibility test still governs count-changing edits,
where restore-by-content is load-bearing. Both questions are asked through one shared lookup
(`active_caret_row_edges`) so neither can mix coordinates from two frames.

### 10.2 Verification

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --locked -- -D warnings`
exit 0; `cargo test --workspace --locked` → all binaries 0 failed; source audit **PASS=885 FAIL=15**
— the fifteen are the baseline failures, identical by name; four guards whose context windows the
grown functions had outrun were re-pinned (`-A130→-A160`, `-A70→-A150`, `-A105→-A125`, and the
caret-reveal guard to the helper name after rustfmt reflowed its call). Probes: 15 cases, 15
non-vacuous, 0 failures — including the new cut-row refusal case and the restore-gate case.

### 10.3 Handover section added to the report

At the reader's request the report gained §18: the per-item status against the original fourteen
reports, and the formulated tasks for the next iterations — item 2's missing reveal animation (a
tween on the floating panel, kept out of the editor's layout path), item 10's incremental spelling
pass (scan the edit window, rebase ranges; own iteration, own frame budget), item 12 (build the Git
trash to §11.1's design; trailer names and limits are a public contract), item 13 (extract the
per-window state into a shared entity *first*, window chrome second; simplenote-macos as the
reference), item 14 (the platform matrix: which engine runs where, the own engine as the explicit
Linux fallback), and the three judgements still open on the reader's machine.
