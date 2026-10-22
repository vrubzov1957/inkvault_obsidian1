# Iteration 93 worklog — Git path lineage, the rename field, the temporary vault, the vault switcher, selection bands, reflow and find

**Baseline:** `2bc1113` (iteration 92). Clean worktree at the start (`git status --short` empty).
**Host:** macOS (`darwin`), git 2.56.0 available. The reader's own vault `/Users/user/Desktop/1212`
is present and is used as a read-only witness for item 1.
**Scope:** the reader's eleven items.

This file is the iteration's memory. Update it after every completed step, not at the end.

---

## 1. The task, numbered, with a verifiable done-criterion

| # | Item | Done when |
|---|---|---|
| 1 | Git history is attached to the wrong file after a copy | A note copied from another note and then renamed shows **only its own** commits: the rename, the commit that created it, and nothing older. The commit that created it by copying another file is the oldest row. A rename (`R`) still carries history across (in-app rename, trash rescue, external rename), and the source file's own history is untouched. Probed on the reader's vault (`обс-93.md`) and by a scripted repository test. |
| 2 | Rename field should flag a name already in the folder | While typing, a stem whose target path already exists in the same folder paints the whole word in the theme's error colour, before Enter. The check is a pure function over the vault tree, tested; no filesystem probe per keystroke. |
| 3 | A vault that gains a Git repository starts with an hourly auto-commit | The commit that makes the repository `Ready` through **our own** `InitRepo` sets the interval to 60 minutes when it was off, and persists it. A vault that already had a repository when it was opened is not touched. The Temporary-files workspace is never touched. Tested on the interval rule. |
| 4 | Temporary workspace: one-line rows, no Git prompt, a Settings escape hatch | The Temporary-files workspace paints the flat list with **one-line** rows whatever the stored preference says (resolver-level rule, tested). Its Git surfaces never ask to initialize a repository. Settings → Files and links carries a Git row that can initialize the repository for the target vault, and says how to install Git when Git is absent. |
| 5 | Vault switcher colours come from the theme | The popup's ground, its active row and its inactive rows are painted from neutral theme roles (`SurfaceBackground`, `ElementSelected`, `Text`, `TextChrome`); no accent/pink active label. |
| 6 | Top-left inset of the vault-selection window | The landing/vault-chooser window no longer reserves the macOS traffic-light strip on Windows (always) or on macOS in fullscreen; Linux gets no reservation. A pure function decides the inset from `(platform, fullscreen)`, tested. |
| 7 | Locked-tab padlock is a standard grey | The padlock uses the theme's muted icon role, like the other grey icons in the tab strip. |
| 8 | A selected empty line and a selected horizontal rule must show the selection | Dragging a selection across empty lines paints a selection band one space wide on each empty line; a selected rule row paints the selection band across the row. Neither paints anything when nothing is selected. Pure selection predicate tested. |
| 9 | Width correction lags on widening | The text's readable column is capped by a **layout** constraint (the typographic 83-column cap) instead of a pixel number computed from the previous frame's viewport, so the first frame after a widening already wraps at the new width. Narrowing keeps working. |
| 10 | The `Find` button means "next match below the screen" | Pressing `Find` makes active the first match whose line is below the current top visible line, and reveals it; with nothing below it wraps to the first match and says so. The choice is a pure function, tested. |
| 11 | The match counter belongs in the status bar | The find panel has no counter block; the status bar shows the counter (or the find bar's own message) only while the find bar is open. |

## 2. Code map

| Area | Files | What changes |
|---|---|---|
| Git history identity (1) | `crates/app/src/git/command.rs` (`history_file`, new `copy_boundary`), `git/parse.rs` (unchanged), tests in `command.rs` | `--follow` is bounded at the newest **copy** commit; renames still carry the trail |
| Git writer design (1) | new ADR, `docs/architecture/inkvault-git-integration-research-v1.md` (§ the four writers), `README.md`/`CHANGELOG.md` | the four commit entry points and the lineage rule stated in one place |
| Rename conflict (2) | `crates/app/src/ui/window/rename_helpers.rs` (`rename_target_conflicts`), `ui/window/mod.rs` (tree + flat lanes), `ui/window/editor_render.rs` (header lane) | conflict colour for the whole word |
| Init → hourly (3) | `ui/window/git.rs` (`GitResult::RepoState`), `ui/window/settings.rs` (interval row note), `core/src/session.rs` (default stays off) | an init sets 60 min and persists |
| Temporary workspace (4) | `core/src/shell/resolver.rs` (`flat_two_line`), `ui/window/git.rs` (`render_git_sidebar_callout`), `ui/window/settings.rs` (Git row), `ui/window/git.rs` (`reprobe_git_repo`) | one-line list, no prompt, Settings escape hatch |
| Vault switcher (5) | `ui/window/mod.rs` (`render_vault_switcher`) | neutral theme roles for ground/active/inactive |
| Landing inset (6) | `ui/window/landing.rs`, new pure helper (in `lifecycle_helpers.rs` or `chrome_helpers.rs`) | inset by platform + fullscreen |
| Padlock (7) | `ui/shell.rs` (`locked_icon_color`) | muted icon role |
| Selection bands (8) | `ui/editor_block.rs` (`prepare`/`PreparedBlock`), `ui/window/editor_render.rs` (blank + rule rows), `ui/window/mod.rs` (decoration plumbing if needed) | a row marker for glyph-less rows |
| Reflow (9) | `ui/window/editor_render.rs` (`content.max_w(px(readable_width))`), `ui/editor.rs` (cap helper) | cap from the typography, not the viewport |
| Find button (10) | `ui/window/find.rs` (`reveal_find_match` → `find_next_below`), `find_helpers.rs` (pure choice) | next below the top visible line, wraps with a message |
| Find counter (11) | `ui/window/find.rs` (remove the counter block), `ui/window/mod.rs` (`render_status`) | counter in the status bar while find is open |

## 3. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| 1a | `--follow` follows **copies**, not only renames, which is what attaches another note's history | ran the previous agent's probe on git 2.56: `git log --follow --obs-93.md` walks past the `C094` copy | **Confirmed** |
| 1b | `--find-copies` is not the cause | same probe without `-C`, and with `--no-renames`, still walks through the copy | **Confirmed** — `--follow` forces copy detection internally |
| 1c | the reader's vault shows exactly this | `git log --follow -- обс-93.md` in `/Users/user/Desktop/1212`: 22 rows, crossing `bb565f8` (`R`), `7ececdc` (`C094` from `обс-92.md`), `c0284be` (`R`), `08e442b` (`C099` from `обс-91.md`), … back to 2026-10-14 | **Confirmed** |
| 1d | the app's own history links are **renames**, never copies | `trash.rs`: the rescue stages `git add` + `commit --only` over the deleted path and the copy so the pair is `R100`; restore and delete use `git mv`; every test asserts `--follow` | **Confirmed** — cutting at `C` cannot break a mechanism the app owns |
| 1e | a copy boundary can be found with one cheap query | `git log --follow -M -C --diff-filter=C -n1 --format=%H -- обс-93.md` → `7ececdc` on the reader's vault | **Confirmed** |
| 2 | the rename lane has no live duplicate check | `commit_rename` validates the stem's *syntax* only (`validate_rename_stem`); the collision surfaces later from the filesystem operation | **Confirmed** |
| 3 | init is a distinct event from the startup probe | `git.rs`: `GitRequest::InitRepo` only runs from `GitRepoState::NotRepository` and sets `operation_in_flight`; the startup `ProbeRepo` does not | **Confirmed** |
| 4 | the temporary workspace already paints the flat list but not one-line rows | `shell_policy.rs` `is_temporary_workspace` + `resolver.rs` (a temporary workspace resolves to Standard and reads `base.flat_list_two_line`) | **Confirmed** |
| 5 | the switcher's active row uses the accent, and the theme's accent is pink | `render_vault_switcher`: `.text_color(if active { ACCENT } else { TEXT_CHROME })`; `theme/model.rs`: `accent: #ff82b2` (dark) / `#b72c6d` (light) | **Confirmed** |
| 6 | the landing window's top pads are the macOS traffic-light reservation | `landing.rs`: sidebar `.pt(66px)`, main `.pt(70px)`; `bootstrap.rs` puts the traffic lights at `(16, 16)` | **Confirmed** |
| 7 | the padlock is the accent by name | `ui/shell.rs` `locked_icon_color()` → `ACCENT` | **Confirmed** |
| 8 | an empty selection range paints nothing | `decoration_paint_overlay` skips `start >= end`; a blank block's visible text is empty, so its `Selection` entry is `0..0`; a rule row builds no text layout at all | **Confirmed** |
| 9 | the block's max width is a pixel number from the **previous** frame's viewport | `editor_render.rs:1595`: `content.max_w(px(readable_width))`, and `readable_width` comes from `editor_list.viewport_bounds()` in `mod.rs:24965`. On widening the stale value is *smaller* than the container, so the cap holds the old wrap; on narrowing taffy clamps the too-wide block to the container, so the text re-wraps at once — exactly the asymmetry the reader reported | **Confirmed** |
| 10 | the `Find` button only reveals the counter's match | `find.rs`: `find-button` → `reveal_find_match` (never moves `active_index`) | **Confirmed** |
| 11 | the counter is a panel block | `find.rs`: `#find-count`, a sibling of the rows inside `#find-panel` | **Confirmed** |

## 4. Plan and progress

- [x] Reconnaissance, worklog
- [x] Item 7 — padlock grey
- [x] Item 5 — vault switcher theme roles
- [x] Item 6 — landing inset by platform + fullscreen
- [x] Item 3 — init turns the hourly timer on
- [x] Item 4 — temporary workspace: one-line rows, no prompt, Settings row
- [x] Item 2 — live rename conflict colour
- [x] Item 8 — selection bands for empty lines and rules
- [x] Item 10 — `Find` means next below the screen
- [x] Item 11 — counter in the status bar
- [x] Item 1 — bound the history at a copy boundary (+ ADR, docs)
- [x] Item 9 — readable column cap in layout, not in pixels
- [x] Gates: fmt, check, clippy, tests, audit
- [x] ADRs (0170–0175), CHANGELOG, iteration report

**Final state: all eleven items done.** The report is `docs/iteration_reports/inkvault-iteration-93-report.md`.

## 4a. What each finished item actually is, and why that way

Written down as soon as each item landed, so a compaction cannot lose the reasoning.

**Item 7 — padlock grey.** `ui/shell.rs`: `locked_icon_color()` now returns the theme's muted icon
role instead of `ACCENT`. One function feeds every padlock (tab strip and its overflow), so the
change cannot miss a surface. Chosen over editing each call site: the colour was already behind a
named helper, and a helper that returns "the accent" for a non-accent meaning is the defect.

**Item 5 — vault switcher colours from the theme.** `ui/window/mod.rs` `render_vault_switcher`: the
active row is `TEXT` on `BG_SELECTED` (the `ElementSelected` role) and the inactive rows are
`TEXT_CHROME`; the popup ground and border already came from the theme. Rejected: adding a new
"active picker row" role — the shell already says "this row is where you are" with
`ElementSelected` in the spotlight and the file lists, and a second mechanism for the same statement
is how the pink survived this long. `scripts/source-audit.sh` gained a guard: no `ACCENT` text
colour in the vault switcher (the guard is what makes the next edit honest).

**Item 6 — landing inset.** `chrome_helpers.rs` gained the pure `window_chrome_top_inset(platform,
fullscreen)` (macOS: 66 px windowed, 0 fullscreen; Windows: 0 always; Linux: 0, documented — no
traffic lights of our own, and reserving a strip nobody owns was the macOS-only assumption this
item is about) plus a test. `landing.rs` asks it once and feeds both the sidebar's `.pt()` and the
main column's. The platform comes from `cfg!(target_os)`; the fullscreen flag from the window's own
`is_fullscreen()` at render time, so the strip disappears the moment the reader enters fullscreen.

**Item 3 — init turns the hourly auto-commit on.** `models/git_state.rs` records *why* a probe ran
(`RepoProbeOrigin`), so `GitResult::RepoState` knows whether this was our own `InitRepo` or the
startup probe. `ui/window/git.rs` sets `auto_commit_minutes = 60` and persists it **only** for the
init origin, and never for the temporary workspace. Rejected: sniffing "the repository is young" —
the only writer that knows the reader pressed Init is the one that sent the request.

**Item 4 — temporary workspace.** `core/src/shell/resolver.rs`: a temporary workspace resolves
`flat_list_two_line = false` regardless of the stored preference (one rule, in the resolver, next to
the existing "temporary has no profile" rule; a test pins it). `ui/window/git.rs` no longer prompts
to initialize a repository there; `ui/window/settings.rs` gained the Settings → Files and links Git
row, which initializes through the workspace's own `GitRequest::InitRepo` path (one writer), and
whose copy says to install Git when the probe reports Git missing.

**Item 2 — rename conflict colour.** `rename_helpers.rs`: `rename_target_conflicts(tree, source,
stem, is_file)` — the vault tree's `by_path` lookup against the same target path the rename will
use (`rename_target_relative_path`), returning true only for a *different* entry. `mod.rs`
`WorkspaceWindow::rename_target_conflicts()` answers once per frame and the three lanes (tree, flat
list, header) paint the whole word with `ERROR`, selection highlight included. Rejected: a
filesystem `stat` per keystroke — the tree is the snapshot the lane is painted against and the
rename itself refuses the same collision, so a live `stat` would only add latency and a way to
disagree with the tree.

**Item 8 — selection bands for glyph-less rows.** `ui/editor_block.rs`: `PreparedBlock` learned
whether the row has nothing to paint (`selection_needs_band` + a pure predicate tested on blank,
rule and text rows); `editor_render.rs` paints a one-space-wide selection band on a selected empty
row and a full-row band on a selected rule. Both only when the range actually covers the row, and
neither adds any glyph, so an unselected empty line stays empty. Chosen over synthesising a space
into the text: the source would then have a character the note does not contain, and the caret
column arithmetic would have to learn about it.

**Item 10 — `Find` means next below the screen.** `find_helpers.rs`: `find_next_below(lines,
top_line, active_index, active_on_screen)` returns the first match whose line is below the top
visible line (wrapping to the first match, flagged) with the three cases written out and tested.
`find.rs` `reveal_find_match` asks that function and, on the wrap, shows `FIND_WRAPPED_NOTICE` on
the bar. The steppers keep their own one-match-no-wrap meaning: this control is the coarse gesture.

**Item 11 — counter in the status bar.** `find.rs` lost the `#find-count` block and grew
`find_status_readout()` (counter, pending word, or the bar's own message — `None` when the bar is
closed); `mod.rs` `render_status` paints it as `#status-find-count` outside the `readouts` gate,
because it is not a document statistic. Rejected: keeping the counter in the panel and *also*
showing it below — one number in two places eventually disagrees.

**Item 1 — history identity is a path lineage; a copy starts a new one.** `git/command.rs`:
`history_file` now bounds the `--follow` chain with the newest **copy** commit (`copy_boundary`,
one extra `git log --follow --diff-filter=C -n1`), keeping the commit that created the note and
dropping everything older, which belongs to the donor. Renames (`R`) still carry the trail, so the
in-app rename, the trash move, the rescue pair and the restore all keep working — every one of them
is recorded as a rename by design (checked in `trash.rs`). Proven by
`a_copied_note_does_not_inherit_the_history_of_its_donor` (fails on the old code: it listed the
donor's two commits) and by the rename test that still finds `baseline` through `R`.

## 5. Decisions and risks

- **D1 — history identity is a path lineage, and a copy starts a new one.** `--follow` treats a
  copied file as a rename when the source still exists. That is git's own behaviour, not a bug we
  can configure away (probed, §3 1b). The fix belongs in our history query: keep the rename chain,
  end it at the copy commit. All of the app's own links (in-app rename, trash move, rescue, restore)
  are recorded as renames, so nothing the app owns is lost.
- **D2 — the copy boundary is a second cheap `git log`.** One process more per history open, on the
  Git worker thread, only when the popup asks for history. Rejected: parsing `--name-status`
  alongside `--numstat -z` in the same call (a second, delicate `-z` grammar in `parse_history`).
- **D3 — the rename conflict is read from the vault tree, not the filesystem.** The tree is the
  snapshot the lane is painted against, `by_path` is one lookup, and the rename itself will refuse
  the same collision. No per-keystroke `stat`.
- **D4 — the readable column is a layout constraint.** `max_w(px(83 * ch))` + `w_full()` makes taffy
  resolve `min(available, cap)` at layout time; the previous viewport-derived `min` is what lagged.
- **D5 — the temporary workspace's composition is fixed.** The resolver already documents that
  (`temporary_workspace` has no profile). One-line rows join that rule instead of a second default.
- **Risks.** (a) Item 1 changes what the history popup shows — a reader who copied a note and
  *wanted* the source's commits loses them; that is the requested behaviour and is documented.
  (b) Item 9 leaves table cell widths and the minimap column readout one frame behind; they are
  numeric layouts, not text wrap, and are stated in the report. (c) Item 4's Settings row mutates
  another window's Git state; it goes through the workspace's own init path so there is one writer.

## 6. Check log

| Command | Result |
|---|---|
| `git status --short` (start) | clean |
| `git log --follow ... /Users/user/Desktop/1212` probes | see §3 1c/1e |
| `cargo test -p inkvault-app --bins a_copied_note_does_not_inherit` | passed (1 test) after the `copy_boundary` cut |
| `cargo fmt --all --check` | pass |
| `cargo check --workspace --all-targets --locked` | pass |
| `cargo clippy --workspace --all-targets --all-features --locked` | pass (only the pre-existing future-incompat warning) |
| `cargo test --workspace --locked` | pass: 27 suites, 1116 tests |
| `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=954 FAIL=0`; six guards re-pinned for the new find contract, the padlock and the readable-width constraint, plus this iteration's bundled-docs guard |
| Live probe on macOS (debug bridge, scratch vault in `/tmp`) | window painted, typed, resized (900→1400→980), toggled the sidebar, opened find, renamed with a conflict, opened Settings — no panic; every sampled frame after a width change had `painted == viewport`; `readable_width` 723.76 → 636 and wrap 83 → 73 on narrowing, inside the same sample |
| `cargo deny check` | not run: `cargo-deny` is not installed on this host |
