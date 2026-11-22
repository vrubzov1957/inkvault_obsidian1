# Iteration 116 report: code-block chrome, wrapped code, hard breaks, SVG, inline code and the caret follow

**Project:** InkVault · **Date:** 2026-11-22 · **Working document:** `docs/working/inkvault-iteration-116-worklog.md`

## Status

**PARTIAL**

All task areas are implemented and every repository gate is green. The session was unlocked during
this iteration, so the keyboard paths were verified live through the debug bridge: the caret follow,
the Fn+arrow chords and the page keys. Pointer-only interactions remain unverified because the probe
cannot synthesize a macOS click (no accessibility permission): the `−`/`+` buttons, the wrap checkbox
and a tree click on an SVG.

## What was done

By task item number.

1. **Code block `−` / `+` resizes the whole block** — **done**. The zoom map is keyed by the block's
   opening fence row, resolved by `code_block_group_anchor`; every row of the run reads the same
   scale. Evidence: `crates/app/src/ui/window/editor_shaping.rs`,
   `crates/app/src/ui/window/mod.rs`, test `a_code_row_resolves_its_block_from_the_opening_fence`.
2. **The `−` / `+` controls appear only while the caret is inside that block** — **done**.
   `code_block_is_active` asks the same question the projection uses to reveal the fences, and the
   buttons are wrapped in `.when(code_controls_active, …)`. COPY stays always visible. Evidence:
   `crates/app/src/ui/window/editor_render.rs`, test
   `code_controls_follow_the_caret_into_one_block_only`.
3. **The code font offset defaults to −2 pt** — **done**. `DEFAULT_CODE_FONT_SIZE_OFFSET = -2.0`
   is used by `Default`, by normalisation of a non-finite value and by the Settings reset button; an
   explicit stored value is preserved. Evidence: `crates/core/src/session.rs` (two tests),
   `crates/app/src/ui/window/settings.rs`.
4. **Wrap long code lines is a setting, on by default; off scrolls sideways like a wide table** —
   **done**. `AppSettings::code_block_wrap` is persisted and read by the code row: off shapes with
   `whitespace_nowrap`, clips the row and shifts it by a per-block `code_block_scroll_x` clamped with
   `clamp_table_scroll`; the wheel gesture is decided by `table_wheel_claim` in the capture phase.
   Evidence: `crates/core/src/session.rs` round-trip test,
   `crates/app/src/ui/window/editor_render.rs`,
   `crates/app/src/ui/window/mod.rs::scroll_code_block_from_wheel`,
   `crates/app/src/ui/window/settings.rs`, `crates/app/assets/locales/ru.json`.
5. **Markdown cleanup writes two-space hard breaks and no extra blank line** — **done**. A run the
   parser reports as a hard break becomes exactly two spaces, `APPENDIX_LINE_BREAK` is `"  \n"`, and
   cleaning is still a fixed point. Evidence: `crates/markdown-cleanup/src/lib.rs` tests
   `trailing_whitespace_goes_but_an_explicit_hard_break_survives` and the appendix tests; rebuilt
   `plugins/markdown-cleanup/dist/markdown-cleanup.wasm`.
6. **Reading mode does not glue two-space hard breaks** — **done, verified without change**.
   `reading_mode_preserves_commonmark_hard_line_breaks_without_markers` already produces two visual
   blocks for `alpha  \nbeta` and hides the spaces. Evidence:
   `crates/core/tests/display_map_golden.rs`.
7. **The caret row is revealed immediately and the viewport follows it with one animation** —
   **done, corrected three times after reader tests**. The reveal window counts the rows the reader
   can see, not the painted overdraw run; keyboard navigation keeps the projection readable, retries
   after layout, starts its travel from the key handler and never restarts it. A crossing travels the
   exact pixels its row overflows by through one retargetable travel, and a row the list has not
   painted (the upward case) is estimated from the nearest painted row and corrected on the next
   frame. Evidence: `crates/app/src/ui/window/mod.rs::{editor_window,
   editor_unpainted_reveal_travel, reveal_active_caret, start_editor_reveal_travel}`,
   `crates/app/src/ui/window/editor_scroll.rs::{minimal_reveal_scroll_delta,
   retarget_reveal_travel, reveal_travel_step}`, tests
   `a_measured_navigation_row_travels_the_minimal_distance_that_reveals_it`,
   `a_reveal_travel_is_retargeted_by_the_caret_line_and_never_restarted`,
   `a_reveal_travel_applies_a_fraction_of_its_remainder_each_frame`.
   Live probe on a 120-paragraph note: every crossing at 260 ms and at 45 ms cadence animates in both
   directions, with the caret row pinned at the viewport edge and no dropped press (ADR-0263,
   ADR-0264).
8. **Image rows show a format badge before the ⋯ menu; flat list unchanged** — **done**. A muted
   `PNG`/`JPG`/`WEBP`/`GIF`/`SVG` label, never hover-gated, participates in the row's width budget;
   folders and notes get none. Evidence: `crates/app/src/ui/file_tree.rs::image_format_label` and
   its test, `crates/app/src/ui/window/mod.rs` tree actions row. The flat list shares no code with
   this row and is untouched.
9. **SVG opens as an image tab and renders inline** — **done**. `ImageKind::Svg` is classified by the
   plain scanner, the storage kind resolver and the encrypted-vault name classifier;
   `DECODABLE_IMAGE_EXTENSIONS` accepts `.svg`; `looks_like_svg` routes the payload to
   `decode_svg_bytes`, which rasterises with `resvg 0.46.0` (the version `gpui-pre` already pins), on
   the image worker, with a once-per-process system font database, into straight-alpha BGRA.
   Evidence: `crates/core/src/vault/{model,scan}.rs`,
   `crates/core/src/vault/storage/{types,oxcrypt}.rs`, `crates/app/src/inline_image.rs` tests
   `svg_is_recognised_from_its_opening`, `an_svg_is_rasterised_to_a_bgra_frame` and
   `a_target_that_names_no_decodable_image_resolves_to_nothing`.
10. **`Cmd+Shift+` / `Cmd+Shift+ё` toggles inline code** — **done**. The Shift spellings
    (`cmd-shift-`` ` ``, `cmd-shift-§`, `cmd-shift-` plus the Control variants) are bound to the
    existing `ToggleInlineCode`, which wraps a selection or inserts a pair; `Cmd+Shift+C` remains.
    Evidence: `crates/app/src/keymap.rs`, test
    `the_inline_code_chord_is_the_block_chord_with_shift`, README hotkey row.
11. **`Fn+↑`/`Fn+↓` page and `Fn+←`/`Fn+→` move to the line edge** — **done** (added task). macOS
    reports those chords as `pageup`/`pagedown`/`home`/`end`; the page keys call the same
    `page_editor_viewport` the on-screen controls use and leave the caret alone, and Home/End move it
    to the source line edge through `EditorAdapter::move_line_edge`, with `Shift` extending. Evidence:
    `crates/app/src/ui/window/mod.rs::on_key_down`,
    `crates/core/src/document/editor_adapter.rs::move_line_edge`, test
    `home_and_end_move_the_caret_to_its_source_line_edges`, ADR-0265. Live probe: Page Down moved the
    viewport a screenful with `caret 2702` unchanged, Page Up returned to `(110, 16)`, Home/End moved
    the caret `2699 → 2636 → 2701` and `Shift+Home` selected `[2701, 2636]`.
12. **Iteration hygiene** — **done**. Manifest `0.1.0-116`, ADRs 0259–0265, ADR index, CHANGELOG,
    README, worklog and this report.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/editor_shaping.rs` | modified | `code_block_group_anchor`, `code_block_is_active`, and two tests; the block identity the zoom and chrome need. |
| `crates/app/src/ui/window/editor_render.rs` | modified | `code_controls_active`, `code_block_wrap`, `code_group` and `code_scroll_x` parameters; no-wrap shaping with `whitespace_nowrap`, clipping, shared offset and capture-phase wheel claim; buttons gated on the active block. |
| `crates/app/src/ui/window/mod.rs` | modified | Zoom keyed by the group anchor; `code_block_scroll_x` state and `scroll_code_block_from_wheel`; visible-run reveal window and offscreen-caret forcing; tree format badge; new imports. |
| `crates/app/src/ui/window/editor_scroll.rs` | modified | `EditorPaintedWindow` names the visible run; `minimal_reveal_scroll_delta`, `retarget_reveal_travel` and `reveal_travel_step` are the navigation reveal's pure rules, with tests. |
| `crates/app/src/ui/window/settings.rs` | modified | Wrap toggle row; code-font reset returns to the shared −2 default. |
| `crates/app/src/ui/window/tests.rs` | modified | Tests for the landing, the minimal measured delta and the retargeted reveal travel. |
| `crates/app/src/ui/window/debug.rs` | modified | Snapshots gained `caret_row`, viewport top/bottom, `code_zoom`, `code_scroll_x`, `code_block_wrap`, the painted rows and the reveal travel, for the probe. |
| `crates/core/src/document/editor_adapter.rs` | modified | `move_line_edge` for Home/End, built on `line_span`, with a test. |
| `crates/app/src/ui/file_tree.rs` | modified | `image_format_label` and its test. |
| `crates/app/src/inline_image.rs` | modified | SVG sniffing, rasterisation, font database, the shared `pixels_to_bgra` boundary, extension list, tests. |
| `crates/app/src/keymap.rs` | modified | Shift spellings for `ToggleInlineCode` and a resolution test. |
| `crates/app/assets/locales/ru.json` | modified | Russian strings for the wrap setting. |
| `crates/core/src/session.rs` | modified | `DEFAULT_CODE_FONT_SIZE_OFFSET`, `code_block_wrap`, normalisation, tests. |
| `crates/core/src/vault/model.rs` | modified | `ImageKind::Svg`. |
| `crates/core/src/vault/scan.rs` | modified | `.svg` classification and a classifier test. |
| `crates/core/src/vault/storage/types.rs` | modified | `.svg` maps to the image kind. |
| `crates/core/src/vault/storage/oxcrypt.rs` | modified | The encrypted vault's name classifier accepts `.svg`. |
| `crates/markdown-cleanup/src/lib.rs` | modified | Two-space hard break, `"  \n"` appendix, updated tests and comments. |
| `plugins/markdown-cleanup/README.md` | modified | Documents the new break spelling. |
| `Cargo.toml`, `crates/app/Cargo.toml`, `Cargo.lock` | modified | Iteration 116; direct `resvg = "=0.46.0"` with the same four features gpui uses. |
| `scripts/source-audit.sh` | modified | The MD009 guard now expects two spaces instead of a backslash. |
| `README.md` | modified | Hotkey row for inline code. |
| `CHANGELOG.md` | modified | Reader-visible entry for iteration 116. |
| `docs/adr/0259-…` … `0265-…` | new | Seven decision records (0263–0265 record the three correction passes and the Fn chord). |
| `docs/adr/README.md` | modified | ADR index entries. |
| `docs/working/inkvault-iteration-116-worklog.md` | new | Iteration memory, hypotheses, step log and verification log. |

## Key decisions

- A fenced block's zoom is addressed by its opening fence row, so every row of the run resizes
  together and the caret can move through the body without changing the key — ADR-0259:
  `docs/adr/0259-iteration-116-code-block-chrome-and-wrap-setting.md`.
- Horizontal panning for code reuses the wide-table clamp and wheel claim instead of a second
  gesture rule, because the reader asked for the table's behaviour — ADR-0259.
- The cleanup keeps the ordinary two-space hard break; reading mode already understood it, so the
  projection was verified rather than changed — ADR-0260:
  `docs/adr/0260-iteration-116-a-hard-break-keeps-its-two-spaces.md`.
- `.svg` is a first-class `ImageKind` rasterised by the `resvg` version gpui already locks, on the
  image worker, into the same BGRA frame as a raster — ADR-0261:
  `docs/adr/0261-iteration-116-an-svg-is-an-image.md`.
- The reveal window is the visible run, not the painted overdraw band; a wholly offscreen caret row
  forces the index-based landing — ADR-0262:
  `docs/adr/0262-iteration-116-the-reveal-window-counts-visible-rows.md`.
- Keyboard navigation keeps the projection, retries after layout and starts its travel from the key
  handler — ADR-0263: `docs/adr/0263-iteration-116-keyboard-navigation-reveals-the-caret.md`.
- The reveal is one retargetable pixel travel: a new press adds its distance, a re-measured frame
  replaces the remainder, and an unpainted row is estimated from the nearest painted one — ADR-0264:
  `docs/adr/0264-iteration-116-the-reveal-is-a-retargeted-travel.md`.
- `Fn`+arrows are the platform's `pageup`/`pagedown`/`home`/`end`: the page keys reuse the viewport
  page turn and leave the caret alone; Home/End move to the source line edge — ADR-0265:
  `docs/adr/0265-iteration-116-fn-arrows-are-page-and-line-keys.md`.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just check-compile` | passed | Workspace check in 29.67 s. |
| `just fmt-check` | passed | After the final comment edit. |
| `just clippy` | passed | `-D warnings`, all targets and features. |
| `just test` | passed | 904 app tests plus every crate and doc test; 0 failures. |
| `just audit-source` | passed | `SUMMARY: PASS=1027 FAIL=0`. |
| `scripts/i18n_catalog.py --check --coverage` | passed | Every catalog covers all 1006 message ids. |
| `scripts/project_version.py --check` | passed | `0.1.0-116`. |
| `plugins/markdown-cleanup/just build` | passed | `dist/markdown-cleanup.wasm` rebuilt with the new break spelling. |
| Live debug-bridge probe — caret follow | passed | On `scroll-lab7.md` (120 paragraphs, 700 px viewport) every crossing animated in both directions at 260 ms and at 45 ms press cadence; the caret row stayed at `743..772` going down and `72..101` going up, with no dropped press (ADR-0264 evidence). |
| Live debug-bridge probe — Fn chords | passed | `pagedown`/`pageup` moved the viewport a screenful with the caret unchanged (`caret 2702`) and Page Up returned to the exact previous `scroll_top`; `home`/`end` moved the caret to the line edges (`2699 → 2636 → 2701`) and `shift-home` selected `[2701, 2636]`. The probe dispatches the same named keystrokes macOS produces for `Fn`+arrows. |

**Pre-existing errors** (existed before the iteration, verified on the base commit):
- None. The working tree was clean at `eea066d`.

**Fixed errors and their regression tests** (test failed before the fix):
- A `.svg` target resolved to `None` — `a_target_that_names_no_decodable_image_resolves_to_nothing`,
  now asserts a resolved file source.
- The MD009 guard demanded a backslash — the guard now demands two spaces; the cleanup tests changed
  with the behaviour.
- The reveal landed only after a second or third `↓` — the new landing assertion and the visible-run
  window.

## Commands

```bash
# build
just check-compile
bash ./scripts/cargo_toolchain.sh --run build -p inkvault-app --locked

# tests and gates
just fmt-check
just clippy
just test
just audit-source
bash ./scripts/run-python.sh scripts/i18n_catalog.py --check --coverage
bash ./scripts/run-python.sh scripts/project_version.py --check

# the sample plugin
cd plugins/markdown-cleanup && just build
```

**Manual verification** (remaining pointer-only steps; the keyboard steps below were already run
through the debug bridge):

1. Run `./target/debug/inkvault --debug-bridge 7433 <vault>` with a note that contains several
   paragraphs and a long fenced block, and open the note.
2. Click into the code block's body: the `−` and `+` controls appear beside COPY; press `+` and
   confirm every line of the block grows, not just the fence. Move the caret to prose and confirm the
   controls disappear.
3. In Settings → Editor, turn "Wrap long lines in code blocks" off; confirm the long line clips and a
   two-finger horizontal swipe pans the block while vertical swipes still scroll the note.
4. Press `↓` until the caret crosses the bottom edge; the line that left the viewport must be back on
   screen on that same press, and the movement must be animated. Hold `↑`/`↓` and confirm the
   viewport follows continuously instead of jerking. Press `Fn+↑`/`Fn+↓`: one screenful, caret
   untouched. Press `Fn+←`/`Fn+→`: the caret goes to the line start/end.
5. Run the Markdown cleanup on `hard  \nbreak`; expect the same two spaces, no blank line, and a
   second run that changes nothing.
6. Open `media/diagram.svg` from the tree (format badge `SVG` visible before the ⋯) and insert
   `![](media/diagram.svg)` in a note; both must render.
7. Select a word and press `Cmd+Shift+`` (Russian layout: `Cmd+Shift+ё`); the word is wrapped in
   backticks. With no selection, a pair is inserted at the caret.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Clicking the `−` / `+` controls, the wrap checkbox and a tree row from a script | The bundled probe implements pointer clicks for Windows only, and macOS accessibility permission is not granted, so no synthetic click is possible here. | `tools/ux-probe/ux_probe.py` `click()` refuses on non-Windows hosts. |
| Physical `Fn`+arrow presses | The probe dispatches the exact named keystrokes macOS produces for the chord (`pageup`/`pagedown`/`home`/`end`, confirmed in `gpui-pre-macos`'s event translation), but it cannot produce a hardware `Fn` press itself. | `crates/app/src/ui/window/mod.rs::on_key_down` handles the named keys; probe results in the verification table. |

## Notes for the next iteration

- The code-block pan and the SVG tab still need a pointer pass; the caret follow and the Fn chords
  are covered by the live probe.
- An SVG's text uses the machine's fonts, not the note's configured ones. That is correct for a
  standalone file, but worth remembering if a diagram looks different from the renderer that made it.
- The cleanup now writes trailing spaces that other editors may trim on save; the trade is recorded
  in ADR-0260.
- `code_block_scroll_x` is not persisted and is not reset when the caret leaves a block; if a reader
  turns wrapping back on, the stale offset is clamped to zero by the reading clamp.
