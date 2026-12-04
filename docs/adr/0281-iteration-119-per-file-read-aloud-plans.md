# ADR-0281: every note can keep its own Read Aloud plan

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 119 (item 2)

## Context

`WorkspaceWindow` owned one `ReadAloudState` and one worker. Starting Read Aloud in a second note
called `ReadAloudState::start`, which replaced the plan, generation and buffer, so the first note's
plan disappeared. The player row was tied to the active document and the rail's speaker jumped to
whichever note was playing, so there was no way to keep two plans and choose between them. Closing a
tab also pruned a clean document, which ended its plan.

The reader asked for independent plans per open tab, at most one playing, a jump to the playing note
from the status bar, and a confirmation before a tab changes the file that owns a plan.

## Decision

**One active plan plus a per-document store of paused plans, keyed by `DocumentId`.**

- `ReadAloudState::suspend()` takes the live plan out of the active slot and returns it with its
  chunk index; the caller stops the worker. `restore()` puts it back as `Paused` with no worker queue
  and a `restored_without_player` flag, so the Play handler queues the chunk instead of sending
  `Resume` to a worker that never saw it.
- `WorkspaceWindow::suspended_read_aloud` holds those plans. A stored plan pins its document, so
  closing the tab does not prune it; a stored plan whose document is gone is dropped.
- A tab speaker marks both the active plan (accent while audible, muted while paused/preparing) and
  stored plans (muted). The status-bar speaker still routes to the *playing* note.
- `toggle_read_aloud`, `open_read_aloud_panel` and `start_read_aloud_plan` target the active
  document. Starting a plan in another note suspends the current one first; only one worker plays.
  Switching tabs restores that tab's stored plan paused; a tab with no plan leaves a background plan
  playing unless the panel is open, which is the "speak this note" surface.
- The rail opens Read Aloud for the note in front of the reader; the status speaker is the way back
  to the playing note.
- Changing the file inside the active tab when that note has a plan (active or stored) is deferred to
  a modal. Confirming drops that note's plan and then navigates; cancelling leaves both. A locked tab
  skips the guard because the lock already refuses the change.

## Consequences

- Plans survive tab switches and closed tabs; only an explicit Stop, a file change, a deleted
  document or a closed program removes them.
- At most one plan is audible. Suspending stops the worker, so no "background plan" can keep speaking
  after another plan starts.
- The worker's buffer is not preserved across suspension; a restored plan re-queues the paused chunk
  (the provider may serve it from cache). The chunk index and source position are preserved.
- The guard is navigation-level, not model-level: `navigate_active` still changes the file when called
  directly, which keeps the model usable from tests and non-UI paths.
