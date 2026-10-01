# ADR-0048: Iteration 53 corrections — a resume plays the paused position, and the band covers the row the character is painted on

- Status: Accepted
- Date: 2026-10-01
- Supersedes: two rules from **ADR-0047**. From **§1**: `WorkerState.resume_request`,
  `pause_worker`'s `state.resume_request = Some(active.request)`, `resume_worker`'s
  `state.resume_request.take()`, the bullet "the fresh `Started` re-anchors the app-side clock at
  zero", the bullet "the in-chunk clock resets on resume rather than continuing", and the
  Consequences sentence "**The position inside the chunk is still not recoverable after a pause.**"
  From **§2**: the name and signature `row_text_extent(index) -> Option<(Pixels, Pixels)>`, its
  returned `start_x`, and the caller's `Point::new(bounds.left() + start_x, position.y)`. From
  **ADR-0046 §1**, kept alive by ADR-0047 §2: the `start_x` half of the band's extent — "the x of
  each" — and the assumption that the row's top can be taken from `TextLayout::position_for_index`.
  Nothing else is replaced. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.35`
  amendment section.

## Context

The Iteration 53 build was packaged and run, and the Read Aloud path came back with two items:

> после паузы с кнопки плеера ОС управления опять всегда с начала текущий чанк начинается, сбрасываясь
> на начало.

> а также когда перенос строки (видимо несовпадение что подсвечиваем и как вычислена позиция символов
> какие читаются) есть бывает подсвечивает также правую часть редактора, область где нет текста совсем
> (точнее если строка, а точнее перенесенная часть длинной строки на перенос визуальный у нас сделан,
> узкая — то подсвечивается не левая часть текста а правая, словно зеркально по вертикали подсвечивая не
> ту область, но при этом и ширина может быть иная почти равная).

Both are consequences of ADR-0047, and both were reported by the packaged build rather than by the test
suite — the second consecutive iteration in which that has been true.

### 1. ADR-0047 §1 traded the pause drift for a chunk that always restarts

ADR-0047 §1 chose to kill the player on pause, because `SIGSTOP` freezes the process and not the audio
device, so the sound outlives the pause while the app-side clock does not. Killing is correct; what it
threw away is the *position*. `resume_worker` re-queued the chunk and `start_prepared` spawned a fresh
player on the whole file, so a resume replayed the chunk from its first syllable, and the ADR recorded
that as an accepted cost:

> A resume restarts the chunk from its beginning. … **The position inside the chunk is still not
> recoverable after a pause.**

The cost is not acceptable to a reader who pauses mid-sentence, and it is not actually forced. The
reason it was assumed to be forced is a property of the *player*:

```
$ /usr/bin/afplay -h            # macOS 26.6.2, afplay 2.0
  {-v | --volume} VOLUME
  {-t | --time} TIME            # play for TIME seconds
  {-r | --rate} RATE
  {-q | --rQuality} QUALITY
  {-d | --debug}
```

There is no seek. But the player is not the only thing the host owns — it also owns **the file**. A
resume can hand the player a shorter file that begins at the paused position, which needs no seek and no
new process. The audio is 16-bit PCM in a container the host already reads and already writes
(`wav_pcm_info`, `wav_header`, `pcm_to_wav`), so the cut is arithmetic on bytes the application has.

The position itself has to be measured, and the honest measurement is the one the app-side clock already
uses: the time since the player was spawned, anchored at the same boundary the UI anchors at. That
number must be **accumulated** across pauses, because a player that a previous resume trimmed already
begins partway into the chunk — otherwise every pause rewinds the chunk by the offset the previous resume
had trimmed to.

### 2. The band's x was the wrap point, not the row's left edge

ADR-0046 §1 and ADR-0047 §2 both computed the band's extent as `(start_x, width)` and painted it at
`bounds.left() + start_x`, where `start_x = line.x_for_index(start_byte)` — the x of the row's first byte
**inside the unwrapped line**.

For row 0 that x is 0 and the band is right. For a continuation row it is the *wrap point*: a large x,
tens or hundreds of pixels into the line. The band was therefore painted over the empty space to the
right of a short continuation row, with the row's correct width — which is exactly the report, including
its "the width may differ but be nearly the same".

The paint does not work that way. `WrappedLine::paint` resets the glyph origin to `origin.x` and advances
y when it reaches a wrap boundary, so **every row is painted from the layout's left edge**
(`gpui-0.2.2/src/text_system/line.rs`), and the x of the row is `bounds.left()` by construction. The
extent should have been a width and nothing else.

There is a second, smaller disagreement in the same place. `TextLayout::position_for_index` resolves a
byte sitting *exactly* on a wrap boundary to the row **above** it, while the glyph is painted at the start
of the row **below**. The editor already documents this: `caret_position_for_index` exists precisely to
move a caret at a boundary down one row. The band used `position_for_index` for its top and a
"boundaries at or before" count for its width, so at a boundary byte the two came from different rows.

## Decision

### 1. A pause remembers the chunk *and the position in it*; a resume cuts the audio to that position

`WorkerState.resume_request` becomes `paused_chunk: Option<PausedChunk>`:

```rust
struct PausedChunk {
    request: SpeakRequest,
    offset: Duration,
}
```

`PlayingChild` gains `started_offset: Duration` — the offset this player's own input begins at — and the
pause measures the position as the sum of the two:

```rust
let offset = active.started_offset + active.started_at.elapsed();
```

`resume_worker` records `state.resume_offset = Some((segment_index, offset))` and re-queues the request
through the ordinary admission path, so a cached render is reused instead of re-synthesised. The position
is recorded **after** that call, because the path resets the worker when the request's generation differs
from the worker's own and a position recorded first would be discarded with the rest of the stale state.
`start_prepared` — the single place a chunk becomes audible — consumes it:

```rust
let resume_offset = match state.resume_offset {
    Some((index, offset)) if index == expected => offset,
    _ => Duration::ZERO,
};
```

and the `PreparedPayload::Audio` arm cuts the artifact:

```rust
let (audio, started_offset) = match audio.trimmed_from(resume_offset) {
    Some(trimmed) => (trimmed, resume_offset),
    None => (audio, Duration::ZERO),
};
```

Five things are deliberate:

- **The event says where the audio begins.** `SpeakEventKind::Started` becomes
  `Started { offset: Duration }`, and the UI seeds its in-chunk clock from it
  (`self.read_aloud_chunk_elapsed = *offset`) instead of assuming zero. The worker is the only party that
  knows whether the player got the whole chunk or a trimmed one, so it is the party that says so. A UI
  that assumed zero would put the band back at the top of a chunk being spoken from the middle — the
  drift ADR-0047 §1 was trying to remove, reintroduced from the other side.
- **An untrimmable artifact reports zero, not the intent.** When the container cannot be cut exactly the
  caller replays the whole chunk and the event carries `Duration::ZERO`, so the clock and the band follow
  the audio that is actually playing. Reporting the intended offset would be a lie the highlight repeats.
- **The position is keyed by segment.** `resume_offset` is `(usize, Duration)` and is applied only when
  the segment being started is the one the pause took. A seek landing between the pause and the resume
  cannot apply a stale position to a different chunk.
- **The deadline follows the remaining audio.** A chunk resumed near its end is bounded by what is left
  of it (`seconds - started_offset`), not by the whole chunk again.
- **The cut is one output format.** `trimmed_from` always writes a WAV, whatever the source container
  was, so the player, the duration reader and the recorder keep seeing what they already understand.

`trimmed_from` locates the samples with `pcm_payload`, which understands the two containers this
application can produce and refuses everything else:

- **RIFF/WAVE** — every plugin render, and the host's own `pcm_to_wav`. 16-bit PCM, little-endian.
- **AIFF/AIFF-C** — `/usr/bin/say -o`, which is the macOS system voice, and therefore the *default*
  backend. `say` writes AIFF-C with compression type `twos`: big-endian signed 16-bit PCM. `NONE` is the
  same data under its other name, and `sowt` is the byte-swapped spelling; anything else (`ima4`, `MAC3`)
  is compressed and is refused.

The container is identified by its **magic**, not by the file extension the producer set — the extension
is a label the host writes, and a mislabelled payload would be cut with the wrong container's arithmetic.
The AIFF-C `COMM` chunk is read field by field (`channels` at +0, `sampleSize` at +6, the 80-bit extended
sample rate at +8, `compressionType` at +18) and `SSND`'s own `offset` is honoured, because it pads the
front of its sound data. Big-endian samples are exchanged into the little-endian order a WAV declares;
`sowt` samples are copied as they are.

**A resume now skips a small amount of audio rather than repeating a large amount.** The measured offset
is "time since the player was spawned", which includes the player's own start-up latency (tens of
milliseconds before `afplay` opens the device and produces sound). The UI's clock is anchored at the same
boundary and is seeded with the same number, so the band and the audio agree; the cost is that the resume
begins a few tens of milliseconds late. That is a bounded, one-off, inaudible error in the direction of
repeating a sliver, which is the safe direction.

### 2. The band is the row's *width*, painted at the layout's left edge, with its top from the same row index

`row_text_extent` becomes `spoken_row_extent(index) -> Option<(Pixels, Pixels)>` and returns the row's
**top** and **width**:

```rust
let width = (line.x_for_index(end_byte) - line.x_for_index(start_byte)).max(px(0.0));
let top = self.caret_position_for_index(index)?.y;
Some((top, width))
```

and the caller paints `Point::new(band_layout.bounds().left(), top)`. The wrap-point x is gone, because
every row is painted from the layout's left edge.

The boundary convention is extracted into one named rule that both the caret and the band ask for:

```rust
fn wrapped_row_index(boundaries: impl Iterator<Item = usize>, byte: usize) -> usize {
    boundaries.filter(|&boundary| boundary <= byte).count()
}
```

and `caret_position_for_index`'s inline boundary test becomes `starts_a_wrapped_row`. Three things are
deliberate:

- **One rule, one place.** A byte on a wrap boundary belongs to two different rows depending on which
  computation is asked; the caret and the band both need the *painted* answer, so the answer is defined
  once and both call it. The previous shape had the band's top and width each deriving their own, which
  is how they came to disagree by a row.
- **The width is the difference of two x values, never one of them.** The x of the row's first byte is a
  coordinate *inside the unwrapped line*; the row's own x is the layout's left edge. Returning the former
  as an offset is what put the band over the empty space past the text.
- **No fallback, still.** A row whose extent cannot be derived paints no band — the rule ADR-0047 §2
  established and this record keeps.

## Consequences

- A pause is survivable. Pressing pause and then play resumes the chunk at the position the pause
  interrupted, for every backend whose audio the host can cut: WAV from a plugin provider and AIFF-C from
  the macOS system voice, which is the default. A provider that returns MP3 still restarts the chunk, and
  the event says so.
- A second pause in the same chunk keeps the position the first resume trimmed to. Without
  `PlayingChild.started_offset` it would rewind by that offset, and three pauses would replay the passage
  three times.
- The band marks the row the character is actually painted on, on every row of a wrapped paragraph, and
  its top and its width can no longer come from different rows.
- `WorkerState.resume_request` is gone; `PausedChunk`, `PlayingChild.started_offset`,
  `WorkerState.resume_offset` and `SpeakEventKind::Started { offset }` replace it. The guard that pinned
  the take-the-player-away rule now also pins the accumulated position, and the iteration-45 liveness
  guard's "a pause must remember the chunk" clause follows the new field.
- The iteration-52 band guard follows the renamed extent and the new paint site, and a new guard pins the
  slicer's two containers, the resumed position's keying and lifetime, the UI's seeding of the clock, and
  the single row rule.
- **The cut is a `fs::read` and a rewrite of one chunk's samples.** It runs once per resume, on the
  worker thread, off the frame path; nothing about the estimate or the band got more expensive.
- **`trimmed_from` is exact or it refuses.** A payload whose container the host cannot parse, or whose
  samples are compressed, is not cut with a guessed byte offset — the chunk is replayed whole and the
  clock is told zero. Playing samples that are not the position the highlight claims would be worse than
  replaying the chunk.
- **The macOS-specific part is the container, not the rule.** AIFF-C is what `say -o` writes; the
  Windows `PowerShell` player and the Linux `spd-say` path have no prepared file at all, so a resume
  there is the restart it always was, and the `Started` offset is zero on that path by construction.
