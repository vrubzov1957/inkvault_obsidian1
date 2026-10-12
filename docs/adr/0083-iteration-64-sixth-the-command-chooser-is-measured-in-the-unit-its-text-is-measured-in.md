# ADR-0083 — Iteration 64 sixth: the command chooser is measured in the unit its text is measured in

**Status:** accepted

**Supersedes:** one clause of ADR-0055 §16, quoted:

> "The fixed chrome is one step tighter (`p_4` + `gap_3` + a card's `py_2`, measured to reclaim 32 px
> against the 17.5 px the content overflowed), which is what makes the content *fit* the cap rather than the
> cap trim the content. The rule: **when a bounded dialog has to fit its content, compact the fixed chrome
> and make the content non-shrinkable — never let a content row be the child that gives way.**"

The **second** half of that rule stands and is still guarded: a content row is never the child that gives
way. What is superseded is the first half — *compacting the fixed chrome* as the way to make a bounded
dialog fit its content. Compaction moves a knife edge; it does not remove one. It is also superseded as a
*value*: the chrome is no longer `p_4`/`gap_3`/a card's `py_2`, and ADR-0055's own validation list
("the overlay carries `.p(px(12.0))`", "the scroll viewport at
`.flex_initial()`/`.min_h(rems(0.0 / 16.0))`/`.overflow_y_scroll()`", "compacts its own chrome to
`.p_4()`/`.gap_3()`") is re-pinned to the scaled forms.

## Context

The reader, on the iteration-64 build, with `select.png` of the open chooser:

> "в корне select.png видишь низ обрезан. а точнее во время выбора уровня уценки markdown wasm плагином
> нашим - низ обрезается. может потому что перенесся текст на 2 строки (Apply где видишь), может еще
> почему-то. Но все равно обрезается и предыдущие исполнители пытались это починить и не смогли так как
> не понимали сути почему это происходит - твоя задача понять суть и починить."

and then, unprompted and correctly:

> "эти 2 пункта пролистываются как во внутреннем списке. А визуально мы видим что если бы Apply слово не
> перенеслось бы на новую строку - вероятно было бы нормально по размерам"

The second card of a two-command plugin is cut off, and the list scrolls. Three iterations had already
"fixed" this surface — ADR-0042 §2(a) gave the viewport `flex_initial` + `min_h(0)`; ADR-0055 §16 made the
cards `flex_none()` and compacted the chrome; a later round widened the cap from `relative(0.85)` to
`relative(1.0)` — and every one of them measured a **window** and a **padding** while the text inside kept
growing for a reason none of them named.

### The measurement

Measured from the PNG (1138x522 at 2x, i.e. 569x261 logical) rather than from the comments:

| What | Device px | Logical px |
|---|---|---|
| Dialog | x 5..1122, bottom border y=500 | 558.5 wide, 250 tall |
| Cancel button (its own border runs at x=952 and x=1088) | 952..1089 | 68.5 wide |
| Left column, i.e. the description's box | 19..464 | **445 wide** |
| Description line 1, 85 characters | x 39..897 | **429 wide** |
| Card 1 / card 2 | y 238..362 / y 380..466 | 62 tall / **43 of 62, cut** |

The description is 92 characters at 5.05 px per character, so it needs **465 px** in a box of **445 px**.
It wraps, and the word that wraps is the last one — `Apply.` — exactly as the reader said.

The window is 1224x702 (read from `main_window_state`), so the dialog's `max_h(relative(1.0))` cap is
**678 px** and the content needs roughly 270. The dialog is nowhere near its cap.

### The essence

Two unit systems meet in this dialog, and they are not the same size:

* its **chrome** is written in `rems(..)` and in the rem-derived steps (`p_4`, `gap_3`, `py_2`, `px_3`), and
  the window's rem size is `set_rem_size(px(BASE_REM_SIZE * ui_zoom))`. So the chrome scales with
  **`ui_zoom`**;
* its **text** is `ui_text_px(settings, base)` = `base * clamp(ui_font_size / 13.0, 0.75, 1.7) * ui_zoom`.
  So the text scales with **`ui_zoom` × `ui_font_size / 13`**.

The reader's settings are `ui_font_size: 15.0`, `ui_zoom: 1.0`. The text is therefore **1.1538x** the size
the constants were tuned for, and the box is **1.0x**. At `ui_font_size = 13` the same arithmetic gives
403 px of text in a 454 px box — a comfortable fit — which is why every earlier arithmetic looked right: it
was right for a font size the reader does not use, and the headroom it measured ("14.5 px") is smaller than
one 15.4 % growth step.

That is the whole defect, and it has two consequences that the reports describe separately:

* **the wrap.** The description's box is the dialog's content width *minus the Cancel button*, because they
  share a row. The box is 445 px; the text needs 465. It wraps.
* **the cut card.** The dialog's height comes from an *intrinsic* measurement of its children, in which the
  description is one line. In the final layout it is two, so the header is one line taller than the height
  the dialog was sized for, and a flex column takes that out of the only child allowed to shrink — the
  command viewport. Hence "пролистываются как во внутреннем списке" and a second card cut at 43 of 62 px.
  One description line at this scale is `10 * 1.1538 * 1.42 = 16.4` px, which is the shortfall.

## Decision

**One scale factor, two users.** The expression that scales interface text is extracted:

```rust
fn ui_text_scale(ui_font_size: f32) -> f32 { (ui_font_size / 13.0).clamp(0.75, 1.7) }
```

`scaled_ui_text_px` uses it (unchanged behaviour), and a new length helper uses the same factor:

```rust
fn ui_px(settings: &AppSettings, base: f32) -> Pixels {
    px(base * ui_text_scale(settings.ui_font_size) * settings.ui_zoom)
}
```

**Every length in `render_plugin_command_picker` moves to `ui_px`** — the dialog's `max_w` and padding, the
viewport's `max_h` and `min_h`, the card's `px`/`py`/`gap`, the header's gaps, the Cancel button's padding,
the target row's gap, and the overlay's margin. The dialog is then one object measured in one unit, and at
any `ui_font_size` its box scales in step with the text it holds.

A **zero** length stays in `rems` (`rems(0.0 / 16.0)` for the overlay's insets and the two `min_w` guards):
zero is zero in every unit, and re-spelling it would be churn. The guard states this explicitly rather than
by omission.

`max_h(relative(1.0))` stays as it is: the cap is the window, and the window is not a text.

## Consequences

* At the reader's `ui_font_size = 15` the dialog is 646 px wide, the description's box is 533 px and its text
  needs 465 — it fits on one line, so the header's laid-out height equals the height the dialog was sized
  for and no line is taken from the command list. Both cards are fully drawn.
* At `ui_font_size = 13` every length is byte-identical to before (`ui_px` reduces to its nominal value),
  so the change is invisible at the default and for anyone who has not raised the font size.
* The **class** of defect is closed, not the instance: a `rems` length in this dialog can no longer be the
  thing that decides where a line wraps, because the guard forbids every non-zero `rems` length and every
  fixed spacing step inside it. A future `.gap_2()` cannot reintroduce it silently.
* What remains is inherent to a single-pass layout and is stated as a limitation rather than fixed: the
  dialog's height is still computed from an intrinsic measurement, so a window narrow enough to force the
  description to wrap would still pay for that line out of the list. The fix removes the wrap at the
  dialog's own width; it does not make a wrapped header free.
* The chrome now grows with the interface font size, so the dialog is taller at large font sizes. That is
  correct — a bigger font needs a bigger box — and the cap still bounds it at the window.

## Verification

* New guard `Iteration 64 the chooser is measured in the unit its text is measured in`: the scale is one
  expression and is clamped; `scaled_ui_text_px` and `ui_px` both go through `ui_text_scale`; the chooser
  contains no non-zero `rems` length and no fixed spacing step; and the width that decides the wrap is a
  `ui_px` length.
* Three unit tests pin the arithmetic: a scaled length equals `ui_text_px` for the same base at four font
  sizes and two zooms; it is its nominal value at the reference size; and it grows with the font size
  through the clamped scale and with the zoom multiplicatively.
* Four legacy guards re-pinned to the new values, none weakened: `Iteration 22 small plugin command pickers
  fit complete cards without scrolling` and `Iteration 49 the plugin command chooser keeps its last card
  fully visible` (both had a 1600-character window that no longer reached its own subject once the viewport
  chain grew a comment — they now slice the chain from the scroll id to the first card), `Iteration 55 the
  plugin command chooser is bounded by the window …` (`.p(px(12.0))` → `.p(ui_px(…, 12.0))`), and
  `Iteration 55 a command card is never the child that gives way` (the card's `py_2`, the viewport's
  `min_h`, and the dialog's `p_4`/`gap_3`).
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`, 45 cases, 45
  non-vacuous). `cargo deny` is not installed and was **not run**.
