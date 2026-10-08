# InkVault — Iteration 59 report

**Date:** 2026-10-08
**Status:** SUCCESS, **after a correction to the shipped build.** All four requests were built and all four
gates were green — and then the packaged build **aborted the process the moment the reader scrolled the
file list**. The cause was in this iteration's own change, it was found from the crash report and the gpui
source, and it is fixed, guarded and probed; see **"Correction: the shipped build crashed on a file-list
scroll"** below. The correction is ADR-0064 and it supersedes one rule in ADR-0063.

> **Read this report as two parts.** Everything down to "What the gates caught" describes the iteration as
> it was first delivered and verified (audit `PASS=804`, 625 tests). The correction at the end adds one
> guard, one ADR and one deferred field; the final numbers are audit `PASS=805`, 625 tests, probe 44/44.

Baseline: the end of iteration 58 (`docs/iteration_reports/inkvault-iteration-58-report.md`, audit
`PASS=800 FAIL=0`, 800 guards; 622 tests across 21 suites). This iteration is four field requests about
the two list surfaces and the Read Aloud session: the "To file" control must not clobber a tab, the
status-bar speaker must be a *session* indicator rather than an *audio* indicator, scrolling the file
list must end follow, and the reader's own scroll position must be remembered while follow overrides it.
The working map for the iteration — every code location, the reconnaissance that established what was
already true, and the five gaps it identified — is `docs/working/inkvault-iteration-59-worklog.md`.

One ADR records the decisions: `docs/adr/0063-iteration-59-going-to-the-spoken-note-reuses-a-tab-and-follow-yields-to-the-reader.md`.
It **supersedes** two rules in ADR-0060 (the status speaker "is built only when the answer is true", and
its click navigating "in the **current tab**") and one rule in ADR-0061 ("Both speaker glyphs are painted
with `ICON_MUTED`" — replaced for the status-bar glyph only; the breadcrumb keeps it), quoting each. It
**restores** a rule in ADR-0031 that the code had drifted away from — "Enabling expands ancestors when
needed and **centers the active file**" — and adds the guard that rule never had.

## What was done

### 1. "To file" no longer destroys a tab

The control went to the spoken file with `NavigationDisposition::CurrentTab`, unconditionally. Two
symptoms, one cause: a file already open in **another** tab was also opened in the current one (the
reader's place in the file in front of them was thrown away), and when the current tab was **pinned**
`navigate_to_file` refused the request outright and raised "Tab is locked", so the control did nothing
at all.

The request was wrong, not the tab machinery. "Put this file in the current tab" is not what the reader
asked for; "put me in front of this file" is. So:

* `VaultModel::tab_showing_file(file_id) -> Option<TabId>` answers "is this file already on screen
  somewhere", preferring the **active** tab when it is one of the matches and otherwise the first match
  in tab order. The active-tab preference is the reason it is not a bare `find`: naming the first match
  would move a reader who is *already looking at the file* onto a different tab showing the same file.
* `WorkspaceWindow::reveal_read_aloud_file(file_id)` is the one route, in three outcomes: an existing tab
  for the file wins (activate it); else the current tab takes the file when a tab exists and is not
  pinned; else a **new tab**. The third case is why this cannot stay `CurrentTab` — a pin is a statement
  about the tab's content, so honouring it means opening somewhere else, not refusing to move.
* Both doors call it: `jump_to_current_read_aloud_chunk` (the panel's `To file`) and
  `follow_read_aloud_position` (the status-bar speaker). Neither navigates to the current tab on its own
  any more, so the two controls cannot disagree about what "go to the file being read" means.

### 2. The status-bar speaker is the session; its colour is the audio

The button was built from `read_aloud_is_audible()` — deliberately the narrow "sound is coming out right
now" question — so a pause or a `Preparing` session removed the only route back to the note being read,
exactly when the reader had to go looking for it.

`read_aloud_session_active()` is the new presence predicate: a plan exists and the status is not
`Idle | Finished | Error`. It is `read_aloud_targets_active_document()` with the document term dropped,
and deliberately so — that one asks "is the voice on *this* note", this one asks "is there a player to go
back to". `Idle` is not a session (the plan is cleared by `stop()`); `Finished`/`Error` leave no queue;
a pause and a `Preparing` session both count.

Presence is that predicate; the **colour** stays `read_aloud_is_audible()`. One glyph, two facts:
`ACCENT` while sound is coming out, `ICON_MUTED` while the session is live and silent. The tooltip's verb
follows the same split ("is reading" / "is paused on"), so the control explains itself in the terms it is
drawn in. The button remains outside the readouts gate and immediately left of `Saved`, as ADR-0060
decided.

### 3. A manual scroll of the file list ends follow

Follow is a mode that owns the list's scroll position, so with it on a wheel over the tree was yanked
back to the active file on the next frame — the list could not be scrolled at all while the mode was lit.

`install_sidebar_scroll_handlers` gives both `ListState`s a `set_scroll_handler` once, from the
constructor. The hook is `disable_sidebar_follow_for_manual_scroll`, which clears the flag, drops any
queued reveal **and** its centring, and marks the session dirty — so the mode the reader just took back
is persisted as off, like the toggle it replaces. Dropping the queued reveal is not tidiness: a reveal
already armed would fire on the next frame and move the list one last time *after* the reader had taken
over, which is the same defect as not ending follow.

The hook is on the **wheel path alone**, and that is what makes it correct rather than convenient.
`set_scroll_handler` fires only from `StateInner::scroll`, reached only from the wheel `on_mouse_event`,
while `scroll_to`, `scroll_to_reveal_item` and `scroll_by` write the offset directly and stay silent — so
follow's own centring and the startup restore cannot switch follow off. The custom scrollbar is a third
door (it drives the list through `scroll_to`), so `begin_scrollbar_drag`'s `ScrollbarKind::Tree` arm
calls the same function before `scrollbar_drag_started`, or the thumb would be pulled back under the
cursor. An empty list (`event.count == 0`) is not a scroll the reader performed, so it is not a request
to stop following.

### 4. Follow centres, and the reader's position survives it

`request_sidebar_reveal_for_active_file` set `pending_sidebar_reveal_center = false`, so follow parked
the active file against the nearest edge. That contradicts ADR-0031, which has required centring since
iteration 40 — the code had drifted and nothing guarded the rule. It now sets `true`. The function only
runs while follow is on, so there "reveal" and "centre" are the same request; the edge reveal stays right
for the app moving the reader (a rename, a jump) and wrong for a mode whose promise is "keep this file in
the middle of the list".

The reader's position is the second half. The two modes own two `ListState`s, so a switch between them
loses no position by itself; what a switch *can* lose is the reader's position, because follow's centring
has moved whichever list was on screen. So `enter_sidebar_file_view(view)` states the rule once and both
switches ask it: **following → centred reveal; not following → re-arm the remembered top for the mode
being shown.** The capture side is the same rule read backwards: `capture_sidebar_view_state_model`
returns early while follow is on, because the top of the list is then wherever follow last put it, and
the remembered path answers "where was the reader" — a question with no answer while a mode drives the
list. The next manual scroll ends follow and the capture resumes from the position the reader's own hand
set.

Both restores now skip the scroll when the list is already at the remembered row, so the common case
costs nothing and a restore never snaps the reader's sub-row offset to the row top.

## What the gates caught

**Nothing in the implementation, on any of the four gates, on the first run** — the audit's first run
was `PASS=803 FAIL=0`, `cargo fmt --all --check` was clean, clippy exited 0, and the test run was 625
tests across 21 suites with 0 failures. That is worth stating plainly rather than dressing up: the four
feature guards were proven able to fail (`non-vacuous 35/35` on the **first** probe run, no `VACUOUS`,
no `BROKEN`, no `PROBE BUG`), so the green result is evidence about the code, not about the guards being
toothless.

What the run *did* catch is in the gate harness itself, and it is a live hazard for every future
iteration:

1. **`${PIPESTATUS[0]}` is a bash array; this repo's shell is zsh, where it is unset.** The four-gate
   recipe in `.workbuddy-ai/memory/repo-workflow.md` prints its exit status through a `tail` pipe, so
   under zsh the line reads `CLIPPY_EXIT=` — **empty** — and a log that looks green proves nothing at
   all. The first run of this iteration's clippy and test gates produced exactly that. Re-running the
   gates without a pipe (`cargo clippy … > log 2>&1; echo "CLIPPY_EXIT=$?"`) gave `CLIPPY_EXIT=0` and
   `TEST_EXIT=0` with the same content. **A gate result is only as good as its exit code, and the exit
   code must be captured by a construct the running shell actually has.** (bash: `${PIPESTATUS[0]}`;
   zsh: `${pipestatus[1]}` — the offset differs too, because zsh indexes from 1.)
2. **The amended `PY58I` extractor needed a `\n}` marker.** The iteration-58 body slicer stopped only at
   `\n    fn ` / `\nfn `, which cannot see a function whose body ends at a column-0 brace — the
   "mirror image" trap the guard-probe skill records. The iteration-59 guards were written with the
   `\n}` marker from the start; the older guard was amended to match.

## Durable lessons

* **"Go to X" is not "open X here".** The two are different requests and the difference is destructive:
  the first may reuse a tab, the second throws away what is in front of the reader — and when the target
  tab is pinned, the second is *refused* and does nothing at all. A navigation intent that can be
  refused is a navigation intent that is wrong.
* **One control can carry two facts if each has its own channel.** Presence answers "is there something
  to go back to"; colour answers "is it making noise right now". Collapsing them into one predicate made
  the route back to a paused session disappear — the widget was hiding precisely when it was needed.
  Keeping them separate needs no second widget.
* **A mode over a scroll position and the reader's hand cannot both own it.** The reader's hand wins, and
  the ending must be *complete*: clearing the flag while leaving a queued reveal armed moves the list one
  final time after the reader has taken over. The queue is part of the ownership.
* **The reader's remembered position and the app's scroll are different things.** While a mode drives the
  list there is no reader position to record, so the capture must be skipped rather than overwritten —
  otherwise a mode switch faithfully restores the position the *mode* chose.
* **Pick the door that only the reader can open.** `set_scroll_handler` fires from the wheel and not from
  `scroll_to`, which is exactly the distinction between "the reader scrolled" and "the app scrolled".
  Choosing a signal that both can raise would have made follow switch itself off on its own centring.
* **An accepted rule with no guard is a rule the code can drift away from silently.** ADR-0031 has
  required follow to centre since iteration 40 and the code had been doing the opposite; 800 guards and
  four green gates saw nothing, because no guard asserted the centring. The new guard is that rule's
  first enforcement.
* **Report the first probe number.** `35/35` on the first run is a different claim from `35/35` after
  three repairs, and only the first number says whether the guard-authoring process found its own holes.

## Verification

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=804 FAIL=0`, 0 `FAIL` lines, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **625 tests, 0 failed** (baseline 622) |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u guard_probe.py scripts/source-audit.sh …/cases.iteration-59.json --root .` | `non-vacuous 39/39`, first run of the four feature guards `35/35` |

Guards added or amended (`scripts/source-audit.sh`):

* **`Iteration 59 the go-to-file control reuses a tab instead of clobbering one`** (new, `PY59A`) — the
  active-tab-only-when-it-shows-the-file term and the tab-order fallback of `tab_showing_file_in`; that
  `tab_showing_file` asks that one rule; the three outcomes and their order in `reveal_read_aloud_file`;
  and that **both** entry points route through it and no longer navigate to the current tab themselves.
* **`Iteration 59 the bottom bar speaker is the live session and lights up while sound plays`** (amended
  from ADR-0060's guard and relabelled, `PY59B`) — the `read_aloud_session_active()` gate, that the
  predicate is a plan **plus** a status exclusion rather than a status test, the `audible` read once at
  the top of `status_read_aloud_button`, and `if audible { ACCENT } else { ICON_MUTED }`.
* **`Iteration 59 a manual scroll of the file list ends the follow`** (new, `PY59C`) — the early return,
  the flag clear, the dropped reveal and centring, the dirty mark; both `set_scroll_handler` installs
  with their `event.count == 0` guards, the `cx.notify()` repaint, and the single call from the
  constructor; and the `ScrollbarKind::Tree` drag arm calling the same function.
* **`Iteration 59 following centres the list and the reader own position survives it`** (new, `PY59D`) —
  the centred reveal, the single `enter_sidebar_file_view` rule asked by both switches, the capture's
  early return, and the already-at-the-row skip in both restores.
* **`Iteration 59 decision record and report are bundled`** (new, `PY59E`) — the ADR file exists, is
  listed in `docs/adr/README.md`, carries a `Supersedes:` section, and the report exists.

Unit tests (`crates/app/src/models/vault_model.rs`):
`a_file_open_in_a_tab_is_found_before_a_tab_is_replaced`,
`the_active_tab_wins_when_it_already_shows_the_file` (including the no-active-tab fallback), and
`an_empty_tab_shows_no_file`.

## What matters next

1. **The `PIPESTATUS` defect in the gate recipe is unfixed in `repo-workflow.md`.** It is a note in this
   report; it should become a corrected recipe, because the next iteration will copy the same line.
2. **Iteration 58's code-block chord is still dead** on a layout macOS gives no Command character for
   (ADR-0062). The ordered remaining work is unchanged: a layout-independent named-key chord
   (`Cmd+Alt+Enter`) first, then the physical-keycode `NSEvent` monitor, and a second entry point for
   `ToggleCodeBlock` so a failure can be localised at all.
3. **`capture_sidebar_view_state_model` returning early is a behaviour change to the session file.** A
   reader who quits with follow on keeps the last position they set by hand rather than the last one
   follow produced. That is the intent, and it is recorded in the ADR's consequences — but it is the one
   change here whose effect is only visible across a restart, and no automated test covers it.
4. **The two "which tab" questions are answered in two places.** `tab_showing_file` (a file in *any*
   tab) and `active_tab_is_locked` (the *current* tab's pin) are separate rules that `reveal_read_aloud_file`
   composes. If a future navigation intent needs the same three-way choice, it should ask this function
   rather than restate the composition.

---

## Correction: the shipped build crashed on a file-list scroll

**What the reader reported.** "Rust panic (the app closes when trying to scroll the file list) — probably a
gpui interaction problem." The crash report
(`crash.md`, and the same report in `~/Library/Logs/DiagnosticReports/`) is
`inkvault-2026-10-08-025903.ips`: `EXC_CRASH (SIGABRT)`, `abort() called`, on the main thread, four seconds
after launch, with `-[NSWindow(NSEventRouting) _reallySendEvent:]` → `-[NSApplication sendEvent:]` at the
bottom of the stack. It carries no Rust frames — the packaged binary has no function symbols — so the
mechanism had to be established from the source rather than from the report.

**First, whose code is it.** The installed binary was checked for a string that exists only in this
iteration: `"is paused on"` (the new tooltip verb) is present, as are `"is reading"` and
`"Clear the heading filter"`. So the crashing build **does** contain iteration 59, and the file-list scroll
is exactly the surface this iteration changed. That ruled out "an older build, some other bug" before any
code was read.

### The mechanism

`List::paint` registers the wheel listener (`gpui-0.2.2/src/elements/list.rs:1081`) and it calls
`list_state.0.borrow_mut().scroll(…)` (`:1085`). `StateInner::scroll` invokes the installed
`scroll_handler` **while that `borrow_mut` is still held** (`:487` → `:525`). So anything the handler
reaches that reads the same list re-enters the `RefCell` — and `ListState::logical_scroll_top` is exactly
such a read (`:318`, `self.0.borrow()`).

The handler this iteration installed called `disable_sidebar_follow_for_manual_scroll()`, which ended with
`self.mark_session_dirty()` → `sync_session_model()` → `capture_sidebar_view_state_model()` →
**`self.tree_list.logical_scroll_top()`** → `already borrowed: BorrowMutError` → panic → abort. Four
seconds after launch, on the first wheel over the file list.

**This iteration had made that read unavoidable.** The early return added to the capture by ADR-0063 —

```rust
if self.vault.session.sidebar_follow_active_file {
    return false;
}
```

— exists so that follow's own centring is not recorded as the reader's position. But
`disable_sidebar_follow_for_manual_scroll` clears that flag on its **first** line, so by the time the dirty
mark reached the capture the guard was already off and the capture ran. The line meant to skip the capture
is the line that let it happen.

**Why the editor's twin never crashed.** `disable_read_aloud_follow_for_manual_scroll` looks like the same
function for the same purpose, is registered on a wheel handler too, and is safe — because it persists
**app settings** (`persist_app_settings`) and not the session, and app settings do not read a list. The
parallel between the two was the trap: only the sidebar version's persist reads the list it is scrolling.

### The fix (ADR-0064)

The state change stays synchronous — the flag clear and the reveal drop are plain field writes, and they
must be immediate because the flag is what the toolbar icon paints. Only the persist is queued:

```rust
// disable_sidebar_follow_for_manual_scroll
self.vault.session.sidebar_follow_active_file = false;
self.pending_sidebar_reveal = None;
self.pending_sidebar_reveal_center = false;
self.deferred_session_dirty = true;      // was: self.mark_session_dirty();
```

and drained by `tick`, one `EVENT_PUMP` (32 ms) later, where no list borrow is held. The capture is still
correct rather than lucky: `StateInner::scroll` writes `logical_scroll_top` **before** it calls the
handler, so by the time the pump drains the queue the list is already at the row the reader scrolled to —
the position recorded is the reader's, which is what "scrolling remembers where the reader left it"
promises. `tick` already exists for exactly this shape of problem and says so about another case, so the
deferral is this codebase's established idiom, not a new mechanism.

**Rejected and recorded:** making the capture tolerate a held borrow (`try_borrow` → skip). It trades a
crash for a *silent* loss of the reader's position, and hides the next instance of the bug instead of
preventing it.

### The guard that was missing

The invariant is a **re-entrancy contract**, and no guard in the repo asserted it: 804 guards, four green
gates, and the crash still shipped. The new guard
`Iteration 59 correction the sidebar scroll handler cannot re-enter the list it is scrolling` pins that the
handler installer contains **no** `mark_session_dirty`, `logical_scroll_top`,
`capture_sidebar_view_state_model` or `scroll_to`; that `disable_sidebar_follow_for_manual_scroll` queues
instead of marking; and that the queue is drained from `tick`.

Its five probe cases include the crash itself — the handler marking the session dirty, and the persist
performed inside the function the handler calls. Both now fail the audit instead of aborting the app.

### What the correction cost, and what it teaches

* Gates after the correction: audit `PASS=805 FAIL=0`, `cargo fmt --all --check` exit 0, clippy exit 0,
  625 tests across 21 suites, 0 failed. Probe `non-vacuous 44/44` (6 guard labels) on the **first** run.
  `cargo deny` not installed → **not run**.
* **A handler's contract is about what it may touch, not only about what it does.** The handler was
  correct in every way the guards could see: it fired on the right door, it checked `event.count`, it
  cleared the right flag. What it *reached* was the defect, and no guard asked that question.
* **A guard's early return can be defeated by the line above it.** The capture's skip was written for
  follow's centring and silently stopped applying the moment the caller cleared the flag first. Two
  changes in one iteration, each right on its own, composed into a crash.
* **`set_scroll_handler` is not `on_scroll_wheel`.** The editor's wheel hook is a listener on a `div`, so
  it runs outside every list borrow; the list's own scroll handler runs *inside* one. Same idea, different
  contract — which is why the "parallel" with the editor's follow-disabling was misleading.
* **The runtime proof is the reader's rebuild, and that is stated rather than implied.** This repo has no
  gpui test harness (`TestAppContext` appears nowhere), so no automated test can press a wheel: the panic
  is reachable only through a real window's event dispatch. The guard pins the structure; the rebuild
  confirms the behaviour.
* **Confirmed after the correction.** The reader rebuilt and installed the fixed app
  (`/Applications/InkVault.app`, `CFBundleVersion 20261008.001532`) and scrolling the file list no longer
  crashes. The build was additionally attributed to the fixed source without any symbols: Rust embeds
  `file:line` in every `tracing!` macro, and the fourteen highest `ui/window.rs:<line>` references found in
  the binary land **exactly** on `tracing!` calls in the corrected source — under the alternative
  hypothesis (a pre-fix build, whose references would be shifted by the 45 lines this fix inserts) they
  would not.
