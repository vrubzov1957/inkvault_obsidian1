# Working document: iteration 116 — code-block chrome, wrapped code, hard breaks, SVG and inline code

> Document status: complete (verification limitation recorded)
> Started: 2026-11-22 · Last updated: 2026-11-22
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1a | A code block's − / + zoom changes the whole block, not only its opening fence row | Every row of one fenced block resolves the same zoom key (the opening fence row); a press on − / + changes the height of the fence *and* body rows; unit test covers the anchor resolver | done | `code_block_group_anchor`; caller lookup by anchor |
| 1b | The − / + controls appear only while the caret is inside that code block | They are drawn only when the block is the active code group (the same condition that reveals its ``` fences); COPY keeps its current always-visible rule | done | `code_block_is_active`; `.when(code_controls_active, …)` |
| 1c | The code font offset defaults to −2 pt instead of 0 | A fresh settings object and a settings file with no field both normalise/read as −2; an explicit stored value is kept; reset button returns to −2 | done | `DEFAULT_CODE_FONT_SIZE_OFFSET`; session tests; reset uses it |
| 2 | Settings: wrap long lines in code blocks, on by default; when off, a long code block scrolls horizontally like a wide table | New persisted `code_block_wrap` setting, default true; both code-block render paths honour it; off ⇒ no wrap and a horizontal offset shared by all rows of one block, wheel gesture follows the table's dominance rule | done | `AppSettings::code_block_wrap`; `code_block_scroll_x`; `clamp_table_scroll`/`table_wheel_claim` |
| 3a | Markdown cleanup fixes hard breaks with two trailing spaces instead of backslash + newline, without adding a blank line | The cleanup engine writes `"  \n"` for a parser-recognised hard break and for the generated Links appendix; a second cleanup pass is a fixed point; tests updated | done | `APPENDIX_LINE_BREAK = "  \n"`; `collect_trailing_whitespace_edits` writes `"  "`; tests updated |
| 3b | Reading mode recognises two trailing spaces and does not glue those lines together | A two-space hard break produces two visual blocks with the trailing spaces hidden; test exists/added and passes | done (verified) | `reading_mode_preserves_commonmark_hard_line_breaks_without_markers`; no change needed |
| 4 | Arrow-down caret movement always scrolls the first row that left the viewport back on screen | The painted window distinguishes painted overdraw from visible rows; a caret row below the fold is revealed on the next arrow press, not two presses later; unit test for the landing rule | done | `editor_painted_window` visible run; offscreen caret forces coarse; new landing assertion |
| 5 | Image files show a format badge (PNG/JPG/SVG/WEBP…) at the right of the tree row, left of the ⋯ menu, always visible; flat list unchanged | A tree row whose node is an image carries a muted format label; the label is not hover-gated; flat rows have none; test pins the labels | done | `image_format_label`; tree actions row; file_tree test |
| 6 | SVG files open in the image tab and render inline as `![](file.svg)`, like PNG | `.svg` classifies as an image node in plain and encrypted vaults; the shared decoder rasterises SVG to BGRA; inline row and image tab both show it; tests cover classification and decoding | done | `ImageKind::Svg`; scanner/storage mappings; `looks_like_svg`/`decode_svg_bytes`; two app tests |
| 7 | Inline code: Cmd+Shift+` (and the Russian-layout equivalent Cmd+Shift+ё key) wraps the selection or inserts `` at the caret | Keymap binds `cmd-shift-\``, `ctrl-shift-\``, `cmd-shift-§`, `ctrl-shift-§` and the empty-key spelling to `ToggleInlineCode`; the existing action already wraps/inserts; bindings pinned by a keymap test and documented | done | `keymap.rs`; `the_inline_code_chord_is_the_block_chord_with_shift`; README row |
| 8 | Iteration hygiene | Manifest 116, ADR(s), CHANGELOG, worklog, report; gates green; report passes `check_report.py` | in progress | manifest/ADRs/worklog done; changelog/report/gates pending |

## 2. Initial repository state

- Branch `main`, HEAD `eea066d` (“fix(app+git+i18n+build+docs+audit): a find hit you can see, and
  JSON that travels (iteration 115)”).
- `git status --porcelain`: empty. Stash: empty.
- Manifest iteration 115; `scripts/project_version.py` prints `0.1.0-115`. This iteration moves it to
  116.
- Toolchain pinned at `1.99.1`; cargo is resolved by `scripts/cargo_toolchain.sh`; recipes in
  `Justfile` (`just check-compile`, `just fmt-check`, `just clippy`, `just test`, `just audit-source`).
- Recon: Rust workspace with `crates/app`, `crates/core`, `crates/markdown-cleanup`,
  `crates/plugin-runtime`, `crates/search-index`; plugins in `plugins/`; docs in `docs/`.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/app/src/ui/window/editor_render.rs` | Editor row rendering, code chrome, image rows | Code zoom buttons gated by active block; code row wrap/no-wrap; horizontal offset shift and wheel claim | app tests; live probe |
| `crates/app/src/ui/window/editor_shaping.rs` | Pure shaping/geometry helpers | Add code-group anchor resolver and active-group predicate | unit tests |
| `crates/app/src/ui/window/mod.rs` | Workspace state, render loop, code zoom map | Key zoom by group anchor; track code scroll offsets; wire new flags into the row | app tests; `just clippy` |
| `crates/app/src/ui/window/table_layout.rs` | Wide-table horizontal scroll arithmetic | Reuse the clamp/claim rules for code blocks (no duplicate maths) | existing table tests + new code tests |
| `crates/core/src/session.rs` | Persisted `AppSettings` | `code_font_size_offset` default −2; new `code_block_wrap` bool default true; normalisation | core session tests |
| `crates/app/src/ui/window/settings.rs` | Settings window | Reset returns to the code default; add the wrap toggle | app tests; i18n coverage |
| `crates/markdown-cleanup/src/lib.rs` | Markdown cleanup engine | Hard-break spelling `"  "`; appendix line break `"  \n"`; tests | crate tests |
| `crates/core/src/display_map/builder.rs`, `crates/core/tests/display_map_golden.rs` | Reading-mode projection | Confirm two-space hard breaks produce separate blocks (existing test) | golden tests |
| `crates/app/src/ui/window/editor_scroll.rs` | Reveal arithmetic | Distinguish painted overdraw from visible rows in the landing rule | unit tests |
| `crates/app/src/ui/window/mod.rs` (tree row) | Sidebar tree row | Image-format chip before the ⋯ menu | app test for the label helper |
| `crates/core/src/vault/model.rs`, `scan.rs`, `storage/*` | Image classification | Add `ImageKind::Svg` and `.svg` mapping | core tests |
| `crates/app/src/inline_image.rs` | Shared image decode worker | Rasterise SVG with `resvg` into BGRA; accept `.svg` extension | app tests |
| `crates/app/src/keymap.rs`, `crates/app/src/keys.rs` | Key bindings | Bind `Cmd+Shift+` variants to `ToggleInlineCode` | keymap tests |
| `Cargo.toml`, `crates/app/Cargo.toml` | Manifest | Iteration 116; `resvg` pinned to the version gpui already locks | `project_version.py --check`; `cargo tree` |
| `README.md`, `CHANGELOG.md`, `docs/adr/`, `docs/iteration_reports/` | Documentation | Hotkey table, reader-visible changelog, ADRs, report | `check_report.py`; source audit |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | Zoom is stored per `(document, visual row)` and read with the row index, so pressing + on the opening fence changes only that row | `adjust_code_block_zoom` keys by `index`; the render loop reads `code_block_zoom[(document_id, index)]` for every row | Confirmed by code: each row has its own index | confirmed |
| H2 | The zoom controls are drawn unconditionally because they sit in the COPY control cluster, whose `copy_range` is always `Some` for an opening fence | `code_block_copy_range` returns a range for every opening fence; the buttons are nested inside that branch | confirmed | confirmed |
| H3 | Wrap is a hard-coded `.whitespace_normal()`; no setting exists | `rg whitespace_normal crates/app/src/ui/window/editor_render.rs`; `AppSettings` has no wrap field | only the code row uses it unconditionally | confirmed |
| H4 | The cleanup engine rewrites a hard break to `\` and writes `\\\n` in the appendix | `APPENDIX_LINE_BREAK`, `collect_trailing_whitespace_edits` replacement | confirmed | confirmed |
| H5 | Reading mode already handles two trailing spaces | `reading_hard_break_marker` counts >= 2 spaces; golden test `reading_mode_preserves_commonmark_hard_line_breaks_without_markers` | passing test | confirmed; only verify |
| H6 | Arrow reveal treats painted overdraw as visible, so a row just below the fold is declared settled | `EditorPaintedWindow` records the painted run including overdraw; `unpainted_row_landing` returns `None` for any index in that run | confirmed in code; the new landing assertion and the visible-run window pin it | confirmed |
| H7 | SVG is absent from the scanner and the decoder extension list | no `ImageKind::Svg`; `DECODABLE_IMAGE_EXTENSIONS` lacks `svg`; `resvg 0.46.0` is already in the lock via gpui | confirmed | confirmed |
| H8 | `ToggleInlineCode` already wraps/inserts and is bound to Cmd+Shift+C only | `apply_markdown_wrap("`")`, `toggle_markdown_wrap`; `keymap.rs` | confirmed | confirmed |

## 5. Work plan

- [x] Step 1 — worklog and code map.
- [x] Step 2 — code-block zoom: group key, active gating, tests.
- [x] Step 3 — default −2 and `code_block_wrap` setting with reset/toggle.
- [x] Step 4 — no-wrap rendering and shared horizontal scroll.
- [x] Step 5 — cleanup hard-break spelling and tests; confirm reading mode test.
- [x] Step 6 — caret reveal overdraw fix and tests.
- [x] Step 7 — tree image badge and test.
- [x] Step 8 — SVG classification, decode and tests.
- [x] Step 9 — inline-code key bindings and documentation.
- [x] Step 10 — fmt, compile, clippy, tests, audit, i18n: all green. The live probe is blocked by a
  locked macOS session and is recorded as a limitation.
- [x] Step 11 — manifest 116, ADRs, CHANGELOG, README, report and memory files.

Markers: `[ ]` not started · `[~]` partial (state what remains) · `[x]` done

## 6. Decisions, risks, must-not-break

- Decision: the code zoom key is the block's **opening fence row index**, because that row is where
  the controls live and every body row can resolve it from the contiguous code run.
- Decision: reuse the wide-table horizontal-scroll rules (`clamp_table_scroll`,
  `table_wheel_claim`) for code blocks instead of a second gesture rule; the reader explicitly asked
  for the table's behaviour.
- Decision: the − / + visibility follows the active code group (the same `active_code_group` the
  projection uses to reveal the fences). COPY remains always visible, as before.
- Risk: adding `ImageKind::Svg` changes an enum serialised in session/vault snapshots; every match
  must be updated and older snapshots must still load (new variant is additive).
- Risk: `resvg` rasterisation is CPU-heavy and must stay on the image worker, never the UI thread.
- Risk: turning wrap off changes row heights; scroll offsets measured under the old setting must be
  clamped, which the code-scroll clamp does on read.
- Must not break: CT-13 table horizontal scroll, find centring, reading-mode Markdown folding,
  image paste/compression, encrypted-vault storage classification, Git media/LFS routing.

## 7. Open questions

- Question: should the wrap toggle also hide when the code block is short? → no: it is a setting for
  all code blocks; a short block simply never overflows.
- Question: does the Russian layout need `cmd-shift-ё` itself? → cautious option: bind the
  Command-empty spelling (`cmd-shift-`) exactly as `Cmd+§` already does, plus `cmd-shift-§`; `ё`
  cannot reach the keymap while Command is held (ADR-0062).

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-11-22 | `python3 .../repo_recon.py .` | passed | clean tree, HEAD `eea066d` |
| 2026-11-22 | `cargo check -p inkvault-app --all-targets` | passed | finished in 9.45 s after the editor-shaping test duplicate was removed |
| 2026-11-22 | `just check-compile` | passed | workspace, all targets, 29.67 s |
| 2026-11-22 | `just fmt-check` | passed | after the final comment edit |
| 2026-11-22 | `just clippy` | passed | `-D warnings`; fixed `field_reassign_with_default` in `svg_options` |
| 2026-11-22 | `just test` | passed | 901 app tests plus every crate and doc test, 0 failures; one stale `.svg` expectation updated |
| 2026-11-22 | `just audit-source` | passed | `SUMMARY: PASS=1025 FAIL=0`; MD009 guard updated and BGRA conversion refactored into `pixels_to_bgra` for the single-swap guard |
| 2026-11-22 | `scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1006 ids |
| 2026-11-22 | `scripts/project_version.py --check` | passed | `0.1.0-116` |
| 2026-11-22 | `plugins/markdown-cleanup/just build` | passed | rebuilt `dist/markdown-cleanup.wasm` |
| 2026-11-22 | live debug-bridge probe (port 7433) | not completed | the host session is locked (`IOConsoleLocked = Yes`, `CGSSessionScreenIsLocked = Yes`, `loginwindow` frontmost); the window paints only on a forced resize (`frames: 0` before, `1` after) and captures no rows, so no reveal or click can be observed |

## 9. Step log

- 2026-11-22 — recon complete; code map, eight hypotheses and the design decisions recorded.
- 2026-11-22 — items 1–9 implemented: block-scoped zoom with caret gating, −2 default, wrap setting
  with shared horizontal scroll, two-space hard breaks, visible-run reveal, tree format badge, SVG
  decoding through resvg, and the Shift chord.
- 2026-11-22 — gates green (`check-compile`, `fmt-check`, `clippy`, full `test`, `audit-source`,
  i18n, version); the plugin wasm was rebuilt.
- 2026-11-22 — live probe attempted and blocked: the macOS session is locked, so the debug window
  paints no frames and captures no rows. Snapshots gained `caret_row`, viewport top/bottom,
  `code_zoom`, `code_scroll_x` and `code_block_wrap` so the check can be repeated in one command once
  the machine is unlocked. The report records the limitation and marks the result PARTIAL for that
  reason only.

## 10. Correction pass — keyboard navigation after the reader's second report

The reader tested the first fix and reported that arrows still walked the caret off screen: the first
press past the fold moved one line, abruptly, and later presses left the viewport behind entirely.
Typing and wrap-driven reveals had always worked. A live probe on the debug channel reproduced it
(the caret reached `target 45` while `scroll_top` stayed at `5.8`).

Four causes, each sufficient on its own:

1. `sync_reveal_to_active_cursor` dropped the projection on every line change, and the arrow handler
   asked `reveal_active_caret` for `current_projection()` in the same frame. It was `None`, so no pass
   could name the caret's block. The projection cache key already includes the reveal line, so the
   eager drop was pure loss; it is gone, and the render rebuilds the map from the key.
2. The reveal travel was queued for `tick`, one `EVENT_PUMP` (32 ms) later, while macOS repeats an
   arrow key about every 33 ms. A held key could replace the request before the pump ever started it.
   The arrow paths now call `start_pending_editor_scroll_tween(cx)` from the key handler.
3. The anti-restart guard looked only at the queued request; the running task had already taken it.
   The deferred pass then re-requested the same landing and cancelled the running tween. The window
   now remembers `editor_scroll_tween_landing` (and `editor_scroll_tween_delta`).
4. After those, one press nudged a line through the shaped pass and the next jumped several blocks
   through the index landing (visible on a note whose lines alternate with blank lines). Navigation
   now has one rule: a block that is not wholly inside the viewport's **fully visible** run lands by
   index, one block per crossing, margin zero, animated; a fully visible block does nothing; a block
   taller than the viewport keeps the shaped correction. The shaped correction is animated too, via
   the new `EditorScrollRequest::pixel_delta`, and the deferred pass asks the navigation question when
   `pending_caret_reveal_navigation` is set.

Live evidence (debug bridge 7433, `scroll-lab5.md`, 120 one-line paragraphs separated by blank lines):
40 presses at 250 ms landed the caret at row `739..768` every time and advanced `scroll_top` by
exactly one block per press from the fold onward; three bursts of 30 rapid presses each left the caret
row at `739..768` with the target inside the window (e.g. target 106, window 83..107). Before the fix
the same probe froze at `scroll_top 5.8` while the caret walked to target 45.

Gate note: `just clippy`, `just test` (901 app tests) and the new source-audit guard
`Iteration 116 arrow navigation keeps the projection and retries the caret reveal` pass.

## 11. Second correction — the crossing itself animates

The reader confirmed the behaviour was stable but reported that the crossing almost never *animated*:
the first press past the fold moved abruptly. Cause 4 above had replaced the block-sized jump with an
index landing, but a landing is a source-line target, so the frames it interpolates through were
collapsed onto the same block boundary and the whole travel read as one step on the final frame.

The architecture now has one navigation answer with two back ends:

- The caret's row was painted (the normal case): `minimal_reveal_scroll_delta` returns the exact
  pixels by which the row overflows the viewport, and that number travels as
  `EditorScrollRequest::pixel_delta`, applied as cumulative differences of the app's eased curve.
- The row was not painted yet (a block the arrow just materialised): the index landing against the
  fully visible window, unchanged.
- A row taller than the viewport: the shaped pass, unchanged.

The edit path keeps its raw `scroll_by`, because an edit is a correction under the character being
typed, not a travel. The deferred follow-up still asks the navigation question, and navigation-specific
`margin_rows = 0`.

Live evidence (debug bridge 7433, `scroll-lab6.md`, 60 one-line paragraphs separated by blank lines,
700 px viewport): the first crossing (`press 20`) and every crossing after it produced intermediate
scroll offsets of the eased curve — `(0, 0.0) → (0, 4.97) → (0, 6.0)` for the first and
`(2, 0.0) → (2, 20.71) → (2, 24.97) → (2, 25.0)` for the steady state — with the reveal marker
reporting a pixel delta (`{"line": 0, "landing": null}`) rather than a landing. Upward crossings animate
the same way (`(6, 4.29) → (6, 0.03) → (6, 0.0)`). Sample cadence 6 ms plus probe round-trip, so the
intermediate frames are under-sampled; they exist on the wire, not just in the log.

Unit test: `a_measured_navigation_row_travels_the_minimal_distance_that_reveals_it` pins inside ⇒ 0,
cut bottom ⇒ positive, cut top ⇒ negative, wholly outside ⇒ the same minimal rule, and the degenerate
inputs (zero-height viewport, inverted row, NaN) ⇒ 0, plus the contrast with `coarse_reveal_scroll_delta`
declining a cut row.

## 12. Third correction — one travel, retargeted, in both directions

The reader confirmed stability but reported the animation itself: `↓` mostly jumped, and `↑` animated
only the first crossing. The probe showed both mechanics:

- Downward, a press that landed inside the previous 9-frame tween cancelled it after two frames and
  started a fresh curve; a "same distance" guard dropped some presses entirely. The motion was a
  sequence of curve heads, not one scroll.
- Upward, the row above the viewport is **never painted** (gpui only renders from the logical top
  forward; the leading overdraw is measured, not rendered), so `target_row` was `None` and every
  crossing fell back to an index landing, whose first frame is the whole block.

Everything now goes through one `EditorRevealTravel` — line, signed remaining pixels, generation —
driven by a loop that applies 40% of the remainder every 14 ms. `retarget_reveal_travel` decides what a
new request means: the same line (the deferred pass re-asking) replaces the remainder, a new line (an
arrow press) adds its distance. An unpainted row is estimated from the nearest painted row in the
direction of travel, and the next frame's exact measurement replaces the estimate.

Live evidence (debug bridge 7433, `scroll-lab7.md`, 120 one-line paragraphs, 700 px viewport):

- Presses at 260 ms, downward: every crossing produces the curve `14.5 → 21.19 → 23.59 → 24.46` px
  while `travel.remaining` falls `10.4 → 3.8 → 1.4 → 0.5`.
- The same note upward: `(91, 9.02) → (91, 3.26) → (91, 1.19) → (91, 0.32)` with remaining
  `-9.0 → -3.2 → -1.2 → -0.6`, and the caret row ending at `72..101`.
- Bursts of 18 presses at 45 ms, from a caret already at the fold, moved the position every ~70 ms in
  both directions (longest gap 73 ms, one frame of tick latency), with the caret row pinned at the
  viewport edge (`743..772` down, `72..101` up) and no dropped press.

Unit tests: `a_reveal_travel_is_retargeted_by_the_caret_line_and_never_restarted` pins the same-line
replace / new-line add rule, and `a_reveal_travel_applies_a_fraction_of_its_remainder_each_frame` pins
monotone convergence without overshoot, the nine-frame feel, and degenerate input. ADR-0264 records
the decision; the source audit gained guards for both helpers.

## 13. Added task — Fn+arrows are the platform page and line keys

The reader asked for the two laptop chords macOS users expect: `Fn+↑`/`Fn+↓` page the viewport
without moving the caret, and `Fn+←`/`Fn+→` move the caret to the start/end of its line.

Reading GPUI's macOS event translation settled the mechanism: AppKit reports those chords as the
function-key code points, and GPUI maps them to the key names `pageup`, `pagedown`, `home` and `end`.
There is no `fn` modifier to bind, so the handlers are on the named keys.

- `pageup`/`pagedown` call the existing `page_editor_viewport`, the same measured screenful the
  on-screen page controls take, and stop propagation before every caret handler. The probe confirms
  the caret is untouched: `caret 2702` before and after, `scroll_top` moving a screenful per key and
  returning exactly to `(110, 16)` on Page Up.
- `home`/`end` are arms of the editor's own key match, so they inherit the navigation contract (reveal
  budget, reveal travel, preferred-column reset). The caret moves to the source line edge via the new
  `EditorAdapter::move_line_edge`, built on `line_span`; `Shift` extends the selection instead of
  collapsing it. The probe: from `2702`, three `left` presses reach `2699`; `home` moves to `2636`,
  `end` to `2701`, `shift-home` selects `[2701, 2636]`.
- Both names were added to the IME-finishing list and to the keys whose propagation the editor stops,
  so a function-key code point cannot reach the text input as a character.

Tests: `home_and_end_move_the_caret_to_its_source_line_edges` (line edges, terminator not a column,
Shift extension, the unterminated last line) and the source-audit guard `Iteration 116 Fn arrows page
the viewport and move to the line edge`. ADR-0265.

