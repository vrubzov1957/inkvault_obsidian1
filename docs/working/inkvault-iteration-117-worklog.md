# Working document: iteration 117 — decoration caches, the cleanup diff scrollbar, one code-block pan, menu owners, underscore italics and the vault selector

> Document status: in progress
> Started: 2026-11-26 · Last updated: 2026-11-26
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1 | Cmd+Z / Shift+Cmd+Z must not blink the spell-check underlines; the cached ranges should survive undo/redo exactly as they survive typing | After an undo or redo that changes text, `spellcheck_revision` names the restored revision and the ranges are rebased by the text diff; the underline is painted on the next frame without an empty pass; unit tests cover middle-edit undo, prefix/suffix shift and a dropped overlapped range | done | `rebase_spellcheck_cache_across_history`; `edit_history` captures the old snapshot before the move; `rebase_ranges_by_text` tests |
| 2 | Find-in-file match outlines must not blink on every keystroke while the bar is open | An edit rebases the find ranges and advances `find.revision`, so `find_match_set_is_live_for` stays true between the keystroke and the async result; the active index follows the surviving range; tests cover insert/delete before, inside and after a match | done | `rebase_find_cache_after_edit`, `rebase_find_cache_across_history`, `adopt_rebased_find_ranges`; `a_rebased_find_set_keeps_naming_the_same_match`; existing rebase tests |
| 3 | The markdown-cleanup transform preview has no scrollbar | The complete-file before/after list draws the app's own vertical scrollbar; it appears only when the list overflows; thumb drag and track press move the diff | done | `ScrollbarKind::TransformDiff`; `render_transform_preview` adds the shared scrollbar inside a relative diff container |
| 4 | Code-block horizontal panning is per-row and stalls on short or mixed-length rows; it should pan the whole block as one unit | One shared block overflow is measured from the widest rendered row and used by every row and by the wheel claim, so every line moves together; the wheel is accepted over a short line too; tests cover the shared-overflow rule | done | `CodeBlockOverflow`, `code_block_overflow_of`, `code_block_pan_overflow`; the row folds its width into the block and the wheel is installed on every row |
| 5 | An element whose context menu was just opened must keep the hover highlight while the menu is open | Tree/flat rows, tab rows, the document `⋯` control and the sidebar sort control paint the hover ground while their own context menu is open, whether or not the pointer still hovers them | done | `ContextMenuTarget::{owns_tree_row, owns_tab, owns_document_control, owns_sidebar_sort}`; owner `.when(...)` in all five renders |
| 6 | Italic through underscores: `_italic_` renders like `*italic*` (and `__strong__` like `**strong**`); intraword underscores stay literal | The display map hides `_`/`__` delimiters and applies `Emphasis`/`Strong`; `snake_case_word` is unchanged; escaping and caret reveal follow the asterisk rules; golden tests | done | `underscore_delimiter_can_open/close`; delimiter chain, `construct_end_at`, `next_special`, `is_construct_opener`; two golden tests |
| 7 | The vault selector sorts vaults by last-opened date and separates the temporary vault and the bottom actions with horizontal rules | Persisted last-opened timestamps are updated on every open; the normal list is newest-first with the active vault first; the temporary vault sits below a rule of its own; the bottom actions keep their existing rule; tests cover ordering and fallback | done | `AppSettings::vault_last_opened_unix_ms`; `ordered_vault_entries`; the switcher's separate temporary section; core + app tests |
| 8 | Iteration hygiene | Manifest 117, ADR(s), CHANGELOG, README where user-visible, worklog, report; gates green; report passes `check_report.py` | in progress | manifest 117, ADRs 0266-0271 and CHANGELOG done; gates and report pending |

The task arrived with a duplicated item number (“3 – фича” after “6 – фича”); it is recorded here as
item 7 so the report can name every request once.

## 2. Initial repository state

- Branch `main`, HEAD `445e17f` (“feat(app+core+markdown-cleanup+i18n+build+docs+audit): a code block
  resizes as one block, and the caret follow is one animated travel (iteration 116)”).
- `git status --porcelain`: empty. Stash: empty.
- Manifest iteration 116; `scripts/project_version.py` is expected to print `0.1.0-116` before the
  manifest edit and `0.1.0-117` after it.
- Toolchain pinned at `1.99.1`; every cargo call goes through `scripts/cargo_toolchain.sh`; recipes in
  `Justfile` (`just check-compile`, `just fmt-check`, `just clippy`, `just test`, `just audit-source`).
- Recon: Rust workspace with `crates/app`, `crates/core`, `crates/markdown-cleanup`,
  `crates/plugin-runtime`, `crates/search-index`; plugins in `plugins/`; docs in `docs/`.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/app/src/ui/window/spellcheck.rs` | Spell-check pass, cached ranges, rebase | Rebase the cached ranges across an undo/redo using the text diff | unit tests; `just test` |
| `crates/app/src/ui/window/find.rs` | Find bar, match set liveness, replacement | Rebase the match set on every edit and on undo/redo; keep `revision`/active index honest | unit tests; `just test` |
| `crates/app/src/ui/window/mod.rs` | Window state, edit pipeline, scrollbars, renders | Call the rebases from `platform_edit_applied`, the command edit path and `edit_history`; add `TransformDiff` scrollbar; share the code-block overflow; menu-owner highlight | app tests; audit |
| `crates/app/src/ui/window/editor_render.rs` | Row rendering | Use one block-level overflow for every code row; install the wheel over every row of a wrap-off block | app tests |
| `crates/app/src/ui/window/plugins.rs` | Plugin transform preview | Draw the scrollbar inside the diff list container | app tests |
| `crates/app/src/ui/window/overlays.rs` | Context menu | Expose the menu target as predicates for the owner highlight | app tests |
| `crates/core/src/display_map/builder.rs` | Inline projection | `_`/`__` delimiters with CommonMark’s intraword rule; cache-key opener set | golden tests |
| `crates/core/src/session.rs` | Persisted `AppSettings` | `vault_last_opened_unix_ms`; update it in `remember_vault` | core session tests |
| `crates/app/src/ui/window/vault_paths.rs` | Pure path helpers | Newest-first vault order with a stable fallback | app tests |
| `Cargo.toml`, docs | Manifest and documentation | Iteration 117; ADRs; CHANGELOG; README hotkeys/behaviour if user-visible | version check; audit |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | Undo/redo bypass the edit pipeline and advance the revision without rebasing `spellcheck_ranges`, so the render’s revision gate paints nothing until a new pass lands | `edit_history` calls `editor.undo()`/`redo()` and only invalidates the projection; the paint gates on `spellcheck_revision == revision` | confirmed in code | confirmed; fix by rebasing across the history move |
| H2 | The same gate hides find outlines because edits advance the document revision but not `find.revision` | `platform_edit_applied` rebases only the spell cache; `find_match_set_is_live_for` compares revisions | confirmed in code | confirmed |
| H3 | The transform preview list is wrapped in a plain `overflow_hidden` div and no scrollbar is rendered | `render_transform_preview` builds a `list()` but never calls `render_scrollbar` | confirmed in code | confirmed |
| H4 | Every code row clamps the shared offset to its own text width, so short rows are frozen, and the wheel listener is installed only on rows that overflow | `code_offset = clamp_table_scroll(code_scroll_x, code_overflow)` per row; the canvas is added only when `code_overflow > 0` | confirmed in code | confirmed |
| H5 | A context menu is an overlay that takes the pointer, so the owner row loses its transient `hover` state | the tree row uses `.hover(...)` only; `selected_node` is explicitly not visual | confirmed in code | confirmed; use a persistent owner ground |
| H6 | The inline projection knows only `*`, `**`, `~~` and a backtick; `_` is ordinary text | `project_inline` delimiter chain and `next_special` have no `_` | confirmed in code | confirmed |
| H7 | `recent_vaults` is already newest-first, but no timestamps are persisted and the temporary vault is appended as an ordinary row | `remember_vault` inserts at index 0; the switcher appends the temp path to `paths` and draws one rule before the actions | confirmed in code | the explicit sort needs persisted timestamps; the section needs its own rule |

## 5. Work plan

- [x] Step 1 — worklog and code map.
- [x] Step 2 — spell-check cache across undo/redo.
- [x] Step 3 — find range rebase on edits and history moves.
- [x] Step 4 — transform preview scrollbar.
- [x] Step 5 — one code-block pan and the wheel over every row.
- [x] Step 6 — context-menu owner highlight.
- [x] Step 7 — underscore emphasis/strong.
- [x] Step 8 — vault selector order and temporary section.
- [x] Step 9 — fmt, compile, clippy, full tests, source audit, i18n and version: all green. The live
  probe is blocked by the locked macOS session and is recorded as a limitation.
- [x] Step 10 — ADRs 0266-0271, ADR index, CHANGELOG, report and project memory written. README needs
  no change: no hotkey or public surface spelling changed.

Markers: `[ ]` not started · `[~]` partial (state what remains) · `[x]` done

## 6. Decisions, risks, must-not-break

- Decision: undo/redo reuse the text-diff rebase that already handles a late spell-check result, rather
  than adding an undo outcome type to the core editor. A history move can span more than one edit, and
  the diff-based rule already states exactly which ranges survive: those wholly outside the difference.
- Decision: a find range is rebased with the same edit-outcome rebase the spell cache uses; a match the
  edit intersects is dropped, and the async result replaces the set a moment later.
- Decision: the code block’s pan extent is the maximum of the rendered rows’ natural widths, keyed by
  document, opening fence, revision and typography generation; every row clamps against that one
  number, and the wheel reads it from the shared cache at event time.
- Decision: `_` and `__` are separate delimiters checked before `_`, with CommonMark’s intraword
  prohibition (`snake_case` stays literal). Cross-line underscore emphasis is out of scope, exactly as
  the existing cross-line pass is `**`-only.
- Decision: the vault selector keeps the active vault first and sorts the rest by the persisted
  last-opened time; paths without a timestamp keep their `recent_vaults` order.
- Risk: rebasing a decoration cache by a whole-document diff on undo copies the note. This is one copy
  per history move, not per keystroke, and only while that cache is live for the document.
- Risk: a find range set rebased after a large undo may contain fewer matches for one frame; dropping a
  range that intersects the restored span is honest, and the pass that follows is the authority.
- Risk: the code-block width cache is per process; a very large block whose widest line has never been
  painted offers a smaller pan range until that line is painted. The widest visible line is enough for
  the reader’s gesture and the range only grows, never shrinks, within one revision.
- Must not break: spell-check autocorrect plans (ADR-0090/0092/0093), find replacement and navigation
  (ADR-0257), code-block zoom and wrap setting (ADR-0259), table horizontal scroll, plugin transform
  apply/cancel, vault switching and the temporary workspace.

## 7. Open questions

- Question: should the temporary vault remain openable from the selector when it is the active vault?
  → yes; the section keeps the same single row and the active styling.
- Question: should `_` emphasis be offered by a keyboard chord? → no; the request is rendering
  parity with `*`, and the existing italic chord keeps its marker.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-11-26 | `python3 .../repo_recon.py .` | passed | clean tree, HEAD `445e17f`, iteration 116 |
| 2026-11-26 | `just check-compile` | passed | workspace, all targets |
| 2026-11-26 | `just test-core` | passed | 273 core tests, 2 ignored |
| 2026-11-26 | `cargo test ... underscore` | passed | 2 new golden tests |
| 2026-11-26 | app tests for the three new helpers | passed | `a_code_blocks_pan_extent...`, `a_rebased_find_set...`, `vault_entries...` |
| 2026-11-26 | `just fmt-check` | passed | after the last edits |
| 2026-11-26 | `just clippy` | passed | `-D warnings`; fixed one `useless_vec` in the new test |
| 2026-11-26 | `just test` | passed | 908 app tests + 273 core tests; every crate and doc test green |
| 2026-11-26 | `just audit-source` | passed | `SUMMARY: PASS=1027 FAIL=0`; two guards updated for the selector helper and the diff scrollbar's measured extent |
| 2026-11-26 | `scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1006 message ids; no new message id |
| 2026-11-26 | `scripts/project_version.py --check` | passed | `0.1.0-117` |
| 2026-11-26 | live debug-bridge probe | not run | `IOConsoleLocked = Yes` at 19:25, so the window paints no frames; `ux_probe click` is Windows-only. The debug binary built (`0.1.0-117`) and the snapshot gained `code_overflow` for the repeat run |
| 2026-11-26 | `python3 .../check_report.py .../inkvault-iteration-117-report.md` | passed | no errors, no warnings; status PARTIAL only for the live visual/pointer pass |

## 9. Step log

- 2026-11-26 — recon complete; code map, seven hypotheses and the design decisions recorded.
- 2026-11-26 — items 1–7 implemented: history rebase for the spell/find caches, measured cleanup-diff
  scrollbar, one code-block pan, context-menu owner ground, underscore delimiters and the dated vault
  selector with its temporary section.
- 2026-11-26 — gates green: `check-compile`, `fmt-check`, `clippy`, full `test` (908 app + 273 core),
  `audit-source` (1027 pass), i18n coverage, version `0.1.0-117`.
- 2026-11-26 — debug binary built for a live check; the session is locked, so the live pass is
  recorded as a limitation and the report is PARTIAL for that reason only.
- 2026-11-26 — ADRs 0266–0271, the ADR index, CHANGELOG, report (checker clean) and memory files
  written.

## 10. Implementation notes worth keeping

- The find and spell caches are different shapes: find stores the active match index as well as the
  ranges. `rebased_active_find_index` follows the *match*, not the ordinal, so an edit that deletes
  the first hit names the next one instead of skipping a hit.
- `source_snapshot` is read **before** the history move. Asking for the old revision afterwards would
  materialise the restored text under the old revision key and rebase against the wrong bytes.
- The code-block extent stores the editor surface's typography generation, not the window's: the row
  renderer is where typography is known, and an event only needs the extent the row under the pointer
  just measured. A git historical preview has no live revision to compare against, so the event reads
  the stored extent without a revision filter.
- The diff scrollbar uses GPUI's measured `max_offset_for_scrollbar`/`scroll_px_offset_for_scrollbar`
  and `set_offset_from_scrollbar`; the source audit now allows exactly one such read and pins it to
  the `ScrollbarKind::TransformDiff` arm.
- `_` is checked after `*` and `__` after `**` in the delimiter chain; the cache-key opener set had to
  learn `_` as well, otherwise a caret crossing an underscore would keep a cached projection with
  hidden markers.
- `vault_last_opened_unix_ms` is additive and serde-default; `forget_vault` removes the entry. The
  active vault is always first even with no timestamp, because it was opened last by definition.
