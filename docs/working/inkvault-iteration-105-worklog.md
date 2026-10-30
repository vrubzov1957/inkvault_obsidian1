# Working document: iteration 105 — a keystroke stops scanning the note, and a table's keys belong to the cell

> Document status: closed · Completed: 2026-10-30
> This is the iteration's memory. It describes the working tree as it stood when the iteration
> closed, not the plan it started from; every state below has an artefact or a command behind it.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1 | Typing in a large note must not overload the CPU or lag the caret | Per-keystroke cost on the reader's own 748 KB / 7 491-line note measured before and after with a harness that drives the real editor adapter; the total drops by a multiple, not a few percent; every stage is named with its own number | done for the parser and the app-side copies (68.1 ms → 9.4 ms per keystroke); the remaining cost is one full projection per revision, named and measured as the next target (§4 H1, §7) | `crates/core/examples/bench_typing.rs`; `next_special`, `scan_inline`, `source_line_for_offset`, `line_span`, `source_snapshot`; ADR-0225 |
| 1b | The fix must be measured, not asserted, and the measurement tools may be extended | A harness exists in the tree, is reproducible from one command, and prints per-stage mean/median/p95/max | done | `cargo run -p inkvault-core --release --locked --example bench_typing -- <file> --keys N` |
| 2 | `Enter` in a table cell must move to the cell below, not shift columns | `Enter` selects the whole cell one row down in the same column, adding a row (with the header's column count) when there is none; `Tab`/`Shift+Tab` cycle right-then-down / left-then-up with the same wrap-and-add rule; `Shift+Enter` breaks the line inside the cell; `Up`/`Down` stay in the column; the delimiter row is never a destination | done | `ui/window/table_keys.rs` (16 tests), `ui/window/table_edit.rs`; ADR-0226 |
| 3 | Bonus: invert horizontal scrolling | A forward horizontal gesture moves the table left, on both the trackpad axis and the tilt wheel, with the existing dominance and edge rules unchanged | done | `table_wheel_claim` in `ui/window/table_layout.rs`, `a_forward_gesture_increases_the_scroll_position_on_both_axes` |

States: `not started` · `in progress` · `partial (remaining: …)` · `done` · `unclear (question: …)` ·
`not done (reason: …)`

## 2. Initial repository state

- Branch and commit at start: `main` at `7bb43d4` (iteration 104).
- Uncommitted changes at start (`git status`): none.
- The tree claimed iteration 104 in `Cargo.toml`; this iteration moved it to 105.
- Previous work verified: iteration 104's table column ceiling, About panel and LFS setup ladder exist;
  the reader's report of heavy CPU while typing in a large note was **not** covered by iteration 104's
  H6, which only instrumented the table arm.

## 3. Code map

| File / module | Responsibility | What changed | What was verified |
|---|---|---|---|
| `crates/core/examples/bench_typing.rs` | the measurement harness (new) | drives `EditorAdapter::insert` and times every stage the window pays per keystroke: rope edit, source copy, line lookup, projection, outline, plain projection, word/char stats, prose exclusions | the numbers in §8 |
| `crates/core/src/markdown/non_prose.rs` | which ranges the spell checker must ignore | `scan_inline` was quadratic twice over (a `fenced.iter().find` per byte, and every failed probe scanning to the end of the *document*); replaced by a forward-only fence cursor, a per-line bound and a `BacktickRuns` index; then a byte-class skip so only six opening bytes are probed at all | `non_prose` unit tests, `tests/spelling_properties.rs` (13), 54.5 ms → 1.45 ms |
| `crates/core/src/display_map/builder.rs` | the projection | `next_special` was twelve `str::find` scans of the rest of the line per call; now one byte pass. `project_inline` reserves its run vector. Phase tracing under `INKVAULT_PROJECTION_TRACE` (cached in a `OnceLock`, so a normal run pays one atomic load) | projection 12.07 ms → 5.92 ms |
| `crates/core/src/document/editor_adapter.rs` | the rope + cursor | `source_line_for_offset` (`line_of_offset`) and `line_span` (`offset_of_line`) added; `insert_markdown_newline`/`insert_markdown_separator` no longer copy the note to read one line | `cargo test -p inkvault-core` |
| `crates/app/src/ui/window/mod.rs` | the window | caret reveal and far-offscreen animation read the line through the rope instead of counting newlines in a copy of the note; `handle_table_key` is dispatched at the top of `on_key_down` | `cargo test --bin inkvault` |
| `crates/app/src/ui/window/spellcheck.rs` | the spell-check cache | inserted text read with `slice`, and the frame's projection shares one `Arc<str>` through `source_snapshot` | `cargo test --bin inkvault` |
| `crates/app/src/models/editor_view_state.rs` | revision-addressed caches | the character count is a byte pass over UTF-8 lead bytes instead of `chars().count()` | the existing cache tests |
| `crates/app/src/ui/window/table_keys.rs` | the table's key model (new) | geometry from the projection, `TableKey`, `TablePlan`, `neighbour_row` (skips the delimiter), `cell_caret_range` (pulls a padded cell's caret inside the row) | 16 unit tests |
| `crates/app/src/ui/window/table_edit.rs` | the imperative half | `handle_table_key`, `apply_table_plan`, `apply_table_plan_value` | `cargo test --bin inkvault table_keys` |
| `crates/app/src/ui/window/table_layout.rs` | table geometry and the wheel | `table_wheel_claim` computes `offset - delta_x` | `a_forward_gesture_increases_the_scroll_position_on_both_axes` and the updated iteration-33 tests |

## 4. Hypotheses and checks

| # | Hypothesis | Check | Outcome |
|---|---|---|---|
| H1 | The dominant per-keystroke cost is a full `build_display_map_with_source_mode` per revision | the harness times it in isolation | **confirmed**: 12.07 ms of 68.12 ms before, 5.92 ms of 9.45 ms after — it is now 63 % of what remains |
| H2 | `non_prose_ranges` is quadratic | read the scan: `fenced.iter().find` per byte, and probes that searched to the end of the document | **confirmed**: 54.54 ms per keystroke, more than the whole projection. Now 1.45 ms |
| H3 | `next_special` is quadratic | twelve `str::find` calls over the rest of the line, per run | **confirmed**: ~9.5 ms; now a byte pass, ~0 |
| H4 | The app copies the whole note to read one line, several times per keystroke | grep for `editor.source()` on the caret path | **confirmed** in the reveal, the far-offscreen animation, the separator/newline commands and the spell-check rebase. All now `line_of_offset`/`offset_of_line`/`slice` |
| H5 | The remaining projection cost is allocator traffic | `sample` of the harness: the top frames are `_xzm_free`, `_platform_memmove`, `_xzm_xzone_malloc_tiny` | **partly confirmed**. Reserving the run vector is worth ~4 %. The structural answer — reuse the previous projection — needs the blocks to be shareable, which they are not while every run owns a `String` (§7) |
| H6 | Typing in a table cell rebuilds the whole table | iteration 104's instrumented table arm | **not this iteration's problem**: the reader's report reproduces on a large note *without* a table in view. Recorded so the next iteration does not chase it again |
| H7 | A row with fewer cells than the header moves the caret sideways | build the geometry for `\| one \| two \|` + `\| c \|` | **confirmed a real trap**: the projection pads the missing cell with an empty range *one byte past the closing pipe*, so the caret could land outside the row and the next character wrote `\| c \|x`, ending the table. `cell_caret_range` pulls it inside |
| H8 | The delimiter row is reachable by `Enter`/`Up`/`Tab` | geometry walk over the four gestures | **confirmed**: `Enter` from the header landed in `---`, and `Shift+Tab` wrapped into it. `neighbour_row` skips it |

## 5. Work plan

1. Build the harness, then measure before touching anything. **Done** — the number is what decided
   the order of the fixes; the table hypothesis (H6) was wrong and would have cost the iteration.
2. Fix the two quadratic scans in the parser. **Done** — 68.1 ms → 14.2 ms on its own.
3. Remove the O(document) copies on the caret path. **Done.**
4. Design the table key model as a pure module, then wire it. **Done** — the pure half found two
   behavioural bugs (H7, H8) that the tests, not the reader, reported.
5. Invert the horizontal sign, justified against GPUI's own `List`. **Done.**
6. Close the iteration: ADRs, report, changelog, version, four gates. **Done.**

## 6. Decisions, risks, must-not-break

- **The painted surface stays the resolved surface.** The table keys read their geometry from the
  projection on screen, never from a re-parse. A second pipe splitter would be a second answer.
- **`<br>` is the line break inside a cell.** A literal `\n` ends the row and the table with it;
  `<br>` is what Obsidian writes for the same gesture.
- **The delimiter row is chrome, not a cell.** It is drawn as a rule, and its `---` glyphs are not
  content the reader typed as a cell.
- **A padded cell keeps the column.** The projection pads a short row; sliding the caret to the last
  real cell would be the "caret jumps to a neighbouring column" complaint the reader reported.
- **The scroll offset is a position, not a delta.** Both axes subtract. This is the same rule GPUI's
  own `List` follows (`scroll_top - delta.y`), so the table cannot disagree with the rest of the app.
- **Do not weaken the scan's answers to make it faster.** The byte-class skip only rejects bytes no
  probe accepts as a first byte; the equivalence is stated in the doc comment and pinned by the
  spelling property tests.

## 7. Open questions

- **How does the projection become incremental?** It is 5.9 ms of the remaining 9.45 ms, and it is
  O(document) per revision by construction. Reusing the previous map needs blocks that can be shared
  rather than deep-cloned, which means the run text stops being an owned `String`. That is a model
  change across the whole app (styling, hit-testing, the clipboard, the audit guards), so it is an
  iteration of its own, not a step inside this one. Measured evidence and the shape of the change are
  in the report's §7.
- **Should the word/character count leave the frame?** It is 1.27 ms per revision on a 748 KB note,
  computed in `render_status` because the status bar paints it. A debounced background computation
  would remove it from the frame and make the readout lag while typing.
- **What is the honest ceiling for "tens of thousands of lines"?** Measured, not extrapolated: a
  30 008-line corpus costs **39.86 ms** per keystroke and a 10 007-line 8-column table corpus
  **45.23 ms**, against 9.67 ms for the reader's 7 491-line note. The per-line cost is ~1.3 µs for
  prose and ~4.5 µs for tables, so the target is met at the note's size and missed at 30 000 lines
  until the projection stops being O(document). Stated in the report rather than claimed away.

## 8. Verification log

Harness: `cargo run -p inkvault-core --release --locked --example bench_typing -- <file> --keys 40`
on `/Users/user/Desktop/1212/годот-графика-клод-3-20261029.md` (748 137 bytes, 7 491 lines).

| Stage (µs per keystroke, median) | Before | After |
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

The after-column is one clean run of 30 keystrokes. Across five runs the medians were stable
(projection 5 817–6 061 µs, exclusions 1 426–1 464 µs, total 9.45–9.84 ms). Two runs taken while the
machine was low on free pages showed a single 26 ms projection outlier each; it did not reproduce with
the machine idle, and the p95 of every run stayed under 7.2 ms.

Projection phases after the fixes (`INKVAULT_PROJECTION_TRACE=1`):
`lines=210us fences=80us tables=1300us blocks=4500us metrics=1200us total=7300us`.

Two further corpora, generated in `/tmp/inkvault-corpus` (Cyrillic-heavy, varied Markdown, and an
8-column table worst case), median µs per keystroke:

| Stage | varied-30k (30 008 lines) | tables-10k (10 007 lines) |
|---|---|---|
| projection | 22 542 | 36 379 |
| plain projection (reference) | 2 865 | 851 |
| word/char stats | 5 348 | 2 764 |
| prose exclusions | 6 338 | 3 092 |
| **TOTAL** | **39 859 (39.86 ms)** | **45 230 (45.23 ms)** |

Projection trace on the table corpus: `tables=5000us blocks=24000us metrics=6600us` — 80 000 cells,
each building its own run vector and text. A table is 3.4× the per-line cost of prose.

Gates: `cargo fmt --all --check`, `clippy -D warnings`, `cargo test --workspace --locked`,
`scripts/source-audit.sh`, `scripts/i18n_catalog.py --check --coverage`,
`scripts/project_version.py --check` — results in the report's Verification section.

## 9. The reader's table follow-ups (second half of the iteration)

Three further reports arrived after the first half of the iteration was already measured. They are
one family: **a cell that is drawn as more than one thing was edited as if it were one thing.**

### 9.1 `<br>` was corrected into `<be>`

The reader's note contained `Коллизии по меше, слишком мало точек<be>` — the tag they had written
was `br` and the spelling engine had offered `be`. The cause is in
`crates/core/src/markdown/non_prose.rs`: the exclusion set covered code, links, autolinks and bare
URLs, and **an HTML tag was none of them**, so the two letters inside `<br>` were prose. The
correction landed, `<be>` stopped being a tag, and the line break it stood for disappeared.

The fix is `html_tag_span`: a tag is markup, not prose. The shape is GFM's inline HTML, loose on
purpose, and it refuses three look-alikes — an autolink (answered by its own probe first), an
e-mail autolink (the `@` fails the name test) and a comparison (`a < b` has no name after the `<`).

### 9.2 A delete removed one byte of the tag

With the tag drawn as a break, `Backspace` next to it removed one of its four bytes and left `<br`
on screen — three more presses to clear. Four source bytes were drawn as one glyph, and the key
treated them as four glyphs.

`table_keys::table_atomic_span` answers the span of a construct that is drawn as one thing: a
`VisualRun::Replacement` (the `<br>` tag) or a hidden escape plus the glyph it protects (the `\|`,
which the projection spells as a hidden backslash followed by a one-byte pipe run). The delete
removes the whole span in one guarded transaction; `Left` and `Right` step over it. The rule is
scoped to a **rendered table row** on purpose: a replacement run elsewhere in the projection must
not inherit a deletion rule it was not designed for.

### 9.3 The arrows and the mouse moved a cell where a line was meant

> "если длинная строка и перенесена и визуально вторая строка в ячейке - то нажатие вверх перескакивает
> не на первую строку как надо а на верхнюю ячейку сразу"

The cell is drawn as a stack of line boxes now, and each box registers **its own** pointer
rectangle. Two consequences, one mechanism:

- the pointer answers per line, so a click on the second line of a cell reaches it — before, every
  line of a cell registered the whole cell's rectangle, the first line's layout answered every click
  inside it, and the caret landed at the end of the line above;
- the arrows answer per line, geometrically: the caret's own point is moved half a line up (or one
  and a half down) and the painted box that contains the moved point answers. It is the same hit
  test the mouse uses, over the boxes prepaint already recorded, so the render path pays nothing.

A missing neighbour is not a refusal: a cell broken by `<br>` has lines of its own even on the
table's first row, so the visual step runs with the current cell as its only candidate.

### 9.4 The table's bottom edge

The reader's screenshot showed the column rules stopping one band short of the table's bottom
border. The "add row" band was a child of the **bordered row**, so the row's `border_b_1` was
drawn *under* the band while the cells' rules ended at its top. The band is now a sibling below the
row: the rules and the border meet, and the `+` reads as a control under the table. The band still
reserves its height, so nothing shifts when it appears.

### 9.5 What was measured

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
up   -> 247 -> 170 -> 93                  # and symmetrically back
```

The keystroke cost did not move: **9.72 ms** on the reader's 748 KB note after the change, against
9.67 ms before it; the table corpus is 45.40 ms against 45.23 ms, and the 30 008-line corpus is
38.40 ms against 39.86 ms — all inside the run-to-run noise.

### 9.6 The gates

`cargo fmt --all --check`, `clippy -D warnings` (workspace, all targets), `cargo test --workspace
--locked` (801 + 252 tests), `scripts/source-audit.sh` (PASS=1011 FAIL=0), `scripts/i18n_catalog.py
--check --coverage` (772 ids), `scripts/project_version.py --check` (0.1.0-105). Three new audit
guards, each proved non-vacuous with a mutation probe: the atomic rule (deleting the table-row
guard line fails it), the line box (deleting the `min_h` fails it), and the tag's colour (the
golden test pins it).
