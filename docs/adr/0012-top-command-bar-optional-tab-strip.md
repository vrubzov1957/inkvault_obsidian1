# ADR 0012 — Top command bar with optional navigation-flow tab strip

- **Status:** Accepted
- **Date:** 2026-09-07
- **Decision owners:** InkVault maintainers
- **Clarifies:** ADR-0002 and handbook tab/chrome presentation rules

## Context

ADR-0002 deliberately models tabs as navigation flows with per-flow history, but it did not require that the tab strip always be visible. Iteration 23 also introduced a virtual filename title, leaving a second filename/breadcrumb label in the editor toolbar and placing Back/Forward/Git/focus controls below the window chrome. That hierarchy made the title feel duplicated and separated document controls from the top-level window command area.

The requested interaction keeps navigation-flow state but treats the tab strip as optional presentation. The virtual filename title is the document name surface, and the window-level commands belong in the topmost command bar.

## Decision

- Keep ADR-0002's internal navigation-flow/tab model, per-flow Back/Forward history, durable close rules and session compatibility.
- Add a persisted `show_tabs` presentation setting, default off. Hiding the strip does not destroy flows or change navigation identity.
- When enabled, the tab strip renders directly below the top command bar.
- Back/Forward, Git navigation, scroll-to-top, reading mode, document menu and editor-focus/fullscreen controls live in the topmost command bar. The redundant filename/breadcrumb toolbar is removed.
- The virtual filename title remains outside Markdown source, but renders as part of the first virtual editor row so it shares the editor's horizontal column and scroll lifecycle.
- File-tree visibility owns the whole left workspace sidebar (activity/plugin rail plus tree). Normal vaults use the persisted/default-visible preference; the managed Temporary-files workspace starts with the sidebar hidden without overwriting the normal-vault preference.

## Consequences

The product can present a Simplenote-like single document surface by default while retaining multi-flow navigation for users who enable tabs. There is no second navigation model and no migration of open documents merely because the strip is hidden.

## Validation

- Settings schema defaults `show_tabs` to false.
- The root workspace renders the tab bar only when enabled and renders the activity rail/tree from the same sidebar visibility condition.
- The document title is materialized only in virtual row zero and therefore participates in `ListState` scroll/remeasure behavior.
- The top command bar owns document controls and the old editor toolbar/title path is absent.
