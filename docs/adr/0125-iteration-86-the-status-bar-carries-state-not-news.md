# ADR-0125: Iteration 86 — the status bar carries state, not news

- Status: Accepted
- Date: 2026-10-20
- Supersedes: **ADR-0085 §5**, second paragraph:

  > `status_message` is unchanged as a *status* slot, and it keeps its save/vault/watcher writers. It
  > is now read as a **separate** readout placed immediately left of the character counter, rather
  > than replacing the save label: the two answer different questions ("what is happening" and "is my
  > note on disk"), and a message that hid the save state made the bar say less the more it had to
  > report.

  The *placement* decision is honoured rather than reversed — there is simply nothing left to place.
  ADR-0085's first paragraph (a Git operation announces itself through the notice channel) is
  **extended**, not superseded: it now holds for every announcement, not only Git's.

## Context

ADR-0085 was a partial fix and said so. It moved Git's messages onto the notice channel because a Git
operation had "no owner to clear it", and left `status_message` in place as a slot with "its
save/vault/watcher writers". The reader reports that the slot is still full:

> Notifications in the status bar hang forever (`saved`, `moved to inkvault trash`). Priority: remove
> them from the status bar entirely, or make them expire.

Both remaining classes of writer are the same bug as the Git one, and neither had an owner either:

- **Vault writers.** "Moved X to the InkVault trash", "Saved original file", "Imported N files" — a
  file operation that completes once and writes a sentence the bar then shows for the rest of the
  session.
- **Watcher writers.** "Reloaded from disk", "External change detected" — written when a filesystem
  event arrives, cleared by nothing.

The bar rendered the slot on every frame from `self.app.status_message.clone()`, so the message
survived every repaint until some *other* writer happened to overwrite it. That is what "hangs
forever" means: the message is not stuck, it is simply never cleared, and the only thing that clears
it is an unrelated event.

A slot whose lifetime is "until somebody else writes to it" cannot be made to expire correctly. Any
timer added to it would have to be reset by writers that do not know about each other, and the reader
would then see a message disappear *while they were reading it* because a background watcher reset the
clock.

## Decision

**The status bar renders state; every transient message goes through the notice channel, which owns
its own expiry. `AppModel::status_message` is deleted.**

- `AppModel` gains `notice: Option<TransientNotice>`, and `TransientNotice` carries `expires_at`.
  "Does it go away" becomes a property of the **type**, not of every writer remembering to clear it.
  `WorkspaceWindow::show_notice` is the only writer.
- Every remaining `status_message` writer — thirty-six `show_notice` call sites across the window
  module, the vault and trash paths, the watcher, the Git module and the spelling surface — is routed
  through `show_notice`. Nothing is dropped: the message the reader used to read in the bar still
  appears, in the floating alert that retires itself.
- The status-bar **slot is removed from the render**, not emptied. `render_status` keeps the save
  readout and the document's own counters, and there is no third child between them. The comment at
  that point records why, because the empty space is otherwise an invitation to add a slot back.
- The rule the bar is left with is stated positively: **the bar shows what is true while you are
  looking at it.** The save state, the document's word and character counts, the selection count, the
  speaker's "is sound playing right now", the rail, the two chrome toggles. Nothing that happened
  once and is over.

## Consequences

- **Nothing in the bar can hang, because nothing in the bar is an event.** The save label is derived
  from `doc.disk.save_state` on every frame; the counters are derived from the document and the
  selection. Both are functions of current state, so there is no lifetime to get wrong.
- **A message can now be missed.** A notice retires itself, so an announcement the reader was not
  looking at is gone. That is the trade the report asked for, and it is the right side of it: a
  message that outlives its event is not more informative, it is furniture that makes the next
  message unreadable.
- **Two consecutive notices still share one slot.** Unchanged from ADR-0085; a second notice replaces
  the first rather than queueing. Writers that would have produced two sentences in a row collapse
  them into one notice that carries the detail.
- **The bar is two children lighter in the common case**, and the readout strip's `justify_end`
  layout no longer has to reserve width for a string of unknown length. A long path in a message used
  to be able to push the counters; it cannot any more.
- **`show_notice` is the only way to say something happened.** A future writer that wants a message
  under the editor has to add a field back, and the guard named below fails if it does.

## Verification

- The audit guard *Iteration 66 the status bar carries state, not news (the message slot retired in
  iteration 86)* replaces the guard that asserted the opposite. It pins `bar.child(message)` absent
  from `render_status`, `self.app.status_message` absent from the whole window module, and
  `pub status_message` absent from `AppModel`; then it pins the replacement — `fn show_notice` exists
  and a notice carries `expires_at` — and that the save readout still precedes the counters. The
  comment in `render_status` names the old field, so the assertions name the *use* rather than the
  word: a regression has to bring back both the field and its read to satisfy them.
- Probed by mutation: re-inserting `self.app.status_message = None;` into `render_status` turns that
  guard red.
- The Git half of ADR-0085 keeps its own guard, which is unchanged and still green: no statement that
  writes the bar may mention Git.
