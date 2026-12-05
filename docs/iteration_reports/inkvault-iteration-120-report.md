# Iteration 120 report: a Read Aloud row that closes per tab

**Project:** InkVault · **Date:** 2026-12-05 · **Working document:**
`docs/working/inkvault-iteration-120-worklog.md`

## Status

**PARTIAL**

The reported defect is fixed and the tab-independent plan behaviour is completed: closing the Read
Aloud row with `×` or `−` now dismisses only the note in front of the reader, while every other tab
keeps its row and plan. A tab whose row is closed no longer restores or pauses a plan when the reader
switches to it. The state machine is covered by unit tests.

The iteration is **PARTIAL** for one honest reason: the live window pass was not run against the
reader's running app and vault, which are treated as read-only. The manual steps are listed below;
all automated gates are green.

## What was done

1. **Closing the row in one tab no longer closes it in the others — done.** The window-wide
   `read_aloud_panel_open: bool` was replaced by `ReadAloudPanel { enabled, dismissed }` in
   `crates/app/src/ui/window/read_aloud.rs`. `enabled` is the window's "the reader wants a row"
   switch; `dismissed` is a `HashSet<DocumentId>` of notes that hid the row. `×` and `−` dismiss only
   the active note, and `read_aloud_panel_visible` is the single visibility query used by the player
   renderer, the toggle chord and the Activity Rail. Evidence: `ReadAloudPanel`, `dismiss_read_aloud_panel`,
   `read_aloud_panel_visible`, `read_aloud_player_visible`; tests
   `closing_the_read_aloud_row_dismisses_only_its_own_note`,
   `minimising_the_read_aloud_row_dismisses_only_its_own_note`.
2. **`×` stops only the closed tab's plan — done.** `close_read_aloud_panel` now calls
   `drop_read_aloud_for_document` for the active note instead of stopping whichever plan is active in
   the background. The closed note's active or stored plan is removed; another tab's plan is left
   alone. Evidence: `close_read_aloud_panel` and `drop_read_aloud_for_document`; ADR-0285.
3. **A hidden row no longer pauses another tab's audio — done.**
   `sync_read_aloud_to_active_document` restores a stored plan, or releases the background plan, only
   when the destination tab is showing its row. A dismissed tab is inert on switch; opening its row
   or pressing Play is what makes its plan active again. Evidence: the visibility guard in the sync
   and `dismiss_read_aloud_panel`; ADR-0285.
4. **The window switch is cleared when no tab shows the row — done.** After a dismissal the code
   checks every open tab; when none would paint the row, `enabled` is cleared so a later new tab does
   not resurrect a row the reader closed everywhere. Evidence: `dismiss_read_aloud_panel`; test
   `an_empty_read_aloud_row_closes_the_window_switch`.
5. **Editor focus mode keeps its window-wide behaviour — done.** Focus mode clears and restores
   `ReadAloudPanel::enabled`, not the per-note dismissals, so a tab closed before focus stays closed
   after it. Evidence: `sync_editor_focus_mode_panels` and the field comments in
   `crates/app/src/ui/window/mod.rs`; test `focus_mode_hides_the_row_without_forgetting_note_dismissals`.
6. **Dismissals are pruned with their documents — done.** `sync_read_aloud_to_active_document` drops
   entries whose document the vault pruned, as it already did for suspended plans. Evidence:
   `ReadAloudPanel::retain_documents`; test `pruned_documents_lose_their_dismissal`.
7. **The tree is `0.1.120` / iteration 120 — done.** The manifest, path dependencies, lockfiles,
   packager configuration and version documentation agree; `project_version.py --check` passes.
8. **The Wasmtime line takes its security patch release — done.** `cargo deny` found the December 2026
   component/Cranelift/RustSec batch against `wasmtime 48.0.8` and named `48.0.11` as the fix. Both
   `wasmtime` and `wasmtime-wasi` move to `48.0.11` (same runtime generation), the previously accepted
   ignores for 48.0.8 are removed, and `cargo deny check` is green again. Evidence: `Cargo.toml`,
   `Cargo.lock`, `deny.toml`; ADR-0282.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/read_aloud.rs` | modified | `ReadAloudPanel` state, per-note close/minimise, visibility query, sync gating, five tests |
| `crates/app/src/ui/window/mod.rs` | modified | Owns `ReadAloudPanel`; focus mode reads and restores the window-wide switch |
| `scripts/source-audit.sh` | modified | Guard `PY120A` for per-note dismissal; two older guards accept the new visibility query and delegated clock reset |
| `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/search-index/Cargo.toml` | modified | Version `0.1.120`, iteration 120; Wasmtime 48.0.11 security patch |
| `deny.toml` | modified | Removed the 48.0.8 advisory ignores now fixed by the patch release |
| `packager.json`, `plugins/markdown-cleanup/Cargo.lock` | modified | Version follow-up |
| `Justfile`, `crates/app/build.rs`, `crates/app/src/version.rs`, `scripts/project_version.py`, `scripts/packager_config.py` | modified | Version documentation follows the tree |
| `docs/adr/0285-iteration-120-the-read-aloud-row-is-dismissed-per-note.md`, `docs/adr/README.md` | new/modified | Decision record and index |
| `CHANGELOG.md` | modified | User-visible entry for iteration 120 |
| `docs/working/inkvault-iteration-120-worklog.md` | new | Iteration memory |

## Key decisions

- The row's visibility is **window-wide switch plus per-note dismissal**, not a per-note boolean:
  the row was already one surface that follows the reader, so "this note closed it" is the smallest
  state that leaves every other tab untouched. ADR-0285.
- A tab switch restores a stored plan only when the destination row is visible. Otherwise a hidden
  tab would keep pausing the background plan merely because the reader switched to it. ADR-0285.
- `×` is tab-local because it names the note whose plan it removes; it must not stop a background
  plan that belongs to another note. ADR-0285.
- Editor focus mode stays window-wide: it hides the whole row and restores the switch, while
  per-note dismissals survive underneath. ADR-0007 is unchanged.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just fmt-check` | passed | after the final edits |
| `just check-compile` | passed | workspace compiled before the version bump |
| `just test` | passed | 1452 passed, 0 failed, 2 ignored |
| `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| `just audit-source` | passed | `SUMMARY: PASS=1034 FAIL=0` |
| `scripts/project_version.py --check` | passed | `0.1.120 (release 0.1.120, iteration 120)` |
| `scripts/i18n_catalog.py --check --coverage` | passed | no locale string changed; 1012 message ids still covered |
| `cargo deny check` | passed | the dependency policy is unchanged by this iteration |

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

1. Open two notes that each have a Read Aloud plan and show the row in both tabs.
2. In tab A press `×`. Expected: tab A's plan stops and its row disappears; tab B still shows its
   row and plan.
3. Switch to tab B. Expected: the row is still there and B's plan is restored paused; A no longer
   pauses B just by being active.
4. In tab B press `−`, switch away and back. Expected: B's row stays hidden until the rail, the
   status speaker or `Cmd+Alt+P` opens it again; the plan is still stored and reachable.
5. Close the row in every tab, then open a new tab. Expected: no Read Aloud row appears until the
   reader opens it.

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
- The per-note dismissal is keyed by `DocumentId`, matching the plan store. Two tabs showing the
  same note share both the plan and the row state by design.
