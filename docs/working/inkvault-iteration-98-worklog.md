# Iteration 98 worklog — the editor keeps its exact place, the file tree can insert and copy a path, vertical tabs drop on a line, the plugin hint fits one line, the follow glyph is a crosshair, and the status-bar speaker opens the spoken tab

**Date:** 2026-10-27
**Baseline:** `20c94b8` (iteration 97 amendment). The worktree started clean (`git status` empty).
**Status:** complete — `PARTIAL` in the report, for one named remainder (34 notices built with
`format!`, ratcheted in the audit).

## 0. The task, split into checkable items

| # | Item | Done when |
|---|---|---|
| 1 | Switching back to a tab restores the viewport a little too high, with the caret below the fold | The saved viewport records its sub-block offset and the restore lands on the exact pixel; the caret line returns to the same place it was left |
| 2 | File-tree context menu: **Insert into the current file** | Inserts at the caret; an image becomes an inline embed on its own lines so it renders; a file becomes `[[relative/path]]`; preview collapses the folder prefix to just the name; `Cmd/Ctrl`+click navigates with cursor + history |
| 3 | File-tree context menu: **Copy relative path** | The row copies the vault-relative path of the node to the clipboard |
| 4 | Vertical tabs can be reordered like horizontal ones | Dragging a vertical tab shows a **horizontal** insertion line at the gap and the drop reorders on release |
| 5 | The Markdown-cleanup launch hint is clipped and scrolls | The hint is one line in every locale and ≤ 80 characters in the source and in `ru.json` |
| 6 | Some interface text is untranslated (e.g. `Cut`, `Move…`) | Every visible label goes through `tr(…)` with a `ru.json` entry |
| 7 | The "follow active file" glyph is wrong (it is an expand arrow) | A new `follow-active.svg` crosshair is drawn and used |
| 8 | Obsidian Markdown rendering gaps (LaTeX etc.) | The cheap paths named in `tmp/обс-маркдаун-спецификации-1.md` are implemented; expensive ones recorded as not done |
| 9 | Clicking the status-bar TTS plugin icon does not open the spoken tab | The rail/status TTS icon takes the reader to the running plan's tab and un-minimises the player |

## 1. Initial repository state

- Branch `main`, commit `20c94b8`, `git status` clean, stash empty.
- Toolchain is not on PATH:
  `export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`.
- i18n baseline: 667 message ids, `--check` and `--coverage` green.

## 2. Code map

### Item 1 — scroll restore
- `crates/core/src/session.rs` — `FileCursorScrollState { path, cursor_offset, selection_anchor_offset, top_line }`, `upsert_file_view_state`, `file_view_state`.
- `crates/app/src/ui/window/mod.rs` — `capture_active_view_state` / `capture_live_view_state_if_changed`
  save only `top_source_line` (block index → source line); `restore_active_view_state` sets
  `pending_scroll_source_line`; the consumer (`~21573`) scrolls to
  `block_index_for_source_line(source_line)` with `offset_in_item: px(0.0)`. **The sub-block offset
  is dropped here** — that is the "a little too high" report.
- `crates/app/src/models/editor_view_state.rs` — `pending_scroll_source_line`, `pending_scroll_line`.

### Item 2 — insert into current file
- `crates/app/src/ui/window/overlays.rs` — `ContextMenuTarget::Tree(file_id, view)` arm (the menu).
- `crates/app/src/ui/window/mod.rs` — `paste_editor_clipboard_inner` (the insertion pattern:
  `document.editor.insert(&text)` at the caret, then `platform_edit_applied`); `open_link_at`
  (internal-link navigation, wired to `Cmd/Ctrl`+click at the pointer `on_mouse_down`);
  `crates/core/src/links.rs` (`internal_link_at`, `resolve_wikilink`).
- `crates/core/src/display_map/builder.rs` — `project_wikilink` (currently shows the full target
  text; **a folder prefix is not collapsed to the name**).
- `crates/app/src/ui/window/editor_pointer.rs` — pointer rows.

### Item 3 — copy relative path
- Same Tree menu; `crates/app/src/ui/window/mod.rs` clipboard helpers.

### Item 4 — vertical tab drag
- `crates/app/src/ui/window/mod.rs` — `begin_tab_drag_candidate`, `update_tab_drag`,
  `set_tab_drag_hover`, `finish_tab_drag`, `tab_insertion_before`; `render_vertical_tabs`
  (line 18387) and `render_tabbar` (line 20635). Both already reorder; the **vertical** list draws a
  **vertical** 1 px bar on the row's leading edge, which is the horizontal strip's idiom.

### Item 5 — plugin launch hint
- `crates/app/src/ui/window/plugins.rs:572` — the `tr("Choose a transform mode. …")` line.
- `crates/app/assets/locales/ru.json` — 109-character Russian translation.

### Item 6 — untranslated labels
- `crates/app/src/ui/window/overlays.rs:816` `"Cut"`, `:1361` `"Move…"`, `:970` `"Exit profile → Standard"`,
  `:1517` `"Finishing the local mirror/save operation…"`.
- `crates/app/src/ui/window/mod.rs:23392` / `settings.rs:1863` `"Loading installed fonts in the background…"`,
  `settings.rs:2140` `"Initializing…"`.

### Item 7 — follow glyph
- `crates/app/src/ui/window/mod.rs:18961` `sidebar_follow_button` uses `icons::FOCUS_EXPAND`.
- `crates/app/assets/icons/focus-expand.svg` (a diagonal double arrow — an "expand" glyph).
- `crates/app/src/ui/icons.rs` — the registry/whitelist.

### Item 8 — Markdown
- `crates/core/src/display_map/builder.rs` — `project_inline`, `project_wikilink`, `project_highlight`,
  `project_delimited`. Implemented today: emphasis/strong/strike/inline-code, Markdown links/images,
  wikilinks + embeds, `==highlight==` (with `VisualRun::HiddenHighlight`).
- **Not implemented:** `%%comment%%`, LaTeX `$…$` / `$$…$$`, callouts `> [!note]`, tags `#tag`,
  block ids `^id`, headings `[[note#heading]]`.
- `crates/core/src/display_map/model.rs` — `TextStyleId`; `crates/app/src/ui/editor_block.rs` and
  `crates/app/src/minimap/worker.rs` match it exhaustively.

### Item 9 — TTS icon
- `crates/app/src/ui/window/read_aloud.rs` — `rail_read_aloud_button` (→ `toggle_read_aloud_panel`,
  does not navigate), `status_read_aloud_button` (→ `follow_read_aloud_position`, which sets
  `read_aloud_panel_open = true` and focuses the spoken note), `follow_read_aloud_position`,
  `reveal_spoken_document`.
- `crates/app/src/ui/window/mod.rs` — `render_status` (builds the rail and the speaker).

## 3. Hypotheses and checks

| # | Hypothesis | How it is checked | Result |
|---|---|---|---|
| 1 | The restore drops the offset inside the top block | read `capture_active_view_state` (saves only a source line) against the consumer (`offset_in_item: px(0.0)`) | **confirmed by reading** |
| 2 | Wikilinks navigate on `Cmd/Ctrl`+click already | `editor_pointer` `on_mouse_down` computes `open_link` from `modifiers.platform \|\| control` and calls `open_link_at` | **confirmed** — navigation works; the collapse and the cursor are the gaps |
| 5 | The hint is 92 chars English / 109 Russian | counted in `ru.json` | **confirmed** |
| 9 | The rail icon never navigates | `rail_read_aloud_button` → `toggle_read_aloud_panel` sets only `read_aloud_panel_open` | **confirmed by reading** |

## 4. Work plan

- [x] 1. Persist and restore the sub-block offset — `FileCursorScrollState.top_offset_px` (session),
  `EditorViewState.pending_scroll_offset_px`, `rounded_scroll_offset_px`; every other scroll request
  clears the offset. Done.
- [x] 2. Tree menu "Insert into current file" + wikilink prefix collapse — `insert_tree_node_into_active_note`
  (images embed on their own line, files become `[[relative/path]]`), the `context-insert-into-note`
  menu row, and `project_wikilink` now hides the folder prefix and the `.md` suffix when collapsed.
  Done (needs a golden test).
- [x] 3. Tree menu "Copy relative path" — `copy_tree_relative_path` + the `context-copy-relative-path`
  row. Done.
- [x] 4. Vertical tabs: horizontal insertion line. Done.
- [x] 5. Shorten the launch hint + nowrap — 74/74 chars; still needs a ≤ 80-character catalog test.
- [x] 6. Translate the remaining visible labels — `Cut`, `Move…`, `Exit profile`,
  `Finishing the local mirror/save operation…`, `Loading installed fonts in the background…`,
  `Initializing…` now go through `tr(…)`; 10 new ids in `ru.json` (677 entries). Done.
- [x] 7. New follow-active crosshair SVG — `assets/icons/follow-active.svg`, registered, used by
  `sidebar_follow_button`. Done.
- [x] 8. Markdown cheap paths — `%%comment%%` (hidden until touched) and LaTeX `$…$` / `$$…$$`
  (markers hidden, body in `TextStyleId::Math`, code font). Expensive paths (typesetting the
  formula, multi-line `$$` blocks, callouts, tags, block ids, `[[note#heading]]`) are **not** done and
  are listed in the report.
- [x] 2b. Wikilink resolution now accepts a **note-relative** path *and* a **vault-root-relative**
  path, the two ways Obsidian writes one (`resolve_wikilink`); `links::tests` pins both.
- [x] 9. Status-bar TTS icon opens the spoken tab — `rail_read_aloud_button` now calls
  `follow_read_aloud_position` when a plan is live (reveals the spoken tab, opens the player out of
  its minimised state), and falls back to the plain opener otherwise. Done.
- [x] 2c. **The pointer becomes a hand over a link** (the reader's follow-up on item 2, "проверить
  есть ли у нас переход … hover … курсор в палец"). Navigation already existed; the cursor did not,
  because the note is painted and there is no per-link element. `source_offset_opens_link` asks the
  same two predicates `open_link_at` asks, `set_pointer_over_link` stores the answer on
  `EditorViewState::pointer_over_link`, and the editor surface picks `PointingHand` or `IBeam` from it.
  An embed is excluded — a picture is not a link. Done.
- [x] 4b. **One tab order, two surfaces** (asked again in the handover: does a reorder in one reach the
  other?). It does, because both `render_vertical_tabs` and `render_tabbar` iterate `self.vault.tabs`
  and both gestures end in the same `finish_tab_drag`; there is no second list to invalidate. Made
  testable: `move_tab` delegates to `move_tab_in`, and
  `a_reorder_moves_the_one_list_both_tab_surfaces_draw` reorders the list and reads it back. A guard
  refuses a second order (a surface iterating anything else) or a second drop path. Done.
- [x] 10. Tests, guards, ADRs, CHANGELOG, report — 11 guards, 16 probe cases (16/16 non-vacuous),
  ADR-0193…0197 indexed, CHANGELOG entry, report `PARTIAL` with the named remainder. Done.
- [x] 11. **Three defects found by using it** (the reader's second pass). Each had a cause the first
  implementation hid:
  - **A link showed no hand and `Cmd`+click did nothing.** The hand asked the *projection* ("is this
    byte in a `Link`-styled run"); a pointer on the first glyph of a collapsed wikilink maps through
    `visible_byte_to_source` to the byte **before** the name — the hidden `[[` — so it answered "no
    link" on the pixel a reader aims at first. And the cursor was on the surface, where gpui never
    consults it: every editor row sets its own `IBeam`, and the innermost hovered element wins.
    `links::openable_link_at` is now the one predicate both the hand and the click call, over the
    block's own slice; `render_editor_block` takes `text_cursor` and the caller hands
    `PointingHand` to the block the pointer found a link in. Tests pin the exact byte.
  - **A tab could not reach the last position, and a downward drag reordered with no line.** The drop
    was "before the hovered tab" — N−1 of N+1 gaps — and the *hover* named it, which gpui does not
    deliver while a button is held. The drop is now `TabDrop { tab_id, after }` computed from rows
    captured at prepaint (`TabRowBounds`, carrying the tab's **model index**, because the vertical
    list is filtered), with the pointer's half of the nearest row choosing the side, the line drawn on
    that side, and a release outside both surfaces cancelling. Four tests in `ui/tab_bar.rs`.
  - **The context menu was cut off at the bottom.** Its placement clamped against a hand-written
    height per arm, and the tree arm's 332 px did not grow when item 2 added two rows. The panel is
    now placed by gpui's `anchored()` element, which measures it; the estimates,
    `spelling_block_height` and `CONTEXT_MENU_SEPARATOR_HEIGHT`, are deleted. ADR-0198.

## 5. Decisions, risks, must-not-break

- **Must not break** — horizontal tab reorder, the tree menu's existing rows, link navigation and its
  history, the i18n catalog round trip (`--check` / `--coverage`), and the exhaustive `TextStyleId`
  matches.
- **The 34 `format!` notices stay English, on purpose.** Their payload is itself an English sentence
  from Git or the OS, so a `tr(…)` wrapper yields a half-translated line. Iteration 97's `GitNotice`
  (ADR-0192) is the shape that fixes them properly — the producer answers with a typed notice. The
  audit pins the count at ≤ 34 so the debt cannot grow; the report names it as the remainder.
- **A bare wikilink name keeps the global stem rule.** The new vault-root branch only answers a
  multi-segment target, so a root-level `Note.md` cannot start shadowing `[[Note]]` for notes that
  already resolved it by stem. Pinned by `links::tests` (an ambiguous stem stays ambiguous).
- **Three older guards were re-pinned** (iteration 40's switcher guard, the Russian-label guard, and
  iteration 66's notice guard) because they asserted the very literals this iteration replaced. Each
  still pins a whole call with its argument; none was weakened to "contains a word".
- **The one tab order is an invariant, not a convenience.** A surface that kept its own order would
  diverge silently after one drag, and nothing would fail — which is why it is a guard.

## 6. Verification log

| Command | Result | Note |
|---|---|---|
| `python3 -S scripts/i18n_catalog.py --coverage` | passed (baseline) | 667 ids |
| `bash scripts/source-audit.sh` | failed → passed | two guards red at handover, one cause: a literal apostrophe closed a new guard's shell body |
| `cargo check --workspace --all-targets --locked` | passed | |
| `cargo fmt --all -- --check` | passed | one reformat in `overlays.rs` |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | |
| `cargo test --workspace --locked` | passed | 1169 tests, 0 failures |
| `python3 -S scripts/i18n_catalog.py --check` | passed | 692 ids |
| `python3 -S scripts/i18n_catalog.py --coverage` | passed | every catalog covers 692 ids |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-98.json --root .` | passed | non-vacuous 16/16 |
| `bash scripts/source-audit.sh` (final) | passed | `PASS=990 FAIL=0` |
| `cargo test --workspace --locked` (final) | passed | 1175 tests, 0 failures |
| `python3 -u guard_probe.py … dist/cases.iteration-98.json` (final) | passed | non-vacuous 22/22 |
| `cargo test --workspace --locked` (third pass) | passed | 1176 tests, 0 failures |
| `cargo deny check` | not run | `cargo deny` is not installed on this host |
| plugin gates | not run | no file under `plugins/` changed |

## 7. Step log

- **2026-10-27** — recon (§2, §3), the worklog, and item 1 code-complete.
- **2026-10-27** — items 8 and 9 code-complete; `resolve_wikilink` widened to root-relative paths at
  the reader's request. Golden tests (wikilink prefix collapse, comment, math, non-math `$`), the
  `links` resolution test and the i18n ≤ 80-character hint test are green.
- **2026-10-27** — items 2, 3, 4, 5, 6, 7 code-complete. `ru.json` 667 → 677; the sorter kept the
  file byte-identical apart from the eleven entries changed. Item 8 (Markdown) and item 9 (TTS icon)
  remain.
- **2026-10-27 (handover)** — the audit was red with two guards, both from one apostrophe in a new
  guard's shell body; fixed with `chr(34)`/`chr(92)` needles. Then: the hand cursor over links (2c),
  the one-tab-order test and guard (4b), the `format!` notices counted and ratcheted, `Cut`/`Move…`
  and the vault switcher's Russian literals translated (692 ids), eleven guards, sixteen probe cases,
  the CHANGELOG entry, the report, and the four gates.
- **2026-10-27 (second pass)** — the three defects from §4 item 11, each fixed at the cause: the link
  predicate and the per-row cursor, the pointer-driven tab drop with all N+1 gaps, and the measured
  context menu. Nine older guards re-pinned (25, 26, 40, 50, 55, 66 ×2, 87, the Russian-label guard)
  because each pinned the exact code that changed; ADR-0194 and ADR-0195 rewritten to the final shape,
  ADR-0198 added. Twenty probe cases, `PASS=990 FAIL=0`, 1175 tests, clippy and fmt clean.
- **2026-10-27 (third pass)** — the tab drop's architecture was still wrong, and the reader's third
  report named it: two lines one or two pixels apart, and a tab that moved only on the second attempt.
  The drop was a *(tab, side)* pair — an interior gap has two names for one position, drawn on
  different rows — and the commit re-derived its answer at release from a row record rebuilt every
  frame. Replaced by one number: the gap, `0..=N`, computed at move time and **stored** on the drag;
  the line reads the stored marker, the release commits the stored gap, the window ends the gesture
  from anywhere. `tab_gap_for_point` / `tab_gap_marker` / `tab_drop_target_index` in `ui/tab_bar.rs`
  with five tests; ADR-0195 rewritten to the final shape; two probe cases added (22 total).
