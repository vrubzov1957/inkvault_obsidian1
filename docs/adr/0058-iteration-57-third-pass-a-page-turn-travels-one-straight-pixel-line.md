# ADR-0058 — Iteration 57 third pass: a page turn travels one straight pixel line, and the page history is keyed on the settings rather than on the frame

**Status:** accepted

**Supersedes:** ADR-0056, in one place.

ADR-0056 decided that

> "The move is animated through the shared editor scroll tween (`request_animated_editor_scroll_to_offset` +
> `start_pending_editor_scroll_tween`): the interpolated frames travel through source lines and the **last
> frame lands on the requested offset**, because a page turn's landing position is what the next turn
> measures from."

The last half of that is unchanged and still binding: the last frame *does* land on the requested offset, and
it is still what the next turn measures from. What is replaced is **how the frames get there**. Interpolating
"through source lines" put every frame but the last on a block boundary and left the final frame to make up
the difference — a correction, arriving after the animation had already read as finished. A turn with a
measured path now interpolates its own pixel span, so the last frame is the last point on the line the
earlier frames were already on.

ADR-0056's rule that "a page is a screen distance in pixels, never a count of items and never a count of
source lines", its remembered history stack, the settle-after-landing, the refusal at the document end, and
the enabled state being the same question as the target are all **unchanged and still binding**. ADR-0057's
content-space arithmetic for *naming* the target is unchanged as well; this ADR is about the travel to it.

## Context

ADR-0057 removed the drift in the *step*: the target is measured from the reader in the frame's own content
space, so a stale frame no longer charges the turn for the gap. The reader reported the step as fixed — a
page turn now moves a full page, every time — and two defects survived it:

> *"better, but there is still drift when paging one way and then the other with the up/down buttons — and we
> noticed that it animates and then **slips back a couple of lines**, i.e. it compensates after the animation.
> It should compute where it is going correctly before the transition."*

The second half of that is a precise description of the code, and the diagnosis follows from reading the
tween rather than from guessing at the arithmetic.

`start_pending_editor_scroll_tween` interpolated the travel through **source lines**:

```rust
let line = editor_scroll_tween_line(start_source_line, request.source_line, step, frames);
workspace.scroll_editor_to_source_line(line, cx);          // every frame but the last
```

`scroll_editor_to_source_line` scrolls the *block containing* a line to the top of the viewport. So every
interpolated frame sat on a block boundary, while the landing the turn had measured is a `(block, pixel
offset)` — the boundary plus up to a whole block. The final frame then applied that landing:

```rust
if step == frames && let Some(landing) = request.landing {
    workspace.scroll_editor_to_list_offset(landing, cx);
```

That is the slip. The curve is a cubic ease-out, so its frame-to-frame distances are *non-increasing* and its
last frames move under a pixel — and then the final frame moves by up to a whole block. The reader watches the
page settle and then jump. It is worse than no animation, because the arrival is the one frame that has to be
right and it is the one frame that is late.

Two smaller defects sat behind the reversal drift:

* **The page history's staleness key read the frame.** `record_editor_page_target` keyed the history on
  `(viewport width, viewport height, editor_page_row_height())`, and `editor_page_row_height()` prefers
  `editor_measured_row_height()` — the mode of the heights the *previous frame painted*. That is the right
  height for the overlap and the wrong one for a staleness key: it changes with **which blocks happen to be
  painted**, so the history could decide it was stale while the reader sat perfectly still, throw the
  remembered positions away, and send the next page up to a block boundary computed by
  `editor_page_metric_target` — a different distance from the page down that preceded it.
* **A turn in flight cleared the history.** The down branch cleared the stack when `anchors.last()` no longer
  matched `logical_scroll_top()`. Mid-animation those two *always* disagree — the list is between the
  position the history records and the one it was asked for — so a second press during an animation rebuilt
  the history out of a position the reader was never shown, and the page up that followed returned to it.

## Decision

**A page turn with a measured path travels one straight pixel line, and the line is a scalar offset into a
single item.** The list reads `ListOffset` as the linear position `top_of(item) + offset_in_item`, so an
offset into one item *is* a distance on the page. `EditorPagePath { anchor, from, to }` names the turn, and
every frame — the last included — is `path.at(eased)` for the one shared curve. The two directions differ
only in which item the path is anchored on and which end of the span the reader is at:

* **Down** travels one step below the reader, so `anchor` is the item the list is scrolled to — the top of the
  whole path — and the offset grows from the reader's own offset into it by one page.
* **Up** travels onto the remembered position one step above the reader, so `anchor` is *that* position's
  item — again the top of the whole path — and the offset shrinks from one page above it down onto it.

**The anchor is always an item whose top is at or above the whole path, so the offset never goes negative.**
That is a requirement, not a preference: the list paints its leading overdraw by walking *upward* from
`offset_in_item`, and it only ever **measures** the items it finds there — it never lays them out. A negative
offset would therefore leave the screen above the anchor measured but unpainted while the viewport claimed to
be there. The cost of the constraint is that the frames between the endpoints are expressed in an item that
may be a page above them, so the list lays out the items in between as well; that is bounded by one page and
lasts nine frames.

**One curve for every animated editor scroll.** `editor_scroll_eased(step, frames)` is the ease-out
`1 - (1 - t)^3`, and `editor_scroll_tween_line` now calls it rather than inlining it. The pixel path and the
source-line path therefore put the same number in, and the two animations agree frame for frame without either
knowing about the other.

**The page history's staleness key is the settings-derived row height, never the frame's.**
`editor_page_metric_row_height()` is split out of `editor_page_row_height()` for exactly this: it is a pure
function of the font size and the UI zoom, so it changes when the layout changes and not when the painted set
changes. The overlap still prefers the measured height, which is what it is for.

**A turn in flight owns the position.** The down branch's staleness clear is gated on
`editor_page_turn == EditorPageTurn::Idle`, which is the same reasoning `editor_page_remembered_target`
already used for the up direction.

**The path is built before the history is recorded.** A page up reads both the position it is returning to and
the span of the turn that left it, and recording *this* turn is what pops that position off the stack.
Building the path afterwards reads the wrong entry.

## Consequences

* The animation is one mechanism, so the "arrival" is no longer a separate behaviour to reason about: the
  final frame restates the requested landing, and that landing is provably the same point `path.at(1.0)`
  names, because `to = from + step` and the landing was measured as `reader + step`. Taking the request rather
  than the curve's end makes that a fact of the code instead of a property of the arithmetic, at no cost — it
  is the same position.
* The invariant that replaced "the last frame is the arrival" is stronger and testable on its own: an
  ease-out is concave, so its frame-to-frame distances are **non-increasing**, and a turn whose last frame
  moves further than the frames before it is a turn being corrected after it finished. The tests assert
  monotone motion, containment inside the span, the first frame landing on the reader, and deceleration — in
  both directions, at three frame lags.
* The page up's span is the *current* page step, not a recorded one, because the history only survives while
  the geometry is unchanged. The two are the same number whenever the history is alive, which is the
  condition under which a page up can be offered at all.
* One imprecision remains, at the document end and only there. A turn whose request the list clamps to the
  last full screenful travels less than a page, but the history records the step that was asked for; a page up
  from that position therefore starts its animation a clamp's width below the reader and nudges forward on its
  first frame. It is bounded by the clamp and it is not a bounce — the frames are still one line — but it is a
  real edge, and closing it would need the span measured from the frame that landed.
* `offset_in_item` now routinely exceeds the anchor item's height *during* the animation. ADR-0057 already
  established that this is legal and load-bearing; this ADR makes it the normal case for eight of nine frames
  rather than an edge, so any code that assumes `offset_in_item < item height` would break page turns.
* The `EditorScrollRequest` gains a `path`, and a request with a path ignores the source-line interpolation
  entirely. The other three tween callers — the minimap's click animation, `scroll_editor_to_top`, and the
  centred find/link jumps — have no landing and no path, so they are untouched and keep the source-line
  travel they were designed around.

## Verification

* `scripts/source-audit.sh` guard `a page turn animates along one straight pixel line` (new): pins the
  `EditorPagePath` type and that a frame is a point on the line (`px(self.from + (self.to - self.from) *
  eased)`) with **no rounding** in it; the shared curve and that `editor_scroll_tween_line` calls it rather
  than re-inlining it; both path builders and the anchor rule in each (the reader's item for a down, the
  destination's item for an up); `editor_page_step_px` as the same subtraction read back as a distance; and
  that a page up with nothing remembered returns `None` rather than inventing a path.
* `scripts/source-audit.sh` guard `the editor page controls turn one animated page and jump to the edge on
  shift`, extended: the tween's path branch and that it comes **before** the source-line one (asserted as an
  index comparison, because the branch order is the whole fix); the staleness key being the metric height and
  **not** the measured one; the in-flight guard on the down branch; and the path being built before the
  history is recorded (also an index comparison).
* Both guards were proven able to fail with `guard_probe.py` (`cases.iteration-57.json`, 119 cases, of which
  18 are new and four stale ones were repaired to the constructs that now carry their invariants).
* `cargo test --workspace --locked`, including three new tests in `crates/app/src/ui/window.rs`:
  `a_page_turn_animates_as_one_decelerating_motion_in_both_directions`,
  `a_page_up_animates_from_the_reader_onto_the_remembered_position`, and
  `the_old_line_interpolation_slips_after_the_animation_ends`. The third is the discrimination proof: it
  builds the sequence the old mechanism produced and asserts the distances *rise* on the final frame, which
  is the opposite of what the first asserts about the new one, so the two pin the behaviour from both sides.
  The first was confirmed to fail against a path that travels half a step, with the reported symptom —
  `down: frame 9 moved 371.5 after 3.56, so the turn is not decelerating`.
* `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`.
