# ADR-0293: Iteration 125 — wrapped caret reveal, rename drag, grouped platform undo, link shortcut, SVG import, find fields, scrollbar freeze and formula geometry

- Status: Accepted
- Date: 2026-12-23
- **Refines:** ADR-0290 (grouped undo, one caret reveal rule), ADR-0292 (in-flight landing),
  ADR-0104 (visual-row scrollbar mapping), ADR-0067 (direct scrollbar drag).

## Context

Eleven reader-visible fixes were reported for iteration 125. The common thread in several of
them is that a decision looked at a block or a source span instead of the thing the reader sees:
a wrapped block's bounds instead of the caret's row, `selection.end` instead of the focused caret
side, the raw source width instead of the rendered formula, or a measured block height that changed
while the reader was dragging. The link shortcut also had to respect the existing `Cmd/Ctrl+K`
case-transform chord prefix: plain `Cmd+K` is already armed by `chord.rs` for `Cmd+L`/`Cmd+U`,
so binding a command to it would break case transforms.

## Decision

- **D1 — grouped platform typing.** `EditorAdapter::replace_platform_input(range, text)` routes
  single-character inserts at the caret through `replace_impl_with_group` with
  `UndoGroupKind::Insert`. The existing 1.2 s coalesce window is capped by
  `UNDO_GROUP_MAX_AGE = 2 s`, so continuous typing splits at least every two seconds. Newline,
  paste, selection edits, cursor movement, composition and undo/redo still break the group.
- **D2 — Markdown link shortcut on `Cmd/Ctrl+Shift+K`.** `InsertMarkdownLink` is bound to
  `cmd-shift-k` / `ctrl-shift-k` with an Edit menu item. With a selection and a clipboard URL it
  inserts `[label](url)` with the caret after `)`; a selection without a URL gets `[label]()` with
  the caret inside `()`; a selected URL or a clipboard URL alone gets `[](url)` with the caret in
  the label; nothing gets `[]()` with the caret in the label. URLs must be one line, contain no
  whitespace, be at most 2048 bytes and use a known scheme or `www.`. Plain `cmd-k` / `ctrl-k`
  stays unbound in the keymap; `crates/app/src/ui/window/chord.rs` keeps its chord prefix test.
- **D3 — caret reveal for wrapped blocks and edited keys.** `reveal_active_caret` uses the shaped
  caret delta for a block whose captured height exceeds 1.5 shaped line heights (and for blocks
  taller than the viewport), instead of replacing the delta with a whole-block reveal. All edited
  keys queue the post-layout reveal, not only Enter. While a landing tween owns the viewport the
  reveal pass yields (`CaretReveal::Moved`) rather than measuring mid-animation frames, so a paste
  causes one wave of correction.
- **D4 — sidebar filter follow.** Replacing, deleting or clearing the sidebar filter calls
  `follow_sidebar_after_filter_change`; with follow enabled it expands the tree ancestors of the
  active file and requests `SidebarReveal` with `RevealStrategy::CentreIfOffscreen`.
- **D5 — rename drag selection.** Both the tree and flat rename lanes record a `RenameDragState`
  (`file_id`, surface, anchor, layout) on mouse down. One window-level pointer listener,
  installed once from `WorkspaceWindow::render`, extends the selection through
  `apply_rename_pointer_drag` while the button is held and ends the drag on release, including
  outside the field. Click, double/triple click, Shift-click, arrows, Home/End and clipboard
  routing are unchanged.
- **D6 — scrollbar height freeze per gesture.** `EditorScrollHeightFreeze` snapshots each block's
  measured height when an editor scrollbar drag or track-click animation starts, pinned to the
  gesture generation; unmeasured blocks stay pinned to the row estimate. `editor_block_height`
  reads the snapshot for the gesture, so async formula/image measurement cannot re-map progress
  to a different pixel offset mid-gesture. The snapshot is released when the gesture ends, and
  the next gesture uses settled heights.
- **D7 — formula cover and block row.** `inline_formula_bleed_sides` now skips the `$`/`$$`
  delimiters when inspecting the neighbours of the Math span, restoring the horizontal cover bleed
  next to whitespace so source ink cannot protrude beside the SVG. `formula_band_px` and the block
  row give display formulas their raster height in both reading and non-reading modes, with a
  floor of one line and the existing 4-line cap. **Limitation:** inline formulas are still drawn
  centered in their source span; true reflow to the rendered width is not implemented, so some
  horizontal slack remains when the source and the picture differ in width. Raw-source mode shows
  the source normally because the projection emits no inline Math runs when the global flag is on.
- **D8 — validated SVG import.** `inline_image` validates SVG through `usvg`/`resvg`
  (`svg_dimensions`, `rasterize_svg_rgba`, `decode_data_uri_image`). `ImageIngestFormat` gains
  `Png` and `Svg`: `Auto`/`Svg` keep an SVG vector for `media/` and base64 (`image/svg+xml`);
  `Png`/`Webp`/`Jpeg` rasterise the SVG at the media or preview ceiling. A pasted
  `data:image/svg+xml;base64,...` URI opens the paste prompt; literal plain-text paste still
  inserts the raw string. Clipboard/file SVG is accepted only after validation; malformed SVG
  is refused.
- **D9 — find fields.** `find_state::move_caret_by` extends from `focused_caret()` so
  `Shift+Left` after a reversed selection selects one character. `render_find_field` lays the
  value out as one `StyledText` run and paints selection/caret quads from character advances, so
  caret and selection changes do not reflow the field text.

## Alternatives considered

- **Bind link insertion to `Cmd/Ctrl+K`.** Rejected: plain `Cmd+K` is the armed prefix for the
  existing `Cmd+L`/`Cmd+U` case transforms; a binding there would break that chord. `Shift+K`
  does not conflict with any existing binding.
- **Never use the measured height in the scrollbar mapping.** Rejected: tall image/formula rows
  need their real height for progress inside the block to match the screen. Freezing per gesture
  keeps correctness for the gesture without the mid-gesture jumps.
- **Reflow inline formula paragraphs through a custom segment layout.** Deferred: the editor's
  caret/selection/find/table mapping assumes one `TextLayout` per block and the cost is not
  justified by the remaining visual slack; the source-ink bleed and block formula height are
  fixed now and the limitation is recorded.
- **Rely on the OS image decoder for SVG.** Rejected: the inline-image worker only decodes
  raster formats, and accepting malformed SVG would fail later as an "unavailable preview".

## Consequences

- Undo steps for typed text are bounded to roughly two-second bursts; pastes and selection edits
  stay single steps.
- `Cmd/Ctrl+Shift+K` inserts links in Markdown documents only, while plain `Cmd+K` keeps case
  transforms working.
- SVG files can be copied to `media/` unchanged or rasterised to PNG/WebP/JPEG; base64 can stay
  vector or become a raster preview. Invalid SVG is rejected at the paste prompt.
- Scrollbar drag/animation no longer jumps when formula/image heights settle; the thumb reflects
  frozen heights during the gesture and settled heights afterwards.
- Source-audit guard `PY125A` pins the platform-input grouping, link keymap/chord separation,
  wrapped-block reveal gate, rename pointer listener, scrollbar freeze, SVG import helpers and
  find-field caret/layout behavior.
