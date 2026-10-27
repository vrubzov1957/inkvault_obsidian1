# ADR-0197: Iteration 98 — the launch hint fits one line, and the catalog is what keeps it there

- Status: Accepted
- Date: 2026-10-27

## Context

Item 5: the Markdown-cleanup launch panel's controls are clipped and the reader has to scroll to reach
them. The report is explicit that previous attempts to fix the *layout* (tuning paddings and gaps) did
not hold, and asks for a simpler rule: the hint text
(`"Choose a transform mode. The note stays unchanged until you review the diff and press Apply."`, 92
characters English, 109 Russian) must fit **one line** and be **≤ 80 characters in every locale**.

The panel lays the header, the hint and the two command cards in one column, and that column's height
is taken out of the scrollable command list below. A hint that wraps therefore pushes the last card out
of reach — which is the clipping, seen from the other end.

## Decision

**The hint is short in the source, `whitespace_nowrap` in the renderer, and bounded in the catalog.**

- The sentence becomes `"Choose a command. The note changes only after you review and press Apply."`
  (73 characters).
- The description element also gets `whitespace_nowrap()` and `overflow_hidden()`, so it cannot wrap
  whatever the text system reports — the layout is a promise, not a measurement.
- `i18n::tests::the_plugin_launch_hint_fits_one_line_in_every_catalog` asserts the source sentence and
  **every** translation are ≤ 80 characters and contain no newline. The sentence the reader sees is the
  translated one, so the bound has to be checked per catalog, not only in English.

## Consequences

- The panel's height no longer depends on the language or the reader's font size, so the command cards
  stay reachable.
- A future translator who writes a longer sentence fails the test rather than re-introducing the
  clipping — the failure names the language and the length.
- The shorter sentence drops the words "transform mode" (the command cards already name the modes) and
  keeps the two facts that matter: nothing changes until you review, and Apply is what commits it.
