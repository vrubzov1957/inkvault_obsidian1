# ADR-0064 — Iteration 59 correction: the sidebar scroll handler queues its persist, because it runs inside the list's own borrow

**Status:** accepted

**Supersedes:** one rule in ADR-0063. ADR-0063 decided that the hook a manual scroll reaches

> "is `disable_sidebar_follow_for_manual_scroll`, which clears the flag, drops any queued reveal **and** its
> centring, and marks the session dirty."

The last clause is replaced below: the flag and the reveal are still cleared there, the **dirty mark is
queued** and applied one pump later. Everything else in ADR-0063 stands — the tab-reusing reveal, the
three-outcome route, the session-vs-audio speaker split, the centred reveal, the capture's early return,
and the two restores' already-at-the-row skip.

## Context

**Iteration 59 shipped a crash.** The packaged build (`20261007.235201`) aborted four seconds after launch
the moment the reader scrolled the file list: `EXC_CRASH (SIGABRT)`, `abort() called`, on the main thread,
with the AppKit event dispatch (`-[NSWindow _reallySendEvent:]` → `-[NSApplication sendEvent:]`) at the
bottom of the stack. The report carries no Rust frames, so the mechanism was established from the source:
the binary does contain iteration 59 (`"is paused on"`, a string that exists only in this iteration), and
the path from a wheel over the list to the abort is short and entirely in our own code.

### The mechanism

`List::paint` registers the wheel listener (`gpui-0.2.2/src/elements/list.rs:1081`), and it calls

```rust
list_state.0.borrow_mut().scroll(&scroll_top, height, pixel_delta, current_view, window, cx)
```

(`list.rs:1085`). `StateInner::scroll` then invokes the installed `scroll_handler` **while that
`borrow_mut` is still held** (`list.rs:487` → `:525`). Anything the handler reaches that reads the same
list therefore re-enters the `RefCell`, and `ListState::logical_scroll_top` is exactly such a read:

```rust
pub fn logical_scroll_top(&self) -> ListOffset {
    self.0.borrow()
}
```

(`list.rs:318`). The handler called `disable_sidebar_follow_for_manual_scroll`, which ended with
`self.mark_session_dirty()` → `sync_session_model()` → `capture_sidebar_view_state_model()` → **
`self.tree_list.logical_scroll_top()`** → `already borrowed: BorrowMutError` → panic → abort. The window
goes with it.

The same iteration had made that read *unavoidable*. ADR-0063 added an early return to the capture for
exactly this situation —

```rust
if self.vault.session.sidebar_follow_active_file {
    return false;
}
```

— so that follow's own centring would not be recorded as the reader's position. But
`disable_sidebar_follow_for_manual_scroll` clears that flag on its **first** line, so by the time the
dirty mark reached the capture the guard was already off and the capture ran. The line that was meant to
skip the capture is the line that let it happen.

### Why the editor's twin never had this

`disable_read_aloud_follow_for_manual_scroll` looks like the same function for the same purpose, and it is
registered on a wheel handler too (`on_scroll_wheel` on the editor's scroll surface). It never crashed
because it persists **app settings** (`persist_app_settings`) and not the session, and app settings do not
read a list. The parallel was misleading: only the sidebar version's persist reads the list it is
scrolling.

## Decision

### The state change stays synchronous; the persist is queued

`disable_sidebar_follow_for_manual_scroll` clears the follow flag and drops the queued reveal and its
centring — plain field writes, safe inside any borrow, and it matters that they stay immediate, because
the flag is what the toolbar icon paints, so the icon and the list agree on the same frame. The persist
becomes

```rust
self.deferred_session_dirty = true;
```

and is drained by `tick`, one `EVENT_PUMP` (32 ms) later, in `apply_deferred_session_dirty`:

```rust
if !std::mem::take(&mut self.deferred_session_dirty) {
    return false;
}
self.mark_session_dirty();
true
```

`tick` already exists for precisely this shape of problem and says so about another case ("the decision
happens during the editor's render, and a render phase must not spawn a task that invalidates the view it
is building"), so the deferral is the established local idiom rather than a new mechanism.

The capture is still correct, and not by luck: `StateInner::scroll` writes `logical_scroll_top` **before**
it calls the handler (`list.rs:517`), so by the time the pump drains the queue the list is already at the
row the reader scrolled to. The position recorded is the reader's, which is what ADR-0063's "scrolling
remembers where the reader left it" promises.

### The rule, stated so it can be guarded

**A `set_scroll_handler` callback may not read or write either file list, and may not call anything that
does.** The handler's only jobs are to notice the reader's scroll and set a flag; everything that has to
look at the list runs on the pump. `mark_session_dirty` is in the forbidden set because the capture is
two calls away from it.

Rejected, and recorded because it is the tempting alternative: making the capture *tolerant* of a held
borrow (a `try_borrow` that skips the capture instead of panicking). It would trade a crash for a silent
loss of the reader's position — the failure would become invisible rather than impossible — and the
repo's rule is that a guard must fail loudly. The structural fix plus the guard is the answer; the
tolerance would have hidden the next instance of this bug rather than the first.

## Consequences

* The reader's scroll still ends follow immediately, and the choice is still persisted — 32 ms later, on
  a pump that already runs whether or not anything happened. No new timer, no new task.
* `disable_sidebar_follow_for_manual_scroll` is now safe from **every** door: the wheel handler (which is
  inside a borrow), the custom scrollbar drag (which is not), and any future caller. The dangerous part
  of it is no longer inside it.
* A future handler that reaches for the list fails the audit instead of aborting the app. That is the
  difference this correction makes: the invariant now has a name and a probe.
* `deferred_session_dirty` is a **queue**, not a flag with a deadline: a second scroll before the pump
  drains it is the same request as the first, and `mem::take` makes the drain idempotent.
* The capture still runs twice in the same pump when the throttled `capture_sidebar_view_state_if_changed`
  follows the drain. Both are pure reads of the same state and the second is a no-op by its own
  comparison, so this is deliberate rather than overlooked.
* Four green gates and 804 guards did not see this, because none of them asserted **what the handler may
  touch**. The new guard does, and it is the first guard in this repo whose subject is a re-entrancy
  contract rather than a shape of code.

## Verification

* `scripts/source-audit.sh` guard `Iteration 59 correction the sidebar scroll handler cannot re-enter the
  list it is scrolling` (new, `PY59E`): pins both `set_scroll_handler` installs and their two
  `disable_sidebar_follow_for_manual_scroll()` calls, and that the installer contains **no**
  `mark_session_dirty`, `logical_scroll_top`, `capture_sidebar_view_state_model` or `scroll_to`; that
  `disable_sidebar_follow_for_manual_scroll` sets `deferred_session_dirty` and contains no
  `mark_session_dirty`; that `apply_deferred_session_dirty` takes the flag with `mem::take` and calls
  `mark_session_dirty`; and that `tick` drains it.
* `Iteration 59 a manual scroll of the file list ends the follow` (amended): its persist assertion now
  pins the queued flag rather than the direct call, and says why.
* Both guards proven able to fail with `guard_probe.py` (`cases.iteration-59.json`, **44 cases** over 6
  guard labels, `non-vacuous 44/44` on the first run). The five cases for the new guard include the crash
  itself — the handler marking the session dirty, and the persist performed inside the function the
  handler calls.
* `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets --locked -- -D warnings` exit
  0, `cargo test --workspace --locked` 21 suites / 625 tests / 0 failed, `scripts/source-audit.sh`
  `PASS=805 FAIL=0`. `cargo deny` is not installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test can press a wheel: this repo has no
  gpui test harness (`TestAppContext` appears nowhere), and the panic is reachable only through a real
  window's event dispatch. The guard pins the structure; the rebuild confirms the behaviour.
