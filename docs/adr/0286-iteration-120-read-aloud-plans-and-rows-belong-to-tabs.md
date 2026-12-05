# ADR-0286: iteration 120 — Read Aloud plans and rows belong to tabs

**Status:** accepted · **Date:** 2026-12-06 · **Supersedes:** ADR-0285

## Context

ADR-0285 made the Read Aloud row's dismissal per note (`DocumentId`), but the plan store and the
player wiring were still document-keyed. That left two defects in the reader's report:

- Opening the row from the plugin rail showed it in every tab, because visibility was a window-wide
  `enabled` flag plus a per-note dismissal rather than a fact about the tab that opened it.
- Switching tabs called `sync_read_aloud_to_active_document`, which suspended the shared player and
  restored the destination note's stored plan. The visible effect was that changing tabs stopped the
  audio and moved the spoken chunk, even when the reader only wanted to look at another note.
- Two tabs showing the same note shared one plan, one chunk position and one highlight, because both
  were keyed by the same `DocumentId`.

The reader wants the plans fully independent per tab: each tab keeps its own plan, its own chunk
position in the player row, and its own text highlight. There is still one audio pipeline and therefore
one plan audible at a time; the only connection between tabs is that starting audio in one tab pauses
the plan that was audible before.

## Decision

**The tab is the identity of a Read Aloud session.**

1. `ReadAloudPanel { open: HashSet<TabId>, focus_hidden: bool }` decides visibility. Opening the row
   adds one tab; `−`/`×` remove one tab. There is no window-wide "enabled" switch. Editor focus mode
   sets `focus_hidden` and restores exactly the set of rows that was open before.
2. `suspended_read_aloud: HashMap<TabId, SuspendedReadAloudPlan>` stores every plan that does not own
   the shared player. The value keeps the immutable plan and the chunk index.
3. `read_aloud_tab: Option<TabId>` names the tab that owns the shared `ReadAloudState` and worker.
   Starting a plan in another tab stores the current plan under its owner first; that is the only
   interaction between tab plans. A tab switch never calls this path.
4. A tab's row derives plan, chunk index, transport status and preview from that tab: the live state
   when it owns the player, otherwise its stored entry, otherwise a blank `Idle` row. The player
   renderer no longer reads `read_aloud.plan`, `read_aloud.index` or `read_aloud.status` directly.
5. The source highlight and the in-chunk band use the active tab's plan and index. The audible band
   is only painted when that tab also owns the player; a stored plan highlights its own chunk without
   borrowing the live clock.
6. Tab speakers are fact per tab: grey for a stored plan or a paused/preparing owner, accent only for
   the owner while sound is actually playing. The status-bar speaker opens the row of the tab that
   owns the audible plan, even when another tab is in front.
7. `×` removes one tab's plan and stops the shared player only if that tab owns it. `−` removes only
   the row. Closing a tab forgets its row and plan. The file-change guard still protects navigation
   within a tab, because a tab that replaces its note cannot keep that note's plan.
8. Keyboard transport acts on the active tab; OS media keys act on the tab that owns the audible
   plan, because they are the system's controls for the sound that is playing now.

## Consequences

- Opening the row in one tab no longer shows it in another; closing it no longer closes another.
- Switching tabs no longer pauses, restores or repositions any plan. Audio continues from the tab that
  started it while the reader browses elsewhere.
- The same note open in two tabs has two independent plans, chunk positions and highlights.
- Starting playback in a second tab pauses the first plan at its chunk and keeps it resumable. There
  is still exactly one audible pipeline, so the two plans cannot speak over each other.
- Storage remains in memory only; plans are still lost when the window closes.
- ADR-0285's per-note `enabled`/`dismissed` pair is retired. Its reported defect remains fixed, but by
  tab identity rather than by note identity.
