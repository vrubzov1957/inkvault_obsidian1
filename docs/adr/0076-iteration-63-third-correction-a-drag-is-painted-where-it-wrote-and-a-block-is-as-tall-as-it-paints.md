# ADR-0076 — Iteration 63 third correction: a drag is painted where it wrote, and a block is as tall as it paints

**Status:** accepted

**Supersedes:** one rule in ADR-0039 and one rule in ADR-0074, both quoted below. Everything else in
those records stands — ADR-0039's extent rule and its end-of-document gate, and all of ADR-0074 §1–§2
except the one constant, are untouched and still correct. ADR-0073 §2–§7, ADR-0074 §1 and ADR-0075 all
stand.

> "- **Position** (`top_units`) always comes from the observed capture when one exists, stale or not,
> and only falls back to the stable estimate when no capture exists at all. A one-frame-old
> measurement is one frame of lag; two alternating formulas are a visible flicker."
> (ADR-0039, Decision §"One authority per quantity")

The capture still names the position for a list that something *else* moved. It no longer names it
while a **hand** owns the scroll; there, the position is the stable units the hand itself wrote.

> "Using the **measured** height when the block happens to be laid out was considered and rejected:
> the forward direction must keep the stable estimate … A round trip needs both directions in one
> space, so the estimate wins in both."
> (ADR-0074, Decision §3), on `fn stable_block_height(estimated_row: f32, span: usize) -> f32`

The two directions still share **one** metric, and the round trip is still the identity. What changed
is *which* metric: a block is now sized from the height of its own painted lines when a frame has
painted them, and from the settings estimate only when it has not. The extent stays on the settings
estimate, exactly as ADR-0039 and ADR-0065 require.

## Context

The reader, on the ADR-0075 build:

> "при драг пролистывании по склолл-бару — кажется получше, в нужную сторону листается — но пролистав
> немного оно (и редактор и минимапа) делает рывок-коррекцию — и так через определенное расстояние —
> такое ощущение что или с округлением что-то не так, или менее точный процес идет, или плавный сдвиг
> без учета переносов и слишком медленно двигает попиксельно. и иной системе приходится
> корректировать-нагонять"

and, separately:

> "двойной клик на папку для включения/выключения read-only режима не работает"

So: the **direction** ADR-0075 fixed is now right and the reach ADR-0074 fixed is right, but every
certain distance both the editor and the minimap make a **correction jerk**, as if one system were
lagging and had to catch up. The reader's own three hypotheses — rounding, a less precise process, and
a slow pixel-by-pixel move *that does not account for line wrapping* — are all one sentence, and two of
them are right. There are two independent defects, and neither is a rounding error.

## The measurement

### Defect 1 — the indicators are painted from a frame that has already been left

`editor_scrollbar_observed_units` measures the rows captured by the **previous completed prepaint**.
For a wheel tick that is a few pixels of lag. A drag is not a wheel tick:

* a drag maps the pointer's **absolute** position, so one frame can move the list a whole screenful;
* the mouse-move events of a drag arrive in bursts, and GPUI coalesces them;
* so the capture describes a position the list has *already left* by up to a screenful, and the thumb
  and the minimap band are painted there — behind the pointer — until the next capture updates and
  they snap forward.

That is the "рывок-коррекцию … и так через определенное расстояние", and it is the
"иной системе приходится корректировать-нагонять" exactly: the painted indicators are the other
system, and they are correcting. It is not a rounding error; it is a **one-frame-stale authority**
applied to a gesture that moves a screenful per frame.

### Defect 2 — a source line is not a painted line

`stable_block_height(estimated_row, span)` sized a block as `span` **source lines** of the settings
row height. But the editor wraps: `EDITOR_READABLE_COLUMNS = 83.0` (`crates/app/src/ui/editor.rs:6`)
and `limit_editor_width` defaults to **true** (`crates/core/src/session.rs:389`). A block of `span`
source lines is therefore `span` **wrapped** rows tall, and a wrapped row is several painted rows.

The measurement was available and was being ignored. The pointer-row capture stores one entry per
*line* of a block, and a line's painted height **already contains every wrapped row it occupies** —
so the mean of a block's captured lines is that block's per-line height with the wrap factor in it,
for free, with no wrap model and no column arithmetic.

Sizing a wrapped block short by the wrap factor makes the forward direction (`progress =
offset / block_height`) report too large a fraction and the inverse direction write too small an
offset. Concretely, inside a block whose real height is `k` times the estimate, a drag moved the note
at `1/k` of the pointer's rate — the "слишком медленно двигает" — and then jumped by the shortfall at
the block's end. Once per block. That is the third hypothesis, verbatim: *without accounting for
wrapping*.

## Decision

### 1. The position has a named authority per frame, and a hand owns it

```rust
enum EditorPositionAuthority { Measured, Stable }
```

`WorkspaceWindow::editor_scroll_owned_by_hand()` is true while the editor's own thumb is being
dragged (`scrollbar_drag` with `ScrollbarKind::Editor`) **or** the minimap's band is being dragged —
one gesture on one surface, per ADR-0072. `editor_position_authority()` answers `Stable` then and
`Measured` otherwise, and `editor_scrollbar_frame_units` takes it as a parameter:

```rust
let top = match position {
    EditorPositionAuthority::Measured => observed_top_units,
    EditorPositionAuthority::Stable => stable_top_units,
};
```

Both callers — `scrollbar_metrics`'s editor arm and `minimap_viewport_rows` — pass
`self.editor_position_authority()`, so the thumb and the band still cannot disagree.

This **narrows** ADR-0039 rather than reverting it. ADR-0039's rule exists to stop two formulas
alternating frame by frame *during one gesture*, and it still does: the authority is a pure function
of whether a hand is on the surface, which does not change inside a gesture. What the old rule got
wrong is that a drag is the one gesture that already knows the position it wrote — the round trip
makes the stable units reproduce it exactly — so for a drag the capture is not a fresher answer, it
is a staler one.

`at_real_bottom` deliberately still rides on the capture under **both** authorities. Only a
measurement can know the document end is on screen, and dropping the flag while a hand drags would put
the bottom of the track out of reach — the symptom ADR-0074 §1 was written to fix.

### 2. A block is as tall as the lines it paints

```rust
fn stable_block_height(line_height: f32, span: usize) -> f32 { (line_height * span as f32).max(line_height) }
```

The parameter is renamed `estimated_row` → `line_height`, because it is no longer necessarily an
estimate. `WorkspaceWindow::editor_block_line_metric(block_index)` answers it:

```rust
fn editor_block_line_metric(&self, block_index: usize) -> f32 {
    self.editor_block_line_height(block_index)
        .unwrap_or_else(|| self.editor_scrollbar_row_height())
}
```

and `editor_block_line_height` is the **mean** painted height of that block's captured lines
(`measured_block_line_height`), or `None` when the block has not been painted. Both directions call
the same function for the same block in the same frame, so `progress -> offset -> progress` is still
the identity whichever branch answers.

Why the **mean** and not the sum: a block taller than the painted band would otherwise be sized by
whatever part of it happened to be on screen, and would *grow as the reader scrolled through it*. The
mean of whatever was painted is representative and stable.

Why this is not the thing ADR-0074 §3 rejected: ADR-0074 refused to let **measured row bounds** into
the geometry because it made the thumb flicker and resize during a selection drag (ADR-0039 /
ADR-0065), and ADR-0039's extent rule is about the *extent* — the sum-shaped quantity that resizes.
The value admitted here is a **per-line height**, and the extent is untouched:

```rust
let visible_units = (viewport_height / estimated_row).max(1.0).min(total_units);   // unchanged
```

ADR-0065's rule stands as written. A per-line metric cannot resize anything, because a line's height
does not depend on how many lines are materialized.

### 3. The read-only double click is bound on the breadcrumb row, not on the file-name segment

The gesture existed and was dead. It was bound on **one small child**: the last breadcrumb segment, the
file name — clipped to `max_w(rems(18.0))` with `overflow_hidden()` and ellipsised by
`breadcrumb_parts` when the path is long. Everything else in that row — the folder segments, the `/`
separators, the modified label, and the empty space the `flex_1()` row fills around them — carried
nothing. The reader reported it as "двойной клик на папку … не работает", which is a double click on a
*folder* segment, and the row answered no differently there than on the file name.

The binding moves to `trail` itself, the row that fills the bar's middle:

```rust
let mut trail = div()
    …
    .justify_center()
    .gap_1()
    .id("breadcrumb-trail")
    .on_mouse_down(
        MouseButton::Left,
        cx.listener(|this, event: &MouseDownEvent, _, cx| {
            if event.click_count >= 2 {
                this.toggle_read_only_mode(cx);
            }
        }),
    )
    .text_size(ui_text_px(&self.app.settings, 11.5));
```

This is the same shape the tab strip's empty area uses for *its* double click — a `flex_1`, `h_full`
row with its own id — and that one does answer. The file-title item keeps the **tooltip** that names the
gesture, because the title is the part a reader reads as the document; only the binding moves.

**What this record does not claim.** The first attempt at this fix removed
`.window_control_area(WindowControlArea::Drag)` from `trail` on the theory that AppKit consumes a double
click on a drag region as a window zoom before the app is asked. That theory was then tested against the
vendored crate and **failed**: `window_control_hitboxes` are read in exactly one place
(`window.rs:1138`), inside `platform_window.on_hit_test_window_control`, and the macOS backend's
implementation of that callback is an empty body (`mac/window.rs:1409`) which drops it. Only the Windows
backend consumes the area (`windows/events.rs:874`, `HTCAPTION`). On macOS a drag region therefore cannot
eat a double click, and removing it cannot have been the fix.

The removal is **kept anyway**, because iteration 22's rule is independent of the mechanism: native window
movement belongs on explicit *blank* regions, never on a parent that owns a gesture. The two
empty-breadcrumb placeholders and the traffic-light pad are those blank regions and keep their `Drag`.
What is withdrawn is the *explanation*, and the claim that this was the cause. The tab strip's comment
("Keeping `WindowControlArea::Drag` here lets macOS consume the double click …") makes the same claim
about the same inert path and is wrong in the same way; it is left alone here because it documents a
change made in a different iteration.

## Consequences

* A drag paints the thumb and the minimap band **where the drag wrote**, so there is no correction
  jerk and nothing has to catch up. A wheel is unchanged: it still reads the capture.
* Inside a wrapped block a drag now travels at the pointer's rate instead of at a fraction of it, so
  the note no longer lags the hand and no longer jumps at the block's end.
* The two directions still share one metric per block and the round trip is still the identity; the
  identity is now pinned twice — once at the settings height, once at a measured one.
* The extent still cannot resize during a gesture (ADR-0039 / ADR-0065), and the end of the note is
  still reachable by dragging (ADR-0074 §1).
* Double-clicking anywhere on the breadcrumb — file name, folder segment, separator, modified label or the
  space around them — toggles read-only mode, as the tooltip has been claiming all along.
* Native window dragging from the header is unchanged wherever it was genuinely available — the blank
  placeholders and the traffic-light pad.

## Verification

* `scripts/source-audit.sh` guard **`Iteration 63 a hand drag is painted where it wrote and a block is
  as tall as it paints`** (`PY63E`, new): `editor_scroll_owned_by_hand` names both gestures and no
  other kind; `editor_position_authority` branches on it; the resolver takes
  `position: EditorPositionAuthority` and selects `observed_top_units` / `stable_top_units`
  accordingly, with `at_real_bottom` passed through from the capture under both arms; both call sites
  pass `self.editor_position_authority()`; and the new unit test exists.
* Guard **`Iteration 63 an editor drag names a source-line position and its round trip is the
  identity`** (`PY63A`, re-pinned): `stable_block_height` carries the `line_height` formula,
  `measured_block_line_height` carries its mean and its guard against non-finite and zero heights,
  `editor_block_line_metric` falls back to `self.editor_scrollbar_row_height()`, **both** directions
  call `self.editor_block_line_metric(item_ix)`, and the extent line is asserted **unchanged**.
* Guard **`Iteration 63 the file title and the tabs carry the read-only lock`** (`PY63D`, extended): the
  `trail` chain — sliced from `let mut trail = div()` to the next `.text_size(` — must **carry** the
  double-click listener and its own `.id("breadcrumb-trail")`, and must **not** contain
  `window_control_area(WindowControlArea::Drag)`; and the `let item = if is_file {` branch must contain
  no `on_mouse_down` at all, so the binding cannot creep back onto the one segment that did not answer.
  Both halves are needed: the first alone is satisfied by a binding anywhere in the function.
* `cargo test -p inkvault-app`:
  * `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` — one capture, two authorities:
    `Stable` answers the stable 700.0 and `Measured` the observed 10.0; `at_real_bottom` stays true
    while dragging under both; and with no capture at all the two authorities agree.
  * `a_block_is_as_tall_as_its_wrapped_lines_paint` — rows of height 87 for block 0 answer
    `Some(87.0)`, block 1 answers `Some(29.0)`, an unpainted block answers `None`, degenerate
    zero-height rows are ignored; and `stable_block_height(87.0, 2)` is three times
    `stable_block_height(29.0, 2)` while the round trip is still the identity at the measured height.
* **The runtime proof is still the reader's hand.** No automated test in this repo can press a
  scrollbar or double-click a breadcrumb. What is asserted here is the structure and the arithmetic.

## Related

* `docs/adr/0039-…` — the authority rule this narrows, and the extent rule it leaves alone.
* `docs/adr/0065-…` — the extent must keep the settings-only metric.
* `docs/adr/0072-…` — one gesture on one surface; a drag calls `apply_scrollbar_progress` directly.
* `docs/adr/0074-…` — the record whose block-height constant this refines.
* `docs/adr/0075-…` — the sign of the in-block offset, which this leaves alone.
* `docs/architecture/inkvault-iteration-22-performance-settings-note.md` §7 — native window movement
  belongs on blank regions only.
* `.workbuddy-ai/memory/gpui-0.2.2-gotchas.md` — the `WindowControlArea` entry.
