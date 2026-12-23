# Iteration 126 report: inline formula reflow in prose and tables, and paste reveal investigation

**Project:** InkVault · **Date:** 2026-12-23 · **Working document:**
`docs/working/inkvault-iteration-126-worklog.md`

## Status

**PARTIAL**

Inline-formula reflow is implemented for prose and tables: a collapsed formula occupies its
rendered width, paragraphs and table cells wrap around it, table columns measure rendered formula
widths instead of LaTeX source widths, and the row height and caret reveal rules are unchanged.
Display formula rows keep their whole-row picture path. The second request — one instead of two
caret-correction waves after a paste — was investigated but not changed: the first-wave landing
lands by block index and can be inexact for a newly wrapped block, so a post-landing exact
correction remains possible. That needs a careful shared-travel design and is recorded for a
future iteration. Live visual checks were unavailable on this host.

## What was done

- **Inline formula reflow (prose).** `prepare_with_document_language_and_inline_math` replaces a
  collapsed Math run's text with an unbreakable placeholder of exactly the same UTF-8 byte length
  (ASCII word fillers, NBSP, narrow NBSP, zero-width CGJ padding) sized to the rendered picture
  width from `inline_formula_fit`. Every byte-based mapping (caret, selection, find, pointer, table
  slices, accessibility) stays exact. Pending, failed and caret-touched formulas keep the LaTeX
  source. The row still never grows taller than one line.
- **Width lookup and cache invalidation.** `prepare_editor_row` resolves the formula through
  `formula_preview` and computes the capped width; `EditorPreparedBlockKey` gained
  `typography_generation`, `editor_width_px` and an inline-math generation for formula rows;
  `WorkspaceWindow.inline_image_generation` is bumped whenever an inline-image result lands. Rows
  without inline math keep generation 0.
- **Overlay placement.** `InlineMathPicture` records `collapsed`; a collapsed picture is
  left-aligned in its rendered-width span, while non-collapsed pictures keep the centred placement.
  The mask still paints before the picture over every row segment.
- **Table-cell formulas.** Table rows are included in `block_has_inline_math`, so cell Math runs
  take the same rendered-width placeholder and the cell overlay uses the left-aligned collapsed
  placement. Core records every table cell as plain-text/Math metric parts
  (`MarkdownTableMetricPart`, `MarkdownTableColumn::metric_cells`); `table_column_metrics_px`
  measures those parts with rendered-width placeholders and caches by typography, inline-math
  generation and editor width, so columns follow rendered formulas instead of source width.
  Pending/failed formulas keep the LaTeX fallback until the picture lands.
- **Display formulas preserved.** Display (`$$…$$` / lone `$…$`) formula rows are excluded from
  inline collapse and keep the block-formula picture path. Test
  `a_display_formula_is_unchanged_and_a_table_formula_collapses` pins both sides.
- **Paste correction waves (investigation only).** Reviewed `reveal_active_caret`,
  `editor_reveal_landing_in_flight`, the reveal-travel retarget path, `unpainted_row_landing` and
  the paste pipeline (`platform_edit_applied` → pending reveal → post-layout reveal). Iteration
  125's landing guard stops measuring during a landing tween, but the first landing is an index
  landing that can leave the caret's newly wrapped visual row slightly outside; once the tween
  ends, the exact shaped pass can start a second correction wave. No low-risk change was made in
  this iteration; details are in the worklog and notes below.
- **Docs/version.** Version `0.1.126` / iteration `126` in `Cargo.toml`, `Cargo.lock`,
  `packager.json`; ADR-0294 and README index row; CHANGELOG entry; this report; worklog;
  source-audit guard `PY126A`; updated Iteration 54 and 103 guards for the new prepare function and
  Math-run condition.

## Changed and new files

- `crates/app/src/ui/editor_block.rs` — placeholder types/functions, inline math prepare context,
  `collapsed` span flag, placeholder and collapse/exclusion tests.
- `crates/app/src/ui/window/inline_math.rs` — `collapsed` picture flag, picture left-alignment
  helper, max-width helper, tests.
- `crates/app/src/ui/window/editor_render.rs` — `PreparedRowInputs` and `prepare_editor_row` with
  formula width lookup; table metrics receive formula-width context.
- `crates/app/src/ui/window/table_layout.rs` — formula-aware table column measurement with
  rendered-width placeholders and extended cache key, tests.
- `crates/core/src/display_map/model.rs`, `builder.rs`, `mod.rs` — `MarkdownTableMetricPart` and
  per-column `metric_cells`, core test in `crates/core/tests/display_map_golden.rs`.
- `crates/app/src/ui/window/mod.rs` — cache key fields, `inline_image_generation`, both render
  paths wired to `prepare_editor_row`; table metrics cache key extended.
- `scripts/source-audit.sh` — guard `PY126A`; updated Iteration 54/103 guards.
- `docs/adr/0294-iteration-126-inline-formula-reflow-placeholder.md`, `docs/adr/README.md`,
  `CHANGELOG.md`, `docs/working/inkvault-iteration-126-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-126-report.md`, `Cargo.toml`, `Cargo.lock`,
  `packager.json`.

## Key decisions

- Use a byte-preserving placeholder instead of a parallel coordinate map: every existing caret,
  selection, find, pointer and table byte mapping stays exact.
- Include table rows in the same byte-preserving placeholder path and measure columns from
  rendered-width placeholders; keep display formula rows on their whole-row picture path.
- Do not change the paste reveal architecture without a clear single-travel design; record the
  finding instead of introducing a risky late change.

## Commands

```bash
bash ./scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked -- editor_block inline_math table_layout
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-core --locked -- table_column_metric_cells display_map
bash ./scripts/cargo_toolchain.sh --run fmt --all -- --check
bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/cargo_toolchain.sh --run test --workspace --locked
bash ./scripts/source-audit.sh
python3 scripts/project_version.py --check
python3 /Users/user/Dev/skills_collection1/iterative-development/scripts/check_report.py docs/iteration_reports/inkvault-iteration-126-report.md
```

## Verification

- `cargo check --workspace --all-targets --locked` passed.
- Focused tests `editor_block`, `inline_math`, `table_layout`: 65 passed (placeholder byte/width,
  collapsed span and flag, revealed/pending fallback, display preserved while table collapses,
  table formula metric placeholder, left-aligned collapsed placement).
- Focused core tests `table_column_metric_cells`, `display_map`: 20 passed (table column metric
  parts keep inline formulas).
- `cargo fmt --all -- --check` passed.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` passed.
- `cargo test --workspace --locked` passed (exit 0).
- `python3 scripts/project_version.py --check` passed (`ok: 0.1.126 ... iteration 126`).
- `bash ./scripts/source-audit.sh`: guard `PY126A` and updated Iteration 54/103 guards passed;
  only the two pre-existing failures remain (Iteration 44 TTS docs and Iteration 119 README).
- `check_report.py` on this report: passed.
- Not verified live: no screenshot capture on this host (Screen Recording permission), so the
  actual rendered spacing, wrapping and pixel alignment of formulas were not viewed by the agent.

## Not done and limitations

- Paste caret correction can still show two waves when the first block-index landing is inexact
  for a newly wrapped block; the post-landing shaped pass applies a second correction.
- Raw-source mode shows the source text as before.
- Live UI appearance and paste motion were not verified visually on this host.

## Notes for the next iteration

- Paste double-wave: consider making the first landing travel own the exact correction in one
  travel. A candidate is to allow shaped measurement during an in-flight landing only when the
  layout belongs to the current projection and pointer rows are current, and then either retarget
  the same travel or defer animation until the first post-layout measured frame. Keep the
  existing single-travel retarget rule and debounce; do not add a second animation channel. Add a
  deterministic test around `reveal_active_caret`/landing state or a debug-bridge paste probe once
  live capture is possible.
- Table-cell formulas now reflow and table columns use rendered widths. Keep the
  `MarkdownTableMetricPart` metric path in step with any future table layout change.
