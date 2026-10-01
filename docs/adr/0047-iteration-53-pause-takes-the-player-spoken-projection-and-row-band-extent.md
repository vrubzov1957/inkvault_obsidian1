# ADR-0047: Iteration 53 a pause takes the player away, the in-chunk estimate counts spoken characters, and the band is bounded by the wrap boundaries of the row

- Status: Accepted
- Date: 2026-10-01
- Supersedes: four rules. From **ADR-0046**: §2 in full — `audible_elapsed`, `playback_ended_early`,
  `EARLY_EXIT_TOLERANCE_SECONDS`, the three new `PlayingChild` fields and the replay branch in
  `poll_playback` are all deleted, so "a clean exit that came in short of the chunk replays the same
  chunk" is no longer how a pause is survived; and the closing sentence of §1, "`row_text_extent`
  returns `None` … and the caller falls back to the old `(0.0, bounds.size.width)` rather than dropping
  the band — a missing extent must not remove the mark", together with the `row_ix` expression it
  quotes (`position_for_index(index, line_height)?.y / line_height`). From **ADR-0045 §2**:
  `resume_read_aloud_clock` and the predicate `resume_keeps_the_chunk`, i.e. "the clock continues from
  the frozen value rather than from the wall clock", and the paragraph "Reviewed and rejected: making
  `resume()` stay on the current chunk". From **ADR-0044 §6**, restated by ADR-0045 §1: the estimate is
  no longer "the fraction is applied to the chunk's own source byte span". Nothing else is replaced.
  This record amends the frozen `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`
  in the append-only `35.34` amendment section.

## Context

The packaged application was run against the Iteration 52 build and the second field report came back
as four items:

> теперь поломался автопереход к следующему чанку ттс когда текущий чанк закончен — один чанк
> закончившись начинается снова. также пару мелких проблем с подсветкой текущей читаемой строки —
> бывает подсветка строки какая сейчас должна воспроизводиться вообще подсвечивает области за
> пределами какого либо текста — справа пустое поле подсвечивая. нужно доработать и сделать надежнее и
> правильнее и проще архитектуру — а также когда жмем на паузу а потом воспроизводится — происходит
> дрейф подсветки (подсвечивает отстающую строку), а также сейчас видимо считается для оценки объема
> ттс количество символов считая звездочки и # — символы какие очищаются перед подачей ттс, вопреки
> эвристической позиции также это следует учитывать, правильно как-то очищать и в оценки текущего
> положения и сколько всего и правильно как определять строку на какой текущий символ, и все
> архитектурно верно сделав, не переусложнив ни архитектуру, ни обслуживание, ни создав теперь
> ререндера и лишней n+1 и нагрузки на процессор

Three of the four are consequences of decisions made in ADR-0045 and ADR-0046 — one of them a
regression introduced by ADR-0046 itself. The fourth is a decision ADR-0044 made and ADR-0045 kept.

### 1. The auto-advance loop is a regression from ADR-0046 §2

ADR-0046 §2 replaced "a clean exit is a finished chunk" with "a clean exit **short of the chunk's
measured length** is a pause that drained the player". The predicate was:

```rust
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

`poll_playback` then treated a *genuine* completion as a drained pause: it set
`next_segment = Some(request.segment_index)`, re-queued the same request and returned **without**
publishing `Finished`. The request is no longer "known" (`start_prepared` had already removed it from
`prepared`), so the admission path accepted it, and the same chunk played again — and again. That is
the report exactly: "один чанк закончившись начинается снова".

Two things can make the predicate fire on a real completion: an `audio_seconds` measured longer than
the audio actually played (encoder padding, container padding, a provider that reports a nominal
length), or a completion whose audible measurement falls more than 1.5 s short of the measurement. The
fix deliberately does **not** depend on which. Both are the same mistake — inferring "we stopped this"
from a duration — and no tolerance can repair an inference whose premise is wrong. The unambiguous
rule is the one that needs no duration at all:

> A player we never killed, that exited successfully, has reached the end of its own input.

### 2. `row_text_extent` derived the row index from an absolute y

ADR-0046 §1 introduced `row_text_extent` and chose the row index as
`(position_for_index(index, line_height)?.y / line_height) as usize`. `TextLayout::position_for_index`
returns an **absolute** point, seeded from `bounds.origin` (`gpui-0.2.2/src/elements/text.rs`). For any
block whose origin is not the window origin — every block below the first — the quotient runs past the
last row, `boundary_byte(row_ix - 1)?` returns `None`, and the function returns `None`. ADR-0046 §1
had deliberately left the caller a fallback for that case:

```rust
let Some((start_x, width)) = band_layout.row_text_extent(byte) else {
    (px(0.0), bounds.size.width)
};
```

so a missing extent painted `bounds.size.width` — the whole column. The band was therefore *correct*
on the first line of the viewport and a full-width stripe everywhere else, which is the report:
"подсвечивает области за пределами какого либо текста — справа пустое поле подсвечивая".

The fallback is what turned a wrong index into a wrong answer instead of a missing one. A band that
cannot be placed is better absent than painted across the column.

### 3. `SIGSTOP` stops the process, not the audio device

The pause was `SIGSTOP`, chosen because `/usr/bin/afplay` is spawned directly and signals reach it.
Stopping the process does not stop the device: the samples already queued keep draining while the
process is stopped, so the sound continues for the length of the queue while the application's
in-chunk clock is frozen. The band therefore fell behind the voice by exactly the drained amount, and
that lag never recovered — the report's "дрейф подсветки (подсвечивает отстающую строку)".

This is the same physical fact ADR-0046 §2 discovered for the *exit* path (a drained queue produces a
successful exit). ADR-0046 treated it as a signal to interpret; it is better treated as a state to
avoid. If the pause kills the player, the audio really stops, the clock really matches it, and there is
no drained exit left to misinterpret.

### 4. The estimate interpolated over the raw source span

The estimate converted the audio fraction into a position by walking the chunk's **source byte span**:

```rust
let span_start = segment.source.start.0.min(source.len());
let span_end = segment.source.end.0.min(source.len()).max(span_start);
let byte = read_aloud_offset_in_chunk(span_start, span_end, fraction)?;
```

`segment.text` is not that span. `normalize_spoken_chars` / `strip_spoken_markdown` drop the Markdown a
synthesizer would read aloud as symbols — a heading marker the reading projection could not hide, an
inline tag, underscore emphasis, a thematic break, an escape, the `**` of a strong run — and
`finalize_spoken_unit` collapses whitespace and appends a terminal full stop. Every dropped character
still occupied a source byte, so the fraction resolved to a byte *ahead* of the word being spoken, by
exactly the amount of stripped markup in front of it. A ten-character heading in front of a six-hundred
character chunk is a small error; a paragraph of emphasised text is not, and the error is systematic
rather than random, which is what makes it visible.

The **sizing** half of the same report is not a defect, and this is recorded so it is not
re-investigated: `push_unit_slices` sizes chunks against `chars`, the already-stripped and already
normalised characters, so "сколько всего" was always measured in spoken characters. Only the
*position* half used the raw span, so the two halves disagreed with each other — which is the real
statement of the bug.

## Decision

### 1. A pause takes the player away, and a resume queues the same chunk again

`PlayingChild` loses `audio_seconds`, `paused_total` and `paused_at`; `audible_elapsed`,
`playback_ended_early`, `EARLY_EXIT_TOLERANCE_SECONDS` and the replay branch are deleted, and with them
the test `a_clean_exit_short_of_the_chunk_is_not_a_finished_chunk`.

```rust
fn pause_worker(state: &mut WorkerState) {
    state.paused = true;
    if let Some(mut active) = state.playing.take() {
        let _ = active.child.kill();
        let _ = active.child.wait();
        state.resume_request = Some(active.request);
    }
}

fn resume_worker(state: &mut WorkerState, tx: &Sender<SpeakEvent>) {
    state.paused = false;
    let Some(request) = state.resume_request.take() else { return; };
    state.next_segment = Some(request.segment_index);
    state.last_boundary = None;
    handle_worker_request(state, WorkerRequest::Queue(Box::new(request)), tx);
}
```

`WorkerState.pause_started` becomes `resume_request: Option<SpeakRequest>`; `poll_playback`'s
completion arm is `if status.success() { … advance … }` and nothing else.

Four things are deliberate:

- **No duration, no tolerance, no inference.** A child that is still in `state.playing` has not been
  signalled by us — pause, stop and skip all *take it away* — so a successful exit is the end of its
  own input. This is the rule ADR-0045 §2 originally stated and ADR-0046 §2 wrongly replaced.
- **The resume goes through the ordinary admission path.** A cached render is reused without
  re-synthesising, and a miss falls back to synthesis; the fresh `Started` re-anchors the app-side
  clock at zero, which is what keeps the band aligned with the restarted audio.
- **The resume does not publish `Finished`.** The UI keeps the chunk it is on, so nothing downstream
  can advance on the event the resume exists to avoid. The rule from ADR-0046 §2 survives; its
  mechanism does not.
- **The in-chunk clock resets on resume rather than continuing.** `resume_read_aloud_clock` and
  `resume_keeps_the_chunk` are deleted and the `PlaybackStatus::Paused` arm of `toggle_read_aloud`
  calls `reset_read_aloud_clock()`. There is no partial position to keep: the player was taken away,
  and `afplay` cannot seek. Keeping a frozen value would anchor the band to a position the restarted
  audio is not at — the very drift item 3 of the report describes.

The deferred-`Finished` net in `ReadAloudState` stays. `poll_playback` cannot publish a `Finished`
while `state.paused` any more, but a `Finished` sent in the same tick as the `Pause` request can still
arrive while the UI status is `Paused`, and deferring it until `resume()` is still the correct
handling. It is now a race guard rather than the mechanism that keeps the two in step.

### 2. The band is bounded by the wrap boundaries of the row, and a missing extent paints nothing

`row_text_extent` counts the boundaries instead of dividing a coordinate:

```rust
let row_ix = (0..wrapped.wrap_boundaries().len())
    .filter(|&boundary_ix| boundary_byte(boundary_ix).is_some_and(|byte| byte <= index))
    .count();
let start_byte = if row_ix == 0 { 0 } else { boundary_byte(row_ix - 1)? };
let end_byte = boundary_byte(row_ix).unwrap_or(line.len);
```

A boundary's byte is `runs[run_ix].glyphs[glyph_ix].index` — the same fact ADR-0046 §1 used, now used
for the index as well as the extent. The count is a property of the *line*, so it does not depend on
where the block sits in the viewport, and it is `0` for an unwrapped line.

The caller loses its fallback: `let Some((start_x, width)) = band_layout.row_text_extent(byte) else {
return; }`. A row whose extent cannot be derived paints no band. This is the architectural half of the
fix — the same shape as the `Option` that ADR-0045 §1 chose for `read_aloud_offset` when it replaced a
`Range`: make the wrong answer unrepresentable rather than compensating for it at the call site.

### 3. The planner publishes the projection it already computes, and the estimate indexes it

`SpeechUnit` and `SpeechSegment` gain `spoken_source: Vec<SourceOffset>` — one source byte per
character of `text`, in order — and `PendingChunk` carries it while a chunk is assembled.
`finalize_spoken_unit` returns the text and the map together:

```rust
fn finalize_spoken_unit(chars: &[ProjectedChar]) -> (String, Vec<SourceOffset>) {
```

because the trim is one decision: the characters that survive the tail trim are exactly the ones with
an entry, and the appended full stop is the single character with no source of its own — it is anchored
to the end of the last character actually spoken, so an estimate landing on it resolves to the same row
as the word before it. `append_unit` concatenates the map exactly as it concatenates the text,
including the separator the synthesizer pauses on (`" "` or `"\n\n"`, anchored to the start of the unit
it introduces); without that entry the map would be one shorter than the text per unit boundary and
every later position would drift.

The estimate becomes an index:

```rust
fn read_aloud_offset_in_chunk(spoken_source: &[SourceOffset], fraction: f64) -> Option<usize> {
    let last = spoken_source.len().checked_sub(1)?;
    let index = (last as f64 * fraction.clamp(0.0, 1.0)).round() as usize;
    Some(spoken_source[index.min(last)].0)
}
```

Four things are deliberate:

- **The projection lives in the planner, not in the caller.** Only the planner knows which characters
  survived, and it computes them while building the text. A caller-side re-derivation would be a second
  copy of the stripping rules, and the copy that drifts is always the one nobody looks at. This is the
  same reason ADR-0040 gave for host-owned spoken-text preparation.
- **The count and the position come from one place.** The report's complaint was that the estimate and
  the total disagreed; the fix is not to make two heuristics agree but to have one.
- **The last spoken character, never one past it.** The fraction clamps, so an overshoot names the last
  character of the chunk. One past the end is a byte outside the text being read, which is where the
  band was landing.
- **The cost is one `usize` per spoken character, and one index per update.** The map is built once per
  plan (a plan is rebuilt on a revision or scope change, not per frame), the estimate is O(1), and
  `update_read_aloud_offset` still reports a change only when the offset moves, so no glyph is
  re-shaped and no frame is requested for a position inside the row already banded.

## Consequences

- The auto-advance works again, and it works for the reason it worked before ADR-0046: a chunk is
  finished when its player exits cleanly and we did not take that player away.
- The band is bounded by the text of the row it marks, on every row of the viewport, and it is absent
  rather than full-width when it cannot be placed.
- A pause stops the sound. The band no longer drifts behind a device queue that keeps draining.
- The estimate counts the characters the synthesizer is given. A heading, an emphasis run or an inline
  tag in front of the current word no longer pulls the band ahead of the voice.
- A resume restarts the chunk from its beginning. This was already true under ADR-0046, but for a
  different reason: there it was the repair for a drained player, here it is because the player was
  taken away and cannot seek. **The position inside the chunk is still not recoverable after a pause.**
- `audible_elapsed`, `playback_ended_early`, `EARLY_EXIT_TOLERANCE_SECONDS`, `paused_total`,
  `paused_at`, `resume_read_aloud_clock` and `resume_keeps_the_chunk` are gone; the guard that pinned
  the drained-player predicate is replaced by one that pins the take-the-player-away rule, and the
  iteration-45 liveness guard now asserts that a pause takes the player rather than that paused time is
  excluded from a deadline. The deadline itself is unchanged and is now set exactly once per player.
- The estimate is still explicitly a hint: it is derived from a duration and a fraction, it is wrong at
  chunk boundaries, and it is painted inside the authoritative chunk highlight, never instead of it.
- **Tooling, recorded because it cost a tree:** `guard_probe.py` mutates the working tree and restores
  it in a `finally`. `SIGTERM` — a timeout, a cancelled shell — kills the process without unwinding, so
  the last mutation stays on disk and every later guard run reads it. After any interrupted probe,
  check `git diff` before believing a failure.
