# ADR-0225: A keystroke in a large note costs the parse, not a document scan — and the number is measured

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 105, item 1, with the reader's extension of the goal to 60 fps and a CPU ceiling
- Amends: ADR-0222 (iteration 104's table-arm instrumentation), which measured the wrong stage for
  this report — the cost reproduces on a large note with no table in view

## Context

The reader reported that editing a large note made the process busy and the caret lag, and named a
748 KB, 7 491-line note. Iteration 104's hypothesis was that the *table* arm of the row builder was
the cost, and it instrumented that arm. The report reproduces with no table on screen, so the
hypothesis was wrong, and the iteration started by building a measurement rather than by trusting it.

`crates/core/examples/bench_typing.rs` drives the real `EditorAdapter` — `insert` per key, then every
stage the window pays per keystroke — and prints mean/median/p95/max per stage. Before any change, on
that note:

```
edit (rope)            12us
source copy            43us
line lookup             0us
projection          12068us
outline               271us
word/char stats      1289us
prose exclusions    54441us
TOTAL               68124us
```

Two facts came out of the number, and neither was the hypothesis:

1. **`non_prose_ranges` cost more than the whole projection** (54.5 ms). It was quadratic twice over:
   *inside a fenced block* was asked with `fenced.iter().find(..)` at every byte, and every failed
   probe — a stray `[` looking for `](`, a stray `` ` `` looking for its closing run — searched to the
   **end of the document** rather than the end of the line.
2. **`next_special` was twelve `str::find` scans** of the rest of the line per call, and it is called
   once per inline run, so a line was scanned twelve times per run it emitted.

The reader's goal, in their words: instant even on tens of thousands of lines, key-to-screen fast
enough for **60 fps** (every stage inside 16.7 ms), and the application's own CPU **≤ 30–40 %** at the
busiest moments. They also asked that the measurement tools be extended where they did not measure
the right thing, which is what the harness above is.

## Decision

**A scan whose answer is "where is the next X" is written as one pass with a cursor, never as a
search per candidate position; and every stage on the keystroke path is named with a number.**

Concretely:

1. `non_prose::scan_inline` walks the text once. The fenced blocks are sorted and disjoint, so a
   cursor that only moves forward answers "am I inside a block" in constant amortized time. Every
   construct it looks for is single-line by its own grammar, so each probe is bounded by the end of
   the line it starts on. Backtick pairs are matched through an index of runs built in one pass, which
   turns "scan forward for a matching run" into a binary search.
2. The scan then skips every byte that cannot begin any construct. Five `starts_with` probes and a
   fresh `&str` slice per byte was still 3.4 ms; the probes accept exactly six opening bytes
   (`` ` ``, `[`, `!`, `<`, `h`, `w`), so one `matches!` per byte rejects the rest at about a byte per
   cycle. A skipped byte is never a UTF-8 continuation byte, so the offset stays a character boundary.
3. `next_special` is one byte pass returning the first offset at which any construct could begin,
   checking the second byte of the two-byte constructs (`![[`, `==`, `%%`, `~~`). It reports nothing
   the twelve searches would not have reported.
4. **The caret path never copies the note.** `EditorAdapter` gained `source_line_for_offset`
   (`Rope::line_of_offset`) and `line_span` (`Rope::offset_of_line`), both O(log n); the caret reveal,
   the far-offscreen animation, the separator and newline commands and the spell-check rebase use them
   or `slice` instead of `editor.source()`. The frame's projection, the status bar and the spell-check
   dispatch share one `Arc<str>` through `source_snapshot`.
5. The word/character count iterates UTF-8 lead bytes instead of `chars().count()`.

The phase breakdown is available at run time with `INKVAULT_PROJECTION_TRACE=1`; the flag is read once
into a `OnceLock`, because a diagnostic that is off in every normal run must not cost an environment
lookup on every keystroke.

## Consequences

- Per keystroke on the reader's note: **68.12 ms → 9.45 ms**, a 7.2× improvement, with the projection
  now the largest single stage (5.92 ms of the 9.45 ms).
- The equivalence of the faster scans is not asserted: `tests/spelling_properties.rs` (13 properties,
  including `no_change_crosses_a_non_prose_range`) and the `non_prose` unit tests pin the same answers
  the unbounded form gave.
- **The remaining cost is structural and is named rather than claimed away.** The projection is
  O(document) per revision: 5.92 ms for 7 491 lines, i.e. ~1.26 µs/line, so a 30 000-line note is
  ~38 ms per keystroke. Making it incremental needs the previous map's blocks to be *shareable*, and
  they are not while every `VisualRun::Text` owns a `String`; that is a model change across styling,
  hit-testing, the clipboard and the audit guards, and belongs to its own iteration.
- The harness is the standing answer to "is this faster". It is a `cargo run --example`, needs no GUI,
  and takes a file or a directory.

## Alternatives rejected

- **Trust the previous hypothesis and instrument the table arm further.** The measurement falsified it
  in one run; the table arm was not involved.
- **Debounce the projection, or rebuild it on a background thread.** The map is what the caret, the
  selection and the hit-test are addressed in. A stale map is exactly the "the frame is one turn
  stale" failure this project has already been bitten by; correctness of the caret comes first.
- **Cache the exclusion ranges for the whole document and reuse them across revisions.** They are the
  input to the spell checker's decision about a 256-byte window; reusing a range list built from other
  text would make the checker answer about a document that no longer exists.
