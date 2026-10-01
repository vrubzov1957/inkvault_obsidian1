# Iteration 53 — working doc (reconnaissance map + hypotheses + plan + execution log)

**Date:** 2026-10-01 

Baseline: commit at the end of iteration 52 (`docs/adr/0046-…` accepted; audit `PASS=716 FAIL=0`).
Three field reports from the packaged build, all in the Read Aloud path.

## 0. The three reports, verbatim

> теперь поломался автопереход к следующему чанку ттс когда текуший чанк закончен - один чанк
> закорнчившись начинается снова.

> бывает подсветка строки какая сейчас долна воспроизводиттсься вообще подсвеичват области за
> пределами какого либо текста - спррава пустое поле подсвечивая. нужно доработать и сделать
> надежнее и правильнее и проще архиетктру

> а также когда жмем на паузу а потом воспроизводится - происходит дрейф подсветки (подсвечивает
> отстающую строку), а также сейчас видимо считается для оценки обьема ттс колчиетсво символов
> считаая звездочки и # - симводы какие очищаются пеерд подачей ттс, вопрелеении эвритический
> позиции такэе это следует учитывать, правильно как-то очищать и в оценки текщуего положени и
> сколько всего и правильно как опред елять строку на какой текущий сомвол, и все архитектрно
> верно сделав, не переудсожнив ни архитектуру, ни обсдуживание, ни создав петерь ререндера и
> лишней n+1 и нагрузки на процессор

Two of the three are consequences of iteration 52's own decisions, so this iteration is again a
*correction* iteration rather than a feature iteration. Nothing here is new surface area.

## 1. Map of the area (verified line numbers, **as of the reconnaissance pass, before any edit**)

The line numbers below describe the tree as it was when this map was written. §5 records what changed;
several of these symbols no longer exist (`playback_ended_early`, `audible_elapsed`, `pause_started`,
`resume_read_aloud_clock`, `resume_keeps_the_chunk`). The map is kept as written because it is the
evidence the diagnosis was made from, not a description of the result.

### 1.1 The playback worker — `crates/app/src/plugins/read_aloud.rs`

| what | line | note |
|---|---|---|
| `PLAYBACK_POLL_INTERVAL` | 31 | 2 ms |
| `WorkerRequest` (`Queue`/`SkipTo`/`Pause`/`Resume`/`Stop`) | 162 | |
| `struct PlayingChild` | 173 | `child`, `request`, `started_at`, `deadline`, `audio_seconds`, `paused_total`, `paused_at`, `_prepared_audio` |
| `audible_elapsed` | 191 | wall time since spawn, less every stopped interval |
| `playback_ended_early` | 211 | `audible + 1.5 < audio_seconds`; `_ => false` |
| `WorkerState.next_segment` | 288 | the *only* thing `start_prepared` reads to pick the next chunk |
| `worker()` loop | 752–783 | mailbox first, then `poll_playback` → `poll_synthesis` → `launch_synthesis` → `start_prepared` |
| `handle_worker_request` | 795 | `Pause => pause_worker`, `Resume => resume_worker` |
| `accept_request` | 917 | **ignores** a request whose index is `< expected` or that `request_is_known` |
| `request_is_known` | 934 | `playing` / `waiting` / `synthesis` / `prepared` |
| `poll_playback` | 950 | paused early-return 954; deadline 960; `try_wait` 974; early-exit branch 987–1015; **advance** 1046–1052 |
| `launch_synthesis` | 1243 | `state.paused` gates admission (1247) |
| `start_prepared` | 1389 | `state.prepared.remove(&expected)` (1396) → spawn → `PlayingChild` (1438–1453) |
| `pause_worker` | 1464 | `paused = true`, `paused_at = Some(now)`, `signal("-STOP")` |
| `resume_worker` | 1483 | folds the stop into `paused_total`, `deadline += …`, `signal("-CONT")` |

### 1.2 The app-side clock and estimate — `crates/app/src/ui/window.rs`

| what | line |
|---|---|
| clock fields (`read_aloud_chunk_started_at`, `…_started_index`, `…_chunk_elapsed`, `…_pause_started_at`) | 5074–5081 |
| `SpeakEventKind::Started` handler — anchors at `Instant::now()`, `elapsed = ZERO` | 5727–5735 |
| `read_aloud_elapsed_in_chunk` / `read_aloud_running_anchor` | 6205 / 6213 |
| `pause_read_aloud_clock` / `resume_read_aloud_clock` / `reset_read_aloud_clock` | 6220 / 6236 / 6251 |
| `estimate_read_aloud_offset` — fraction 6290, raw span 6293–6295 | 6269 |
| `update_read_aloud_offset` (change-gated, so the estimate is one comparison per pump) | 6305 |
| `toggle_read_aloud` (pause → `pause_read_aloud_clock` + worker pause; resume → `resume_read_aloud_clock` + worker resume) | 6971–6986 |
| band paint (canvas child **after** the text child, `row_text_extent`, `READ_ALOUD_LINE_BG`) | 31881–31920 |
| `EditorTextLayout::row_text_extent` | 4304 |
| `read_aloud_offset_in_chunk` / `read_aloud_position` / `resume_keeps_the_chunk` | 33052 / 33067 / 33077 |

### 1.3 The speech planner — `crates/core/src/speech.rs`

| what | line | note |
|---|---|---|
| `SpeechSegment { text, source, source_ranges, paragraph, paragraph_end, kind }` | 64 | `text` is the **spoken** text; `source` is the envelope |
| `ProjectedChar { ch, start, end }` | 85 | **the projection already exists here and is thrown away** |
| `SpeechUnit` | 92 | one sentence/chunk before packing |
| `normalize_spoken_chars` → `strip_spoken_markdown` | 353 / 305 | drops `#`, `*`, `_`, `~`, decoration runs, escapes |
| `finalize_spoken_unit` | 525 | trims, drops a droppable tail, **appends a full stop** |
| `push_unit_slices` (finalize call 602, `SpeechUnit` push 611) | 560 | chunk sizing already measures the **stripped** chars |
| `pack_speech_units` / `flush` (`SpeechSegment` push) | 629 / 640 | concatenates unit texts into the segment |

### 1.4 gpui facts the three fixes depend on

- `LineLayout::x_for_index(index)` returns `self.width` when **no** glyph has `glyph.index >= index`
  (`gpui-0.2.2/src/text_system/line_layout.rs:104–113`). `LineLayout::width` is the line's **natural**
  text width — the existence of `WrappedLineLayout::width() = wrap_width.min(unwrapped.width)`
  (`:240`) is the proof that the unwrapped width is not the container.
- `WrappedLineLayout::_index_for_position` itself uses `wrapped_line_end_x = unwrapped_layout.width`
  for the **last** row (`:330`). That is correct for gpui's hit-testing and **wrong** for a band that
  must stop at the row's text.
- `TextLayout::position_for_index` returns `line_origin + line.position_for_index(…)` where
  `line_origin` starts at `bounds.origin` (`gpui-0.2.2/src/elements/text.rs:517–546`) — so its `y` is
  **absolute**, not relative to the text element.
- `TextLayout::paint` calls `line.paint_background(…)` **before** `line.paint(…)` per row, which is why
  iteration 52 had to move the band *after* the text child.

## 2. Hypotheses and root causes

### 2.1 The chunk repeats forever — CONFIRMED by reading (regression from ADR-0046 §2)

`playback_ended_early` gates the advance on `audible + 1.5 s < audio_seconds`. When it is true,
`poll_playback` sets `next_segment = Some(request.segment_index)` and re-queues the same request
(1008–1013).

`start_prepared` **removes** the segment from `state.prepared` when it starts playback (1396), so the
re-queued request is not "known" and is accepted; `start_prepared` then finds it again (freshly
re-materialized or re-synthesized) and plays it. Result: the same chunk forever.

So the loop needs only one thing: `playback_ended_early` being true on a **genuine** completion. Two
candidate causes, and I cannot separate them from here because the discriminating evidence is a
telemetry line only the user's machine can print:

1. `audio_seconds` overestimates the audible length (a provider whose PCM `sample_rate_hz` or WAV
   header does not match the actual audio makes `audio_duration_seconds` wrong by a constant factor),
   or
2. the 1.5 s tolerance is simply too tight for short chunks once player start-up, container padding and
   a provider's own trailing silence are accounted for.

**The decision does not depend on which.** A rule that infers "the chunk finished" from a *duration
comparison* is a guess, and this build is the evidence that the guess is wrong. The unambiguous fact
available is different: **a player we never killed and that exited successfully has finished its
input.** That fact needs no duration at all — provided pause stops the player *for real*.

### 2.2 The band paints past the end of the row's text — CONFIRMED by reading

`row_text_extent` (window.rs:4304) derives the visual row from the absolute y:

```rust
let row_ix = (wrapped.position_for_index(index, line_height)?.y / line_height) as usize;
```

`position_for_index().y` is absolute (`bounds.origin.y + relative`), so `row_ix` is offset by
`bounds.origin.y / line_height`. For any block that is not at the very top of the viewport the index
is out of range, so:

- `boundary_byte(row_ix - 1)?` returns `None` → **`row_text_extent` returns `None`**, and
- the caller falls back to `(px(0.0), bounds.size.width)` — the **whole column** (window.rs:31890–31892).

That is exactly the report: "иногда подсвечивает области за пределами текста, справа пустое поле".
It is intermittent because it disappears when the spoken row happens to sit at y ≈ 0.

### 2.3 The highlight lags after a pause, and the estimate counts unspoken characters — CONFIRMED by reading

Two independent defects that compound:

**(a) The drift is structural.** Pause is `SIGSTOP` on the player process (`pause_worker`:1476/1479).
`SIGSTOP` stops the process, **not the audio device**: the samples afplay already handed to CoreAudio
keep playing while the process is frozen. The app-side clock, however, freezes immediately
(`pause_read_aloud_clock`). So after a resume the audio is ahead of the clock by however much of the
device queue drained — and the band, which is the clock, lags the voice. This is the same root cause
ADR-0046 §2 identified for the *exit* path; iteration 52 only fixed the exit, not the drift.

**(b) The estimate counts characters that are never spoken.** `estimate_read_aloud_offset` computes
`fraction = elapsed / audio_seconds` — a fraction of the **spoken** text — and then applies it to the
**raw source** byte span:

```rust
let span_start = segment.source.start.0.min(source.len());
let span_end = segment.source.end.0.min(source.len()).max(span_start);
let byte = read_aloud_offset_in_chunk(span_start, span_end, fraction)?;
```

`read_aloud_offset_in_chunk` (33052) is a straight linear interpolation over that span. But the span
contains `#`, `*`, `_`, `~`, decoration runs, escapes, and the trailing `.`-less tails that
`normalize_spoken_chars` and `finalize_spoken_unit` remove before the text reaches the provider. The
spoken text is **shorter** than the span, so the estimate is systematically ahead of the voice — the
opposite sign to the drift in (a), which is why the two together look like a wandering band rather
than a consistent offset.

Note the *sizing* half of the report is **not** a defect: `push_unit_slices` measures `policy.max`
against the already-stripped `chars` (speech.rs:572–600), so chunk sizing is already in spoken
characters. The unspoken characters leak into the **position** estimate only.

## 3. Plan

### 3.1 Pause stops the player; resume starts the chunk again (kills 2.1 and 2.3a)

Replace the duration heuristic with the fact, and make the fact true:

- `pause_worker` **kills** the player (`kill` + `wait`) and remembers its request. The audio stops
  immediately, so nothing drains, so there is no drift to accumulate — and there is no longer any way
  for a paused player to exit "successfully".
- `resume_worker` re-queues the remembered request. The bounded session cache normally still holds its
  audio, so this is an instant restart, not a re-synthesis.
- `poll_playback`'s `Ok(Some(status))` arm loses the early-exit branch entirely: a clean exit is a
  completion, full stop.
- Deleted: `audible_elapsed`, `playback_ended_early`, `EARLY_EXIT_TOLERANCE_SECONDS`,
  `PlayingChild.audio_seconds` / `paused_total` / `paused_at`, `WorkerState.pause_started`, and the
  app-side `resume_read_aloud_clock` + `resume_keeps_the_chunk`.

**Trade-off, stated rather than hidden:** a resume restarts the current chunk from its beginning. That
is forced by the platform player — `afplay` has no seek — and it is what iteration 52 already did for
every pause longer than the device queue. This iteration makes it uniform and deterministic instead of
letting it depend on how long the user paused.

### 3.2 The row index comes from the wrap boundaries, not from an absolute y (kills 2.2)

`row_text_extent` counts the wrap boundaries at or before the index:

```rust
let row_ix = (0..wrapped.wrap_boundaries().len())
    .filter(|&ix| boundary_byte(ix).is_some_and(|byte| byte <= index))
    .count();
```

No `bounds`, no `line_height` division, no coordinate-space assumption. And the caller's fallback to
`bounds.size.width` is **removed**: when the extent is unavailable the band is not painted, because a
band across the column is a wrong answer, not a degraded one.

### 3.3 The estimate maps the fraction through the planner's own projection (kills 2.3b)

The projection already exists inside `project_segments` and is discarded at the segment boundary. Carry
it:

- `SpeechUnit` and `SpeechSegment` gain `spoken_source: Vec<SourceOffset>` — for each character of
  `text`, the source byte it was read from.
- `finalize_spoken_unit` becomes the mapped form (one implementation, not two): it returns the text
  plus the per-character sources, with the **appended full stop** mapped to the end of the last kept
  character.
- `pack_speech_units` concatenates unit maps exactly as it concatenates texts.
- `estimate_read_aloud_offset` becomes
  `spoken_index = round(spoken_len * fraction)` → `spoken_source[spoken_index]`, i.e. **O(1) per
  update** on a `Vec` built once per chunk. No re-render, no per-frame work, no N+1.

This makes the plan the single source of truth for "what is spoken", which is the property that keeps
the estimate from drifting away from the planner when either changes.

### 3.4 Cost control (explicitly requested)

- The band's estimate is still change-gated by `update_read_aloud_offset` (6305): one comparison per
  pump, a repaint only when the *offset* moves.
- The projection is built once per segment, in the planner that already builds it; the app only reads
  it.
- No new allocation on the estimate path (the map is owned by the plan, not rebuilt).

## 4. Verification plan

- Guards: rewrite the iteration-52 drained-player guard (its construct is deleted) into a guard for the
  new pause rule; extend the band guard for the boundary-derived row index and the removed fallback;
  add a guard for the spoken projection and its use in the estimate. Every changed or new guard goes
  through the probe (`non-vacuous N/N`).
- Unit tests: `finalize_spoken_unit`'s map (including the appended stop and the droppable tail),
  `spoken_source` monotonicity, `row_text_extent`'s row index, and the pause/resume state machine.
- Full bar: `bash -n`, `bash ./scripts/source-audit.sh`, `cargo clippy -D warnings`,
  `cargo fmt --all --check`, `cargo test --workspace --locked`.
- No GUI here, so none of the three behaviours can be *seen*; the manual list goes in the report.

## 5. Execution log

Every step below was verified against the tree, not against a plan.

1. **Pause/resume redesign (§3.1).** `pause_worker` now kills the player and stores its request in
   `WorkerState.resume_request`; `resume_worker` re-queues that request through
   `handle_worker_request(WorkerRequest::Queue(..))`; `poll_playback`'s `Ok(Some(status))` arm is
   `if status.success() { … }` alone. Deleted: `audible_elapsed`, `playback_ended_early`,
   `EARLY_EXIT_TOLERANCE_SECONDS`, `PlayingChild.audio_seconds` / `paused_total` / `paused_at`,
   `pause_started`, and the test `a_clean_exit_short_of_the_chunk_is_not_a_finished_chunk`. Added
   `a_pause_takes_the_chunk_and_a_resume_queues_it_again`.
2. **The clock resets on resume (§3.1, last bullet).** `toggle_read_aloud`'s `Paused` arm and the
   keep-old-text resume path both call `reset_read_aloud_clock()`; `resume_read_aloud_clock`,
   `resume_keeps_the_chunk` and `a_resume_that_moved_to_the_next_chunk_does_not_keep_the_position` are
   deleted.
3. **The row index from the boundaries (§3.2).** `row_text_extent` counts the wrap boundaries at or
   before the index; the caller's `bounds.size.width` fallback is removed. A stale doc comment that had
   been stolen by `read_aloud_offset_in_chunk` was returned to `focus_mode_panel_transition` — found by
   the duplicate-`#[must_use]` warning, not by reading.
4. **The projection (§3.3).** `spoken_source: Vec<SourceOffset>` on `SpeechUnit`, `SpeechSegment` and
   `PendingChunk`; `finalize_spoken_unit(chars: &[ProjectedChar]) -> (String, Vec<SourceOffset>)`;
   `spoken_significant_end` switched to `&[ProjectedChar]`, which also collapsed the duplicated scan in
   `spoken_slice_would_grow`; `append_unit` pushes the separator entries; `flush` takes and clears the
   map. `estimate_read_aloud_offset` indexes `segment.spoken_source`; `read_aloud_offset_in_chunk` takes
   the map. Added `spoken_projection_covers_the_spoken_text_with_source_bytes` and
   `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees`; replaced
   `spoken_estimate_is_a_point_and_the_chunk_mapping_is_the_requirement_example`.
5. **Guards.** The drained-player guard was replaced by the take-the-player-away guard; a spoken-projection
   guard was added; the band guard and the in-chunk-clock guard were extended; the iteration-53 bundle
   guard was added. Three older guards (iteration 31, 45, 47) pinned constructs this iteration replaced and
   were updated. `bash -n` caught one apostrophe inside a guard comment (`arm's`).
6. **Probe.** `cases.iteration-53.json` written with 30 cases. First round: `23/25` — two guards were
   vacuous (a `count >= 2` threshold over three sites; an ordering assertion the `Error` arm could
   satisfy), both rewritten. Then a `SIGTERM`ed run left `self.pause_read_aloud_clock()` on disk in the
   `Paused` arm; found via `git diff`, restored. Final: `non-vacuous 30/30`, and `38/38` on the pruned
   iteration-52 list.
7. **Bar.** `bash -n` → clean; `bash ./scripts/source-audit.sh` → `PASS=717 FAIL=0` (79 s);
   `cargo fmt --all --check` → clean; `cargo clippy --workspace --all-targets --locked -- -D warnings` →
   clean; `cargo test --workspace --locked` → 560 passed / 0 failed.
8. **Docs.** ADR-0047, the ADR index line, the append-only handbook `35.34`, this report's sibling
   `docs/iteration_reports/inkvault-iteration-53-report.md`, and the iteration-53 bundle guard that pins
   all three together.

## 6. Risky assumptions — status at the end

| assumption | status |
|---|---|
| The loop is caused by `playback_ended_early` firing on a genuine completion | **confirmed by reading.** The mechanism is complete without knowing *which* of the two candidate causes fired, and the fix does not depend on it. |
| The band's over-wide paint comes from an out-of-range `row_ix`, not from the geometry | **confirmed by reading** — `position_for_index().y` is absolute (`gpui-0.2.2/src/elements/text.rs`), so the quotient is offset by `bounds.origin.y / line_height` for every block below the first. |
| `SIGSTOP` lets the audio drain | **carried over from ADR-0046 §2**, where the same fact was established for the exit path. Not re-measured here; it is the reason the pause now kills instead of stopping. |
| The kill-based pause is safe on the platform player | **verified for macOS by construction** (`afplay` is spawned directly, so `kill` reaches it). **Not verified on Windows or Linux**, and not verified on a host this iteration. |
| The planner's projection is exactly the spoken text | **verified by test**: one entry per character of `text`, non-decreasing, inside the segment envelope, and the emphasis run's `bold` maps to the `bold` byte in the source rather than to `source.start + 2`. |
| The map does not cost per-frame work | **verified by reading**: it is built in `finalize_spoken_unit`/`append_unit` during plan construction, and `update_read_aloud_offset` is still change-gated. |
| The three older guards were only pinning replaced constructs | **verified by reading each one** and by the probe passing on the clean tree both before and after the edit. |
| A guard that passes proves the behaviour | **not assumed.** Every changed or new guard has at least one probe case that must fail; two guards failed that test on the first round and were rewritten. |

## 7. Second pass — the packaged build came back with two more items

The build from §5 was packaged and run. Two of the three behaviours above are gone; two new ones are
reported, and both are consequences of ADR-0047 — the record written by §5 itself. Same iteration, same
path, third time that the packaged build and not the test suite found the defect.

### 7.0 The two reports, verbatim

> после паузы с кнопки плеера ОС управления опять всегда с начала текущий чанк начинается, сбрасываясь
> на начало.

> а также когда перенос строки (видимо несовпадение что подсвечиваем и как вычислена позиция символов
> какие читаются) есть бывает подсвечивает также правую часть редактора, область где нет текста совсем
> (точнее если строка, а точнее перенесенная часть длинной строки на перенос визуальный у нас сделан,
> узкая — то подсвечивается не левая часть текста а правая, словно зеркально по вертикали подсвечивая не
> ту область, но при этом и ширина может быть иная почти равная).

### 7.1 A resume replays the chunk from its first syllable — ADR-0047 §1's accepted cost, refused

§5 chose to **kill** the player on pause, because `SIGSTOP` freezes the process and not the audio device.
Killing is right; what it threw away is the *position*: `resume_worker` re-queued the chunk and
`start_prepared` spawned a fresh player on the **whole** file, so every resume started at the beginning.
§5 recorded that as an accepted trade-off ("a resume restarts the chunk from its beginning") and put it in
the report's *Known limitations*.

It is not actually forced, and the assumption it rested on is about the wrong object. `/usr/bin/afplay -h`
on this host (macOS 26.6.2, afplay 2.0) lists `-v -t -r -q -d` and **no seek** — so the *player* cannot be
moved. But the host also owns **the file**. A resume can hand the player a shorter file that begins at the
paused position: no seek, no new mechanism, and the audio is 16-bit PCM in containers the host already
reads and already writes (`wav_pcm_info`, `wav_header`, `pcm_to_wav`).

The position is measured as the player's own start offset plus the time it has been running, and it is
**accumulated** across pauses — a player a previous resume trimmed already begins partway in, so
`elapsed` alone would rewind the chunk by everything the earlier pauses covered.

### 7.2 The band's x was the wrap point, not the row's left edge

ADR-0046 §1 and ADR-0047 §2 both computed the extent as `(start_x, width)` and painted it at
`bounds.left() + start_x`, with `start_x = line.x_for_index(start_byte)` — the x of the row's first byte
**inside the unwrapped line**.

For row 0 that x is 0. For a continuation row it is the *wrap point*, tens or hundreds of pixels into the
line — so the band was painted over the empty space to the right of a short continuation row, at the
row's correct width. That is the report exactly, including "the width may differ but be nearly the same".

`WrappedLine::paint` resets the glyph origin to `origin.x` and advances y at a wrap boundary, so **every
row is painted from the layout's left edge** and the row's x is `bounds.left()` by construction. The
extent should have been a width and nothing else.

A second, smaller disagreement sat in the same place: `TextLayout::position_for_index` resolves a byte
*exactly* on a wrap boundary to the row **above**, while the glyph is painted at the start of the row
**below** — the disagreement `caret_position_for_index` already existed to paper over. The band took its
top from `position_for_index` and its width from a "boundaries at or before" count, so at a boundary byte
the two came from different rows.

### 7.3 What changed

**`crates/app/src/plugins/read_aloud.rs`** — `WorkerState.resume_request` became
`paused_chunk: Option<PausedChunk> { request, offset }`; `PlayingChild` gained `started_offset: Duration`;
`pause_worker` measures `active.started_offset + active.started_at.elapsed()`; `resume_worker` records
`state.resume_offset = Some((segment_index, offset))` **after** the admission call (that path resets the
worker on a generation mismatch, and a position recorded first would be discarded with the stale state)
and re-queues the same request; `start_prepared` consumes the offset, cuts the artifact and reports where
the audio really begins; `SpeakEventKind::Started` became `Started { offset: Duration }`; the playback
deadline became the *remaining* audio. Added `a_second_pause_keeps_the_position_the_first_resume_trimmed_to`.

**`crates/app/src/plugins/tts_host.rs`** — `PreparedAudio::trimmed_from(offset) -> Option<PreparedAudio>`
reads the file, locates the samples through the new `pcm_payload`, floors to a whole frame and always
writes a **WAV** (`wav_header` + `pcm16_little_endian`). `pcm_payload` sniffs the container by **magic**
(RIFF/WAVE, FORM/AIFF|AIFC), never by extension. `aiff_pcm_payload` reads `COMM` field by field and
honours `SSND`'s own `offset`; `aiff_sample_rate` decodes the 80-bit extended float (exponent bias 16_383).
Four tests added, including a real odd-sized `FLLR` chunk for the even-alignment rule.

**`crates/app/src/ui/window.rs`** — `row_text_extent` became `spoken_row_extent(index) -> Option<(Pixels,
Pixels)>` returning `(top, width)`; the paint site is
`gpui::Point::new(band_layout.bounds().left(), top)` and `start_x` is gone. The boundary convention was
extracted into the free function `wrapped_row_index(boundaries, byte)` — `boundaries.filter(|&b| b <= byte)
.count()` — and `caret_position_for_index`'s inline test became `starts_a_wrapped_row`, so the caret and
the band ask the same rule instead of each deriving one. The `Started` arm seeds the in-chunk clock from
the event (`self.read_aloud_chunk_elapsed = *offset`) instead of assuming zero. Added
`a_wrap_boundary_byte_opens_the_row_below_it`.

**`scripts/source-audit.sh`** — the iteration-45 liveness guard now pins `state.paused_chunk =
Some(PausedChunk`; the iteration-52 band guard follows the renamed extent, the new paint site, the shared
row rule and the seeded clock; three new guards were added (`PY53C` the resume plays the paused position,
`PY53D` the slicer cuts both containers, `PY53E` the band covers the row the character is painted on); the
bundle guard now also requires ADR-0048 and handbook `35.35`.

**Docs** — `docs/adr/0048-…-resume-at-position-and-the-row-the-band-covers.md` (supersedes ADR-0047 §1 and
§2 and the `start_x` half of ADR-0046 §1), its index line, and the append-only handbook `35.35`.

### 7.4 The probe found a harness bug, and it had already corrupted the tree

`non-vacuous 61/86` on the first round of the rewritten case list. Two of the failures were case bugs of a
kind §5 did not name — **the mutation was narrower than the assertion's search scope** (a guard greping
the whole file for `Duration::from_secs_f64` is not tested by removing one of its four occurrences; a
guard asserting `deadline: Instant` is not tested by renaming the field while `deadline: Instant::now()`
still matches). Both were widened with `"all": true` and the pattern is now §5's sixth way.

The other 23 were **not** guard failures. The harness undid a mutation by replacing `new` back with `old`,
which takes the **first** occurrence of `new` in the file. A case whose replacement text is itself a real
line — `row = row.child(band)` → `row = row.child(text);` — restored the wrong occurrence and left the tree
corrupted; the same thing happened in `read_aloud.rs`, where `state.paused_chunk = None;` already existed
in `skip_worker_to`, so the PY45 case restored *that* line and left the pause mutation in place. Every
later case for two guards then reported `BROKEN (fails on the clean tree)`, which reads exactly like a mass
guard failure.

The harness now **snapshots the file's bytes** before mutating and writes them back, so restoration is
exact and independent of the replacement text. `restore` also runs only when a mutation actually happened,
so a refused anchor still reports `PROBE BUG` rather than being masked by a second failure raised from
inside `finally`. The two corrupted lines in `window.rs` and the two in `read_aloud.rs` were found by
reading `git diff` — the same lesson §5's *killed probe* note records, now with a cause and a fix rather
than a procedure. `SKILL.md` §4/§5/§6/§9 were updated.

### 7.5 Bar (second pass)

| command | result |
|---|---|
| `bash -n scripts/source-audit.sh` | SYNTAX OK |
| `bash ./scripts/source-audit.sh` | `PASS=721 FAIL=0`, 74 s |
| guard probe, `cases.iteration-53.json` (87 cases) | `non-vacuous 87/87` (first round `61/86`) |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 566 passed / 0 failed (first pass: 560; +6 tests) |
| `cargo deny check` | not-run — not installed on this host; no crate was added |
| GUI traces for either item | not-run — this environment cannot run the GUI |

The tree was confirmed pristine after the probe: `find . -name "*.probebak"` empty, and the working tree's
brace/paren balance identical to the index for all three touched source files.


## 8. Third pass — the packaged build came back with the same item, and the cause was the configured provider

### 8.0 The report, verbatim

> On playback it's still the same — every time we press pause and then play from the system, it starts from
> the beginning of the current chunk. Find what the issue is, why we can't implement it — either we're breaking
> position saving, or we previously broke the transition to the next chunk at the end. Can you check and properly
> rework the states and the handling of playback/restoration. Also within the current iteration. (We committed
> the previous one so as not to lose it, don't be surprised.)

The baseline moved: `f369f58` ("feat: add right-hand outline pane and read-aloud line styling") contains the
whole second pass — `read_aloud.rs` +328, `tts_host.rs` +396 — and the tree was clean.

### 8.1 The second pass's mechanism is sound; the cut is not

Reading order first, to avoid re-litigating a fix that was already right: `drain_media_session_events` →
`toggle_read_aloud` → `ReadAloudWorker::resume` → `resume_worker` → `accept_request`/`materialize_cached_request`
→ `start_prepared` → `trimmed_from`. Every link is present and coherent, and `pause_worker`'s
`started_offset + started_at.elapsed()` is the accumulated position ADR-0048 specified.

A new test was written to settle it rather than argue it:
`a_resume_hands_the_player_a_file_trimmed_to_the_paused_position` builds a real 4-second WAV through
`tts_host::prepare_audio`, puts it in the session cache, plays it with `started_at` 1.5 s in the past,
pauses, resumes, and calls `start_prepared`. It asserts the resumed `PlayingChild.started_offset >= 1.5 s`,
that the artifact it was handed is *shorter* than the original, and that `Started { offset }` carries the
same offset. **It passes.** So the resume path is not what is broken.

`trimmed_from` is. It accepted exactly two containers — RIFF/WAVE and AIFF/AIFF-C, both via `pcm_payload`
— and answered `None` for everything else, which `start_prepared` turns into
`(audio, Duration::ZERO)`: the whole file, an honest zero, and a chunk that restarts from its first
syllable.

### 8.2 The provider is not the default the ADR reasoned about

ADR-0048 justified the two-container cut with "the macOS system voice, which is the default", and that
clause is the bug. The build's own settings file —
`~/Library/Application Support/io.inkvault.InkVault/settings.json` — says:

```json
"read_aloud": { "plugin_id": "inkvault.read-aloud", "provider": "loopback-openai",
                "voice": "chernyak", "model": "omnivoice", "speed": 1.1, … }
```

`loopback-openai` is the OpenAI-compatible `/v1/audio/speech` provider, and
`plugins/read-aloud/src/lib.rs`'s `container_finish` labels every response from it `AudioFormat::Mp3` —
the request body it sends asks for `"response_format":"mp3"`. So the artifact the host was handed was MP3,
`pcm_payload` refused it, and the chunk restarted on every pause. `Edge` answers in MP3 too. The one path
that worked was the one nobody was using.

Confirmed against the provider directly: `POST http://192.168.3.60:7733/v1/audio/speech` answers 19 389
bytes of **MPEG-2 Layer III at 24 kHz**, 97 frames, 2.328 s, behind a 45-byte ID3v2 tag.

### 8.3 What changed

- `mp3_frame_at(bytes, cursor)` — the frame-header decode, extracted from the walk
  `mp3_duration_seconds` already performed, returning a frame's length and its duration. Both readers now
  call it; a second copy is how two readers agree today and drift tomorrow.
- `mp3_cut_offset(bytes, seconds)` — the byte offset of the frame *containing* `seconds`, rounding down
  like the PCM cut so at most one frame is repeated and no word is skipped. The ID3v2 prefix is skipped by
  the walk and added back to the offset, which indexes the whole file.
- `cut_mp3_artifact` — writes the tail as an `.mp3` artifact. No re-heading: MPEG audio carries no sample
  index to rewrite and the player needs no container header to read from a frame boundary.
- `trimmed_from` — tries `pcm_payload` first, falls through to the MPEG cut, and chooses from the file's
  **magic**, never from `PreparedAudioFile.extension`. The plugin labels every OpenAI-compatible response
  `mp3` whatever the server sent, so a label the host itself wrote must not decide what the host can parse.
- `cut_pcm_artifact` / `write_cut_artifact` — the PCM path and the temp-file write, split out so the two
  containers share one writer.
- Two comments corrected: `reset_read_aloud_clock`'s doc and `toggle_read_aloud`'s `Paused` arm both still
  said a resume anchors the clock "at zero". They still drop the estimate — the worker is the authority —
  but `Started` anchors it at the offset the worker actually cut to.

### 8.4 Verified against the real artifact, not a fixture

The Rust cut was run on the provider's own bytes (via a throwaway probe module, since removed):

```
len=19389 duration=Some(2.328)
seconds=0.5 offset=Some(3741)   seconds=1 offset=Some(8037)   seconds=2 offset=Some(17541)
bytes_after_cut=15648   cut_duration=Some(1.848)
```

`/usr/bin/afinfo` reads the cut as `MPG3`, 1 ch, 24 kHz, **77 packets** — exactly 97 − 20, so the cut is
frame-aligned and nothing was resampled. The original `afinfo` reports "audio bytes: 19344" and the cut
reports "audio bytes: 15648", which is `19389 − 45 − 3696`: the ID3 tag and 20 whole frames.

### 8.5 Tests and guard

- `a_resume_cuts_an_mp3_at_a_frame_boundary` — 40 synthetic 417-byte frames at 128 kbps/44.1 kHz; the cut
  at 0.5 s is exactly `stream[19 * 417..]`, stays `.mp3`, keeps the frame the position falls inside, is
  itself a well-formed stream (`mp3_duration_seconds` agrees), and refuses a position before the first
  frame and one past the end.
- `an_mp3_cut_measures_from_the_first_frame_past_the_id3_tag` — a 1 000-byte ID3v2 tag is skipped by the
  walk and added back to the offset.
- `the_cut_follows_the_bytes_not_the_extension_the_render_was_filed_under` — a WAV labelled `mp3` is cut
  as PCM; an MPEG stream labelled `wav` is cut as MPEG audio.
- `an_artifact_the_host_cannot_cut_is_refused_rather_than_guessed` — rewritten. Its old premise ("a
  provider's MP3 has no PCM to locate") is exactly what this pass reverses; it now refuses a foreign
  container, a compressed AIFF-C `ima4`, and an MPEG stream too short to hold one whole frame.
- New guard `Iteration 53 the artifact slicer also cuts an MPEG audio stream at a frame boundary`, proved
  non-vacuous by 19 mutation cases: **`non-vacuous 19/19`** (`cases.iteration-53-mp3-cut.json`).
- The existing `Iteration 53 a resume plays the paused position …` guard gained the new end-to-end test
  name, and the bundle guard gained ADR-0049 and `35.36`.

### 8.6 Bar (third pass)

| Command | Result |
| --- | --- |
| `bash -n scripts/source-audit.sh` | `SYNTAX OK` |
| `bash ./scripts/source-audit.sh` | `PASS=722 FAIL=0` (721 before; +1 guard) |
| guard probe, `cases.iteration-53-mp3-cut.json` (19 cases) | `non-vacuous 19/19` |
| `cargo fmt --all` then `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 570 passed / 0 failed (566 before; +4 tests) |
| `cargo deny check` | not-run — not installed on this host; no crate was added |
| GUI pause→play on the packaged build | not-run — this environment cannot drive the OS transport |

`git status` after the probe shows only the four intended files: `read_aloud.rs`, `tts_host.rs`,
`window.rs`, `source-audit.sh`.

### 8.7 What the state machine needed, and what it did not

The user asked whether the position memory or the completion advance had been broken. Neither had:
`poll_playback` still advances on a clean exit and on nothing else, and a resumed player still reaches a
clean exit when its *shorter* file ends — so the auto-advance to the next chunk is untouched, and the
per-frame `Finished`-on-a-clean-exit rule from ADR-0046 §2 stands. `PausedChunk`,
`WorkerState.resume_offset`, `PlayingChild.started_offset` and `SpeakEventKind::Started { offset }` all
stand as ADR-0048 left them. The defect was never in the states; it was in what the cut would accept, and
that is the one thing this pass changes.
