# InkVault iteration 120 worklog

**Started:** 2026-12-05 · **Status:** complete (report PARTIAL for the live GUI pass) · **Base:** `63cd733` (iteration 119)

> **Follow-up, 2026-12-06.** The first pass still keyed the row and the plan store by note. The
> reader then reported that opening the row made it appear in every tab and that switching tabs
> paused the audio. The implementation was reworked to key both by tab; see
> [Follow-up: per-tab plans](#follow-up-per-tab-plans-2026-12-06). The earlier plan and decisions
> below are kept as history and are superseded by ADR-0286.

## Task intake

The reader reports one concrete defect in the iteration-119 Read Aloud work and asks for the
tab-independent plan feature to be finished:

1. Closing the Read Aloud plan row with the right-hand `×` in one tab also closes it in every other
   tab. Closing the row in one tab must stop and hide **that tab's** plan only; another tab that was
   showing its plan must keep it.
2. Any other gap needed for genuinely tab-independent Read Aloud plans should be found and closed in
   this iteration.

Constraints inherited from the project:

- every cargo call goes through `scripts/cargo_toolchain.sh` / `just`; no raw cargo;
- the reader's running app and vault are read-only, so no live GUI is launched against them;
- iteration documents are in English; the reply to the reader is in Russian;
- version scheme `0.1.<iteration>`, so this tree is `0.1.120`, iteration 120;
- no automatic GitHub Actions triggers and no active Dependabot config (ADR-0284).

## Recon map

The iteration-119 plan store is in place: one active `ReadAloudState`, a
`HashMap<DocumentId, SuspendedReadAloudPlan>` of paused plans, a tab marker, a file-change modal and
document pinning through prune. The defect is in the **panel** state, not the plan store:

- `WorkspaceWindow::read_aloud_panel_open` is one window-wide `bool`.
- `close_read_aloud_panel` and `minimize_read_aloud_panel` set that bool to `false`, so the row
  disappears for every tab at once.
- `read_aloud_player_visible`, `on_toggle_read_aloud_panel`, the activity-rail highlight and
  `sync_read_aloud_to_active_document` all read the same bool.
- The close handler also calls `self.read_aloud.stop()` unconditionally, which is correct only while
  the row is guaranteed to belong to the active note.
- `read_aloud_panel_was_open` is the editor-fullscreen memory (ADR-0007); it is genuinely
  window-wide and should stay a bool.

## Plan

| # | Change | Files |
|---|---|---|
| 1 | Add a `ReadAloudPanel` state: window-wide `enabled` plus a per-document `dismissed` set, and make visibility `enabled && !dismissed(active)` | `crates/app/src/ui/window/read_aloud.rs`, `crates/app/src/ui/window/mod.rs` |
| 2 | Close/minimise only dismiss the active note; close also drops only that note's plan | `read_aloud.rs` |
| 3 | Use per-note visibility for the player row, toggle, rail highlight and the tab-switch sync; restore only a visible tab's stored plan | `read_aloud.rs` |
| 4 | Keep editor focus mode's window-wide hide/restore on the `enabled` half of the state | `mod.rs` |
| 5 | Regression tests for dismissal, re-open, blank panel and the close-one-tab case | `read_aloud.rs` |
| 6 | Version `0.1.120`, ADR, CHANGELOG, audit guard, report and memory | repo-wide |

## Decisions

- **Dismissed is per note; enabled is per window.** The row was already one surface that follows the
  note in front of the reader. Remembering "this note hid it" is the smallest state that lets one
  tab close the row without touching another, while keeping the iteration-119 behaviour where an
  open row follows the reader across tabs.
- **A tab switch restores a stored plan only when that tab's row is visible.** A dismissed tab must
  not suspend the background plan merely because the reader switched to it; opening its row is the
  gesture that brings its plan back.
- **Editor focus mode stays window-wide.** It temporarily disables the row for the whole window and
  restores it on exit; per-note dismissals survive underneath.
- **Close is tab-local.** It stops the active note's plan (and removes its stored plan) and dismisses
  that note only. A background plan in another tab is not stopped by closing a row that is not its
  own.
- **A window with no visible row disables the row.** When the last open tab dismisses it, the
  window-wide `enabled` flag is cleared so a later new tab does not resurrect a row the reader
  closed everywhere.
- **Take the compatible Wasmtime patch.** `cargo deny` named `48.0.11` as the fix for the December
  2026 batch; staying on the 48 generation is a patch update, while 49/50 would be a runtime
  migration. The old 48.0.8 ignores are removed rather than left stale (ADR-0282).

## Implementation

- Added `ReadAloudPanel` in `crates/app/src/ui/window/read_aloud.rs`: `enabled` is the window-wide
  switch, `dismissed` is the per-`DocumentId` set. `visible(active)` is true only when both agree.
- Replaced the old `read_aloud_panel_open: bool` with `read_aloud_panel: ReadAloudPanel` in
  `WorkspaceWindow`.
- `open_read_aloud_panel`, `open_read_aloud_settings` and the status-speaker reveal enable the row
  and clear that note's dismissal.
- `close_read_aloud_panel` dismisses the active note and drops only that note's plan; it no longer
  calls `self.read_aloud.stop()` for whichever plan happens to be active. `minimize_read_aloud_panel`
  dismisses only the active note and keeps its plan.
- `dismiss_read_aloud_panel` clears the window switch when no open tab would still show the row, so a
  later new tab does not resurrect a row the reader closed everywhere.
- `read_aloud_panel_visible` is the single visibility query for the player renderer, the toggle
  chord and the Activity Rail highlight. `sync_read_aloud_to_active_document` now restores or
  suspends a plan only when the destination tab's row is visible, and prunes dismissals with their
  documents.
- Editor focus mode keeps its window-wide hide/restore through `enabled()`/`set_enabled()`.
- Added five unit tests on the state: close one note, minimise one note, blank row, focus hide/restore
  and pruning.
- Bumped the tree to `0.1.120` / iteration 120 across the manifest, path dependencies, lockfiles,
  packager config and version documentation.
- `cargo deny` surfaced the December 2026 Wasmtime batch against `48.0.8`; the policy's compatible
  patch path is `48.0.11`, so `wasmtime`/`wasmtime-wasi` moved there and the now-fixed 48.0.8
  ignores left `deny.toml` (ADR-0282). Dependencies were updated through the pinned toolchain with
  network access, not by hand-editing the lockfile.

## Verification log

| Date | Command | Result | Notes |
|---|---|---|---|
| 2026-12-05 | recon (`repo_recon.py`, targeted grep) | done | base `63cd733`, clean tree |
| 2026-12-05 | `just fmt` / `just fmt-check` | passed | after the final source edits |
| 2026-12-05 | `just check-compile` | passed | before the version bump; incremental check repeated after it |
| 2026-12-05 | `scripts/project_version.py --check` | passed | `0.1.120 (release 0.1.120, iteration 120)` |
| 2026-12-05 | `scripts/i18n_catalog.py --check --coverage` | passed | 1012 message ids; no locale changed |
| 2026-12-05 | `just audit-source` | passed | `SUMMARY: PASS=1034 FAIL=0`, including `PY120A` |
| 2026-12-05 | `just test` | passed | 1452 passed, 0 failed, 2 ignored; final run after the Wasmtime update |
| 2026-12-05 | `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| 2026-12-05 | `cargo deny check` | passed | after `wasmtime`/`wasmtime-wasi` 48.0.11 and the ignore cleanup |
| 2026-12-05 | `just check-compile` | passed | final incremental run on `0.1.120` |

## Follow-up: per-tab plans (2026-12-06)

The reader's second report showed that per-note identity was still wrong:

- opening the row from the plugin rail showed it in every tab;
- switching tabs stopped the plan that was playing;
- two tabs showing the same note shared one plan, one chunk position and one highlight.

The audio pipeline is still single. The reader described the intended shape precisely: plans are
fully tab-independent; the shared pipeline just follows whichever plan is the current source, and
starting audio in another tab pauses the previous source.

### Decisions

- `ReadAloudPanel { open: HashSet<TabId>, focus_hidden: bool }`. There is no window-wide `enabled`
  switch any more. `−`/`×` remove one tab; focus mode only sets `focus_hidden`.
- `suspended_read_aloud: HashMap<TabId, SuspendedReadAloudPlan>` stores paused plans by tab.
- `read_aloud_tab: Option<TabId>` names the tab that owns `ReadAloudState` and the worker. Starting a
  plan in another tab stores the current plan under its owner first; a tab switch never does.
- `read_aloud_tab_plan`, `read_aloud_tab_index`, `read_aloud_tab_status` and
  `read_aloud_active_segment` answer about a tab. The player row, preview, counter, timeline, text
  highlight and in-chunk band all use them.
- Tab speakers are grey for any stored/paused plan and accented only for the audible owner. The
  status-bar speaker activates the owner tab before revealing the position.
- Keyboard transport acts on the active tab; OS media keys act on the audio owner.
- Close deletes one tab's plan; closing a tab calls `forget_read_aloud_tab`. `prune_read_aloud_tabs`
  replaces the old tab-switch sync and only drops unreachable state.
- Focus mode hides all rows without forgetting the open set (ADR-0007).

### Verification

| Date | Command | Result | Notes |
|---|---|---|---|
| 2026-12-06 | `just fmt` / `just fmt-check` | passed | after the per-tab edits |
| 2026-12-06 | `just check-compile` | passed | workspace compiles |
| 2026-12-06 | `just test -- read_aloud` | passed | 43 focused Read Aloud tests, including the per-tab panel, marker and position rules |
| 2026-12-06 | `just test` | passed | 1452 passed, 0 failed, 2 ignored |
| 2026-12-06 | `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| 2026-12-06 | `just audit-source` | passed | `SUMMARY: PASS=1034 FAIL=0`, `PY120A` proves the per-tab shape |
| 2026-12-06 | `cargo deny check` | passed | Wasmtime 48.0.11; no 48-line ignores left |
| 2026-12-06 | version / i18n checks | passed | `0.1.120`, 1012 message ids |

### Remaining limitation

The live GUI pass is still not run against the reader's running app and vault. The report lists the
manual steps: open the row in one tab, start audio in another, switch tabs without a pause, verify
independent chunk counters/highlights, close/minimise one tab, use the status speaker and close the
audible tab.


## Follow-up: tab state glyphs are click-through (2026-12-06)

The reader reported that the speaker and padlock inside a horizontal tab were inert to the mouse:
the area looked like the tab, but a left click did nothing. The cause was structural: `select`
carried the activation click, while the two glyphs were painted as its siblings.

- Moved the speaker and padlock into the `select` container as its trailing non-shrinking children,
  after the flexible label. The close button remains a separate trailing control.
- The visible order is unchanged (`[name] [speaker] [padlock] [×]`), but the first three share the
  label's hit target: left click activates, right click opens the tab menu, double click toggles the
  lock, and the drag candidate starts from the same press.
- The vertical tab list already bound activation on the whole row, so it needed no change.
- Added the tab-hit-target assertions to `PY120A`; the guard count stays 1034.
- Decision: ADR-0287.

Verification after the change: `just test` 1452 passed / 0 failed / 2 ignored, `just clippy`,
`just fmt-check`, `just audit-source` PASS=1034 / FAIL=0.
