# InkVault iteration 128 — formula alignment and fitting, caret reveal, localisation, Rex themes, image zoom

**Status:** in progress · **Version:** `0.1.128` · **Date:** 2026-12-24

## Task

1. Render formulas whose LaTeX starts with a script (`$^\circ\text{C}$`, `$^\circ$`) everywhere,
   including table cells, instead of falling back to source text.
2. Stop the caret reveal from pulling a soft-wrapped line's top into view when the caret is
   already visible in its continuation row; make cut and formatting commands reveal the caret.
3. Localise the empty tab title (`New tab`) and the native macOS application menu items.
4. Align inline formulas to the text baseline where that is safe, without clipping or squashing.
5. Fix formulas that become too small after width fitting (`\rightarrow`).
6. Remove the right-hand gap after inline formulas when their placeholder is wider than the
   rendered picture.
7. Do not apply Markdown emphasis to `_`/`*` inside code blocks or continuous identifiers.
8. Port and adapt the 44 Nexus/Rex themes; switch the Settings theme picker to horizontal rails
   with preview cards; add coloured SVG icons to the Settings navigation.
9. Add wheel zoom and `+`/`−` controls to the full-screen image viewer.
10. Additional request: in the Git preview, a right-click opens the copy menu at the wrong position;
    make the context menu appear where the pointer was pressed (or defer with a note if complex).

## Research notes

- `latex-rust` 3.0.1 rejects a leading superscript/subscript (`ParseError::Malformed("script has
  no base")`); `^\circ` needs an explicit empty base `{}^\circ`. Tables hit the same renderer.
- `reveal_active_caret` only classified a painted row as soft-wrapped when a shaped layout was
  available. On the frame after an edit the projection may be stale (`require_current_projection`),
  so `target_row_is_wrapped` was false and the coarse minimal-row reveal pulled the whole wrapped
  block's top into view. `cut_editor_selection` and the Markdown formatting commands bypassed
  `platform_edit_applied` and queued no reveal.
- The empty tab title used the literal `"New tab"` instead of `tr("New tab")`, and the native menu
  was installed in `main.rs` before `bootstrap::launch` called `i18n::set_language`.
- `inline_math_overlay` vertically centred the picture in the line band. `latex-rust` exposes the
  baseline through `MathBox::height` and `depth`, so a baseline fraction can be carried per raster.
- The placeholder builder chose glyphs greedily by density; the resulting width error could shrink
  `\rightarrow` or leave a visible right gap after `170 мН` / `I_{sp} = 2500 с`.
- `syntax::markdown_highlights` (used for fenced Markdown code samples) ran non-intraword-safe
  emphasis regexes, highlighting `_stage16_` inside a filename in a code block. Outside code blocks
  emphasis is parsed by `display_map/builder.rs`, which already refuses intraword underscores.
- Nexus ships 44 themes in `terminal_warp2/assets/themes/nexus-themes.json` (3 legacy + 41 Rex).
  InkVault's theme contract requires opaque tab grounds, six L* of separation between active and
  inactive tabs, 4.5:1 text contrast, red error, blue info, a translucent spoken-row wash and a
  distinct correction underline. The Rex palette needs adapting to those invariants.
- Settings currently lays theme cards vertically and uses text-only navigation rows; Nexus uses
  horizontal preview rails and gradient icon tiles.

## Design

- **D1 — script normalisation.** Normalise LaTeX before parsing by inserting `{}` before a leading
  `^`, `_` or `'` after start, `{`, `&` or a line break, outside literal `\text{…}` groups.
- **D2 — wrapped reveal.** Detect a wrapped painted row from its painted height and the row
  layout's line height even when the shaped pass is stale; when shaped caret geometry is missing
  for a visible wrapped row, return `Unresolved` instead of pulling the block top. Route cut and
  Markdown formatting edits through `platform_edit_applied`.
- **D3 — localisation.** Translate the empty tab title; install the native app menu after the
  persisted language is applied, and rebuild app + Dock menus when the Settings language changes.
- **D4 — baseline alignment.** `render_formula_png` computes `baseline / (height + depth)` from the
  laid-out `MathBox`; the fraction travels through `DecodedInlineImage` and `InlineImageState::Ready`
  into `InlineMathPicture`. Overlay places the picture on the text baseline, clamped to the line
  band so nothing is clipped.
- **D5 — placeholder fitting.** Replace the greedy placeholder builder with a bounded beam search
  over exact byte length minimising width error; keep a collapsed picture at natural width when the
  placeholder undershoots by up to a small tolerance, and cap only when it truly does not fit.
- **D6 — no emphasis in code blocks.** Remove strong/emphasis scans from `markdown_highlights`;
  real Markdown prose keeps using the intraword-safe display-map parser.
- **D7 — themes.** Generate `inkvault-rex.json` and `inkvault-nexus.json` from the Nexus file,
  adjusting backgrounds for the tab-ground contract, ensuring contrast floors and mapping roles
  to palette tokens. Extend `ThemeMeta` with resolved preview colours; render horizontal rails with
  live `Aa`/terminal/ANSI preview cards and horizontal wheel scrolling. Add coloured graded icon
  tiles for Settings navigation from new bundled SVGs.
- **D8 — image viewer zoom.** Add viewer zoom state (wheel, buttons, reset, percentage readout)
  around the existing fit scale, clamped to a usable range.

## Progress

### Completed

- **Item 1 / 4 / 5 (formula rendering and alignment):** LaTeX script normalisation
  (`normalize_latex_scripts`) inserts `{}` before leading scripts outside `\text{…}`;
  `render_formula_png` returns the raster plus its baseline fraction from `MathBox`;
  `DecodedInlineImage`, `InlineImageState::Ready`, `InlineMathPicture` and the overlay carry the
  baseline through; `EditorTextLayout::baseline_offset` aligns the raster to the text baseline with
  a clamp inside the line band.
- **Item 5 / 6 (placeholder width):** `inline_math_placeholder` is now a bounded beam search over
  exact UTF-8 byte length; `InlineMathPlaceholderWidths` measures U+034F instead of assuming zero;
  the collapsed overlay keeps a picture at natural width when the placeholder undershoots by up to
  3 px.
- **Item 2 (caret reveal):** the painted row is classified as soft-wrapped from its layout line
  height even when shaped geometry is stale (via `target_row_item_line_height`), and a visible
  wrapped row without shaped geometry falls through to the declining coarse pass instead of pulling
  the block top into view. `cut_editor_selection` and the Markdown formatting commands
  (`toggle_markdown_wrap`, `insert_markdown_link`, `insert_markdown_separator`,
  `toggle_markdown_heading`, `toggle_markdown_code_block`) now route through
  `platform_edit_applied`.
- **Item 3 (i18n):** empty tab title uses `tr("New tab")` with a Russian catalog entry; the native
  app menu is installed after `set_language` in `bootstrap::launch` and `reopen_main_window`, and
  `SettingsWindow::choose_language` rebuilds both app and Dock menus.
- **Item 7 (Markdown in code blocks):** strong/emphasis regex scans removed from
  `syntax::markdown_highlights`; Markdown tests updated to prove `_`/`*` inside code blocks and
  `n_name_m` stay literal.
- **Item 8 (themes and Settings):** generated `inkvault-rex.json` (41 Rex variants) and
  `inkvault-nexus.json` (3 legacy Nexus variants, Horizon pair prefixed `Nexus` to avoid the
  existing family collision), adapted to tab/contrast/diagnostic/wash/underline invariants and
  registered in `load_builtin_registry`; `ThemeMeta` carries resolved `colors`; Settings themes
  are two horizontal rails of preview cards with `Aa`, mini terminal and 12 colour dots; 12 Nexus
  settings SVG icons copied, registered in `Assets::load` and `icons.rs`, 10 used on gradient tiles
  in the Settings navigation.
- **Item 9 (image viewer zoom):** `ImageViewer` carries `zoom` (0.1–8.0 relative to fit), wheel
  zoom with `exp(delta * 0.003)` and `stop_propagation`, `−`/percentage/`+` corner controls,
  reset on the percentage, and localized tooltips.
- **Item 10 (Git preview copy menu):** right-clicking a Git changes row or a Git history row now
  opens a context menu at `event.position` with "Copy relative path" / "Copy commit hash"; the
  menu target keeps the row's path or object id so a list refresh cannot copy another row's value.
- **Review follow-up 1 (theme rail wheel):** both theme rails attach a bubble-phase wheel handler
  that stops propagation after the rail's own scroll listener; horizontal theme browsing no longer
  scrolls the Settings page up/down.
- **Review follow-up 2 (Horizon first):** `ThemeRegistry::list` puts Horizon variants first inside
  each appearance, then the rest by name.
- **Review follow-up 3 (viewer pan):** fullscreen viewer stores clamped pan offsets; left-drag
  moves a zoomed picture inside the viewport margin with an open hand cursor when pannable and a
  closed hand while dragging; releasing on the backdrop after a picture drag does not close the
  viewer.

### Remaining

- None for code and automated checks. Visual confirmation on screen is still pending (listed in
  the report under "Manual visual checks still needed").

## Verification log

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --locked --all-targets` | Pass, no warnings |
| `cargo test -p inkvault-app --locked` | Pass: 962 passed, 0 failed |
| `cargo fmt --all` | Applied |
| `project_version.py --check` | Pass: 0.1.128, iteration 128 |
| `i18n_catalog.py --check` | Pass: 1029 message ids, 1 catalog |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Pass (exit 0) |
| `just audit-source` (`bash ./scripts/source-audit.sh`) | Pass: 1046 guards, 0 failed |

## Notes

- Live visual confirmation on this host is not yet done; unit tests and source audit will be the
  automated evidence, and visual items are listed for manual inspection in the report.
