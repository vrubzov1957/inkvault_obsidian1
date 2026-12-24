# ADR-0296: Iteration 128 — formula scripts, caret reveal, localisation, imported themes, image zoom and Git menus

- Status: Accepted
- Date: 2026-12-24
- **Refines:** ADR-0293 (formula cover and reveal), ADR-0294 (inline formula reflow placeholder),
  ADR-0295 (HiDPI formula rasters).

## Context

Iteration 128 fixes nine reader reports plus one extra Git-preview request:

1. Formulas that start with a script (`$^\circ\text{C}$`, `$^\circ$`) showed raw LaTeX in rows and
   table cells. `latex-rust` rejects a script with no base.
2. Caret reveal moved a soft-wrapped line to its block top even when the caret was visible in a
   continuation row, and cut / Markdown formatting edits did not queue a reveal.
3. The empty tab title ignored the interface language, and the native macOS app menu was built
   before the persisted language was applied.
4. Inline formula rasters sat slightly above the surrounding text baseline.
5. `\rightarrow` became tiny after width fitting.
6. `$170\text{ мН}$` and `$I_{sp} = 2500\text{ с}$` had a right-hand gap while
   `$\vec{F} = \vec{J} \times \vec{B}$` looked right.
7. Markdown code blocks coloured `_stage16_` inside continuous file names as emphasis.
8. The 44 Nexus/Rex themes had to be imported and adapted; Settings needed horizontal theme rails
   with preview cards and coloured SVG navigation icons.
9. The fullscreen image viewer had no zoom.
10. Right-clicking a Git-preview row to copy needed a context menu at the pointer.
11. **Review follow-up:** scrolling a theme rail also scrolled the whole Settings content vertically,
    Horizon was not first in the rails, and the zoomed fullscreen viewer had no pan gesture.

## Decision

- **D1 — script normalisation (`normalize_latex_scripts`).** Before parsing, insert `{}` before a
  leading `^`, `_` or `'` that follows the start, `{`, `&` or a `\\` row break. Literal
  `\text{…}`/`\textrm{…}` groups are skipped. This is the single entry point used by every
  formula raster, including table cells, so no consumer needs its own workaround.
- **D2 — baseline alignment.** `render_formula_png` returns `(png, baseline_fraction)` where the
  fraction is `height / (height + depth)` from the laid-out `MathBox`. The fraction travels
  through `DecodedInlineImage::baseline_fraction`, `InlineImageState::Ready` and
  `InlineMathPicture`. `EditorTextLayout::baseline_offset` computes the text baseline from the
  shaped ascent/descent; `inline_formula_top` places the raster on that baseline and clamps it
  inside the line band, so nothing is clipped or squashed.
- **D3 — placeholder width (beam DP).** `inline_math_placeholder` replaces the greedy density pass
  with a bounded beam search (K = 16) over exact UTF-8 byte lengths, minimising width error while
  keeping the source byte length (so all source/visible mappings stay exact). `combining` (U+034F)
  is measured by the font rather than assumed zero. For a collapsed formula whose placeholder
  undershoots by at most 3 px, `inline_formula_draw_size` keeps the natural raster width instead
  of shrinking the picture; genuine overflow still fits the span.
- **D4 — wrapped caret reveal and edit outcomes.** `reveal_active_caret` classifies a painted row
  as soft-wrapped from its painted height and the layout's line height even when shaped geometry
  is stale (`target_row_item_line_height`). A visible wrapped row without shaped geometry skips
  the minimal-row branch and lets the declining coarse pass leave the viewport alone until shaped
  geometry arrives. `cut_editor_selection` and the Markdown wrap/link/separator/heading/code-block
  commands route through `platform_edit_applied`, which invalidates the projection and queues the
  post-layout caret reveal.
- **D5 — i18n.** The empty tab title uses `tr("New tab")` with `ru.json` entries. Native and Dock
  menus are installed after `set_language` in `bootstrap::launch` and `reopen_main_window`, and
  `SettingsWindow::choose_language` rebuilds both menus so a language switch is immediate.
- **D6 — no emphasis in code blocks.** Strong/emphasis regex scans are removed from
  `syntax::markdown_highlights`; this highlighter only runs on fenced code bodies, where `_` and
  `*` are literal. Prose emphasis remains the intraword-safe display-map parser.
- **D7 — imported themes.** `inkvault-rex.json` holds 41 Rex variants; `inkvault-nexus.json` holds
  the 3 legacy Nexus variants (the Horizon pair is prefixed `Nexus` to avoid the existing InkVault
  Horizon family). Colours are mapped role-by-role and adjusted to the existing invariants:
  opaque active tab equals editor background, inactive tab is at least 6 L* darker, contrast at
  least 4.5:1, red error, blue info, translucent spoken-row wash, distinct active search fill and
  distinct opaque correction underline. Both files are registered in `load_builtin_registry`.
  `ThemeRegistry::list` sorts Horizon variants first inside each appearance (the default family),
  then the rest by name.
- **D8 — Settings rails and icons.** `ThemeMeta` carries the resolved `ThemeColors`. Appearance
  renders two horizontal rails (`overflow_x_scroll` + `ScrollHandle`) of 148 px cards with `Aa`, a
  mini terminal and 12 colour dots; tooltips retain family/author/source details. Each rail attaches
  its own bubble-phase `on_scroll_wheel` that stops propagation; GPUI's internal rail scroll
  listener runs first and moves the rail horizontally, and the stop keeps the parent
  `settings-window-content-scroll` from also scrolling the page vertically. Ten Nexus settings SVGs
  (all 12 bundled files registered in `Assets::load`) are painted on saturated gradient tiles in
  the navigation list.
- **D9 — image viewer zoom and pan.** `ImageViewer::zoom` is relative to the fit-to-window scale,
  clamped to 0.1–8.0. Wheel zoom uses `exp(delta * 0.003)` (wheel up enlarges) and stops
  propagation so the editor does not scroll; `−` / percentage / `+` controls sit in the top-left
  corner and the percentage resets zoom to 1.0. The viewer also stores `pan_x`/`pan_y`, clamped
  per axis to half the overflow between the displayed picture and the fitted viewport
  (`clamp_image_viewer_pan`): left-drag moves the picture with the pointer, an axis that fits
  stays centred, and zooming back to fit or resetting clears the offset. The picture shows
  `CursorStyle::OpenHand` when it can pan and `CursorStyle::ClosedHand` on the picture and viewer
  while dragging. A press on the picture clears `backdrop_pressed`, so dragging out and releasing
  on the dark backdrop does not close the viewer; only a click that started on the backdrop does.
- **D10 — Git preview copy menus.** `ContextMenuTarget` gains `GitChange(String)` and
  `GitHistory(String)`. Right-clicking a Git changes row or a Git history row opens the existing
  anchored menu at `event.position` with "Copy relative path" or "Copy commit hash". The target
  stores the path / object id at open time, so a list refresh cannot change what is copied.

## Alternatives considered

- **Per-formula LaTeX fixes at call sites.** Rejected: tables and block rows use other entry
  points; normalisation at the shared raster function covers all of them.
- **Centring formulas by lower edge.** Rejected: baseline alignment uses the real TeX box metrics
  and keeps a clamp, so tall formulas cannot overlap neighbouring rows.
- **Prefixing every imported theme with `Nexus`.** Rejected: the reader's theme names are the
  source names; only the two colliding Horizon variants needed a prefix.
- **A native horizontal scrollbar widget.** Rejected: GPUI 0.3.9 has no scrollbar element here;
  `overflow_x_scroll` + `ScrollHandle` maps wheel input and keeps the rails flicker-free.

## Consequences

- Any future formula renderer must preserve the `(png, baseline_fraction)` contract.
- Imported themes participate in every existing built-in theme test (contrast, tab contract,
  diagnostics, wash, active search match, correction underline).
- Settings preview cards depend on `ThemeMeta.colors`; fields removed from `ThemeMeta` were
  redundant preview colours.
- Git changes/history rows now consume right-click events, matching the tree/tab/editor menus.
