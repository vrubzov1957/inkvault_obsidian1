# ADR-0082 — Iteration 64 fifth: the code-copy control is hit at a size it is not drawn at

**Status:** accepted

**Supersedes:** nothing. The control's id, its label, its confirmation behaviour and its payload are all
unchanged; this record adds a hit surface under it.

## Context

The reader, on the ADR-0077 build:

> "область вокруг «copy» у блоков кодовых слишком маленькая. если можно сделать чтобы побольше область
> реагирующая на нажатие была, лёгкая невидимая обложка вокруг текста а не сам текст только. Но не увеличивая
> визуальный размер (должно быть размером в 1 строку)"

The control is a 22 px-tall box holding the word `COPY` at 10 pt. Its own box **was** its hitbox, so the
target was exactly the glyphs — a few dozen pixels wide and one line tall, sitting in the top-right corner of
a code block. The report is precise about the fix it wants: a larger *reacting* area, no larger *drawn* area.

## Decision

The control becomes two elements:

1. a **visual** label — the same box, the same padding, the same text size and colour, carrying no id and no
   handler of its own;
2. an **invisible cover** laid over it, and a few pixels past it on every side
   (`top`/`bottom` −4 px, `right` −6 px, `left` −3 px), carrying the id, the pointer cursor and the click.

The cover is painted after the label, so it is what the pointer meets; it paints nothing, so the drawn size is
unchanged. The hover feedback stays on the label, reached through a `group` the cover belongs to, so the
highlight is still exactly the size of the control rather than the size of the target.

The **left inset is deliberately smaller than the row's gap** (`gap_1`, 4 px): the cover must never reach the
language chip beside it, or a reader aiming at the language would copy the block.

## Consequences

* The reacting area around `COPY` is roughly twice as tall and 9 px wider than the drawn control, with no
  change to the layout, the text, or the confirmation behaviour.
* The hover highlight and the pointer cursor do not move outward with it, so the control still *looks* the
  size it is.
* The cover cannot overlap the language chip, which stays its own target.
* Nothing about the payload path changes: `stop_propagation`, the deferred `to_owned()` and the confirmation
  token all stay exactly where they were.

## Verification

* `scripts/source-audit.sh`: the existing `code block copy control writes clipboard` and
  `code-copy payload allocation is deferred until click` guards still hold, because the id and the click
  closure are unchanged; a new
  `Iteration 64 the code-copy control is hit at a size it is not drawn at` guard pins the two-element shape,
  the cover's id and click, the label's `group_hover`, and the left inset staying inside the row's gap.
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`). `cargo deny` is not
  installed and was **not run**.
