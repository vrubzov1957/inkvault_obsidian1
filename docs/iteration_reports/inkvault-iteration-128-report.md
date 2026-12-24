# Iteration 128 report: formulas, caret reveal, localisation, Nexus/Rex themes, image zoom and Git menus

**Project:** InkVault · **Date:** 2026-12-24 · **Version:** `0.1.128` · **Working document:**
`docs/working/inkvault-iteration-128-worklog.md`

## Status

**SUCCESS** (code and automated checks complete; visual confirmation on screen was not done)

## What was done

- **Leading formula scripts (item 1).** `inline_image::normalize_latex_scripts` inserts `{}` before
  a leading `^`, `_` or `'` after the start, `{`, `&` or a row break, skipping literal
  `\text{…}`/`\textrm{…}` groups. Every formula raster, including table cells, goes through the
  shared renderer. Tests: `leading_scripts_get_an_empty_base_and_literal_text_is_untouched`.
- **Wrapped caret reveal and edit outcomes (item 2).** `WorkspaceWindow` classifies soft-wrapped
  painted rows from painted height and line height (`target_row_item_line_height`), and a visible
  wrapped row without shaped geometry declines the minimal pass instead of scrolling to the block
  top. Cut and Markdown formatting commands (`wrap`, link, separator, heading, code block) route
  through `platform_edit_applied`.
- **Localisation (item 3).** Empty tab title uses `tr("New tab")` and `ru.json` has the translation.
  macOS app menu and Dock menu are installed after `set_language` in `bootstrap::launch` and
  `reopen_main_window`; changing language in Settings rebuilds both menus.
- **Formula baseline (item 4).** `render_formula_png` returns `(png, baseline_fraction)` from the
  TeX box height/depth; the fraction travels through decode cache into `InlineMathPicture`.
  `EditorTextLayout::baseline_offset` and `inline_formula_top` align the raster to the text
  baseline and clamp it inside the line band. Tests in `inline_image` and `inline_math`.
- **`\rightarrow` and side gaps (items 5 and 6).** `inline_math_placeholder` now uses a byte-exact
  beam DP (`BEAM = 16`, greedy fallback for very long sources), measures U+034F with the font, and
  keeps natural raster width when a collapsed placeholder undershoots by ≤3 px. Tests:
  `a_collapsed_formula_keeps_natural_width_within_the_placeholder_tolerance`,
  `a_formula_raster_sits_on_the_text_baseline_and_stays_inside_the_band`.
- **Literal `_`/`*` in code blocks (item 7).** Removed the strong/emphasis regex scans from
  `syntax::markdown_highlights`; prose emphasis already comes from the intraword-safe display map.
  Test: `markdown_code_blocks_never_treat_underscores_or_asterisks_as_emphasis`.
- **Nexus/Rex themes (item 8).** Added `inkvault-rex.json` (41 Rex themes, source names, alphabetical)
  and `inkvault-nexus.json` (3 legacy Nexus variants; the colliding Horizon pair is prefixed with
  `Nexus`). Colours were adapted to the existing theme contract (opaque active tab equals editor
  background, darker inactive tab, contrast ≥4.5:1, red error, blue info, translucent wash,
  distinct active search and correction underline). Loader test:
  `imported_rex_and_legacy_nexus_themes_are_all_available`.
- **Settings rails and coloured icons (item 8).** `ThemeMeta` carries resolved `ThemeColors`;
  Appearance uses two horizontal rails (`overflow_x_scroll` + `ScrollHandle`) of 148 px preview
  cards (live `Aa`, mini terminal, 12 colour dots) with family/author/source tooltips. Each rail
  stops wheel propagation after GPUI's rail scroll listener so horizontal theme scrolling no longer
  scrolls the Settings page vertically. `ThemeRegistry::list` places Horizon first in both rails
  (`horizon_themes_are_first_in_both_appearance_rails`). Added the 12 Nexus settings SVGs to
  `assets/icons/`, registered them in `Assets::load`, and used ten of them on gradient tiles via
  `settings_section_icon`.
- **Image viewer zoom and pan (item 9).** Wheel zoom relative to fit-to-window (0.1–8.0, up
  enlarges), stops propagation; top-left `−` / percentage / `+` controls with localized tooltips
  and reset on percentage click. Left-drag pans the picture when it overflows the fitted viewport,
  clamped per axis to half the overflow (`clamp_image_viewer_pan`); the picture shows an open hand
  when panning is available and a closed hand while dragging. A drag that releases on the backdrop
  does not close the viewer. Tests: `image_viewer_zoom_clamps_and_follows_the_wheel_sign`,
  `image_viewer_pan_clamps_to_the_overflow_bar_margin`.
- **Git preview copy menus (item 10).** Right-clicking a Git changes row or Git history row opens
  the context menu at `event.position` with `ContextMenuTarget::GitChange(String)` ("Copy relative
  path") and `ContextMenuTarget::GitHistory(String)` ("Copy commit hash"); the row value is captured
  at open time and copying shows a notice. If "Git preview" meant a different surface than the Git
  sidebar / history rows, that surface still needs the same handler.
- **Iteration packaging.** Version `0.1.128` / iteration `128` in `Cargo.toml`, `Cargo.lock`,
  `packager.json`; ADR-0296 and `docs/adr/README.md` row; CHANGELOG entry; this report; worklog;
  source-audit guard `PY128A`; older version assertions updated to `0.1.128`.

## Changed and new files

- `crates/app/src/inline_image.rs` — `normalize_latex_scripts`, `formula_baseline_fraction`,
  baseline fraction on `DecodedInlineImage` / `Ready`, new tests.
- `crates/app/src/ui/window/inline_math.rs` — `inline_formula_draw_size`, `inline_formula_top`,
  `InlineMathPicture::baseline_fraction`, new tests.
- `crates/app/src/ui/window/mod.rs` — `EditorTextLayout::{underline_offset, baseline_offset,
  text_ascent_descent}`, `target_row_item_line_height`, wrapped reveal fallback, edit outcomes via
  `platform_edit_applied`, localized `New tab`.
- `crates/app/src/ui/editor_block.rs`, `crates/app/src/ui/window/editor_render.rs`,
  `crates/app/src/ui/window/table_layout.rs` — beam DP placeholder and measured `combining` width.
- `crates/app/src/ui/syntax.rs` — removed emphasis scans in code highlighting; updated tests.
- `crates/app/src/main.rs`, `crates/app/src/bootstrap.rs`,
  `crates/app/src/ui/window/settings.rs` — menu lifecycle after language set/change; theme rails,
  preview cards, settings icons.
- `crates/app/src/theme/{loader,model,mod,registry}.rs`, `crates/app/src/assets.rs`,
  `crates/app/src/ui/icons.rs` — imported themes, Horizon-first ordering and icon/assets registration.
- `crates/app/assets/themes/inkvault-rex.json`, `crates/app/assets/themes/inkvault-nexus.json` —
  new theme catalogs.
- `crates/app/assets/icons/settings-*.svg` — 12 Nexus settings icons added.
- `crates/app/assets/locales/ru.json` — `New tab`, zoom tooltips, `Copy commit hash`,
  `Copied commit hash`.
- `crates/app/src/ui/window/overlays.rs` — image viewer zoom controls and wheel handler, pan
  state/handlers and open/closed-hand cursors; `GitChange` / `GitHistory` context-menu targets and
  copy handlers; zoom and pan tests.
- `crates/app/src/ui/window/settings.rs` — theme rail wheel consumption.
- `crates/app/src/ui/window/git.rs` — right-click handlers on Git changes and Git history rows.
- `Cargo.toml`, `Cargo.lock`, `packager.json` — `0.1.128` / iteration `128`.
- `docs/adr/0296-iteration-128-formulas-reveal-i18n-themes-and-image-zoom.md`,
  `docs/adr/README.md`, `CHANGELOG.md`,
  `docs/working/inkvault-iteration-128-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-128-report.md`, `scripts/source-audit.sh`.

## Verification

| Check | Result |
|---|---|
| `cargo check -p inkvault-app --locked --all-targets` | Pass, no project warnings |
| `cargo test -p inkvault-app --locked` | Pass: 962 passed, 0 failed |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Pass (exit 0; future-incompat note for third-party `block`) |
| `cargo fmt --all` | Applied |
| `project_version.py --check` | Pass: `0.1.128`, iteration `128` |
| `i18n_catalog.py --check` | Pass: 1029 message ids, 1 catalog |
| `just audit-source` | Pass (all guards including `PY128A`) |

## Manual visual checks still needed

The application was not opened during this iteration, so the following need a look on screen:
formula baseline, `^\circ` rendering, arrow size and right gaps in the sample notes; wrapped
continuation reveal and cut/format reveal; the Nexus/Rex theme rails, cards and coloured icons;
Horizon first in both rails; rail wheel scrolling without moving the Settings page; wheel and
button zoom plus left-drag panning and open/closed-hand cursors in the fullscreen viewer; the exact
pointer position of the Git copy menu; the Russian "Новая вкладка" title and localized macOS menus.
