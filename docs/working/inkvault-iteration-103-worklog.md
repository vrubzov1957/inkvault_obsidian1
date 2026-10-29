# Working document: iteration 103 — editable table cells, heading anchors, one version, inline formulas

> Document status: in progress (implementation complete, gates and report pending)
> Started: 2026-10-29 · Last updated: 2026-10-30
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1a | A cell added by the table's `+` column/row control accepts the caret and edits | A click inside a cell whose source text is empty puts the caret **inside that cell's source span**; typing there changes that cell and no other. `cell_visible_byte_to_source` unit test on an empty middle cell and an empty trailing cell. | done | `hit_test::cell_visible_byte_to_source`, `a_click_inside_a_table_cell_names_a_byte_inside_that_cell`, `a_click_in_an_empty_table_cell_puts_the_caret_inside_it` |
| 1b | The caret is visible in a table cell | A row that is a rendered table row paints a caret at the caret byte's position inside the owning cell. Unit test on the cell that owns the caret's source byte. | done | `PreparedBlock::caret_source`, `a_caret_in_a_table_cell_lands_in_that_cell`, the caret canvas in the table arm |
| 1c | The add-column `+` is not drawn inside a cell | The plus lives in a gutter **outside** the table's right border; the table's own border box is narrower than the text column by that gutter. Unit test on the border-box width. | done | `TABLE_ADD_COLUMN_GUTTER`, `table_border_box_width`, `a_table_spends_its_gutter_outside_the_border_box` |
| 1d | The add-row / add-column targets look clickable | Both controls carry a background on hover and a `+` chip that is visible on hover; the bottom band is in flow inside the table frame (no overlap, no layout jump). | done | `TABLE_ADD_ROW_BAND`, the in-flow band on the last row, the chip in the gutter |
| 2 | `[text](#heading-anchor)` navigates to the heading | A platform-click on `[Часть 4…](#часть-4-мягкие-тела-и-физика-уровня-beamng)` scrolls the note to the line `# Часть 4. Мягкие тела и физика уровня BeamNG` and puts the caret at the heading's start. `heading_anchor` and `heading_offset_for_anchor` unit tests, including the reader's exact pair. | done | `links::heading_anchor`, `anchor_link_at`, `heading_offset_for_anchor`, `open_link_at`, `the_readers_anchor_link_finds_its_heading` |
| 3 | One version, and it carries the iteration — in **configuration**, not in Rust source | `Cargo.toml` carries `[workspace.package] version` and `[workspace.metadata.inkvault] iteration`; `version::version()` is `0.1.0-103`; the status bar shows it; `just version`, `scripts/project_version.py`, `packager_config.py --print-version` and `package_portable.py` all answer the same string; only a positive iteration appends a suffix. | done | `Cargo.toml`, `crates/app/build.rs`, `crates/app/src/version.rs`, `scripts/project_version.py`, `Justfile` (`version`, `version-check`, the `dev` banner), `the_version_is_the_manifest_release_and_iteration_joined`, `the_iteration_suffix_appears_only_for_a_positive_iteration` (ADR-0221, superseding ADR-0219) |
| 4 | The two reported strings are translated | `ru.json` carries the unlock sentence and the created-note notice; the wizard's other error lines are translated too; `scripts/i18n_catalog.py --check` passes. | done | `ru.json` (755 ids), `bootstrap.rs`, `show_notice(tr_args("Created {name}", …))` |
| 5 | Inline `$…$` formulas are typeset inside the line | A collapsed prose line containing `$\rho \approx 1.2$` paints a typeset picture over that span, never taller than the row's line height; a caret inside the span reveals the source instead; a formula that spans two visual rows is left as text. Unit tests for the span extraction, the fit scale and the reveal rule. | done | `ui/window/inline_math.rs`, `PreparedBlock::inline_math`, `a_formula_inside_a_sentence_names_its_own_span` |

States: `not started` · `in progress` · `partial (remaining: …)` · `done` · `unclear (question: …)` ·
`not done (reason: …)`

## 2. Initial repository state

- Branch and commit at start: `main` at `a5a6d51` (iteration 102).
- Uncommitted changes at start (`git status`): none — clean tree, empty stash.
- Previous work verified: iteration 102's `docs/working/inkvault-iteration-102-worklog.md` claims 4c
  (add row/column) and 9 (block formulas) done. Both were re-checked in the code before this
  iteration started: `ui/window/table_edit.rs` exists with its tests, `ui/window/formula.rs` exists,
  `VisualBlock::formula` is set by `build_visual_block`. There is **no** iteration-102 report in
  `docs/iteration_reports/` (that worklog says so itself); this iteration adds one.
- `repo_recon.py`: five crates (`app`, `core`, `markdown-cleanup`, `plugin-runtime`, `search-index`);
  pinned toolchain `1.99` in `rust-toolchain.toml`; the gates are `just audit-source` / `clippy` /
  `fmt-check` / `test`, all through `scripts/cargo_toolchain.sh --run`.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/core/src/display_map/hit_test.rs` | visible byte → source byte | new `cell_visible_byte_to_source`, clamped into the cell's own source span | the empty-cell case |
| `crates/app/src/ui/window/editor_pointer.rs` | pointer → caret byte, cell choice | `source_offset_for_pointer_row` clamps a cell's answer into the cell | click in an empty trailing cell |
| `crates/app/src/ui/editor_block.rs` | `PreparedBlock` from a `VisualBlock` | a table cell claims the caret when no verbatim run does; expose `caret_source`; collect the inline-formula spans | caret byte for an empty cell; the reader's two-formula sentence |
| `crates/app/src/ui/window/editor_render.rs` | one row's div | table: paint the caret from the owning cell; table chrome: gutter + footer band; prose: inline-formula overlay | manual steps |
| `crates/app/src/ui/window/table_layout.rs` | pure table geometry | `table_border_box_width` | unit test |
| `crates/app/src/ui/window/inline_math.rs` (new) | inline-formula spans, fit and paint | span pictures, fit scale, reveal rule, run splitting, one overlay | unit tests |
| `crates/core/src/links.rs` | link recognition | `heading_anchor`, `anchor_link_at`, `heading_offset_for_anchor`; `openable_link_at` refuses a fragment | the reader's exact pair |
| `crates/app/src/ui/window/mod.rs` | window behaviour | `open_link_at` handles an in-note anchor; status bar shows the version; the table constants | manual steps |
| `crates/app/src/version.rs` | version identity | one `VERSION` from `env!("INKVAULT_VERSION")` and one `version()`; no number at all | unit tests that re-derive it from the manifest |
| `crates/app/build.rs` | version identity, Windows resources | parse the iteration, join it with `CARGO_PKG_VERSION`, emit `INKVAULT_VERSION`; only a positive iteration names a build | a release tree builds and reports the release alone |
| `Cargo.toml` | the two numbers | `[workspace.package] version`, `[workspace.metadata.inkvault] iteration` | the only place either is written |
| `scripts/project_version.py` (new) | the scripts' one resolver | `release()`, `iteration()`, `version()`, `--check` | `just version`, `--export`, `--check` |
| `scripts/packager_config.py`, `scripts/package_portable.py` | packaging | import the resolver instead of parsing the manifest | `--print-version` answers `0.1.0-103` |
| `Justfile` | recipes | `version`, `version-check`, the `dev` banner | `just version` |
| `crates/app/assets/locales/ru.json` | Russian catalog | the unlock/created sentences and the wizard's other lines | `scripts/i18n_catalog.py --check` |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | A cell added by `+` cannot take the caret because its visible range is empty, and `visible_byte_to_source` answers a boundary with the **previous** run's end — which is the hidden chrome before the cell | read `project_table_row` + `visible_byte_to_source` for `\| a \| b \|  \|` | clicking the empty third cell maps to source 3 (`a`'s end), not 10 (the cell's own span) | confirmed |
| H2 | The caret is invisible in a table row because the table branch sets `PendingEditorBlockLayout { layout: None, .. }` and the caret is only painted from `pending.layout` | read `editor_render.rs` table arm + the two caret canvases | no caret canvas exists on the table path | confirmed |
| H3 | `caret_byte` is `None` for a caret inside an empty cell, because no verbatim `Text` run contains the byte | read `editor_block.rs` run loop | the byte sits inside a `Hidden` run, so the loop never claims it | confirmed |
| H4 | The `+` appears inside a cell because it is `absolute().right_0()` **inside** the bordered, `overflow_hidden` row | read the table chrome block | confirmed: it overlays the last cell's right padding | confirmed |
| H5 | `[text](#anchor)` does nothing because `is_internal_target` rejects `#` and `is_external_target` needs a scheme, so `open_link_at` finds no destination | read `links.rs` + `open_link_at` | both reject, `open_link_at` returns false | confirmed |
| H6 | Obsidian's anchor slug for `# Часть 4. Мягкие тела и физика уровня BeamNG` is `часть-4-мягкие-тела-и-физика-уровня-beamng`, which is exactly the reader's link | implement the slug and compare against the reader's literal | matches | confirmed |
| H7 | Inline `$…$` already projects as a `Math` run, so the only missing half is typesetting | read `project_math` | confirmed — `TextStyleId::Math`, markers hidden | confirmed |
| H8 | An untouched row takes the shaped-line fast path, which has no per-run geometry, so an overlay would never appear there | read the `cached_line` branch | confirmed: the fast path must be skipped for a row that has an inline formula | confirmed |

## 5. Work plan

- [x] Step 1 — working document.
- [x] Step 2 — item 1: cell source mapping (core + pointer), caret byte, caret paint, gutter chrome.
- [x] Step 3 — item 2: heading anchors.
- [x] Step 4 — item 3: one version.
- [x] Step 5 — item 4: i18n.
- [x] Step 6 — item 5: inline formulas.
- [~] Step 7 — ADRs, CHANGELOG, audit guards. (ADRs 0217–0220 written and indexed; CHANGELOG
  written; guards drafted and validated standalone, still to be spliced into the audit.)
- [~] Step 8 — gates. (fmt, clippy and test are green; the audit and the probe are outstanding.)
- [ ] Step 9 — report.

Markers: `[ ]` not started · `[~]` partial (state what remains) · `[x]` done

## 6. Decisions, risks, must-not-break

- Decision: an inline formula is painted **over** its own source span, never given its own layout
  slot. The text keeps its width, wrapping and hit-testing; only the pixels change. The width
  mismatch between the LaTeX source and the typeset result is a stated limitation, not a bug to be
  papered over by moving glyphs. (ADR-0220)
- Decision: the anchor slug is Obsidian's own rule (lowercase, drop everything that is not a letter,
  a digit, a space or a hyphen, then spaces to hyphens), because the reader's link was produced by
  Obsidian. (ADR-0218)
- Decision: the version **and** the iteration are configuration. `Cargo.toml`'s
  `[workspace.package] version` and `[workspace.metadata.inkvault] iteration` are the only two
  numbers in the repository; the build script joins them into one string for the binary and
  `scripts/project_version.py` answers the same string to every recipe and packaging script, so the
  status bar and the `.dmg` cannot disagree. Only a **positive** iteration appends a suffix — `0`, a
  negative value and an absent key are a release, and the join is guarded so no consumer can see a
  trailing `-`. This supersedes ADR-0219, which put the iteration in a Rust constant the packaging
  scripts could not read. (ADR-0221)
- Decision: the glyphs under an inline picture are hidden with `HighlightStyle::fade_out = Some(1.0)`
  and not with a transparent colour. `TextStyle::highlight` *blends* a run colour, and blending an
  alpha-zero colour answers the original, so the first version left the LaTeX legible under its own
  picture. (ADR-0220)
- Decision: the table's controls live outside its border box, and a table row's caret is resolved
  through the cell that owns the byte. (ADR-0217)
- Risk: the table gutter narrows every rendered table by the gutter width. Reversible in one
  constant.
- Risk: a formula raster is requested per (latex, size, colour) through the existing inline-image
  worker; a document with many inline formulas issues many requests on first paint. Bounded by the
  worker's bounded channel and the existing LRU, and nothing is typeset on the paint thread.
- Risk: covering the source glyphs is a paint-time decision, not a highlight rewrite. Hiding them in
  the run set was the reader's empty field: the run set is built before the layout has geometry, so it
  cannot know that a span soft-wrapped and the overlay will refuse it. The cover is a quad painted in
  the same loop as the picture, after the same geometry test, so a refused span keeps its LaTeX.
- Risk: `TextLayout::len`, `bounds` and `line_height` all unwrap a shaped inner that does not exist
  until prepaint. Reading any of them while an element is built panics the window, so every caret
  overlay reads them inside its paint closure.
- Must not break: a rendered table still never reveals its source on hover or caret; a table edit is
  still one undoable transaction over the exact table lines; block formulas keep their centred
  picture; `show_markdown_source` remains the one global switch; a row that is one block formula is
  never also an inline span.

## 7. Open questions

- Question: should the inline picture be centred in its span or left-aligned? → **answered**: left
  at the span's own left edge, vertically centred in the line box. A left edge is where the reader
  expects the math to start, and the raster carries its own padding, so its baseline is not the
  text's — centring vertically is the only alignment that keeps a tall formula and a short one on
  the same optical line.
- Question: does the reader want the version in the status bar or somewhere else? → proceeding with
  the status bar's readout strip (gated by the existing "show readouts" setting), because it is the
  one always-visible surface that already carries build facts.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-10-29 09:55 | `bash scripts/cargo_toolchain.sh --run --version` | passed | `cargo 1.99.1` — the pinned channel is active |
| 2026-10-30 | `--run check -p inkvault-app --all-targets` | passed | EXIT=0, one warning (`unused Result` on `paint_image`), fixed |
| 2026-10-30 | `--run fmt --all` then `--check` | passed | |
| 2026-10-30 | `--run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | eight findings on the new code, all fixed (a collapsed `if let` chain in `links.rs`, two negated float comparisons, a useless `f32::from`, a `Hsla::from` of an `Hsla`, two single-range slice literals, two `field_reassign_with_default` in tests) |
| 2026-10-30 | `--run test --workspace --locked` | passed | 762 app + 251 core + the integration suites; one earlier failure in `a_click_inside_a_table_cell_names_a_byte_inside_that_cell` was a pinned literal that named the *defect* value, re-pinned as a relationship |
| 2026-10-30 | `python3 scripts/i18n_catalog.py --check` / `--coverage` | passed | `ok: 755 message ids`, every id covered |

## 9. Step log

- 2026-10-29 09:55 — recon finished, hypotheses H1–H8 confirmed by reading. Next: item 1.
- 2026-10-30 — items 1a–1d, 2, 3 and 4 implemented; core, app and pointer tests green; i18n green.
- 2026-10-30 — item 5 implemented: `inline_math` spans in `prepare`, the new `inline_math` module
  (fit, reveal, run splitting, one overlay), the overlay wired into both text paths, the shaped fast
  path skipped for a formula row. Nine unit tests plus two `editor_block` tests.
- 2026-10-30 — gates: fmt, clippy and the whole test suite green.
- 2026-10-30 — ADRs 0217–0220, CHANGELOG section, audit guards (drafted and validated standalone).
  Next: splice the guards, probe them, run the audit, write the report.
