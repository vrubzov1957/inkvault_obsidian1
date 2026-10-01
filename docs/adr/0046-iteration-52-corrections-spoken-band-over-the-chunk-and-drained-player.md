# ADR-0046: Iteration 52 corrections — the spoken band composites over the chunk and spans only the row's text, a drained player is not a finished chunk, and the pane toggle moves left of fullscreen

- Status: Accepted
- Date: 2026-10-01
- Supersedes: three rules, all from **ADR-0045**, quoted in Context §1–§3 and now replaced. From §1:
  the band is no longer "inserted before the text child" and no longer spans "the layout's
  `bounds().size.width`". From §4: the pane toggle is no longer "placed after the editor-fullscreen
  control". From the Consequences: "A pause that lands after the chunk's player has already exited
  still advances to the next chunk on resume" is no longer true — it now replays the same chunk. It
  also raises the two `ReadAloudLineBackground` alpha literals ADR-0045 §1 pinned, because the band's
  compositing order changed underneath them. Nothing else is replaced. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.33`
  amendment section.

## Context

The packaged application was run against the Iteration 52 build, and the first field report came back
as one sentence and three items:

  > It works, but there are a couple of bugs:
  > - Tweak the line highlighting a bit: right now, it’s invisible against the chunk's yellow background 
  > and spans the entire width of the line (which is incorrect). It used to be better and clearer—it was 
  > more visible and only spanned the width of the text itself. Figure out how to fix that.
  > - When resuming playback after a pause, it starts from the point where it stopped, but after about 
  > a second, it skips to the next chunk anyway. Something is interfering and hijacking playback control. 
  > Find the cause and fix it so there’s no skipping, and playback resumes exactly from the point within
  > the current chunk where it was paused.

and, as an addendum, the third item:

> Also, the icon for the right-hand pane could be placed to the left of the fullscreen icon, rather than to the right as it is now.

ADR-0045 had shipped all three of these behaviours, and each one was *deliberate*. So none of these are
regressions in the sense of "the code broke"; each is a decision that the build proved wrong, and each
has to be replaced by a different decision rather than by a bug fix. That is why they land in a new ADR
instead of an errata note on 0045.

### 1. The band was invisible over the chunk, and it spanned the column

ADR-0045 §1 chose both halves of the shape, and quoted the reasoning:

> The quad is a **canvas child inserted before the text child**. `Div::paint` iterates `self.children`
> in insertion order, so it lands *behind* the glyphs rather than tinting them — the inverse of the
> caret canvas in the same function, which is added after the text precisely so it paints on top.

> The rich row render paints one quad at `position_for_index(byte).y` with the layout's
> `line_height()`, spanning the layout's `bounds().size.width`, in the new `ReadAloudLineBackground`
> role.

Two assumptions in that pair do not survive contact with the build.

**The band is not behind the editor background — it is behind the chunk highlight, which is opaque.**
The spoken chunk is painted by the text element itself: `render_editor` adds each
`segment.source_ranges` range to `search_matches`, and `push_composed_highlights` turns those into a
`HighlightStyle` whose background is `search_match_background` — `rgba(0x6f5d24ff)` in classic dark,
**fully opaque**. `TextLayout::paint` iterates rows and, for each, calls `line.paint_background(…)`
*before* `line.paint(…)`, so that opaque quad is painted *inside* the text element, over whatever a
sibling placed before it painted. A band inserted before the text child is therefore covered
completely for exactly the rows it exists to mark. It was visible before ADR-0045 only because it
*was* the chunk highlight; once it moved out of the highlight list it lost the fight with the thing it
was drawn under. The report says this precisely: "она поверх желтого фона чанка не видна".

**`bounds().size.width` is the container, not the text.** The row is rendered `.w_full()`, so the
layout the band measures is as wide as the column. A short spoken line — the common case — banded the
entire column width, which is the second half of the report: "занимает всю ширину строки (не верно)".

### 2. A pause drains the player, and a drained player exits successfully

ADR-0045 §2 reviewed and rejected the idea that a mid-chunk pause could produce a spurious completion:

> the case it appears to fix — a pause that lands mid-chunk — cannot produce a `Finished` at all:
> `poll_playback` returns early while `state.paused`, and the bounded playback deadline (minimum
> 120 s) is skipped entirely while paused.

That reasoning is sound about the *UI*, and it is what made the worker path look safe. It is wrong
about the *player*. On macOS the player is `/usr/bin/afplay`, spawned directly
(`crates/app/src/plugins/tts_host.rs`) so that `/bin/kill` reaches afplay itself, and pause/resume is
`SIGSTOP`/`SIGCONT`. `SIGSTOP` stops the **process**; it does not stop the audio **device**. The
samples afplay has already queued keep draining while the process is stopped, and when the queue runs
out the process has reached the end of its input and exits — with a **success** status. That exit is
byte-for-byte the signal a genuinely finished chunk produces, and `poll_playback` treated any
successful exit as "the chunk is done": it advanced `next_segment` and let the deferred/next chunk
start. The observed symptom is the report's, exactly: playback resumes correctly "но примерно в
течении секунды все равно перескакивает на следующий чанк" — the ~1 s is the drained tail of the
queue plus the poll interval.

The bounded deadline cannot catch it: `Instant::now() + clamp(audio_seconds * 2.0 + 30.0, 120.0,
7200.0)` has a floor of two minutes, so a pause that lands two seconds into a ten-second chunk can
never time out.

The application *knows* how long the chunk is — `audio_duration_seconds` is measured at synthesis
time and already carried on the prepared/rendered payloads. It simply never compared that number
against how long the chunk had actually been audible, because it had no such clock (ADR-0045 §2 added
one for the UI, but only for the UI).

### 3. The pane toggle sat to the right of fullscreen

ADR-0045 §4:

> The toggle is a topbar control placed after the editor-fullscreen control, as the requirement asked.

The Iteration-52 requirement did ask for that, and the build answered otherwise — the addendum above
reverses it. Fullscreen is the control that changes what the whole strip *means* (it hides the
chrome), so it belongs at the edge; a pane toggle that comes and goes as the pane opens and closes
should not be the thing that moves the edge.

## Decision

### 1. The band is painted over the text and sized by the row's text, not by the layout

Three changes, all in the rich row render of `crates/app/src/ui/window.rs`:

- **The band canvas is added *after* the text child.** `Div::paint` iterates children in insertion
  order, so a sibling added after `row = row.child(text)` paints over the text element — and therefore
  over the opaque chunk highlight it draws. This is the same ordering the caret canvas uses, and for
  the same reason: both must be visible on top of the row. The cost is accepted and stated: the band
  now composites over the glyphs of that one row, so it leaves a faint tint on them.
- **The band's width comes from a new `EditorTextLayout::row_text_extent`, not from `bounds()`.** The
  extent is `(start_x, width)` relative to the layout's left edge, computed from the shaped line:

  ```rust
  let wrapped = layout.line_layout_for_index(index)?;
  let row_ix = (wrapped.position_for_index(index, line_height)?.y / line_height) as usize;
  // a wrap boundary's byte is runs[run_ix].glyphs[glyph_ix].index
  let start_byte = if row_ix == 0 { 0 } else { boundary_byte(row_ix - 1)? };
  let end_byte = boundary_byte(row_ix).unwrap_or_else(|| wrapped.len());
  let start_x = line.x_for_index(start_byte);
  let end_x = line.x_for_index(end_byte);
  ```

  A `VisualBlock` is one source line, so the row boundaries *inside* it exist only in the shaped
  line's wrap boundaries; `LineLayout::x_for_index` resolves each boundary byte to a glyph x (and to
  the line width at the end), which is what makes the final row of a wrapped paragraph come out at its
  own width rather than the container's. The band is then
  `Bounds::new(Point::new(bounds.left() + start_x, position.y), size(width, line_height()))`.
- **The alpha rises, because the band now composites over an already-yellow opaque quad.** It has to
  shift a `#6f5d24` background, not merely tint the editor background. Classic dark moves
  `rgba(0xffe9a324)` → `rgba(0xffe9a33c)`; light moves `rgba(0xf2c94c38)` → `rgba(0xf2c94c4d)`. The
  role, the JSON key and the wiring are unchanged from ADR-0045 §1.

`row_text_extent` returns `None` for a shaped (non-rich) line, and the caller falls back to the old
`(0.0, bounds.size.width)` rather than dropping the band — a missing extent must not remove the mark.

### 2. A clean exit that came in short of the chunk replays the same chunk

`PlayingChild` gains three fields — `audio_seconds: Option<f64>`, `paused_total: Duration`,
`paused_at: Option<Instant>` — and two pure functions own the reasoning:

```rust
fn audible_elapsed(active: &PlayingChild, now: Instant) -> Duration {
    let paused = active.paused_total
        + active.paused_at.map_or(Duration::ZERO, |at| now.saturating_duration_since(at));
    now.saturating_duration_since(active.started_at).saturating_sub(paused)
}

fn playback_ended_early(audible: Duration, audio_seconds: Option<f64>) -> bool {
    const EARLY_EXIT_TOLERANCE_SECONDS: f64 = 1.5;
    match audio_seconds {
        Some(seconds) if seconds.is_finite() && seconds > 0.0 => {
            audible.as_secs_f64() + EARLY_EXIT_TOLERANCE_SECONDS < seconds
        }
        _ => false,
    }
}
```

`pause_worker` records `active.paused_at = Some(Instant::now())`; `resume_worker` folds it into
`paused_total` and keeps the existing `deadline += paused_at.elapsed()`. `poll_playback` reads both
the audible clock and `audio_seconds` **before** dropping the child, and then:

```rust
if status.success() && playback_ended_early(audible, audio_seconds) {
    state.last_boundary = None;
    state.next_segment = Some(request.segment_index);
    handle_worker_request(state, WorkerRequest::Queue(Box::new(request)), tx);
    return true;                     // no send_finished
}
```

Four things are deliberate:

- **The chunk is re-queued, not re-seeked.** The platform player has no seek, so the position inside
  the chunk is not recoverable; speaking *this* chunk again is the honest repair. `Repeated::Queue` /
  `accept_request` / `materialize_cached_request` already provide the machinery, and the bounded
  session cache usually still holds the audio, so the replay normally does not re-synthesise.
- **No `Finished` is published.** The UI keeps the chunk it is on, so it cannot skip ahead; the
  replay's `Started` re-anchors the in-chunk clock, which is why the reset rule from ADR-0045 §2 still
  holds without a new case.
- **An unknown duration is never second-guessed.** `None`, `0.0`, `NaN` and `INFINITY` all return
  `false`, so a provider that reports no length (MP3 payloads today) keeps the old "a clean exit is a
  finished chunk" behaviour. The predicate cannot invent a truncation it has not measured.
- **The tolerance is 1.5 s.** Encoder padding, container padding and the player's own start-up sit
  inside a second or so of the nominal duration; anything beyond that is a genuinely truncated chunk.
  `a_clean_exit_short_of_the_chunk_is_not_a_finished_chunk` pins the boundary from both sides
  (`18.6 s` of a `20 s` chunk is *not* early, `18.4 s` is).

### 3. The pane toggle moves to the left of the fullscreen control

In `render_topbar` the order becomes document-more, then `render_right_pane_control`, then
`render_editor_focus_control`. Fullscreen stays the rightmost control in the strip, so it does not
move as the pane opens and closes.

## Consequences

- The band is visible over the spoken chunk in both themes, and it spans only the row's text — a
  short spoken line bands a short segment, not the column.
- The band now tints the glyphs of the one row it marks, because it composites over them. That is the
  accepted cost of being visible at all; there is no ordering that is both behind the text element and
  above the highlight the text element paints.
- A pause shorter than the player's queue, and a pause longer than it, now behave the same on resume:
  the same chunk is spoken again. The UI stays on that chunk in both cases.
- **The position inside the chunk is still not recoverable after a long pause.** The replay restarts
  the chunk from its beginning. This is stated as a limitation, not hidden: `afplay` has no seek, and
  no in-process audio path exists yet to seek in.
- The pane toggle no longer moves the fullscreen control, which is the requirement the addendum asked
  for and the reason the strip reads as stable while the pane opens and closes.
- **Tooling, recorded because it cost three separate failures:** an apostrophe anywhere inside a
  `bash -c '…'` guard body — *including in a comment* — closes the shell string, and `bash -n` then
  reports the error many lines later at an unrelated token. Every audit edit must be followed by
  `bash -n scripts/source-audit.sh`. `grep` on this host is BSD `grep`, whose BRE has no `\|`
  alternation: `grep -n "a\|b"` silently matches the literal and returns nothing. Use `grep -nE`.
