# InkVault — Iteration 53 report

**Date:** 2026-10-01
**Status: SUCCESS on every native gate; seven reported behaviours are corrected in source and covered by
tests, but none of them has been seen working on a host.** Final: `PASS=722 FAIL=0` (audit), clippy clean,
`cargo fmt --check` clean, **570 tests passed / 0 failed**, and every changed or new audit guard proven
non-vacuous — `non-vacuous 87/87` on the iteration-53 case list and `non-vacuous 19/19` on the third-pass
list, after the probe rejected the first round at `61/86` and a **harness bug it exposed had already
corrupted two files**, both recorded below. No GUI interaction is possible in this environment; see
*Checks* and *Known limitations*.

Baseline: the end of iteration 52 (`docs/adr/0046-…` accepted, audit `PASS=716 FAIL=0`). Working doc:
`docs/working/inkvault-iteration-53-worklog.md` (§1–§6 first pass, §7 second pass, §8 third pass).

This iteration ran in **three passes against the packaged build**. The first pass corrected four reports;
the build was packaged and run again, and two of the three items came back fixed while two new ones were
reported. Both new ones are consequences of the ADR the first pass wrote — so the second pass is a
correction of a correction, and ADR-0048 supersedes ADR-0047 in two places rather than adding surface. The
build was packaged a third time, and **the resume item came back unchanged**; the third pass found the
cause outside the state machine entirely — in which audio containers the cut would accept — and ADR-0049
supersedes one sentence of ADR-0048.

## Diagnosis

### First pass (four reports, one session, all in Read Aloud)

Three of the four were consequences of iteration 52's own decisions — **one of them a regression
introduced by ADR-0046 §2 itself**.

1. **The auto-advance loop.** ADR-0046 §2 replaced "a clean exit is a finished chunk" with "a clean exit
   *short of the measured length* is a pause that drained the player" (`playback_ended_early`, tolerance
   1.5 s). When that predicate fires on a **genuine** completion, `poll_playback` sets
   `next_segment = Some(request.segment_index)`, re-queues the same request and publishes **no**
   `Finished`. `start_prepared` had already removed the segment from `state.prepared`, so the request is
   not "known", the admission path accepts it, and the same chunk plays again — and again.
2. **The band painted past the end of the text.** `row_text_extent` derived the visual row as
   `position_for_index(index, line_height)?.y / line_height`. That `y` is **absolute** (seeded from
   `bounds.origin`), so for every block below the first the quotient runs past the last row,
   `boundary_byte(row_ix - 1)?` returns `None`, and the caller fell back to `bounds.size.width` — the
   whole column. Correct on the first line of the viewport, a full-width stripe everywhere else.
3. **The highlight drifted behind the voice after a pause.** The pause was `SIGSTOP`. `SIGSTOP` stops
   the *process*, not the audio *device*: the samples already handed to CoreAudio keep draining while the
   app-side clock is frozen, and the lag never recovers.
4. **The estimate counted characters that are never spoken.** `estimate_read_aloud_offset` applied the
   audio fraction to the chunk's **raw source byte span**, which still contains the `#`, `*`, `_`, `~`,
   decoration runs, escapes and tail marks that `normalize_spoken_chars` / `finalize_spoken_unit` strip
   before the text reaches the provider. The spoken text is shorter than the span, so the estimate was
   systematically **ahead** of the voice — the opposite sign to (3), which is why the two together read
   as a wandering band rather than a consistent offset.

The *sizing* half of report 4 is **not** a defect, and this is recorded so it is not re-investigated:
`push_unit_slices` measures `policy.max` against the already-stripped `chars`, so chunk sizing was always
in spoken characters. Only the *position* half used the raw span.

### Second pass (two reports, from the packaged iteration-53 build)

Both are consequences of ADR-0047, the record the first pass wrote.

5. **A resume replayed the chunk from its first syllable.** ADR-0047 §1 chose to *kill* the player on
   pause — correct, because `SIGSTOP` freezes the process and not the audio device — but what it threw
   away is the **position**: `resume_worker` re-queued the chunk and `start_prepared` spawned a fresh
   player on the **whole** file. ADR-0047 recorded that as an accepted cost. It is not actually forced.
6. **The band landed over the empty space to the right of a short continuation row.** ADR-0046 §1 and
   ADR-0047 §2 both computed the extent as `(start_x, width)` and painted it at `bounds.left() + start_x`,
   with `start_x = line.x_for_index(start_byte)` — the x of the row's first byte **inside the unwrapped
   line**. For row 0 that x is 0; for a continuation row it is the *wrap point*, tens or hundreds of
   pixels into the line. The band was therefore painted over the empty space to the right of the row, at
   the row's correct width — the report exactly, including "the width may differ but be nearly the same".

### Third pass (the same resume item, from the packaged build)

7. **The resume still restarted the chunk, because the artifact could not be cut at all.** This is *not* a
   defect in the second pass's state machine, and that was established by test before anything was changed:
   `pause_worker` records the accumulated position, `resume_worker` re-queues the chunk with
   `resume_offset`, and `start_prepared` hands the player a cut file — a new end-to-end test
   (`a_resume_hands_the_player_a_file_trimmed_to_the_paused_position`) drives a real `PreparedAudio`
   through all three and **passes**. What failed is `PreparedAudio::trimmed_from`, which cut exactly two
   containers — RIFF/WAVE and AIFF/AIFF-C — and answered `None` for everything else, which
   `start_prepared` turns into `(audio, Duration::ZERO)`: the whole file, an honest zero, and a chunk that
   restarts from its first syllable.

   ADR-0048 justified that two-container cut with "the macOS system voice, **which is the default**". The
   default is not what this build runs. Its own settings file
   (`~/Library/Application Support/io.inkvault.InkVault/settings.json`) names
   `provider: "loopback-openai"`, the OpenAI-compatible `/v1/audio/speech` path, whose plugin
   `container_finish` labels **every** response `AudioFormat::Mp3` — the request body asks for
   `"response_format":"mp3"`. The artifact the host was handed was MP3, `pcm_payload` refused it, and the
   resume never had a chance. Edge synthesis answers in MP3 too. The one path that worked was the one
   nobody was using. Confirmed against the provider directly: it answers 19 389 bytes of MPEG-2 Layer III
   at 24 kHz (97 frames, 2.328 s) behind a 45-byte ID3v2 tag.

## Что сделано

### 1. A pause takes the player away; a resume queues the same chunk again *(first pass)*

`pause_worker` **kills** the player (`kill` + `wait`) and remembers its request; `resume_worker` re-queues
that request through the ordinary admission path, so a cached render is reused. `poll_playback`'s
completion arm is now `if status.success() { … }` and nothing else.

**Deleted:** `audible_elapsed`, `playback_ended_early`, `EARLY_EXIT_TOLERANCE_SECONDS`,
`PlayingChild.audio_seconds` / `paused_total` / `paused_at`, the replay branch in `poll_playback`, the
test `a_clean_exit_short_of_the_chunk_is_not_a_finished_chunk`, and app-side `resume_read_aloud_clock` +
`resume_keeps_the_chunk`.

The rule that replaces the heuristic needs no duration at all:

> A player we never killed, that exited successfully, has reached the end of its own input.

`pause`, `stop` and `skip` all *take the player away*, so a child still in `state.playing` has never been
signalled by us. The fix deliberately does **not** depend on which candidate cause made the old predicate
fire (an over-measured `audio_seconds`, or a 1.5 s tolerance too tight for short chunks): both are the
same mistake — inferring "we stopped this" from a duration — and no tolerance repairs an inference whose
premise is wrong.

### 2. The band is bounded by the wrap boundaries of the row, and a missing extent paints nothing *(first pass)*

`row_text_extent` derived the row index by **counting the wrap boundaries at or before the byte** instead
of dividing an absolute y by a row height, and the caller's `bounds.size.width` fallback was removed: a
row whose extent cannot be derived paints no band. This is the same discipline ADR-0045 §1 used when it
replaced a byte *range* with a byte *point* — make the wrong answer unrepresentable rather than
compensating for it at the call site.

### 3. The planner publishes the projection it already computes; the estimate indexes it *(first pass)*

`SpeechUnit`, `SpeechSegment` and `PendingChunk` gained `spoken_source: Vec<SourceOffset>` — one source
byte per character of `text`, in order — and `finalize_spoken_unit` returns text and map **together**,
because the trim is one decision. The appended full stop is anchored to the end of the last character
actually spoken; `append_unit` concatenates the map exactly as it concatenates the text, **including the
separator the synthesizer pauses on**, or the map would be one entry shorter than the text per unit
boundary and every later position would drift.

`estimate_read_aloud_offset` no longer reads `segment.source` at all; it indexes the projection and names
the last spoken character, never one past it.

### 4. A pause remembers the chunk *and the position in it*; a resume cuts the audio to that position *(second pass)*

`WorkerState.resume_request` became `paused_chunk: Option<PausedChunk> { request, offset }`, and
`PlayingChild` gained `started_offset: Duration` — the offset this player's own input begins at. The pause
measures the position as the sum of the two, so a second pause in the same chunk keeps the position the
first resume trimmed to instead of rewinding by it.

`resume_worker` records `state.resume_offset = Some((segment_index, offset))` and re-queues the request;
`start_prepared` — the single place a chunk becomes audible — consumes it and cuts the artifact:

```rust
let (audio, started_offset) = match audio.trimmed_from(resume_offset) {
    Some(trimmed) => (trimmed, resume_offset),
    None => (audio, Duration::ZERO),
};
```

The position is recorded **after** the admission call, because that path resets the worker when the
request's generation differs from the worker's own, and a position recorded first would be discarded with
the rest of the stale state.

Five things are deliberate:

- **The event says where the audio begins.** `SpeakEventKind::Started` became `Started { offset: Duration }`
  and the UI seeds its in-chunk clock from it instead of assuming zero. The worker is the only party that
  knows whether the player got the whole chunk or a trimmed one. A UI that assumed zero would put the band
  back at the top of a chunk being spoken from the middle — the drift ADR-0047 §1 was trying to remove,
  reintroduced from the other side.
- **An untrimmable artifact reports zero, not the intent**, so the clock and the band follow the audio that
  is actually playing.
- **The position is keyed by segment**, so a seek landing between the pause and the resume cannot apply a
  stale position to a different chunk.
- **The deadline follows the remaining audio** (`seconds - started_offset`), not the whole chunk again.
- **The cut is one output format.** `trimmed_from` always writes a WAV, whatever the source container was,
  so the player, the duration reader and the recorder keep seeing what they already understand.

`trimmed_from` locates the samples with the new `pcm_payload`, which sniffs the container by **magic** —
never by the file extension the producer happened to set — and understands the two containers this
application can produce, refusing everything else:

- **RIFF/WAVE** — every plugin render and the host's own `pcm_to_wav`. 16-bit PCM, little-endian.
- **AIFF/AIFF-C** — `/usr/bin/say -o`, the macOS system voice and therefore the **default** backend. `say`
  writes AIFF-C with compression type `twos`: big-endian signed 16-bit PCM. `NONE` is the same data under
  its other name, `sowt` the byte-swapped spelling; anything else (`ima4`, `MAC3`) is compressed and
  refused.

The AIFF-C `COMM` chunk is read field by field (`channels` at +0, `sampleSize` at +6, the 80-bit extended
sample rate at +8, `compressionType` at +18) and `SSND`'s own `offset` is honoured, because it pads the
front of its sound data. The 80-bit extended float is decoded with exponent bias 16_383 and a non-finite
rate is refused rather than truncated. Big-endian samples are exchanged into the little-endian order a WAV
declares; `sowt` samples are copied as they are.

### 5. The band is the row's *width*, painted at the layout's left edge, with its top from the same row index *(second pass)*

`row_text_extent` became `spoken_row_extent(index) -> Option<(Pixels, Pixels)>` returning the row's **top**
and **width**, and the paint site is `gpui::Point::new(band_layout.bounds().left(), top)`. The wrap-point
x is gone, because `WrappedLine::paint` resets the glyph origin to `origin.x` at a boundary — **every row
is painted from the layout's left edge** — so the row's x is `bounds.left()` by construction.

The boundary convention was extracted into one named rule that both the caret and the band ask for:

```rust
fn wrapped_row_index(boundaries: impl Iterator<Item = usize>, byte: usize) -> usize {
    boundaries.filter(|&boundary| boundary <= byte).count()
}
```

and `caret_position_for_index`'s inline boundary test became `starts_a_wrapped_row`. A byte sitting exactly
on a wrap boundary belongs to two different rows depending on which computation is asked; the caret and
the band both need the *painted* answer, so the answer is defined once and both call it. The previous shape
had the band's top and width each deriving their own, which is how they came to disagree by a row.

### 6. An MPEG audio stream is cut at a frame boundary, so the resume works on the configured provider *(third pass)*

`trimmed_from` accepted two containers and refused everything else. It now also accepts MPEG audio, which
is what the configured provider actually returns — and which needs no decoder, because MPEG audio is a
chain of self-contained frames.

- `mp3_frame_at(bytes, cursor)` — the frame-header decode, **extracted** from the walk
  `mp3_duration_seconds` already performed, returning a frame's length and its duration. Both readers now
  call it; a second copy is how two readers agree today and drift on the next change to either table. It
  refuses the reserved and free-format bitrate indices, because a frame whose length cannot be derived
  desynchronises the walk and every offset after it.
- `mp3_cut_offset(bytes, seconds)` — the byte offset of the frame **containing** `seconds`, rounding down
  exactly as the PCM cut does: at most one frame is repeated, and no word is skipped. The ID3v2 prefix is
  skipped by the walk and added back to the offset, which has to index the whole file the player is handed.
- `cut_mp3_artifact` — writes the tail as an `.mp3` artifact, unchanged. MPEG audio carries no sample index
  to rewrite and the player needs no container header to read from a frame boundary, so the "always re-head
  as WAV" rule is a rule about *PCM* sources, not about the cut.
- `trimmed_from` now tries `pcm_payload` first and falls through to the MPEG cut, choosing from the file's
  **magic** rather than from `PreparedAudioFile.extension`. This is not tidiness: the plugin labels every
  OpenAI-compatible response `mp3` *whatever the server sent*, so a server that ignores the requested
  `response_format` would have had a perfectly cuttable WAV refused on the strength of a label the host
  itself wrote.
- `cut_pcm_artifact` and `write_cut_artifact` split the PCM path and the temp-file write out, so both
  containers share one writer.

The refusals that remain are the ones that cannot be worked around: a compressed AIFF-C, a free-format or
reserved-bitrate MPEG stream, any other container, and a position outside the stream. Each still restarts
the chunk and still reports a zero offset — the honest degradation ADR-0048 established.

Two comments that had gone stale were corrected: `reset_read_aloud_clock`'s doc and `toggle_read_aloud`'s
`Paused` arm both still said a resume anchors the clock "at zero". They still drop the in-chunk estimate —
the worker is the authority on where the audio restarts — but `Started` anchors it at the offset the worker
actually cut to.

## Cost control (explicitly requested)

- The projection is built **once per plan** — a plan is rebuilt on a revision or scope change, not per
  frame — in the planner that already computed it. The app only reads it.
- The estimate is **O(1)**: one `round`, one index, one array read. No allocation on the estimate path.
- `update_read_aloud_offset` is still change-gated: one comparison per event pump, and a repaint only when
  the **offset** moves. No glyph is re-shaped and no frame is requested for a position inside the row
  already banded.
- The cut is a `fs::read` and a rewrite of one chunk's samples. It runs **once per resume**, on the worker
  thread, off the frame path. The MPEG cut adds one walk of the frame headers over that same chunk — the
  walk the duration reader already did for the same bytes — and one slice; there is no decode and no
  re-encode.
- No new crate, no new runtime, no new thread.

## Изменённые / новые файлы

| path | what and why |
|---|---|
| `crates/app/src/plugins/read_aloud.rs` | **1st pass:** `pause_worker` kills and remembers; `resume_worker` re-queues; `WorkerState.resume_request`; the completion arm is `status.success()` alone; `audible_elapsed` / `playback_ended_early` / the replay branch / `paused_total` / `paused_at` deleted. **2nd pass:** `PausedChunk { request, offset }`, `PlayingChild.started_offset`, the accumulated pause position, `resume_offset: Option<(usize, Duration)>` recorded after admission, `Started { offset }`, the remaining-audio deadline; 2 tests added, 1 rewritten |
| `crates/app/src/plugins/tts_host.rs` | `PreparedAudio::trimmed_from`, `PcmPayload` + `pcm_payload` (magic sniffing), `aiff_pcm_payload`, `aiff_sample_rate`, `pcm16_little_endian`; 4 tests added. **3rd pass:** `mp3_frame_at` (the header decode extracted from `mp3_duration_seconds`), `mp3_cut_offset`, `cut_mp3_artifact`, `cut_pcm_artifact`, `write_cut_artifact`; `trimmed_from` falls through from PCM to MPEG and chooses by magic; 3 tests added, 1 rewritten |
| `crates/core/src/speech.rs` | `spoken_source` on `SpeechUnit`, `SpeechSegment` and `PendingChunk`; `finalize_spoken_unit` returns text + map; `append_unit` concatenates the map with the separators; `flush` takes and clears it; `spoken_significant_end` now takes `&[ProjectedChar]` (which also removed a duplicated scan); 1 test added |
| `crates/app/src/ui/window.rs` | **1st pass:** the boundary-count row index; the container-width fallback removed; `read_aloud_offset_in_chunk` indexes the projection; `estimate_read_aloud_offset` reads `segment.spoken_source`; the resume arms reset the clock; `resume_read_aloud_clock` / `resume_keeps_the_chunk` deleted. **2nd pass:** `spoken_row_extent` returns `(top, width)`; `wrapped_row_index` + `starts_a_wrapped_row`; the paint site uses `bounds().left()`; the `Started` arm seeds the clock from the event; 2 tests added. **3rd pass:** two stale comments corrected (`reset_read_aloud_clock`'s doc and `toggle_read_aloud`'s `Paused` arm no longer claim a resume anchors the clock at zero) — no behaviour change |
| `scripts/source-audit.sh` | the drained-player guard **replaced**; the spoken-projection guard **added**; three iteration-53 guards added (`a resume plays the paused position`, `the artifact slicer cuts both PCM containers`, `the band covers the row the character is painted on`); the band guard, the in-chunk-clock guard, the iteration-45 liveness guard and the iteration-52 in-chunk guard updated for the constructs this iteration replaced; iteration 31 and 47 guards updated; the bundle guard extended. **3rd pass:** the MPEG-cut guard **added**; the resume guard gained the new end-to-end test; the bundle guard gained ADR-0049 and `35.36` |
| `docs/adr/0047-…-row-band-extent.md` *(new, 1st pass)* | supersedes ADR-0046 §2 in full, ADR-0046 §1's fallback and `row_ix`, ADR-0045 §2's partial-resume rule, and the source-span interpolation from ADR-0044 §6 |
| `docs/adr/0048-…-resume-at-position-and-the-row-the-band-covers.md` *(new, 2nd pass)* | supersedes ADR-0047 §1 and §2, and the `start_x` half of ADR-0046 §1 kept alive by ADR-0047 §2 |
| `docs/adr/0049-…-an-mpeg-audio-stream-is-cut-at-a-frame-boundary.md` *(new, 3rd pass)* | supersedes one sentence of ADR-0048 §Consequences ("A provider that returns MP3 still restarts the chunk") and the same claim in `trimmed_from`'s doc comment; records what still refuses, and the two options deliberately not taken (requesting a cuttable `response_format`, and seeking with `AVAudioPlayer`) |
| `docs/adr/README.md` | index entries for ADR-0047, ADR-0048 and ADR-0049 |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | append-only `35.34. Iteration 53`, `35.35. Iteration 53 (second pass)` and `35.36. Iteration 53 (third pass)`; nothing above them changed |
| `docs/working/inkvault-iteration-53-worklog.md` | §5 execution log, §6 risky-assumption status, §7 second pass, §8 third pass |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-53.json` | 87 probe cases for this iteration's guards (was 30) |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-53-mp3-cut.json` | 19 probe cases for the third-pass MPEG-cut guard |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py` | **restoration is now a byte-for-byte snapshot** instead of the inverse replacement, and `restore` runs only when a mutation actually happened — see *The probe exposed a harness bug* |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/SKILL.md` | the sixth way a guard is vacuous (mutation narrower than the assertion's scope), the snapshot-restore rule, and the "a batch of BROKEN across several guards means the tree, not the guards" signal |

## Важные архитектурные решения

- **A rule with a free parameter is a rule with a premise, and the premise can be wrong.** The
  duration-plus-tolerance predicate needed a number the application does not own. The replacement has no
  parameter, which is why it cannot fire on a real completion. Prefer the rule that cannot be tuned
  wrongly.
- **Stop the thing that makes the sound, not the process that feeds it.** `SIGSTOP` on a player freezes its
  execution and leaves the device queue draining, so the audio outlives the pause and the clock stops while
  the sound does not. Taking the player away removes the drained-exit ambiguity at its source instead of
  interpreting it afterwards.
- **"The player cannot seek" is a fact about the player, not about the problem.** The host also owns the
  *file*. A resume needs a file that begins at the paused position, not a mechanism to move a playhead —
  which is why the accepted cost of ADR-0047 §1 was avoidable with primitives the host already had.
- **A position that is measured must be accumulated across the things that move it.** A resumed player
  already begins partway in, so `elapsed` alone is a *delta*, not a position. Adding it to the player's own
  start offset is what stops three pauses from replaying the passage three times.
- **The party that knows a fact is the party that must publish it.** Only the worker knows whether the
  player got the whole chunk or a trimmed one, so the start event carries the offset. A consumer that
  assumes is a consumer that will be wrong on the path nobody tested.
- **An absolute coordinate divided by a row height is not a row index.** `position_for_index` returns a
  point seeded from the layout's own origin. A row index inside one source line is the **count of that
  line's wrap boundaries at or before the byte** — a property of the line, independent of where it is
  drawn.
- **A coordinate inside one space is not an offset in another.** `x_for_index` is an x inside the
  *unwrapped* line; the row is painted from the layout's left edge. Returning the former as an offset is
  how the band came to sit over the empty space past a short row. The extent should have been a width and
  nothing else.
- **When two computations must agree, give them one rule to call.** The band's top and width each derived
  their own boundary answer and disagreed by a row at a boundary byte. Extracting `wrapped_row_index` and
  having the caret call it too is the repair, not making the two agree by hand.
- **A fallback that paints a wrong answer is worse than no answer.** A missing extent must paint nothing,
  not the container width. Same discipline as replacing a range with a point: make the wrong answer
  unrepresentable.
- **Whoever computes the text owns the projection back to the source.** The spoken text is not a slice of
  the source, so a consumer that needs the mapping must be given the one the producer already had.
- **A separator is spoken, and a synthesised character still needs a position.** Both take a place in the
  projection, or every later position drifts.
- **A mutation probe that restores by inverse replacement needs the replacement text to be unique too.** A
  case whose `new` is itself a real line restores the *wrong* occurrence. Snapshot the bytes; do not invert.
- **A batch of `BROKEN` across several guards is a statement about the tree, not about the guards.** Read
  `git diff` before reading a guard body.
- **A default is not a configuration.** ADR-0048 reasoned that the resume was survivable because the macOS
  system voice renders AIFF-C, "which is the default". The build's own settings file names a different
  provider, and that provider's format was the one the cut refused — so a rule whose truth depends on which
  provider the user selected is a rule about one configuration, not about the feature. **Read the settings
  the build actually ships with before reasoning about "the default path".**
- **"There is no PCM to locate without a decoder" is true of the samples and false of the container.** MPEG
  audio frames are self-contained and independently addressed, so a stream can be cut at a frame boundary
  with no decoder at all — the same walk the duration reader already performed. The container's
  addressability is a separate question from the samples' decodability.
- **A label the host wrote must not decide what the host can parse.** The plugin labels every
  OpenAI-compatible response `mp3` whatever the server sent. Choosing the cut from the file's magic rather
  than from the extension the host itself set is what keeps a server that ignores `response_format` from
  having a cuttable artifact refused.
- **A seam is acceptable; a restart is not.** MPEG Layer III's bit reservoir means the first frame kept can
  decode imperfectly — about one frame, once per resume. Bound the imperfection and state it; do not trade a
  bounded seam for the unbounded one that was reported three times.
- **Verify a format fix against the artifact, not against a fixture.** The cut was checked against the
  stream the configured provider actually returns, and the result was read back by the platform's own
  parser (`/usr/bin/afinfo`) rather than by the code under test.

## Checks

| command | result | note |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | run before every audit invocation; it caught an apostrophe inside a guard comment in the first pass and a second one in the second pass |
| `bash ./scripts/source-audit.sh` | **passed** | `PASS=722 FAIL=0`, TOTAL 73 s (iteration 52: 716 guards, 84–94 s; the second pass ended at 721) |
| guard non-vacuity probe (`inkvault-guard-probe` skill) | **passed** | `non-vacuous 87/87` on the iteration-53 list and `non-vacuous 19/19` on the third-pass MPEG-cut list. The **first** round of the iteration-53 list was `61/86`: two case-design bugs and 23 reports caused by a harness bug that had corrupted two files. All three are recorded below |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** | clean |
| `cargo fmt --all --check` | **passed** | clean |
| `cargo test --workspace --locked` | **passed** | **570 passed / 0 failed** across 21 binaries (iteration 52: 560; +10 tests this iteration, of which +4 in the third pass) |
| the MPEG cut, against the configured provider's own artifact | **passed** | `mp3_cut_offset(0.5 s)` → byte 3741 (past the 45-byte ID3v2 tag, at frame 20); the 15 648-byte result is read by `/usr/bin/afinfo` as `MPG3`, 24 kHz, **77 packets** = 97 − 20, so the cut is frame-aligned and nothing was resampled |
| tree pristine after the probe | **passed** | `git status --porcelain` shows only the four intended source files after the third-pass probe |
| GUI traces for items 1–7 | **not-run** | this environment cannot run the GUI, and cannot drive the OS transport controls |
| `cargo deny check` | **not-run** | not installed on this host; no crate was added in any pass, so the previous dependency evaluation stands |

### The probe rejected two guards (first pass)

`non-vacuous 23/25`. The two failures were two different kinds of mistake and both are the useful part:

| guard | why it could not fail | fix |
|---|---|---|
| spoken projection | the guard asserted `speech.count("spoken_source: Vec<SourceOffset>") >= 2`. There are **three** sites, so mutating one still left two. A threshold on a count is not a pin. | assert each of the three sites by its own shape |
| in-chunk clock, resume ordering | the guard asserted the ordering over the whole rest of the match, and the **`Error` arm also resets the clock** and comes after the `Paused` arm — so removing the reset from the resume arm left the assertion satisfied by a different arm | slice each arm and assert inside its own body |

### The killed probe left a mutation on disk (first pass)

The first `cases.iteration-53.json` run (30 cases × 3 runs) exceeded the shell budget and was `SIGTERM`ed.
`guard_probe.py` restores in a `finally`, and **a signal does not run a `finally`** — so a mutation stayed
on disk and the next run reported six cases as `BROKEN (fails on the clean tree)`, which reads exactly like
a destroyed guard. It was found by reading `git diff` rather than by trusting the verdict, restored, and
re-run.

### The probe exposed a harness bug, and it had already corrupted the tree (second pass)

`non-vacuous 61/86` on the first round of the rewritten list. Two of the failures were case-design bugs of
a kind the skill did not name — **the mutation was narrower than the assertion's search scope**. A guard
that greps the whole file for `Duration::from_secs_f64` is not tested by a case that removes one of its
four occurrences, and a guard asserting `deadline: Instant` is not tested by renaming the struct field
while `deadline: Instant::now()` — a longer string containing it — still matches. Both reported
`VACUOUS (cannot fail)`; both were widened with `"all": true`, and the pattern is now the skill's sixth
way a guard is vacuous.

The remaining 23 were **not** guard failures. The harness undid a mutation by replacing `new` back with
`old`, which takes the **first** occurrence of `new` in the file. Two cases had a replacement text that is
itself a real line:

- `row = row.child(band)` → `row = row.child(text);`, when `row = row.child(text);` is a real line nine
  lines above;
- `state.paused_chunk = Some(PausedChunk {` → `state.paused_chunk = None;`, when `state.paused_chunk =
  None;` already exists in `skip_worker_to`.

In both, the wrong occurrence was "restored": two lines of `window.rs` were mangled and the pause mutation
stayed on disk in `read_aloud.rs`, leaving a syntactically broken function. Every later case for two guards
then reported `BROKEN (fails on the clean tree)` — a batch of BROKEN spanning *different* guards, which is
a statement about the tree, not about the guards.

**Fix, in the harness:** `mutate` now returns the file's bytes and `restore` writes them back, so
restoration is exact and independent of the replacement text. `restore` also runs only when a mutation
actually happened, so a refused anchor still reports `PROBE BUG` instead of being masked by a second
failure raised from inside `finally`. The four mangled lines were found by reading `git diff`, repaired,
and the whole tree re-verified (brace/paren balance against the index; `PASS=721 FAIL=0`; 566 tests). The
skill's §4, §5, §6 and §9 were updated with the cause and the fix.

### Older guards updated because their pinned constructs changed

Not defects in those guards — each pinned a construct this iteration deliberately replaced: iteration 31
(the paragraph-separator decision), iteration 45 (`pause_started` is gone; a pause now takes the player and
remembers the chunk *and the position*), iteration 47 (`finalize_spoken_unit`'s new internals), iteration
52's band guard (the renamed extent, the new paint site, the shared row rule) and its in-chunk guard.

One **test** was rewritten in the third pass rather than a guard:
`an_artifact_the_host_cannot_cut_is_refused_rather_than_guessed` asserted that a provider's MP3 is refused,
which is precisely the premise the third pass reverses. It now refuses a foreign container, a compressed
AIFF-C `ima4`, and an MPEG stream too short to hold one whole frame — the refusals that survive.

## Exact build / run / manual verify commands

```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"

bash -n scripts/source-audit.sh
bash ./scripts/source-audit.sh                     # expect: SUMMARY: PASS=722 FAIL=0

python3 ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
    scripts/source-audit.sh \
    ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-53.json \
    --root .                                       # expect: non-vacuous 87/87

python3 ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
    scripts/source-audit.sh \
    ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-53-mp3-cut.json \
    --root .                                       # expect: non-vacuous 19/19

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked                    # expect: 570 passed / 0 failed
cargo build --release                              # the packaged binary for manual verification
```

Do not run the audit concurrently with the probe: the probe mutates a file the audit reads and produces a
spurious early failure. After any probe run, confirm `find . -name "*.probebak"` is empty **and** read
`git diff` — a killed probe does not restore.

### Manual verification (needs a GUI)

1. Start Read Aloud on a long note and let it run through several chunks. **Each chunk advances to the
   next one when it ends**; no chunk repeats. *(first pass, item 1)*
2. Open a note with a long paragraph that wraps into several visual rows, scroll so the spoken row is
   **not** the first line of the viewport, and start Read Aloud — the band is one visual row and it spans
   only that row's text. It never paints a stripe to the right of the text. Repeat in the light theme.
   *(first pass, item 2)*
3. Put a heading, an emphasised run (`**bold**`) and an inline tag in front of a long sentence, then start
   Read Aloud on it: the band reaches the row being spoken **at the same time as the voice**, instead of
   arriving early by the length of the markup. *(first pass, item 4)*
4. **Pause mid-sentence and press play: the chunk resumes at the position the pause interrupted**, not at
   its first syllable — and the band is at that position too, not at the top. *(second pass, item 5)*
5. Pause and resume **three times in a row** inside the same chunk: the position keeps moving forward. If
   it rewinds by the amount the previous resume trimmed to, `PlayingChild.started_offset` is not being
   accumulated. *(second pass, item 5)*
6. On a paragraph that wraps, let the band walk across a wrap boundary: it must stay on the row the
   character is painted on — **the row below the boundary byte**, not the row above — and never jump to
   the right of a short continuation row. *(second pass, item 6)*
7. **Do item 4 again with the provider this build is configured against** — the Read Aloud panel's
   `loopback-openai` provider, *not* the macOS system voice. This is the configuration the packaged build
   reported three times, and the third pass exists because the previous two verified the system-voice path
   instead. The resume must land at the paused position; a ~26 ms seam at the resume point is expected and
   is the documented cost of cutting MPEG audio at a frame boundary. *(third pass, item 7)*
8. With a **free-format or otherwise uncuttable** artifact, a resume still restarts the chunk and the band
   follows the restart rather than the pause position. That is the honest degradation, not a regression.
   *(third pass, item 7)*

## Known limitations

- **A resume is exact for PCM and frame-aligned for MPEG audio.** RIFF/WAVE, AIFF/AIFF-C and MPEG Layer
  III are cut. What still restarts the chunk is a compressed AIFF-C, a free-format or reserved-bitrate MPEG
  stream, any other container, and a position outside the stream — each of which the `Started` event
  reports as `Duration::ZERO`, so the band follows the audio rather than the intent.
- **An MPEG resume can carry a one-frame seam.** MPEG Layer III frames may reference main data that lived
  in the frames just dropped, so the first frame kept can decode imperfectly — about 26 ms at 44.1 kHz,
  once per resume. It is bounded and it replaces a full restart, but it is not the exactness the PCM cut
  has. Requesting a cuttable `response_format` from the provider, or seeking with `AVAudioPlayer`, would
  each remove it; neither is done here (ADR-0049, *Not decided here*).
- **The MPEG cut is verified structurally, not by ear.** `/usr/bin/afinfo` confirms the cut is a
  well-formed `MPG3` stream with exactly the right packet count, but no audio was listened to. A host run
  is the only way to judge whether the seam is audible.
- **A resume begins a few tens of milliseconds late.** The measured offset is "time since the player was
  spawned", which includes `afplay`'s start-up latency. The clock is seeded with the same number, so the
  band and the audio agree; the cost is a bounded, one-off, inaudible error in the direction of repeating
  a sliver, which is the safe direction. Removing it needs the player to report when it actually started
  producing sound.
- **The band is still a heuristic.** It is derived from the chunk's measured audio duration and a fraction,
  it is wrong at chunk boundaries, and it is absent when the provider reports no duration. It is painted
  inside the authoritative chunk highlight, never instead of it.
- **The kill-based pause and the AIFF-C reader are macOS assumptions.** Windows and Linux take the
  literal-paste path for the player and were not exercised; the AIFF-C reader exists because `say -o` is
  what macOS writes. The MPEG cut is platform-neutral. If another platform's player writes a different
  container, `trimmed_from` refuses it rather than guessing — which is correct but means a restart there.
- **None of the seven behaviours has been seen working on a host.** Four of them are *decisions reversed*
  rather than bugs fixed, which is exactly the class of change that needs a second look — and this is the
  third consecutive iteration in which the packaged build, not the test suite, found the defect. The third
  pass's own lesson is sharper: **the previous two passes verified a provider the build does not use.**
- **The projection costs one `usize` per spoken character per plan.** For a 600-character chunk that is
  4.8 KB. It is built once per plan and never per frame, and no cheaper form (a delta encoding, a per-unit
  interpolation) was adopted because each one reintroduces the approximation this iteration removed.
- **`cargo deny check` is still not installed** on this host, and no crate was added.

## Что важно следующей итерации

1. **Run the manual list above on a target host**, in order, and run **item 7 with the configured
   `loopback-openai` provider** — not the system voice. The previous two passes verified the system voice
   and the report came back unchanged both times; that is the single most important thing this iteration
   learned. Item 5 is the accumulation rule, which no test can observe from outside the worker.
2. **Re-check the resume path end to end on a real render of each container.** The AIFF-C field offsets and
   the MPEG frame walk were both validated against real artifacts — but one render each, on one host. A
   second voice, a second rate, a stereo render, and an MPEG-1 (44.1 kHz) stream would each exercise a
   branch the tests synthesize rather than observe. The configured provider answers MPEG-2 Layer III at
   24 kHz; the synthetic tests use MPEG-1 at 44.1 kHz, so both tables are covered on paper and only one is
   covered in the field.
3. **Consider asking the provider for a cuttable `response_format`.** `pcm` or `wav` would make the resume
   exact and remove the seam, and the host already supports both end to end. It is not done here because it
   changes a wire request to a third-party server on a promise this host cannot verify. If the seam is ever
   audible in item 7, this is the next change — and it belongs in the plugin, with a fallback that keeps the
   frame cut for servers that ignore the field.
4. **A cheaper projection, if it ever matters.** `spoken_source` is the simplest correct form. If a plan
   for a very large document ever shows up in a profile, the honest reduction is one entry per *run* of
   contiguous source, not a return to interpolation.
5. **Carry the probe lessons forward.** Any probe run that is killed, or that reports a batch of `BROKEN`
   across several guards, must be followed by a `git diff` before its verdict is believed. The harness now
   restores by snapshot, but a `SIGTERM` still skips the `finally`.
6. **The audit is at 722 guards and 73 s.** It is still well inside a usable budget, but the pattern this
   iteration shows — write guards, probe, the build finds a consequence of your own ADR, write more
   guards — is what is driving the growth. When a guard is replaced rather than added, retire the old one
   in the same commit.
