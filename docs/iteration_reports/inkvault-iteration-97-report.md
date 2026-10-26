# Iteration 97 report — the annotation at the top of a note is an annotation, the pictures are the right colour and the right size, and an image row keeps its picture

**Date:** 2026-10-26
**Baseline:** `177b12b` (iteration 96). The worktree started clean (`git status` empty); everything below
is uncommitted.
**Status: SUCCESS** — all seven reader items are implemented and every native gate is green. Three
claims cannot be proven on this host and are recorded as **manual checks for the reader** (§6): the
colour of a photograph on screen, the appearance of the two image controls and the fullscreen viewer,
and the sentence the timed auto-commit toast shows in a Russian interface. Each needs a running
window; everything else is pinned by a test, a mutation-probed source guard, or a measurement (§2).

## 1. What the reader asked for, and what happened

| # | Reader item | Outcome |
|---|---|---|
| 1 | A leading `---` … `---` block must be drawn as an annotation, the way Obsidian and Sublime draw it — "это не обычная линия разделитель посреди строки, а именно очерчивает границы аннотации и работает только когда определённый паттерн строго в начале файла" | Fixed, as a **block classification**, not a renderer heuristic (ADR-0189). The rule that decides it lived in a private spelling scanner answering a byte offset, and nothing in the projection asked it anything, so `name: x` was body text and the closing `---` was a rule. `markdown/frontmatter.rs` owns the rule once; the spelling exclusion and the display map both ask it. `TextStyleId::Frontmatter` is a new style every exhaustive match must answer, so a forgotten arm is a compile error. Four golden tests pin the block, the thematic break, the reveal and reading mode. |
| 2a | The timed auto-commit toast is untranslated | Fixed structurally (ADR-0192). `CommitOutcome::notice()` composed `"Committed all Git changes"` inside a module with no interface; the sentence existed as a literal no `tr()` ever saw, which is why `--coverage` (which reads `tr(…)` call sites) was 100% and the reader still saw English. The command now answers `GitNotice`, and the window builds the sentence arm by arm — including its LFS variant. |
| 2b | `git available` in the top bar is untranslated | Fixed the same way as any label: `tr("git available")`, id in the catalogue. |
| 3a | Images are blue | Fixed, and the cause is one line of plumbing (ADR-0191). gpui's `RenderImage` is documented "in BGRA format" and the atlas samples `bgra8unorm`; the decoder produced RGBA and handed it over. Nothing failed — red and blue were read in each other's places, which is why skin went blue and every white stayed white. The swap happens once at decode; a known-answer test encodes a one-pixel red PNG and requires `[0, 0, 255, 255]`. |
| 3b | Images are too small | Fixed. The height ceiling was a fixed `420.0 * ui_zoom` — fourteen text lines — so a 500×643 portrait was drawn at ~327 px while Obsidian drew the same file at its natural size. The ceiling is now `IMAGE_MAX_HEIGHT_LINES = 24.0` **body lines**, so it follows the reader's zoom *and* typography; the width is still capped by the readable column. The scale is a pure function with tests that name both ceilings. |
| 3c | "Save into media/" did not download local copies | Fixed. The fetch path was proven healthy first (`curl` with the app's own args: `200` on all three sample URLs, 60 380 / 35 582 / 123 145 bytes, all decodable JPEG), and `scan_network_images` was replicated over the note: 3 targets. The defect was downstream: the media directory was always `<vault>/media`, which a note outside the vault root cannot reach, so `relative_link` answered `None` and the note kept its remote addresses. `media_directory_for` now picks the note's own `media/` when the vault's is unreachable. |
| 4 | After using the sidebar name filter, clicking the virtual filename leaves typing going to the filter | Fixed on **both** click paths. The filter's focus is a `bool` no `window.focus` releases, and the inline title's press stopped propagation before the editor body could release it. `begin_rename_on` releases the fields, and so does the "rename already in flight" branch, which never reaches `begin_rename_on` at all. |
| 5 | `Enter` on the virtual filename must go to the start of the note, not the end | Fixed. `Enter` on the `Header` surface now sets `focus_editor_after_commit`, exactly what `Tab` has always done there; the tree and flat-list surfaces keep a plain commit, because the reader is still in the sidebar. |
| 6 | A second window opens fullscreen; keep the mechanism but hide it behind a disabled constant | Done. `RESTORE_FULLSCREEN = false` gates the decision through `remembered_bounds_are_fullscreen`; the state is still written and still read. A test asserts the *decision*, because clippy refuses an `assert!` over a constant and an assertion the build cannot run is a comment. |
| 7a | Hovering and clicking a picture must not show code that hides it | Fixed by re-deriving the picture from the line (ADR-0190). The projection is unchanged on purpose — a caret on the line must yield editable source text, and the image run genuinely is not there. `lone_embedded_image` asks the projection's own rule of the raw line, and the row keeps drawing the picture. **Amended before the commit, on the reader's correction:** the caret alone does *not* turn the source strip on — a clicked picture keeps just the picture and its controls, and only `</>` shows the code. `revealed_image` is therefore `standalone_image.is_none() && image_subject.is_some() && source_pinned`. The state that keeps the picture painted is `PreparedBlock::caret_here`, "the caret is in this row" *regardless of the blink*: `caret_byte` is gated on the blink phase and would have flickered the picture twice a second. |
| 7b | `⤢` opens a fullscreen viewer, `</>` temporarily shows the source above the picture without hiding it | Done. Both controls live in a pill on a fixed dark scrim (the pill is on a photograph in every palette); the pill stops the press so it cannot move the caret. `</>` pins the strip, keyed by `(document, block)` and dropped on a document change. A failed preview ("предпросмотр недоступен") carries the same `</>` control to the right of its label — no auto-revealed code there either; the code is one press away. |
| 7c | A fullscreen image viewer | Done. Fit to the window, never enlarged, closed by `Escape`, by a click outside the picture and by its own `×`. It holds the decoded frame, not a target string, so it never has to fetch or decode anything after the reader opens it, and a scroll that carries the row out of the virtualised window cannot close it. |

## 2. Evidence and measurements

| Claim | How it was checked | Result |
|---|---|---|
| 3a is an R↔B swap, not a decode error | `gpui-0.2.2/src/assets.rs` documents `RenderImage` as "A cached and processed image, in BGRA format"; `as_bytes` hands the frame's buffer to the atlas, which samples `bgra8unorm`. Skin (high R) reading as blue is exactly a swap; the screenshot's white shirt stays white under a swap | **confirmed** |
| the swap is in the right place | one cache feeds every image row and the viewer, so one swap at decode covers all of them; the minimap rasterises its own bytes | confirmed by reading `apply_result` |
| 3b's numbers | the sample file is 500×643; `min(w/nw, h/nh, 1.0)` with the old `max_height = 420` binds on height and yields ~327 px | **confirmed** (measured from the file) |
| the new ceiling does not bind on that portrait | `image_display_scale(500, 643, 700, line_height × 24) == 1.0`, and the same call with `420` returns `420/643` — both pinned by a test | **confirmed** |
| 3c's fetch path is healthy | `curl` with the app's own `image_fetch_args` against all three sample URLs | 200 / 200 / 200, 60 380 / 35 582 / 123 145 bytes, all JPEG |
| 3c's scan finds every target | `scan_network_images` replicated over the note | 3 targets, fence closed at EOF |
| the annotation rule is derived once | `non_prose.rs`'s `frontmatter_end` now delegates to `frontmatter::block_line_count`; no other file in the workspace contains a second derivation | guarded (PY97A, PY97B) |
| the caret does not flicker the picture | `PreparedBlock::caret_here` is derived from `caret_byte.is_some()` *before* the `caret_visible` gate, which is the blink phase | guarded (PY97I) |
| the caret alone cannot reveal the source | `revealed_image` requires `source_pinned`; the amendment's mutation probes removed the pin term and renamed the failed preview's control — both caught | confirmed (probed) |
| the i18n layer covers the new labels | `--check` and `--coverage` over `ru.json` | **667 / 667**, both green |

## 3. Changed and new files

| File | Change |
|---|---|
| `crates/core/src/markdown/frontmatter.rs` | **new** — `block_line_count`, `part_at`, `FrontmatterPart`; three tests |
| `crates/core/src/markdown/{mod,non_prose}.rs` | the module is exported; the spelling exclusion delegates to it |
| `crates/core/src/display_map/{builder,model,mod}.rs` | `SourceLine.frontmatter`, `classify_frontmatter`, fence/table skips, `TextStyleId::Frontmatter`, reading-mode branch, `LoneEmbeddedImage` + `lone_embedded_image` |
| `crates/core/tests/display_map_golden.rs` | 7 new tests: 4 frontmatter, 3 lone-embed |
| `crates/app/src/ui/editor_block.rs` | `Frontmatter` in every style match; `PreparedBlock::caret_here` |
| `crates/app/src/minimap/worker.rs` | `Frontmatter` → `MinimapInkKind::Muted` |
| `crates/app/src/inline_image.rs` | the BGRA swap at decode; the known-answer test |
| `crates/app/src/image_media.rs` | `media_directory_for` + its test |
| `crates/app/src/ui/window/image_prompt.rs` | the prompt picks a directory the note can link against |
| `crates/app/src/ui/window/editor_render.rs` | `ImageSubject`, the `picture` closure, the revealed row, the control pill, `image_display_scale`, `show_source`/`source_pinned` params, 2 scale tests |
| `crates/app/src/ui/window/overlays.rs` | `ImageViewer`, `render_image_viewer`, `open`/`close`, `toggle_image_source_pin` |
| `crates/app/src/ui/window/mod.rs` | `image_viewer` / `image_source_pin` state, `IMAGE_MAX_HEIGHT_LINES`, the viewer in the overlay stack, `Escape` and the keyboard gate, `show_source`/pin wiring, `tr("git available")` |
| `crates/app/src/git/{worker,command,mod}.rs` | `GitNotice` with `AutoCommit` / `StagedPath` / `StagedCount` / `Reverted` / `Committed` / `Text` |
| `crates/app/src/ui/window/git.rs` | `git_notice_sentence`, arm by arm, all through `tr` / `tr_args` |
| `crates/app/src/bootstrap.rs` | `RESTORE_FULLSCREEN`, `remembered_bounds_are_fullscreen`, its test |
| `crates/app/assets/icons/code.svg`, `assets.rs`, `icons.rs` | the `</>` glyph, registered and whitelisted |
| `crates/app/assets/locales/ru.json` | 656 → **667** entries; 11 added, none altered |
| `docs/adr/0189…0192`, `docs/adr/README.md` | four new decision records, indexed |
| `docs/working/inkvault-iteration-97-worklog.md` | the iteration's memory, kept current |
| `scripts/source-audit.sh` | 11 new guards; two anchors repaired after the code they read moved |

## 4. Important decisions

- **ADR-0189** — the annotation is a block classification derived once from the document, not a
  renderer heuristic, and not routed through the fenced-code machinery: it must stay editable and
  visible, and it must not grow a copy button, a gutter or a background.
- **ADR-0190** — the picture is not the projection's to remove. The renderer re-derives it from the
  line through the projection's own rule, and the source strip is drawn **in flow** above it: rows
  paint in document order inside one virtualised list, so an overlay would be painted before the rows
  below it and their glyphs would cover it, and the list's height arithmetic is captured at prepaint.
  The cost is stated: entering the line grows the row by one text line instead of overlaying.
- **ADR-0191** — the frame handed to gpui is BGRA, swapped once at decode, because the decoder is the
  only door.
- **ADR-0192** — a worker answers with what happened and the window puts it into words. Applied to
  every notice the git worker sends, not only the auto-commit one: the panel's *Staged* / *Unstaged* /
  *Reverted* / *Committed* sentences were literals too, and they are now typed values translated arm
  by arm (6 further ids).

## 5. Checks

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | **pass** |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **pass** |
| `cargo test --workspace --locked` | **pass**, 1161 tests, 27 suites |
| `bash scripts/source-audit.sh` | **pass**, 978 guards |
| `cargo deny` | **not-run** — not installed on this host |

New tests this iteration: 4 frontmatter golden tests, 3 lone-embed golden tests, the BGRA
known-answer test, `media_directory_for`'s test, 2 image-scale tests, the fullscreen-gate test, and
the typed-notice test — 12 in all.

Mutation probes prove the new guards non-vacuous: the frontmatter call removed (caught), the BGRA
swap removed (caught), a literal notice reintroduced (caught), the filter release removed (caught),
`RESTORE_FULLSCREEN = true` (caught), `revealed_image` forced false (caught), the close tip
untranslated (caught), the code-font arm removed (caught), the ceiling constant inlined (caught),
the media-directory chooser bypassed (caught).

Two pre-existing guards needed their anchors repaired, and only their anchors: PY64E read the region
up to the old image branch (`} else if let (Some(image_meta)`), which the `picture` closure replaced,
and PY85F asserted the *shape* of `CommitOutcome::notice()` (`(false, _) => None`), which ADR-0192
replaced with a typed answer. PY85F's intent — a tick that stages nothing says nothing — is kept as
an assertion on the new `then_some` form, and its keeper test is unchanged. The indentation-guide
guard's 520-line context window was sized when `render_editor_block` was 500 lines; the function is
now ~1300, so the window is 1200 and the two needles it looks for are unchanged.

## 6. Build, run and manual verification

```
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo run -p inkvault-app
```

Three things need eyes on a running window, because they are about pixels and sound, not structure:

1. **A photograph is the colour it was encoded with.** Open `~/Desktop/1212/фото-ген-2.md`; the
   portrait must have warm skin and a warm wall. The known-answer test proves the byte order; only a
   human can say the picture *looks* right, because a channel swap that is fixed correctly is
   indistinguishable from one that was never wrong in a synthetic image.
2. **The image row's controls and viewer.** Hover a picture: the pill must be legible over the
   picture; `⤢` must fill the window with the picture and close on `Escape`, on a click outside, and
   on its `×`; clicking the picture itself must keep the picture and show **no** code; `</>` must show
   the raw line above the picture and survive moving the caret away, and `</>` again must hide it.
3. **The timed auto-commit toast is Russian.** Wait for the timer with unsaved changes; the toast
   must read «Все изменения Git зафиксированы» (and «…; медиафайлы ушли в Git LFS» when media went
   through LFS).

## 7. What was not done, and the limits of what was

- **The "floating preview that does not push content down" is not implemented.** The reader's item 7
  ends with a nuance this report has to be honest about: in Obsidian, while the reader *types* an
  `![…](…)` line, a preview appears under the field and does not move the lines below it, and the
  settled state only arrives when typing ends. The state machine — the picture alone while the caret
  is on the line, source only by pin — is implemented (§1, item 7a, as amended); the *floating* is
  not. The pinned strip is in flow, so pinning it grows the row by one text line. An overlay was
  rejected on documented grounds (ADR-0190): rows paint in document order inside one virtualised list
  and the list's height arithmetic is captured at prepaint, so a row that paints outside its own box
  would be covered by the rows below it and would desynchronise the scrollbar. Doing it properly
  means painting the preview in a later phase than the rows — a window-level overlay anchored to the
  row's painted bounds, which are one frame stale by construction (the frame is usually one turn
  stale). That is a real piece of machinery, not a tweak, and it deserves its own iteration with its
  own report.
- **The controls are always visible, not hover-only.** gpui 0.2.2 has no `visible_on_hover`, and the
  row elements are not rebuilt while the document and revision are unchanged, so a hover flag would
  have to re-splice every visible row on every enter and leave. An `opacity(0)` pill would keep its
  hit box and quietly eat presses in the picture's top-right corner. The pill is therefore always
  drawn — quiet on its scrim, brighter under the pointer — which also makes it honest about being a
  control.
- **An embed inside a sentence is still a text replacement.** Only a whole-line embed is a picture
  row, because that is the projection's own rule and ADR-0190 takes the rule from the projection
  rather than widening it. Widening it is a decision about the visible-byte mapping, not a rendering
  tweak.
- **The pin is keyed by block index.** An edit above the pinned line moves the pin to a different
  line; it is a transient reading aid, dropped on a document change, not a document property.
- **`cargo deny` was not run** (not installed), and the two plugin crates were not re-tested because
  no file in them changed. Both are reported as `not-run`, not as passing.
- **The Russian copy is one translator's reading.** «Подготовлено: {path}» follows the panel's own
  «Подготовленные изменения»; the 11 new strings should get a second Russian speaker before they are
  considered final.

## 8. What the next iteration should know

- **`PreparedBlock::caret_here` and `caret_byte` are different facts.** `caret_byte` answers "where
  is the caret *and* is the blink on"; `caret_here` answers "is the caret in this row". Anything that
  must hold still while the caret blinks reads the second, and anything that draws a caret reads the
  first.
- **A row is built by one closure per shape.** `render_editor_block`'s image picture is a closure
  because the row is built twice — collapsed and revealed — and a `Div` cannot be cloned. A future
  row type that needs two shapes should follow that pattern rather than clone elements.
- **The git worker's notice enum is closed.** A new notice has to be added to `GitNotice` *and*
  answered by `git_notice_sentence`; the compile error is the reminder, and the audit guard rejects a
  `Some("` literal in either module.
- **`lone_embedded_image` is the projection's rule, asked again.** If the projection's image rule
  ever changes (say, to allow an embed beside a task marker), that helper changes with it *because it
  calls the projection*, not because someone edited it — and `the_same_line_names_the_same_target_
  whether_or_not_the_caret_is_on_it` is the test that holds the two together.
- **The audit's context windows are sized to the functions they read.** `gq -A520` was enough for a
  500-line `render_editor_block` and is not enough now. A guard that reads a growing function should
  either widen deliberately, as this iteration did, or read the function through
  `window_source.py`'s body extraction, which PY64E already does.
