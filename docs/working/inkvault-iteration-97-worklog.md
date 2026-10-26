# Iteration 97 worklog — the frontmatter is an annotation, the images are the right colour and the right size, the header name hands the keyboard back, and a second window never opens fullscreen

**Date:** 2026-10-26
**Baseline:** `177b12b` (iteration 96). The worktree started clean (`git status` empty).
**Status:** complete — every gate green; the report is
`docs/iteration_reports/inkvault-iteration-97-report.md`.

## 0. The task, split into checkable items

The reader's message carries seven items. Item 1 arrived with a reference document
(`tmp/обс-маркдаун-спецификации-1.md`) describing Obsidian Flavored Markdown, and item 3 arrived with
two screenshots (`tmp/portrait-ink.png`, `tmp/portrait-obsidian.png`) and one sample note
(`~/Desktop/1212/фото-ген-2.md`). Item 7 arrived mid-iteration with a third screenshot
(`tmp/obsidian-image.png`).

| # | Item | Done when |
|---|---|---|
| 1 | A leading `---` … `---` block is drawn as an annotation, not as body text | A note that starts with `---` on its own first line and closes with `---` (or `...`) on a later line draws those lines as a distinct annotation block; a `---` anywhere else stays a thematic break; an unterminated opening `---` is ordinary text |
| 2a | The timed auto-commit alert is translated | The sentence a `CommitAll` produces is built on the UI thread from `tr(…)`; the worker returns what happened, not a sentence |
| 2b | `git available` in the top bar is translated | The label is a `tr(…)` id present in `ru.json` |
| 3a | Images are not blue | The bytes handed to gpui are BGRA, which is what `RenderImage` documents and what the sprite atlas uploads |
| 3b | Images are not tiny | The height ceiling is a readable-column-relative number rather than a fixed 420 px, and the width is still capped by the column |
| 3c | "Save into media/" actually lands local files | The media directory is chosen so `relative_link` can always resolve it from the note; the failure modes are covered by a test |
| 4 | Clicking the virtual filename after using the sidebar filter takes the keyboard | The rename lane releases every filter field, on both the "begin rename" and the "rename already in flight" click paths |
| 5 | `Enter` on the virtual filename puts the caret at the start of the note | `Enter` on the `Header` surface behaves like `Tab`: commit, then focus the editor body at offset 0 |
| 6 | A second window never opens fullscreen | `RESTORE_FULLSCREEN` is `false`; `MainWindowState.fullscreen` is still written and read, but not applied |
| 7a | Clicking an image does not hide it | The caret on an image's source line reveals the source **above** the image and keeps the image |
| 7b | An image row carries `⤢` (expand) and `</>` (source) controls on hover | `⤢` opens the fullscreen viewer; `</>` pins the source strip for that line |
| 7c | A fullscreen image viewer exists | An overlay that fits the image to the window, closes on `Escape` and on a click outside the image |

## 1. Initial repository state

- Branch `main`, commit `177b12b`, `git status` clean, stash empty.
- Toolchain is not on PATH: `export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`.

## 2. Code map

### Item 1 — frontmatter

- `crates/core/src/display_map/builder.rs` — `source_lines`, `classify_fenced_code`,
  `build_visual_block`. This is where a line becomes a `VisualBlock`. **The defect lives here**: nothing
  classifies a leading `---` block, so `line_text_style("name: x")` answers `Body` and the block is drawn
  as prose. `non_prose.rs` already has a `frontmatter_end` scanner, but it is private to the spelling
  module and it answers a byte offset, not a block classification.
- `crates/core/src/display_map/model.rs` — `VisualBlock`, `TextStyleId`. A new field or a new style id is
  the choice to make.
- `crates/app/src/ui/editor_block.rs` — `color`, `font_px`, `line_height_px`, `prepare_with_document_language`.
  Every `TextStyleId` arm must be answered here or the build fails, which is the desired property.
- `crates/app/src/minimap/worker.rs` — `MinimapInkKind` mapping, also exhaustive over `TextStyleId`.

### Item 2 — i18n

- `crates/app/src/git/command.rs` — `CommitOutcome::notice()` builds `"Committed all Git changes"`.
- `crates/app/src/git/worker.rs` — `GitResult::Changes { notice: Option<String> }`, the channel the
  sentence travels on.
- `crates/app/src/ui/window/git.rs` — `maybe_auto_commit_git` (the timer) and the handler that shows the
  notice verbatim.
- `crates/app/src/ui/window/mod.rs:19429` — the `"git available"` label.
- `crates/app/assets/locales/ru.json` — 656 entries at baseline.

### Item 3 — images

- `crates/app/src/inline_image.rs` — `decode_image_bytes` (RGBA today), `InlineImageCache::apply_result`
  (`RenderImage::new`), `fetch_remote_image`, `image_fetch_args`.
- `crates/app/src/ui/window/editor_render.rs:1189-1196` — `max_height = 420.0 * ui_zoom`.
- `crates/app/src/ui/window/image_prompt.rs` — `start_image_localise` builds `media_dir` from
  `self.vault.root.native`; `crates/app/src/image_media.rs` — `localise`, `relative_link`.

### Items 4 and 5 — the virtual filename

- `crates/app/src/ui/window/editor_render.rs` — `render_inline_title_block`, both click branches.
- `crates/app/src/ui/window/mod.rs` — `begin_rename_on`, `release_filter_fields`, `focus_filter`,
  `handle_rename_key` (`enter` / `tab`), `commit_rename`, `focus_editor_body_start`.

### Item 6 — fullscreen

- `crates/app/src/bootstrap.rs` — `main_window_options`, `persist_main_window_state`,
  `prepare_and_open_auxiliary`.

### Item 7 — image UX

- `crates/app/src/ui/window/editor_render.rs:1179-1249` — the image row.
- `crates/app/src/ui/editor_block.rs` — `standalone_image`, `PreparedBlock`, `PreparedImage`.
- `crates/app/src/ui/window/overlays.rs` — where a full-window overlay is drawn.

## 3. Hypotheses and checks

| # | Hypothesis | How it was checked | Result |
|---|---|---|---|
| 3a | The blue cast is an R↔B swap, not a decode error | `gpui-0.2.2/src/assets.rs` documents `RenderImage` as "in BGRA format" and `as_bytes` hands the frame's raw buffer to the sprite atlas; `decode_image_bytes` produces RGBA via `to_rgba8`. Skin (high R) reading as blue is exactly a swap; white stays white under a swap, and the screenshot's white shirt stays white | **confirmed** |
| 3a | The fix is at the decoder, not at paint | every image row reads `InlineImageState::Ready { image }` from one cache, so one swap at decode covers editor rows, and the minimap atlas is a separate rasteriser that already writes its own bytes | confirmed by reading `apply_result` |
| 3b | The image is small because of a fixed 420 px height ceiling | `editor_render.rs:1190` `let max_height = 420.0 * ui_zoom;`, then `image_scale = min(w/nw, h/nh, 1.0)`; the sample is 500×643, so the height term binds and the width comes out ~327 px | **confirmed** (measured: 500×643 from the real file) |
| 3c | The remote fetch works | ran the app's exact `image_fetch_args` with `curl` against all three URLs of the sample note: `200`, 60 380 / 35 582 / 123 145 bytes, all decodable JPEG | **fetch is not the defect** |
| 3c | The scan finds all three targets | replicated `scan_network_images` over the note: 3 targets, no stray fence | **confirmed** |
| 3c | The link can fail to resolve when the note and the media dir sit under different roots | `relative_link` returns `None` unless the two paths share a *normal* component; `media_dir` is `self.vault.root.native/media` while `note_dir` is the note's own folder, and an external/mirror note lives outside that root | **confirmed by reading** — this is the one provable way "saved nothing, still remote" happens |
| 4 | The filter keeps the keyboard because its focus is a bool, not a focus handle | `SidebarFilterState.focused` gates the root key handler (`mod.rs:6283`); `focus_filter` sets it and `release_filter_fields` clears it; the editor body's `on_mouse_down` releases it, the inline title's does not and also calls `stop_propagation` | **confirmed** |
| 5 | `Enter` never focuses the editor | `handle_rename_key` sets `focus_editor_after_commit` only in the `tab` arm; `commit_rename` calls `focus_editor_body_start` only when that flag is set, and the editor's own cursor is at the origin only until something moves it | **confirmed by reading** |

## 4. Work plan

- [x] 1. Frontmatter classification in the display map + an app-side annotation style
- [x] 2. `git available` and the auto-commit notice through `tr`
- [x] 3. BGRA bytes, a column-relative height ceiling, a resolvable media directory
- [x] 4. Release the filter fields when the rename lane takes the keyboard
- [x] 5. `Enter` on the header name focuses the editor at the start
- [x] 6. `RESTORE_FULLSCREEN = false`
- [x] 7. Image row: source above the image, `⤢` viewer, `</>` source pin
- [x] 8. Tests, guards, ADRs, CHANGELOG, report

## 5. Decisions, risks, must-not-break

- **D1 (item 1)** — the frontmatter is a *block classification*, not a renderer heuristic. The renderer
  cannot tell a leading `---` from a thematic break without re-deriving the document's first line, and a
  second derivation is a second answer.
- **D2 (item 1)** — the annotation must stay **editable and visible**, so it is not routed through the
  fenced-code machinery: that machinery hides the fence rows when the caret is elsewhere and gives the
  block a copy button, a line-number gutter and a background, none of which belong to metadata.
- **D3 (item 3a)** — the swap happens once, at decode. `RenderImage` is documented BGRA; the alternative
  (swapping at every paint) would be a second place for the same fact.
- **D4 (item 7)** — the source strip is drawn **in flow** above the image. An absolutely positioned
  overlay was rejected: rows are painted in document order inside one virtualized list, so a row's
  overlay is painted *before* the rows below it and would be covered by their glyphs, and the list's
  height arithmetic is captured at prepaint, so a row that paints outside its own bounds desynchronises
  the scrollbar. The consequence is stated in the report: entering the line grows the row by one text
  line instead of overlaying.
- **Must not break** — the thematic break (`---` mid-document) rendering, the spelling exclusion that
  already treats a leading frontmatter block as non-prose, the code-block chrome, the rename lane's three
  surfaces (tree, flat list, header), and the image cache's content-key coalescing.

## 6. Open questions

- **Q1** — should a *pinned* source strip survive a scroll out of the viewport? Acting on: no. The pin is
  keyed by `(document, line index)` and is dropped when the document changes, which is the same lifetime
  the rest of the per-document view state has.
- **Q2** — should the frontmatter annotation be collapsible? Acting on: no. Obsidian's collapsible
  properties panel is a separate surface with its own state machine; this iteration only has to stop
  drawing metadata as prose.

## 7. Verification log

| Command | Result | Note |
|---|---|---|
| `curl` with `image_fetch_args` against the three sample URLs | passed | 200 / 200 / 200, 60 380 / 35 582 / 123 145 bytes, all JPEG |
| `scan_network_images` replica over the sample note | passed | 3 targets, fence state closed at EOF |

## 8. Step log

- **2026-10-26 03:00** — recon: repository state, the reference document, the three screenshots, the
  sample note, and the code map above. Two items proved to be defects with a named cause (3a, 3b); item
  3c's fetch path proved healthy, which narrowed the remaining candidate to `relative_link`.

- **2026-10-26 03:05** — items 1, 2, 3a-c, 4, 5, 6 code-complete: `markdown/frontmatter.rs` + the
  projection/app wiring; `GitNotice` typed; the BGRA swap; `IMAGE_MAX_HEIGHT_LINES`; `media_directory_for`;
  the rename lane releases on both click paths; `Enter` on the header focuses the editor at offset 0;
  `RESTORE_FULLSCREEN` gated. Core and app suites green.
- **2026-10-26 03:20** — item 7 wired: `lone_embedded_image` feeds one `ImageSubject` per row, the
  revealed row draws the source through the ordinary text path and appends the picture below it, the
  `</>` pin draws the strip over a collapsed row, and the `⤢`/`</>` pill acts on the window. The
  fullscreen viewer lives in `overlays.rs` with `Escape` and the keyboard gate in `on_key_down`.
- **2026-10-26 03:30** — the blink trap: `caret_byte` is gated on `caret_visible`, which is the blink
  phase, so the first draft of the reveal state flickered the picture. `PreparedBlock::caret_here`
  carries the caret's presence instead.
- **2026-10-26 03:35** — the git worker held four more ready-made sentences (*Staged*, *Unstaged*,
  *Reverted*, *Committed staged changes*) that travelled as `GitNotice::Text`. ADR-0192 applied to all
  of them; 6 further ids. `ru.json` 656 → 667.
- **2026-10-26 03:45** — ADRs 0189–0192 written and indexed; the changelog entry; the report.
- **2026-10-26 03:50** — 11 audit guards added, then made non-vacuous by mutation probes (the first
  probe, removing `classify_frontmatter(&mut lines, source)`, passed — the guard asserted the
  definition and not the call). Three pre-existing guards had their anchors repaired: PY64E's region
  ended at the old image branch, PY85F asserted the shape of the replaced `notice()`, and the
  indentation-guide guard's 520-line window no longer covered the grown `render_editor_block`.
- **2026-10-26 03:55** — gates: `fmt --check` pass, `clippy -D warnings` pass (one fix: clippy refuses
  an `assert!` over a constant, so item 6's test asserts the extracted decision function),
  `cargo test --workspace` pass (1161), `source-audit.sh` pass (978). `cargo deny` not installed —
  **not-run**.
- **2026-10-26 05:20** — amendment, reader's correction: the caret on an image line must **not**
  auto-reveal the source. `revealed_image` now requires `source_pinned`; a clicked picture keeps just
  the picture and its controls, and `</>` is the only thing that shows the code. The "preview
  unavailable" row lost its auto-strip too and carries the same `</>` control to the right of its
  label (`toggle_image_source_pin`). PY97I re-anchored to the amended line and to the failed control,
  both mutations caught. ADR-0190 amended in place (the iteration was still uncommitted); report §1
  7a/7b, §2 evidence, §6 checklist and §7 limits updated. Gates re-run: fmt/clippy/tests (1161)/audit
  (978) all green. No new i18n ids — the control reuses `Show source`.
