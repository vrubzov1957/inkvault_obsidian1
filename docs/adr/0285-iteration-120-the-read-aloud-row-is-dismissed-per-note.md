# ADR-0285: iteration 120 — the Read Aloud row is dismissed per note

**Status:** superseded by ADR-0286 · **Date:** 2026-12-05

> ADR-0286 replaces the per-note `enabled`/`dismissed` state with per-tab rows and per-tab plans.
> This record is kept for the reasoning that led to it; its stated behaviour is no longer current.

## Context

Iteration 119 gave every note its own Read Aloud plan, but left the player row's visibility in one
window-wide `bool` (`read_aloud_panel_open`). Closing the row with `×`, or minimising it with `−`,
cleared that bool, so the row disappeared from every tab at once even though the plans of the other
tabs still existed. Because the same bool also told the tab-switch sync whether to restore a stored
plan or release the background one, a closed row could additionally pause the plan of a note the
reader was not looking at.

The reader's report is exactly that behaviour: closing the plan row in one tab must not close it in
the others.

## Decision

**Two pieces of state: a window-wide `enabled` flag and a per-document `dismissed` set.**

`ReadAloudPanel` in `crates/app/src/ui/window/read_aloud.rs` owns both. The row is visible for the
note in front of the reader when `enabled` is true **and** that note is not dismissed.

- `×` (close) dismisses the active note and drops only that note's plan (active or stored). It no
  longer touches another tab's plan.
- `−` (minimise) dismisses the active note and keeps its plan, exactly as before, but only for that
  note.
- Opening the row from the activity rail, the settings gear, or the status speaker clears that
  note's dismissal and enables the window row.
- The player renderer, the toggle chord, the rail highlight and the tab-switch sync all ask
  `read_aloud_panel_visible()` for the active note.
- A tab switch restores the destination note's stored plan, or releases the background plan, only
  when the destination row is visible. A dismissed tab cannot pause another tab's audio just by
  being activated.
- When the last open tab dismisses the row, `enabled` is cleared so a later new tab does not
  resurrect a row the reader closed everywhere.
- Editor focus mode still hides and restores the whole window through `enabled`; per-note
  dismissals survive underneath (ADR-0007).
- Dismissals are pruned when their document is pruned, the same way suspended plans are.

This amends ADR-0281's statement that switching tabs always restores that tab's stored plan: it now
restores it only when that tab is showing its row. The plan store, the file-change guard, the tab
speaker and the document pinning are unchanged.

## Consequences

- Closing the row in one tab leaves every other tab's row and plan intact; this is the reported
  defect and its regression test.
- Switching to a tab whose row is closed no longer stops the plan that was playing in the background.
  Opening that tab's row is the gesture that makes its plan active again.
- The row still follows the reader across tabs while at least one tab shows it, which preserves the
  iteration-119 behaviour the reader is used to.
- The state is view-only: no plan is persisted, and closing the programme still loses plans.
