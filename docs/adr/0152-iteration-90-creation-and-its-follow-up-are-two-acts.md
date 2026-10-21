# ADR-0152: Iteration 90 — creation and its follow-up are two acts, and navigation answers for itself

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0032

## Context

The reader reported that pressing "create note" while the current tab is **locked** jumps the note
they are reading to its first line.

`AppEvent::ItemCreated` created the file, called `navigate_to_file(file_id, CurrentTab)`, and then —
if the gesture had asked for the note to be opened — called `focus_editor_body_start()`. A locked
tab refuses the navigation (and says so with a notice), but the follow-up ran unconditionally on the
*tab*, which still showed the old note. The result was the locked note's caret and scroll moving to
its first line: a jump the reader never asked for, caused by an act that never happened.

## Decision

**Navigation says what it did, and a gesture whose follow-up belongs to the tab asks before acting.**

`navigate_to_file` returns `NavigationOutcome::{Opened, AlreadyShown, RefusedLocked, Unsupported}` —
the four answers the call site can act on, instead of a `()` that left "the tab changed" and "the
tab refused" indistinguishable. The early returns that used to be bare `return;` now name
themselves.

`ItemCreated` asks, and the answer decides both halves of the gesture:

- a `RefusedLocked` answer opens the note in a **new tab** — the lock is a statement about *that*
  tab, and opening a tab is untouched by it;
- the follow-up runs only when `created_note_is_on_screen(outcome, active_file, file_id)`, i.e. the
  answer is `Opened` or `AlreadyShown` **and** the model agrees the tab shows the created file. An
  answer describes what navigation asked for; the model is the authority on what the tab shows now.

## Consequences

- Creating a note in a locked tab never moves the locked note, and the new note still opens (in a new
  tab) with the caret in its body.
- A caller that only wants navigation ignores the answer; a caller with a follow-up cannot compile
  its way into treating "refused" as "arrived".
- Pinned by `a_created_notes_follow_up_waits_for_it_to_be_on_screen` and by the audit guard on the
  two named returns.
