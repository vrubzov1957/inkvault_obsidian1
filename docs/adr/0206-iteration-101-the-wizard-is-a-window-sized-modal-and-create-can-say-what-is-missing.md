# ADR-0206: The create-protected-vault wizard is a window-sized modal, and Create can say what is missing

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

The wizard was built as a `div()` appended to the landing root, with `modal_backdrop()` inside it.
`modal_backdrop` is `absolute + size_full`, and a `div()` is `position: relative` with an automatic
size — so the backdrop resolved against a **zero-width flex item at the right end of the landing
row**, not against the window. Four field reports had one cause:

* the panel was centred inside a box with no width, so half of it sat past the right edge;
* the Cancel/Create row was laid out below the window's bottom edge, so the reader saw no Create
  button at all;
* `Choose…` was off-screen and could not be pressed;
* `.occlude()` covered no pixels, so the ordinary-vault rows under the backdrop were still live and
  the dialog was transparent to the pointer.

Separately, Create was `enabled = ready_to_create()`, and a disabled `dialog_button` paints muted and
carries no click handler. A reader who had filled the form in but missed one line got a dead button
and no statement of what was missing.

## Decision

The wizard root is a **window-sized overlay**: `absolute + top_0 + left_0 + size_full`, painted as
the last child of the landing root so it covers the vault menu as well as the action rows. The
backdrop keeps its own `absolute + size_full + occlude`, which now means what it says.

The panel is bounded rather than content-sized — `max_h(DefiniteLength::Fraction(0.92))` — and holds
exactly four items: the title `modal_panel` gives it, the description, a **body** and a **footer**.
The body is `flex_auto()` + `min_h(px(0.0))` + `overflow_y_scroll()`; the footer is `flex_none()`
and is the last child. `flex_auto` rather than `flex_1` is load-bearing: `flex_1` is `flex-basis: 0`,
and against a panel whose height is auto (bounded by `max_h`, never given a height) a zero basis
makes the body's hypothetical height zero and the form collapses to its title.

Create is `enabled = !busy` and `primary = ready_to_create()`: always pressable while the form is
idle, accented only when it validates, and a press on a half-filled form answers through
`submit_create_encrypted` with the same `validation_error()` text Enter uses.

The landing row's button label is **"Set password"** (ru: «Задать пароль»). The row title already
says *create*; the button names the step that distinguishes this row from the plain vault above it,
and neither «Protect» (a state change on something that exists) nor «Set up» (a settings screen)
describes what the dialog does.

## Consequences

The wizard cannot overflow the window at any height or width, the footer cannot be scrolled away or
shrunk, and a click on the backdrop cannot reach the landing rows behind it.

The body scrolls only when the window is shorter than the form; at ordinary sizes nothing scrolls
and the dialog reads as one screen, which is what the report asked for.

The vault contract is untouched: the fields still hold `SecretLine`, nothing is written before
Create, and a cancelled wizard leaves nothing to clean up.

Pinned by the audit guard *Iteration 101 the create-protected-vault wizard is a window-sized modal
with a footer that cannot leave*.
