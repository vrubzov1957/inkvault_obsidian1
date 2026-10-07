# ADR-0063 — Iteration 59: going to the spoken note reuses a tab, the status speaker is the live session, and follow centres and yields to the reader

**Status:** accepted

**Supersedes:** two rules in ADR-0060 and one rule in ADR-0061.

ADR-0060 decided that the status-bar speaker

> "is built only when the answer is true and is inserted into the status strip **before** the readouts
> gate, so it sits immediately left of `Saved` and does not depend on the `show_status_bar` preference.
> No audio → no glyph."

and that the click

> "navigates there in the **current tab** when it is not already the active document, scrolls the spoken
> chunk into view (`ensure_current_read_aloud_visible`), places the caret at the current segment's source
> start, focuses the editor and notifies."

ADR-0061 decided that

> "Both speaker glyphs are painted with `ICON_MUTED` — the same token the read-only lock and the rest of
> the bar's chrome use."

Both presence rules and the current-tab navigation are replaced below; ADR-0061's rule is replaced **for
the status-bar glyph only** — the breadcrumb speaker keeps `ICON_MUTED`, which is the half of that rule
this record leaves standing. Everything else in ADR-0060 and ADR-0061 stands, as does every rule in
ADR-0059 and ADR-0062.

**Restores:** one rule in ADR-0031, which the implementation had drifted away from:

> "Follow active file has a dedicated toolbar button beside sort. Enabling expands ancestors when needed
> and **centers the active file**; disabling only turns the behavior off and reports that state."

The centring was in the accepted rule and absent from the code (`pending_sidebar_reveal_center = false`).
This record does not supersede ADR-0031; it puts the code back under it and adds the guard that was
missing.

## Context

Four requests arrived after iteration 58.

1. **Pressing "To file" in the Read Aloud panel destroyed a tab.** The control went to the spoken file
   with `NavigationDisposition::CurrentTab` unconditionally, so a file already open in another tab was
   *also* opened in the current one — and when the current tab was pinned, `navigate_to_file` **refused**
   the request and raised "Tab is locked", so the control did nothing at all. Both are the same defect
   seen from two sides: the request asked "put this file in the current tab" when what the reader asked
   for was "put me in front of this file".
2. **The status-bar speaker vanished when the session was not producing sound.** It was built from
   `read_aloud_is_audible()`, which is deliberately the narrow "sound is coming out right now" question,
   so a pause or a `Preparing` session removed the only route back to the note being read — exactly when
   the reader had to go looking for it.
3. **Scrolling the file list did not end follow.** Follow is a mode that owns the list's scroll position,
   so with it on, a wheel over the tree was yanked back to the active file on the next frame: the list
   could not be scrolled at all while the mode was lit.
4. **Follow revealed but did not centre, and the reader's own scroll position was lost to it.** The
   reveal parked the active file against the nearest edge, and the position capture recorded whatever
   follow had done — so a mode switch brought back follow's centring rather than the reader's place.

## Decision

### Going to the spoken note is one route with three outcomes

`VaultModel::tab_showing_file(file_id) -> Option<TabId>` answers "is this file already on screen
somewhere", preferring the **active** tab when it is one of the matches and otherwise the first match in
tab order. The active-tab preference is the whole reason the method is not a bare `find`: naming the
first match would move a reader who is already looking at the file onto a different tab showing the same
file.

`WorkspaceWindow::reveal_read_aloud_file(file_id)` is the one route, in this order:

1. **a tab already shows the file** → activate it (via `activate_tab_flow`, and only when it is not
   already active);
2. **the current tab can take it** (a tab exists and is not pinned) → `CurrentTab`;
3. **neither** — the current tab is pinned to another file, or there is no tab at all → `NewTab`.

The third case is why the request cannot simply stay `CurrentTab`: that request is refused for a pinned
tab, and a control that visibly does nothing is the defect this exists to remove. A pin is a statement
about the tab's *content*, and honouring it means opening somewhere else rather than refusing to move.
Both doors — the panel's `To file` and the status-bar speaker — now call this route, so the two cannot
disagree about what "go to the file being read" means.

### The speaker's presence is the session; its colour is the audio

`read_aloud_session_active()` is `self.read_aloud.plan.is_some()` and the status is not
`Idle | Finished | Error`. It is `read_aloud_targets_active_document()` with the document term dropped,
and deliberately so: that predicate asks "is the voice on *this* note", this one asks "is there a player
to go back to". `Idle` is not a session (the plan is cleared by `stop()`), and `Finished`/`Error` leave
no queue to report; a pause and a `Preparing` session both count.

Presence is gated on that predicate; the **colour** is gated on `read_aloud_is_audible()`. One glyph,
two facts: `ACCENT` while sound is coming out, `ICON_MUTED` while the session is live and silent. The
tooltip's verb follows the same split ("is reading" / "is paused on"), so the control explains itself in
the same terms it is drawn in. The button stays outside the readouts gate and immediately left of
`Saved`, which ADR-0060 decided and this record keeps.

### The reader's hand wins the list's scroll

`install_sidebar_scroll_handlers` gives both `ListState`s a `set_scroll_handler` once, from the
constructor. The hook is `disable_sidebar_follow_for_manual_scroll`, which clears the flag, drops any
queued reveal **and** its centring, and marks the session dirty — so the mode the reader just took back
is persisted as off, like the toggle it replaces. Dropping the queued reveal is not tidiness: a reveal
that was already armed would fire on the next frame and move the list one last time *after* the reader
had taken over, which is the same defect as not ending follow at all.

The hook is on the **wheel path alone**, which is what makes it correct rather than merely convenient:
`set_scroll_handler` fires only from `StateInner::scroll`, reached only from the wheel `on_mouse_event`,
while `scroll_to`, `scroll_to_reveal_item` and `scroll_by` write the offset directly and stay silent.
Follow's own centring and the startup restore therefore cannot switch follow off. The custom scrollbar
is a third door — it drives the list through `scroll_to` — so `begin_scrollbar_drag`'s
`ScrollbarKind::Tree` arm calls the same function, or the thumb would be pulled back under the cursor.
An empty list (`event.count == 0`) is not a scroll the reader performed, so it is not a request to stop
following.

### Following is centring, and the remembered position is the reader's

`request_sidebar_reveal_for_active_file` now sets `pending_sidebar_reveal_center = true`. The function
only runs while follow is on, so there "reveal" and "centre" are the same request; the edge reveal that
stops at the nearest row remains right for the app moving the reader (a rename, a jump) and wrong for a
mode whose promise is "keep this file in the middle of the list".

The two modes own two `ListState`s, so a switch between them loses no position by itself. What a switch
*can* lose is the reader's position, because follow's centring has moved whichever list was on screen.
So `enter_sidebar_file_view(view)` states the rule once and both switches ask it: **following → centred
reveal; not following → re-arm the remembered top for the mode being shown.** The capture side is the
same rule read backwards: `capture_sidebar_view_state_model` returns early while follow is on, because
the top of the list is then wherever follow last put it and the remembered path is the answer to "where
was the reader" — a question with no answer while a mode is driving the list. The next manual scroll
ends follow, and the capture resumes from the position the reader's own hand set.

Both restores skip the scroll when the list is already at the remembered row, so the common case costs
nothing and a restore never snaps the reader's sub-row offset to the row top.

## Consequences

* "Go to the file being read" is one function with three outcomes, so the panel's control and the status
  bar's control cannot drift apart; the only difference between them is the glyph.
* A pinned tab is no longer an obstacle: it is a reason to open a new tab. Nothing on the navigation
  path can silently do nothing any more.
* The status speaker is on screen for the whole life of a session and changes colour with the audio, so
  "is there something to go back to" and "is it making noise" are two readings of one control instead of
  one reading and a disappearing widget.
* Follow and the reader's hand are now mutually exclusive owners of the list's scroll, and the hand wins.
  The reader can scroll the list with follow lit; the mode turns itself off and stays off, because the
  flag that was cleared is the flag that is persisted.
* The centring ADR-0031 always required is back in the code, and the remembered position survives it:
  the reader's place comes back on a mode switch instead of follow's centring.
* `capture_sidebar_view_state_model` returning early is a **behavioural** change to the session file: a
  reader who quits with follow on keeps the last position they set by hand, not the last one follow
  produced. That is the intent, and it is why the early return sits above the `changed` computation
  rather than being folded into it.

## Verification

* `scripts/source-audit.sh` guard `Iteration 59 the go-to-file control reuses a tab instead of clobbering
  one` (new): pins the active-tab-only-when-it-shows-the-file term and the tab-order fallback of
  `tab_showing_file_in`, that `tab_showing_file` asks that one rule, the three outcomes and their order in
  `reveal_read_aloud_file`, and that **both** `jump_to_current_read_aloud_chunk` and
  `follow_read_aloud_position` route through it and no longer navigate to the current tab on their own.
* `scripts/source-audit.sh` guard `Iteration 59 the bottom bar speaker is the live session and lights up
  while sound plays` (amended from ADR-0060's guard, relabelled): pins the `read_aloud_session_active()`
  gate and its two terms, that the predicate is a plan plus a status exclusion rather than a status test,
  the `audible` read once at the top of `status_read_aloud_button`, and the
  `if audible { ACCENT } else { ICON_MUTED }` colour.
* `scripts/source-audit.sh` guard `Iteration 59 a manual scroll of the file list ends the follow` (new):
  pins the early return, the flag clear, the dropped reveal and centring, the dirty mark; both
  `set_scroll_handler` installs with their `event.count == 0` guards, the `cx.notify()` repaint and the
  single call from the constructor; and the `ScrollbarKind::Tree` drag arm calling the same function
  before `scrollbar_drag_started`.
* `scripts/source-audit.sh` guard `Iteration 59 following centres the list and the reader own position
  survives it` (new): pins the centred reveal, the single `enter_sidebar_file_view` rule asked by both
  switches, the capture's early return, and the already-at-the-row skip in both restores.
* All four guards were proven able to fail with `guard_probe.py` (`cases.iteration-59.json`, 35 cases over
  4 guard labels, `non-vacuous 35/35` on the first run).
* Unit tests in `crates/app/src/models/vault_model.rs`: `a_file_open_in_a_tab_is_found_before_a_tab_is_replaced`,
  `the_active_tab_wins_when_it_already_shows_the_file` (including the no-active-tab fallback), and
  `an_empty_tab_shows_no_file`.
* `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo fmt --all --check`. `cargo deny` is not installed and was **not run**.
