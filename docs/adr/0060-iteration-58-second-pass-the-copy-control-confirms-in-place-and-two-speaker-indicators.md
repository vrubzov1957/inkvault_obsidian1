# ADR-0060 — Iteration 58 second pass: the copy control confirms in place, and two speaker indicators answer two different questions

**Status:** accepted

**Supersedes:** nothing. This record adds two decisions to iteration 58; every rule in ADR-0059 stands.

## Context

Two requests arrived after ADR-0059 was written and accepted, so they are recorded here rather than by
editing a frozen record.

1. **The code block's copy control gave no sign that it had copied.** A code block carries a `COPY` control in
   its top-right corner. Pressing it copied the block and raised the `Code copied` notice, but the control
   itself never changed — so the feedback for the one control the reader is looking at arrived somewhere else
   on the screen, and a reader who copied the same block twice had no way to tell the second press from the
   first.
2. **Nothing on screen said whether Read Aloud was on this note, or whether sound was coming out.** Read Aloud
   is a plugin that plays a note aloud, can be paused, and can be reading a note other than the one on screen.
   Two different questions are worth answering — "is the voice on *this* note" and "is sound playing right
   now" — and neither was answered anywhere in the shell chrome. The reader could not tell, without opening the
   plugin's panel, whether a session was live, and could not get back to the note being read when it was not
   the one in front of them.

## Decision

### The copy control confirms in place

**The control's own label is the confirmation.** The row is told `code_copy_confirmed: bool`; the label is
`COPIED` while confirmed and `COPY` otherwise, and the colour is the accent while confirmed and the muted
chrome otherwise. No second widget appears beside it — the control that was pressed is the control that
answers, which is what makes the confirmation land where the reader is already looking.

**The confirmation is addressed by (document, block) and a monotonic token.**
`CodeCopyConfirmation { document_id, block_index, token }` names *which* copy is being confirmed. The document
is part of the identity because every note has a block 3; the token is the identity the expiry can check,
because the label reverts on a timer rather than on the next click and the timer has to know whether it is
retiring *its own* confirmation. `confirm_code_copy` bumps `code_copy_token`, stores the confirmation, and
spawns a task that waits `CODE_COPY_CONFIRMATION_TTL` (3 s) and clears the slot **only if the token still
matches** — so copying a second block while the first is still confirmed replaces the slot, and the older timer
finds a token it does not own and leaves the newer label alone.

**The control reserves the wider label's width.** `CODE_COPY_CONTROL_MIN_WIDTH` (46 px) is the width of
`COPIED`, applied as `min_w`. The control sits beside the language chip, so a label that grew the box would
shift the chip left for the three seconds the confirmation is up; reserving the wider label costs the
difference between the two labels once and keeps the header still.

**The `Code copied` notice stays.** The in-place label answers "did *this* control do something"; the notice
answers it for a reader who copied from the keyboard or who was looking elsewhere. They are not two copies of
one signal — one is anchored to the control, the other to the action.

### Two speaker indicators, because there are two questions

**The breadcrumb's speaker asks "is the voice on *this* note".** `read_aloud_targets_active_document()` is true
when a plan exists, the plan's document **is** the active document, and the status is not
`Idle | Finished | Error`. `Idle` is not a session; `Finished` and `Error` leave no queue to report; a
**pause** is a session the reader has not stopped, so a paused note still counts. The glyph is the Read Aloud
plugin's own speaker, painted in the accent, appended **after** the read-only lock so it is the breadcrumb's
last element: the lock qualifies the file's permissions, the speaker qualifies the session over the file.

**The status bar's speaker asks "is sound playing right now".** `read_aloud_is_audible()` defers to
`ReadAloudState::is_audible()`, the worker's own answer to "a chunk is playing", so it is true only while audio
is actually produced: `Preparing` is silent, a pause is silent, a finished session is silent. It is
deliberately *stricter* than the breadcrumb predicate, because it answers a different question. The button is
built only when the answer is true and is inserted into the status strip **before** the readouts gate, so it
sits immediately left of `Saved` and does not depend on the `show_status_bar` preference. No audio → no
glyph.

**Both speakers lead to the same place.** The status-bar button's click runs
`follow_read_aloud_position`: it resolves the plan's document to its file (`file_id_for_document`, a single
field read on `Document`), navigates there in the **current tab** when it is not already the active document,
scrolls the spoken chunk into view (`ensure_current_read_aloud_visible`), places the caret at the current
segment's source start, focuses the editor and notifies. So the indicator is also the way back to a note being
read in another tab — the "follow up" the request asks for.

## Consequences

* The copy confirmation is a state the frame reads, not a second element: the row's `code_copy_confirmed`
  argument comes from `workspace.code_copied` compared against `(document_id, index)`, so the same block in
  another note is never confirmed by this note's copy.
* The 3 s revert is a spawned task per copy, and the token is what keeps N overlapping confirmations from
  clearing each other. Without the token a fast second copy would be un-confirmed by the first copy's timer,
  which is the failure the token exists to prevent.
* `CODE_COPY_CONTROL_MIN_WIDTH` is a *reservation*, not a style: it is sized from the longer label so the
  language chip beside it does not move when the label grows.
* The two speaker predicates are intentionally different and both are documented at their definitions. A
  reader who sees the breadcrumb speaker and no status-bar speaker is looking at a paused or preparing
  session — the breadcrumb says "this note is being read", the status bar says "sound is playing".
* The status-bar speaker is outside the readouts gate, so hiding the status readouts does not hide the fact
  that audio is playing. That is deliberate: it is not a readout about the document, it is a control.
* `is_audible()` is the player's answer rather than a status comparison, so the status-bar glyph cannot claim
  sound while the player is draining silence. This is the ADR-0046/ADR-0047 "a drained player is not a
  finished chunk" distinction, reused rather than re-derived.

## Verification

* `scripts/source-audit.sh` guard `Iteration 58 the code block copy control confirms in place` (new): pins the
  row's `code_copy_confirmed: bool` argument, the `COPIED`/`COPY` label choice and its accent/muted colour,
  that the control paints the label rather than a literal, the `min_w` reservation from
  `CODE_COPY_CONTROL_MIN_WIDTH`, the click's `confirm_code_copy(copy_document, index, cx)`, and — in
  `confirm_code_copy` — the stored confirmation, the `Timer::after(CODE_COPY_CONFIRMATION_TTL)`, the
  token-matching expiry, and the 3 s constant.
* `scripts/source-audit.sh` guard `Iteration 58 the breadcrumb shows the speaker while the voice is on this
  note` (new): pins that the speaker is painted **after** the read-only lock in `render_document_breadcrumbs`,
  that it is gated on `read_aloud_targets_active_document()`, and that the predicate compares the plan's
  document to the active document and excludes exactly `Idle | Finished | Error` (a pause still counts).
* `scripts/source-audit.sh` guard `Iteration 58 the bottom bar shows the player speaker while sound is
  playing` (new): pins that the speaker is inserted **before** the readouts gate (so it leads the strip and
  sits left of `Saved`), that it is built only when `read_aloud_is_audible()`, that the predicate defers to
  `ReadAloudState::is_audible()`, and that the button carries `status-read-aloud`, the plugin glyph and the
  `follow_read_aloud_position` click.
* All three guards were proven able to fail with `guard_probe.py` (`cases.iteration-58.json`).
* `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo fmt --all --check`.
