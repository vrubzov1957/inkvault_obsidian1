# Iteration 120 report: Read Aloud plans and rows belong to tabs

**Project:** InkVault · **Date:** 2026-12-06 · **Working document:**
`docs/working/inkvault-iteration-120-worklog.md`

## Status

**PARTIAL**

The reported defect is fixed: opening the Read Aloud row in one tab no longer shows it in every tab,
switching tabs no longer pauses playback, and each tab keeps its own plan, chunk position, player row
and text highlight. The only cross-tab interaction is intentional: starting audio in another tab
pauses the plan that was audible before.

The iteration is **PARTIAL** for one honest reason: the live window pass was not run against the
reader's running app and vault, which are treated as read-only. The manual steps are listed below;
all automated gates are green.

## What was done

1. **The row is opened per tab — done.** `ReadAloudPanel` is now
   `{ open: HashSet<TabId>, focus_hidden: bool }`. Opening the row adds only the active tab; `−` and
   `×` remove only that tab. There is no window-wide `enabled` switch. Evidence: `ReadAloudPanel`,
   `dismiss_read_aloud_panel`, `read_aloud_panel_visible`; tests
   `opening_the_read_aloud_row_is_per_tab`, `closing_the_read_aloud_row_dismisses_only_its_own_tab`,
   `an_empty_window_has_no_read_aloud_row`.
2. **Plans are stored per tab — done.** `suspended_read_aloud` is
   `HashMap<TabId, SuspendedReadAloudPlan>`, and `read_aloud_tab: Option<TabId>` names the tab that
   owns the shared player. Two tabs showing the same note therefore keep two plans and two chunk
   positions. Evidence: `start_read_aloud_plan`, `suspend_active_read_aloud`,
   `restore_suspended_read_aloud`, the `read_aloud_tab` field; ADR-0286.
3. **Switching tabs no longer pauses or restores a plan — done.** The old
   `sync_read_aloud_to_active_document` pass is gone. `prune_read_aloud_tabs` only drops state whose
   tab or document the vault has closed; it never promotes, restores or suspends on a tab change.
   `navigate_to_file_now`, `activate_tab_flow` and `navigate_history_now` call only that pruner.
   Evidence: `prune_read_aloud_tabs`; ADR-0286.
4. **Starting audio elsewhere is the only connection — done.** `toggle_read_aloud_for_tab` stores the
   current plan under its owner tab before restoring or starting another tab's plan. The previous
   plan pauses at its chunk and stays resumable; no plan is stopped. Evidence:
   `toggle_read_aloud_for_tab`, `start_read_aloud_plan`; ADR-0286.
5. **The row shows its own tab's plan and position — done.**
   `render_read_aloud_player` derives `row_plan`, `row_index` and `row_status` from the active tab
   (live, stored or blank) and never reads `read_aloud.plan`, `read_aloud.index` or
   `read_aloud.status` directly. The preview, counter, timeline and buffer marks follow the same
   values. Evidence: `render_read_aloud_player`, `read_aloud_tab_plan`, `read_aloud_tab_index`,
   `read_aloud_tab_status`; test `a_stored_plan_reports_a_paused_blank_row_position`.
6. **The text highlight and spoken band are per tab — done.** `read_aloud_highlights` and
   `read_aloud_active_segment` use the active tab's plan and index. The in-chunk band is painted only
   when that tab owns the audible player and is cleared when the reader moves to a tab that merely
   stores a plan. Evidence: `read_aloud_highlights`, `read_aloud_active_segment`,
   `estimate_read_aloud_offset`, `prune_read_aloud_tabs`.
7. **Tab speakers use the same per-tab facts — done.** The tab strip and vertical tab list ask
   `read_aloud_tab_marker(tab_id)`: grey for any tab with a stored or paused plan, accent only for
   the owner while sound is playing, nothing for a tab with no plan. The status-bar speaker opens the
   row of the tab that owns the audible plan, even when another tab is in front. Evidence:
   `read_aloud_tab_marker`, `follow_read_aloud_position`, `reveal_spoken_document`; test
   `the_tab_speaker_marks_stored_plans_grey_and_only_the_audible_one_accented`.
8. **Close, minimise and tab close are per tab — done.** `×` drops only that tab's plan and stops the
   shared player only if that tab owns it. `−` removes only that tab's row. Closing a tab calls
   `forget_read_aloud_tab`, which removes its row, stored plan and, if needed, the shared player.
   Evidence: `close_read_aloud_panel`, `minimize_read_aloud_panel`, `drop_read_aloud_for_tab`,
   `forget_read_aloud_tab`.
9. **Keyboard and OS media transport target the right plan — done.** Keyboard transport and the
   on-screen row act on the active tab; OS media keys act on the tab that owns the audible plan, so
   they still work after the reader switches tabs. Evidence: `toggle_read_aloud_live`,
   `move_read_aloud_live`, `drain_media_session_events`.
10. **Focus mode still hides every row without forgetting them — done.**
    `sync_editor_focus_mode_panels` sets `focus_hidden`; it never removes a tab from the open set and
    never stops a plan. Evidence: test
    `focus_mode_hides_the_rows_without_forgetting_which_tabs_had_them`; ADR-0007.
11. **The tree is `0.1.120` / iteration 120 — done.** The manifest, path dependencies, lockfiles,
    packager configuration and version documentation agree; `project_version.py --check` passes.
12. **The tab state glyphs are part of the tab click target — done.** The horizontal tab's speaker
    and padlock were siblings of `select`, so the strip between the name and the close button looked
    clickable but did nothing. They are now trailing children of the label's `select`: a left click
    activates the tab, right-click opens its menu, and double-click still toggles the lock. The
    visible order remains `[name] [speaker] [padlock] [×]`. Evidence: `render_tabbar`; ADR-0287.
13. **The Wasmtime line takes its security patch release — done.** `cargo deny` found the December
    2026 component/Cranelift/RustSec batch against `wasmtime 48.0.8` and named `48.0.11` as the fix.
    Both `wasmtime` and `wasmtime-wasi` move to `48.0.11` (same runtime generation), the previously
    accepted ignores for 48.0.8 are removed, and `cargo deny check` is green again. Evidence:
    `Cargo.toml`, `Cargo.lock`, `deny.toml`; ADR-0282.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/read_aloud.rs` | modified | Per-tab `ReadAloudPanel`, per-tab plan store, tab-aware row/status/index/highlight, tab-aware transport and tests |
| `crates/app/src/ui/window/mod.rs` | modified | `TabId`-keyed plan store and owner field, focus-mode hide flag, prune instead of sync, per-tab tab icons, owner-tab reveal, media keys follow the audible tab |
| `crates/app/src/ui/window/lifecycle_helpers.rs`, `iteration27_rename_tests.rs` | modified | Removed the retired window-switch transition helper and its test |
| `scripts/source-audit.sh` | modified | Guard `PY120A` now proves per-tab plans/rows; older tab-speaker, focus-mode, follow and clock guards follow the new shape |
| `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/search-index/Cargo.toml` | modified | Version `0.1.120`, iteration 120; Wasmtime 48.0.11 security patch |
| `deny.toml` | modified | Removed the 48.0.8 advisory ignores now fixed by the patch release |
| `packager.json`, `plugins/markdown-cleanup/Cargo.lock` | modified | Version follow-up |
| `Justfile`, `crates/app/build.rs`, `crates/app/src/version.rs`, `scripts/project_version.py`, `scripts/packager_config.py` | modified | Version documentation follows the tree |
| `docs/adr/0286-iteration-120-read-aloud-plans-and-rows-belong-to-tabs.md` | new | Per-tab plan/row decision |
| `docs/adr/0287-iteration-120-tab-state-glyphs-are-decoration.md` | new | Tab state glyphs are inside the label click target |
| `docs/adr/0285-iteration-120-the-read-aloud-row-is-dismissed-per-note.md`, `docs/adr/README.md` | modified | ADR-0285 marked superseded; ADR-0286 indexed |
| `CHANGELOG.md` | modified | User-visible entry for iteration 120 |
| `docs/working/inkvault-iteration-120-worklog.md` | new | Iteration memory |

## Key decisions

- **The tab is the identity of a Read Aloud session.** Plans, rows, chunk positions and highlights
  are keyed by `TabId`, so two tabs showing the same note are independent. ADR-0286.
- **One shared audio pipeline, one owner tab.** `read_aloud_tab` names the plan that owns playback and
  synthesis; `suspended_read_aloud` holds the rest. Starting audio elsewhere stores the current plan
  and takes the pipeline; switching tabs does neither. ADR-0286.
- **A tab switch is not a transport action.** The old sync was removed, not merely gated. Only a
  closed tab or a pruned document changes the plan store outside an explicit transport gesture.
- **The row renders the tab, not the player.** `render_read_aloud_player` uses `row_plan` /
  `row_index` / `row_status`; it no longer borrows the live player's plan, index or status.
- **Tab speakers are per-tab facts.** Grey marks any tab with a resumable plan; accent marks only the
  plan that is audible; a tab without a plan says nothing. The status speaker is the route back to
  the audible tab.
- **A tab's state glyph is decoration, not a control.** It belongs to the label's click target so the
  whole middle of the tab activates and opens the menu; only the close button is a separate control.
  ADR-0287.
- **Editor focus mode is presentation only.** It sets `focus_hidden` and restores the same open set.
  ADR-0007 remains unchanged.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just fmt-check` | passed | after the final edits |
| `just test` | passed | 1452 passed, 0 failed, 2 ignored |
| `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| `just audit-source` | passed | `SUMMARY: PASS=1034 FAIL=0` |
| `just check-compile` | passed | workspace compiles |
| `scripts/project_version.py --check` | passed | `0.1.120 (release 0.1.120, iteration 120)` |
| `scripts/i18n_catalog.py --check --coverage` | passed | 1012 message ids; no locale string changed |
| `cargo deny check` | passed | Wasmtime 48.0.11; no advisory ignores left for the 48 line |

## Commands

Build check:

```bash
just check-compile
```

Automated tests:

```bash
just test
just clippy
just audit-source
bash scripts/run-python.sh scripts/project_version.py --check
```

Manual GUI check on an unlocked session, with the reader's app and vault untouched by this
iteration:

1. Open two tabs (they may show the same note). Click the plugin rail's Read Aloud button in tab A.
   Expected: only tab A shows the row; tab B shows none.
2. Start playback in tab A, then click the rail in tab B and press Play. Expected: tab A's audio
   pauses and its tab speaker turns grey; tab B plays and its speaker turns accent. Tab A keeps its
   chunk position.
3. Switch between the tabs while B plays. Expected: audio keeps playing without a pause, and each
   tab's row shows its own chunk counter and preview.
4. In tab A, seek/next to a different chunk while B plays. Expected: only A's stored counter moves;
   B's audio is unaffected.
5. Switch to tab A and press Play. Expected: A starts from its own chunk, B pauses at its chunk and
   keeps a grey speaker.
6. In tab B press `×`. Expected: B's row and plan disappear; A keeps playing and keeps its row.
7. Reopen B's row from the rail and press `−`, switch away and back. Expected: B's row stays hidden
   until reopened; its plan is still stored.
8. Click the status-bar speaker while tab A is in front. Expected: the tab that owns the audible
   plan comes to the front with its row open.
9. Close the audible tab. Expected: audio stops, the closed tab leaves no row or plan, and the other
   tab's stored plan remains resumable.
10. Enter editor focus mode and leave it. Expected: every row disappears in focus mode and exactly
    the previously open rows come back.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Live GUI pass | The reader's running app and vault are read-only for this iteration; no second GUI was launched against them | Manual steps above |
| Signed macOS package | No Developer ID certificate or notarization secrets are configured in this temporary repository | ADR-0284; iteration-119 report |
| Release publication | The task asked for the code fix, not a release; the tree is stamped `0.1.120` for the next release dispatch | `.github/workflows/release.yml` stays manual-only |

## Notes for the next iteration

- Run the manual GUI steps above on the reader's unlocked session and record the result in the next
  report.
- If the reader wants `0.1.120` published, dispatch the manual release workflow; the version and
  CHANGELOG section are already in place.
- Plans remain in-memory only. A tab switch preserves them; closing the window still loses them.
- Only one plan synthesizes and plays at a time. A stored plan keeps its immutable plan and chunk but
  has no worker queue until it becomes the owner again.
- The render-to-file queue is window-wide by design; it is not a playback plan.
