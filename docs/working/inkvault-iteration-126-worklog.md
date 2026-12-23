# InkVault iteration 126 — inline formula reflow to rendered width

**Status:** done (PARTIAL: paste double-wave remains) · **Version:** `0.1.126` · **Date:** 2026-12-23

## Task

Iteration 125 item 9 was partial: inline formulas were still drawn centred inside their LaTeX source
span. The reader's screenshots (`tmp/автор-спутники-старлинк-гемини-20261223_screen1.png`,
`tmp/двигатели-микротрд-гемини-20261223_screen1.png`) show the result:

- `$\rightarrow$` arrows leave huge gaps because `\rightarrow` reserves eleven characters of width
  around a ~17 px arrow;
- `$V_0 = 0$`, `$\dot{m}_{fuel} \ll \dot{m}_{air}$`, `$\pi_k$` leave similar slack;
- a formula whose source wraps across two rows draws one picture on the widest row and leaves the
  other row blank.

Requirement: collapse a non-edited inline formula to its rendered width so the paragraph wraps
around the picture, keep the row height rule (formula pictures never inflate the line box), keep
the caret reveal rule (editing shows the LaTeX source), and keep every byte-based mapping exact.

## Scope decision

Full reflow is a layout change, not a small geometry tweak. It touches `editor_block` preparation,
the prepared-row cache key, the formula-width request path, and the overlay placement. It is
therefore done as iteration 126 instead of appending to iteration 125.

## Research notes

- Obsidian/CodeMirror live preview replaces a collapsed `$…$` range with an inline widget and
  measures the widget's rendered width so the line reflows around it; the cursor touching the
  formula removes the decoration and shows source (`cm-math-render.ts`, Overleaf `MathWidget`,
  `obsidian-tolerant-math`). The measured-width widget is the standard approach.
- This editor's caret, selection, find, pointer, table-slice and accessibility mappings all address
  bytes of `VisualBlock`'s visible text. A placeholder with a *different* byte length would need a
  second parallel coordinate mapping everywhere.
- GPUI's line wrapper (`gpui-pre-0.3.9` `text_system/line_wrapper.rs`) treats ASCII alphanumerics,
  `.`, U+00A0 and U+202F as word characters (no wrap opportunity) and U+0300..U+036F as word
  characters too. It sums per-character advances for wrapping, and there is no public inline
  widget API in `StyledText`.

## Design

- **D1 — byte-preserving width placeholder.** While a formula picture is `Ready` and the caret
  does not touch the formula, `prepare_with_document_language_and_inline_math` replaces the Math
  run text with a placeholder of the **same UTF-8 byte length**. The placeholder is built from
  GPUI word characters only: ASCII fillers (`. i t x o n m W`), NNBSP U+202F, NBSP U+00A0 and the
  zero-width combining grapheme joiner U+034F for byte padding. It is one unbreakable word and its
  shaped advance approximates the rendered picture width. Every existing source/visible byte
  mapping stays exact.
- **D2 — formula width lookup at prepare time.** `prepare_editor_row` resolves each formula through
  `formula_preview` (which requests the raster if absent) and computes the drawn width with the
  existing `inline_formula_fit` cap (line height and a column-width ceiling
  `inline_formula_max_width`). Pending/failed/revealed formulas keep the LaTeX source.
- **D3 — cache key invalidation.** `EditorPreparedBlockKey` gains `typography_generation`,
  `editor_width_px`, and an inline-math generation for formula rows. `WorkspaceWindow` bumps
  `inline_image_generation` whenever an inline-image result is applied, so a row prepared while
  its formula was pending is rebuilt with the measured width; non-formula rows keep generation 0
  and are not re-prepared.
- **D4 — overlay placement.** `InlineMathPicture` records `collapsed`. A collapsed picture is
  left-aligned in its placeholder span (the span already equals the picture width); the legacy
  non-collapsed path stays centered. The mask still covers the span before the picture is painted.
  Height remains one line: a tall formula is scaled down, the row never grows.
- **D5 — table-cell formulas collapse too.** Table rows are included in `block_has_inline_math`
  and cell Math runs get the same byte-preserving placeholder. Core keeps each table column's
  cells as plain-text/Math metric parts (`MarkdownTableMetricPart`); `table_column_metrics_px`
  measures those parts with the rendered-width placeholder and caches by typography, inline-math
  generation and editor width, so columns no longer reserve the LaTeX source width. Display
  formula rows remain excluded and keep their whole-row picture path.

## Paste correction waves (investigation)

Reviewed `reveal_active_caret`, `editor_reveal_landing_in_flight`, `request_animated_editor_reveal_delta`,
`unpainted_row_landing`, `editor_pointer_rows_are_current` and the paste pipeline. Iteration 125's
in-flight landing guard prevents re-measuring during a landing tween, but the first landing is
chosen from the previous painted window (block index / fully visible count). For a pasted block
whose wrapped height is new, that landing can stop with the caret's visual row just outside; after
the tween ends the shaped pass measures the exact delta and starts a second travel. A safe fix
needs one shared travel ownership rule and tests; not changed in this iteration. Recorded in the
report's notes for a future iteration.

## Verification

- `cargo check --workspace --all-targets --locked` — passed.
- `cargo test -p inkvault-app --locked -- editor_block inline_math table_layout` — 65 passed.
- `cargo test -p inkvault-core --locked -- table_column_metric_cells display_map` — 20 passed.
- `cargo fmt --all -- --check` — passed.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — passed.
- `cargo test --workspace --locked` — passed (exit 0).
- `source-audit.sh` — only pre-existing Iteration 44 and 119 failures; `PY126A` passes.
- `project_version.py --check` — `ok: 0.1.126 ... iteration 126`.
- Live UI/screenshot verification — not run (no Screen Recording permission).

## Files

- `crates/app/src/ui/editor_block.rs` — placeholder builder, prepare context, `collapsed` flag,
  tests.
- `crates/app/src/ui/window/inline_math.rs` — collapsed flag, left alignment helper, max-width
  helper, tests.
- `crates/app/src/ui/window/editor_render.rs` — `prepare_editor_row` with width lookup; table
  metrics receive formula-width context.
- `crates/app/src/ui/window/table_layout.rs` — formula-aware table column measurement with
  rendered-width placeholders and extended cache key, tests.
- `crates/core/src/display_map/model.rs`, `builder.rs`, `mod.rs` — `MarkdownTableMetricPart` and
  per-column `metric_cells` collected from table cell runs; core test.
- `crates/app/src/ui/window/mod.rs` — cache key fields, inline image generation, prepare wiring;
  table metrics cache key extended.
- `scripts/source-audit.sh` — guard `PY126A`; updated Iteration 54 and 103 guards for the new
  prepare function and condition.
- Version/docs files and ADR-0294.
