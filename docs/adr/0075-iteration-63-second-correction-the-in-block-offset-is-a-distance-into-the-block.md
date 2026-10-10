# ADR-0075 — Iteration 63 second correction: the in-block offset is a distance *into* the block

**Status:** accepted

**Supersedes:** one rule in ADR-0074, quoted below. Everything else in ADR-0074 stands — the revert of the
pixel-domain drag, the shared row metric, the one block height, and the round-trip identity are all
untouched and still correct. ADR-0073 §2–§7 (the reveal before the jump, the session-liveness rule, the
table-selection change) also stand.

> "The inverse direction, and the exact inverse of [`stable_fraction_within_block`]: for
> `target_units = block_start + fraction * span` it returns `-stable_block_height * fraction`."
> (ADR-0074, Decision §2)

The returned offset is now **positive**. The round trip is unchanged — it was, and still is, the identity —
but the sign was wrong, and the sign is half of what a `ListOffset` means.

## Context

The reader, on the ADR-0074 build:

> "работает, неплохо. но при drag минимапы и скролла — легкие подергивания и минимапы-битмапы и редактора — а
> точнее например тянем скроллбар вниз, страница должна вверх идти — а мы видим что и скроллбар идет вниз
> (верно) и текст редактора идет вниз (не верно) а затем рывком перескакивает вверх (направление вверх
> верно, рывок не верно). найди в чем дело"

So: drag the thumb **down** → the note should scroll down (the text moves up). The thumb moves down, which is
right; the text also moves **down**, which is wrong; and then it **snaps** up. The wrong-direction drift and
the snap repeat once per block, all the way down the note.

## The measurement

`ListOffset::offset_in_item` is the distance from the block's own top to the viewport's top. GPUI 0.2.2 reads
it as a **non-negative magnitude into the item**, in five places at once:

| Site | Code | Reading |
|---|---|---|
| `list.rs:333` | `cursor.start().height + current_offset.offset_in_item` | added |
| `list.rs:467` | `summary.height + logical_scroll_top.offset_in_item - drag_offset` | added |
| `list.rs:482` | `let start_y = cursor.start().height + scroll_top.offset_in_item;` | added |
| `list.rs:707` | `scroll_top.offset_in_item = scroll_top.offset_in_item.max(px(0.));` | clamped at zero |
| `list.rs:813` | `item_origin.y -= layout_response.scroll_top.offset_in_item;` | subtracted |

The last one is the whole bug. A **negative** offset is not a scroll backwards; it is a *subtraction of a
negative*, so the block is painted **lower** by the offset's magnitude. The reader sees the text move down.
Then the pointer crosses into the next block, `item_ix` increments while the fraction restarts at zero, and
the block jumps back up by its own height — the snap. Once per block.

The round-trip test could not catch this: it compares the offset against `stable_fraction_within_block`, which
takes `.abs()`, so a sign flip is invisible to it. The magnitude was right the whole time.

**The same sign error existed once more**, in the scroll-to-top tween (`scroll_editor_to_top`):

```rust
offset_in_item: px(-start_offset_px * remaining_factor),     // before
offset_in_item: px(start_offset_px * remaining_factor),      // after
```

It was self-consistent with the negative convention, so the animation looked right — but it was animating
inside the negative space, and the moment the write side flipped it would have begun the animation with a
jump *down* before travelling up. Both sites are flipped together.

## Decision

1. `stable_offset_within_block` returns `px(stable_block_height(estimated_row, span) * fraction)` — positive.
   The sign is now part of its documented contract, with the five GPUI sites named so the next reader does
   not have to rediscover them.
2. The scroll-to-top tween animates the same positive offset down to zero.
3. `stable_fraction_within_block` keeps its `.abs()`, now documented as deliberate: the app writes a positive
   offset, while GPUI's own autoscroll path can store a negative one (`list.rs:825`, `:851`), and both name
   the same distance.
4. The round-trip test asserts `offset >= px(0.0)` for every combination it already covers, so the sign is
   pinned by a test rather than by the sign happening to be right.

## Consequences

* A drag moves the text in the same direction as the thumb, continuously, with no per-block snap.
* The scroll-to-top animation no longer begins by pushing block 0 down.
* The round trip is still the identity; it is now the identity *and* the right sign.

## Verification

* `scripts/source-audit.sh` guard **`Iteration 63 an editor drag names a source-line position and its round
  trip is the identity`** (extended): `-stable_block_height` must not appear in the code of
  `stable_offset_within_block`, and `scroll_editor_to_top` must animate `px(start_offset_px *
  remaining_factor)`.
* Guard **`Iteration 63 the file title and the tabs carry the read-only lock`** (new, same iteration) — see
  below for the two UI gestures this iteration also added.
* `cargo test -p inkvault-app` — `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` now also
  asserts the offset is non-negative across four row heights, four block spans, three block starts and five
  points inside the block.
* **The runtime proof is the reader's hand**: drag the thumb down and watch the text move up, once, smoothly.

## Related

* `docs/adr/0074-…` — the iteration-63 correction this refines.
* `docs/adr/0073-…` — the iteration-63 record.
* `.workbuddy-ai/memory/gpui-0.2.2-gotchas.md` — the `ListState` entry, which now carries this sign rule
  alongside the "no total content height" rule.
