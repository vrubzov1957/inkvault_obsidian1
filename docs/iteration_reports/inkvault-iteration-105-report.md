# InkVault iteration 105 report: a keystroke stops scanning the note, and a table's keys belong to the cell

**Project:** InkVault · **Date:** 2026-10-30 · **Working document:** `docs/working/inkvault-iteration-105-worklog.md`

## Status

**PARTIAL**

Both items are implemented and every gate that can run on this host is green: formatting, clippy with
`-D warnings`, the whole workspace test suite (801 app tests, 252 core tests and every integration
suite), the i18n catalog check (772 ids, all translated), the source audit (1 011 guards, 0 failures)
and the version drift check (`0.1.0-105`). The status is PARTIAL for two reasons, and neither is a
half-finished feature:

1. **The performance goal is met on the reader's note and not on the largest note they named.**
   Per keystroke on their 748 KB, 7 491-line note the cost is **68.12 ms → 9.67 ms** (7×), which is
   inside the 16.7 ms frame budget for the edit pipeline alone. But that pipeline is still
   O(document): a 30 008-line corpus measured **39.86 ms** per keystroke, and an 8-column
   table-heavy corpus measured **45.23 ms**. The remaining cost is named, measured and designed
   (§7), not asserted away — it needs a change to what a `VisualRun` owns, which is a model change
   across the whole application.
2. **The CPU ceiling was not measured as a percentage.** The harness measures the work per keystroke
   in microseconds, which is the honest unit for it; turning that into "the application uses ≤ 40 % of
   a core while typing" needs a live run of the GUI under a sampling profiler, and the numbers here
   are the input to that, not a substitute for it. Nothing in this iteration claims the percentage.

`cargo deny` was not run — it is absent from this host, as iterations 100–104 also reported.

**A second half of the iteration followed the reader's own testing of the table.** Four defects
arrived after the first half had been measured and reported, and all four had the same root:
**a construct that is drawn as more than one thing was edited as if it were one thing** — a `<br>`
tag was spelled as prose and "corrected" into `<be>`, a delete removed one byte of the tag, a click
could not reach the second line of a wrapped cell, and the arrows jumped a cell instead of a line.
Those are implemented, measured live through the debug bridge and recorded in
[the follow-up section](#the-readers-table-follow-ups) below. The status is unchanged: the
performance goal is still met on the reader's note and not on the largest one they named, and the
CPU ceiling is still not measured as a percentage.

## What was done

1. **The measurement came first, and it falsified the previous hypothesis** — **done** (item 1). The
   reader's report was heavy CPU and rising latency while typing in a large note, and iteration 104
   had hypothesised the table arm of the row builder. `crates/core/examples/bench_typing.rs` drives
   the real `EditorAdapter` and times every stage the window pays per keystroke. The table arm was not
   involved: the cost reproduces with no table in view. Two scans were quadratic, and the number said
   which to fix first.
2. **The spell checker's non-prose pass stopped being quadratic** — **done**. `scan_inline` asked "am
   I inside a fenced block" with a linear `fenced.iter().find` **at every byte**, and let every failed
   probe run to the end of the *document* rather than the end of the line: a stray `[` searched the
   whole note for `](`. It is now a forward-only fence cursor (the blocks are sorted and disjoint), a
   per-line bound, and an index of backtick runs built in one pass, so a matching run is a binary
   search. **54 541 µs → 1 464 µs** per keystroke.
3. **The inline parser stopped scanning each line twelve times** — **done**. `next_special` was
   `["![[", "[[", "![", "[", "==", "%%", "$", "**", "~~", "`", "*", "\\"].filter_map(find).min()`,
   called once per inline run. It is one byte pass that checks the second byte of the two-byte
   constructs, and reports nothing the twelve searches would not have reported. The whole projection
   went **12 068 µs → 6 052 µs**, and reserving the run vector is another ~4 %.
4. **The scan then skipped the bytes that cannot start anything** — **done**. Five `starts_with`
   probes and a fresh `&str` slice per byte was still 3.4 ms on that note. The probes accept exactly
   six opening bytes (`` ` ``, `[`, `!`, `<`, `h`, `w`), so one `matches!` per byte rejects the rest at
   about a byte per cycle; a skipped byte is never a UTF-8 continuation byte, so the offset stays a
   character boundary.
5. **The caret path no longer copies the note** — **done**. `EditorAdapter` gained
   `source_line_for_offset` (`Rope::line_of_offset`) and `line_span` (`Rope::offset_of_line`), both
   O(log n). The caret reveal, the far-offscreen animation, the thematic-break and list-continuation
   commands and the spell-check cache rebase each used to call `editor.source()` — a full copy of the
   note — to read one line or a two-byte lookahead. The frame's projection, the status bar and the
   spell-check dispatch now share one `Arc<str>` through `source_snapshot`.
6. **The projection's phase costs are a number, not a guess** — **done** (item 1b).
   `INKVAULT_PROJECTION_TRACE=1` prints `lines=… fences=… tables=… blocks=… metrics=… total=…` per
   build. The flag is read once into a `OnceLock`: a diagnostic that is off in every normal run must
   not cost an environment lookup on every keystroke.
7. **`Enter` in a table cell moves to the cell below** — **done** (item 2). The keys are Obsidian's
   and they are one family, resolved in a pure module against the projection on screen: `Enter`
   selects the whole cell one row down in the same column and adds a row (with the header's column
   count) when there is none; `Tab` cycles right then down, `Shift+Tab` left then up, both adding a
   row at the end they run off; `Shift+Enter` writes `<br>` inside the cell, because a pipe-table row
   *is* a line and a literal newline would end the table; `Up`/`Down` keep the column and the place
   inside the cell.
8. **Two behavioural traps the pure model found** — **done**. The delimiter row was reachable:
   `Enter` from the header landed in `| --- | --- |` and `Shift+Tab` wrapped into it, so the first
   character typed there turned the rule into a body row — `neighbour_row` now steps over it. And a
   row with fewer cells than the header is padded by the projection with an empty cell whose range
   sits one byte **past** the closing pipe, so the caret could land outside the row and the next
   character wrote `| c |x`, ending the table — `cell_caret_range` pulls it back inside while keeping
   the column, which is the reader's "caret jumps to a neighbouring column" complaint answered rather
   than moved elsewhere.
9. **Horizontal scrolling moves the table the way every other editor does** — **done** (bonus). The
   offset is a *position*, so a forward gesture subtracts: `clamp_table_scroll(offset - delta_x,
   overflow)`. That is the rule GPUI's own `List` follows (`scroll_top - delta.y`), so the table is no
   longer the only surface in the application that disagrees about which way is forward. Dominance
   between the axes, the tie-break and the edge behaviour are unchanged, and the guard that pinned the
   old sign was rewritten with the superseded rule quoted (ADR-0226).

## The reader's table follow-ups

The reader tested the table in their own note and reported four defects. All four have one root:
**a construct that is drawn as more than one thing was edited as if it were one thing.** The tag is
four bytes of source drawn as one glyph; the cell is a stack of lines drawn as one box; the band
under the row is drawn inside the row.

### `<br>` was corrected into `<be>`

> "мы жмем shift+enter - оно пытается добавить перенос строки и на долю секунды появляется новая
> строка, но затем строка в ячейке удаляется а добавляется `<be>` какое мы визуально видим"

The reader's note literally contained `Коллизии по меше, слишком мало точек<be>`. The tag they had
written was `br` and the **spelling engine had offered `be`** — the reader's own later diagnosis
("be (вместо br) ставит вероятно автозамена") was right, and it was worth finding the mechanism
rather than accepting the symptom.

The cause is in `crates/core/src/markdown/non_prose.rs`. The exclusion set covered code, links,
autolinks and bare URLs, and **an HTML tag was none of them**, so the two letters inside `<br>`
were prose; the correction landed, `<be>` stopped being a tag, and the line break it stood for
disappeared with it.

The fix is `html_tag_span`: a tag is markup, not prose. The shape is GFM's inline HTML, loose on
purpose — `<`, an optional `/`, an ASCII-letter name, then anything up to a same-line `>` — and it
refuses three look-alikes: an autolink (answered by its own probe first), an e-mail autolink (the
`@` fails the name test) and a comparison (`a < b` has no name after the `<`). It is wired into
`scan_inline` after `autolink_span` and before `bare_url_span`, so the probes keep their order and
none of them shadows another.

### A delete removed one byte of the tag

> "жмем удалить когда - то даже если `<be>` была невидимы - удаление не удаляет весь тег а удаляет
> его часть и в итоге становится видимимым `<be` - что нужно 3 нажатиями удалять"

Four source bytes were drawn as one glyph, and the key treated them as four glyphs.

`table_keys::table_atomic_span` answers the span of a construct that is drawn as one thing: a
`VisualRun::Replacement` (the `<br>` tag) or a hidden escape plus the glyph it protects (the `\|`,
which the projection spells as a hidden backslash followed by a one-byte pipe run). The delete
removes the whole span in **one guarded transaction with one undo entry**; `Left` and `Right` step
over it to its far edge. The rule is scoped to a **rendered table row** on purpose: a replacement
run elsewhere in the projection must not inherit a deletion rule it was not designed for.

### The arrows and the mouse moved a cell where a line was meant

> "если длинная строка и перенесена и визуально вторая строка в ячейке - то нажатие вверх
> перескакивает не на первую строку как надо а на верхнюю ячейку сразу"
>
> "созданные переносы через эту строку shift+enter то мышкой не можем кликнуть на ту строку чтобы
> поставить каретку, только получается добраться через стрелки"

The cell is drawn as a stack of line boxes now, and each box registers **its own** pointer
rectangle. Two consequences, one mechanism:

- the pointer answers per line, so a click on the second line of a cell reaches it — before, every
  line of a cell registered the whole cell's rectangle, the first line's layout answered every click
  inside it, and the caret landed at the end of the line above;
- the arrows answer per line, geometrically: the caret's own point is moved half a line up (or one
  and a half down) and the painted box that contains the moved point answers. It is the same hit
  test the mouse uses, over the boxes prepaint already recorded, so the render path pays nothing.

Two further causes were found live and fixed: the geometric step used to **refuse** when the
neighbour cell did not exist (the table's first and last rows), and an empty line's
`caret_position_for_index` returns `None`, which the fallback now answers from the layout's
bounds. A missing neighbour is not a refusal: a cell broken by `<br>` has lines of its own even on
the table's first row, so the visual step runs with the current cell as its only candidate.

### The table's bottom edge

> "нижняя линия в таблице имеет лишний отступ, что центральные разделители колонок даже не могут
> дотянуться до нижней линии и некрасивый промежуток видим"

The reader's screenshot showed the column rules stopping one band short of the table's bottom
border. The "add row" band was a child of the **bordered row**, so the row's `border_b_1` was drawn
*under* the band while the cells' rules ended at its top. The band is now a sibling below the row:
the rules and the border meet, and the `+` reads as a control under the table. The band still
reserves its height, so nothing shifts when it appears — which is what the reader asked for.

### What was measured

| Gesture | Before | After |
|---|---|---|
| `Shift+Enter` in a cell | a break that the engine corrected into `<be>` | a break, and the tag is not prose |
| `Backspace` after a tag | one byte (`<br` visible), 3 more presses | the whole tag, one press, one undo entry |
| `Left` after a tag | into the tag | over the tag |
| `Down` in a cell that wrapped | the cell above | one visual line, the same cell |
| `Up` from a cell's second line | the cell above | the line above, the same cell |
| a click on a cell's second line | the end of the first line | the second line |

Live, through the debug bridge (`--debug-bridge`, `tools/ux-probe/ux_probe.py`), on a fixture with
one `<br>` cell and one long wrapping cell:

```
down -> 26      # the first line of the `<br>` cell
down -> 33      # the second line of the same cell, after the tag
down -> 45      # the next row
up   -> 33      # back into the second line of the same cell
up   -> 26      # back to its first line
```

and on a single-column cell of 60 words that wraps into six lines:

```
down -> 16 -> 93 -> 170 -> 247 -> 324      # one visual line per press, inside the cell
up   -> 247 -> 170 -> 93                     # and symmetrically back
```

The keystroke cost did not move: **9.72 ms** on the reader's 748 KB note after the change, against
9.67 ms before it; the table corpus is 45.40 ms against 45.23 ms, and the 30 008-line corpus is
38.40 ms against 39.86 ms — all inside the run-to-run noise.

## Changed and new files

| File | Change |
|---|---|
| `crates/core/examples/bench_typing.rs` | **new** — the per-keystroke harness: rope edit, source copy, line lookup, projection, outline, plain projection, word/char stats, prose exclusions; mean/median/p95/max and a total |
| `crates/core/src/markdown/non_prose.rs` | `scan_inline` rewritten (fence cursor, per-line bound, `BacktickRuns` index, byte-class skip); `may_start_inline`; **`html_tag_span`** — an HTML tag is markup, not prose |
| `crates/core/src/display_map/builder.rs` | `next_special` one byte pass; `project_inline` reserves its run vector; `projection_trace_enabled` behind a `OnceLock`; **`table_source_marker`** — a `<br>` tag is drawn in the code colour when the table is revealed as source |
| `crates/core/src/document/editor_adapter.rs` | `source_line_for_offset`, `line_span`; the separator and list-continuation commands read a line span instead of the note |
| `crates/app/src/ui/window/table_keys.rs` | **new** — `TableGeometry`, `TableKey`, `TablePlan`, `table_geometry_at`, `table_key_plan`, `neighbour_row`, `cell_caret_range`, `table_atomic_span`, `TABLE_CELL_LINE_BREAK`; 19 tests |
| `crates/app/src/ui/window/table_edit.rs` | `handle_table_key`, `apply_table_plan`, `apply_table_plan_value`; **`table_atomic_delete`**, **`table_atomic_step`**, and `table_vertical_target` rewritten as a geometric hit test over the painted line boxes |
| `crates/app/src/ui/window/editor_render.rs` | each line of a cell is **its own box** with its own pointer rectangle; the segment's source start lands **after** the tag; the add-row band is a **sibling below** the bordered row |
| `crates/app/src/ui/window/mod.rs` | the table dispatch at the top of `on_key_down`; the caret reveal and the far-offscreen animation use the rope; the **atomic delete/step hook** runs after the table keys and before the generic grapheme-wise arms |
| `crates/app/src/ui/window/spellcheck.rs` | `slice` instead of `source()`; one shared `Arc<str>` snapshot |
| `crates/app/src/ui/window/table_layout.rs` | `table_wheel_claim` subtracts on the horizontal axis; the sign decision is documented |
| `crates/app/src/ui/window/iteration33_table_layout_tests.rs` | the wheel tests follow the inverted sign, plus `a_forward_gesture_increases_the_scroll_position_on_both_axes` |
| `crates/app/src/models/editor_view_state.rs` | the character count is a UTF-8 lead-byte pass |
| `crates/core/tests/display_map_golden.rs` | the `<br>` tag is the literal text when the table is revealed as source, **and it is drawn in the code colour** |
| `docs/adr/0225-…`, `docs/adr/0226-…` | **new** — the two decisions |
| `docs/adr/0227-…`, `docs/adr/0228-…`, `docs/adr/0229-…` | **new** — a collapsed construct is one unit; a table cell is a stack of lines; the add-row band lives below the border |
| `scripts/source-audit.sh` | three new guards (the atomic rule, the line box, the bundled records) and the iteration-63 table guard rewritten for the new shapes; PASS 1 008 → 1 011 |
| `CHANGELOG.md`, `Cargo.toml` | iteration 105 and `0.1.0-105` |

## Key decisions

- **A scan whose answer is "where is the next X" is one pass with a cursor, never a search per
  candidate position.** Both quadratic shapes in this iteration were searches inside loops.
- **Every stage on the keystroke path is named with a number.** The harness is a
  `cargo run --example`; it needs no GUI and takes a file or a directory.
- **The table's keys read the projection on screen, never a re-parse.** A second pipe splitter would
  be a second answer to what a cell is.
- **`<br>` is the line break inside a cell.** A literal `\n` ends the row and the table with it.
- **The delimiter row is chrome, and a padded cell keeps its column.**
- **The scroll offset is a position, so both axes subtract.** Same rule as GPUI's `List`.
- **The remaining cost is named, not claimed away.** §7 states what the projection costs per line and
  what has to change for it to stop being O(document).
- **A tag is markup, not prose.** The spell checker reads prose; a tag is not prose. Excluding it
  stops "correcting" `<br>` into `<be>` — and an exclusion that is *missing* is a silent data
  corruption, not a cosmetic difference (ADR-0227).
- **A collapsed construct is one unit for every gesture.** The projection already decides that four
  bytes are one glyph; the keyboard must not disagree with the projection, or the delete removes a
  quarter of what the reader sees. Deletion, stepping and selection all use the same span, and the
  rule is scoped to the construct's own surface (a rendered table row) (ADR-0227).
- **A cell is a stack of lines, and the pointer and the arrows must answer about the same thing.**
  One hit test, over the boxes the frame already recorded, serves both — and it costs nothing in
  the render path, because the boxes exist for the pointer anyway (ADR-0228).
- **The band under the row is a sibling of the row, not its child.** A border belongs to the thing
  it bounds; a control that hangs under it must not be inside it (ADR-0229).

## Verification

| Gate | Command | Result |
|---|---|---|
| Formatting | `cargo fmt --all --check` | clean |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean (one `collapsible_match` found and fixed by folding the two-byte constructs into guarded arms) |
| Tests | `cargo test --workspace --locked` | 801 app + 252 core + every integration suite, 0 failures |
| Source audit | `scripts/source-audit.sh` | PASS=1011 FAIL=0 |
| i18n | `scripts/i18n_catalog.py --check --coverage` | 772 ids, every catalog complete |
| Version | `scripts/project_version.py --check` | `0.1.0-105` |
| Benchmark | `cargo run -p inkvault-core --release --locked --example bench_typing -- <note> --keys 30` | see below |
| Live bridge | `--debug-bridge <port>` + `tools/ux-probe/ux_probe.py` | the tag's insert, delete and step, and the per-line arrows, observed as caret offsets |

Per keystroke on `/Users/user/Desktop/1212/годот-графика-клод-3-20261029.md` (748 137 bytes,
7 491 lines), median µs:

| Stage | Before | After |
|---|---|---|
| edit (rope) | 10 | 9 |
| source copy | 38 | 32 |
| line lookup | 0 | 0 |
| projection | 12 068 | 6 052 |
| outline | 276 | 280 |
| plain projection (reference) | 502 | 520 |
| word/char stats | 1 253 | 1 260 |
| prose exclusions | 54 541 | 1 464 |
| **TOTAL (mean)** | **68 124 (68.12 ms)** | **9 835 (9.84 ms)** |

Across five runs the medians were stable (projection 5 765–6 061 µs, exclusions 1 426–1 464 µs, total
9.45–9.84 ms). Two runs taken while the machine was low on free pages showed one 26 ms projection
outlier each; it did not reproduce with the machine idle, and every run's p95 stayed under 7.2 ms. The
outlier is reported rather than dropped because a 26 ms hitch would be visible.

### The corpora the reader asked for

Two synthetic corpora were generated to check that the per-line cost holds on text that is not this
one note. Both are Cyrillic-heavy, because a byte-oriented scan that is fast on ASCII can be slow on
two-byte characters:

| Corpus | Bytes | Lines | What it is |
|---|---|---|---|
| `varied-30k.md` | 3 498 710 | 30 008 | headings, prose with `**bold**`/`*italic*`/wikilinks, Rust fences, 3-column tables, numbered lists, inline links and bare URLs |
| `tables-10k.md` | 2 139 181 | 10 007 | 8-column tables with a delimiter row every 20 rows — the worst case for the table path |

Per keystroke, median µs:

| Stage | note (7 491 lines) | varied-30k (30 008) | tables-10k (10 007) |
|---|---|---|---|
| edit (rope) | 9 | 21 | 26 |
| source copy | 34 | 756 | 130 |
| projection | 5 982 | 22 542 | 36 379 |
| outline | 276 | 1 736 | 428 |
| plain projection (reference) | 531 | 2 865 | 851 |
| word/char stats | 1 257 | 5 348 | 2 764 |
| prose exclusions | 1 441 | 6 338 | 3 092 |
| **TOTAL** | **9 666 (9.67 ms)** | **39 859 (39.86 ms)** | **45 230 (45.23 ms)** |

Three things follow, and they are the reason this report is PARTIAL:

1. **The per-line cost is ~1.3 µs for prose** (9.67 ms / 7 491 lines and 39.86 ms / 30 008 lines agree
   to within 3 %), so the 30 000-line case is **39.9 ms per keystroke** — 2.4× the frame budget. The
   reader's target is not met on that size yet.
2. **A table is 3.4× more expensive per line** (45.23 ms / 10 007 lines = 4.5 µs). The projection
   phase on that corpus is 36.4 ms, and its trace is `tables=5000us blocks=24000us metrics=6600us`:
   80 000 cells, each of which builds its own run vector and its own text. This is the same
   structural cost as prose, paid per cell instead of per line.
3. **The Markdown inline parse is what the projection costs, not the line walking**: the same 30 008
   lines through `build_plain_display_map` (no inline parsing) are 2.87 ms, 7.9× cheaper.

Projection phases after the fixes (`INKVAULT_PROJECTION_TRACE=1`):
`lines=210us fences=80us tables=1300us blocks=4500us metrics=1200us total=7300us`.

## Not done and limitations

1. **The projection is still O(document) per revision** — 5.98 ms of the 9.67 ms on the reader's note,
   ~1.3 µs per prose line and ~4.5 µs per table line. A 30 008-line note is 39.86 ms per keystroke and
   an 8-column table corpus is 45.23 ms, both over the frame budget. §7 states what has to change.
2. **The CPU percentage was not measured.** The harness reports microseconds of work per keystroke; a
   percentage needs a live GUI run under a sampler, and the reader's ceiling (≤ 30–40 % of the
   application's own CPU) is not verified here.
3. **The word/character count still runs in the frame** — 1.26 ms per revision on the reader's note
   and 5.35 ms on the 30 000-line corpus, computed in `render_status` because the status bar paints
   it. A debounced background computation would remove it and make the readout lag while typing; that
   trade is the next iteration's to make.
4. **`cargo deny` not run** — absent from this host.
5. **The corpora are not in the repository.** They are generated in `/tmp` by a throwaway script and
   are not fixtures, so the numbers above are reproducible only by regenerating them. A committed
   generator with a fixed seed would make them a regression test rather than a measurement.
6. **The mouse fix was argued, not observed.** The debug bridge answers `state`, `type` and `key`,
   but its `click` command refuses — "clicks are delivered by the driver" — and `screencapture`
   fails in this session ("could not create image from display"), so no pixel-level verification was
   possible. The keyboard half (the tag's insert, the atomic delete, the arrow steps) **was** observed
   live as caret offsets; the pointer half is argued from the geometry — each line registers its own
   rectangle, and the click path uses the same hit test as the arrows — and it should be confirmed by
   hand in the running application.

## §7 The remaining cost, and what has to change

The projection is 5.98 ms for 7 491 lines, 22.5 ms for 30 008 and 36.4 ms for a 10 007-line
table-heavy corpus. It is O(document) because every keystroke rebuilds every block, and the blocks
cannot be reused from the previous map:

- **`VisualRun::Text` owns a `String`.** Cloning the previous map's block vector to splice in a
  re-projected range deep-clones every run's text — 7 491 lines, ~2–4 runs each, and 80 000 cells on
  the table corpus — which costs more than the projection it is trying to avoid. Reuse needs the run
  text to be shared, i.e. `Arc<str>` or a range into a retained `Arc<str>` of the source. That is a
  model change: the renderer, the hit-test, the clipboard, the selection math and a large number of
  audit guards read those strings.
- **`attach_table_column_metrics` walks every block twice** (1.2 ms on the reader's note, 6.6 ms on
  the table corpus) to group rows by table and resolve each column's min-content and max-content
  candidate. An incremental build would need the per-table accumulators to survive a revision, keyed
  by the table's identity rather than its index.
- **Table group ids are assigned by a counter that walks the document**, so inserting a table shifts
  every later group id and invalidates the attached `Arc<MarkdownTableColumns>`.

A measured negative result is worth recording too: a single-run fast path in `project_inline` (return
one exactly-sized run when `next_special` finds nothing) was **not** kept. Best-of-five medians put it
at −2 % on the reader's note, −3.4 % on the table corpus and **+7 %** on the markup-dense corpus,
which is inside the noise and the wrong shape for a claim; the branch was removed rather than
defended.

The shape of the change that would work: keep the previous `DisplayMap` and the previous `Arc<str>`
source in the editor cache, compute the common prefix and suffix of the two sources (a `memcmp`, tens
of microseconds on this note), re-project only the lines between them plus the two lines whose reveal
state changed, shift the offsets of the tail, and re-run the column metrics only for the tables that
changed. It needs the shared-text model first, which is why it is not in this iteration.

## Notes for the next iteration

1. **Build the 30 000-line corpus first**, then run `bench_typing` on it. The per-line cost is the
   number that decides whether the incremental work is enough or whether the parse itself has to
   change.
2. **The shared-text model is the prerequisite.** `Arc<str>` per run, or a `(source: Arc<str>, range)`
   pair, measured against the deep-clone it replaces.
3. **Move the word/character count off the frame**, or make it incremental from the edit delta.
4. **Measure the CPU percentage** with the GUI running under `sample` while a script types through the
   debug bridge; the harness gives the per-keystroke work, and the percentage is that work divided by
   the wall clock the event loop actually spends.
5. **Confirm the pointer half by hand.** The per-line click was argued from the geometry and could
   not be delivered through the bridge. If the driver ever grows a click, the probe should assert
   the caret offset after a click on a cell's second line — the same assertion the arrow keys make
   today.
