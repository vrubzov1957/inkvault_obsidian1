# ADR-0049: Iteration 53 third pass — an MPEG audio stream is cut at a frame boundary, so a pause survives on the provider this build is configured against

- Status: Accepted
- Date: 2026-10-01
- Supersedes: one sentence from **ADR-0048** §Consequences — "A provider that returns MP3 still restarts
  the chunk, and the event says so." — and the same claim in the doc comment on
  `PreparedAudio::trimmed_from` ("Anything it rejects — a provider's MP3, a foreign or truncated header —
  answers `None`"). The rest of ADR-0048 stands: the resume still plays the paused position, the position
  is still keyed by segment, `Started { offset }` still carries the position the audio really begins at,
  and an artifact that still cannot be cut still restarts the chunk and still reports zero. This record
  amends the frozen `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the
  append-only `35.36` amendment section.

## Context

ADR-0048 fixed the resume-at-position defect and was packaged. The packaged build came back with the same
report a third time:

> по воспроизведение все также - каждый раз если мы жмем паузу а потом плей с системы - оно начинается с
> наачал текущий чанк. найди в чем дело почему не можем реализовать - или ломаем запоминанеи позиции или
> ломали ранее преход к слеующему чанку по окончании.

ADR-0048's mechanism is sound and is not what failed. `pause_worker` records
`started_offset + started_at.elapsed()`, `resume_worker` re-queues the same chunk with
`resume_offset`, and `start_prepared` hands the player a file cut to that offset. That path was verified
end to end by a new test that drives a real `PreparedAudio` through all three and asserts the resumed
`PlayingChild`'s offset and the length of the artifact it was handed. It passes.

What failed is the *cut*, and the reason is a configuration the test suite never exercises.

`PreparedAudio::trimmed_from` cut exactly two containers: RIFF/WAVE and AIFF/AIFF-C, both located by
`pcm_payload`. Everything else answered `None`, and ADR-0048 recorded that as acceptable because "the
macOS system voice, which is the default", renders AIFF-C. The default is not what this build runs.

The application's own settings file — `~/Library/Application Support/io.inkvault.InkVault/settings.json` —
names the backend:

```json
"read_aloud": { "plugin_id": "inkvault.read-aloud", "provider": "loopback-openai",
                "voice": "chernyak", "model": "omnivoice", … }
```

`loopback-openai` is the OpenAI-compatible `/v1/audio/speech` provider, and the plugin's
`container_finish` labels **every** response from it `AudioFormat::Mp3`, because the request body it
sends asks for `"response_format":"mp3"`. So the artifact the host was handed was MP3, `pcm_payload`
refused it, `trimmed_from` returned `None`, and `start_prepared` fell back to
`(audio, Duration::ZERO)` — the whole file and an honest zero. The chunk restarted from its first
syllable on every pause, exactly as reported, and the "default backend" the ADR reasoned about was never
in play.

Two consequences of that diagnosis are worth stating plainly, because they set the shape of the fix:

- **The claim in ADR-0048 was about a default, not about the application.** A rule whose validity depends
  on which provider the user selected is not a rule about the feature; it is a rule about one
  configuration of it.
- **The failure was silent in the direction that matters.** `trimmed_from` refusing is the documented
  fallback and is correct behaviour; what made it a bug is that it is *expected* to succeed for the audio
  the user actually has, and it never could.

## Decision

### 1. MPEG audio is a cuttable container, cut at a frame boundary

An MPEG audio stream is a chain of frames, each carrying its own header and its own length. Cutting one at
a frame boundary needs no decoder and no re-encoding — only the frame walk this module already performed
to measure an MP3's duration. `mp3_cut_offset(bytes, seconds)` returns the byte offset of the frame that
*contains* `seconds`, and `cut_mp3_artifact` writes `bytes[offset..]` as an `.mp3` artifact.

The frame is chosen by **rounding down**, which is the same rule the PCM cut already follows and for the
same reason: the resumed audio repeats at most one frame rather than skipping the words that fall inside
it.

The tail is handed to the player **unchanged**. MPEG audio carries no sample index to rewrite and no
container header to rebuild, and the platform player reads it from a frame boundary without one.

### 2. The two containers share one frame-header decode

`mp3_duration_seconds` walked MPEG frame headers inline. That walk is now `mp3_frame_at(bytes, cursor)`,
returning the frame's length and its duration, and both readers call it. A second copy of the header
decode is precisely how the duration reader and the cut would come to disagree about the same bytes —
they would agree today and drift on the next change to either table.

`mp3_frame_at` refuses a header whose version, layer, bitrate index or sample-rate index is the reserved
or free-format value. A frame whose length cannot be derived desynchronises the walk, and every offset
produced after that point is meaningless.

### 3. The container is decided by the bytes, for both cuts

`trimmed_from` now tries `pcm_payload` first and falls through to the MPEG cut. The decision is made from
the file's own magic, never from `PreparedAudioFile.extension`.

This is not only tidiness. The plugin layer labels the OpenAI-compatible response `mp3` *whatever the
server actually sent*, so a server that ignores the requested `response_format` and answers in WAV would
have had a perfectly cuttable artifact refused on the strength of a label the host itself wrote. A label
the host sets must not decide what the host can parse.

### 4. The limits that remain are still refusals, and still honest

`trimmed_from` still returns `None` — and the caller still replays the chunk from its beginning and still
reports a zero offset — for:

- a compressed AIFF-C (`ima4`, `MAC3`, a decoded-not-PCM payload);
- a free-format or reserved-bitrate MPEG stream, which declares no frame length;
- any container that is neither PCM nor MPEG audio;
- a position before the first frame ends, and a position past the end of the stream.

## Consequences

- **A pause is survivable on the provider this build is configured against.** The artifact the
  `loopback-openai` provider returns is cut at a frame boundary, and the resumed player is handed a
  shorter file that begins where the pause interrupted. The same applies to Edge synthesis, which also
  answers in MP3.
- **The cut was verified against the real artifact, not against a synthetic one.** The configured
  provider was queried directly and answered a 19 389-byte MPEG-2 Layer III stream at 24 kHz (97 frames,
  2.328 s). `mp3_cut_offset` at 0.5 s returns byte 3 741 — past the 45-byte ID3v2 tag, at frame 20 — and
  the resulting 15 648-byte file is read back by `/usr/bin/afinfo` as a well-formed `MPG3` stream of 77
  packets. The frame count is exactly 97 − 20, so the cut is frame-aligned and nothing was resampled.
- **The bit reservoir costs one frame of fidelity at the seam.** MPEG Layer III frames may reference main
  data that lived in the frames just dropped, so the first frame kept can decode imperfectly — about 26 ms
  at 44.1 kHz, a fraction of a syllable. That is the price of resuming at a position on a player that
  cannot seek, and it is bounded: one frame, once per resume. The alternative was the whole chunk from its
  beginning, which is what the user reported three times.
- **The mislabelling hazard is gone.** A WAV that arrives labelled `mp3` is cut as PCM, and an MPEG stream
  filed under any other extension is cut as MPEG audio.
- **The state machine is unchanged.** `PausedChunk`, `WorkerState.resume_offset`, `PlayingChild.started_offset`,
  `SpeakEventKind::Started { offset }`, `pause_worker`, `resume_worker` and the completion rule all stand
  as ADR-0048 left them. The defect was never in them; it was in what the cut would accept. In particular
  the auto-advance to the next chunk on completion is untouched: `poll_playback` still advances on a clean
  exit and on nothing else, and a resumed player still reaches a clean exit when its *shorter* file ends.
- **Two comments that described a resume as "back to zero" are corrected** — `reset_read_aloud_clock`'s
  doc and `toggle_read_aloud`'s `Paused` arm. Both still drop the in-chunk estimate, which is right: the
  worker is the authority on where the audio restarts, and `Started` anchors the clock at the offset it
  actually cut to.
- **No new dependency.** The frame walk uses the bitrate and sample-rate tables the duration reader
  already carried. `cargo deny check` remains **not installed** on this host and is reported as
  `not-run`.
- A new audit guard pins the MPEG cut: the shared frame parser, the frame-containing rule, the
  ID3 base offset, the single decode site, both coefficient and samples-per-frame tables, and the two
  refused bitrate indices. It was proved non-vacuous by 19 mutation cases (`19/19`), each one destroying a
  distinct asserted fact.

## Not decided here

- **Requesting a cuttable `response_format` from the OpenAI-compatible provider.** Asking for `pcm` or
  `wav` would make the resume exact, with no frame-seam cost at all, and the host already supports both
  formats end to end. It is not done here because it changes a wire request to a third-party server on a
  promise — that the server honours `response_format` — that this host cannot verify, and because the
  frame cut is sufficient and needs no such promise. It is the obvious next step if the seam ever proves
  audible.
- **Seeking instead of cutting.** `AVAudioPlayer` via `objc2-av-foundation` can seek, which would remove
  the cut, the seam and the format limits at once. That is a second `unsafe` module and a new `objc2`
  family member, and it is not justified by one frame of fidelity.
- **Windows and Linux.** Their `PASTE_READS_RICH_TEXT`-style capability gap is unchanged; the cut is
  platform-neutral and benefits them the moment a cuttable artifact reaches them.
