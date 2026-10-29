# InkVault iteration 103 report: the caret finds its cell, the anchor finds its heading, and a formula fits the line

**Project:** InkVault · **Date:** 2026-10-30 · **Working document:** `docs/working/inkvault-iteration-103-worklog.md`

## Status

**PARTIAL**

All six items are done and every gate that can run on this host is green. The status is PARTIAL for
the same two reasons iterations 100 and 101 were: official-client interoperability (handbook §1.3,
§15.2) was not run, and `cargo-deny` is not installed here. Nothing in this iteration is
half-finished.

Two rounds of the reader's review landed **inside** this iteration, and both are folded into what is
described below rather than left as follow-ups. The first rejected the placement of the version
number (ADR-0221 supersedes ADR-0219). The second reported five defects in the shipped build — a
panic when the caret entered a table cell, the LaTeX still visible under its own picture, a blank
field where a formula could not be drawn, no formula at all inside a table cell, and a display
formula that changed its row's height outside reading mode. Each is fixed here, with the mechanism
named and a test or a guard holding it.

One limitation is stated honestly rather than hidden: this host cannot drive the gpui window, so the
visual half of items 1a–1d and 6 — where the caret is painted, where the `+` controls sit, how a
typeset formula looks inside a sentence, in a table cell and in a display row — was verified by
reading the code, by the geometry that is pinned in unit tests, by a headless probe of the typesetting
worker, and by audit guards. Not by a screenshot. Every claim below names the test or the guard that
holds it.

## What was done

1. **A cell added by `+` accepts the caret and edits** — **done** (item 1a). An empty cell has a
   zero-length visible range, so no verbatim run contains the caret's visible byte and
   `visible_byte_to_source` answered with the end of the run *before* the cell — the hidden chrome
   ahead of it, which belongs to the previous cell. `hit_test::cell_visible_byte_to_source` clamps
   the row-wide answer into the cell's own source span, `editor_pointer` applies the same clamp to a
   click, and `PreparedBlock` now lets the owning **cell** claim the caret when no run does
   (`caret_byte = Some(cell.visible.start + local)`). Evidence:
   `a_click_inside_a_table_cell_names_a_byte_inside_that_cell` (core),
   `a_click_in_an_empty_table_cell_puts_the_caret_inside_it` (app),
   `a_caret_in_a_table_cell_lands_in_that_cell` (both empty-cell shapes plus a non-empty one);
   ADR-0217.
2. **The caret is visible in a table cell** — **done** (item 1b). A table row has no layout of its
   own — it is one layout per cell — so the caret cannot come from `text_layout` the way every other
   row paints it. The cell that owns the caret's **source** byte paints it, from its own layout; a
   cell with no glyphs has no position to name, so the caret falls back to the cell's content origin,
   which is exactly where a caret in an empty cell belongs. Evidence: the caret canvas in the table
   arm of `editor_render`, `PreparedBlock::caret_source`; ADR-0217.
3. **The `+` is not drawn inside a cell** — **done** (item 1c). The table is laid out
   `TABLE_ADD_COLUMN_GUTTER` (16 px) narrower than the readable column and the add-column control is
   a **sibling** of the table's border box, drawn in that gutter. `table_border_box_width` is the
   one function that decides the width, and `a_table_spends_its_gutter_outside_the_border_box` pins
   it. The control reveals on the **row's** hover, so a ten-row table does not light ten pluses.
4. **The side and bottom areas look clickable** — **done** (item 1d). The column control is a chip
   with a background, and the last row gains an in-flow `TABLE_ADD_ROW_BAND` (12 px) below its bottom
   edge carrying a `+` chip. In flow, not an overlay: the virtualised list's height arithmetic is
   captured at prepaint, so a row that paints outside its own box desynchronises the scrollbar. This
   is also how Obsidian does it — a hover-revealed gutter control beside the table, and a row strip
   under it.
5. **`[text](#heading)` jumps to its heading** — **done** (item 2). `#fragment` was neither a note
   nor a URL, so the click fell through every branch. `links::anchor_link_at` recognises it (Markdown
   destination and `[[#heading]]`), `heading_anchor` reproduces GitHub/Obsidian's slug,
   `heading_offset_for_anchor` finds the first ATX heading whose slug — or whose whitespace-collapsed
   text — matches, and `open_link_at` asks the anchor rule **first**, then the note rule, then the
   URL rule. The jump uses `activate_outline_heading`, the same call the outline panel makes, so a
   heading reached by a link and one reached from the outline are the same destination. A fragment
   that names no heading says so instead of moving the caret somewhere plausible. Evidence:
   `the_readers_anchor_link_finds_its_heading` (the reader's exact pair),
   `an_anchor_is_found_encoded_and_as_a_wikilink`,
   `a_heading_anchor_ignores_tags_fences_and_underlines`; ADR-0218.
6. **The version and the iteration are configuration, and every path reads them** — **done**
   (item 3). `Cargo.toml` holds the only two numbers in the repository:
   `[workspace.package] version` (Cargo's own key, which every crate inherits) and
   `[workspace.metadata.inkvault] iteration`. `crates/app/build.rs` parses the iteration, joins it
   with `CARGO_PKG_VERSION` and hands the binary **one** string as `INKVAULT_VERSION`;
   `crates/app/src/version.rs` re-exports it and spells nothing. `scripts/project_version.py` answers
   the same string to every packaging path — `packager_config.py --print-version`,
   `package_portable.py`, and the Justfile's `version` / `version-check` recipes and `dev` banner — so
   the status bar, the `.dmg` name and the artifact stamp cannot disagree. Only a **positive**
   iteration names a build: `0`, a negative value and an absent key are all a release, and the join is
   guarded by `> 0` in the one place that performs it, so no consumer can see a trailing `-`. The
   reader rejected the first design (a `u32` constant in Rust, which the packaging scripts could not
   read); ADR-0221 supersedes ADR-0219 and quotes the clause it replaces. Evidence:
   `the_version_is_the_manifest_release_and_iteration_joined`,
   `the_iteration_suffix_appears_only_for_a_positive_iteration`,
   `the_packager_manifest_agrees_with_the_workspace_release`, and `just version` →
   `0.1.0-103`.
7. **The two reported strings are translated** — **done** (item 4). The unlock failure and
   `Created {name}` are in the catalog, and the encrypted-vault error sentences are built from the
   catalog rather than assembled in English. `scripts/i18n_catalog.py --check` → `ok: 755 message
   ids`; `--coverage` → every id has an English and a Russian translation.
8. **A formula inside a sentence is typeset in place** — **done** (item 5). `prepare` records every
   `Math` run as a span (LaTeX, visible range, source range) and excludes a row that is one *block*
   formula, so the two picture paths cannot claim the same row. `ui/window/inline_math.rs` owns the
   rest: the fit rule (capped at one **line height** and at the width of the source text, never
   enlarged), the reveal rule (the caret within the markers turns the picture off), the cover that
   hides the source under the picture, and one canvas per row that paints every formula. The picture
   comes from the existing inline-image worker with `display: false`, so nothing is typeset on the
   paint path and a finished raster splices exactly the row that was waiting. A row that carries a
   formula skips the shaped-line fast path, which has no per-run geometry to paint over.
   **A table cell draws its own formulas**: the row has no layout to borrow, so each cell builds an
   overlay from its own layout and byte offset and the cell clips it. **The picture is centred in its
   span**, because a typeset formula is usually narrower than its LaTeX and the difference has to be
   split rather than all left on one side. **A formula that cannot be typeset shows its source** —
   a refused construct, a missing glyph and a raster with no ink at all are all the same answer.
   Evidence: `a_formula_inside_a_sentence_names_its_own_span` (the reader's own sentence, two
   spans), `a_row_that_is_one_formula_is_not_also_an_inline_span`, `a_narrower_picture_is_centred_in_its_span`,
   `a_formula_that_typesets_to_nothing_is_a_failure_not_a_picture`, and eight tests in
   `inline_math::tests`; ADR-0220.
9. **A display formula keeps the document's rhythm** — **done** (item 5, reader's follow-up). A
   `$$…$$` row is one text line tall outside reading mode, with the picture shrunk to fit and centred
   in the band; in reading mode the row takes the picture's own height, capped at
   `FORMULA_READING_HEIGHT_LINES` (4) lines of the reading size. `formula_band_px` is the one rule;
   the scale is `min(column width, band, raster scale)`, so nothing is ever enlarged and nothing can
   grow a row outside reading mode.

## Defects the reader found in the shipped build

Five, all reproduced from the reader's report and all fixed here. Each names the mechanism, because
in four of the five the mechanism is the interesting part.

1. **Clicking a table cell panicked the window.** `called Option::unwrap() on a None value` at
   `gpui-0.2.2/src/elements/text.rs:589`, from `EditorTextLayout::len` in the table arm. The caret's
   byte index was clamped with `caret_layout.len()` **while the element was being built**, and
   `TextLayout::len` unwraps a shaped inner that does not exist until the cell's own text element has
   been prepainted. The clamp moved inside the paint closure, where `bounds` and `line_height` were
   already being read for the same reason. Pinned by the guard *a table row has no layout of its own
   so the cell owns the caret*, which asserts that `caret_layout.len()` appears exactly once in the
   file and inside the paint closure.
2. **The LaTeX stayed visible under its own picture.** The first version made the source glyphs
   transparent with `HighlightStyle::color = Some(transparent_black())`, which is a **no-op**:
   `TextStyle::highlight` folds a run's colour in with `Hsla::blend`, and `blend` answers the original
   whenever the incoming alpha is zero. `fade_out` would have worked, but it has the phase problem
   below.
3. **A formula that could not be drawn left an empty field.** This is the same bug as (2) seen from
   the other side: hiding was decided in the **run set**, built before the layout has any geometry,
   while drawing was decided in a **paint closure**, which knows the geometry. A span that soft-wrapped
   across two rows was therefore hidden and refused — blank. The reader hit it with
   `$v_{\text{вверх}}$` in a long wrapped sentence, and in a narrow table cell the same refusal meant
   the cell never typeset at all. The fix removes the phase split entirely: the cover is a quad
   painted in the same loop as the picture, **after** the same geometry test, so whatever the overlay
   refuses keeps its glyphs. `color: transparent`, `fade_out` and `inline_math_highlights` are all
   gone. The refusal itself is gone too: a wrapped span is **drawn**, in the widest row of its own
   footprint, scaled to that row's width and to one line height, with one cover quad per row so no
   text beside the formula is painted over. Pinned by the guard *an inline formula is painted over
   its own span and never moves the text*: the cover must appear before the picture, a wrapped span
   must pick the widest row, and neither `inline_math_highlights` nor `fade_out = Some(1.0)` may come
   back.
4. **A formula inside a table cell was never typeset.** The table arm draws each cell from its own
   `StyledText` slice and never built an overlay, so the cell kept its LaTeX while the prose around it
   showed pictures. Each cell now builds an overlay from its own layout and byte offset, added after
   the cell's text and before the pointer-capture canvas; the cell is `overflow_hidden`, so a picture
   cannot spill into its neighbour.
5. **A display formula changed its row's height outside reading mode.** The block-formula row used
   `image_ceiling_px`, which is the **image** ceiling (many lines), so a 40 px raster made a `$$…$$`
   row taller than a text line while the reader was writing. `formula_band_px` now answers one line
   outside reading mode and `FORMULA_READING_HEIGHT_LINES` in it, and the row is `.h(band)` with the
   picture centred, so the vertical rhythm of the document cannot move.

Two smaller ones came with them. The picture is now **centred** in its span instead of left-aligned,
because a typeset formula is narrower than its LaTeX and the whole difference used to sit on one side
(`a_narrower_picture_is_centred_in_its_span`). And a formula whose raster has **no ink** is reported
as a failure rather than painted as an empty field, so the row falls back to the source — the
reader's rule in as many words: if it cannot be drawn, show the formula
(`a_formula_that_typesets_to_nothing_is_a_failure_not_a_picture`). The worker's check runs on the
pixels it has already decoded, on the worker thread.

The typesetting itself was probed headlessly before any of this was changed, so that "the library
cannot do it" could be ruled out rather than assumed: `v_{\text{вверх}}` renders 55×21 px with 330
inked pixels, `F = \frac{1}{2}\rho C_d A v^2` 138×40, `\rho \approx 1.2` 74×21. Cyrillic inside
`\text{}` is set correctly by the embedded STIX face. The empty field was never the engine.

## Changed and new files

New:

- `crates/app/src/version.rs` — `VERSION` from `env!("INKVAULT_VERSION")`, `version()`, and three
  tests that re-derive the number from the manifest.
- `crates/app/src/ui/window/inline_math.rs` — span pictures, fit, reveal, centring, cover + overlay.
- `scripts/project_version.py` — the one resolver the scripts and recipes ask.
- `docs/adr/0217-iteration-103-a-table-row-has-no-layout-of-its-own.md`
- `docs/adr/0218-iteration-103-an-anchor-link-resolves-through-the-heading-slug.md`
- `docs/adr/0219-iteration-103-the-version-is-one-string-with-the-iteration.md` (superseded by 0221)
- `docs/adr/0220-iteration-103-an-inline-formula-is-painted-over-its-own-span.md`
- `docs/adr/0221-iteration-103-correction-the-version-is-configuration.md`
- `docs/working/inkvault-iteration-103-worklog.md`, `docs/iteration_reports/inkvault-iteration-103-report.md`

Changed:

- `crates/core/src/display_map/hit_test.rs` — `cell_visible_byte_to_source`,
  `visible_byte_to_source_in_span`, `clamp_source_to_span`; re-exported from `display_map`.
- `crates/core/src/links.rs` — `AnchorLink`, `anchor_link_at`, `heading_anchor`,
  `heading_offset_for_anchor`, `atx_heading_text`, `collapse_whitespace`, `percent_decode`;
  `openable_link_at` refuses a `#fragment`; three tests.
- `crates/core/tests/display_map_golden.rs` — `a_click_inside_a_table_cell_names_a_byte_inside_that_cell`.
- `crates/app/src/ui/editor_block.rs` — `PreparedInlineMath`, `PreparedBlock::inline_math`,
  `PreparedBlock::caret_source`, the cell-claims-the-caret rule, two tests.
- `crates/app/src/ui/window/editor_render.rs` — the caret cell canvas, the gutter and the add-row
  band, the table's narrowed border box, the inline-formula pictures and their cover, the per-cell
  overlay, `formula_mask`, `formula_band_px`, the fast-path exclusion.
- `crates/app/src/inline_image.rs` — `formula_raster_has_ink`; a formula with no ink is a failure.
- `crates/app/build.rs` — the version block: parse the iteration, join it, emit `INKVAULT_VERSION`;
  the iteration is the fourth `VERSIONINFO` component.
- `Cargo.toml` — `[workspace.metadata.inkvault] iteration`.
- `scripts/packager_config.py`, `scripts/package_portable.py` — import `project_version` instead of
  parsing the manifest.
- `Justfile` — `version`, `version-check`, and the version banner in `dev`.
- `crates/app/src/ui/window/editor_pointer.rs` — `pointer_cell_source_offset`; `offset_is_link` asks
  the anchor rule too.
- `crates/app/src/ui/window/table_layout.rs` — `table_border_box_width` and its test.
- `crates/app/src/ui/window/mod.rs` — `mod inline_math`, `mod version`, the two table constants,
  `LinkDestination::Anchor`, the anchor branch in `open_link_at`, the status-bar version readout, the
  translated created-note notice.
- `crates/app/src/bootstrap.rs` — the encrypted-vault error sentences from the catalog.
- `crates/app/src/main.rs` — `mod version;`.
- `crates/app/assets/locales/ru.json` — 13 ids (755 total).
- `CHANGELOG.md`, `docs/adr/README.md`, `scripts/source-audit.sh` (six guards).

## Key decisions

- **A table row has no layout of its own, so the caret and the controls ask a cell** (ADR-0217).
  This is the one rule behind three of the four table items: the caret is resolved by the cell that
  owns the caret's source byte, a click is clamped into the cell it landed in, and the controls live
  outside the border box because the border box is the only thing the cells agree on.
- **An anchor link resolves through the heading slug, in core, before any other link rule**
  (ADR-0218). One slug function, used by the link and by the heading, because a rule written twice
  disagrees with itself the first time a heading has punctuation in it.
- **The version and the iteration are configuration, and one resolver answers for the scripts**
  (ADR-0221, superseding ADR-0219). `Cargo.toml` is the only place either number is written; the build
  script and `scripts/project_version.py` read the same two keys, so the binary and the packaging
  path cannot disagree. Only a positive iteration appends a suffix, enforced in the one place that
  joins — the alternative ships a version with a hole in it.
- **An inline formula is painted over its own span** (ADR-0220). The row's layout is decided before
  the picture exists; re-shaping the row to fit a picture would move the caret out from under the
  reader. So the picture is drawn over the source text, capped at the line height and at its own
  source width, and the source is covered while it is there.
- **The cover is painted with the picture, not baked into the run set.** The run set is built before
  the layout has geometry, so it cannot know that a span soft-wrapped and the overlay will refuse it;
  a hide decided there and a paint decided later disagree, and the reader sees an empty field. One
  loop, one geometry test, one decision — and a refused span keeps its LaTeX, which is the fallback
  the reader asked for.
- **A block formula's height follows the mode, not the raster.** Outside reading mode every row is
  one text line and a formula may not change that; in reading mode it may be displayed properly, with
  a bounded ceiling. Two numbers, one function, so the row can never drift between them.
- **The reveal rule is a source-byte rule, not a visible-byte one.** The projection reveals a
  construct's markers for a caret in the marker's own span, and the picture must disappear for
  exactly that caret — so `inline_math_revealed` compares source bytes against the span grown by the
  delimiter's length, which is read from the source (`$` or `$$`).

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run fmt --all --check` | passed | |
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` | passed | |
| `bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | eight findings on the new code, all fixed |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | `EXIT=0`; 1254 tests across 30 suites (762 in `inkvault-app`, 251 in `inkvault-core`, 58 in `display_map_golden`, the rest smaller) |
| `bash scripts/source-audit.sh` | passed | 1008 checks, 0 failed |
| `python3 scripts/i18n_catalog.py --check` | passed | `ok: 755 message ids` |
| `python3 scripts/i18n_catalog.py --coverage` | passed | every catalog covers all 755 ids |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-103.json --root .` | passed | 14 cases, 14 non-vacuous, 0 failures |
| `just deny` / `cargo deny check` | not run | `cargo-deny` is not installed on this host |
| Official-client interoperability (handbook §1.3, §15.2) | not run | no official Cryptomator client or fixtures on this host |
| On-screen verification of items 1a–1d and 5 | not run | no way to drive the gpui window from this session; see *Not done and limitations* |

**Pre-existing conditions** (present before this iteration, verified on the base commit `a5a6d51`):

- `warning: the following packages contain code that will be rejected by a future version of Rust:
  block v0.1.6, proc-macro-error2 v2.0.1` — a dependency future-incompat note, printed by the first
  `cargo check` of this session before any edit, and by every run since. Not ours, not addressed
  here.
- `scripts/cargo_toolchain.sh` is not executable in this checkout; every command above invokes it
  through `bash`. Not changed, because the mode is a local checkout artifact.

**Fixed errors and their regression tests** (the test failed before the fix):

- A click inside an empty table cell put the caret in the previous cell —
  `a_click_inside_a_table_cell_names_a_byte_inside_that_cell`: it iterates every visible byte of
  every cell in both empty-cell shapes and asserts the mapping lands inside that cell, and it pins
  the defect as a relationship (`visible_byte_to_source` answers *outside* the empty cell) rather
  than as a byte, because which byte the old code answered is an artifact of how the hidden chrome is
  split.
- The caret byte of a caret in an empty cell was `None` — `a_caret_in_a_table_cell_lands_in_that_cell`.
- A `#fragment` link opened nothing — `the_readers_anchor_link_finds_its_heading` asserts the
  reader's literal pair end to end: `heading_anchor` of the heading equals the fragment in the link,
  and `heading_offset_for_anchor` answers the heading's line.
- An inline formula was not collected as a span —
  `a_formula_inside_a_sentence_names_its_own_span` builds the reader's sentence through the real
  projection and asserts two spans, their LaTeX without dollars, and that they do not overlap.
- A one-formula row was collected as *both* a block formula and an inline span —
  `a_row_that_is_one_formula_is_not_also_an_inline_span` (both the `$$…$$` and the `$…$` lone forms).

## Commands

```bash
# build and gates (cargo is not on PATH; the script resolves the pinned toolchain)
bash scripts/cargo_toolchain.sh --run fmt --all
bash scripts/cargo_toolchain.sh --run fmt --all --check
bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked
bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash scripts/cargo_toolchain.sh --run test --workspace --locked

# the audit and its probe (never run together)
bash scripts/source-audit.sh
python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
  scripts/source-audit.sh dist/cases.iteration-103.json --root .

# i18n
python3 scripts/i18n_catalog.py --check
python3 scripts/i18n_catalog.py --coverage
```

## Not done and limitations

- **No on-screen verification.** Items 1a–1d and 5 are visual. What is verified is the geometry that
  decides them: the cell-aware source mapping (core test over every visible byte of both empty-cell
  shapes), the caret byte of an empty cell, the border-box width, the reveal rule, the fit rule, and
  the audit guards that pin the shape of the renderer. What is *not* verified is the rendered
  result — whether the gutter reads as clickable, whether a typeset formula sits well on the line.
  A screenshot pass is the first thing the next iteration should do.
- **An inline formula occupies the width of its own LaTeX.** The picture is painted over the source
  span, so a formula whose typeset form is narrower than its source leaves padding on both sides —
  centred now, which is what makes a run of formulas in a sentence read as spaced rather than
  misaligned, but the extra width is still there. A formula wider than its source is shrunk rather
  than allowed to overlap the next word. Closing the gap for good means re-flowing the line, which is
  the one thing this design refuses (ADR-0220).
- **A formula whose source soft-wraps across two visual rows is drawn once, in the widest row of its
  own footprint.** A narrow table cell cannot show `F = \frac{1}{2}\rho C_d A v^2` on one line, so
  the picture is scaled to the widest segment that row's range answers and the remaining segments of
  the span are covered — the formula is always visible, and the row's height does not change, because
  every segment already exists. The cost is that the rest of the span's footprint is empty space
  rather than LaTeX.
- **`$$…$$` inside a sentence is typeset in text style.** The `Math` run does not carry its marker's
  length, so the display flag is not known for an inline span. A display-style formula in the middle
  of a line is not a case worth a second field on every run.
- **Duplicate headings resolve to the first.** GitHub appends `-1` to the second; that
  disambiguation is not reproduced.
- **An anchor into another note is not followed.** `[[Note#Heading]]` opens the note and drops the
  fragment.
- **The table gutter narrows every rendered table** by 16 px. Reversible in one constant.
- **`cargo-deny` and the official-client interoperability check were not run** — not installed, and
  no fixtures, on this host.
- **Iteration 102 has no report.** Its worklog says so itself; this iteration did not write one,
  because a report for work already described by its own worklog and its two ADRs would be a
  paraphrase. Named here so the gap is not mistaken for an oversight.

## Notes for the next iteration

- The four text paths that build a row — the split-prefix one, the shaped fast path, the `Rich` path
  and the table's per-cell one — are now four places that have to agree about overlays. The table
  gained a caret canvas, the prose path gained a formula overlay, and both had to be added twice.
  If a fifth overlay arrives, the row builder is the thing to restructure, not the overlay.
- `EditorTextLayout::len` and `position_for_index` panic before prepaint. Everything that needs them
  must read them **inside** a paint closure; the caret canvas, the formula overlay and the
  decoration layers all do, and the doc comment on `decoration_paint_overlay` says why.
- The `Math` run carries no marker information. If display-style inline formulas are ever wanted, the
  cheapest place to add it is `VisualRun::Text` — but that touches every construction site, so it is
  a decision, not a tweak.
