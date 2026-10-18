# ADR-0114 — Iteration 82 fifth: the Read Aloud player is composition, not an overlay

**Status:** accepted

**Supersedes:** the floating, file-independent Read Aloud card and its `read-aloud-launch-*`
controls, which this ADR replaces rather than extends.

---

## Context

The reader:

> "плеер — плавающая карточка, не привязанная к файлу; должен быть строкой композиции над строкой
> состояния, как панель поиска, но только шириной редактора; крестик — стоп и убрать, горизонтальная
> линия — свернуть, не останавливая"

A floating card had to be positioned, clipped and kept out of the way by hand, and it said nothing
about which note was speaking.

## Decision

**D1 — the player is a row in the editor column.** Forty points tall, full editor width, `BG_TAB`
ground, top border, sitting **above** the find panel and flush with it. It is laid out like the find
panel, not painted over the editor: it pushes the note instead of covering it, and it needs no
position to survive.

**D2 — it blocks the editor's pointer, like every other row of chrome.** The row is `.occlude()`ed
and stops left-press propagation: a press on it must not reach the editor and drop the keyboard. That
is the same contract the find panel states, now in the code that owns the row.

**D3 — one transport control carries start, stop, resume and retry.** The primary button means
"carry on from here": an idle or finished session starts, a playing one pauses, a paused one resumes,
a failed chunk retries. Minimise (`read-aloud-player-minimize`) keeps playing and collapses the row;
close (`read-aloud-player-close`) stops and removes it.

**D4 — the row says which note it is reading.** The name is read from the play plan, never from the
active document, because those are exactly the two that can disagree; it is painted in the warning
colour when the note is not the one in front of the reader. The status-bar speaker reveals the same
file and shows the player there.

**D5 — the controls are the row's own ids.** `read-aloud-player-primary` / `-provider` / `-render` /
`-to-file` / `-settings` / `-minimize` / `-close` / `-follow` and the timeline buckets
`read-aloud-player-bucket`; the audit pins these and the start/toggle branch, because two separate
start and stop ids no longer exist and a guard that named one id twice would be vacuous.
