# ADR-0133: Iteration 87 fourth — vertical tabs are a mode of the right pane, not a second strip

- Status: Accepted
- Date: 2026-10-20

## Context

The reader asked for the open tabs to be listable **vertically in the right pane** — the same tabs,
the same order, with the same close, lock, colour, drag-reorder and context menu — plus a name
filter, a mode icon beside the outline's, and a Settings entry to turn the whole thing off.

The trap in the request is the word "duplicate": two views of one model, not two models kept in sync.
Every "kept in sync" design in this codebase has eventually drifted, because each synchronisation
point is a second writer.

## Decision

**One model, two views.** `self.vault.tabs` is the only store of the open tabs; the vertical list's
rows call the same operations the horizontal strip's rows call (`activate_tab_flow`,
`request_close_tab`, `toggle_tab_lock`, the drag pair, `tab_insertion_before`,
`ContextMenuTarget::Tab`, `tab_ground`). Nothing in the list keeps tab state of its own except the
name filter. A change made in either view is a change to the model, so it *is* the change in the
other — there is no synchronisation to get wrong.

- **The mode is a `RightPaneMode`, gated by one predicate.** `RightPaneMode::Tabs` sits in `ALL`
  beside `Outline`, and `RightPaneMode::enabled(vertical_tabs)` is the only place that decides
  whether the mode exists: the pane's switcher draws only the modes it admits, and
  `AppSettings::normalize` moves a stored `tabs` back to `outline` when the feature is off. Repairing
  in `normalize` rather than at the switcher matters because the mode is *persisted* — a value on
  disk has to mean the same thing on the next launch.
- **The list stands on the strip's ground** (`BG_TAB`), because ADR-0131's contract is stated about
  the strip.
- **The label is extracted, not copied** (`tab_display_label`): the strip's inline name chain becomes
  one function both views call, and the list's filter narrows by exactly the name its rows show.
- **Off removes the mode, not the tabs.** The setting hides the vertical list and returns the pane to
  the outline; the horizontal strip and the model are untouched. The Settings description says where
  the mode lives (the icon at the bottom of the right pane), and the ordinary tabs row is renamed
  **Horizontal tabs** so the two names answer each other.
- **A filtered-out list says so about the filter** — "No tab matches the filter", not "No open tabs":
  the shell has tabs; only the filter has none.
