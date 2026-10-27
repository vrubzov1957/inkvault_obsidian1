# Iteration 98 report — the editor keeps its exact place, the file tree inserts and copies a path, a tab drop is a gap the pointer names, the plugin hint fits one line, the follow glyph is a crosshair, the speaker in the bottom bar opens the spoken tab, and a link answers the pointer and the click the same way

**Project:** InkVault · **Date:** 2026-10-27 · **Working document:** `docs/working/inkvault-iteration-98-worklog.md`
**Baseline:** `20c94b8` (iteration 97 amendment). The worktree started clean (`git status` empty);
everything below is uncommitted.

## Status

**Status: PARTIAL** — all nine reader items and the three defects reported against them are
implemented, and every native gate is green; one item carries a named remainder rather than a claim:
**34 notices built with `format!` still speak English**, because their honest fix is iteration 97's
typed-notice pattern (ADR-0192), not a `tr(…)` wrapper around a sentence that embeds an English
payload. The set is **ratcheted** in the audit — a new one fails the build, translating one only
lowers the count — so the remainder is bounded and visible instead of growing quietly.

The iteration was handed over mid-flight (items 1–9 code-complete, the audit red with two guards, no
tests, no changelog, no report) and then came back with three defects found by using it: a link that
neither showed a hand nor followed a `Cmd`+click, a tab drag that could not reach the last position
and reordered without a preview, and a context menu whose last row was cut off by the window edge.
All three are fixed at the cause rather than at the symptom, and each one had a cause the first
implementation had hidden.

## What was done

By reader item.

1. **The viewport remembers its place, to the pixel — done** (ADR-0193). The saved viewport was a
   **source line**, and a line names a whole block, so a wrapped paragraph was restored at the block's
   own top and the reader's place was off by the fraction of a line they had scrolled into it.
   `FileCursorScrollState.top_offset_px` records the sub-block offset, the restore applies it, and
   **every other** scroll request clears it. The pairing is checked over the whole crate.
2. **Tree menu: Insert into current file — done.** `insert_tree_node_into_active_note` inserts through
   the same pipeline as paste, so the insert has undo and a save. The path is written **relative to
   the note**, so the link survives the note being moved with its folder. An image becomes `![[…]]`
   **alone on its line** — the one shape the row renderer draws as a picture — with a newline before it
   only when the caret was not already at a line start, and one after. Any other file becomes
   `[[relative/path]]` with the `.md` dropped. Both rows are withheld for a folder.
3. **A collapsed wikilink reads as its name — done** (ADR-0194). `project_wikilink` emits the folder
   prefix and the `.md` as `VisualRun::Hidden`; the bytes stay addressable. `resolve_wikilink` also
   accepts the vault-root form, while a bare name keeps the global stem rule it always had.
4. **A link answers the pointer and the click the same way — done, and it took two attempts.** The
   first version of the hand asked the projection ("is this byte inside a `Link`-styled run") and the
   pointer on the first glyph of a collapsed wikilink maps to the byte **before** the name — the hidden
   `[[` — so the answer was "no link" on the pixel a reader aims at first; and the cursor was set on
   the editor surface, where gpui never consults it, because every row sets its own `IBeam`. Both the
   hand and the click now call one predicate, `links::openable_link_at`, over the block's own slice of
   the source (one block per mouse move, not the whole note), and the cursor is passed down to the row
   as `text_cursor`. An `![[picture]]` embed is neither: a picture is not something a click can go to.
5. **Tree menu: Copy relative path — done.** `copy_tree_relative_path` puts the node's vault-relative
   path on the clipboard and confirms with a translated notice.
6. **A tab drop is one gap, stored once and committed once — done** (ADR-0195). Three reports built
   this one, and the third named the architecture: moving right painted **two lines one or two pixels
   apart**, because the drop was a *(tab, side)* pair and an interior gap has two such names for one
   position (`after A` and `before B`), drawn on different rows; the last position was unreachable,
   because "before the hovered tab" can express N−1 of N+1 gaps; and the commit re-derived its answer
   at release from a row record rebuilt every frame, so the line and the move could disagree —
   "линия рисуется куда должно вставиться, а перемещения нет". The gesture's answer is now one number
   — the gap, `0..=N` — computed when the pointer moves and **stored** on the drag; the line reads the
   stored marker, the release commits the stored gap, and neither re-derives anything. A release
   commits from anywhere (the row, the surface, or the window), so ending the drag outside the strip no
   longer silently cancels.
7. **The Markdown-cleanup hint fits one line — done** (ADR-0197). A 74-character sentence, drawn
   `whitespace_nowrap` + `overflow_hidden`, and a test refuses **any** catalog whose translation
   exceeds 80 characters.
8. **Untranslated interface text — done for every label; the notice remainder is named below.**
   `Cut`, `Move…`, `Exit profile`, `BEFORE`/`AFTER`, the activity rail's `System` heading, thirteen
   progress notices and the two link notices went through `tr(…)`/`tr_args(…)`; the vault switcher's
   two actions were **Russian literals shown in every language** and are now message ids. `ru.json`
   667 → 692 ids. A guard refuses a `show_notice("…")` literal or a `.child("Word")` that never
   reaches the catalog (two proper nouns excepted: `InkVault`, `PROXY`).
9. **The follow glyph is a crosshair — done.** `follow-active.svg` — a ring, a centre dot and four
   ticks — registered in the icon whitelist and served by the asset source.
10. **Markdown: the cheap paths — done as scoped** (ADR-0196). `%%…%%` is a comment (hidden until the
    caret touches it) and `$…$`/`$$…$$` hide their dollars and style the body with a new
    `TextStyleId::Math`. A `$` with a space beside it stays currency. The expensive paths are named
    below.
11. **The speaker in the bottom bar opens the tab that is speaking — done, by the reader's second
    option.** With a live plan the rail icon brings the spoken tab forward, opens the player out of its
    minimised state and puts the caret at the position being read.
12. **The context menu is measured, not estimated — done** (ADR-0198). Its placement clamped a click
    against a hand-written height **per menu arm**; the tree arm's constant was 332 px while item 2's
    two rows took that menu to ~400, so it was clamped as if it were shorter than it is and its last
    row was painted outside the window (the reader's screenshot). The panel is now a child of gpui's
    `anchored()` element, which measures it and opens it upward when there is no room below; the
    estimates are **deleted** rather than corrected, and a panel taller than the window is capped and
    scrolls.

## Evidence

- **The viewport offset is one conversion and one consumer.** `rounded_scroll_offset_px` answers `0`
  for a negative or non-finite pixel; the restore sets `pending_scroll_offset_px` only when it is
  positive; the consuming frame takes it with `.take()`. `session::tests` proves the offset is part of
  the record identity, and the audit proves no scroll anchor forgets to clear it.
- **The hand and the click cannot disagree** because both call `openable_link_at`;
  `editor_pointer`'s tests pin that a collapsed wikilink answers "link" at the name's first painted
  byte (which maps to the hidden `[[`) and at its middle, and that an embed answers "not a link".
- **Every gap of N+1 is reachable** in both orientations, pinned by `tab_gap_for_point`'s tests
  (including a pointer far below the list), the drop arithmetic by `tab_drop_target_index`, and — the
  double line — by `every_gap_is_painted_once_and_only_by_the_row_it_precedes`, which walks every gap
  of a three-tab list and requires each to be drawn once, by the row it precedes. A **filtered** list
  is covered too: its rows are a subset, so the record carries the tab's model index instead of relying
  on row order.
- **The two tab surfaces read one list.** `move_tab` delegates to `move_tab_in`, and
  `a_reorder_moves_the_one_list_both_tab_surfaces_draw` reorders that list and reads it back.
- **The menu has no height constant left**: `spelling_block_height` and
  `CONTEXT_MENU_SEPARATOR_HEIGHT` are gone, and the audit refuses `estimated_height` inside
  `render_context_menu`.
- **Twenty-two mutations prove the twelve iteration-98 guards are non-vacuous** (§4), including one
  that puts the vertical drop line back on the wrong edge, one that reintroduces the menu estimate, and
  two that recreate the tab defects the reader photographed — a double-drawn interior gap and a release
  that re-reads the rows instead of committing the stored gap.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/core/src/session.rs` | modified | `FileCursorScrollState.top_offset_px` (serde-defaulted), compared in `upsert_file_view_state`, test extended. |
| `crates/core/src/links.rs` | modified | `openable_link_at` (one predicate for the hand and the click, embeds excluded), the vault-root branch, `links::tests`. |
| `crates/core/src/display_map/builder.rs` | modified | `project_comment`, `project_math`, the collapsed-wikilink name, `next_special`/`construct_end_at` for `%%` and `$`. |
| `crates/core/src/display_map/model.rs` | modified | `TextStyleId::Math`. |
| `crates/app/src/models/editor_view_state.rs` | modified | `pending_scroll_offset_px`, `pointer_over_link_block`. |
| `crates/app/src/models/vault_model.rs` | modified | `move_tab` → `move_tab_in` + the one-list test. |
| `crates/app/src/ui/tab_bar.rs` | modified | `TabRowBounds` (with the model index), `TabMarker`, `tab_gap_for_point`, `tab_gap_marker`, `tab_drop_target_index`, `tab_row_bounds_capture`, five tests. |
| `crates/app/src/ui/window/editor_pointer.rs` | modified | `offset_is_link` over the block slice; `spelling_block_height` deleted; two tests. |
| `crates/app/src/ui/window/editor_render.rs` | modified | `render_editor_block` takes `text_cursor`; every text row uses it. |
| `crates/app/src/ui/window/mod.rs` | modified | Offset restore/clear; the two tree rows; the pointer-driven tab drop (`update_tab_drag_at`, `finish_tab_drag_at`, `cancel_tab_drag`, row capture, per-side line); translated notices; `FOLLOW_ACTIVE`; vault-switcher labels. |
| `crates/app/src/ui/window/overlays.rs` | modified | The two tree rows; the menu placed by `anchored()` with the estimate deleted; `Cut`/`Exit profile`/`BEFORE`/`AFTER`/the mirror notice translated. |
| `crates/app/src/ui/window/read_aloud.rs`, `plugins.rs`, `git.rs`, `landing.rs`, `settings.rs`, `find.rs`, `editor_scroll.rs` | modified | The rail icon goes back to the plan; the one-line hint; offset cleared at their scroll anchors; notices translated. |
| `crates/app/src/ui/editor_block.rs`, `minimap/worker.rs` | modified | `Math` answers both exhaustive matches. |
| `crates/app/src/ui/icons.rs`, `assets.rs`, `assets/icons/follow-active.svg` | modified / new | The crosshair, registered, whitelisted and served. |
| `crates/app/assets/locales/ru.json` | modified | 667 → 692 ids. |
| `crates/app/src/i18n/mod.rs` | modified | The one-line-hint test, in every catalog. |
| `crates/core/tests/display_map_golden.rs` | modified | Five golden tests. |
| `scripts/source-audit.sh` | modified | Twelve iteration-98 guards; nine older guards re-pinned (below). |
| `dist/cases.iteration-98.json` | new | Twenty probe cases. |
| `docs/adr/0193…0198`, `docs/adr/README.md` | new / modified | Six decision records, indexed. |
| `docs/working/inkvault-iteration-98-worklog.md` | new | The working document. |
| `CHANGELOG.md`, `Justfile` | modified | The iteration entry; `check-compile`. |

**Nine older guards were re-pinned, and this is the part a reviewer should check.** Each asserted the
exact code this iteration replaced; each was moved to the new truth, none was weakened to "contains a
word":

| Guard | Why it moved |
|---|---|
| Iteration 40's vault switcher, and `vault switch manager action has required Russian label` | Pinned the Russian **literal in the Rust source** — which is what let the popup speak Russian in every language. Now the message id in the source and the Russian in the catalog. |
| Iteration 66's Git notice guard | Pinned five `show_notice("…")` calls that became `show_notice(tr("…"))`. |
| Iteration 25, 26 (document menu) | Pinned the `clamp`/`desired_left`/`max_top` arithmetic. Now pin the measured anchor, the document corner and the viewport cap — the same promise without the constant. |
| Iteration 50, 55 (spelling block) | Pinned `spelling_block_height`'s formula. Now pin that no estimate exists in the menu and that the dictionary row is still drawn — the row cannot arrive late because nothing is reserved for it. |
| Iteration 66 (compact tab menu) | Recognised the tab menu by its height constant. Now asks the arm itself what it carries. |
| Iteration 87 (vertical list operations) | Pinned `finish_tab_drag`, `tab_insertion_before`, `set_tab_drag_hover`; now the renamed operations. |

## Key decisions

- **The saved viewport records its sub-block offset, and every other scroll request clears it.**
  ADR-0193: `docs/adr/0193-iteration-98-the-viewport-remembers-its-top-offset.md`
- **Collapsed, a wikilink is its name; written, it may be reached from the note or from the vault; and
  the hand and the click ask one predicate.** ADR-0194:
  `docs/adr/0194-iteration-98-a-collapsed-wikilink-reads-as-its-name.md`
- **A tab drop is a gap the pointer names, in the orientation of the surface it is drawn on; there is
  one tab order.** ADR-0195: `docs/adr/0195-iteration-98-the-vertical-tab-strip-drops-on-a-line.md`
- **`%%` is hidden and a formula keeps its markers hidden** — the structural half of the LaTeX work.
  ADR-0196: `docs/adr/0196-iteration-98-a-comment-is-hidden-and-a-formula-keeps-its-markers-hidden.md`
- **The launch hint is bounded by the catalog, not by the renderer.** ADR-0197:
  `docs/adr/0197-iteration-98-the-launch-hint-is-bounded-by-the-catalog.md`
- **The context menu is measured, not estimated**, and the estimates are deleted rather than corrected.
  ADR-0198: `docs/adr/0198-iteration-98-the-context-menu-is-measured-not-estimated.md`
- **Deviation from the guideline, recorded:** item 9 was asked as two options and the simpler one was
  taken — the harder one is a subsystem (a plan registry and a "which plan is audible" rule), not a
  click handler. No ADR, because nothing architectural changed; the reason is in the next section.

## Verification

| Command | Result | Details |
|---|---|---|
| `bash scripts/source-audit.sh` | **passed** | `PASS=990 FAIL=0` |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **passed** | no warnings |
| `cargo fmt --all -- --check` | **passed** | |
| `cargo test --workspace --locked` | **passed** | 1176 tests, 0 failures |
| `cargo check --workspace --all-targets --locked` | **passed** | |
| `python3 -S scripts/i18n_catalog.py --check` | **passed** | 692 message ids, no dead key, placeholders match |
| `python3 -S scripts/i18n_catalog.py --coverage` | **passed** | every catalog covers all 692 ids |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-98.json --root .` | **passed** | `non-vacuous=22 total=22 failures=0` |
| `cargo deny check` | **not run** | `cargo deny` is not installed on this host; reported as not-run rather than passing, as in every iteration since 84 |
| plugin gates (`just fmt-check`/`test`/`build` in `plugins/*`) | **not run** | no file under `plugins/` changed (verified with `git status`); the plugins are outside the workspace |

**Pre-existing errors:** none at the baseline (`20c94b8` was green). The two audit failures the
iteration inherited were introduced by the in-flight work, not by the baseline:

- `Iteration 77 the audit harness cannot be closed early by an apostrophe` and `Iteration 91 emphasis
  needs flanking and a backslash escapes` — one cause. A new guard asserted `'"\\"' in next_special`
  inside a single-quoted `bash -c` body; the literal apostrophe closed the string early, the shell
  dropped the quotes around the needle, and Python received `assert \\ in next_special` — a syntax
  error. The needle is now built with `chr(34)`/`chr(92)`, the idiom the same script already uses for
  an apostrophe.

**Fixed errors and their regression tests:**

- The two failures above are covered by `scripts/audit-quote-check.py` *and* by a probe case that
  removes the needle and requires the guard to fail.
- The hand that never appeared — `a_collapsed_wikilink_is_a_link_for_the_pointer_and_for_the_click`:
  `crates/app/src/ui/window/editor_pointer.rs`. The test asserts the exact byte the first painted
  glyph maps to, which is the byte the old predicate got wrong.
- The unreachable last tab — `every_gap_of_a_column_is_reachable_including_both_ends`:
  `crates/app/src/ui/tab_bar.rs`.
- The clipped menu — no unit test can see a window edge, so it is pinned by the audit guard
  `Iteration 98 the context menu is measured, not estimated` plus its probe case, and by §6's manual
  check.

## Commands

```bash
# build
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo check --workspace --all-targets --locked

# tests
cargo test --workspace --locked

# the four gates
bash scripts/source-audit.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked

# the translation catalog
python3 -S scripts/i18n_catalog.py --check && python3 -S scripts/i18n_catalog.py --coverage

# prove the new guards are not vacuous
python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-98.json --root .
```

**Manual verification** (needs a running window; nothing below can be proven by a test on this host):

1. Open a long note, scroll to a wrapped paragraph so its top block is half off screen, switch to
   another tab and back — the paragraph must be in exactly the same place, caret included.
2. Hover an internal link: the cursor becomes a hand. Hold `Cmd`/`Ctrl` and click: the file opens, and
   the back arrow returns to the note at the same scroll position. Repeat with the **first letter** of
   a collapsed `[[folder/Note]]` link, and on a `![[picture.png]]` embed (no hand there).
3. Right-click a file near the bottom of the tree: the menu opens **upward**, its last row is fully
   visible and there is a margin below it. Right-click the document ellipsis in the top bar: its menu
   hangs from the bar's right end.
4. Drag a tab to the last position in the strip, and to the bottom of the vertical list — both are
   reachable on the **first** try, the line sits once (not twice, one or two pixels apart), on the
   correct side of the row, and no tab moves until the release. A drag that ends outside the strip
   still lands in the gap the line showed.
5. Open the Markdown-cleanup plugin: the hint is one line and every command card is reachable without
   scrolling, in both languages.
6. With a Read Aloud plan running on another note, click the rail's speaker: the spoken tab comes
   forward with the player open, even if it was minimised.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| **Item 8 remainder: 34 notices built with `format!`** (`Git status: {message}`, `Plugin transform failed: {error}`, …) | Their payload is itself an untranslated English sentence from Git or the OS, so a `tr(…)` wrapper produces a half-translated line. Iteration 97 already built the right shape (`GitNotice`, ADR-0192): the producer answers with a typed notice and the window puts it into words. Applying that to the other thirty-odd producers is a design change, not a sweep. | `scripts/source-audit.sh`, guard `Iteration 98 no label is a bare literal and the notice debt cannot grow`, pins the count at ≤ 34 |
| Item 10: typesetting a formula, block `$$` layout, callouts (`> [!note]`), tags (`#tag`), block ids (`^id`), `[[note#heading]]` | Explicitly out of scope ("cheap paths only"): each needs either a math engine in the paint path or a block-level classification the projection does not have. | `tmp/обс-маркдаун-спецификации-1.md` §2; ADR-0196 |
| Item 11 option 1: several spoken plans running in several tabs, one audible | The reader offered it as the harder alternative and named option 2 as acceptable; option 2 is implemented. The blocker is that `read_aloud.plan` is a single `Option<Plan>` and the player is a row of the editor column. | `crates/app/src/ui/window/read_aloud.rs` |
| The restored offset is approximate after a **zoom change** | The offset is in logical pixels and was measured at the old zoom. Switching tabs at one zoom — the reported case — is exact. | ADR-0193 |
| The hand and the drop read the **last painted frame's** geometry | Rows are captured at prepaint and read a moment later, which keeps hit-testing out of the paint path. Invisible for a cursor; for a drag it means the line can lag one frame behind a fast scroll. The line and the move read the **same** stale value, which is why they agree. | ADR-0194, ADR-0195 |
| The menu has no unit test | A window edge is not visible to a test without a window; the placement is pinned by the audit guard and its probe case, and by manual check 3. | §4, §6 |

## Notes for the next iteration

- **The 34 notices are the next real translation job**, and the shape is already decided (ADR-0192).
- **`[[note#heading]]`, tags, block ids and callouts** are the next Markdown block, and all four want a
  block classification the projection can ask, in the spirit of `markdown/frontmatter.rs`.
- **Parallel Read Aloud plans** would need the player to stop being a row of the editor column and
  become an owner of a plan registry.
- **A drag that ends outside the strip commits the gap the line showed**, which is the exchange that
  made the gesture reliable. If a reader expects "drop on the note to open it" instead, that is a
  deliberate change to revisit.
- **`vendor/` and the gpui patch stay gone** (ADR-0165). Nothing in this iteration wanted them.
