# ADR-0138: Iteration 87 ninth — a start behind a pause is a stray: killed, not adopted

- Status: Accepted
- Date: 2026-10-20

## Context

The reader: after a router restart, a Read Aloud session they had **paused** sometimes started
playing by itself, five to ten minutes after connectivity returned — while the player still said
Paused.

Measured (`read_aloud.rs:624`, iteration 87 §0.9): the worker's own gates are sound —
`start_prepared` refuses while paused, `poll_playback` returns early, `launch_synthesis` freezes
admission. The hole was in the **app's adoption**: `ReadAloudState::started` answered any
same-generation `Started` by setting `audible = true` and deliberately leaving the status at
`Paused`. Any path that produces a start behind a pause — a resume that raced a stop, a worker reset
that clears the paused flag, a platform player that outlives its kill — therefore played audio while
the UI said Paused, which is the reader's "it starts playing a plan nobody asked to resume".

## Decision

**A `Started` that arrives while the app is paused is a stray. The state refuses to adopt it, and the
caller re-asserts the pause so the stray playback is actually killed.**

- **The refusal covers any chunk of the generation.** `started` returns
  `StartedDecision::StrayWhilePaused` for *every* same-generation start behind a pause, whatever
  segment it claims — audio the reader never asked for is stray wherever in the plan it is. Stale
  generations stay `Ignored`: killing on a stale generation could reach into a session the reader
  has since started.
- **Re-asserting the pause is the kill.** The pause was already delivered once, so the worker's
  paused flag lost a race somewhere; `pause_worker` is the one place that both kills a live player
  and re-arms the flag — recording where the stray had got to, so a later resume rebuilds from
  there instead of from the top.
- **The UI keeps saying Paused throughout.** `audible` stays false; nothing anchors the in-chunk
  clock to the stray; the refusal never arms a silent resume — the next resume is the reader's, and
  it goes through `Preparing` because nothing is audible yet.
- **A real resume is unaffected.** It re-queues the chunk itself, and its `Started` arrives after
  the status has long since left `Paused` — so the adoption rule and the resume rule cannot collide.
