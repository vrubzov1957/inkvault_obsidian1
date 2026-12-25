# Changelog

## Iteration 130 — display-targeted SVG and raster rasters, CPU + GPU cache budget, GPUI 0.3.16 — 2026-12-25

- **SVG at display size.** SVG diagrams rasterise at `display size × DPR` with a 64 px width
  bucket (rounding down when ≥ 98 % is kept), keeping the declared logical size for layout. A
  wider column or zoom lazily re-rasterises visible diagrams once per bucket on the background
  worker while the old raster stays on screen (no flicker). ADR-0298.
- **CPU + GPU cache budget.** `INLINE_IMAGE_CACHE_MAX_BYTES` is 64 MiB with a 128 MiB combined
  CPU + GPU estimate (1.25× GPU overhead for gpui 0.3.9 `etagere` padding); rasters drawn in the
  current frame are protected from eviction; other documents' rasters are evicted first and
  inactive documents expire after 15 s; `Failed` entries retry after 30 s; the file cache key
  includes `(mtime, len)` (2 s memo); worker channels shrink from 8 to 4.
- **Raster photos.** Images up to ~100 MP (16384 px per side) now decode instead of failing over
  16.78 MP; big photos downscale to the display box with `fast_image_resize` (Bilinear, pure Rust)
  after `into_rgba8()` (no clone), and keep their source logical size.
- **GPUI 0.3.16 and Rust 1.100.0.** `gpui-pre`/`gpui-pre-platform` move from `=0.3.9` to `=0.3.16`
  (dedicated textures for large tiles, automatic release of inactive GPU image tiles), `resvg`
  follows to `=0.49.0` (no duplicate SVG engine), and the pinned toolchain/MSRV move from
  `1.99.1`/`1.99` to `1.100.0`/`1.100` because `gpui-pre-macros 0.3.16` uses `str::trim_prefix`
  stabilised in Rust 1.100.
- **Crash fix.** Opening a note with inline images aborted the app with `RefCell already borrowed`
  (`editor_render.rs`): the cache lookup's `if let` scrutinee held the `RefMut` into the body,
  where the lazy-refresh check borrowed the cache again. The lookup and refresh now share one
  borrow; `source-audit.sh` (`PY130A`) guards the pattern.
- **Deferred:** parsed `usvg::Tree` cache and a macOS ImageIO fast path are documented as future
  optimisations in ADR-0298 and the iteration report.

## Iteration 129 — locked split tabs, caret-independent embeds, table find navigation, ignored-file dimming — 2026-12-25

- **Tab lock in split tabs.** A locked tab now refuses changing the file of any pane (tree,
  palette, history, Read Aloud) and shows `Tab is locked — unlock it first`; switching focus between
  panes stays allowed and opening a new tab still works. Model navigation and history have
  backstops. ADR-0297.
- **Caret-independent wikilink embeds.** `![[…]]` stays a rendered image when the caret touches it
  (no source swap), Left from its right edge steps to its start, the `</>` control shows the source
  strip without hiding the picture, inline math still reveals, and global Source mode shows raw
  Markdown only.
- **Find/replace navigation in tables.** Table rows resolve their painted per-cell geometry for
  find visibility and centring, and a find replacement cancels the queued caret reveal, so
  next/previous/replace-and-next land on the hit and do not jump back to the table top.
- **Complete, stronger Git-ignored dimming.** One off-thread `git check-ignore --no-index --stdin`
  batch dims ignored folders, their descendants, globs and nested `.gitignore` matches in flat and
  tree lists. A derived `text.ignored` theme role blends `text_muted` toward the sidebar ground
  (darker on dark themes, lighter on light themes), overridable via `text.ignored`, with no
  per-frame blending cost.

## Iteration 128 — formula scripts, reveal, i18n, Nexus/Rex themes, image zoom, Git copy menus — 2026-12-24

- **Formula scripts and baseline alignment.** LaTeX is normalised before parsing (`{}` before a
  leading `^`, `_` or `'` outside `\text{…}`), so `$^\circ\text{C}$` and `$^\circ$` render in
  rows and tables. Formula rasters carry a baseline fraction from the TeX box; the overlay aligns
  them to the surrounding text baseline inside a clamp. ADR-0296.
- **Formula width fitting.** Inline placeholders now use a byte-exact bounded beam search, and a
  collapsed picture keeps its natural width when the placeholder undershoots by ≤3 px, fixing tiny
  `\rightarrow` and right-hand gaps after `170 мН` / `I_{sp} = 2500 с`. U+034F is measured.
- **Caret reveal.** A painted row is recognised as wrapped from its own line height even when the
  shaped pass is stale, so a visible continuation row no longer scrolls to the block top; cut and
  Markdown formatting commands route through `platform_edit_applied` and reveal the caret.
- **Localisation.** Empty tab title uses `tr("New tab")`; the macOS app menu and Dock menu are
  installed after `set_language` and rebuilt when Settings changes language.
- **Markdown code blocks.** Strong/emphasis scans are removed from `markdown_highlights`, so
  `_stage16_` inside filenames and `n_name_m` stay literal in fenced code while prose emphasis is
  unchanged.
- **Nexus/Rex themes and Settings.** Imported 41 Rex and 3 legacy Nexus themes with tab/contrast
  invariants adapted and registered; Appearance uses horizontal preview rails (live `Aa`, terminal
  and colour dots); Settings navigation rows get coloured gradient SVG icon tiles from Nexus.
  Horizon is the first card in both rails, and a rail consumes its wheel gesture so reading it
  does not scroll the Settings page vertically.
- **Image viewer zoom and pan.** Wheel zoom (up enlarges, down shrinks), `−` / percentage / `+`
  corner controls, reset-on-percentage and localized tooltips; bounds 0.1–8.0 relative to fit.
  When the picture overflows the viewport, left-drag pans it within the margin: an open hand
  cursor shows it can pan and a closed hand appears while dragging; dragging out to the backdrop
  does not close the viewer.
- **Git preview copy menus.** Right-clicking a Git changes row or Git history row opens the copy
  menu at the pointer with "Copy relative path" / "Copy commit hash".

## Iteration 127 — HiDPI SVG and formula rasters, logical image size — 2026-12-24

- **Logical image size, HiDPI samples on the decode worker.** `InlineImageState::Ready` now stores
  the logical CSS size while the BGRA buffer carries `96 * dpr` samples per CSS pixel. `decode_svg_bytes`
  rasterises SVG at up to 2× device scale with a 4 MiB per-image raster budget, and `render_formula_png`
  uses 144 DPI on 1× displays and 192 DPI on Retina; the worker divides back to CSS size so no layout
  site changes on a display change. `FORMULA_DISPLAY_SCALE` is removed from the layout rules and
  `T_{max}`-style formulas stay sharp as well as SVG diagrams. The window's scale is published to
  the worker through one atomic only when it changes (monitor move, display settings); the cache is
  cleared and stale in-flight results are rejected on that event. The paint hot path adds one float
  compare per shell frame, and raster photos are untouched. ADR-0295.
- **SVG header sniffing on raw bytes.** `looks_like_svg` checks the 4 KiB prefix as bytes instead of
  `std::str::from_utf8`, so a Cyrillic label split across the 4096-byte window no longer misroutes a
  valid SVG to the raster decoder as "preview unavailable"; regression test
  `svg_is_recognised_when_sniff_window_splits_utf8`. Two outdated README doc guards were removed
  from `scripts/source-audit.sh` (committed separately as `c1df0ea`).
- **Reader's project diagrams.** Unified the schoolboy Starlink note to stages 11–24 with a single
  `media/project_schoolboy_starlink/` folder, grouped the TRD and mix diagrams under
  `media/project_schoolboy_trd/` and `media/project_schoolboy_trd_mix/`, and extracted the 25 bare
  SVG diagrams of the base projects note into `media/project_schoolboy_base/` with embeds. All 82
  diagrams have doubled declared `width`/`height` (viewBox unchanged) and an explicit `#F8FAFC`
  light background so they render crisp and non-transparent in both the new and installed builds.

## Iteration 126 — inline formulas reflow to their rendered width — 2026-12-23

- **Inline formula reflow.** A collapsed inline formula (picture rasterised, caret not touching
  the formula) now replaces its Math run text with a byte-preserving, unbreakable placeholder
  sized to the rendered picture width. Paragraphs wrap around the rendered formula instead of
  reserving the LaTeX source width, so `$\rightarrow$` arrows and other short commands no longer
  leave large side gaps and a long command no longer wraps as source across two rows with an
  empty second row. The row still never grows taller than one line, and editing near the formula
  reveals the LaTeX source as before. Formula rows re-prepare when the picture arrives, typography
  changes or the column width changes. Table cells and raw-source mode keep the old presentation
  (tables measure columns from   source text); table-cell formulas reflow the same way and table columns measure rendered formula
  widths instead of LaTeX source. Display formula rows keep their whole-row picture path. Paste
  caret correction was investigated but left unchanged; the remaining two-wave case is recorded
  for a future iteration. ADR-0294.

## Iteration 125 — caret reveal, rename drag, grouped undo, links, SVG, find fields and scrollbar freeze — 2026-12-23

- **Caret reveal on wrapped blocks and edits.** A wrapped block uses the shaped caret delta for
  its own visual row instead of revealing the block's top; all edited keys, not only Enter, queue
  the post-layout reveal. A landing tween in flight owns the viewport, so a paste no longer gets a
  second correction wave. ADR-0293.
- **Rename drag selection.** Tree and flat rename lanes extend selection forward and backward with
  the pointer held, including outside the field, through a window-level pointer listener. ADR-0293.
- **Grouped platform typing.** Platform input routes single-character inserts at the caret through
  the grouped undo path, capped at 2 s per burst while keeping the 1.2 s pause split. ADR-0293.
- **Markdown link shortcut.** `Cmd/Ctrl+Shift+K` turns the selection or clipboard URL into
  `[label](url)` / `[label]()` / `[](url)` / `[]()` with context-aware caret placement, an Edit
  menu entry and keymap test. Plain `Cmd/Ctrl+K` stays the existing case-transform chord prefix
  (`Cmd+K`, then `Cmd+L`/`Cmd+U`). ADR-0293.
- **Sidebar filter follow.** Editing, deleting or clearing the sidebar filter with follow enabled
  expands and reveals the active file in the filtered view. ADR-0293.
- **Scrollbar height freeze.** Editor scrollbar drags and track-click animations pin block heights
  for the gesture, preventing async formula/image measurements from re-mapping progress and causing
  unanimated jumps. ADR-0293.
- **Formula cover and block row.** Inline formula cover bleed now checks neighbours beyond the
  `$`/`$$` markers so source ink does not protrude beside the SVG; block formula rows take the
  rendered height in both modes (one-line floor, four-line cap). Inline formulas remain centered
  in their source span (no full reflow). ADR-0293.
- **SVG import.** Validated SVG from clipboard, file or `data:image/svg+xml;base64,...` paste opens
  the paste prompt; Save as offers Auto/PNG/WebP/JPEG (and SVG for SVG sources), keeping vector
  `.svg`/`image/svg+xml` or rasterising into `media/` or base64. Invalid SVG is refused. ADR-0293.
- **Find fields.** `Shift+Left` after a reversed selection selects one character, and the find
  field is laid out as one `StyledText` run with painted selection/caret, so caret and selection
  changes no longer reflow the text. ADR-0293.

## Iteration 124 — one reveal rule for paste, and Spotlight mouse selection — 2026-12-21

- **Caret reveal after paste and cleanup apply.** The unified reveal rule keeps its exact minimal
  animated travel for a measured row, but an unpainted target is estimated one row at a time only
  when it is the next row outside the visible window (an arrow crossing). A far unpainted target —
  a multi-line paste, a markdown-cleanup apply — lands once by index through the measured visible
  window and settles on the caret row, instead of repeating one-row corrections until the deadline.
  Stale captured rows and an in-flight landing are no longer re-measured or retargeted. ADR-0292.
- **Spotlight mouse selection.** Dragging in the Cmd+P input now extends the selection forward and
  backward, even when the pointer leaves the field; release ends the drag. The root handlers could
  not see events over the Spotlight card because the card occludes hit testing, so search-field
  pointer drag/release is now serviced by a window-level listener shared with the sidebar global
  search. Click, double/triple click, Shift-click, arrow keys and Cmd+C/V/X/A keep their existing
  routing. ADR-0292.
- **Development harness: paste, drag and Spotlight selection state.** The debug bridge gains `paste`
  and `drag` commands, and `state.spotlight` reports `selection`, `caret`, `drag_anchor` and
  `input_bounds`; the probe CLI and script file expose `paste` and `drag`. ADR-0292.

## Iteration 123 — tab chrome polish, grouped undo, one caret reveal rule, find fixes and split panes — 2026-12-20

- **Split panes inside a tab.** A tab now holds ordered panes side by side, each with a short header
  row and a close cross. The file-list right-click menu has **Open in Split** (current tab); the tab
  title, sidebar highlight and reveal follow the active pane. Inactive panes render through the same
  editor model read-only — same rich rows, typography and width cap, no caret, no keyboard editing —
  scroll with the mouse wheel, show their own scrollbar, and keep their own scroll position when you
  switch between panes. Read Aloud plans, rows and players are keyed per pane, so a
  three-pane tab with two plans shows a player under each of those two panes and none under the third.
  The model has no fixed pane limit; the split entry point applies a soft cap of 8 panes per tab. A
  locked tab locks the pane layout only — the active file in its pane can still change. Session
  persistence keeps panes and loads legacy single-pane sessions. ADR-0290.
- **Undo is grouped and returns the view.** Single-character typing and single-grapheme deletion
  bursts within 1.2 s share one undo snapshot; newline, paste, selection edits, cursor movement,
  composition finish and undo/redo break the group. History depth stays 256. `Cmd+Z`/redo now scroll
  the editor and caret back to the changed place, using the same animated reveal as arrow keys.
  ADR-0290.
- **One caret reveal rule.** Typing, arrow keys and undo all bring the caret row in with the minimal
  travel and no extra margin rows; blocks taller than the viewport keep the shaped sub-cell pass.
  ADR-0290.
- **Find-in-file fixes.** Non-active match outlines now draw inside fenced code blocks like ordinary
  text. Clicking the find field when focus was elsewhere selects all its text; clicking again or an
  arrow key collapses the selection so typing appends or replaces. ADR-0290.
- **Tab chrome and spelling popup.** Speaker, padlock and close icons in the horizontal tab row share
  one 24 px centred box (equal gaps). Every tab label has one fixed text style (active state only
  changes colour and ground), and long names truncate with `…` using the tab's real laid-out width.
  The spelling popup close cross now only dismisses (like `Escape`) instead of applying a correction.
  ADR-0290.
- **One file per tab.** Trying to open a file that a pane of the current tab already shows is
  stopped with a corner notice ("A file can be opened only once in this tab", Russian translated).
  This covers **Open in Split**, tree/palette/link/search navigation and pane back/forward history;
  another tab may still open the same file. ADR-0290.
- **Vertical tabs stay.** The vertical tab list remains a mode of the right pane; its setting and
  Russian localisation state that it is the right pane's vertical tab list, not a second strip.
  ADR-0290.
- **Development harness: split panes and one screenshot path.** The debug bridge's state now reports
  the window identity (pid, title, painted bounds, scale) and every pane of the active tab with its
  own scroll, viewport and painted scrollbar rectangles. New commands open a file in a split,
  activate or close a pane, and aim a wheel at a chosen window position, so the split layout can be
  driven and measured live through the reader's own input paths. Screenshots now go through one
  abstraction (`tools/ux-probe/capture.py`) with a Win32 GDI backend on Windows and a CoreGraphics +
  `screencapture` backend on macOS, instead of a Windows-only branch in the probe; a host that
  cannot capture reports the OS's reason. ADR-0291.

## Iteration 122 — huge vaults open without freezing, indexing reports live, forgotten caches are freed — 2026-12-14

- **Opening a large vault no longer freezes the interface.** File-tree reconciliation was quadratic:
  every old node looked up its replacement with a linear path scan (about 2.9 billion comparisons for
  54k nodes). `VaultTreeSnapshot` now keeps indexed `FileId`/path lookups and reconciliation is one
  linear pass; Quick Open is not re-injected when a reconcile leaves its items unchanged. Sidebar tree
  and flat-file projections plus folder-child counts are cached per snapshot/sort/expansion epoch
  instead of cloning, sorting or recounting all 54k nodes on every frame, and the collapse-all button
  no longer scans the whole tree per frame. ADR-0289.
- **Reopening an already-indexed large vault skips unchanged notes.** Initial indexing now audits
  committed `(mtime, size)` metadata first and reads/upserts only missing or outdated notes; progress
  still advances across every note on a worker thread. Missing notes still take the full read path.
  ADR-0289.
- **Index writes are batched and no longer fail with `database is locked`.** The writer applies its
  drained queue in one transaction (`upsert_many`) with per-document fallback logging, every SQLite
  connection has a 5 s busy timeout, and opening a healthy index/reader applies only connection-local
  pragmas instead of running schema DDL/pragma writes on every open. The 2026-12-14 log had 8,384
  locked upsert failures from the old behavior. ADR-0289.
- **The status bar shows live `Indexing files {indexed}/{total}` in the slot where `Saved` appears.**
  It is translated in Russian (`Индексация файлов …`), updates from `IndexProgress`, and yields to an
  urgent save state so unsaved/conflict feedback is never hidden; `IndexFinished` returns the slot to
  the save label and keeps the completion notice. Supersedes ADR-0055's no-index-readout clause.
  ADR-0289.
- **Forgotten vaults free their derived cache in the background.** Removing a vault from the vault
  manager now spawns `remove_vault_cache`, which validates the cache directory, refuses symlinks and a
  vault still held by a live instance lock (`Busy`), and removes only the derived cache directory
  (SQLite index + WAL/SHM with its FTS body copy, session file, owner record, encrypted derived cache).
  The source vault is untouched, and the cleanup never blocks the UI. ADR-0289.

## Iteration 121 — the scrollbar stops breathing and a short minimap lands where it is clicked — 2026-12-06

- **The editor scrollbar is now a document-wide visual-row scrollbar.** Its length is the viewport's
  share of the document's own wrapped rows, and its position is a continuous point in the same rows;
  per-block spans and a prefix table make the mapping continuous at every block edge. It used to be
  sized from the source lines currently visible and positioned by source-line spans, so scrolling
  past a long soft-wrapped paragraph shrank the thumb, short hard-broken lines grew it again, and the
  thumb crawled through the paragraph and leapt through the lines after it (an ~8× speed change in a
  live measurement). The extent now changes only when the document, the width, the font, the zoom,
  reading mode or code wrapping changes; wheel, keyboard and drag precision are unchanged. ADR-0288.
- **A short minimap click lands where the pointer is.** When the whole document picture fits the
  minimap panel it does not drift, so a press now names the row under the pointer instead of a fraction
  of empty panel below it; a press under the picture goes to the end of the note. Clipped maps keep the
  established scrollbar-position rule. ADR-0288.
- **A scrollbar or minimap press centres the thumb correctly.** The track formula was missing its
  division by the thumb's own travel, which put every press above the pointer on a short document.
  ADR-0288.
- **The thumb and the minimap band reach the bottom exactly and no longer blink there.** The last
  block's bottom padding is counted in the document's visual-row total, the end is reported with one
  row of rounding room, and the position comes from the list's synchronous offset instead of a
  one-frame-old captured row. The thumb now reads exactly `1.0` at the document's end and stays there
  under further wheel ticks, with no missing scrollbar. ADR-0288.
- **The thumb no longer steps a few times a second at the slow tail of a scroll.** It was a laid-out
  box, and GPUI snaps boxes and quads to a device pixel, so its top moved in 0.5 logical px jumps while
  `progress` moved continuously. The editor thumb is now painted as a filled capsule path (paths are
  scaled, not snapped) inside the track's canvas, with the box kept only as the hitbox; on the live
  long-note probe every slow wheel tick moved the painted top by a new fraction, with no repeated
  position. ADR-0288.
- **A cold scrollbar or minimap click no longer lands inside the wrong row.** The visual-row mapping
  estimated a block no frame had painted as **one** row tall, although its height argument is the
  whole block; a click while the landing block was still unpainted therefore distributed the offset
  over a single row's height. It now estimates `row_height * span` (the same estimate the extent
  already assumed) through `editor_block_height`, and the source-unit paths keep the per-line metric.
  ADR-0288.
- **Pointer presses on the scrollbar and minimap are now testable on macOS.** The debug bridge's
  `click` command dispatches a real move/press/release pair at a logical window point through
  `Window::dispatch_event`, and the state snapshot reports the painted track and thumb rectangles
  (plus the hover flag) so a probe can aim at them. The track jump, the minimap jump and the hover
  transition were exercised live on the long fixture. ADR-0288.

## Iteration 120 — Read Aloud plans and rows belong to tabs — 2026-12-06

- **Read Aloud is now per tab.** Opening the row in one tab no longer shows it in every tab, and
  switching tabs no longer pauses the plan that was playing. Every tab keeps its own plan, its own
  chunk position in the player row and its own text highlight; the same note open in two tabs has two
  independent plans. There is still one audio pipeline, so starting playback in another tab pauses
  the previous plan at its chunk and leaves it resumable. `×` removes only that tab's plan, `−` only
  that tab's row, and closing a tab forgets both. Tab speakers are grey for any tab with a plan and
  accented only for the plan that is audible; the status-bar speaker opens the audible plan's tab.
  ADR-0286.
- **A tab's state glyphs no longer eat the click.** The speaker and padlock inside a tab are painted
  as part of the label's click target, so left-clicking them activates the tab and right-clicking
  them opens the tab menu, exactly as clicking the name or the empty tab surface does. ADR-0287.
- **The Wasmtime line takes its patch security release.** `wasmtime` and `wasmtime-wasi` move from
  `48.0.8` to `48.0.11`, which clears the December 2026 component/Cranelift/RustSec batch; the named
  ignores for the previous batch are removed because this patch fixes them too. ADR-0282.

## Iteration 119 — per-file audio plans, a host-owned cleanup notice and a real release path — 2026-12-04

- **Every note keeps its own Read Aloud plan.** Starting a plan in another tab no longer destroys the
  first one: the reader's note stores its immutable plan and the chunk it was paused on, a tab
  speaker marks it, and returning to the note restores it paused. Only one plan plays at a time;
  pressing Play on another plan pauses the one in the background. ADR-0281.
- **Changing a tab's file asks before dropping its audio plan.** If the note in the tab has a plan,
  a modal names the plan and offers “Change file” (remove that plan, then navigate) or “Cancel”.
  A locked tab never shows the question because the lock already refuses the change. The status-bar
  speaker still goes straight to the note whose audio is playing. ADR-0281.
- **A cleanup result is announced in one language.** The notice after applying a transform is now
  host text, built from the edit count; the plugin's English summary and the “one Undo step” tail no
  longer leak into the Russian UI. ADR-0280.
- **The version is `0.1.<iteration>`.** `0.1.119` replaces `0.1.0-119` in the binary, the packaging
  scripts, the About panel and the release tag; the patch number and the iteration must agree.
  ADR-0278.
- **The release pipeline publishes a real release.** Manual dispatch prepares the version, runs the
  macOS/Windows/Linux gates and builds, then publishes tag `0.1.119` (no `v`) with the iteration's
  CHANGELOG section as the release description and the three portable packages as assets. ADR-0279.
- **The dependency policy runs again.** `cargo deny check` had drifted behind the plugin platform and
  the 2026-12 advisory batch; `url`, `async-executor` and `pin-project-lite` take their compatible
  fixes, internal path edges carry versions, and every remaining pinned-runtime advisory is listed
  with the migration that will remove it. ADR-0282.
- **Windows fixes found by the release matrix.** Creating an encrypted vault no longer fails with
  `SyncIncomplete` (the flush used a read-only handle), the bundled Hunspell dictionaries keep
  their checksums across a checkout, and four tests no longer assume Unix separators or paths.
- **A formula no longer covers a bracket written against it.** The source cover's pixel bleed now
  applies only to a side that faces whitespace, so `($\sum |I + iQ|^2$)` keeps both parentheses
  while a spaced formula still hides the LaTeX fringe. ADR-0283.
- **The README now says how to install a release.** It names the macOS, Windows and Linux archives,
  gives the launch steps, and includes `xattr -dr com.apple.quarantine /Applications/InkVault.app`
  for the ad-hoc macOS package; the checksum commands are beside them.

## Iteration 118 — an honest diff thumb, real cleanup edits, longer rules and per-vault views — 2026-12-04

- **The Markdown cleanup preview's scrollbar describes the whole file from its first frame.** The diff
  list used to measure only painted rows, so the thumb started almost full height and then jumped and
  shrank while scrolling. Every unmeasured row now carries the row's own 17 px baseline as a height
  hint. ADR-0272.
- **Applying an already-clean file no longer answers “no source change” after a highlighted preview.**
  The cleanup emitted `"  " -> "  "` for the CommonMark hard break it deliberately preserves; no-op
  edits are now dropped before transport, so a clean document produces no preview and no plan.
  ADR-0273.
- **Inline formulas no longer leave a pixel of their LaTeX at the edges.** The source cover extends a
  line-scaled 1–3 px past the measured run, hiding the corner of a leading `\` and the red spell wave
  under it. ADR-0275.
- **A line of four or more dashes is a horizontal rule.** One `is_thematic_break` accepts any run of
  three or more `-`/`*`/`_` with spaces for the display map, the separator command, the row renderer
  and the minimap. The cleanup unifies every spelling to `---`. ADR-0273, ADR-0274.
- **The tab and folder context menus copy a relative path.** A tab menu gained “Copy relative path”,
  and a folder row now offers the same row the file row already had.
- **Typing `*` or `_` over a selection toggles emphasis instead of replacing the words.** Both
  CommonMark delimiters use the existing selection toggle in Markdown notes; bold remains `Cmd+B`.
  ADR-0276.
- **The tree-or-flat Files view can be remembered per vault.** A new Interface setting, off by
  default, stores each vault's own choice in its session and falls back to the app-wide flag.
  ADR-0277.

## Iteration 117 — stable decorations, one code pan, menu owners and underscore italics — 2026-11-26

- **Undo and redo no longer blink the spell-check underlines.** `Cmd+Z` and `Shift+Cmd+Z` move the
  document past the revision the cached ranges described, so the wave vanished until the next system
  pass. The cache is now rebased by the text difference across the history move, exactly as it is
  across typing. ADR-0266.
- **Find hits keep their outline while the note is edited.** An edit advanced the document revision
  but not the match set, which blanked every outline on each keystroke until the find worker answered.
  The set is now rebased with the edit and the active hit follows the surviving match. ADR-0266.
- **The Markdown cleanup preview has a scrollbar.** The complete-file before/after diff now draws the
  app's vertical scrollbar, measured from the list's own extent so wrapped lines cannot make the thumb
  lie. ADR-0267.
- **A code block pans as one block.** With wrapping off, every row used to clamp the shared offset to
  its own width, so only long lines moved and a short line refused the gesture; selecting mixed-length
  lines could stop horizontal scrolling entirely. The block now has one measured pan extent, shared by
  every row and by the wheel. ADR-0268.
- **An element keeps the hover ground while its context menu is open.** Tree and flat rows, tabs, the
  document `⋯` control and the sidebar sort control no longer look untouched under their own menu; the
  ground follows the menu's target, not the pointer. ADR-0269.
- **`_italic_` and `__strong__` render like their asterisk spellings.** The display map now knows both
  underscore delimiters and keeps the caret-reveal contract, while CommonMark's intraword rule leaves
  `snake_case_name` alone. ADR-0270.
- **The vault selector is newest-first and separates the temporary workspace.** Every open records a
  last-opened timestamp; the normal list sorts by it (active vault first, old files falling back to
  their recent order), and the managed Temporary files workspace sits below its own horizontal rule,
  with the bottom actions under theirs. ADR-0271.

## Iteration 116 — code-block chrome, wrapped code, hard breaks, SVG and inline code — 2026-11-22

- **A code block's `−` / `+` resizes the whole block, and only shows while the caret is in it.** The
  zoom was keyed by the row that carried the buttons, so only the opening fence changed size. It is
  now keyed by the block's opening fence and applied to every row of the run, and the controls appear
  with the same caret condition that reveals the ``` markers. COPY stays always visible. ADR-0259.
- **Code blocks are two points smaller than the prose by default.** The code-font offset now defaults
  to −2 pt; an explicit stored value is kept, and the reset button returns to −2. ADR-0259.
- **Wrapping long code lines is a setting.** Editor settings gains "Wrap long lines in code blocks"
  (on by default). Off, a long line keeps its width and the block pans sideways with the same
  trackpad gesture a wide table takes; the offset is shared by every row of the block so the code
  cannot shear. ADR-0259.
- **The Markdown cleanup keeps a hard break as two trailing spaces.** Both a parsed break and the
  generated Links appendix now use CommonMark's ordinary spelling instead of the backslash form, and
  a second cleanup pass is still a no-op. Reading mode already rendered both spellings and is pinned
  by its existing golden test. ADR-0260.
- **`↓` past the fold scrolls on the first press.** The caret reveal's window now counts the rows the
  reader can see, not the virtual list's painted overdraw band, so the first line below the viewport
  is landed by index instead of being answered "already visible". ADR-0262.
- **The caret follow scrolls smoothly in both directions, even with a key held.** A crossing travels
  the exact pixels its row overflows by, as one continuous motion: a press that arrives mid-animation
  extends the same travel instead of restarting it, so holding `↓` or `↑` no longer produces a series
  of jerky starts. The row above the fold — which the virtual list never paints — is estimated from
  the nearest painted row and corrected on the next frame, so scrolling up animates too. The reveal
  also no longer loses the projection or waits for a pump the key repeat can outrun. ADR-0263,
  ADR-0264.
- **Picture rows name their container.** The file tree shows PNG, JPG, WEBP, GIF or SVG at the right
  of an image row, just before the ⋯ menu, always visible; note and folder rows are unchanged.
- **SVG opens like any other picture.** `.svg` classifies as an image in plain and encrypted vaults;
  the shared image worker rasterises it with the `resvg` build gpui already pins, so both
  `![](file.svg)` in a note and an SVG tab opened from the tree render. ADR-0261.
- **The Mac's `Fn`+arrows page and jump within the note.** `Fn+↑` / `Fn+↓` turn the viewport by one
  screenful (the same step as the on-screen page controls) and leave the caret where it is; `Fn+←` /
  `Fn+→` move the caret to the start or end of its source line, with `Shift` extending the selection.
  The platform reports those chords as the Page Up/Page Down/Home/End keys, so they work on keyboards
  with the real keys too. ADR-0265.
- **Inline code has its own chord: `Cmd+Shift+` / `Cmd+Shift+ё`** (and `Ctrl+Shift+` on Windows and
  Linux). With a selection it wraps the text in backticks; with no selection it inserts a pair at the
  caret. The chord follows the block chord's layout spellings and keeps `Cmd+Shift+C`.

## Iteration 115 — a find hit you can see, and JSON that travels — 2026-11-19

- **Find in file walks the hits, and every press follows the caret's direction** (corrections after
  two reader tests). The `Find` control is match-index navigation: the first press after a query
  edit anchors on the caret, every later press advances one index and wraps at the end with a
  message. Its old source-line rule could not distinguish several hits inside one soft-wrapped
  paragraph, so it either skipped them all or kept naming the first one while the screen jerked.
  The first press now uses the caret rather than the counter's index: with the caret at the end of
  the note, `↑` finds the **last** hit and `↓` reports the edge; with the caret in the middle, each
  arrow takes the nearest hit in its own direction. After one navigation, repeated presses walk the
  index and stop at the edge. ADR-0257. Tests:
  `the_first_stepper_press_uses_the_caret_direction`,
  `the_find_control_walks_all_hits_on_one_wrapped_line_and_wraps_once`,
  `the_first_find_press_starts_after_the_caret_and_wraps`.
- **The find jump is animated again, and a hit in a later paragraph no longer lands at the top of
  the document.** The reveal keeps its tween; centring uses the hit's own painted **row** and never
  falls back to source units on the arrival frame. A block no frame has laid out stays at the top
  on the arrival frame (the hit is visible) and arms one refinement frame, which centres the row
  exactly; a block that still cannot be measured is left there rather than looping. Pressing Up or
  Down moves the note smoothly to the next hit. ADR-0257. Tests:
  `a_hit_in_a_block_no_frame_has_painted_refuses_to_guess_a_pull_up`,
  `a_find_hit_deep_inside_a_wrapped_line_is_centred_on_its_row`.
- **The original picture can be copied into `media/` without compression.** The paste card offers
  it as a separate row beside the compressed copy. A picture larger than 4 MB or 4096 × 4096 px
  stops at a warning that names the risk; confirming writes the source bytes unchanged. A payload
  whose header cannot be read is refused before anything is written. The compressed path, the
  format chooser and the `data:` preview are unchanged.
- **The remaining English notices speak the interface language.** The trash move ("Moved …"), the
  file-operation, Git, plugin, theme, Read Aloud, tab and settings toasts, the find counter and
  strip, and the paste-card strings now go through `tr`/`tr_args`; `ru.json` covers every message id
  the source draws (`i18n_catalog.py --check --coverage`).
- **JSON is auto-committed by default and never goes through Git LFS.** `.json` joins `.md` and
  `.inkvault/vault.json` in the default scope, and the managed `.gitattributes` block exempts
  `*.json`. An imported `.obsidian/*.json` or a helper's settings file therefore travels with the
  notes instead of waiting for a manual commit, while pictures still follow the media setting.
  ADR-0258.

## Iteration 114 — a bounded selection history — 2026-11-15

- **Memory.** A long editing session no longer copies the cursor's write-only selection history into
  every undo snapshot. `floem_editor_core::Cursor::history_selections` is append-only and never read
  in the pinned `=0.2.0` crate, but `Cursor::clone` copied it into each of the 256 undo records. The
  installed 1 GB footprint was 12.0 M live 32-byte selection vectors plus 304–720 KB
  `Vec<Selection>` buffers; the lab reproduced the exact `256 KB × 256` undo signature after 8 000
  characters. The live cursor now keeps a 16-entry tail, `move_cursor`/`select` trim it, and
  `snapshot_cursor` clears it in undo, redo and IME snapshots. The same 8 000-character run on the
  fixed build stayed at 120 MB and 46 440 live 48-byte blocks (was 306 MB and 2 132 502). ADR-0256.
  Tests: `cursor_history_tests` (2).

## Iteration 112 — nested emphasis, a vault dictionary, and a working Windows build — 2026-11-13

A 15-item brief; every item is addressed. Plugin summary localisation stays deferred by the
reader (no plugin message-id contract), and cross-vault tabs — the second half of item 9 — remain
a separate session-schema migration; both are named in the report.

- **Windows.** `scripts/cargo_toolchain.sh --run` now verifies a full Perl before cargo: the
  vendored OpenSSL build needs one, macOS ships it, Windows does not. It prepends Strawberry Perl
  when present and otherwise prints `winget install StrawberryPerl.StrawberryPerl` (README updated).
  No pin changed; the check is Windows-only.
- **Git sidebar.** The 2-second refresh no longer resets the changes list to the top: the old code
  compared the list count against `changes.len()` although two section headers are always present.
  The render's count sync is now the single place the count is installed, preserving the scroll top.
- **Emphasis.** Nested emphasis is projected recursively, a closing `***` gives its last two stars
  to the outer strong, and `TextStyleId::StrongEmphasis` carries bold+italic
  (ADR-0254). Code spans stay literal, so `` `$a$` `` is still code.
- **Wrapped emphasis.** A paragraph pre-pass pairs `**` across source lines, hides each marker on
  its own line and carries the strong style through the body (ADR-0255). Blank line, heading, fence
  or table ends the span; two trailing spaces and a backslash are hard breaks inside it, per
  CommonMark and Obsidian. The report's three-line list item is a test.
- **Inline rules.** `$…$` hugging/escape/same-line rules were already implemented; they are now
  pinned by tests together with code-span exclusion.
- **Images.** An unavailable image is a bordered, wider badge whose `</>` control stays available
  while the source is expanded; pictures narrower than 96 px get a canvas wide enough to keep the
  control pill beside them.
- **Tables.** Spell-check underlines in centred/right-aligned cells use the cell's alignment instead
  of the left edge, through the shared row-rect helper.
- **Windows and vaults.** The dock menu and the vault manager open a vault in a new window; the
  corner selector keeps the current one. Encrypted vaults say they open in the current window.
- **Git UI.** The initialise card gains a grey `Ignore` that is remembered per vault, with a notice
  pointing to Settings. Files ignored by Git are painted muted in the tree and flat list.
- **Spelling.** An optional vault dictionary (`.inkvault/spelling.txt`, one word per line) is merged
  with the user-wide list once per change; Editor settings has a `Vault dictionary` toggle.
- **Vault Git settings.** `vault.json` gains optional per-vault overrides for the automatic-commit
  interval and media scope; `None` follows the app setting. Initialising a repository writes the
  vault override instead of changing the global timer. Both Settings surfaces show the override and
  name the inherited default.
- **Media.** A pasted picture written into `media/` is capped at 1536 px: lossless WebP for alpha,
  JPEG q82 otherwise, original bytes when already small. WebP decode/encode comes from the existing
  pure-Rust `image-webp`, so no dependency is added; AVIF is documented as unsupported rather than
  pulling in rav1d/rav1e. A blocked remote image's badge gains a download control that reuses the
  localisation worker.
- **Code blocks.** Editor settings gains a code-font point offset (default 0, −6..12) and each block
  gains a temporary − / + zoom beside COPY, keyed per document and block and never persisted.
- **Windows warnings.** `TRAFFIC_LIGHT_DRAG_ID` is now defined only for non-Windows targets, where
  it is actually used; the macOS/Linux layout is unchanged. The release build and the changed
  crates compile with no warnings.
- **i18n.** `Indexed {indexed}/{total} notes`, the unreadable variant, the Ignore notice and the
  new settings labels are translated (816 ids). Plugin summary text remains guest free text.

## Iteration 111 — GPUI 0.3.9, the maintained snapshot — 2026-11-10

The whole interface layer moves from the retired `gpui 0.2.2` release to the pinned `gpui-pre`
0.3.9 line (`ADR-0253`). This is a port, not a redesign: no window looks or behaves differently, and
no feature is added.

- **Dependencies.** `gpui = { package = "gpui-pre", version = "=0.3.9" }`,
  `gpui-platform = { package = "gpui-pre-platform", version = "=0.3.9", features = ["font-kit",
  "x11", "wayland"] }`. The library is still named `gpui`, so imports are unchanged and there is one
  GPUI in the graph. `tree-sitter 0.26.13` / `tree-sitter-md 0.5.3` stay: 0.3.9 does not depend on
  them and they already build and pass.
- **Entry point.** `Application::new()` is gone; `main.rs` builds through
  `gpui_platform::application()`. The `on_open_urls`/`on_reopen` callbacks and `run` keep their shape.
- **The eleven API replacements, at the call sites, with no compatibility shim:**
  `gpui::Timer::after(d)` → `cx.background_executor().timer(d).await` (5 sites);
  `gpui::background_executor()` → `cx.background_executor()`; `Corner` → `Anchor`;
  `Menu` gained `disabled: false`; `.flex_grow()` → `.flex_grow_1()`;
  `max_offset_for_scrollbar()` is now a `Point<Pixels>` (the scrollbar reads `.y`);
  `window.focus(&handle)` → `window.focus(&handle, cx)`; `paint_image(bounds, corners, …)` →
  `paint_image(bounds, image_bounds, corners, …)`; `ShapedLine::paint/paint_background` gained
  `TextAlign` and an alignment width (`TextAlign::default(), None`); `ClipboardEntry::ExternalPaths`
  is a new arm in the rich-paste match; and `AsyncApp::update` no longer returns a `Result`.
- **Windows.** `fxc.exe` is still required: it is in `gpui-pre-windows/build.rs`, not in the core
  crate, so `scripts/windows_fxc.sh`, the Justfile export and CI's SDK step stay. The Windows-only
  source (`window.is_maximized`, `window.window_handle`, `WindowControlArea`, `window_control_area`)
  was checked against 0.3.9, and none of the changed APIs is platform-gated.
- **Metadata.** `iteration = 111` in `Cargo.toml` (the file still said 106 while HEAD and the ADRs
  said 110). Version stays `CARGO_PKG_VERSION` + iteration through `INKVAULT_VERSION`.
- **Docs.** `docs/adr/0253-…`, `docs/working/inkvault-iteration-111-worklog.md`,
  `docs/working/inkvault-iteration-111-worklog-migration-scope.md` (API table and manual checklist), and banners on the
  foundation research and the GPUI upgrade supplement, whose "stay on 0.2.2" decision is superseded.
- **Verification.** `cargo check --workspace --all-targets --all-features`, `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings` and
  `cargo test --workspace --locked` pass. A full Windows build was **not** run: cross-checking on
  macOS stops in `openssl-sys`, which needs a Windows Perl/MSVC toolchain. The release workflow still
  owns that build.

## Iteration 110 — a picture is one keystroke, a deleted note is not a phantom, and a Git case book — 2026-11-09

Two reader-reported defects, one reference document, and the gap tests the document named.

- **`Backspace` on a collapsed picture deletes the whole picture (`ADR-0252`).** It deleted one byte,
  so `![alt](photo.png)` became `![alt](photo.pn` — no longer an image, so the projection re-read it as
  text; for a `data:` payload a 1.9 MB base64 line became a 1.9 MB *word*, which cannot wrap, which is
  why the editor then crawled. `ui/window/atomic_inline.rs` asks the projection for the construct's
  whole `VisualRun::Image` span and removes it, for `Backspace`, for `Delete`, and for a selection that
  intersects it (strictly — a selection ending exactly where the picture begins does not touch it).
  Images are asked before the table rule, because an image inside a cell is an image first. The arrow
  keys step over a picture as one object; source mode keeps byte-by-byte editing. Thirteen tests over
  real `DisplayMap`s.
- **A note deleted in Finder no longer leaves a phantom that owns its path (`ADR-0251`).** The rescue
  into `.inkvault/trash/` is unchanged and still by design. What was missing was the *end* of the
  `Missing` state: the document kept the path, so the next new note was given it and opened showing the
  deleted note's buffer, and the row could be neither renamed nor trashed ("File operation blocked by
  unresolved note state"). Naming now consults live documents as well as the disk; a file operation
  drops the tombstone instead of being refused by it; a dirty buffer is written into the trash first; a
  file that reappears at a tombstone's path loads as its own document. The refusal decision is now the
  pure `file_operation_gate`, so `Conflict` refuses and `Missing` does not — a distinction that was
  wrong for a whole release because it was untestable inside the window.
- **`docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`** — ten invariants, 37 numbered cases
  (in-app trash, external delete, rename, move, restore/purge, conflict/tombstone/scope), each with its
  disk/index/`HEAD`/trash/document outcome and the test that proves it, plus a case→test table.
- **Three documented gaps closed, two recorded as decisions.** A pinned tab showing a trashed note is
  closed (`tabs_after_file_removal`, five tests); a failed trash commit rolls the whole gesture back
  (`a_failed_trash_commit_puts_the_note_back_and_leaves_the_trash_empty`, a real `pre-commit` hook);
  and an empty repository's rename is pinned — it answers `Dirty`, commits the note and moves it, so the
  repository's first two commits are the rename's own, and `NoCommits` is a defensive arm the preflight
  cannot reach. A9 (no-repository trash) and A10 (Cryptomator) stay manual: the only way to test
  `trash::delete` is to litter the reader's own Trash.
- **`i18n`**: `Could not keep the unsaved text of {name}: {error}` added to the Russian catalogue
  (`--check` and `--coverage` pass, 805 ids).

## Iteration 109 — sidebar rename gestures, `.gitignore`, chords, pasted images and a Dock menu — 2026-11-09

Ten items from the reader. Four repairs, four features, one research note, and one failing test.

- **Double and triple click in the sidebar's rename lane now select a word and the whole name.** Both
  the tree and the flat list went through `apply_rename_pointer_press` without looking at
  `click_count`, so every press only placed the caret. The gesture is now one pure function,
  `apply_rename_pointer_selection`, and the second press selects `rename_word_range` while the third
  selects `0..len` (ADR-0240's neighbour `rename_helpers.rs`; test:
  `a_second_press_selects_a_word_and_a_third_selects_the_whole_name`).
- **Two notices were outside the translation catalog.** The Git restore notice
  (`Restored Git version from …; not committed`) and the plugin notice's `one Undo step` are now
  `tr_args` messages, and `ru.json` covers both (`i18n_catalog.py --check` and `--coverage` pass).
- **Cancel in the read-only Git popup closes the popup instead of toggling reading mode.**
  `close_git_history` is now the one exit: it closes the popup and closes a historical preview when
  one is shown, and never changes `reading_mode`.
- **Media auto-commit is off by default (`ADR-0238`).** `git_auto_commit_media` was on since
  iteration 104, which put large LFS objects into every automatic commit for readers who had only
  asked for a text safety net. The default is now `false`; an existing `true` survives, and the
  settings copy says "Off by default".
- **Right-click → Add to / Remove from `.gitignore` (`ADR-0239`).** The rule is root-anchored
  (`/notes/draft.md`), written by the Git worker, and both rows are idempotent. More importantly,
  `rename_history` asks `git check-ignore` first: an ignored file now takes the plain filesystem
  rename, with no `git mv`, commit or restore prompt.
- **`Cmd/Ctrl+K` arms a chord; `Cmd/Ctrl+L` lowercases and `Cmd/Ctrl+U` uppercases the selection
  (`ADR-0240`).** The prefix is one bit of window state, not a keymap binding, and a chord that is not
  a continuation clears the bit and runs normally — typing is never swallowed. The transform is one
  undoable transaction.
- **A pasted image is a question, asked in a centred modal (`ADR-0241`).** The existing paste path now
  reads `ClipboardEntry::Image` before text. Four choices apply to every image in the paste: copy to
  `media/` and link, embed as base64, link to the source file, or insert only the name. `file://` is
  offered only when the clipboard also names an existing file; pixel-only clips say so.
- **The Dock menu lists the three most recent vaults and Vault Manager (`ADR-0242`).** It is installed
  from `AppSettings::recent_vaults` at launch and after a vault is remembered; choosing one switches
  the current window through the same path as the vault switcher.
- **Restore retries a signal-killed commit once.** The flaky trash test failed with
  `Git exited with status signal: 9 (SIGKILL)`, which is the OS ending Git rather than Git refusing.
  The restore now re-checks the index and retries the commit once; a second signal still rolls back.
  The root cause is a transient external kill, not reproduced in isolation (see the iteration report).

### Corrections from the reader's test pass

- **A file copied in Finder now reaches the paste card (`ADR-0243`).** GPUI reads the pasteboard's
  string before its image flavours, and Finder publishes the file name as a string, so the picture
  never appeared as `ClipboardEntry::Image`. The macOS pasteboard's `NSFilenamesPboardType` list is
  read directly; image files are sniffed by magic bytes and keep their original name and path.
- **`media/` is created only when it is missing.** A folder that already exists is the ordinary
  case; the first version matched only `AlreadyExists` and reported `Collision` as "could not create
  the media folder". The tree snapshot decides, and a `Collision` from the create is still success.
- **Media names are the reader's names (`ADR-0243`).** `photo.jpg` stays `photo.jpg`; a same-name
  paste with identical bytes reuses the existing file and says so; different bytes get `-2`, `-3`, …
  A bitmap with no name uses `pasted-<stamp>-<index>-<hash>.<ext>`. There is no folder-wide hash scan.
  Two identical files in one paste reuse one media file, and the base64 choice is refused above the
  2 MB source limit (the row is disabled; the media copy remains available).
- **The `</>` control stays on the picture after the source is expanded.** The revealed-source path
  built the picture without controls, so the only way back was to move the caret off the line. Both
  picture shapes now carry the control.
- **`Cmd/Ctrl+K`, `L`/`U` keeps the transformed run selected.** The batch transaction mapped both
  ends of a selection covering the edit to the end of the replacement, collapsing it; the window now
  selects the replacement range explicitly, as Sublime does.
- **The context menu offers one `.gitignore` action, not two (`ADR-0244`).** `.gitignore`'s explicit
  paths are loaded into an invisible per-path set when the repository is ready and when the Git
  panel opens; the menu shows Add when the path is absent and Remove when it is present.
- **The Git changes panel has a default-on "Show media" switch (`ADR-0244`).** Off keeps only `.md`
  and `.json` rows. It is a display choice: the tree and `git status` are unchanged.
- **Keyboard layouts:** the app has no general layout translation for shortcuts. The keymap matches
  the character GPUI derives for the physical key, with a `key_char` fallback and the one existing
  empty-key binding for the Russian `ё` code-block chord (ADR-0062). `Cmd+K`/`L`/`U` therefore still
  requires the layout that produces those characters; no new multilingual layer was added.

### Second pass — the reader's follow-up

- **A pasted picture is embedded as a 480-pixel preview (`ADR-0245`).** A two-megabyte photograph used
  to become 2.7 MB of base64 inside the note, and every projection, save and diff afterwards paid for
  pixels the editor throws away at paint time. The preview is the picture at the size the editor
  draws: untouched when it already fits (so no generation loss and GIF animation survives), lossless
  WebP when it has alpha (PNG as the encoder's fallback), JPEG at quality 82 otherwise. The 2 MB
  embed ceiling now measures the preview — which is what the note receives — so the base64 row is
  always offered, and a conversion says so: "Embedded a 480 px preview (38.2 KB)".
- **The caret can be placed after a picture (`ADR-0246`).** `ImageSubject` carries its source span,
  `image_caret_side` answers the construct's two edges with an inclusive end, and the picture row
  registers its own rectangle at prepaint so a press past the picture resolves to the end rather than
  to the construct's start. `image_display_size` is computed once per row, so the drawn rect and the
  hit rect cannot disagree. An interior caret (inside the payload) is drawn at the start.
- **A 2 MB base64 note projects within one frame (`ADR-0247`).** `project_line` located the image
  target and then searched the two-megabyte line for it a second time (35 ms of a 40 ms projection),
  and `split_table_cells` scanned every line pair byte by byte to answer "no table" (~2 ms per call on
  a 2 MB line). Both are arithmetic now — the leading whitespace is measured, and a line without `|`
  is answered in one pass. Measured in release: 21–25 ms → well under 16 ms, pinned by an ignored
  wall-clock test.
- **`.gitignore` is committed with the notes, and OS junk is never a row (`ADR-0248`).** One
  predicate marks `.gitignore`/`.gitattributes` as repository control files: never routed through
  LFS, committed by the timer, and shown with the note-shaped half even when "Show media" is off.
  `status_all` drops `.DS_Store`, `Thumbs.db` and `desktop.ini` in any folder, so the panel, the timed
  commit, the trash rescue and the rename preflight all agree — the row is hidden, not deleted. A
  fresh repository writes a managed block naming them into `.gitignore`, built from the same list the
  filter uses.
- **A `data:` image stays one picture while the caret is on it.** The golden test that encoded the
  old reveal rule was corrected: a base64 payload no longer turns into an editable column under the
  caret, which is what put a megabyte through shaping on every frame. A file image still reveals, and
  reading the document as source still shows the bytes.

### Third pass — the frame rate with the caret next to a base64 picture

- **A picture is caret-independent, and that is what fixes the frame rate (`ADR-0249`).** The reader's
  2 MB note ran below 10 fps whenever the caret was on the picture's line. The projection was not the
  cost: `inline_reveal_spans_at` is the cache key, it runs on every frame *before* the cache is
  consulted, and it stepped one character at a time along the caret's line, asking
  `construct_end_at` at every byte — about two million calls per frame on a 1.9 MB base64 line.
  Measured in release on the reader's own file: **50.4 ms** for the key alone (a 19.8 fps ceiling
  before a glyph is shaped), now **0.19–0.33 ms**. The scan jumps to the next of nine opener bytes
  and stops inside a body the projection emits as one run; and an image never enters the key at all,
  because the projection now collapses **every** image under the caret instead of only a `data:` one.
  So clicking a picture keeps the picture, shows no code, and does not reproject the document.
- **The source of a picture is the `</>` control's alone.** With the caret no longer revealing it, the
  `lone_embedded_image` re-derivation, the `revealed_image` flag, the `picture_below` path and
  `PreparedBlock::caret_here` had no state left to serve and are gone; the pinned strip is drawn in
  flow above the picture. Reading the document as full source still shows the bytes and renders no
  picture. Consequence, stated in the report: an image's Markdown is edited in source mode.
- **A pasted preview is 960 pixels on the long side, not 480 (`ADR-0250`).** At 2× scale the readable
  column is around a thousand physical pixels, so a 480 px preview was being enlarged by the painter
  on exactly the displays this app runs on. The ladder, the 2 MB embed ceiling and both messages are
  unchanged; the messages read the constant.

## Iteration 108 — the memory-leak audit's findings are closed — 2026-11-08

From `docs/working/inkvault-iteration-108-worklog-leak-audit.md`, a three-day profile of build `0.1.0-106` (947 MB footprint,
10.2 M live allocations). Two of its findings were real leaks and two were chronic holders.

- **The search index's health audit could not converge, and that was the engine of the growth
  (`ADR-0234`).** It compares `(mtime_ns, size_bytes)` from the vault tree with the same pair in
  `files`, and three of the four writers stored a timestamp it could never accept:
  `load_note_from_storage` hard-coded `modified: None` (→ `0`) for repair and incremental indexing, and
  `index_document` wrote `SystemTime::now()`. All 550 notes were therefore permanently "outdated":
  **889 passes in one day**, up to 395 in an hour, each reading and rewriting every note — 114 h of
  user CPU over three days and a 202.8 MiB index for 56.8 MiB of Markdown.
  - `LoadedObject`/`EngineObject` now carry `modified` and `stored_len` from the same `fs` metadata the
    backend already reads, and `load_note_from_storage` returns them. That also fixes a second,
    independent divergence on encrypted vaults, where the tree reports the *ciphertext* size while the
    index stored the plaintext length.
  - The initial index copies the tree node it is iterating; the repair writes back the pair it just
    audited instead of re-stat-ing (a re-stat can observe a newer mtime and start a second divergence).
  - `index_document` is deleted: the save completion now hands the path to the same reader the watcher
    uses, so no index row is ever written from a guess.
  - The repair loop is capped at **three consecutive passes**; past that the audit keeps reporting but
    stops rewriting, so a future metadata mismatch degrades visibly instead of spinning forever.
- **The macOS spell checker leaked every Objective-C object it made (`ADR-0236`).** The in-process
  `NSSpellChecker` pass runs on a plain `std::thread`, which has no autorelease pool, so nothing it
  autoreleased was ever released: measured **1 122 651** `NSTaggedPointerStringCStringContainer`,
  **19 503** `NSXPCSpellServerClientContext`, 4 162 undrained pools. `macos_spellcheck::scan` now runs
  its body inside `objc2::rc::autoreleasepool`, at the FFI boundary where every future AppKit call from
  that thread is covered. No new `unsafe` — the wrapper is safe.
- **The correction snapshot kept three copies of the vocabulary and rebuilt them on every index
  version (`ADR-0235`).** `exact` (a clone of all 122 517 terms) is gone — the term list is already
  sorted, so a binary search answers the same question — and the symmetric-delete index (up to 750 k
  keys) is now built by the first typo query instead of on every rebuild. The reader's snapshot channel
  is bounded to one pending snapshot instead of an unbounded queue that only drained on a search.
- **The editor's revision-keyed caches held history (`ADR-0237`).** 2048 prepared blocks and 1024
  shaped lines keyed by `revision` — a value that changes on every keystroke — meant the limits filled
  with blocks no later frame could ask for. They are now swept when the active document's revision
  moves, so the limits bound distinct blocks instead of how long the reader has been typing.
- **Checked and deliberately unchanged:** `EditorNumberShapeKey` already keys without a revision, and
  `theme::generation` / `typography_generation` already move only on a real change. §8 of the audit (the
  32-byte and 950 KB allocation classes) needs a live `MallocStackLogging` run and is not attributed.
- **Repaired a pre-existing index gap:** `ADR-0233` (iteration 107) was written but never listed in
  `docs/adr/README.md`.

## Iteration 107 — the toolchain is pinned exactly, and the 2026-10 advisory batch is taken — 2026-11-01

### Round 2 — the plugin trees build with the workspace compiler (`ADR-0233`)

- **The sample plugins and the author SDK were pinned two toolchains behind, and it was not cosmetic.**
  `scripts/plugin-cargo.sh` defaulted to `1.98.0`, `scripts/plugin-preflight.ps1` required `1.98.0`, the
  three plugin `Cargo.toml`s declared `rust-version = "1.98.0"`, while both `Justfile`s and
  `plugin-preflight.sh` passed `1.99` and `rust-toolchain.toml` pins `1.99.1`. Measured consequence:
  `wasm32-wasip2` was installed **only on 1.98.0**, so the sample build could not run as written.
- **One number per meaning now.** The build compiler is the exact channel from `rust-toolchain.toml`
  (`1.99.1`) in the Justfiles, `plugin-cargo.sh`, both preflights and the quickstart; `rust-version` is
  the MSRV floor (`1.99`) in the plugin/SDK manifests. The WASI target is installed on the pinned
  toolchain.
- **CI derives the channel instead of typing it.** `ci`, `manual-packages`, `release-macos` and
  `scheduled-audit` installed `1.98.0` literally — the same drift that made the sample job install a
  compiler the samples do not use. They now run `rustup show` (as `release.yml` already did) and add
  `wasm32-wasip2` to the active toolchain.
- **`wit-bindgen` moves `=0.59.0` → `=0.63.0` in both plugins**, still an exact pin. Admitted by
  measurement: both trees build and test `--locked` on 1.99.1, `wasm-tools validate` accepts both
  rebuilt components, `wasm-tools component wit` names the same exported world, and both components
  **instantiate on the host** (wasmtime 48.0.8, Pulley and Cranelift lanes). No plugin source changed.
- **`source-audit.sh`'s "toolchain pinned" guard was failing** — it still grepped for `channel =
  "1.99"`, left behind by the 1.99.1 bump. It now asserts the property (an exact `X.Y.Z` channel whose
  `X.Y` equals the declared MSRV), so the next bump cannot strand it.
- **A pre-existing `fmt` failure in the SDK was repaired**: `sdk/rust/inkvault-plugin-sdk/src/tts.rs`
  had a double blank line the workspace-wide `cargo fmt --all --check` never reaches. `source-audit` is
  now **PASS=1011 FAIL=0**, and both plugin locks are clean under `cargo audit`.

- **The toolchain channel is now pinned exactly (`1.99.1`).** It was `1.99`, which already resolved
  to 1.99.1, so nothing about the current build changed — but a floating channel means two machines can
  build the same commit with different compilers, and a patch release can enter a build without a diff.
  `1.99.1` is the newest stable (`rustup check`). The workspace `rust-version` stays `1.99` because it
  is an MSRV floor rather than a build pin, and `scripts/cargo_toolchain.sh` still derives the exact
  `cargo`/`rustc` from the one line, so there is still no second version literal in the tree.
- **The 2026-10 advisory batch is taken, and it was not cosmetic.** `cargo audit` reported **21
  vulnerabilities**; after this iteration it reports **2**, and both are upstream-blocked (§ below).
  Two exact pins moved inside their own lines, because a security fix is the one thing that reopens a
  pinned contract:
  - `wasmtime`/`wasmtime-wasi` `=48.0.5` → **`=48.0.8`**, the last patch of the 48 line, which fixes
    the whole batch including RUSTSEC-2026-0379 (aarch64 Cranelift `br_table` jumping to the wrong
    target, **9.9 critical**) and RUSTSEC-2026-0352 (`wasmtime-wasi` filesystem sandbox escape through
    a symlink rename, 8.8). The line is kept rather than jumping to 49/50: a runtime generation is its
    own migration.
  - `pulldown-cmark` `=0.13.4` → **`=0.13.6`**, closing RUSTSEC-2026-0414 (exponential event growth
    with `ENABLE_WIKILINKS`, 7.5).
- **Everything else moved inside semver** (`cargo update`, `Cargo.lock` touched twice: `+557 / −486`
  then the two pinned bumps). The remaining `=` pins are measured, ADR-backed contracts (`gpui =0.2.2`,
  `rusqlite =0.41.0`, `tree-sitter =0.26.13`, `spellbook =0.4.2`, `latex-rust =3.0.1`) and a maintenance
  iteration does not renegotiate them.
- **Why two advisories remain, both stated rather than suppressed:** `crypto-bigint 0.5.5`
  (RUSTSEC-2026-0387) and `rsa 0.9.10` (RUSTSEC-2023-0071, "no fixed upgrade is available") reach the
  graph only through **`jsonwebtoken 10.2.0`** (`p256`/`p384` 0.13 and `rsa`). `jsonwebtoken 11.1.0` —
  the current release — still pins `p256 0.13.2` and `p384 0.13.0`, so a major bump would not close
  either advisory while breaking the encode/decode API; and the `p256`/`p384` support is required by
  the vendored `oxcrypt-core` container format (`rust_crypto` feature). Nothing is silenced in a
  `deny.toml` ignore; the finding is left visible until upstream moves.
- **No architectural change, so no ADR.** The workspace type-checks and its suites pass on the bumped
  graph. The only build note is the pre-existing future-incompatibility warning from `block 0.1.6` and
  `proc-macro-error2 2.0.1`, which belongs to `gpui 0.2.2` and predates this iteration; the same pin is
  the reason `cargo audit` lists unmaintained transitive crates (`async-std`, `instant`, `paste`,
  `rustls-pemfile`, `rustybuzz`) that this project cannot move without moving its UI framework.

## Iteration 106 — hover has an owner, a staged rename keeps its history, and a table cell reveals and selects its own text — 2026-10-31

- **The Git sidebar's `+`/`−`/revert controls stay on the row the pointer is actually over.** The
  hover was remembered as a *list index*, and the list is rebuilt on every status refresh (twice a
  second) and whenever a file is staged — which moves it from Changes to Staged and shifts every row
  below it. The controls therefore appeared on whatever row had moved into that slot, or on none:
  the flicker the reader reported. A row is now named by its identity (section + path, or the section
  header), a leave only clears the row it belongs to, and a row that leaves the list drops its hover.
  ADR-0230.
- **A manual commit after a rename or move records a rename, not an addition.** `git status` reports a
  filesystem move as two rows (`D old` + `?? new`), and staging one half is what split the history.
  The per-file and per-section stage controls now stage both halves, by the same bytes-against-`HEAD`
  pairing the trash rescue already uses to recognise an external move, so the following Commit records
  `R100` and `git log --follow` walks through the move. The auto-commit path was measured with a test
  of its own rather than trusted: it already did this with one `git add -A`. ADR-0231.
- **`**bold**` and `*italic*` reveal inside a table cell when the caret touches them.** Every cell was
  projected with `RevealMode::inactive`, so a cell behaved unlike the paragraph beside it. Only the
  cell that owns the caret reveals, its neighbours stay collapsed, and the collapsed constructs of a
  cell (`\|`, `<br>`) keep collapsing so iteration 105's atomic delete still applies. ADR-0232.
- **A third click in a table cell selects that cell's text, not the whole row.** A pipe-table row is one
  source line, so the line gesture selected every cell of it, pipes included. Inside a rendered table
  the cell is the unit the reader pointed at. ADR-0232.

## Iteration 105 — a keystroke stops scanning the note, and a table's keys belong to the cell — 2026-10-30

- **Editing a large note no longer scans it several times per keystroke.** On the reader's own
  748 KB, 7 491-line note the per-keystroke cost is **68.12 ms → 9.45 ms** (7.2×), measured by a
  harness that drives the real editor adapter and prints every stage. Two scans were quadratic and
  both are gone: the spell checker's non-prose pass asked "am I inside a code fence" with a linear
  search at every byte and let every failed probe run to the end of the *document* (54.5 ms → 1.45 ms),
  and the inline parser located the next special character with twelve `str::find` scans of the rest
  of the line per run (12.1 ms → 5.9 ms for the whole projection) (ADR-0225).
- **The caret path never copies the note.** Reading the caret's line was a full `source()` copy and a
  newline count, several times per keystroke, in the reveal, the far-offscreen animation, the
  thematic-break and list-continuation commands and the spell-check cache rebase. Each is now an
  O(log n) rope lookup or a `slice`, and one `Arc<str>` snapshot is shared by the frame's projection,
  the status bar and the spell-check dispatch (ADR-0225).
- **The projection's phase costs are a number, not a guess.** `INKVAULT_PROJECTION_TRACE=1` prints
  line, fence, table, block and column-metric phases per build; the flag is read once, so a normal run
  does not pay an environment lookup per keystroke (ADR-0225).
- **`Enter` in a table cell moves to the cell below, not to the next line.** The keys are Obsidian's,
  resolved against the rendered table: `Enter` selects the whole cell one row down in the same column
  and adds a row when there is none; `Tab` cycles right and then down, `Shift+Tab` left and then up,
  both adding a row at the end they run off; `Shift+Enter` writes `<br>` inside the cell; `Up`/`Down`
  keep the column and the place inside the cell (ADR-0226).
- **The delimiter row is never a destination.** `Enter` from the header used to land in `| --- | --- |`
  and `Shift+Tab` wrapped into it, so the first character typed there turned the rule into a body row.
  Row movement now steps over it (ADR-0226).
- **A short row keeps the column instead of moving the caret sideways.** A row with fewer cells than
  the header is padded by the projection with an empty cell whose range sits one byte *past* the
  closing pipe; typing there wrote `| c |x` and ended the table. The padded cell's caret is pulled
  back inside the pipe, and the column is preserved (ADR-0226).
- **An HTML tag is markup, not prose.** The spell checker's exclusion set covered code, links,
  autolinks and bare URLs but not tags, so the two letters inside `<br>` were read as prose and the
  spelling engine "corrected" `br` to `be` — which stopped being a tag and took the line break with
  it. A tag is now excluded from the prose scan, so a `<br>` the reader writes survives the
  spellchecker (ADR-0227).
- **A construct that is drawn as one thing is edited as one thing.** A `<br>` tag is four source
  bytes drawn as one glyph: `Backspace` beside it removed one byte and left `<br` on screen, three
  presses to clear. The whole span is now deleted in one guarded transaction with one undo entry,
  and `Left`/`Right` step over it. The same rule covers the escaped pipe, which the projection
  spells as a hidden backslash followed by a one-byte pipe run (ADR-0227).
- **A cell that wraps is a stack of lines, and both the mouse and the arrows answer per line.**
  Every line of a cell used to register the whole cell's rectangle, so a click on the second line
  landed at the end of the first, and `Up`/`Down` moved to the cell above instead of one visual
  line. Each line is now its own box: the pointer answers per line, and the arrows move the caret's
  point half a line up (or one and a half down) and let the painted box under it answer — the same
  hit test the mouse uses, over the boxes the frame already recorded, so the render path pays
  nothing (ADR-0228).
- **The table's bottom edge closes.** The "add row" band was a child of the bordered row, so the
  row's bottom border was drawn under the band while the column rules ended at its top, leaving a
  gap the column rules could not reach. The band is now a sibling below the row, so the rules and
  the border meet; it still reserves its height, so nothing shifts when it appears (ADR-0229).
- **Horizontal scrolling moves the table the way every other editor does.** The scroll offset is a
  position on both axes, so a forward gesture subtracts — the same rule GPUI's own `List` follows
  (`scroll_top - delta.y`). Dominance between the axes, the tie-break and the edge behaviour are
  unchanged (ADR-0226).
- **The version is `0.1.0-105`.** `Cargo.toml`'s iteration is the only number that changed.

## Iteration 104 — a table stops growing, the version moves inside, and media belongs to Git LFS — 2026-10-30

- **A table column stops at 80 characters of the editor's own type.** A pasted URL or a base64 line
  used to widen its column without bound and the row scrolled sideways. Every column's measured
  width is now clamped to 80 × the font's `ch` advance, so the text wraps at that limit; the limit
  follows the reader's typography instead of a pixel constant, and a table whose columns still do not
  fit continues to scroll (ADR-0222).
- **Typing in a table is measurable, and its measurement is bounded.** The table row build has its
  own render-telemetry stage and counts its cells and cell pictures, and the representative strings
  that decide column widths are shaped only to 240 characters instead of their whole length — they
  were re-measured on every keystroke (ADR-0222).
- **The version lives inside the program.** The status-bar readout is gone. Settings gains an About
  section, and the macOS application menu's **About InkVault** opens a small standalone window with
  the same content: version, release and iteration, build profile and target, the commit the release
  workflow stamped, and the compiled-in features. One renderer answers both entries, so they cannot
  disagree (ADR-0223).
- **One manual release workflow ships every platform.** `Release` reads the manifest's version,
  refuses a tag that disagrees with it or already exists, runs the pull-request gates, builds macOS,
  Windows and Linux on native runners, and only then tags and publishes a release whose artifact
  names carry the version. Linux is a first-class job: the portable archive is built and published
  alongside the `.dmg` and the Windows package (ADR-0223).
- **Only notes and the vault file are ordinary Git objects; everything else is media and travels
  through Git LFS.** The managed `.gitattributes` block is a complement — a catch-all followed by
  exemptions for `*.md`, `.inkvault/vault.json`, `.gitattributes` and `.gitignore`, in that order,
  because the last matching pattern wins — and an older extension-list block is migrated rather than
  duplicated. Media never falls back to an ordinary blob: with `git-lfs` absent the notes are still
  committed and the media stays in the working tree, and staging media is refused with a sentence
  that names the fix (ADR-0224).
- **`git-lfs` is found from a GUI launch.** `git` was resolved by absolute path but the child `PATH`
  was the launcher's, so `git lfs` — a subcommand looked up on `PATH` — was invisible and every
  picture in the vault was refused. The child `PATH` now starts with the resolved Git's own directory
  and the desktop install locations, so LFS works without the reader configuring anything (ADR-0224).
- **Media joins the automatic commit by default, always through LFS.** The setting was off, which is
  half of why pictures never reached history. It is on and stored as a normal preference; turned
  off, media is left for the reader to commit deliberately, and that commit also goes through LFS
  (ADR-0224).
- **Setup is a ladder, not one prompt.** The file sidebar and Settings → Files and links ask, in
  order: install Git (`Download Git`); install Git LFS on this platform, with `Get Git LFS` and an
  explicitly warned **Initialize without Git LFS** that keeps notes but not media; and only when both
  answer, offer the repository for history. InkVault runs `git lfs install --local` itself — the
  global `git lfs install` is never needed — and installing the package remains the reader's manual
  step, which the guidance names per platform (ADR-0224).
- **The version is `0.1.0-104`.** `Cargo.toml`'s iteration is the only number that changed.

## Iteration 103 — the caret finds its cell, the anchor finds its heading, and a formula fits the line — 2026-10-30

- **A caret in a table cell belongs to that cell.** A row added or column added by the `+` controls
  could not take the caret: an empty cell has no visible byte of its own, so the run-based search
  answered the end of the run *before* the cell — the previous cell. The cell that owns the caret's
  **source** byte claims it now, and a click is clamped into the cell it landed in, so the two agree
  (ADR-0217).
- **The caret is visible in every table cell**, painted from the cell that owns it; a cell with no
  glyphs puts it at its own content origin instead of nowhere.
- **The table's `+` controls no longer sit on a cell.** The table is 16 px narrower than the column
  and the add-column control lives in that gutter, revealed on the row's hover; the last row gains a
  hover-revealed band below its bottom edge that adds a row. Both are chips, so the clickable surface
  is visible before it is hovered.
- **`[text](#heading)` links jump to their heading.** A `#fragment` is neither a note nor a URL, so
  the click used to fall through every branch. The fragment now resolves through GitHub's heading
  slug in `inkvault-core` and jumps with the outline's own call; a fragment that names no heading
  says so (ADR-0218).
- **The version and the iteration are configuration, not source.** `[workspace.package] version` and
  `[workspace.metadata.inkvault] iteration` in `Cargo.toml` are the only two numbers in the
  repository. The build script joins them into `0.1.0-103` and hands the binary one string;
  `scripts/project_version.py` answers the same string to every packaging script and recipe, so
  `just version`, the status bar and the `.dmg` in `dist/` cannot disagree. Only a **positive**
  iteration appends a suffix — `0`, a negative value and an absent key are all a release, and no
  consumer can see a trailing `-` (ADR-0221, superseding ADR-0219).
- **A formula inside a sentence — and inside a table cell — is typeset in place.** `$…$` is
  rasterized off the paint path by the existing inline-image worker and painted **over** its own
  span, capped at one line height and at the width of its source, with the source covered while it is
  there and the LaTeX revealed as soon as the caret touches it. A table cell draws its own formulas
  from its own layout, and a formula too wide for its box — a narrow cell, a wrapped sentence — is
  scaled down to the widest row of its own footprint rather than refused. A formula the engine cannot
  set, or one whose raster carries no ink at all, shows its original text instead of a blank field.
  The row's layout never changes, so the caret cannot move and the row cannot grow (ADR-0220).
- **Two more strings are translated** — the unlock failure and the created-note notice — and the
  encrypted-vault error sentences are built from the catalog rather than assembled in English. The
  catalog holds 755 ids and every one has a Russian translation.
- **Two defects the reader found before the iteration closed are fixed in it.** Clicking into a table
  cell panicked the whole window: the caret's byte index was clamped with `TextLayout::len` while the
  element was being built, and that value does not exist until prepaint, so the clamp moved inside
  the paint closure. And an inline formula drew its picture over LaTeX that was still legible —
  `color: transparent` is a no-op in gpui, because a run's colour is *blended* and blending an
  alpha-zero colour answers the original, so the glyphs are hidden with `fade_out` instead.

## Iteration 102 — the table stays a table, and a formula becomes a picture — 2026-10-29

- **The encrypted-vault dialogs are window-sized overlays.** `render_encrypted_overlays` was a
  zero-height flex item after the full-height shell, so its absolute backdrop resolved against a
  0 × 0 box at the window's bottom edge and the unlock prompt was centred there — the reader saw its
  lower half clipped. The layer now takes the window only while a dialog is open (ADR-0206's
  workspace half).
- **The unlock field paints its caret at the insertion point.** The mask and its caret share
  `MASKED_GLYPH`; the UTF-16 selection is converted to a character offset before slicing, so a
  non-empty password line cannot slice a bullet in half.
- **A protected folder says one sentence on the landing.** The Cryptomator detection returned three
  clauses of engine/format/metadata prose, in English, in the red block. It now says *This is a
  protected vault — open it with its password.*, translated.
- **`Escape` and the plan agree about a hyphenated word.** One word rule (alphanumerics plus `'`,
  `’`, `-`) feeds the dismissal and the suppression key, so `ии-агент` can be cancelled and stays
  cancelled; a lone `-` is still punctuation, not a word.
- **A table no longer turns into its source when clicked.** The caret reveal was removed from the
  projection; `show_markdown_source` is the one explicit switch. Its edge gains hover-revealed `+`
  controls that add a row or column through one guarded, undoable source edit, and source view mutes
  the pipes and delimiter row instead of colouring them as prose (ADR-0216).
- **Every GFM delimiter cell is a table.** One hyphen, with or without alignment colons, now parses
  exactly like three; only the three-hyphen spelling used to work.
- **A selection over a rendered table copies Markdown.** Copy and cut slice the source range, so the
  pipes and the delimiter row arrive on the clipboard; pinned by a test.
- **The sidebar restores the file view the reader chose.** `tree` vs `flat` is persisted
  (`sidebar_flat_files`); Git changes, the trash and plugin views are detours and are never stored.
- **The Git rename notice is translated**, including the fallback reason (`Dirty`, `Untracked`,
  `NoCommits`, `GitFailed`); the filesystem-rename path uses the same ids rather than assembling an
  English sentence.
- **GDScript fences highlight.** `gd` / `gdscript` gets `#` comments, strings, numbers and its own
  keyword list; `//` stays integer division rather than becoming a comment. Unsupported fences stay
  plain.
- **Staging media configures Git LFS.** Manual staging now writes only the missing LFS patterns and
  stages `.gitattributes` with the file; a repository whose attributes require LFS but whose
  `git-lfs` is missing is refused with one translated, actionable sentence instead of a raw
  `filter-process` error.
- **A block formula is a cached picture.** A lone `$…$` / `$$…$$` line is named by the projection,
  typeset by the inline-image worker with `latex-rust`, and drawn from the content-keyed cache;
  `</>` shows its source, and an unsupported construct says so rather than drawing a guess
  (ADR-0215). Reading mode draws the same picture for a paragraph that is exactly one formula.
- **The pinned toolchain is 1.99**, which `latex-rust 3.0.1` requires; README and the plugin
  quickstart say so too.
- **The gates run.** `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` (746 app
  unit tests, 248 core unit tests, every integration suite) and the source audit (1002 guards, 0
  failures) pass on macOS. The guards that pinned the old caret reveal, the old toolchain and the
  old LFS block were updated to the decisions above; `cargo deny` is not installed here and is
  reported as not run.

## Iteration 101 — the wizard fits the window, and every surface knows who owns the keyboard — 2026-10-28

- **The create-protected-vault wizard is a window-sized modal.** Its root was a zero-width flex item
  at the right end of the landing row, so the backdrop it contains covered nothing: the panel was
  cut off on the right, Cancel and Create fell below the window, `Choose…` could not be pressed, and
  the ordinary-vault rows under the dialog were still live. The root is now an absolute, full-window
  overlay; the panel is capped at 92 % of the window, its body is the only item that can shrink and
  it scrolls, and the footer is last and cannot be shrunk (ADR-0206).
- **Create says what is missing.** The button is pressable whenever the form is idle and only turns
  accent-coloured once the form validates; a press on a half-filled form answers with the same
  validation message Enter uses, instead of a dead muted button.
- **The landing row's button is «Set password»** («Задать пароль») rather than «Protect», which read
  as a state change on an existing vault.
- **Every field paints its caret as a quad.** The palette and the wizard were the last two surfaces
  painting the `▏` glyph, whose advance and ink widths are what moved the characters after the caret
  by a couple of pixels. Both use the shared `caret_slot`; the wizard splits its text run around the
  caret and now shows one at all (ADR-0208).
- **The palette owns the keyboard over the find bar.** A find field left focused behind the palette
  took the typing, the arrows and `Enter`, because opening the find bar clears `search.input_focused`
  and the palette was asked for that flag too. Both predicates now answer through
  `search_captures_keyboard()` and `find_accepts_platform_input()` (ADR-0209).
- **`Escape` closes the fullscreen image viewer.** The correction popup carried its key context over
  the lightbox, and gpui matches a binding before it dispatches the key. `spelling_keys_armed` now
  asks `overlay_owns_keyboard()` — the one list of surfaces above the editor — before anything else.
- **`Escape` cancels the plan it is looking at.** The dismissal split words on whitespace while the
  plan split them on letters and digits, so `(teh` and `ab ,cd` produced keys no plan carried. Both
  go through one run rule, and the run only grows past the caret when the caret sits on its end
  (ADR-0211).
- **A note with uncommitted changes is offered the Git rename.** The preflight stopped at `Dirty` and
  renamed on disk, which skipped the prompt for the one rename that had work worth carrying. The
  prompt now appears, says that the current content is committed first, and the Git path commits the
  note before `git mv` so the rename commit carries the reader's paragraph (ADR-0210).
- **Markdown cleanup keeps links where the author wrote them.** The link-to-annotation rewrite is one
  branch behind `LINK_ANNOTATIONS_ENABLED`, which is off; the `[ref]:`-definition deletion lives in
  the same branch, so a disabled feature cannot leave a dangling reference. The appendix, when the
  branch is on, starts with a generated `---` rule (ADR-0207).
- **The vendored provider is quiet and its patches are registered.** `ValidatedPassword`'s master key
  and its accessor are `allow(dead_code)` only in the build that compiles out their async consumer,
  and every local change to `vendor/oxcrypt-core` now carries an `INKVAULT-PATCH(n)` marker matched
  against a table in `UPSTREAM.md` (ADR-0212).
- **Creating a protected vault can type a password without panicking.** The masked caret measured
  its position in characters (`•`s) while the renderer sliced the mask in bytes, so a non-empty
  password line aborted the process on its first frame: `end byte index 1 is not a char boundary`.
  The mask and its caret now share `MASKED_GLYPH`, the masked offset is converted back to bytes, and
  the split clamps to a character boundary as a last line of defence (ADR-0213).
- **A rename names its destination, and the dirty prompt is one line.** The rename commit subject was
  `Rename old.md to new.md`, which pushed the destination off the end of the history row; it is now
  `Rename > new.md`, with the old path already in the parent commit. The uncommitted-changes prompt
  lost the two paragraphs about `git mv` and the index and now says *Changes are saved first, then
  Git records the rename.* (ADR-0214).
- **The wizard's folder is named as the parent folder.** The copy above the field said InkVault
  creates a `Name.inkvault` folder *here*, while the field selects the folder it will be created
  **in** — the question the ordinary vault flow also asks, but with the opposite answer. It now
  reads *Parent folder — the protected .inkvault vault is created inside it* («Корневая (вышестоящая) папка —
  в ней будет создано защищённое хранилище .inkvault»), with no second sentence.
- **The gates run.** `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, the source
  audit, the encrypted-vault audit and the markdown-cleanup plugin gates all pass on macOS;
  `cargo deny` is not installed here and is reported as not run. Official-client interoperability
  (handbook §1.3, §15.2) is still unrun, so the provider is not release-approved.

## Iteration 100 — the encrypted vault opens, locks and moves like a first-class vault — 2026-10-27

- **The passphrase reaches the unlock.** `spawn_workspace_switch` and `PendingVaultSwitch` carry an
  optional `Zeroizing` passphrase into `bootstrap::prepare_workspace_with_passphrase`, so a switch
  into a Cryptomator container asks for a password instead of failing, and a failed unlock puts the
  prompt back with the typed error rather than leaving the switch nowhere to go.
- **The modal dialogs answer the keyboard.** The unlock prompt and the logical Move picker are asked
  before the lightbox and every other surface. `Cmd+A`/`Cmd+V` reach the password line, `Cmd+C`/`Cmd+X`
  are refused rather than copying the note behind the dialog, and `Undo`, `Redo` and every Markdown
  formatting command are inert while a dialog is open (ADR-0203).
- **`LockVault` is a domain command.** It refuses while any document is dirty, saving, conflicted,
  missing or errored; otherwise it writes the session and decorations into SQLCipher private state,
  flushes the index, joins the watcher that holds the decrypted handle, and only then replaces the
  window with the landing screen. It is reachable from the application menu, the document `⋯` menu
  and a persistent "Protected" indicator in the topbar.
- **Creating a protected vault is a landing-screen flow.** Parent folder, name, password and
  confirmation, the 20-code-point rule, the no-recovery warning and its acknowledgement live in one
  modal form; nothing is written until Create is pressed, and the window is replaced only after
  creation, self-check, the atomic rename and the reopen have all succeeded.
- **Move in an encrypted vault asks the tree.** The system picker can only name ciphertext
  directories, so the in-app logical folder picker lists the decrypted folders, refuses a move into
  the item itself or a descendant, and commits through the same function as the native picker
  (ADR-0205).
- **The provider is vendored as a path dependency outside the workspace**, and `scryptCostParam` is
  validated as N (power of two in `1024..=262_144`, `r = 8`, `p = 1`) as the vendored source defines
  it, not as a log2 exponent (ADR-0204).
- **The gates run.** `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `--locked` builds, the
  source audit and the encrypted-vault audit all pass on macOS; eight lints that were red at baseline
  in iteration-99 code are fixed. `cargo deny` is not installed here and is reported as not run.
  Official-client interoperability (handbook §1.3, §15.2) is still unrun, so the provider is not
  release-approved.

## Iteration 99 continuation — the storage boundary reaches the editor — 2026-10-27

- Routed encrypted image display and search previews through the storage-neutral `VaultStorage` contract; encrypted editor documents do not receive fabricated native plaintext paths.
- Added logical-path relative links, storage-backed Save Copy, encrypted unsupported-entry reporting, and capability gates for native-only actions.
- Corrected Cryptomator scrypt parameter validation and fail-closed handling for `OXCRYPT_FAST_KDF`. *(The accepted bounds were recorded here as `log2(N)`; the field is N — see ADR-0204, which corrects the reading and the audit guard that pinned it.)*
- Strengthened SQLCipher-only search cache checks and redacted encrypted search queries and logical paths from diagnostics.
- Added provider/SQLCipher regression tests and a static encrypted-vault audit. Provider release gate and cross-platform verification remain open.

## Iteration 99 — storage boundary and encrypted-vault safety foundation — 2026-10-27

- **Vault I/O now has a storage boundary.** Added `VaultStorage`, typed storage versions/errors, a plain-folder adapter, and a generic Cryptomator policy adapter with bounded object sizes, path validation, serialized mutations, and version-based conflict checks. The app retains the selected adapter on its workspace model and uses it for cold initial scans.
- **Cryptomator containers fail closed.** Bootstrap detects `vault.cryptomator`, `masterkey.cryptomator`, and `d/` before plain metadata initialization. A candidate encrypted vault is never initialized as a plain folder, preventing plaintext `vault.json`/decoration writes into the container.
- **Create/open workflow primitives are in core.** Added passphrase confirmation/minimum-length validation, private staging directories, a final-name reservation, a create/read/delete self-check, and path locking before the unlock provider is called. The concrete Format 8 provider is not yet included, so these workflows are not advertised as a shipped feature.
- **Encrypted cache handling is fail-closed.** Added the specified HKDF-SHA-256 cache-key derivation, a path-plus-`jti` cache namespace, and an opaque `app_private_state` table wrapper for encrypted session state. `SearchDatabase::open_encrypted` verifies SQLCipher is actually linked before schema access and never silently falls back to plaintext SQLite. The current workspace still needs the approved SQLCipher dependency/lockfile update before this path can succeed.
- **Safe export and regression contracts.** Added staged exact-byte export for plain folders and tests for path traversal, case collisions, symlinks, conflict handling, size limits, cache identity, passphrase policy, and encrypted-open failure behavior.
- **Release status remains partial.** The exact `oxcrypt-core` source is not yet vendored/pinned, the concrete engine and editor/session/search integration are outstanding, and Rust checks could not run because Cargo/rustc/Just are absent from this environment. See ADR-0199 and `docs/iteration_reports/inkvault-iteration-99-report.md`.

## Iteration 98 — the editor keeps its exact place, the file tree can insert and copy a path, vertical tabs drop on a line, the plugin hint fits one line, the follow glyph is a crosshair, and the status-bar speaker opens the spoken tab — 2026-10-27

- **Switching back to a tab lands where it was left, not a little above it.** The saved viewport was
  a **source line**, and a line names a whole block — so a wrapped paragraph was restored at its own
  top and the reader's caret sat below the fold. `FileCursorScrollState` now records the sub-block
  offset (`top_offset_px`, serde-defaulted so an older session still loads), the restore applies it,
  and **every other** scroll request clears it, so a stale offset can never move a scroll it does not
  belong to. A source guard checks that pairing across the whole crate rather than at the sites
  someone remembered. (ADR-0193)
- **The file tree can insert a file into the note at the caret.** Two rows join the tree's context
  menu: **Insert into current file** and **Copy relative path**. An image becomes `![[…]]` **alone on
  its line** — the one shape the row renderer draws as a picture — with a newline before it only when
  the caret was not already at a line start, and one after so the picture does not swallow the next
  sentence. Any other file becomes `[[relative/path]]` with the `.md` dropped. The path is written
  **relative to the note**, so the link survives the note being moved with its folder. Both rows are
  withheld for a folder, which is neither insertable nor a link target. (ADR-0194)
- **A link answers the pointer and the click the same way.** `Cmd`+click on an internal link did
  nothing and hovering one showed no hand, for two separate reasons. The hand asked the *projection*
  ("is this byte in a `Link`-styled run") and a pointer on the first glyph of a collapsed wikilink maps
  to the byte *before* the name — the hidden `[[` — so it said "no link" on the one pixel a reader aims
  at first; and the cursor was set on the surface, where gpui never consults it because every editor
  row sets its own. Both the hand and the click now call one predicate, `openable_link_at`, over the
  block's own slice of the source, and the cursor is passed down to the row. An `![[picture]]` embed is
  neither: a picture is not something a click can go to. (ADR-0194)
- **A tab drop is one gap, stored once and committed once.** Three reports built this one: the last
  position was unreachable, a downward drag reordered with the line frozen, and — the report that named
  the architecture — moving right painted **two lines one or two pixels apart**. The drop had been a
  *(tab, side)* pair, and an interior gap has two such names for one position, drawn on different
  rows; and the commit re-derived its answer at release from a row record rebuilt every frame, so the
  line and the move could disagree. The gesture's answer is now one number — the gap, `0..=N` —
  computed when the pointer moves and **stored** on the drag: the line reads the stored marker, the
  release commits the stored gap, and neither re-derives anything. A release commits from anywhere
  (the row, the surface, or the window), so ending the drag outside the strip no longer silently
  cancels. (ADR-0195)
- **The context menu is measured, not estimated.** Its placement clamped a click position against a
  hand-written height **per menu arm** — and the tree arm's constant was 332 px while this iteration's
  two new rows took the menu to ~400, so the panel was clamped as if it were shorter than it is and its
  last row was cut off by the window edge (the reader's screenshot). The panel is now a child of
  gpui's `anchored()` element, which measures it and opens it upward when there is no room below; the
  estimates, `spelling_block_height` and `CONTEXT_MENU_SEPARATOR_HEIGHT` are deleted rather than
  corrected, and a panel taller than the window is capped and scrolls. (ADR-0198)
- **A collapsed wikilink reads as the note's name.** `[[folder/Untitled 50.md]]` was drawn as
  `folder/Untitled 50.md`; the folder prefix and the extension are addressing, not prose, so they are
  hidden alongside the brackets and revealed together with them when the caret touches the link. The
  link keeps its source bytes, so `Cmd`+click still navigates and the history still returns. Resolution
  also accepts the other form Obsidian writes — a path from the **vault root** — while a bare name
  keeps the global stem rule it always had. (ADR-0194)
- **Vertical tabs reorder like horizontal ones.** Dragging a vertical tab used to paint a 1 px
  *vertical* bar on the row's leading edge, which reads like a text caret inside the row. The gap
  between two stacked rows is horizontal, so the line is horizontal and spans the row; the strip keeps
  its own vertical line, and a guard asserts both orientations so neither can be "fixed" into the
  other. (ADR-0195)
- **The Markdown-cleanup hint fits one line.** The launch hint was a 92-character English sentence and
  a 109-character Russian one, and the panel lays the hint out in a column whose height is then taken
  out of the scrollable command list — so a wrapped hint pushed the last card out of reach. The
  sentence is now `Choose a command. The note changes only after you review and press Apply.`
  (74 characters), the div is `whitespace_nowrap`, and a test refuses a catalog whose translation
  exceeds 80 characters in **any** language. (ADR-0197)
- **Comments and formulas are structural, not literal.** `%%…%%` is Obsidian's comment: invisible in
  the note, kept in the file, shown while the caret touches it. `$…$` and `$$…$$` hide their dollars
  and style the body with a new `TextStyleId::Math` (the code font, drawn as code on the minimap);
  a `$` with a space beside it stays currency, which is what keeps `costs $5 and $6 total` a sentence.
  Typesetting the formula is the expensive half and is deliberately **not** done — the report lists
  what is still missing. (ADR-0196)
- **The "follow the active file" control is a crosshair.** It borrowed `focus-expand.svg`, whose two
  arrows point away from each other — the shape of "make this bigger", which is the image row's
  fullscreen control beside it. A follow control is about *locating* something, so it gets the target
  shape: a ring, a centre dot and four ticks.
- **The status-bar speaker opens the tab that is speaking.** With a live plan the rail icon now does
  what the status-bar speaker does — brings the spoken tab forward, opens the player out of its
  minimised state and puts the caret at the position being read — instead of toggling a panel over
  whatever note happens to be on screen. With no plan it is the plain opener it always was.
- **The last untranslated labels are message ids.** `Cut`, `Move…`, `BEFORE`/`AFTER`, the activity
  rail's `System` heading, and thirteen progress notices (`Committing active note…`,
  `Opening vault…`, …) went straight to the screen; the vault switcher's two actions were Russian
  literals shown in **every** language. All of them now go through `tr(…)` with a `ru.json` entry
  (667 → 690 ids), and a source guard refuses a `show_notice("…")` literal or a `.child("Word")` that
  never reaches the catalog. Two literals stay literal on purpose: `InkVault` and `PROXY`.

## Iteration 97 — the annotation at the top of a note is an annotation, the pictures are the right colour and the right size, and an image row keeps its picture — 2026-10-26

- **A `---` block that opens a note is drawn as an annotation, not as prose.** YAML frontmatter was
  body text: `name: x` in the body colour and the closing `---` painted as a rule, because the rule
  that decides "the document starts with `---`" lived in a private spelling scanner and nothing in the
  projection asked it anything. `markdown/frontmatter.rs` now owns the rule once — opening delimiter
  on the document's **first** line, closing `---` or `...`, an unterminated opener is ordinary text —
  and both the spelling exclusion and the display map ask it. The block gets its own
  `TextStyleId::Frontmatter`: the code font, the blockquote colour, one raw run per line (so `**x**`
  keeps its asterisks), no rule for the delimiters, and no fence chrome. A `---` on any other line is
  still a thematic break. (ADR-0189)
- **Pictures are no longer blue.** gpui's `RenderImage` is documented as BGRA and the sprite atlas
  samples `bgra8unorm`; the decoder produced RGBA and handed it over unchanged, which does not fail —
  it swaps red and blue, so skin went blue and a beige wall went cyan while every white stayed white.
  The swap now happens once, at the single point where bytes become a texture, and a known-answer
  test decodes a one-pixel red image and requires `[0, 0, 255, 255]`. (ADR-0191)
- **Pictures are no longer postage stamps.** The height ceiling was a fixed 420 px — fourteen text
  lines — so a 500×643 portrait was drawn at a third of the column while Obsidian drew the same file
  at its natural size. The ceiling is now 24 **body lines**, which follows the reader's zoom and
  typography, and the width is still capped by the readable column. The scale is a pure function with
  tests that name both ceilings, so a regression to 420 px fails the build rather than a screenshot.
- **"Save into media/" lands local copies.** The media directory was always `<vault>/media`, which a
  note outside the vault root cannot reach, so `relative_link` answered `None` and the note kept its
  remote addresses. `media_directory_for` picks the vault's `media/` when the note is inside the vault
  and the note's own `media/` when it is not.
- **An image row keeps its picture.** Clicking a picture used to replace it with `![alt](target)`,
  because the projection reveals the markers whenever the caret is on the line and the image run is
  genuinely gone. The row now re-derives its own picture from the source line through the projection's
  own rule (`lone_embedded_image`) and draws the source **above** it: click the picture and both are
  visible, move the caret away and the source hides while the picture stays. The decision is a new
  `PreparedBlock::caret_here`, which is "the caret is in this row" *regardless of the blink* —
  `caret_byte` is gated on the blink phase and would have flickered the picture twice a second.
  (ADR-0190)
- **An image row has two controls.** A `⤢` opens a fullscreen viewer (fit to the window, never
  enlarged, closed by `Escape`, by a click outside the picture and by its own `×`), and a `</>` pins
  the raw source line above the picture. Both sit in a pill on a fixed dark scrim, because the pill is
  on a photograph in every palette; the pill stops the press so it cannot move the caret. The strip is
  drawn **in flow**, not as an overlay: rows paint in document order inside one virtualised list and
  the list's height arithmetic is captured at prepaint, so entering the line grows the row by one text
  line instead of overlaying.
- **The auto-commit toast is translated.** `CommitOutcome::notice()` built `"Committed all Git
  changes"` inside a module that has no interface, and the window showed it verbatim — the one string
  the reader saw in English that `tr()` had never been asked about, and one `--coverage` could not see
  because it reads `tr(...)` call sites. The command now answers `GitNotice` (what happened) and the
  window builds the sentence, including the LFS variant, arm by arm. `git available` in the top bar is
  the same defect without the structure. (ADR-0192)
- **The header name hands the keyboard back.** After using the sidebar's name filter, clicking the
  virtual filename left every keystroke going to the filter: the filter's focus is a `bool` that no
  `window.focus` releases, and the inline title's press stopped propagation before the editor body
  could release it. The rename lane now releases the filter fields on both paths — when it begins and
  when a rename is already in flight.
- **`Enter` on the header name starts at the beginning.** It committed the name and left the caret
  where it was, so the next keystroke landed at the end of the note. `Enter` now behaves like `Tab`:
  commit, then focus the editor body at offset 0.
- **A second window never opens fullscreen.** A window opened while the main window is in native
  fullscreen joins that fullscreen space and comes up fullscreen-sized. The mechanism is kept and the
  decision is gated behind `RESTORE_FULLSCREEN = false`: the state is still written and still read,
  and turning the behaviour back on is one line — plus a failing test, which is the review.

## Iteration 96 — a created note is named in the reader's language, a code block is never autocorrected, the find bar and the editor header explain themselves, and the palette speaks Russian — 2026-10-25

- **A new note is called `Без названия`, not `Untitled`.** The name was produced in the core from a
  hardcoded stem, while the rename field for that same note already offered `Без названия` — one idea
  spelled twice, once in English. The core owns `Language` but no interface text, so
  `create_note`/`create_folder` now take the stem as an argument and the app passes `tr("Untitled")` /
  `tr("New Folder")`; the managed external mirror's display name arrives the same way. The collision
  rule is unchanged and now pinned with a localized base: `Без названия.md`, then `Без названия 2.md`.
  The words are resolved before the create worker starts, so a language switch mid-create cannot name
  the file after the frame that did not ask for it. (ADR-0186)
- **A code block is no longer autocorrected.** The red wave was already suppressed inside a code run
  and the autocorrect was not, because the wave asked about the *run* and the plan asked about the
  *document*: a fenced block in a `.md` file answered "not a code file" and was corrected on the next
  space. The pass now subtracts the revision's non-prose set (fenced blocks, frontmatter, inline code,
  links, images, bare URLs) once, where it is adopted, so the wave, the right-click menu and the plan
  cannot disagree about a word. The exclusion set is the popup's own cached one, so no new scan runs on
  the keystroke path. (ADR-0187)
- **The find bar and the editor header explain their glyphs.** Case, whole word, regex, `Find`, next,
  previous, toggle-replace, close, `Replace`, replace-next, replace-previous and `All` each carry a
  tooltip, and so do page up, page down, previous file, next file, file history, the `⋯` menu and
  editor focus mode. The tips are the same `ControlTooltip` the status bar uses, they are built by the
  two control builders rather than added at twelve call sites, and the focus tip reuses the palette's
  own message id so one command cannot acquire two sentences.
- **The palette speaks Russian.** The nine commands' names and their keyword lines were English inside
  a Russian interface. A `const` cannot hold a message id, so the table keeps the English text as its
  ids and two accessors translate it arm by arm — exhaustive over the action enum, every id still a
  literal the catalog can see. The search haystack now carries both languages, so «создать папку»
  reaches "New folder" while every English keyword keeps working. The language is a *parameter* of the
  ranking rather than the process-wide setting, so a test can rank in Russian without switching the
  interface for the whole binary, and each haystack part is added once: in English every translation is
  the message id, and a doubled haystack made `zzzzzz` reach the focus command through `zen … maximize …
  zoom`. (ADR-0188)
- **The remaining Settings and palette chrome goes through the layer.** `Profile`'s and `Ignored
  words`' descriptions, the automatic-commit sentence with its last-commit clause (`Last commit:
  {date}.` is a slot in a translated sentence, not a prefix glued onto one), `PLUGINS`, the
  `Settings — <section>` header in both the window and the overlay, the three palette placeholders,
  the `↑↓ select · Enter open · Tab narrow` legend, the four keyboard-layout strips and the Read Aloud
  status tip. 56 ids added; `--coverage` is 656/656.

## Iteration 95 — one process per vault, a palette that respects a locked tab and searches phrases, neutral Horizon Bright, and a finished Russian interface — 2026-10-24

- **A second instance can no longer overwrite the first one's database.** The lock was correct and in
  the wrong place: both open paths wrote `vault.json` through `ensure_metadata` *before* acquiring it,
  so a second instance's first act on a held vault was to rewrite the holder's settings. The lock is
  now taken first, and a refused instance has touched nothing. The holder publishes `owner.json`
  beside the lock — pid, port, per-run token — so "busy" carries "and here is who", and
  `vault_owner_if_busy` answers without creating anything: a probe on an unopened vault leaves no
  trace. One process per vault stays the design; several processes on *different* vaults are
  untouched, because the lock is keyed by vault root and nothing in it is process-global. (ADR-0181)
- **"Switch to that window" works, without a fourth unsafe module.** A refused instance posts one line
  to a loopback endpoint the holder published, and the holder raises the window whose
  `vault_root_native()` matches the vault named in the request — a window *is* a vault, so the request
  never has to know the holder's window list. Every socket sets a 400 ms timeout, and the answer is
  acknowledged before the landing window closes itself: an unacknowledged request must leave it on
  screen, because closing it would leave the reader with no window at all. The three refusals — no
  endpoint, no answer, an older build — are separate sentences, because they ask the reader to do
  different things. (ADR-0182)
- **The landing screen and the vault picker say when a vault is open elsewhere.** The landing window
  shows a banner naming the reason and offering the switch, and marks the recent vault it refused in
  the list, so the reader does not arrive at the refusal by clicking it again.
- **`cmd-p` opens a new tab when the current one is locked, or when there is no tab at all.** All four
  commit sites used `CurrentTab` unconditionally; one `palette_navigation_disposition()` is now
  computed once and used by all four, so a fifth cannot be added with the old behaviour by copying a
  neighbour.
- **A leading `/` searches an exact phrase.** `/alpha beta` is one quoted FTS5 phrase — spaces and word
  order included — where the loose query matches the words apart or reversed. The mode is a
  `SearchOptions` field, so debounce, spinner and result generations keep working unchanged; the
  trailing-prefix branch is off, so a phrase is not a prefix search; and the command and path sections
  are cleared, because a command whose *name* contains the words is not an answer to a quotation. The
  header reads `CONTENT · EXACT PHRASE` so the mode is visible where it changes the answer. (ADR-0183)
- **Horizon Bright is no longer slightly orange.** Its raised panels, code-block ground, hover,
  selection, border, tab shelf and muted greys carried a warm cast (`#FDFAF9`, `#FCF7F5`, `#F7EDEA`,
  `#E9DEDA`); they are neutral now, and the accent and the heading colour keep the family's hue. The
  rule is a property the test asserts — on a surface role the red channel is at most the blue one —
  rather than a list of hex strings. The inactive tab keeps its 6 L\* step (`#EDEDEF`, 6.2), which is
  what the tab-ground contract requires and what the first neutral value broke. Horizon Dark is
  untouched. (ADR-0185)
- **The Russian interface is finished, and the guard that should have caught the gaps was blind.** 87
  message ids were translated and 600/600 now covered, including the filter placeholders, `SETTINGS`,
  `Find…`, `Settings…`, `Vault Manager…`, the word and character counts, every Settings row
  description, the file hover card, the sort and minimap and right-pane mode labels, the
  `Every N min` rungs, the repository-size sentence and the dictionary toasts. Four translations were
  wrong and are corrected: `On`/`Off` → `Вкл`/`Выкл`, `Shown`/`Hidden` → `Показано`/`Скрыто`,
  `System` → `Система`, and `Pulley first` → `Сначала Pulley` (the old text translated the Wasmtime
  backend's name as a mechanical pulley). The `(изм. … назад)` breadcrumb suffix was six hardcoded
  Russian literals — the one place an English build read wrong — and is now five messages, with the
  Russian byte-identical to what shipped. **The rail's five glyphs got accessibility tooltips**, and a
  plugin's entry is named by its own manifest name, which is deliberately not translated. (ADR-0184)
- **The catalog extractor recorded the source text, not the string Rust produces.** Its pattern could
  not cross a newline, so six wrapped message ids were invisible while `--coverage` reported 100 %, and
  an escaped quote was recorded with its backslash — a key no call site can match, so the label reads
  English forever and every check passes. The pattern crosses newlines, `rust_id` decodes the two
  escapes a message id can hold, and the translator handoff uses the same function so the payload and
  the inventory are one set by construction. A new audit guard is a known-answer probe, mutated both
  ways before it was accepted. `--coverage` went from 594 to 600 ids with no source change: that is
  what the guard had been missing.

## Iteration 94 — selection marks for rows with no glyphs, a caret that takes no room, new default themes, a fullscreen top bar, and a translation layer — 2026-10-23

- **A selection that crosses empty lines and rules now paints a continuous band.** The marker was a
  property of the row all along; the *gate* that decided whether a row was prepared with decorations
  asked a different question, and rejected a zero-length row whenever the selection started at it. It
  now calls the renderer's own `selection_covers_block`, so a case the gate misses cannot become a row
  the paint never sees. Nothing is added to the source: an empty row's band is a painted one-space
  element, and a selected rule is marked by its own row's ground across the readable column.
  (ADR-0176)
- **The find bar's caret no longer moves the text.** The slot was one pixel wide *in flow*, so the run
  after the caret was always a pixel right of where the shaping put it and the tail stepped sideways
  as the caret crossed a glyph. The slot is zero-width and the bar is painted inside it — the shape
  the app's four other single-line fields already use. The audit guard that pinned the old width is
  re-pinned to the opposite. (ADR-0177)
- **The default dark appearance is Horizon Dark.** A fresh profile, and every profile that never chose
  a dark appearance, resolves to `InkVault Light` / `Horizon Dark`. A stored `InkVault Classic Dark`
  is migrated by schema 14, and only while the file is older than the schema — a deliberate choice of
  Classic Dark afterwards sticks. The light default is unchanged. (ADR-0178)
- **The macOS fullscreen top bar no longer reserves the traffic-light strip.** The corner was answered
  by two `cfg` blocks in the renderer plus a constant, none of which could see `is_fullscreen`; it is
  now one function returning `pad` (a native drag region), `padding` (the bar's own inset) and
  `clearance` (space the system's controls own), asked once per frame. macOS windowed 76/0/76,
  fullscreen 0/8/0, Windows 12/8/0, Linux 76/0/76. The renderer has no `cfg` left. (ADR-0179)
- **The interface is translatable, and English stays the active language.** `tr("Editor width")` — the
  message id *is* the English sentence, so a message no catalog holds falls back to a finished English
  sentence rather than to a blank label or a raw key, and English needs no catalog file. 615 call
  sites were converted; `crates/app/assets/locales/ru.json` ships as `{}` on purpose, and the Settings
  row that will hold the picker is not drawn until a catalog holds a message. The layer reads one
  relaxed atomic and hands out `&'static str` from a table leaked once. `scripts/i18n_catalog.py`
  audits the catalogs (dead keys, duplicate keys, computed ids, placeholder parity) and the audit runs
  it; `scripts/i18n_task.py` exports the whole corpus as one self-describing file — the ids, the
  translation rules, the required answer format and a glossary — and validates the answer back into
  the catalog. **The Russian catalog is written: 507/507 message ids**, so `available()` is two long
  and the Settings row appears on its own; `--coverage` (run by the audit) refuses a catalog that
  does not translate every message id the source draws, so a label added without a translation is
  named the day it lands rather than a year later. (ADR-0180)
- **A Windows build no longer warns about `MacosTrafficLights`.** The variant is `cfg`-gated for dead
  code where it cannot be constructed; the packaging path is otherwise unchanged.

## Iteration 93 — Git history that belongs to one note, a rename field that warns, and a find readout in the status bar — 2026-10-22

- **A note copied from another note no longer inherits its history.** The history popup's `--follow`
  chain is now bounded at the newest *copy* commit: Git follows copies as eagerly as renames and has
  no switch for "renames only" (measured), so the chain keeps the commit that created the note and
  drops the donor's commits. A rename still carries the trail — the in-app rename, the trash move,
  the rescue of an externally deleted note and the restore are all recorded as renames — and the
  donor keeps its own history. (ADR-0171)
- **The rename field turns red while you type a name that is already taken.** The conflict is read
  from the vault tree (`by_path`), not from a per-keystroke filesystem probe, so the three rename
  lanes — tree, flat list and header title — answer the same question once per frame. The word is
  painted in the theme's error colour, selection included.
- **Initializing Git turns the hourly auto-commit on.** The probe now records *why* it ran; when the
  repository becomes `Ready` through our own `InitRepo`, the interval is set to 60 minutes and
  persisted if it was off. The temporary system workspace is never touched. (ADR-0174)
- **The Temporary-files workspace asks for nothing and shows one-line rows.** Its list is one-line
  whatever the stored preference says (a rule in the resolver, next to "the temporary workspace has
  no profile"), it never asks to initialize a repository, and Settings → Files and links carries the
  Git row that does — with the install guidance when Git is absent from the system. (ADR-0174)
- **The vault switcher is painted from the theme.** Its active row is `ElementSelected` under `Text`
  and the inactive rows are `TextChrome`, so a picker's current entry is a selected row rather than
  an accent-pink label; a source guard keeps the accent out of that popup.
- **The landing window's top inset follows the platform.** The macOS traffic-light strip is not
  reserved on Windows (the caption cluster is drawn at the top right) nor on macOS in fullscreen,
  where the lights are hidden in the system bar; Linux takes the same rule as Windows and is stated
  as untested. (ADR-0175)
- **The locked-tab padlock is grey.** It takes the muted icon role like the other secondary glyphs;
  the accent means activation only. (ADR-0170)
- **Selected empty lines and rules show their selection.** A selected empty row paints a band one
  space wide and a selected rule paints the band across the row; nothing is painted when nothing is
  selected, and no glyph is invented.
- **The readable column no longer lags behind a widening.** The column is `w_full()` capped by the
  typographic limit, so layout resolves the width inside the frame that first sees the wider
  container instead of clamping to the previous frame's measurement; the pixel number survives only
  where pixels are needed (table cells, the image scale). (ADR-0172)
- **`Find` goes to the next match below the screen**, and wraps to the first match with a message
  when there is nothing below; the steppers keep their one-match-no-wrap meaning. The counter and
  the search's own messages moved out of the panel and into the status bar, present only while the
  find bar is open. (ADR-0173)

## Iteration 92 — Git becomes optional, one undo reverts an autocorrection, and the resize frame stops blinking — 2026-10-22

- **Git is no longer a hidden requirement.** One cached resolver checks `INKVAULT_GIT`, the bare
  `git` name, then the platform install locations (`%ProgramFiles%\Git`, Scoop, Chocolatey,
  `/opt/homebrew/bin`, `/usr/local/bin`, …), and adopts the first candidate that answers
  `git --version` with Git's own line. When nothing answers, the app still starts, edits and saves;
  `probe_repo` returns `GitRepoState::Missing` instead of a launch error, and every Git surface can
  explain itself. (ADR-0166)
- **The missing-Git notice is a sidebar callout.** It sits in the file surface in the callout style
  the other repository notices use, says Git is unavailable and that history, diffs and commits need
  it, offers `Download Git`, and can be hidden for the session. The editor-column alert is gone: it
  clipped its actions at narrow widths and took width from the note. Installing Git needs a restart
  because the executable answer is cached, so the guidance says restart rather than offering a Retry
  that would usually be a no-op. (ADR-0166)
- **One `Cmd+Z` reverts an autocorrection.** Opening a request for the next word used to leave the
  applied correction in place; the next boundary keystroke moved it to the departed memory, but the
  undo had already passed the point where the veto could see it, so the correction landed again.
  `begin_request` now retires the applied record through the same `remember_departed` helper the
  caret-leaving path uses, and the one-press regression is pinned. (ADR-0168)
- **A width change reflows on the next frame, not up to half a second later.** The editor's rows
  were shaped at the previous list width and nothing asked for another frame unless the container
  overflowed. A paint-time reconciliation canvas compares the painted width with the shaped width,
  requests exactly one follow-up frame, and also covers the list's measured-row width, so the
  scrollbar extent catches up in the same breath. (ADR-0167)
- **The minimap band stays painted through a resize.** A column change used to clear the snapshot
  and rebuild it, which left the band absent for a frame on every sidebar toggle and window drag.
  The snapshot is now cleared only on a document change; a column change keeps the old band on
  screen while dispatching the rebuild immediately. The scrollbar suppresses its "content fits"
  answer on the remeasure frame, so the thumb no longer disappears before the new extent arrives.
  (ADR-0167, supersedes the clearing clause of ADR-0081)
- **A small development-only harness can drive and read the window.** `--debug-bridge PORT` installs
  a closed JSON-line socket (`state`, `type`, `key`, `click`, `resize`, `quit`); text and keys go
  through the real input path, and `state` exposes the painted width, wrap columns, scrollbar,
  minimap rows, Git and spelling records. `tools/ux-probe/ux_probe.py` is the standard-library
  client, including a Win32 screenshot path. `install` refuses to run in a release build, and
  unknown protocol fields are errors. (ADR-0169)
- **Every Just recipe resolves `cargo` and `rustc` the same way.** The toolchain resolver that only
  `dev` and `build-release` used now serves `fmt`, `clippy`, `test`, `clean`, `spelling-*`,
  plugin, packaging and verification recipes, so a WSL shell and Git Bash run the same toolchain.
  `cargo deny` remains unrun on this host because `cargo-deny` is not installed.

## Iteration 91 — a tab's colour becomes a stripe, the history popup gets a filter, and the caret lands where it says — 2026-10-21

- **The tab strip is one colour, and a tab's own colour is a two-pixel stripe.** Every tab is the
  strip's own ground, the active one is the theme's lighter active surface, and the custom label moved
  out of the ground into a `TAB_LABEL_STRIPE_WIDTH`-tall band painted **inside** the tab's top edge —
  so a labelled tab is exactly as tall as an unlabelled one, and an inactive tab's colour and
  saturation no longer change. Vertical tabs keep the sidebar grounds and carry the same stripe along
  their inner right edge, right of the close cross. `TAB_LABEL_TINT_ALPHA*` and `tint_tab_ground` are
  gone; no theme file changed. (ADR-0153, supersedes ADR-0131's colour-label bullet and ADR-0081's
  tint)
- **The Git history popup has a filter.** It is the same `FilterField` the sidebar, the outline, the
  vertical tabs and the changed-files panel already use — same caret, same UTF-16 selection, same IME,
  same drag, same cross — and it narrows the list by the **date the row paints** (`2026-10-21 18:42`)
  and by the commit subject, which the row now paints too, so a match is never invisible. ↑/↓ step the
  list without leaving the field, and a query that matches nothing says so instead of reading as a note
  with no history. (ADR-0154)
- **Settings says when the vault was last committed.** Where the timed global commit is enabled, the
  "Automatic Git commits" row now states `Last commit: <date> <time>`, or "No commits yet". The date is
  Git's own answer (`git log -1 --format=%cI`), labelled by the same function the history list uses, and
  it is re-read when the interval changes. (ADR-0155)
- **A caret reveal that moves more than a few pixels lands exactly.** The coarse and unpainted paths of
  `reveal_active_caret` used `scroll_by`, which resolves a distance through the measured-height lower
  bound and lands *short* — that is the "typed eight lines and the caret is still off screen" report.
  They now convert the answer into a named `ListOffset` and travel it with the app's own nine-frame
  tween, guarded so the per-frame re-ask cannot restart the animation. The one remaining `scroll_by` is
  the shaped, sub-row correction, and its comment says why. (ADR-0156)
- **`Cmd+Z` no longer needs two presses.** The veto consumed the record that names the words it had to
  suppress, so the next boundary keystroke re-landed the same correction; the suppression now happens
  inside `revert`, and a refusal gives the record back instead of dropping it. (ADR-0157, supersedes
  iteration 90's "a locked editor refuses the revert and drops the record")
- **A platform correction of a sentence-opening word lands capitalised.** The capitalisation pass never
  ran for it — `after_spelling_edit`'s `||` chain stops at a landed correction — and the correction
  itself only capitalised when the source word already was. The capital is now part of the correction:
  one shared predicate (`word_opens_sentence`), one shared case function, one edit, one undo entry.
  (ADR-0158)
- **A large preview hunk is aligned by a real diff.** Above the quadratic budget the markdown-cleanup
  preview paired the hunk index-for-index, so one deleted line made every later row compare two
  unrelated lines. Myers now names the equal lines and the runs between them are paired positionally —
  the block model VS Code and `git diff` both use — with a bounded trace so a document-wide rewrite
  cannot allocate gigabytes. It lives on the **host** side of the boundary, in
  `crates/app/src/plugins/transform.rs`, because that is where the preview is built. (ADR-0159)
- **`*` with a space beside it is arithmetic, and a backslash escapes.** Emphasis and strong emphasis now
  require the opening delimiter to hug the text and the closing one to be preceded by it (a code span
  keeps its old rule, because `` ` code ` `` is a code span everywhere); `\*` is a literal star, an odd
  run of backslashes escapes, and the backslash stays hidden until the caret touches the character it
  protects. (ADR-0160)
- **Second round: `Cmd+Z` answers the record the undo actually restored.** A second, newer silent
  correction used to evict the older one from the single-slot memory, so the undo reached it with
  nothing to recognise and the correction re-landed — editable only from the second press. The
  memory is now a bounded stack (32 entries, newest first), and the veto matches the record whose
  original the undo put back. (ADR-0162)
- **Second round: the caret reveal is measured by the painted window.** The unpainted path declared a
  caret "already visible" by dividing the viewport height by one estimated row; on soft-wrapped notes
  the viewport holds fewer blocks, so a caret just below the fold stayed outside while the request was
  cancelled. The landing now reads the block range the last frame actually painted and how many of
  those blocks fit whole. (ADR-0163)
- **Second round: the tab stripe is a faded hint, and the grounds are 6 L\* apart.** The stripe is
  1.5 px, composited into the tab's own ground (0.28 alpha inactive, 0.62 active), and every bundled
  theme's inactive tab ground was re-floored at six points of CIE L\* on linear channels — the active
  tab no longer drowns on dark themes, and the stripe hints instead of shouting. (ADR-0164)
- **Two defects are reported, not patched.** Closing quotes still wrap onto their own line: the break
  candidate is chosen by `gpui 0.2.2`'s `LineWrapper` (`line_wrapper.rs:98-101`). A vendored
  one-condition patch (ADR-0161) was built during the iteration and then removed on the reader's
  decision — the carrying cost of a forked dependency outweighs a detached quote on overflow
  (ADR-0165). Whether the spelling user dictionary belongs in a vault file is answered as research in
  the iteration report, not as code.

## Iteration 90 — the console stops flashing, Git stops guessing the repository, and the caret follows the reader — 2026-10-21

- **No terminal window flashes at startup on Windows.** Git was started from three places and one of
  them — the `git --version` probe that is the first process the app ever spawns — omitted
  `CREATE_NO_WINDOW`, so Windows allocated and painted a console for it. One `git_program()`
  constructor now owns the console flag, the environment and the UTF-8-safe path spelling, and a test
  fails if a second `Command::new("git")` ever appears. (ADR-0145)
- **A vault is no longer reported as "inside a Git repository" at `C:\Users\<user>`.** Two causes: the
  canonicalized root is a verbatim `\\?\C:\…` path that Git for Windows cannot `chdir` into (so
  discovery fell back to the launcher's working directory), and any ancestor counted as an inherited
  repository. Every call is now anchored with `current_dir` plus the plain spelling of the path, and
  a repository whose worktree *is* the home folder is classified as a container, so the vault may
  initialize its own. (ADR-0146)
- **A rejected autocorrection can no longer land after `Enter`.** The correction radius was a
  four-byte budget past the word, and a newline is one byte, so `word\n\n` was still inside it. A
  line break now ends the word's radius, and a word dismissed after a space can be suppressed by the
  next boundary at all. (ADR-0147)
- **An undo also forgets the correction plan it just reverted.** The plan's guard is textual, so
  after the undo restored the original text the guard passed again and the next boundary keystroke
  re-applied the correction — the "`Cmd+Z` needs two presses" report. (ADR-0148)
- **The caret is revealed on the keystroke that crosses the viewport edge.** The deferred reveal was
  a countdown of eight frames that was *cancelled* when it ran out, and each frame it could not
  answer still spent one; the request is now a target with a 750 ms deadline that ends the moment the
  caret is settled, and a cut row hands over to the shaped pass instead of ending the reveal.
  (ADR-0149)
- **The closing markers of a line that ends with them can be edited.** A caret at the *end* of a
  hidden run did not reveal it, so `**Proxy**` was reachable past its glyphs and still uneditable;
  the reveal rule and the inline reveal spans now both accept the run's end. (ADR-0150)
- **The Windows header shows the note's name, and its text moves the window.** The name was the first
  shrinkable item in an over-subscribed row and squeezed to zero while the modified label kept its
  width; identity now never shrinks and the visible fragment is a drag region. (ADR-0151)
- **Creating a note in a locked tab no longer jumps the locked note to its first line.** Navigation
  now answers `NavigationOutcome`, and the "put the caret in the new note" follow-up runs only when
  the note is actually on screen — a locked tab opens it in a new tab instead. (ADR-0152)
- **The ADR index was missing iterations 89's four records**; 0141–0152 are now listed.

## Iteration 89 — the Windows pipeline builds, the spelling host stays resident, and the viewport tells the truth — 2026-10-21

- **`just package-windows` now works from PowerShell, Git Bash and WSL.** It used to die two
  different ways depending on the shell it was typed in: a WSL-launched `bash` converted `/mnt/c/...`
  by hand and dropped the separator after the drive letter (`C:Program Files\...`), which GPUI
  rejects with `Failed to find fxc.exe`; and on a cold tree the architecture was read from
  `platform.machine()` *before* the binary existed, so Git Bash named the folder `dist/windows-AMD64/`
  while the archive inside it was `InkVault-windows-x86_64.zip` — a tree that could never pass its
  own verification. Path conversion is now the shell's own tool (`cygpath`/`wslpath`), the SDK search
  no longer assumes `C:`, the architecture is read from the PE header **after** the build and
  canonicalised either way, and the Justfile exports `GPUI_FXC_PATH` once for every recipe.
- **The Windows spell check keeps one host process instead of launching PowerShell per pass.**
  645 ms → 215 ms for a pass on this host, with a request timeout that kills and restarts a hung
  host and a shutdown call on the worker's own exit path so no `powershell.exe` outlives it.
  (ADR-0141)
- **The window can be moved by its header on Windows.** Every drag region is now a leaf built by
  `caption.rs` — the top bar's pad, the breadcrumb's two pads, the empty-breadcrumb placeholder and
  the landing/settings floating caption — and a source guard fails the build if a drag region ever
  wraps a child again or appears outside that file. Measured on the running window: blank header
  answers `HTCAPTION`, the three caption buttons answer their own codes, and every control between
  them still answers `HTCLIENT`. (ADR-0142)
- **The caret reaches the very end of a line whose trailing markers are hidden.** With the stars
  collapsed, a click past the last glyph of `**Proxy**` — and one on the glyph's right half — lands
  at `block.source.end`; the interior hit test, not the band classifier, is the authority on "past
  the glyphs". Table dividers keep their column. (ADR-0144)
- **A caret that lands outside the viewport is revealed in one idempotent step, with room to spare.**
  The reveal uses the caret's own painted block height, leaves two rows beyond it and is stated
  against the visible row window so the room cannot accumulate; the precise pass's budget went four
  frames → eight, so a multi-line paste is no longer abandoned before its rows exist.
- **A document shorter than the viewport no longer flashes a scrollbar when it grows.** The bar is
  withheld while the list's own measured maximum scroll offset is zero — the one-frame-old capture
  used to report the freshly created row as scrollable distance. (ADR-0143)
- **Two tests that assumed macOS now ask the platform**: an absolute image path (`Path::is_absolute`
  is false for `/tmp/a.gif` on Windows) and the correction popup's keep hint (`keep_hint()` is
  `⌥↩` or `Alt+Enter`). The suite is 648 green on this Windows host.

## Iteration 88 — the tab strip joins the note, the vertical list joins the sidebar, and the last caret position answers — 2026-10-20

- **The horizontal tab strip stands on the editor's ground.** Its outer block and its row of tabs
  now paint `BG_EDITOR`, and an inactive tab is **darker** than the active one in every bundled dark
  family — a shelf under the note rather than a lift off a bar. The active tab is still the editor
  colour, so the note continues into its tab. `tab_bar.background` is the top command bar's role
  again; Horizon Bright's bar returns to `#FFFFFF`. (ADR-0139, supersedes ADR-0131 clauses 2–3)
- **The vertical tab list stands on the sidebar's ground.** The list paints `BG_SIDEBAR`, its active
  row wears the selected-row highlight `BG_SELECTED`, and its inactive rows are the sidebar surface
  with a pale label tint. Hover refines only an inactive row, so the selected row keeps its ground
  under the pointer. A new `vertical_tab_ground` shares the strip's label-tint pair. (ADR-0139)
- **The speaker leads the padlock in the horizontal strip**, matching the vertical list:
  `[name] [speaker] [padlock] [×]`.
- **A click on the last glyph's right half reaches the end after a hidden run.** The end target is
  now the final glyph's midpoint and the comparison is inclusive (`>=`), so the closing `**` of a
  bold word no longer needs an overshoot into the empty margin. Plain text is unchanged; the left
  half of the glyph still names the byte before the hidden run. (ADR-0140, supplements ADR-0137)
- **`scripts/source-audit.sh` is green again.** The seven guards iteration 87 broke were adapted to
  the shipped code, and the fourteen stale guards inherited from `d6c4d3c` were repaired to the code
  they were written against. Three iteration-88 guards cover the two grounds, the pointer end, and
  the bundle.

## Iteration 87 — the editor's edges answer, the tabs learn a second orientation, and the spelling engine reads the reader's data — 2026-10-20

- **A click in the margins reaches a bolded word's hidden stars.** In autopreview, `**Proxy**` let
  the caret land only after the letters: the pointer mapping asked the interior hit test *where the
  pointer is*, and that test clamps — a click past the last glyph and a click on the last glyph
  resolve to the same byte, so source 0 (before the leading `**`) and source 9 (after the trailing
  ones) were unreachable from anywhere. `EditorTextLayout::block_edge_for_pointer` now classifies the
  pointer against the painted glyph band — before the first glyph of the block's first visual row,
  past the last glyph of its last row, within otherwise — and the pure decision
  (`pointer_source_offset`) maps the two outer cases to `block.source.start` / `block.source.end`. A
  margin click beside a wrapped continuation row keeps the row-edge answer a text editor gives, a
  rendered table cell is a segment (a divider click stays in the aimed column), and the task
  checkbox keeps its precedence. (ADR-0137)
- **Vertical tabs arrive in the right pane as a mode, not a second strip.** One model (`vault.tabs`),
  two views: the list's rows call the same operations the horizontal strip's rows call, so a change
  in either *is* the change in the other. The mode is `RightPaneMode::Tabs`, admitted by one
  predicate (`RightPaneMode::enabled`) that both the switcher's drawing and the persisted settings'
  normalisation consult; off returns the pane to the outline. The list stands on the strip's ground,
  filters by exactly the name its rows show (`tab_display_label`, extracted from the strip), and says
  "No tab matches the filter" when the filter — not the shell — has none. The Settings row explains
  where the mode lives, and the old tabs row is renamed **Horizontal tabs**. (ADR-0133)
- **`cmd+z` after an autocorrection holds, wherever the caret has gone.** The veto read its record
  only from the live mark, and the mark is deliberately dropped when the caret leaves the correction
  — so an undo a few words later found nothing to veto and the pass in flight re-applied the
  correction. The veto now reads the record from the mark **and** the departed memory; the guard is
  textual (does the text still spell the correction?), never geometric. (ADR-0130)
- **A paused Read Aloud session never starts speaking by itself.** A `Started` event arriving behind
  a pause used to set `audible` while the UI stayed on Paused — the exact shape of "it starts playing
  a plan nobody asked to resume" after a router restart. `started` now answers a three-way decision;
  the stray case is **killed, not adopted**: the caller re-asserts the pause, `pause_worker` kills
  the live player and records where the stray had got to, and the next resume is the reader's.
  (ADR-0138)
- **The spelling engine expands the reader's abbreviations.** `тп` → `т.п.` and its siblings come
  from a data file the reader can edit (`config_dir()/spelling-abbreviations.tsv`, seeded on first
  run), consulted **before** the shape gate — a two-letter token never reaches the ordinary
  candidate engine, whose minimum is three letters. A claimed word outranks the table; `Тп` expands
  to `т.п.` (a capitalised abbreviation, not a sentence); the loader's stamp is a three-state enum
  after an `Option` made "never looked" and "file missing" indistinguishable and silently skipped
  seeding on fresh installs. (ADR-0135)
- **A typo corrected at the start of a line gets its capital.** The typo path pushed the dictionary
  form — always lowercase — with no look at the sentence, so `привет` at a line start became
  `привет.` without its capital while a correctly-spelled word kept one. `sentence_shaped` now
  capitalises a lowercase token whose block context starts a sentence, on the typo path only.
- **An externally renamed file keeps its history.** Git reports an external rename as `D old` +
  `?? new` until the pair is staged, so the timed auto-commit's rescue treated the deletion as a
  loss, copied the file into `.inkvault/trash/`, and committed an addition. The rescue now skips a
  deletion whose exact bytes survive in a same-size untracked file — content decides, not metadata —
  and the ordinary commit records the pair as `R100`, so `git log --follow` reaches the new path. A
  same-size file with different bytes is still rescued. (ADR-0136)
- **The active tab wears the editor's ground in every bundled family.** Horizon had inverted the
  tab contract — its bar equalled its editor ground, so the palette had put the editor's colour on
  the *inactive* tab and a raised chip on the active one. The palette is restated (bar `#232530`,
  active `#1C1E26`, inactive `#282A35` for Horizon Dark), and the three-part contract is pinned for
  all bundled variants with a 4/255 floor that a faithful Catppuccin port can satisfy. (ADR-0131)
- **The blank-line caret is the row's own height**, not a 20 px literal in a 29 px line; the left
  and right filter rows share one measured height (the right pane's header grew one pixel per side);
  and the "new note" icon now sits at the right end of the sidebar's filter row, with the bottom
  toolbar keeping its own copy.
- **A multi-line paste lands and scrolls once.** The reveal below the fold was a tween that kept
  nudging; it is now one idempotent computation from the caret's final row — a second tick with the
  same state moves nothing.
- **The markdown-cleanup plugin collapses dot runs**: three or more to `…`, two to `.`, one and an
  existing `…` untouched — a pure pass, never inside a code span, never across a line break.
  (ADR-0132)
- **A tab whose note is being read aloud shows a speaker** — painted from the plan's own
  `document_id`, accented only while sound is playing, and only that tab carries it.
- **Every spelling threshold lives in `policy.rs`, exactly once.** The investigation the reader
  asked for found no platform confidence knob — `NSSpellChecker`'s guesses are an ordered list with
  no scores, so the only control is how deep the plan reads (`PLATFORM_GUESS_DEPTH = 1`, unchanged).
  The sweep moved five inlined copies of three numbers into named constants, pinned by tests.
  (ADR-0134)

## Iteration 86 — the line stops moving under the cursor, a table scrolls instead of squeezing, and the bar stops carrying news — 2026-10-20

- **Selecting text no longer changes the line's width.** The reader reported a one-or-two-pixel shift
  that *alternated* as the selection grew, and a wave at the start of a line shifting the whole line.
  Both were one mechanism: every decoration was a `HighlightStyle`, a highlight range becomes a
  `TextRun`, and gpui's `layout_line` inserts a zero-width non-joiner between two consecutive runs of
  the same font so CoreText cannot form a ligature across them. The ZWNJ is zero *width* but it is a
  character the shaper sees, and it changes the advance of the space before it. Measured with CoreText
  on the reader's own sentence at PT Sans 17 px: the whole string puts the space before `но` at
  x=494.547, the same string split there with a ZWNJ puts it at 495.907 — **+1.36 px**, and the sign
  depends on which side of a space the boundary falls, which is the alternation. The fix is not a
  measurement correction: **every decoration the reader causes is now a paint layer over a fixed
  layout.** `PreparedBlock` grew `paint: Vec<(Range<usize>, DecorationKind)>` in layering order,
  `push_composed_highlights` became `push_syntax_highlights` (syntax spans only), and the palette and
  the underline geometry moved into `decoration_background` / `decoration_underline`. The painted wave
  reproduces gpui's own underline line exactly — `padding_top + ascent + descent * 0.618` — so a waved
  link does not show two lines a pixel apart. `decorations_do_not_change_the_shaped_run_set` asserts
  `decorated.highlights == bare.highlights`, so the claim is checked rather than assumed. (ADR-0126)
- **A table too wide for the column now slides instead of being cut off, and one gesture moves one
  scroller.** The columns were never squeezed: `distribute_table_column_widths` implements CSS 2.1's
  automatic layout and refuses to go below min-content, so the row was already wider than the readable
  column — and was painted past the frame's right edge and clipped by the window, which is
  indistinguishable from squeezing. The frame now clips, the cells live in a strip laid out at
  `max(natural_width, readable_width)`, and the strip is shifted by one offset **per table** — keyed by
  the projection's `table.group`, not by row, because a per-row offset shears the columns apart at
  whichever row boundary the reader is looking at. The wheel needed a second pass: the reader found
  that on a trackpad one swipe moved *both* the note and the table. Two reasons, and the second is
  structural — a trackpad gesture is never one axis, so "does the delta have an x" is true for a swipe
  meant to go down; and `List::paint` registers its own wheel listener *after* painting its items,
  while the bubble phase runs in reverse registration order, so **no row handler can outrank the list
  that contains it**. The table therefore claims the gesture in the **capture** phase — the only phase
  that runs before the bubble phase and can suppress it — and only when the horizontal component
  dominates (`|dx| > |dy|`, ties to the page) *and* the table can still move that way; at either edge
  the gesture falls through so the note stays scrollable over a wide table. A `Lines` delta is
  converted with the window line height instead of `px(0.0)`, which multiplied it by zero.
  (ADR-0127, ADR-0129)
- **The status bar carries state, not news.** `AppModel::status_message` is deleted. It was a slot
  nothing reliably cleared — "Moved X to the InkVault trash", "Saved original file", "Reloaded from
  disk" sat under the editor for the rest of the session — and ADR-0085's partial fix had only moved
  Git's messages off it. The remaining writers now go through `show_notice`, whose `TransientNotice`
  carries `expires_at`, so "does it go away" is a property of the type rather than of every writer
  remembering. Thirty-six `show_notice` call sites replace fifty `status_message` writes; the bar's
  message slot is removed from the render, not emptied — the bar shows the save state and the
  document's own numbers, both derived per frame from current state. (ADR-0125)
- **The red wave lands under a whole word.** The incremental spell-check window applied its 96-byte
  margin *after* snapping to a word boundary, which undoes the snap: the margin lands inside whatever
  word sits there and the checker judges that fragment — `Подсветка` arrived as `етка`, `Механизме` as
  `ханизме`. The order is now margin → character boundary → word boundary, and the invariant is
  tested at the boundary for the first time: a space inserted every 11 bytes of a 13 141-byte note,
  both edges asserted to be word edges for every window the shortcut produces, plus the same claim
  through the real system checker. (ADR-0128)
- **A list marker is the text the note contains.** `- item` used to display `• item` on an inactive
  line, through a `VisualRun::Replacement` — one visible token standing for two source bytes. That is
  also why **text at the start of a bullet could not be selected**: a drag whose anchor lands on a
  collapsed token has no byte to grow from. The substitution is now `LIST_BULLET_SUBSTITUTION`, a
  **compile-time constant, off** — the reader asked for a code constant rather than a setting, so
  flipping it is one line and every consumer follows. The two marker arms are merged; the marker is
  ordinary text carrying `TextStyleId::ListMarker`, accented exactly as the bullet was. (ADR-0124)
- **A ` ```markdown ` fence is highlighted as Markdown.** `markdown` was mapped to `Family::Markup`,
  which knows only comments, strings and numbers — so a Markdown sample had nothing a Markdown reader
  would recognise coloured, and worse, its `"quotes"` and `42` were coloured as if the sample were
  JavaScript. `Family::Markdown` now has its own scanners — comments, inline code, headings, quote and
  list markers, links, strong, emphasis and strikethrough — drawn in the editor's own Markdown palette
  so the fence looks like the note it demonstrates, and `markdown_prose_keeps_its_quotes_and_numbers_
  plain` keeps the set from swallowing text that is not syntax.
- **Answering the network-image prompt no longer jumps to the top of the note.** The dismissal path
  cleared `editor_list_document`, and `sync_editor_list` treats an unknown document as a document
  change: it drops the scroll anchor and rebuilds from the top. Only the projection had actually
  changed, so only the projection is dropped now; the rows are rebuilt from the new answer while the
  reader keeps their place.
- **Fourteen audit guards repaired, and nine proved non-vacuous.** Three named tests this iteration
  renamed, two read deleted functions, one read a `wavy: true` that moved, one sliced past the code it
  asserted on, and one asserted the status-bar slot that item 4 removed — that one now asserts the
  opposite, and the iteration-66 Git guard keeps its own half. The `code-block spacing` guard had
  silently rotted further: its needle was a bare `if is_code`, and the function contains five other
  `if is_code` expressions, the first 11 kB earlier, so it was satisfied by the wrong text and could
  not have failed. It now anchors on the dispatch arm (`} else if is_code {`) and on the hidden arm's
  height constant. Every guard this iteration authored or rewrote was proved non-vacuous by mutation —
  fifteen probes, each mutating one source file the way a regression would and restoring it
  byte-for-byte. The audit reports **PASS=904 FAIL=14** against a `git worktree` baseline at `HEAD` of
  **PASS=898 FAIL=14** — the same fourteen pre-existing failures, and six net new guards.

## Iteration 85 — the paste matches Obsidian, a bracket stays inside its link, and the timer asks before it commits — 2026-10-20

- **The rich paste now produces what Obsidian produces, byte for byte.** The reader pasted the same
  clipboard into Obsidian, into InkVault and into bare Sublime Text and supplied all three files; the
  payload happened to still be on the pasteboard, so the exact 62 480-byte HTML was captured rather
  than reconstructed, and `diff -u ins-obsidian.md ins-ink.md` turned "Obsidian is smarter" into
  **three** hunks — everything else, including lists, rules, blockquotes, the fenced block with its
  column padding, and the `[[1](url), [2](url)]` citation lists, already matched. The captured payload
  now converts to a file `diff`-identical to Obsidian's, 46 lines from 62 480 bytes.
- **`****bold****` is `**bold**`: an emphasis writes only what the text does not already carry.**
  Google Docs and several other editors publish `<strong><span style="font-weight: 700">…</span></strong>`,
  and the converter opened one delimiter per *element*, so the two sources made two pairs. The
  converter now carries the style actually in force, an element contributes only
  `InlineStyle::added_over(outer)`, and each frame remembers the style from before it opened so
  closing restores what the parent established. An element that adds nothing still pushes a frame —
  otherwise open and close desynchronise for every ancestor — but that frame writes no delimiter. `==`
  joined the same model, because `<mark><strong>` is a real nesting; inline code stayed a literal
  marker, since no publisher restates `` ` `` in CSS.
- **A bold link is `**[label](url)**`, not `[******label](url)******`.** Delimiters are held back
  until there is text to hug (the whitespace rule from iteration 15), but the anchor's `[` was written
  eagerly, so every pending opener landed *inside* the label and closed after the destination — not
  merely ugly, invalid Markdown, so the bold was lost as well. The anchor arm now places the
  held-back space and flushes the pending openers **before** the bracket, which is also why
  `one / **[B](url)**` no longer becomes `one /** [B](url)**`.
- **A destination escapes its parentheses.** `[x](…/Godot_(game_engine))` ends at the first `)`: the
  link points at a truncated URL and the remainder becomes text. `escape_link_destination` escapes
  `(` and `)` in the destination only — parentheses in the label are ordinary text — and images go
  through the same escaper.
- **A link now opens at the innermost unmatched bracket.** `[[1](url)]` displayed as `[1]` with the
  closing bracket in body colour, because the display map's hand-written scanner took the first `[`
  as the opener and painted `[1` as the link. CommonMark opens at the inner one — a `tree-sitter-md`
  dump of the same text agrees — so `label_brackets_are_balanced` disqualifies an opener whose label
  leaves a `[` unclosed and the scan advances one byte. The rule is a property of the label, not of
  the neighbouring character, so a balanced `[a [b] c](url)` keeps working. The visible text is
  `[1]` either way, which is why the defect survived review; the regression tests therefore assert
  the **runs** — the link-styled run must spell exactly the label and the leading bracket must be
  `Body` — and a test on `visible_text()` alone would have passed before the fix.
- **Eleven tests, and a fix that is told apart from an over-fix.** Eight
  (`rich_clipboard::obsidian_parity_tests`) pin one paste shape each, including the two that must not
  change: emphasis opening *inside* a label stays inside it, and a `<pre>` block keeps its padding and
  its line count. Three display-map golden tests cover the single link inside literal brackets, the
  `[[1](url), [2](url)]` shape (the link runs spell `12`), and a balanced-bracket label that must
  still be a link. Each fix was reverted alone as a probe and turned exactly its own test red; the
  bracket probe leaves the balanced case green, so the check is not an over-fix. Gates: fmt and
  clippy green; **1020 passed, 0 failed** (612 app — was 597; 209 core — was 208; 38 display-map
  golden — was 35); the source audit is **898 PASS / 14 FAIL**, eight new guards over the
  iteration-84 baseline of 890, with the sorted FAIL list `diff`-identical to it. `cargo deny` is not
  installed here → **not-run**, not passing.
- Four decision records (ADR-0120…0123). One existing guard was re-pinned rather than deleted:
  "emphasis delimiters are written only once they have text to hug" asserted the old
  `open_emphasis("**", "**")` arms, so it now pins each whole new arm — a prefix pin would still pass
  if one tag were rewired to a different style, which is the vacuity trap two iterations in a row
  have already caught. Not changed, and named because the reader asked about escaping in general:
  `escape_markdown_text` still escapes only backslashes — escaping literal `*`, `_`, `#` and brackets
  in copied prose would break the browser citation lists the payload is full of, and Obsidian does
  not escape them either.
- **The timed auto-commit records the reader's writing, not every path Git noticed.** The reader's
  vault settled it: fifteen commits whose entire content was bookkeeping — fourteen
  `InkVault automatic commit` and one `InkVault staged changes` — a `.DS_Store` from the Finder, and
  a single line of `.inkvault/vault.json` rewritten by a sidebar toggle. Two faults, two answers
  (ADR-0122). First, `commit_all` staged **every** row `git status` reported, and the snapshot holds
  the app's own state because it is a path like any other. Second, a status row is not a change:
  `git status` says a path *may* differ, the index says whether it does, and a byte-identical rewrite
  used to surface as `There are no staged changes to commit` — an error for a timer the reader never
  started. The policy now ships as a table: **`.md` notes, `.inkvault/vault.json` and
  `.inkvault/trash/**` are always committed** — the trash because a rescued deletion is the pairing
  iteration 83 promises, and a trashed picture travels whatever its extension — **`.DS_Store`,
  `Thumbs.db` and `desktop.ini` never are** (by whole file name, so a note named `desktop.ini` is
  still a note), and **everything else waits for the reader**: with `AutoCommitScope::NotesAndConfig`
  a pasted picture stays in the Source Control panel until it is committed by hand, because a
  15-minute timer must not fold a 40 MB video into history on its own. After `git add`,
  `staged_changes_exist` asks the **index**; nothing staged means no commit and, through
  `CommitOutcome::notice()`, no notice either. Skipped rows are never hidden — the timer loses the
  authority to decide what history is, the reader does not.
- **Media in history is one settings row away, and it goes through Git LFS** (ADR-0123). *Media in
  automatic commits — Off/On* sits directly under the interval on both settings surfaces, and the
  tick reads it when it fires, so a choice made while the timer waits applies to the next tick. With
  it on, the first media commit configures the repository once: `git lfs install --local` (the
  repository's config, never the reader's global one) plus a managed `.gitattributes` block marked
  `# InkVault: media through Git LFS`, covering `png jpg jpeg webp gif bmp tiff tif svg mp3 m4a wav
  mp4 mov webm pdf`. The marker is the idempotence key, so a second media commit rewrites nothing and
  a `.gitattributes` the reader wrote for their own patterns is appended to, never replaced; the
  mapping is staged **in the same commit as the first media it routes**, so one commit explains
  itself. It runs only when a media commit is actually about to happen and only when `git lfs version`
  answers — without LFS the same commit happens against ordinary blobs, because the reader asked for
  media in history and the smaller promise is the one that cannot break a clone. Measured: `git show
  HEAD:media/pic.png` returns a blob starting `version https://git-lfs` (git-lfs 3.8.0 on this host),
  and a second tick rewrites nothing.
- **Seven tests in the app crate and one in core, with four new guards**, each guard probed by
  mutation: an early `return true` in the scope rule, the index probe removed, the settings row id
  changed, and the `.gitattributes` staging removed — each turns exactly its own guard red. The core
  test pins that the preference defaults off and reads as off from a settings file written before the
  field existed. The existing trash tests, which drive `commit_all` end to end, stayed green: the
  filter did not swallow the rescue. Gates: fmt and clippy green; **1020 passed, 0 failed** (612 app
  — was 597; 209 core — was 208; 38 display-map golden — was 35); the source audit is **898 PASS /
  14 FAIL**, eight new guards over the iteration-84 baseline of 890, with the sorted FAIL list
  `diff`-identical to it. `cargo deny` is not installed here → **not-run**, not passing.

## Iteration 84 — deleting text no longer aborts the app, the spell checker stops paying a 331 ms launch, and a rename never depends on Git — 2026-10-19

- **The crash on deleting text was ours, and it is fixed.** The reader's report — "каждый раз
  происходит когда пытаемся удалить текст из заметки" — resolved to
  `gpui-0.2.2/src/platform/mac/text_system.rs:448`, where `layout_line` slices a row with
  `TextRun::len` (a **byte** count) and aborts when that offset falls inside a character. The length
  came from our own decoration: the incremental spell-check pass of iteration 82 compared a range in
  the *pre-edit* text against a window in the *post-edit* text, so a deletion made the window look
  `delta` bytes short, ranges the window had just re-scanned were shifted instead of dropped, and in
  a Cyrillic run every odd byte is inside a character. `SpellcheckMemory::merge` now converts the
  window into the remembered text's coordinates exactly once, through a typed `ScanWindow` that a
  plain range cannot impersonate, and a shifted range is kept only when it lands on character
  boundaries. Two further layers are kept on purpose: the highlight composer snaps every decoration
  to a character boundary — **and snaps the containment test with it**, because the first build
  snapped only the boundaries and lost the wave entirely — and the shaping path asserts the
  invariant in debug and floors/ceils in release. Three tests cover it, one of them reproducing the
  "half a Cyrillic letter" range directly.
- **The spell checker is no longer 331 ms behind.** That is what `/usr/bin/osascript -l JavaScript`
  cost before examining a single word, and every pass paid it — which is why the incremental scan of
  iteration 82 was never felt. The pass now drives `NSSpellChecker` in-process through the
  `objc2-app-kit` bindings the pasteboard reader already uses. The algorithm is the bridge's,
  unchanged, because it is what makes a mixed Russian/English note work: whole-document language
  identification off, one run per Unicode script, and a word counts as misspelled only where **every**
  dictionary for its script agrees. Measured: the three tests that drive the real checker — one of
  them a live AppKit call — finish in 0.15 s together. The JXA bridge stays as the fallback and logs
  a warning when it is used. This is the workspace's third audited `unsafe` exception: one
  expression, pinned by path, and bounded by the audit against `transmute`, raw pointers and
  `from_raw_parts`.
- **A half-typed word stops staying underlined.** `rebase_source_ranges_after_edit` kept a range when
  the edit landed exactly at its end — right for a separator that closes the word, wrong for a letter
  that extends it: the range then covered the first half of the longer word until the next pass
  answered, which is the reader's "half a word stays marked for a couple of seconds". The rebase now
  asks `inserted_text_closes_a_word`.
- **Renaming a file with uncommitted changes works.** The preflight asked only "does Git know this
  file", so the refusal arrived after the reader had already chosen "rename with history" — and the
  rename was lost. It now answers a four-state `RenameHistory` (preserved / dirty / untracked / no
  commits), and a rename Git cannot carry happens anyway with a notice naming the reason. A `git mv`
  or commit that fails afterwards rolls back and performs the plain move. `RenameOutcome` is typed, so
  "renamed without history" is a success with a reason rather than a `Git rename failed`.
- **Follow-the-file centres only what is off screen.** Every activation re-centred the list, so a
  click on a row already in view moved it under the cursor. The queued reveal now carries a strategy
  — `CentreIfOffscreen` for follow and for the toolbar's reveal, `Centre` for a row the app just
  created — and visibility is the row's last painted rect against the list's viewport, with half a
  pixel of slack.
- **Auto-commit gains five minutes and once a day.** The cycle is
  `off → 5 → 15 → 30 → 60 → 120 → 360 → 1440 → off`, and the last rung is labelled "Once a day" from
  the same constant the ladder uses, so the step and its name cannot drift apart.
- **A backtrace recipe, so the next crash does not need a hand-written command.**
  `just run-backtrace` builds the `profiling` profile — the one profile that keeps symbols — and runs
  it with `RUST_BACKTRACE=full`, teeing everything to a timestamped log in `tmp/` (gitignored).
  `just run-package-backtrace` does the same for the packaged artifact on this host: on macOS
  `dist/InkVault.app`, or `--app /Applications/InkVault.app` for the installed copy. The two exist
  separately because the release profile sets `strip = "symbols"`: the packaged run proves the
  shipped binary still crashes, and only the local run can name the function (measured: 16 378
  symbols against 0). Both work on macOS, Linux and Windows; on Windows a non-debug build is a
  GUI-subsystem program with no console, so `--profile dev` is the one that prints a backtrace there.
- Five decision records (ADR-0115…0119); the unsafe-exception guard widened to three audited modules
  and bounded; three guards re-pinned to the new shapes (rename preflight, follow/reveal, created-file
  reveal), each proven non-vacuous by a mutation probe — the follow guard's first version passed on a
  *doc comment*, which is why it now pins the construction. Ten new tests (597 app tests). The
  audit's failure set is byte-identical to the iteration-83 baseline (890 PASS / 14 FAIL, all
  pre-existing).
- **The source audit runs its guards in stripes: 119 s → 28 s, same report.** Nothing in it was slow
  — the slowest guard was 2.3 s — but 904 guards make ~2704 searches and each one is a `git grep`
  process, so `checks` accounted for 116 s of a 119 s run. It is ~5000 process launches, and launch
  cost is the whole cost. Three changes, none of them to a guard:
  (1) the script now drives itself — the top-level process starts N copies with
  `INKVAULT_AUDIT_STRIPE=k/n`, each runs the guards whose index `% n == k` and appends
  `index ⇥ status ⇥ ms ⇥ label` to a shared file, and the driver prints them sorted by index, so the
  report is the same 904 lines in the same order, verified by `diff` against a serial run;
  (2) all 219 python heredocs run `python3 -S -`, because 62 ms of every launch was `site` doing
  nothing the guards use (79 ms → 17 ms measured, ~13.6 s of the run);
  (3) four workers by default rather than eight, because eight buys 8% and costs 50% more energy.
  **No guard was removed and no assertion weakened.** A worker that dies cannot be mistaken for a
  shorter audit: each appends `#done ⇥ <guards walked>`, and a shortfall makes the driver name the
  missing guards and exit 1 with `SUMMARY: INCOMPLETE` — probed by making one worker `exit 7` on
  guard 5. Measured on an 8-core host: 80.3 s at one worker, 28.2 s at four (3.4 cores, 1.22× the
  energy), 26.1 s at eight (4.5 cores, 1.48×). `INKVAULT_AUDIT_JOBS=2` is the cool setting (~45 s,
  ~1.9 cores); `INKVAULT_AUDIT_SERIAL=1` restores one process.

## Iteration 83 — the trash catches deletions made outside the app, and the player row loses its duplicate — 2026-10-19

- **A file deleted in Finder or another editor is now rescued into the git trash.** Until now only
  an in-app delete reached `.inkvault/trash/`; the auto-commit recorded an external deletion as a
  plain loss whose only copy hid in history. The commit-all path (auto-commit timer and the manual
  button) now extracts every externally deleted tracked file's last committed version into the
  trash under the same reversible name and commits the pairing with the usual `InkVault-Trash:`
  trailers, so `git log --follow` links the history and the last version lives in the trash forever.
  Deletions of files Git never committed have no version to extract and are skipped; a copy deleted
  from the trash folder itself is never rescued back; a failed rescue commit rolls its copies back
  so a retry never stacks duplicates.
- **TTS player row, corrected** (reader report against `tts10.png`): the spoken-text preview is cut
  to at most eight characters with an ellipsis, painted in the muted colour, in a fixed-width
  window; the duplicate "go to the spoken position" button — same glyph as the follow toggle,
  which itself jumps when enabled — is retired, and follow's icon now actually paints its state
  (accent while following, warning when the spoken note is not the one on screen — the colour
  previously sat on the wrapper div and never reached the SVG glyph); the render-to-file control
  wears a proper download icon (down arrow onto a line) instead of a speaker; the seek timeline's
  click targets grew from a 7 px sliver to full-height cells that a mouse can reliably hit, and
  the **120-bucket scale of the floating panel is back** — the row had squeezed it to 36 and a
  1 000-segment note lost most of its sections; every bucket carries the old "Chunk X of Y ·
  click to seek" tooltip. The transport button is accent **only while sound is made** — playing,
  or the spinner on the way into playback; a paused session is grey. The file chip hugs the
  preview as one "name preview" phrase, capped at twelve characters; the scrubber stays the row's
  only growing element (fixed 64 px preview, fixed 48 px counter), so its width is a function of
  the row's width alone — only a resized window or a sidebar moves it, and the chip remains the
  one element that collapses on a narrow window.
- Three audit guards re-pinned onto the folded player shape (iterations 36, 59, 63); the audit's
  failure set is byte-identical to the iteration-82 baseline (14, all pre-existing). Keeper tests:
  three new trash-rescue tests (587 app tests). Guards: one new "rescued before the loss is
  recorded" guard, mutation-probed non-vacuous.

## Iteration 82 — seven reports: a delete is a commit, images render, the player is a row, and the reveal belongs to a hidden panel — 2026-10-18

- Second correction (same day, from the reader): the **flat list is notes only** — image files
  appeared in it because the filter excluded only folders; the filter now names Markdown, images
  live in the tree, and a test plus an audit guard pin both halves. And **an image opens a
  preview tab**: single-clicking an image in the file tree opens a tab in the editor area that
  paints the picture — centred, fitted to the available area (paint-time, downscale-only) —
  with "Loading…" and "Preview unavailable" states. The tab has no document by design, so find,
  spellcheck, read-aloud and the minimap keep their empty-tab behaviour untouched; the decode
  rides the one shared image worker under a synthetic owner that can never splice an editor row.
  Double-click still hands the file to the system viewer.
- **Floating sidebars, corrected.** The reveal now belongs to a *hidden* panel — an enabled panel is
  an ordinary child of the layout and never moves (the first build had the trigger inverted). The
  reveal is a tween (`ease_out_quint`) with slide-in and slide-out, the overlay is inset, rounded and
  its own scroll boundary — a wheel over it moves the panel's list and nothing else — and it closes
  only when the pointer leaves leftward or off the window's top or bottom edge. The resize seam
  ownership was rebuilt with it: the band owns `ResizeLeftRight` only while it is painted, so
  toggling a panel away from under the pointer can no longer leave the cursor stuck for the session.
- **macOS spelling keeps up with fast typing.** The check worker coalesces at a 140 ms floor instead
  of debouncing, so the first keystroke after a pause is scanned immediately and a held key costs one
  pass per floor instead of one per character. A pass scans the changed window and merges it into the
  remembered answer (its cost does not grow with the note), and a stale answer is rebased by the
  edit's length change instead of being discarded. A wrong-layout word (`ghbdtn` → `привет`) is
  scored at its own level and outranks the system checker's same-script guess at a boundary.
- **A delete is a commit.** In a vault with a repository, deleting moves the note into
  `.inkvault/trash/` with one commit per gesture and per-file trailers, so `git log --follow` still
  walks the note's life. The trash is a flat list (Option+click on the file-tree or flat-list rail
  button) with restore and purge; it is capped at 250 MB, oldest first, whole files only; Settings
  warns when `.git` exceeds 500 MB and twice the live text — advice and numbers, never an action.
  Untracked notes are trashed too (renamed and staged), which `git mv` alone refuses.
- **Images render.** Local, network and base64 `data:` images paint through one decoder with one
  identity rule: a data URI keeps the projection key, everything else is hashed from its resolved
  target, so `media/a.png` in two notes is two pictures. A note showing a network image asks once —
  ignore / load from the network / download into `media/` and rewrite the links — and the rewrite is
  revision-bound: a note that changed while images downloaded gets its files but not a silent splice.
- **The Read Aloud player is a composition row**, not a floating card: 40 px, editor width, above the
  find panel and flush with it, blocking the editor's pointer like every other row of chrome. One
  transport control means "carry on from here"; minimise keeps playing, close stops and removes. The
  row names the note it is reading — from the play plan, warned when it is not the note on screen —
  and the status-bar speaker reveals both.
- Correction (same day, from the reader's first run): every network image failed with
  `curl: (1) Protocol "https" disabled` — the fetch had asked curl for `--proto "=https,=http"`,
  where curl's grammar attaches the `=` to the whole list and the second element invalidates the
  set. The fetch now asks for `=https,http` (pinned by a test that also forbids the broken
  spelling), and both failure messages say what they mean. curl ships in the system PATH on macOS,
  Windows 10 (April 2018+) and mainstream Linux — no machine customization assumed. The rest of the
  network surface was audited: the plugin TTS edge's proto grammar was already correct and its
  missing `--location` is the checked-origin rule working as designed.
- Five decision records: ADR-0110…0114 (a delete is a commit; the reveal belongs to a hidden panel;
  the spelling floor and the layout conversion; image identity and the network-image prompt; the
  player is composition). Worklog: `docs/working/inkvault-iteration-82-worklog.md`; report:
  `docs/iteration_reports/inkvault-iteration-82-report.md`.

## Iteration 81 — fourteen reports: the readouts stop describing a different document, floating sidebars, and a quote that wraps — 2026-10-18

- Fixed the **half-second desync after any width change** (sidebar, minimap or line-counter toggle).
  Three quantities were answering "how wide is a row": the editor shaped at one width, the minimap's
  row model was computed at `settings.minimap_max_columns` (83) by a worker 400 ms later, and the
  scrollbar's thumb length was derived from that model. The width is now published once per frame by
  the row builder itself (`editor_wrap_columns`), from the same `readable_width` and `ch_advance` it
  shapes with, and a snapshot computed at any other width is rejected in the frame the width changed.
  ADR-0104 supersedes the wrap-aware extent of ADR-0084.
- Fixed the **scrollbar reaching the bottom while a page of text remained**, and the **jerks under
  uniform scrolling**. The thumb's extent is the measured capture — the number of source lines the
  viewport shows — instead of a settings estimate scaled by a wrap ratio, and the position is read
  one captured row at a time: the old arithmetic multiplied a row's hidden fraction by its block's
  whole source-line span, so a ten-line paragraph reported the viewport five lines lower than it was.
  `editor_scrollbar_frame` is now the single place the estimate and the measurement are reconciled,
  and the render, the drag target and the minimap band all call it.
- Fixed the **viewport jump on every keystroke inside a long wrapped paragraph**. The coarse reveal
  pass compared a row's painted edges with the viewport, which says nothing when the row is taller
  than the viewport — and a long wrapped paragraph is one block and one row, so it answered "scroll
  up a screenful" on every keystroke and the shaped pass pulled it back. The pass now declines a row
  it cannot see the inside of, and declines a capture taken at another scroll offset.
- Added **floating sidebars** (Settings → Interface → Floating sidebars). On, the two panels leave
  the layout — the editor gets the whole width — and each appears as an inset, rounded, shadowed
  overlay when the pointer reaches its window edge, showing the mode it was last in (tree, flat list,
  git changes; outline). Off is the ordinary shell, unchanged. No reveal animation yet.
- Fixed the **find/replace field taking the accent border on focus**: its border no longer answers
  focus, so the field reads as a field rather than as a selected control.
- Fixed the **status bar's sticky "Search match: <long path>"**: a search jump now announces itself
  through the notice channel, which retires itself, and names the file rather than its path.
- Fixed the **Cmd+P spinner disappearing while the search was still running**: `search_is_busy()`
  answers "the answer is still incomplete" — a dispatch pending in the debounce window, a request in
  flight, or a query/scope/options change the last dispatch does not describe — and both surfaces read
  it.
- Gave the **Settings theme "Apply" button** its own shape: the one decision in the block is now the
  only accent-filled control in it.
- Typing an **opening quote over a selection now wraps it** (`"`, `'`, backtick, `“`, `‘`, `«`, `‹`),
  keeping the word selected with one undo — the same gesture as Cmd+B. ADR-0105.
- Made the **correction underline its own theme role** (`spelling.correction_underline`). It was
  painted in `link`, which on Horizon is a red, so a correction read as an error. Every built-in
  variant states its own neutral value. ADR-0106.
- Added the **Horizon Bright** light appearance, from the repository's `horizon-light.json` palette,
  with white chrome (`background`, sidebar, tab bar and editor) so the warm cast only marks hover,
  selection, accent and search — and `text.muted`/`icon.muted` darkened to `#6E655F` to clear the
  4.5:1 contrast floor the loader enforces.
- **Follow-up after the first run** (ADR-0107, ADR-0108). The scrollbar's measured top now reads the
  block's first source line instead of adding the block's range start to it (which doubled it); a
  width change re-models the minimap immediately instead of after the 400 ms typing debounce **and
  resets the virtual list's cached row heights**, so the re-layout is no longer lazy over half a
  second; `Escape` closes the command palette even while the caret sits in a word — the correction
  popup's key context is disarmed while the palette is open, because its *binding* was claiming the
  key before the palette's handler ran; an edit no longer re-pins the viewport while the caret's own
  row is on screen; re-selecting the file you are already reading no longer scrolls the note to its
  first line; and Horizon Bright's chrome is white. The scrollbar extent stays the raw measurement:
  its length varies a little while scrolling (a line-denominated extent; other editors use a pixel
  total), and holding it made it re-adopt as a step — which read as the old jerk.
- **Follow-up after the fourth run** (ADR-0109). The reader isolated the remaining editing jump to
  insertion alone — deleting characters never moved the view — because printable characters arm two
  movers backspace never arms, and both fired on a wrapped row the viewport cuts. The coarse reveal
  now refuses **any row the viewport cuts** (a row that fits but is partly scrolled out is the
  reader's own place; its edges say nothing about where the caret sits inside it), and an edit whose
  block count is unchanged no longer re-pins the viewport while the caret's row merely touches the
  screen. Insertion and deletion now behave alike: the view moves only to bring a genuinely
  off-screen caret row in, by the minimal distance.
- Measured the **macOS spell checker** instead of guessing at it: ~0.10 s fixed (`osascript` launch
  plus JXA compile), ~0.27 s for a 14 KB mixed Russian/English note, plus the worker's 180 ms
  debounce. The API is the right one (`NSSpellChecker`); the language lists are now read once per
  pass instead of once per flagged word. The gap that remains — the pass always starts at offset 0 —
  is named in the iteration report.
- Pinned the **punto-switcher's layout candidate**: a word typed in the wrong layout is offered as a
  `Structural` candidate and is the only candidate that can rescue it, since its edit-one
  neighbourhood is empty.
- Designed (not implemented) the **Git trash** and **notes in their own windows**: `.inkvault/trash`
  with `git mv` and trailer commits, a 250 MB cap and a `.git` size warning; and the multi-window
  work, which needs the per-window `VaultModel` extracted into an entity both windows hold. Both
  designs are in `docs/working/inkvault-iteration-81-worklog.md` §7.

## Iteration 80 — nine reports: the find bar becomes a bottom panel, the font filter becomes a real field, and the chrome answers to the reader — 2026-10-17

- Reworked the **in-file find/replace bar into a bottom panel** in the Sublime-Text style. The bar
  was an overlay pinned over the editor's top edge, covering prose; it is now a composition row of
  the window's column between the content row and the status bar, so opening it pushes the note
  *and both sidebars* up and closing it gives the space back. With the collision gone the width
  model retired whole — `FindBarWidth`, the widen/narrow toggle, both glyphs and the four width
  constants. The rows, options, counter and column template keep their construction. ADR-0100
  supersedes the width-model sentence of ADR-0050.
- Fixed the **Settings font filter** by giving it the workspace filter field's construction: the
  text is painted as two halves split at the caret, the caret is a zero-width child between them
  (so it no longer sits after the placeholder or pushes the text aside), it blinks, carries a
  selection, and answers Cmd+A/C/X/V, arrows with Shift, Home/End, click-to-place, double-click
  word and triple-click all. The planned `FilterTarget::FontPicker` variant was withdrawn: it would
  have given `index()` a slot past the workspace's per-field arrays.
- **Enter at the end of a word inside a bullet now corrects that word.** The Enter edit arrives as
  one insertion (newline plus indent); `inserted_text_closes_a_word` treated it as a continuation.
  A leading line break now closes the word, exactly as a space does.
- Added **three Settings switches**: the name-filter inputs (tree, flat list and outline headings —
  the outline header falls back to a bare title), the panel action rows (sidebar toolbar and the
  right pane's mode switcher), and the bottom status bar. The resolver's Standard arm reads the
  three preferences instead of hard-coding `true` — the reason earlier switches would have been
  inert. **The font-picker filter is never hideable**: it is not a shell key, so no profile, policy
  or row reaches it. The status readouts stay their own row ("Status readouts", per ADR-0054 §3).
- Fixed the **`.md` extension flashing in the file list during a rename**: the pending rename
  preview labels Markdown rows with the stem in the tree and the flat list, the way the committed
  row already did.
- Made the **Read Aloud highlight themeable**. The painter read a hard-coded yellow constant while
  `read_aloud.line_background` existed as a theme role nothing consumed; every built-in variant of
  every family now states the band as a translucent colour in its own palette. The red and blue
  diagnostic underlines stay apart: `error`/`info` are stated in every family and the loader test
  asserts the hue separation per variant.
- Added a **keyboard shortcut for the Read Aloud player**: Cmd+Alt+P (Ctrl+Alt+P elsewhere) is a
  toggle — the same chord opens and puts the panel away.
- Reduced the **bottom padding at the end of the document** from 140 px to 56 px. The padding is
  content, so the scrollbar's thumb reached the end of its track while the last line was still a
  sixth of a screen away, and the minimap derived the same lie. The top-padding-plus-one-row value
  keeps the caret clear of the bottom edge, and the minimap still converts the one constant.
- Fixed the **active find-match highlight ignoring the theme**. The role existed since ADR-0050,
  but no JSON token reached it, so the active match stayed yellow in every theme while the plain
  match wore the theme's own fill. Themes now state `search.active_match_background` — every
  built-in variant does, in its own match hue stated stronger, never the plain colour, the
  selection or the spoken band (ADR-0101).
- Added **keyboard shortcuts for the shell profiles**: `Cmd+Ctrl+Alt+S` → Standard, `C` → Code,
  `N` → Notes — the profile initials under all three modifiers. The two-modifier spelling turned
  out to be unreachable: the OS consumed `Cmd+Alt+N` before the window saw it, and the digit family
  is the three headings; with three modifiers no system binding competes. Because GPUI's `cmd` is
  the platform key (⌘ / Win / Super), one binding per profile covers every platform. The handlers
  are thin on purpose: the refusal rules belong to `select_profile`, so a chord and a menu click
  cannot disagree. The profile rows in the `⋯` menu now name their chord at the trailing edge
  (`⌃⌥⌘S` on macOS, `Ctrl+Alt+Win+S` elsewhere), so the keyboard route is readable where the
  pointer route lives (ADR-0102, then ADR-0103 for the third modifier).

## Iteration 79 — fourteen reports: one newline is a new sentence, the flat list gets its scrollbar, and four new palettes — 2026-10-17

- Fixed **autocorrect capitalization after a single newline and after a list marker**. The boundary
  rule and the underline pass had disagreed since iteration 73: the pass accepted one `\n`, the
  boundary required a blank line, so the underline and the correction disagreed about the same word
  in the same frame. `spelling::case::line_prefix_opens_block` is now the one answer — empty prefix,
  a bullet (`*`, `-`, `+`, `•`) or `N.` / `N)` — and both callers ask it. `2. пункт` capitalizes
  because the decimal veto moved into the marker test, where `2.5` still fails it. ADR-0099
  supersedes the one sentence of ADR-0091 that said otherwise.
- Fixed the **flat file list having no scrollbar**. `ScrollbarKind::Flat` joins the tree's, with its
  own metrics (two-line rows are taller), drag arm/progress/end and thumb/track ids; the exhaustive
  `match` is what made forgetting a branch a compile error rather than a dead control.
- Fixed the **unpleasant gap under the topbar** in both lists. `py_2` was read as the filter field's
  margin while the field was there and as an accident when it was not; the two ends now answer
  different questions (`SIDEBAR_LIST_TOP_INSET` 4 px, `SIDEBAR_LIST_BOTTOM_INSET` 8 px).
- Fixed the **Git sidebar jumping to the top every few seconds** and the **font list jumping after
  the catalog landed**. The Git list re-derived its follow-reveal on every render — a 2 s status
  refresh repaints — and reset the list on any count change; it now keeps the logical top across a
  count change and reveals the active file once per path. The font list now anchors on the *name* at
  the viewport top instead of resetting to row 0.
- Fixed **renaming a file briefly showing the previous name**. The pending preview was armed at the
  end of the transaction, so the frames between `rename_edit.take()` and the dispatch painted the old
  label. It is armed as soon as the new name validates, and cleared on every refusal path.
- Fixed **cyclic Settings toggles lagging or reading as inverted**. Rows painted the cached
  `target_shell`, which is refreshed asynchronously, so they always showed the previous click. Free
  rows now paint the preference the window writes, soft rows write their value into both copies
  before spawning, and the minimap row goes through the workspace's own setter (which refuses a
  locked row and re-arms the snapshot pump on `Off → Auto`).
- Added a **font filter above the font picker** in Settings: folds case, matches substrings, marks
  the match, `Enter` applies the first hit, `Escape` clears then closes.
- Reworked the **theme section**: one decision block at the top with the day/night/system chips, the
  active theme, and `Apply`/`Cancel` on the left of `Reset defaults` in a single row. The block wears
  the accent while a preview is pending, and the sentence above the chips says "Previewing … — not
  applied yet" instead of "Active now".
- Fixed **paste over-cleaning JSON and other strictly-formatted text**. VS Code publishes
  `<div style="…; white-space: pre;">` with one inner `<div>` per line, not `<pre>`, so the reader
  collapsed the indentation and opened a paragraph break between every pair of lines. Any element
  that asks for preserved whitespace now keeps its bytes and closes on a line break; `pre-line` is
  deliberately excluded because it collapses spaces, and a preserved block is pasted without
  backslash-doubling.
- Added a **Settings row that turns the file hover popup off** (tree, flat list, Git list, note header
  and tab strip at once). It is the eighteenth shell row and the third *soft* one: on by default in
  Standard, off in Code and Notes, and an explicit per-vault choice always wins. `begin_file_tooltip`
  is the single gate, and turning the row off takes a card already on screen with it.
- Added **four colour-scheme families**: `Horizon Dark` (the palette in `horizon.md`),
  `Simplenote Light` / `Simplenote Dark` (monochrome — one grey family, status tones distinguished by
  weight rather than hue), `Catppuccin Mocha` / `Catppuccin Latte`, and `Rosé Pine Moon` /
  `Rosé Pine Dawn`. Every variant keeps `text`, `text.muted` and `editor.foreground` at ≥ 4.5:1
  against its own background, and a new test states that per variant rather than only in aggregate.
- The **flat list's name filter now matches the preview line** too, with the same mark on the second
  line as the name gets on the first. It is behind `FLAT_FILTER_MATCHES_PREVIEW`; the preview half is
  answered from what the app has read, and one query reads at most `FLAT_FILTER_PREVIEW_SWEEP_MAX`
  bodies (512) in the reader's own order, off the UI thread.
- **Shift+Up / Shift+Down in a rename** now select from the caret to the start / to the end of the
  name, on every surface that renames, through one helper.
- **Not done:** correcting a letter that stuck to the wrong word («таког овизуального»). The
  correction spans two tokens and the space between them; the engine's unit is one token, its
  confidence formula is calibrated per token and the eval gate measures it. A cross-token rule is a
  new engine path rather than a local fix, and it would need its own gate — the reasoning is in the
  iteration report rather than a half-measure in the code.
- **Twelve new audit guards, three re-pinned**, all fifteen proven non-vacuous by mutation
  (`guard_probe.py`, `non-vacuous 15/15`). The three re-pins are guards that pinned text this
  iteration changed on purpose: one of them used a fixed `gq -A60` window after a function name and
  stopped reaching its subject once the flat list's metrics arm was inserted above the call, which is
  a character count measuring a file layout rather than an invariant. The audit's fourteen remaining
  failures are the same fourteen that fail on a clean `HEAD` (`PASS=854 FAIL=14` there, `866/14`
  here, and the `diff` of the two failure lists is empty); they are recorded as debt in the report
  instead of being silently re-pinned.
- Added ADR-0099.

## Iteration 78 — Cmd+V replaces the selection instead of being refused — 2026-10-17

- Fixed **paste over a selected region doing nothing**. A selection is an anchor and a head, and the
  head is not always the larger offset: `floem_editor_core` keeps the pair in the order it was made
  (`SelRegion` carries `min()`/`max()` because `SelRegion::new(42, 1)` is a legal region) and
  `Cursor::get_selection` returns that raw pair. A drag from right to left, or an extension with
  `Shift+Left`, therefore produced `start > end`, and `EditorAdapter::insert` fed that inverted range
  straight to `replace`, which refuses it. The paste handler's `.ok()?` turned the refusal into a
  silent no-op, so the reader could delete the selection (backspace and delete-forward normalize the
  pair themselves) and could type over it (the platform range helper normalizes it too), but
  `Cmd+V` and `Enter` did nothing at all. `insert` now normalizes the pair to `min..max`, which is
  where the normalization belongs: it is the one operation every insertion goes through.
- Same fix for **Enter over a backwards selection**, which routes through `insert_markdown_newline`
  and was swallowed in exactly the same way.
- Regression coverage in both crates: three tests in `crates/core/tests/editor_properties.rs`
  (backwards insert, forwards insert at the same offsets, Enter over a backwards selection) and one
  in `crates/app/src/ui/window/tests.rs` pinning the paste contract in both directions. All four
  fail on the un-normalized implementation and pass on the fixed one.
- One new audit guard (`editor insert normalizes the selection so a paste and an Enter replace a
  backwards selection`), proven non-vacuous: it fails on the un-normalized implementation.

## Iteration 77 — the preview read asks the surface the sidebar paints, and the audit harness stops aborting on an apostrophe — 2026-10-16

- Fixed the **empty text previews in the two-line flat file list** on the first frame after a restart.
  The previews were never *late*, they were never **requested**: `request_flat_previews` is the only
  writer of the preview cache and its gate asked the window's **runtime panel** field, while the
  sidebar paints the **resolved** surface. A profile that pins the file surface (`Code`, `Notes`) paints
  the flat list while the runtime panel is still the tree, so the gate rejected every read for a list
  that was on screen and every second line stayed empty until a mode switch moved the runtime field —
  exactly the round trip the reader described. One predicate now answers "what is painted"
  (`sidebar_paints_flat_files`) and both the pump and the queued reveal ask it (ADR-0098).
- No read, no cache invalidation and no per-frame work was added: the predicate is a `match` on an
  already-computed `Copy` struct, and it is *more* accurate than the field it replaces, so the pump does
  strictly less work when a temporary surface is open or the sidebar is hidden. The iteration-73
  division of labour is untouched — the row still reads a cached preview regardless of its mtime stamp,
  so an ordinary save no longer blinks, and the pump still re-reads only the file whose stamp changed.
- Fixed a **queued reveal being silently dropped** under the same pinned profiles: `Cmd+N` armed the
  reveal and `reveal_pending_flat_file` threw it away, leaving it armed to fire on some later, unrelated
  mode switch. Same root cause, same predicate.
- Fixed the **source audit's abort**, which had been hiding 17 failing guards since iteration 74. One
  apostrophe in a prose comment (`popup's`) sat inside a single-quoted guard body, closed the shell
  string early, and turned the next line into a shell command — `assert: command not found`, exit 127,
  with `set -euo pipefail` killing the run before 142 later guards. The audit now reaches its own
  `SUMMARY` line for the first time since iteration 74 (`PASS=847` where a truncated `PASS=705` was
  recorded), and a new checker plus guard (`scripts/audit-quote-check.py`) fails if a guard body ever
  grows a stray apostrophe again.
- Re-pinned the **three iteration-67 flat-list guards** the split and iterations 73–74 had left red (the
  preview gate, the row's stamp-free read, the row-height helper), and iteration 30's speech-projection
  guard, which was green on the regex `normalized.ch = .` — a strictly weaker pattern than the one its
  message named, because the quote characters had been spelled as bare apostrophes. The remaining 14
  stale pins from iterations 52–66 are reported in the iteration report as debt rather than silently
  re-pinned.
- Added ADR-0098.

## Iteration 76 — the Edge Read Aloud token the service now requires, and a proxy every plugin network request can go through — 2026-10-15

- Fixed **Edge Read Aloud**, which Microsoft's read-aloud endpoint had started refusing. Every build
  up to iteration 75 sent the v1 `Sec-MS-GEC` token — the bare SHA-256 of `ticks + client token` —
  and the live endpoint now answers **403 at the WebSocket handshake** to it; the reader saw this as
  the connection being cut off. The plugin now sends the generation-2 token
  (`<16 hex>-<64 hex>`, `Sec-MS-GEC-Version=2-143.0.3650.75`), which the endpoint accepts and
  synthesises audio for. The digest behind it is a deliberately non-standard SHA-256 (a bespoke seed
  state, two schedule tweaks, a replaced round constant and a forged padding length), so it is a
  transcription of `edge-tts` 7.3.1 pinned by **known-answer vectors** produced by that library —
  a single wrong constant would still produce 64 plausible-looking hex characters (ADR-0097).
- Added a **proxy setting for every plugin network request**, in Settings → Read Aloud: the address
  is typed into the same single-line field the sidebar filter uses, and it accepts
  `socks5h://host:port`, `socks5://host:port`, `http://host:port` or a bare `host:port` (read as
  remote-DNS SOCKS5). Both transports honour it — `curl --proxy` for the HTTP providers, and a
  host-opened SOCKS5/HTTP-CONNECT tunnel under `tungstenite` for the Edge WebSocket provider, so no
  new dependency was added (ADR-0097).
- An address that is **empty or malformed is not an error**: the request goes directly to the
  provider either way, and the settings row says which of the three states it is in — nothing
  configured, something unusable (in the warning colour, with the reason), or an address in force
  (naming the address). The value is stored exactly as typed; a proxy changes only *how* the socket
  is opened and never *who* may be contacted.
- Fixed four pre-existing clippy errors in `plugins/read-aloud` (one `unnecessary_lazy_evaluations`,
  three `chunks_exact_to_as_chunks`); the crate is green for the first time.
- Added ADR-0097.

## Iteration 75 — a quieter correction popup, Add to Dictionary, the reader's dictionary in Settings, a wider autocorrect boundary, and an undo that shows what it restored — 2026-10-15

- Restyled the **plan popup**: rounder corners (`rounded_lg`), the correction in the ordinary text
  colour at ordinary weight — the accent colour and semibold were written for the old three-line
  popup and read as noise on the single-line one — and a barely-visible 1 px vertical divider
  between the correction and the close button, the same token the status bar uses to separate
  plugins from system items (ADR-0095).
- Added **Add to Dictionary** to the editor's right-click context menu on a flagged word. The row
  exists whenever the menu carries a spelling answer — including a flagged word with no correction
  to offer — and the menu's height counts it from the first paint, so the menu never jumps. The
  word is written to `spelling-user-dictionary.json` (atomically, capped, honest about words the
  normaliser refuses), the spell-check worker then filters claimed words out of its answer — one
  filtered answer for the red wave, the menu and the autocorrect plan — and macOS's `learnWord` is
  attempted additionally, its failure logged, never surfaced, because it cannot be undone and the
  reader asked for removable words.
- Added **Settings → User Dictionary**: the claimed words listed with their count, a one-click ×
  per row, an empty state, and the explanation that a removed word returns to the wave. The same
  JSON both surfaces edit; each re-reads before it writes.
- Widened the **autocorrect boundary** from space/tab/newline to **every character that is not a
  letter or a digit** — a comma, a bracket, a dash, a quote close a word exactly the way the space
  does. The typing path and the Escape-dismissal word runs are deliberately untouched, so
  hyphenated words stay whole and dismissed words stay dismissed.
- After `cmd+z` takes a correction back out, the **restored word is selected** — Simplenote's
  gesture: the reader sees exactly what came back, typing replaces it, and an arrow key or a click
  dismisses the selection like any other. The selection covers only the changed word (or the whole
  restored window when the word carries decoration) and never the boundary character that closed
  the correction; an undo of some later keystroke never yanks the selection (ADR-0096).
- Added ADR-0095, which supersedes three handbook rules (the popup's §11.1 accent/semibold row,
  §11.5's weight-based accessibility rule, §7.1's enumerated boundary list) and quotes them;
  added ADR-0096, which extends ADR-0093's veto with the selection.

## Iteration 74 — three built-in shell profiles, a find reveal that lands on its hit, and a scrollbar with the default cursor — 2026-10-15

- Added three built-in **shell profiles** — `Standard`, `Code` and `Notes` — selected per vault and
  stored in `.inkvault/vault.json`. A profile is a non-destructive overlay: it decides what the shell
  composes and never rewrites a free preference, so leaving a profile restores the reader's own
  settings. `Code` is the minimal editing shell (no vault selector, no document-control cluster, no
  name filter, no sidebar action strip, no right pane, flat file list, minimap Auto, line numbers on,
  Git reachable as a temporary panel); `Notes` is the note-list shell (flat two-line list, follow on,
  name filter kept, tabs / right pane / minimap / gutter / status bar hidden, no temporary panel).
- Added a **Profile** row at the top of Settings → Interface and a profile section in the `⋯` document
  menu (`Profile: Standard / Code / Notes`, `Exit profile → Standard`, `Settings…`). The `⋯` control is
  now reachable with no document and an empty vault, because it is the pointer route out of a minimal
  shell. Hard-locked rows render the effective value with a lock glyph and the profile that fixed it,
  and carry no click handler at all; the two spelling rows are *soft*, so their toggle is stored as a
  per-vault override that beats the profile's default.
- An unknown profile id is preserved verbatim through every unrelated metadata write and runs as
  `Standard`, with one notice per vault open; a non-string value is a metadata error rather than a
  silent reinterpretation.
- Fixed: **the in-file find bar moved the note but did not show the hit.** The centred pull-up used
  `ListState::scroll_by`, which resolves its distance through the list's measured-height summary — a
  lower bound, because the editor list measures only what it paints — so the viewport landed *above*
  the hit. The pull-up is now addressed by index through the editor's stable source-line unit space,
  the same two steps the scrollbar's own mapping takes (one source→offset mapping in the app, not
  two), and a tween the find bar started is cancelled when the bar stops naming a match.
- Fixed: **the editor's scrollbar showed the text caret on hover.** The bar is painted inside the
  editor body, which sets the I-beam, and gpui resolves a hovered cursor from the deepest hitbox
  outwards; the bar now names the default cursor explicitly (editor, file tree, right pane and both
  Git scrollbars). The up/down resize glyph the bar used to show is still gone.
- Added ADR-0094, which supersedes ADR-0055 §14/§19's `scroll_by` pull-up rule and records the profile
  model, the setter/reveal choke points and the three row kinds.
- Fixed: **every converted Settings row drew its label and description twice**, the outer copy squeezed
  to about one character per line. The conversion had nested the new composed row *inside* the row it
  replaced, and `shell_setting_row` is already a whole row (it calls `setting_row` internally), so the
  outer call contributed a control-less label/description column that `setting_row`'s
  `justify_between` + `flex_1` + `min_w(0)` collapsed to zero width. The envelope is gone from all eight
  converted rows. Two of those rows — line numbers and minimap — live in the **Editor** section, which is
  why the symptom was reported outside Interface as well.

## Iteration 45 — OmniVoice as the loopback default, Auto Reading Style and reviewed voice anchors — 2026-09-17

- Made `omnivoice` the default model of the `loopback-openai` provider while keeping `voxcpm2`
  selectable. The reference-clone voice stays `chernyak`, which both local engines share.
- Made `Auto` (`""`) the default Reading Style and released the previously forced `Narrator` prose
  from installs that never chose a style (`APP_SETTINGS_SCHEMA` 13, with a migration that resets
  exactly the forced value and preserves a deliberate preset or custom style).
- Stopped forwarding an arbitrary Reading Style to OmniVoice. OmniVoice validates `instruct`
  against a closed tag vocabulary and answered the old prose style with
  `400 Unsupported instruct items found in Professional narrator…`; a prose style is now omitted
  and only a fully valid comma-separated tag set (for example `male, low pitch`) is forwarded.
- Stopped sending InkVault's synthetic continuity seed to OmniVoice. OmniVoice profiles are
  stochastic (`position_temperature > 0`), so the seed *is* part of the reviewed voice: the same
  text at another seed is another voice. `voices.toml` pins a reviewed anchor per profile and the
  loopback server now keeps that anchor over a client-supplied seed on stochastic profiles, with
  `OMNIVOICE_ALLOW_CLIENT_SEED=1` restoring client precedence for A/B work. The synthetic anchor is
  still sent for VoxCPM2, whose loopback seed defaults to random.
- Added ADR-0036 and handbook §35.24 for the OmniVoice admission, instruction and anchor rules.
- Moved final TTS text cleanup into the shared speech projection: Markdown markers stay silent,
  colon/semicolon become phrase boundaries and letter/digit-ended spoken units receive a period.
- Made `Preparing` visibly busy with an animated spinner and a highlighted, non-clickable Start
  control, preventing duplicate session starts while the provider is working.
- Added a pause-aware deadline for external audio players: duration-derived for inspectable audio
  and five minutes for compressed/unknown-duration providers such as Edge. A wedged player becomes an
  explicit recoverable error instead of holding Read Aloud indefinitely.

## Iteration 44 — provider-aware local TTS and edit continuity — 2026-09-16

- Added persisted `Auto / Sequential / Parallel` Read Aloud request admission. `Auto` serializes
  `loopback-openai` so a single-GPU Vox backend never receives the next InkVault render before the
  previous response is fully downloaded/prepared; remote providers retain bounded parallel lookahead.
- Extended only cancellable HTTP TTS plans to a 30-minute ceiling for legacy GPUs while preserving
  the three-minute WebSocket safety ceiling, the five-second connect bound and cooperative curl
  cancellation on Stop/seek/preemption.
- Hardened Pause at both worker and UI event boundaries so an already queued `Finished` event cannot
  advance the chunk counter until Resume; Windows prepared audio now has explicit MediaPlayer
  pause/resume control instead of ineffective POSIX signals.
- Replaced silent Read Aloud teardown on note edits with an occluding decision prompt: rebuild from
  the latest revision and current source anchor, keep the immutable old text, or stop.
- Rewrote the repository README in Russian as the project-facing GitHub overview, covering product
  positioning, Rust/GPUI/WASM architecture, staged Obsidian compatibility, TTS/Vox integration,
  development and verification workflows.
- Added ADR-0035, handbook §35.23 and regression/source-audit coverage for provider admission,
  long local HTTP timeout, pause completion deferral and edit-continuity state.
- Follow-up maintenance within Iteration 44: made the Read Aloud timeline Rust 1.98 `-D warnings` clean
  by using `usize::clamp` and `usize::div_ceil` instead of the equivalent manual patterns.
- Follow-up fix within Iteration 44: restored macOS system spell checking, which the Iteration 41
  bridge rework had silently disabled. JXA bridges a missing environment variable as a *truthy*
  ObjC `nil` placeholder, so the suggestions branch added for on-demand Alt+Enter could not tell
  "word request" from "document request" and answered every whole-document request with an empty
  `suggestions` reply; the worker then reported `no ranges array` and the editor lost every
  misspelling underline while only logging a warning. The bridge now resolves both variables
  through a null-safe lookup, fails loudly when neither is set, reports the reply keys of a mode
  mismatch, and both modes are covered by runtime regression tests that drive the real
  `NSSpellChecker` bridge. Iteration 41's provisional rebase cache was never the problem: it is the
  mechanism that *keeps* underlines stable between authoritative results, and it could not be
  refilled while the authoritative result never arrived.

## Iteration 43 — priority-aware Read Aloud recovery and seek buffer — 2026-09-14

- Moved interactive TTS retries into the Read Aloud scheduler so the chunk needed for playback
  outranks lookahead; speculative prefetch receives only bounded background retry and is cancelled/
  requeued when a current-chunk retry must reach a FIFO backend first.
- Made OpenAI-compatible HTTP synthesis cooperatively cancellable: Stop, seek and retry preemption
  terminate the underlying curl connection instead of leaving stale server work attached to an
  abandoned client future.
- Made pause/resume/stop/seek controls reliable scheduler messages instead of best-effort writes
  that could be silently dropped if the bounded prefetch mailbox was momentarily full.
- Aligned transient HTTP retry classification with OpenAI client conventions for connection errors,
  408/409/429/5xx, `x-should-retry` and bounded numeric Retry-After hints without changing the WASM
  provider ABI or adding a Vox-specific priority endpoint.
- Retry from the player Error state now retries the exact current speech-plan segment rather than
  rebuilding from the editor caret, while already prepared future audio remains reusable.
- Added a bounded generation-local playback cache (24 prepared sections / 64 MiB) backed by shared
  private temp files, RAII eviction and stale-crash cleanup; audio payloads are not duplicated in
  memory and Stop/new generation releases the session cache.
- Added a segmented seek/buffer timeline to the left of playback controls. It exposes current,
  rendering/retrying, ready and cached sections and supports same-generation backward/forward seek;
  long plans aggregate into at most 120 visual buckets.
- Added ADR-0034, handbook §35.22 and regression coverage for retry priority, network cancellation,
  exact cache identity/LRU bounds and same-generation recovery/seek behavior.
- Cleaned up the Iteration-43 Read Aloud warning surface without suppressing lints: retry event
  metadata is now consumed by buffer diagnostics, while superseded sentence/paragraph/next navigation
  helpers were removed in favor of the single same-generation `seek_preserving_buffer` path.

## Iteration 42 — Read Aloud instruction and VoxCPM continuity — 2026-09-14

- Added a Read Aloud **Reading style** selector with Narrator/Neutral/Calm/Expressive/provider-default
  presets; legacy empty style migrates to Narrator while custom persisted instructions remain valid.
- Kept the existing `tts-provider@0.1.0` ABI and sends the selected style through the existing
  OpenAI-compatible `instructions` field; changing style during active playback stops old prefetched
  audio before the new instruction takes effect.
- Added OpenAI-compatible text preparation that terminates trailing-space hard lines and lines before
  blank-line paragraph breaks with a period only when punctuation is missing.
- For local `voxcpm2` only, added conservative Russian/Cyrillic language hinting plus a stable
  per-voice/model/style/language seed across independently planned InkVault chunks. Public OpenAI and
  other local OpenAI-compatible models receive no Vox-only request extensions.
- Added ADR-0033, handbook §35.21 and regression coverage for settings migration/preset cycling,
  punctuation preparation, stable seed continuity and provider-schema isolation.

## Iteration 41 — search/editor coherence and state-preserving runtime transitions — 2026-09-13

- Added occurrence-granular indexed search with literal-safe body-prefix matching, explicit Regex /
  Match case / Whole word / Smart Match controls, bounded stats/truncation reporting and Cyrillic /
  >100-occurrence regression coverage.
- Restored real Unicode search-eval fixture paths that had been package-escaped as `#U....`, without
  changing their contents.
- Made the minimap viewport marker consume one coherent completed-prepaint observation for both top
  and visible extent, falling back to stable source units when the captured list offset is stale.
- Kept spelling underlines visible across edits by rebasing unaffected cached ranges from
  `EditOutcome`; added on-demand system spelling suggestions on Alt+Enter / Option+Enter.
- Added downstream caret affinity at exact soft-wrap boundaries and a narrow cancellable animation
  for Enter when the caret was already far outside the visible viewport.
- Added Markdown-only Shift+8 selection wrapping and Tab-from-inline-title commit/focus-to-content.
- Moved the Tree/Flat toolbar below the file surface and above the vault footer; gave the vault
  switcher an occluding backdrop so the current-vault trigger closes it without click-through or
  close/reopen races.
- Made normal editor paste an immediate literal GPUI plain-text edit with newline canonicalization
  only, removing platform rich-clipboard child processes from the foreground paste path.
- Replaced pointer-overlapping file metadata tooltips with one delayed bounded overlay that prefers
  right-of-sidebar/below-breadcrumb placement; bounded Flat Files folder labels to one third of the
  sidebar with UTF-8-safe shaped trailing ellipsis.
- Propagated watcher hint paths through reconcile so loaded documents and the search index verify
  same-size/coarse-mtime external edits; clean reloads preserve/clamp cursor, selection and top line.
- Unified trim/equality/duplicate/Git/filesystem rename semantics and added native inline Flat Files
  rename without switching to Tree.
- Closing Git history by clicking the editor now returns to live content and places a live caret; long
  virtualized history lists expose a dedicated scrollbar while keyboard preview remains unchanged.
- Added Read Aloud Minimize, speech-plan filename display, and same-generation Next navigation that
  retains already waiting/synthesizing/prepared successor chunks instead of clearing prefetch.

## Iteration 40 — stable editing, minimap gestures, multilingual spelling and index health — 2026-09-12

- Removed edit-time caret recentering and preserved the logical editor top across small row
  invalidations, so Enter/soft-wrap only reveal beyond the viewport edge and a first typed character
  cannot pull the scrolled-away inline filename back into view.
- Fixed native selection replacement for typing/IME/paste and made clipboard paste conditional on a
  real text representation.
- Separated minimap track click, viewport-marker drag and accelerated wheel paths: track clicks ease
  to the target, marker drag retains its grab offset and maps directly through minimap projection,
  and wheel acceleration is ignored during a drag.
- Extended system spellcheck language discovery. macOS uses preferred + available `NSSpellChecker`
  languages; Windows combines the user language list with registered Spell Checking providers.
  Matching dictionaries are combined conservatively so mixed English/Russian notes can be checked.
- Added a writer-serialized search-index health audit over files/FTS/mtime/size, targeted repair of
  missing or outdated notes, stale-row cleanup, post-repair verification and stderr
  `[search-telemetry]` when diagnostics/render telemetry are enabled.
- Added a dedicated Follow active file toolbar control with centered reveal/ancestor expansion and
  persisted independent Tree/Flat top-visible path anchors.
- Removed disclosure-specific folder toggling and the double-click re-toggle, and compacted the vault
  switcher around folder-name-only recent rows, icon-free actions and a bottom search field.

## Iteration 39 — caret/minimap ownership, system spelling and search consistency — 2026-09-12

- Cleared the supplied Iteration-38 warnings by removing the obsolete selected-parent helper and
  compiling the caret-scroll helper only for its unit tests.
- Made deferred caret reveal revision/cursor-bound and cancellable when keyboard/manual navigation
  takes scroll ownership. List/task hanging prefixes now map into the shaped body coordinate space,
  the full editor input surface advertises an I-beam cursor, and the editor receives an explicit
  flex remainder above the status bar so the bottom caret cannot hide behind chrome.
- Repaired minimap input around the minimap's own captured bounds, colocated move/up lifecycle with
  the interaction surface, and cancels older minimap/caret scroll work at pointer-down before a new
  click animation or viewport-marker drag begins.
- Reworked native spelling adapters around documented host APIs: macOS uses AppKit `NSSpellChecker`
  automatic language identification and the compact spelling selector; Windows uses the system
  Spell Checking COM API through a background PowerShell/C# host. The Editor setting is explicitly
  named `System spell checking`; both adapters feed the existing red wavy GPUI decoration path.
- Closed search-index visibility races: startup now flushes before reporting reader-visible index
  completion, incremental reconcile reads retry briefly and flush before `IndexChanged`, managed
  external-file metadata is published before reconcile, and a missing friendly mirror name no
  longer makes the file body unsearchable. Diagnostic mode now logs vault Markdown count, committed
  index row count, query generation/scope and hit count.

## Iteration 38 — editor input, macOS spellcheck and minimap gestures — 2026-09-12

- Repaired the supplied Iteration-37 target diagnostics: Arc-backed vault nodes are iterated through
  the slice, image nodes participate in immediate child counts, breadcrumb tooltip branches keep a
  stable element type, and the two newly dead Read Aloud methods are removed.
- Corrected vertical caret edge behavior and same-byte shaped-row dead ends. Enter now gets a
  post-layout low-caret centering policy, ordinary typing follows soft wraps at the viewport edge,
  and keyboard reveal avoids the coarse reverse-scroll snap path.
- Tightened virtual filename editing: empty commit receives a collision-free default name, content
  and rename never paint two carets, double-click selects a word, triple-click selects the whole
  name, and reverse mouse selection can reach the first byte.
- Offset file/breadcrumb metadata tooltips away from the hovered label while keeping the supported
  GPUI tooltip API.
- Added a settings-controlled macOS spelling integration. A bounded background worker queries
  AppKit `NSSpellChecker`, converts UTF-16 ranges to source bytes and composes red wavy GPUI
  underlines with existing selection/search/syntax decorations.
- Global `Cmd/Ctrl+N` and toolbar creation now target the vault root; tree context-menu creation
  derives an explicit parent from the clicked node.
- File-tree toolbar controls now carry tooltips. The aggregate folder button collapses all when any
  folder is open and expands all when none are open, with a dynamic action tooltip.
- Minimap interaction now separates click from drag: click-to-target is animated, while dragging the
  painted viewport marker starts only after a movement threshold and uses the editor's existing
  `ListState` scrollbar lifecycle.
- OS media/Control Center TTS commands remain intentionally deferred until a safe persistent native
  `MPRemoteCommandCenter` target/action bridge can be built and verified on macOS.

## Iteration 37 — TTS continuity, render queue and active-file polish — 2026-09-12

- Repaired the supplied target diagnostics: breadcrumb conditional text colors now stay type-stable
  and the unused `CHEVRON_RIGHT` / `GIT_HISTORY` icon constants are removed.
- Decoupled Read Aloud lifetime from the visible editor file. Navigation no longer stops a valid
  speech plan or background render; mismatched visible/spoken files disable Follow and emphasize
  `To file`, which returns to the spoken note before revealing the current chunk.
- Added a FIFO background TTS render queue with panel count/hover progress and source/provider-based
  Downloads names such as `<note>_edge-<timestamp>.mp3`.
- Hardened Edge transport against normal high-frame-count WebSocket responses by raising only the
  independent frame ceiling from 512 to 8192 while retaining the bounded response-byte authority;
  lookahead is now 2/3 successors with at most 3 synthesis requests in flight.
- Kept the true seam root cause explicit: whole-segment provider payloads still launch a platform
  player per segment, so physically gapless Edge playback still requires a versioned streaming ABI
  and persistent/native player queue. This iteration does not mislabel deeper prefetch as gapless.
- Fixed file/tree hover presentation to a compact pointer tooltip. File rows show name + created /
  modified metadata; folder rows show immediate child file/folder counts. Breadcrumb filename hover
  shows the full name and modified timestamp.
- Active-file highlighting in Tree and Flat Files now derives from the actual active editor file,
  independently from selected-node state; existing Follow active file reveal remains the authority.
- The lower Read Aloud panel now occludes editor pointer input. Git history is right-anchored beneath
  the right-side Git control and the active blue Git icon no longer gains a filled black background.
- The supplied Iteration-36 performance trace was assessed rather than used to justify another
  renderer rewrite: cadence remains near display rate, but several CPU intervals are higher than the
  previous optimized reference, so no claim of a uniform performance improvement is made.

## Iteration 36 — continuity, committed search deltas and workspace chrome — 2026-09-12

- Corrected the target compile issue instead of relying on an unavailable GPUI API: removed
  `tooltip_show_delay` from file rows, retained supported stateful tooltips, made long names
  soft-breakable at natural tooltip height, and removed the now-unused TTS icon constants.
- Kept the optimized renderer architecture unchanged after the supplied profile showed roughly
  display-rate scrolling at about 19-33% CPU with comparatively small InkVault-owned stage totals.
  No speculative GPUI entity/cache rewrite was added.
- Reworked top chrome with a compact Finder/macOS-style breadcrumb path and relative modified time;
  Source Control now uses a dedicated Git SVG in both the header's right cluster and Activity Rail.
- Unified Read Aloud into one lower floating control panel. The rail is open-only, explicit close
  stops the session, idle panels hide transport icons, and an active current segment exposes a
  `To file` action.
- Moved macOS system-voice synthesis off the audible seam: `say -o` now pre-renders private AIFF on
  the bounded synthesis lane and the boundary launches only prepared playback. Telemetry labels the
  playback mode. The supplied Edge reference confirms true provider streaming needs a future ABI/
  player-queue design; no provider protocol was hard-coded into the host.
- Fixed newly added note body-search visibility with an index-writer flush barrier plus `IndexChanged`
  publication; active FTS queries re-dispatch only after watcher/reconcile upserts are committed.
- Added folder/file/triangle tree SVGs, single-click folder expansion, a dedicated flat-files rail
  SVG, and enabled Markdown source display by default for new settings.
- Native Rust 1.98 build/test/Clippy/fmt and macOS audio/GPUI verification remain target-host gates
  because this artifact environment has no Rust toolchain or macOS runtime.

## Iteration 35 — GPUI target fixes, profiled UI and Read Aloud diagnostics — 2026-09-12

- Repaired the Iteration-34 target compile/runtime regressions: imported GPUI's delayed-tooltip
  extension trait, accepted dynamic settings labels, removed the unused Git refresh method, and
  collapsed draggable file/rail rows to one conditional hover style so flat-list drag no longer
  hits GPUI's `hover style already set` panic. Dragging still switches that projection to Manual
  order and uses a text-colored insertion line.
- Polished Files navigation: the built-in rail now defaults to Tree, flat Files, Search, Git and Read
  Aloud before Community Plugins; create-note left the rail, file toolbar controls are centered, flat
  rows show a muted immediate-parent hint when useful, and delayed file details center/wrap at their
  natural tooltip height.
- Split Read Aloud launch from detailed settings. The rail opens a centered floating palette with
  provider selection plus Start/Stop/Render-file text actions and a settings button; the bottom
  transport keeps navigation/pause/follow only. Added a persisted, policy-clamped chunk target used
  identically by playback and background file rendering.
- Added opt-in TTS seam diagnostics under the existing render-telemetry switch: prepared/finished/
  started boundaries report readiness, render/audio/tail-silence, host-handoff, process-spawn and
  prepared-age timings. PCM/WAV trailing silence is observed without modifying audio; MP3 remains
  unknown until a decoder exists.
- Hardened remote TTS transport to five transient-failure attempts with bounded exponential backoff
  and an explicit connection timeout while retaining fail-fast policy/credential errors.
- Made profiling evidence fairer instead of rewriting the renderer speculatively: `dev` keeps debug
  assertions with modest optimization, dependencies are optimized more strongly, and `just perf-dev`
  provides a release-shaped symbol-bearing comparison profile. The supplied capture was an
  unoptimized dev build and showed substantial CPU outside InkVault-owned timing scopes; optimized
  target traces remain required before a GPUI invalidation/entity migration.
- No new dependency or second renderer/audio authority was added. Rust fmt/test/Clippy/build and
  macOS GPUI/audio verification remain target-host gates when the artifact environment lacks them.

## Iteration 34 — flat Files, Source Control, TTS seam and render diagnostics — 2026-09-12

- Added a one-level Files sidebar mode beside the hierarchical tree. It has an independent sort
  order and Manual ordering, while both projections keep the filesystem-backed vault tree as their
  single model. Tree/flat sort controls now open an explicit menu for name, modified, created and
  manual order; optional follow-active-file reveal works in both modes.
- Added filesystem creation time to vault observations/model, two-second file hover details with
  full path + created/modified timestamps, and text-colored insertion lines for file/manual-order
  drags and Activity Rail reordering.
- Added an exact-vault Source Control panel backed by porcelain-v2 Git status: refresh, stage/
  unstage, commit staged, commit all, and path-limited individual commits (including atomic detected
  renames). Added opt-in timed auto-commit settings, default off; automated staging is limited to
  paths actually reported by Git as changed.
- Removed the Read Aloud worker's fixed 20 ms active boundary wait. Playback now polls at 2 ms,
  synthesis-only work at 5 ms, and retains the coarse 20 ms wait only while idle. This removes the
  deterministic worker-side pause; platform player/process startup still requires target macOS
  measurement before claiming physically gapless audio.
- Extended opt-in render telemetry instead of applying an unmeasured renderer rewrite. Source/
  projection size is now a gauge, editor/search scroll distance is recorded, and tree/flat/global
  search/Spotlight build + row scopes are reported with a wider stage window so their cost remains
  visible beside editor stages.
- No new dependency or second filesystem/Git/audio authority was introduced. Native Rust/GPUI
  compile, test, Clippy and target audio/performance verification remain required on a Rust/macOS
  host; the artifact environment does not provide that toolchain/runtime.

## Iteration 30 — viewport paint batching and usable TTS-provider Read Aloud — 2026-09-09

- Moved eligible cached editor text and physical line numbers from per-row paint callbacks into one viewport-level GPUI canvas while keeping `ListState`, row geometry/hit testing, wrapped/code/image and dynamic-decoration paths unchanged. This follows the measured Nexus hot-path pattern without importing its terminal architecture.
- Activated a dedicated typed `tts-provider-plugin` Wasmtime world alongside `document-transform-plugin`; enablement calls `providers()` and verifies exported provider metadata against `plugin.toml` instead of trusting manifest/API labels alone.
- Completed the host-owned Read Aloud path: bounded declarative HTTP/WSS transport, exact declared-origin policy, OS credential storage, first-use consent/revocation, provider/voice/model/speed/follow settings, Activity Rail/sidebar launch and floating playback controls. Highlight/follow now starts on audible playback rather than during synthesis.
- Updated the Read Aloud sample provider for the supplied Edge Read Aloud protocol and current Gemini audio interaction shape, while retaining mock, OpenAI speech and loopback-compatible providers behind the same WIT contract. Edge remains explicitly unofficial/community-grade.
- Reviewed the staged Obsidian-compatibility API against the Iteration-28 research: the Automation surface remains preview/gated and the prior “demonstration plugin” was not a search plugin, so no speculative SearchProvider plugin was added.
- Repaired CI/package policy drift: locked metadata preflight, standalone plugin SDK/component tests/builds, manual-only Linux/Windows/macOS package workflow, explicit macOS packager config, and restoration of the real-Unicode Smart Search fixture paths from the supplied archive.
- Target-host compiler/Clippy follow-up repaired the reported Iteration-30 findings without changing architecture: interactive Read Aloud setting/scroll surfaces now become GPUI stateful elements via stable IDs before `.on_click`/`.overflow_y_scroll`, the viewport painter drops a stale `Window` import, target-specific audio playback consumes its Linux-only extension argument cleanly, and Rust 1.98 lint findings use `is_multiple_of` plus a collapsed let-chain.
- Target-host Read Aloud follow-up fixes the private-state construction error through a `ReadAloudState::with_follow` constructor, makes failed/repeated starts transactional, and replaces serial sentence synthesis with an ordered two-in-flight/two-ahead prefetch pipeline. The floating/sidebar status now exposes provider synthesis wait state; TTS text is projected through Reading-mode semantics to strip Markdown/code/link noise, normalize prose colons, and preserve list-item boundaries without speaking list markers.
- Split the Activity Rail into persistent System and Community Plugin sections with a subtle fixed separator. Drag reordering is constrained to the current section and stored as stable app settings, so plugin contributions can no longer intermix with built-in create/search/vault/Read Aloud actions.
- Native Rust 1.98 fmt/test/clippy/build and target GPUI/TTS performance smokes remain not-run in this artifact environment because Cargo/Rust and the target GUI/platform services are unavailable. Source audit and structural checks are supplementary and do not substitute for those gates.

## Iteration 28 follow-up — persisted Loose search, fixture cleanup and scroll hot-path guard — 2026-09-08

- Promoted Smart Search's **Loose** switch from session-local UI state into schema-4 `AppSettings`; both Settings surfaces now expose it and Spotlight/sidebar toggles persist the same preference. Strict mode remains literal, while Loose mode keeps typo/layout intelligence.
- Repaired the search-evaluation corpus packaging artifact that had materialized Cyrillic paths as literal `#Uxxxx` names. The fixture now uses real `русский/...` paths and adds the canonical `gjhn` → `порт` acceptance case.
- Reduced minimap scroll CPU pressure by quantizing the sticky raster window to 16 visual-row steps. The viewport highlight still moves every frame, but small scroll deltas now reuse the cached minimap texture instead of regenerating it one row at a time.
- Made the Git integration tests independent from host/system Git template hooks by forcing an empty per-test template directory, addressing the Homebrew `pre-commit.sample: File exists` failure reported in `it28_test.md`.
- Removed the remaining actionable Iteration-28 Rust warnings: the intentionally gated Automation preview module now documents/suppresses dormant-surface dead-code noise in one place, and the worker no longer imports an unused `PluginRuntime`. Dependency future-incompatibility notices remain upstream/toolchain diagnostics rather than local source warnings.
- Native Rust/GPUI compile, clippy, test and macOS manual verification remain not-run here because Cargo/Rust 1.98 and a macOS GPUI runtime are unavailable. The repository source audit passes all current iteration checks and retains only the pre-existing missing manual-packages workflow failure.

## Iteration 28 — rename cache identity, progressive Smart Search and Automation API preview — 2026-09-08

- Fixed the post-rename tree-open failure at its cache boundary: projected tree rows now require both the reconcile version and the exact `VaultTreeSnapshot::nodes` identity, so two independent reconcile producers cannot reuse row closures carrying stale scan-local `FileId` values merely because their numeric versions coincide.
- Kept the Git-aware rename decision surface inside a bounded modal: descriptive/path content scrolls or clips independently while the action row remains fixed. Also fixed `git log --numstat -z` rename parsing by preserving the trailing empty-path tab that precedes the NUL-delimited old/new paths.
- Made persistent search visibly progressive: every query mutation immediately replaces the old list with a small Nucleo Markdown navigation tranche, then the existing generation-guarded FTS5 worker asynchronously publishes/deduplicates authoritative content hits. Added an explicit session-local **Loose** toggle; disabling it forces literal search.
- Hardened RU/EN layout recovery so an empty raw FTS query may perform one deterministic remapped FTS fallback even while the asynchronous correction vocabulary is stale or still rebuilding. Rare body terms can provide exact layout evidence without being promoted into noisy typo candidates.
- Reworked the experimental plugin execution topology from one global serial Wasmtime worker to bounded per-plugin serial lanes sharing one immutable engine configuration. Unrelated plugins no longer head-of-line block each other; overload is a typed busy result.
- Added the staged P2A Automation host surface and preview SDK/WIT: session-scoped opaque handles, revision-guarded document edits, bounded dynamic commands with host-evaluable predicates, vault-scoped storage, versioned metadata DTOs, bounded best-effort events with resync, source-preserving scalar frontmatter patches and finite host-rendered UI request types. The installed-plugin gate still accepts only `document-transform@0.1.0`; live Automation host calls remain gated on cancellation/lifecycle conformance.
- Bundled the accepted `inkvault-obsidian-api-compatibility-research-v2.md` and recorded ADRs for per-plugin lanes and progressive Search Sidebar publication. No new Cargo dependency or second search/runtime authority was introduced.
- The supplied Iteration-27 test/clippy failures were corrected in source (`--numstat -z` rename parsing and `if_same_then_else`). Native Rust 1.98 format/test/clippy/build verification remains not-run in this artifact environment because the Rust toolchain is unavailable.

## Iteration 27 — rename lifecycle, Git-aware rename and lexical Smart Search v2 — 2026-09-08

- Normalized the filesystem watcher's delete/create echo for app-known renames back into the stable rename transition before document missing/conflict handling, so an open note no longer becomes unusable after a rename until restart. Long inline tree renames now horizontally offset the clipped text surface to keep the caret visible.
- Added a pre-rename Git-history check for ordinary vault files. Files with existing history open a centered choice between cancel, a plain filesystem rename, and a history-preserving serialized Git rename. The Git path uses `git mv` plus a path-limited rename commit, preserves unrelated staged changes, follows rename/copy history and resolves historical previews against the path used by each commit.
- Implemented Smart Search v2 lexical phases S0–S4 on the existing FTS/Nucleo architecture: FTS schema v2 indexes `file_name/title/rel_path/body`, host-generated final-token prefix retrieval is limited to privileged fields, Spotlight content uses the 75 ms foundation debounce, and native query intelligence adds conservative RU/EN layout handling plus corpus-backed typo suggestion/one-shot fallback without changing technical identifiers aggressively.
- Added a rebuildable `fts5vocab` correction snapshot, internal ranking diagnostics, a 116-query labeled evaluation fixture, deterministic large-vault fixture generation and a search benchmark harness. Temporary/external workspaces continue to index and display their metadata-owned display names instead of exposing opaque managed IDs.
- Bundled the accepted `inkvault-smart-search-research-v2.md` and amended the implementation handbook without introducing a second full-text engine, ML dependency, speculative provider API or semantic-search authority. S5+ semantic work remains an evidence-gated follow-up exactly as the research requires.
- Native Rust/GPUI compile, clippy and test gates remain not-run in this artifact environment because Cargo/Rust 1.98 and a macOS GPUI runtime are unavailable. Source/static checks and standalone SQLite/Git behavior smokes were run; the source audit retains the same inherited Iteration-23 packaging-workflow failure as the supplied Iteration-26 baseline.

## Iteration 25 — durable rename identity, vault presentation/language state, native fullscreen and manual tree order — 2026-09-08

- Removed destructive inline-title filename truncation, reduced title typography, and remapped scan-local `FileId` values through rename reconciliation so a renamed note remains editable/navigable after switching away and back.
- Clamped document/editor/tree context menus to the live GPUI viewport; top-right document menus open inward instead of overflowing restored/narrow windows.
- Restored bundled PT Sans/PT Mono as defaults, retained Inter/JetBrains Mono as alternatives, and added Default plus Code-like editor font presets without changing edit-mode nominal size/line-height policy.
- Added installation-local `system-state.sqlite` persistence for native main-window fullscreen/restore bounds, loaded before main-window construction.
- Added external-session schema 3 plus vault document metadata for original source language inferred from external extensions; non-Markdown files retain exact source projection and code documents use the configured code font/syntax family.
- Added vault-metadata schema 2 presentation snapshots (theme selection, typography/sizes, sidebar and focused-editor path) resolved before first paint, with ordinary-vault sidebar visible and Temporary-files sidebar hidden by default.
- Added drag-activated Manual tree sorting persisted as vault-relative ranks; new items enter below the active sibling when possible and path metadata follows rename/move/delete.
- Corrected the two macOS `/private/var` temporary-path tests by canonicalizing expected source paths and consumed the previously unused `WorkspaceBlockFocus::is_active` query in the real UI path.
- Native Rust/macOS verification remains required in a toolchain-equipped target environment; the source audit still reports the inherited Iteration-23 release-workflow assertion unchanged from Iteration 24.

## Iteration 23 — inline filename title, focused Spotlight, robust packaging/plugins and managed external files — 2026-09-06

- Added an Obsidian-style virtual editable filename title above Markdown source; new notes focus/select it immediately, header edits are capped at 32 Unicode characters with a notice, and existing save-first/collision-safe rename remains authoritative.
- Added Spotlight **Search current file** as a non-navigating scope that reuses the existing revision-guarded yellow highlight worker.
- Fixed macOS Cargo Packager invocation with explicit `--config packager.json`; added manual-only cross-platform CI/package workflows, portable Linux/Windows/macOS archives, SHA-256 sidecars and GitHub release installers. `.md`/`.markdown` system association remains deliberately gated on native repeated-open routing verification.
- Added pinned Rust 1.98.0 / `wasm32-wasip2` plugin preflight/setup scripts and made the sample plugin run all Cargo work through the selected rustup toolchain.
- Markdown Cleanup now keeps localhost/private/special-purpose HTTP(S) endpoints inline as code text instead of moving them into the numbered Links appendix.
- Added ADR-0010 managed external-file workspace and its schema-2 follow-up: UTF-8 text files opened outside a vault use persistent opaque Markdown mirrors, a 64 MiB/binary guard, stable mirror identity independent of folder, optional external-path fingerprints and explicit conflict-checked outward Save. **Temporary files** is selectable from the Vault chooser without becoming a recent/last user vault; unsourced notes autosave locally, derive their display title from content and use native Save As on Cmd+S. Mirror/folder moves preserve external associations and startup repairs moved paths by unique stable mirror filename.
- Moved physical source-line numbers to the editor viewport's visible left edge with thin row separators. Editing mode now gives heading/code/body text identical font-size, line-height and per-row vertical spacing while preserving heading weight/color; varied heading typography stays in Reading mode.
- Hardened Temporary-files metadata against stale background session overwrites and fail-closed duplicate mirror repair; unsourced mirrors can no longer be deleted through the synchronized-history removal path because they may be the only durable copy.


## Iteration 22 — scroll hot path, complete transforms and Settings ergonomics — 2026-09-06

- UX correction pass: soft-wrapped list paragraphs and ordinary leading-tab/space paragraphs now keep a stable hanging indent; the Markdown Cleanup two-command picker sizes to both complete cards without a needless scroll viewport; file-tree hover rows span the sidebar width; transparent-titlebar native drag ownership is restricted to explicit blank regions instead of wrapping interactive tabs/buttons.
- Target-host compile correction: keep a dedicated clone of `WeakEntity<WorkspaceWindow>` for editor-row closures so the original remains available to the scrollbar, and restore the picker scroll container id required by GPUI 0.2.2 before calling `overflow_y_scroll()`.
- Consolidated editor pointer interaction on the viewport instead of allocating equivalent mouse handlers for every materialized row; empty indent-guide layers are skipped and line-number glyphs use a bounded direct-painted `ShapedLine` cache. Per-file session scroll anchors are now coalesced to 250 ms instead of rewriting the 200-entry LRU from the 32 ms event pump.
- Corrected line-number semantics: the outer gutter is continuous physical file numbering through fenced code, while local code `1..N` lives inside the code surface. Narrow windows reserve more minimum clearance without widening the 83-column readable maximum.
- Removed the 6,000-character transform-preview cutoff. Complete before/after rows are derived off the GPUI foreground thread with linear source/edit sweeps and remain virtualized for display.
- Made Markdown Cleanup large-file transport genuinely batched: merged protected-range sweeps plus bounded nearby-edit coalescing reduce a 20,000-line normalization fixture to fewer than 100 WIT edits. Pulley remains the ADR-approved developer-preview engine; Cranelift is not silently enabled.
- Added a virtualized click-to-open font selector to standalone Settings while retaining previous/next arrows. Settings now refreshes installed fonts itself, seeds PT Sans/PT Mono/Inter/JetBrains Mono, provides reset controls for font families/sizes, and defaults new/reset typography to PT Sans + PT Mono.
- Persisted the last visited Settings category with serde-defaulted schema compatibility so reopening Settings returns to the user's previous section.
- Bundled the supplied PT Sans, PT Mono, Inter and JetBrains Mono TTFs (9 compact faces, ~3.22 MiB source payload) with their SIL OFL 1.1 notices; GPUI registers them into its native TextSystem before the first window so PT defaults work on a clean machine.
- Native Rust/GPUI checks remain target-host gates when the toolchain/runtime is unavailable in the artifact environment.

## Iteration 21 — editor code controls, stable Git preview position and host transform diff — 2026-09-06

- Correction pass on the supplied Iteration 21 baseline: removed the obsolete `compact_preview` dead-code warning instead of suppressing it.
- Reworked line numbers into an absolute left-side overlay: the 83-column readable editor stays authoritative and code/prose geometry no longer changes when line numbers are toggled. Outer numbering is now assigned over final visual blocks, so a fenced-code group consumes one outer ordinal while its body shows only local `1..N`; narrow windows reserve slightly more symmetric row padding so the off-layout gutter cannot collide with the file tree.
- Replaced the two independently scrolling transform preview lists with one paired virtualized `ListState`, so BEFORE/AFTER rows share exactly one scroll position by construction.
- Activity-rail launch for multi-command plugins now opens an immediate host-owned command chooser. Enabled components are warmed on the same long-lived worker runtime used for execution, and the WASI linker is reused instead of rebuilt for each invocation.
- Cached editor `ch`/space font metrics by font + effective pixel size to remove repeated platform text-system queries from the editor scroll render path. Source audit now guards these Iteration 21 correction invariants.
- CPU correction follow-up: moved editor `ListState` materialization/minimap/scrollbar into child `Entity<EditorSurface>` so wheel scroll no longer invalidates the monolithic workspace root. After target feedback improved from ~200% to ~70–80% CPU but remained above the Nexus ~30–40% peak, the remaining static-row path gained bounded GPUI `ShapedLine` reuse/direct canvas paint, prepared/shaped resident limits of 2048/1024, hit-side LRU suppression below capacity and 96 px editor overdraw. Wrapped and dynamic caret/selection/search rows stay on the existing rich `StyledText` path.
- Added persistent code-block font selection separate from the prose editor font and optional virtualized editor-gutter numbering, including projection-time local numbers inside fenced code blocks.
- Added one-transaction fenced-code toggle on the current/selected physical lines through `Cmd/Ctrl+§` plus the ANSI backtick physical-key alias.
- Upgraded tree/header rename surfaces with UTF-8-safe selection, standard select/copy/cut/paste shortcuts, Shift navigation, selection replacement and GPUI `TextLayout` mouse caret hit-testing.
- Git-history current/snapshot and snapshot/snapshot navigation now preserves the physical source line at the top of the editor, including fast repeated switches and shorter-target clamping.
- Kept ADR-0006 intact: the host precomputes a bounded edit-plan diff once after validation and virtualizes Git-like before/after highlighting; no plugin ABI/rendering authority was added.
- Expanded the Markdown Cleanup example into Partial and Full cleanup modes with numbered link annotations, base64 removal, prose whitespace/list normalization and additional presentation stripping in Full mode while preserving physical line breaks/code.
- Rechecked mdformat 1.0 behavior and deliberately kept thematic-break bytes (`---`, `***`, `___`) unchanged rather than adopting its broad canonicalization.
- Native Rust/GPUI checks remain not-run in the artifact environment because Cargo/Rust 1.98/rustfmt/clippy/just and a desktop GPUI runtime are unavailable; source/static audits are supplementary only.

## Iteration 20 — native color themes and focus Git anchor

- Added app-owned semantic color theming with versioned Theme Family JSON, bundled Classic/Aurora light+dark variants, live preview/Apply/Cancel, System/Light/Dark selection, local JSON installation/reload, diagnostics and safe built-in fallback.
- Preserved the previous dark palette as both the emergency fallback and portable `InkVault Classic Dark` JSON variant; color-only switching leaves Markdown/source/index identity untouched and invalidates the minimap texture through theme generation.
- Fixed Git-history popup anchoring in editor-focus mode by deriving the popup from the visible editor/toolbar geometry instead of hidden sidebar state.
- Removed the stale lowercase `point` import warning in `ui/window.rs`.
- Recorded ADR-0009 and synchronized the foundation handbook theme-setting contract.
- Native compile follow-up: removed the unused public re-export of `DEFAULT_LIGHT_THEME` and made the three canvas caret `fill(...)` calls resolve the semantic `TEXT` token to `Rgba`, matching GPUI 0.2.2's `Into<Background>` contract.

## Iteration 19 — focus shell, minimap/scrollbar fidelity, labels and code syntax — 2026-09-06

- Fixed the Iteration 18 test-only type inference regression in minimap rasterizer and consumed `WorkspaceBlockFocus::active()` so the reported dead-code warning is removed without an allow.
- Refined Editor focus mode: editor toolbar remains at the same position, the minimap/sidebar/tabs/status are not rendered, and a compact native drag/traffic-light guard preserves macOS window controls. The transient scroll-to-top action moved from a floating editor overlay into the toolbar.
- Corrected the first Iteration 19 scrollbar approach after target-host feedback: editor thumb position/drag now use stable physical source-document units plus only currently materialized viewport geometry, independent from minimap drift and GPUI's changing cold-row pixel maximum. Reading-mode visual paragraphs map back to the same source-line authority.
- Reading mode now applies CommonMark-style line-break presentation: ordinary paragraph line endings collapse to a space, two trailing spaces or a trailing backslash keep a hard visual break, blank/true block starts remain boundaries, and blockquote paragraphs support repeated `>` lines plus lazy continuation. Editing/Live Preview keeps its source-line projection unchanged.
- Simplified the focus control to two compact diagonal arrows with the same borderless muted/accent behavior as Reading Mode, and changed toolbar scroll-to-top from an immediate jump to a short cancellable ease-out animation.
- Narrowed the minimap default from 88 px to 48 px with legacy-default migration, added centered text gutters, and strengthened fenced-code overview surfaces.
- Expanded the zero-new-dependency fenced-code highlighter to Java/C/C++/C#/Go/Kotlin/Swift/PHP/Ruby/SQL/Lua in addition to the existing Rust/JS/TS/Python/shell/data/markup families; grammar-quality Tree-sitter/syntect options are documented but deliberately not added to the hot path.
- Added Finder-style seven-color file/folder labels from the tree context menu. Sparse label state is atomically/coalesced in OS application-support `decorations.json`, follows rename/move prefixes, is pruned on delete/trash, and never writes metadata into the vault (ADR-0008).
- Native Rust/GPUI fmt/clippy/test/build remains not-run in the artifact environment because the pinned toolchain is unavailable; source-level audit and archive integrity are used only as supplementary checks.

## Iteration 16 — experimental local plugin platform and Markdown Cleanup SDK — 2026-09-05

- Removed the Iteration 15 `dead_code` warnings by deleting the obsolete minimap ratio wrappers and unused `PreparedImage.source` field rather than suppressing warnings.
- Added the host-owned `SourceTextEdit` / revision-guarded batch transaction seam; plugin proposals are validated and applied as one exact Undo transaction, with stale/invalid ranges rejected before mutation.
- Added an isolated `crates/plugin-runtime` using Wasmtime 48.0.1 Component Model/WIT, a bounded serial worker, finite memory/fuel/output limits and an empty-authority WASIp2 context. No Wasmtime types or plugin authority enter `core`.
- Added local plugin package lifecycle in Settings: install from a compiled `.wasm` or package directory into app-owned storage, validate-before-enable, enable/disable, remove, session fault circuit breaker and immediate contribution removal.
- Added host-rendered plugin commands to Settings plus optional left activity-rail contributions; results are discarded if the plugin is disabled/removed or the document revision changes while execution is in flight.
- Added the experimental one-shot `inkvault:document-transform@0.1.0` WIT, a tiny standalone Rust SDK and a complete `plugins/markdown-cleanup` reference plugin with its own Justfile/build/install instructions.
- Added runtime-independent `crates/markdown-cleanup` with conservative Normalize, preview-required Simplify and protected code/frontmatter/table/raw-HTML/math regions, including Markdown-only data-URI handling.
- Recorded the developer-preview activation boundary in ADR-0006. Production activation still requires the supplement P0 macOS signing/notarization/performance evidence and is not claimed by this iteration.
- Added the Wasmtime SPDX license expression (`Apache-2.0 WITH LLVM-exception`) to the existing cargo-deny allow-list based on the pinned upstream crate metadata.
- Native Rust/GPUI/plugin compilation and macOS runtime packaging remain not-run in the artifact environment because Cargo/Rust 1.98/just and the target Apple signing environment are unavailable; `Cargo.lock` therefore requires regeneration in the connected native verification environment before `--locked` checks.

## Iteration 15 — exact minimap viewport, stable scrollbar and Obsidian-style rich preview — 2026-09-05

- Reworked minimap y geometry around an exact source-line → projected-visual-row prefix and a fixed two-device-pixel minimap row pitch. Short documents stay top-packed; long documents use a sticky, independently scrolling minimap window while the viewport overlay remains a separate layer. The existing 83-column readable-width projection and bounded 4096-row raster snapshot are retained.
- Stabilized the editor scrollbar thumb by deriving visible extent from a stable logical row estimate and using only the current top row for fractional position; ordinary virtual-row measurement churn no longer changes thumb height.
- Fixed rich browser paste against the supplied Obsidian result: preserves highlight (`==`) semantics and citation brackets, stops treating block CSS weight as semantic bold, retains inline rich styles, and keeps list hard-break/continuation/card indentation.
- Added exact source-range Live Preview reveal for inline links/images/wikilinks/strong/emphasis/strike/code/highlight while retaining line/block reveal for structural prefixes. ADR-0005 records the intentional refinement of the handbook's initial line-wide reveal simplification.
- Added typed collapsed image runs and bounded asynchronous previews for supported base64 data images. Decode is off the GPUI thread with 8192×8192 / 64 MiB decoded limits, duplicate in-flight coalescing, content-keyed 128 MiB LRU caching, stale revision guards and no remote image fetch. Large data-URI cache keys are computed during DisplayMap projection rather than in the paint path.
- Added focused source regressions and Iteration 15 source-audit guards. Native Rust/macOS/GPUI checks remain not-run in the artifact sandbox because the pinned Rust toolchain and native runtime are unavailable.

## Iteration 14 — projection-faithful minimap and stable independent scrollbar — 2026-09-05

- Replaced the minimap's raw Markdown line classifier with the editor's existing `DisplayMap` visible projection. Hidden markers/fences no longer create ink, replacement labels and inline styles follow the same projection semantics as the editor, and minimap color regions can no longer be invented solely from raw source syntax.
- Changed minimap geometry from source-line rows to projected visual rows. Dispatch clamps the minimap to the editor's 83ch readable-column budget, long visible lines wrap into multiple minimap rows, heading budgets reflect larger font sizes, and list continuation rows retain hanging indentation. The existing 4096-row bound/coalescing worker is preserved.
- Kept the Iteration 12 cached `RenderImage` paint boundary while replacing solid word bars with tiny deterministic per-character cell patterns. Short documents remain top-packed at a fixed two-pixel visual-row pitch; compressed documents sample by projected visual geometry.
- Fully separated minimap viewport-highlight state from the editor scrollbar: minimap drag no longer enters GPUI scrollbar drag state, the highlight has no scrollbar minimum-thumb sizing, and the editor scrollbar no longer reads `MinimapSnapshot`/visual-row counts.
- Stabilized editor scrollbar thumb height by using a fixed logical viewport estimate against the virtual-list item count instead of currently measured row bounds. This avoids height oscillation as GPUI incrementally measures variable-height rows.
- Removed obsolete source-audit dependencies on intentionally deleted historical Iteration 10 screenshot files instead of replacing them with proxy/report assertions.
- Removed the reported unused `MinimapSegmentKind` re-export and unused GPUI `Window` import.
- Added projection/wrap/hidden-fence/list/sampling/raster regressions and Iteration 14 source-audit guards. Source-level checks are green; native Rust compilation, macOS visual acceptance and frame-time profiling remain required in a toolchain-equipped target environment.

## Iteration 13 — Spotlight platform input, minimap geometry and rich clipboard repair — 2026-09-05

- Fixed Git History row geometry so every interactive commit row fills the available list width; hover/selected backgrounds and click targets no longer inherit the old row-local horizontal shrink.
- Corrected minimap source mapping without undoing the Iteration 12 image-backed renderer: short documents now keep a fixed two-pixel source-line pitch from the top, while only taller documents compress to the bitmap height. Long-document bucket selection is source-geometric and preserves blank representatives instead of preferring headings/code/dense rows.
- Repaired macOS rich clipboard acquisition by decoding AppleScript `«data HTML…»` payloads before the existing HTML-to-Markdown converter. The RTF/textutil and plain-text fallbacks remain; common inline `font-weight`, `font-style` and line-through CSS now map to Markdown as well.
- Completed the next deferred Gate 1 Spotlight slice from Iteration 12: the modal query now participates in the existing GPUI `EntityInputHandler`/`ElementInputHandler` contract with UTF-16 selection, marked-text/IME replacement and candidate-bounds plumbing instead of manual `key_char` mutation. Standard select/copy/cut/paste actions stay inside Spotlight.
- Fixed the Spotlight placeholder/caret regression at the layout boundary: placeholder text is presentation-only and the blinking caret is a zero-width overlay at the real query caret, so empty global/scoped placeholders never push it to their end or jitter layout.
- Repaired pre-existing stale `source-audit` evidence guards inherited from `osb_v12` without fabricating the missing Iteration 10 PNG files, and added Iteration 13 guards/regressions. Root manifests, lockfile, toolchain pin and crate dependency manifest remain byte-identical to `osb_v12`.
- Source-level verification is green in the artifact sandbox; native Rust fmt/clippy/test/build and real macOS GPUI/IME/clipboard/minimap profiling remain required because this environment has no Rust toolchain and is not a target GUI runtime.

## Iteration 12 — image-backed minimap, sectioned Spotlight and field-test layout fixes — 2026-09-05

- Fixed the fenced-code field-test regression where language/COPY chrome could appear on both the structural header and a code body row. The opening fence is now the single chrome owner; body/closing rows never render the controls, while focused/unfocused block geometry remains identical.
- Corrected editor indentation-guide placement against the actual editor-font **space** glyph advance. GPUI `ch` is based on the `0` glyph, so using it for source indentation in proportional fonts could place a four-space guide near the eighth visual space. Readable width still intentionally uses `ch`; guide geometry now uses `TextSystem::advance(..., ' ') × 4`.
- Replaced the minimap's per-segment GPUI primitive paint path with a bounded BGRA rasterizer plus one revision/device-size-keyed `RenderImage`. Normal frames issue one `paint_image`; the viewport thumb is a separate one-quad overlay and scrolling does not rebuild/upload minimap content. The old per-row segment cap was removed so whitespace/word texture better reflects the source.
- Evolved `Cmd/Ctrl+P` from path-only Quick Open into the deterministic Spotlight shell from ADR-0004: sectioned command/path/content results, up to five numeric command shortcuts, files and folders through the existing Nucleo matcher, and late indexed content through the existing generation-guarded SQLite FTS worker.
- Added stable result identities so late content publication does not move a user's current selection. `Tab` narrows a selected file/folder to exact-file or escaped folder-prefix FTS, with an explicit breadcrumb and `Esc`/empty-Backspace scope exit.
- Added bounded persisted frecency for files, commands and search queries through the existing one-second coalesced atomic session writer. Empty Spotlight shows frecency-ranked recents; pre-Spotlight sessions bootstrap recent files from the already-persisted file view-state LRU. Rename reconciliation rewrites file-history paths.
- Bundled the supplied minimap/Spotlight research, added `docs/architecture/inkvault-spotlight-minimap-iteration-12.md`, and recorded the handbook boundary change in ADR-0004. The LLM/OpenRouter agent, warm-summary memory, dedicated Spotlight `InputHandler`, and optional character-pattern minimap atlas are explicitly deferred rather than added as placeholders.
- Source audit passes 303 checks before final packaging. Native Rust/GPUI fmt/clippy/test/build and macOS frame-time/IME verification remain not-run in this sandbox because the Rust toolchain and target GUI runtime are unavailable.

## Iteration 11 — shaped caret/IME bridge, Git-history alignment and restorable selection — 2026-09-05

- Field-test follow-up: keyboard caret navigation now keeps the exact shaped caret inside the `ListState` viewport. Up/Down across soft-wrapped visual rows uses the paint-ready `TextLayout` y coordinate and scrolls only the required pixel delta; Left/Right logical-line crossings use the same reveal path, with virtual-item reveal as the off-cache fallback. The scroll-to-top state also recognizes a non-zero intra-item offset instead of assuming `item_ix == 0` means the viewport is at the document top.
- Field-test follow-up: fenced-code focus/unfocus geometry is now stable. Opening/closing rows own the outer rounding regardless of whether fence markers are currently revealed, while body rows stay connected to adjacent fence rows. This removes the inactive three-strip appearance/gaps and keeps the same outer spacing/corners when focus only toggles raw ```/~~~ markers and the info string. The supplied `obs-11-block.png` is retained as `docs/ui/iteration-11-block-current.png`.
- Native-run hotfix: fixed the GPUI 0.2.2 `elements/text.rs` startup panic introduced by the shaped-layout bridge. Iteration 11 had queried `TextLayout::len()` while the virtual-list row was still being built, before GPUI measurement/prepaint initialized the layout. Shaped geometry is now published to the editor cache only from paint; render-time hanging-indent metadata is carried separately and no `TextLayout` geometry is queried during row construction.
- Re-audited every Iteration 11 `TextLayout` consumer: visual Up/Down and GPUI candidate geometry use only the paint-ready cache, pointer geometry is event-time, caret geometry is paint-time, and `Window::handle_input` remains paint-registered. Candidate-range lookup is deterministic by logical line and point lookup uses half-open row bounds instead of HashMap/inclusive-boundary ambiguity.
- Hardened IME failure semantics so stale/invalid platform ranges are validated before composition/redo bookkeeping; the UTF-16 boundary adapter now repairs only the one-code-unit surrogate split and rejects out-of-document offsets instead of retargeting them to EOF. A rejected IME callback can no longer consume redo or start a phantom composition transaction. Added regressions and source-level lifecycle guards.
- Corrected the Iteration 10 Git-history placement and density from the supplied `obs-10-screen`: the Git icon is again after Back/Forward, `Commit now` is rendered only while the active note has Git changes, the selected/loading snapshot row has a persistent background, line stats/restore are right-aligned, and the header collapses same-day history to one date while otherwise showing date-only endpoints.
- Completed the bounded Stage 2 platform-input slice against pinned GPUI 0.2.2: visible editor blocks cache their exact painted `TextLayout`, Up/Down maps source → shaped pixel row → source while retaining preferred x, and the existing grapheme-safe logical-line mover remains the off-cache fallback.
- Implemented `EntityInputHandler`/`ElementInputHandler` for the editor using the existing rope-backed `CoordinateMapper` for UTF-8↔UTF-16 conversion. Printable input now follows GPUI's platform/IME path; editor command/search/rename key owners stop propagation to avoid duplicate insertion.
- Added one-undo IME composition grouping plus Japanese and emoji/ZWJ coordinate fixtures. Intermediate marked text is excluded from autosave/session checkpoints and direct command keys finish transient composition state before editing/moving.
- Corrected editor indentation guides so they are derived from real source indentation and painted only across the actual source row; soft-wrapped continuation background no longer receives a presentation-only guide.
- Extended per-file session view state with a backward-compatible optional selection anchor. Caret, selection direction and top logical line are checkpointed through the existing atomic LRU session writer with a one-second bounded coalescing window and final clean-shutdown flush.
- Added `docs/architecture/inkvault-input-session-iteration-11.md`, retained the supplied screenshot as `docs/ui/iteration-11-current-workspace.png`, and extended the source audit. No dependency/manifests/toolchain pins changed.
- Source audit passes 289 checks in the artifact sandbox. Native Rust/GPUI fmt/test/clippy/build and macOS IME/UI verification remain not-run because this environment has no Rust toolchain or target GUI runtime.

## Iteration 10 — Git-history polish, editor navigation, rich paste and indentation guides — 2026-09-05

- Reworked the Git-history affordance around the requested compact popup: the status-colored history icon now sits before Back/Forward, Commit moved into the popup header as **Commit now**, read-only state exposes a yellow **Cancel**, the header shows the oldest-to-newest date range, subjects were removed, and rows are one-line date/stats/restore entries. The popup uses a five-row GPUI `ListState`, caches the last result per path to avoid empty-frame flicker, preserves scroll on same-size refreshes, and Up/Down can preview adjacent revisions.
- Added transient read-only edit notices for typing/delete/Enter/Tab plus cut/paste attempts while reading mode or a historical preview owns the editor.
- Added Unicode/grapheme-safe Up/Down movement in `EditorAdapter` with preferred-column retention and Shift-selection regressions. This is the hard-line fallback; shaped soft-wrap-row navigation remains the next Stage-2 coordinate-bridge step.
- Hardened single-asterisk projection so one byte of a `**strong**` delimiter can never be reinterpreted as emphasis, with a regression covering the intermittent bold-to-italic reveal failure.
- Made fenced-code row geometry independent of fence-marker visibility so focusing a code block reveals syntax without changing its large outer spacing.
- Added four-column vertical indentation guides to both the vault tree hierarchy and indented editor lines; existing source-derived hanging list indentation remains the content anchor.
- Added rich clipboard ingestion without a new crate: macOS HTML/RTF, Windows CF_HTML and Linux `text/html` are converted to Markdown with plain-text fallback. The bounded converter covers common rich text, nested lists, links/images, code, blockquotes, tables and entities while discarding script/style content.
- Moved Settings to a standalone GPUI OS window using the same transparent native window options as the vault manager, while applying real persisted settings back to the originating workspace. The old embedded overlay is no longer reachable from Settings actions.
- Added `docs/architecture/inkvault-input-clipboard-iteration-10-spike.md`, bundled the supplied current/reference screenshots under `docs/ui/iteration-10-*`, and extended `scripts/source-audit.sh` for Iteration 10. No dependency versions were changed.
- Source audit passes 271 checks in the artifact sandbox. Native Rust/GPUI format/test/clippy/build and real macOS UI/IME verification are explicitly not-run because the sandbox has no Rust 1.98.0 toolchain or `just`.

## Iteration 9 — readable editor, native app chrome, zoom, find and list fidelity — 2026-09-04

- Replaced the previous fixed editor-width cap with an 83-column readable measure derived from GPUI 0.2.2 `TextSystem::ch_advance` for the configured editor font at the effective zoomed font size. The text column stays centered and surplus viewport width becomes symmetric outer space.
- Made the note title center against symmetric toolbar side lanes, so Git Commit/history controls no longer shift the title when they appear or change width.
- Corrected the Iteration 8 minimap fidelity failure: sampled lines now retain bounded non-whitespace runs/indentation instead of one solid bar, dense/semantic rows win sampling collisions, and the coalesced edit refresh delay is 400 ms. Added `docs/architecture/inkvault-minimap-iteration-9-followup.md` with the VS Code/Monaco comparison and the bounded follow-up decision.
- Added explicit runtime application identity (`InkVault`, `io.inkvault.app`), native GPUI application menus, and activation. The macOS menu now exposes Settings, Vault Manager, Find in Note, Open Link and View zoom commands while retaining the existing packaged bundle identity.
- Added persisted application zoom (`75%..150%`, 10% steps) on `Cmd/Ctrl+=`, `Cmd/Ctrl+-`, and `Cmd/Ctrl+0`. Shell geometry and SVG icon sizes use GPUI rem scaling; editor text/layout geometry follows the same zoom explicitly, persisted logical widths remain unscaled, and virtual editor rows preserve the top source-line anchor across scale changes. ADR-0003 records the contract.
- Added in-file `Cmd/Ctrl+F`: a floating upper-right search surface with yellow match highlights, previous/next navigation, case-sensitive, whole-word and regex toggles, bounded/coalescing background matching, and generation/document/revision stale-result guards.
- Reading/editing-mode transitions now restore the logical top source line instead of resetting the document position.
- Reworked Markdown list projection around one shared list-prefix parser. Wrapped list/task content now uses a hanging indent aligned under the first content character; ordered `1.`/`1)`, unordered and task markers share the same source-derived anchor.
- Completed the next handbook §19.6 slice: task-checkbox clicks mutate only the task state in one undoable editor transaction, and internal Markdown/wikilinks support `Cmd/Ctrl+click` plus an explicit `Cmd/Ctrl+Enter` Open Link command while ordinary clicks still place the caret.
- Bundled the four Iteration 9 visual inputs under `docs/ui/` and updated the source audit to validate the evidence actually present in the Iteration 8 baseline rather than four historical PNG assertions whose files were absent from that archive.
- Expanded `scripts/source-audit.sh`; Iteration 9 source audit passes 260 checks. `Cargo.toml`, `Cargo.lock`, and `rust-toolchain.toml` remain unchanged. Native Rust/GPUI format/test/clippy/build checks are not-run in this sandbox because Rust 1.98.0/cargo/rustfmt/clippy/just are not installed and outbound package/toolchain download is unavailable.

## Iteration 8 — Git hardening, reading mode, minimap and indentation — 2026-09-04

- Closed the four project-local `dead_code` warnings from the Iteration 7 native run by either consuming the file/revision scope fields in stale-result guards or removing the unused projection wrapper. The remaining `block 0.1.6` / `proc-macro-error2 2.0.1` future-incompat notices are transitive through the handbook-pinned GPUI 0.2.2 dependency graph and were not hidden by dependency churn.
- Hardened Git UI state to the active `DocumentId + relative path + revision`: history results carry and validate the requested path, history UI stores its path scope, preview/restore validates the live path again, navigation invalidates in-flight generations, and file-only commit checks the saved revision before dispatch.
- Added repository-level Git scope regressions and repeated the CLI safety spike: `git commit --only -- <active-file>` commits only that note while preserving unrelated staged changes, including the intent-to-add path used for an untracked active note. History remains `--follow -- <active-file>` and historical reads resolve only the requested blob path.
- Git restore now closes the history popup only after a successful editor transaction and shows a transient corner notice containing the restored commit date/time. Merely selecting revisions keeps the history popup open. Historical mode is labeled `PREVIEW · <date>` and returning to current content remains explicit.
- Moved Git history/Commit controls beside editor Back/Forward, moved the history popup under that control cluster, changed Commit/Initialize Git to transparent blue-outline treatment, and changed automatic commit subjects from `Update file`-style copy to the active filename.
- Added a persisted global reading mode with a book SVG beside the editor title. Active reading mode uses the existing purple accent, suppresses source-marker reveal/caret/editing, and follows navigation across every note until toggled off.
- Implemented the Iteration 7 minimap plan as a low-priority source-derived overview: a coalescing background worker samples at most 4096 rows, updates on an intentionally relaxed two-second cadence, never shapes tiny text or calls `measure_all()`, and paints bounded quads through GPUI Canvas. The editor reserves a configurable 64–120 px strip when visible; clicking/dragging the minimap maps source-line ratios back to the virtual list.
- Added persisted Minimap Off/Auto/Always and width controls to Editor settings. Auto mode reserves space only for longer notes, while first load is immediate and subsequent edits keep the previous snapshot until a fresh revision arrives.
- Completed the next handbook §19.6 editing slice: `Tab` indents selected logical lines (or inserts four spaces at the caret) and `Shift+Tab` removes one indentation level without normalizing existing tab bytes, with UTF-8/source-preservation regressions.
- Expanded `scripts/source-audit.sh`; current source audit passes 245 checks before packaging. `Cargo.toml` and `Cargo.lock` remain unchanged. Native Rust/GPUI compile/test/clippy/runtime are not-run in the artifact sandbox because no Rust toolchain is installed.

## Iteration 7 — viewport stability, async highlighting/fonts and Git MVP — 2026-09-04

- Preserved the editor's logical top-line anchor across local line-count changes instead of invalidating the whole virtual list. Enter/newline and other small edits now splice only the affected rows and re-apply the prior `ListOffset`, avoiding the whole-document jump seen during typing.
- Reworked the virtual-editor scrollbar away from GPUI 0.2.2's measurement-dependent pixel maximum. The thumb now uses stable logical item progress plus measured visible-row bounds (with a first-frame estimate), so it no longer shrinks or reports a false near-top position as more virtual rows become measured. The file-tree scrollbar keeps its exact native `ScrollHandle` metrics.
- Added editor multi-click semantics: double-click selects a UTF-8-safe lexical word/run and triple-click selects the complete logical line without its line ending. Added core regressions for Cyrillic selection boundaries.
- Added small outer vertical breathing room to fenced code blocks while preserving their existing contiguous rounded code surface.
- Moved installed-font enumeration off the GPUI thread and virtualized the picker. Catalog rows deliberately stay in the already-loaded UI font so opening/scrolling the font chooser does not synchronously load and shape every installed family; the chosen family is still previewed by the setting control.
- Added a coalescing background active-note highlighter for Global Search. All current-query matches are rendered with a muted yellow background under normal syntax styling and selection, with generation/document/revision guards to discard stale work. Opening a result keeps Global Search visible instead of switching the sidebar back to the file tree.
- Implemented the first vault-level Git slice from `docs/architecture/inkvault-git-integration-research-v1.md`: explicit vault-root initialization, parent-repository safety, serialized background Git commands, literal pathspecs, async active-file status, file-scoped one-click commit after durable save, and a 100-entry file history popup with date/line stats.
- Git history preview is an ephemeral read-only projection and never checks out the worktree. The play/restore action replaces the live note through one editor transaction, marks it dirty and lets the normal autosave/conflict machinery persist it without creating a commit. Tracked and untracked file commits remain path-scoped so unrelated staged changes are not committed.
- Added `docs/architecture/inkvault-minimap-research-v1.md`: a current primary-source review of VS Code/Monaco, Zed and pinned GPUI 0.2.2, plus a phased plan for a bounded source-derived Canvas/quad minimap. The minimap itself is intentionally not enabled in Iteration 7 so performance can be gated with a paint spike first.
- Added embedded Git history/restore SVG controls plus parser/adapter/highlight regressions and expanded `scripts/source-audit.sh`; current source audit passes 228 checks. `Cargo.toml` and `Cargo.lock` remain unchanged. Native Rust/GPUI checks are explicitly not-run in the artifact sandbox because the Rust toolchain is unavailable.

## Iteration 6 — search focus, typography, Markdown editing and scroll affordances — 2026-09-04

- Decoupled global-search visibility from text-input ownership. Search mode/query/results can stay open while an editor click returns normal typing and formatting commands to the document; clicking the search field explicitly reclaims typing focus.
- Added additive/backward-compatible app settings for interface, file-tree and editor font families plus independent interface/tree/editor font sizes. GPUI's operating-system font list drives the settings picker and changes persist immediately through the existing settings path.
- Added rounded custom vertical scroll-position thumbs for the file tree and virtualized editor. They render only when the native GPUI scroll state reports overflow, follow wheel scrolling, and are draggable without forcing full-document measurement.
- Added Markdown-aware Enter behavior for unordered/task/ordered list rows: non-empty items continue their marker, checked tasks continue unchecked, and an empty marker exits the current list item.
- Added inactive Live Preview replacement of `-`/`*`/`+` list markers with source-addressable typographic bullets while the active line continues to expose raw Markdown.
- Added centralized formatting actions and cross-platform bindings for bold, italic, strikethrough, inline code and heading levels 1–3. Source mutations stay in `EditorAdapter`, including selection toggling, no-selection paired markers/current-line headings and UTF-8-safe ranges.
- Added `docs/architecture/inkvault-git-integration-research-v1.md` for the requested later vault-Git feature. The design keeps Git off the GPUI thread behind one serialized worker, uses literal pathspecs and porcelain-v2/NUL parsing, gates commits on durable saves, preserves unrelated staged files, keeps history preview read-only, and restores historical content as an ordinary dirty editor transaction without auto-commit.
- Ran a temporary-repository Git 2.47.3 spike: tracked `commit --only` preserved unrelated staged changes, direct untracked commit failed as expected, intent-to-add + path-limited commit succeeded, hook-failure behavior was inspected, and literal metacharacter paths were verified.
- Expanded `scripts/source-audit.sh`; current source audit passes 206 checks. `Cargo.toml` and `Cargo.lock` remain unchanged. Native Rust/GPUI checks are not-run in the artifact sandbox because the Rust toolchain is unavailable.

## Iteration 5 — vault manager, settings shell and sidebar interaction — 2026-09-04

- Fixed right-click menu hit testing by making context-menu surfaces explicitly occlude the workspace beneath them; menu rows now have visible hover and pressed states instead of allowing clicks to fall through to tree/editor targets.
- Changed the folder controls in the top chrome and activity rail to restore file-tree mode instead of opening a new-vault picker.
- Added a persisted, complete known-vault list and a footer vault switcher with **Управление хранилищем…**; successful workspace startup records the vault only after preparation succeeds.
- Added a reference-shaped vault manager with recent vaults on the left, Create/Open actions, intentional Sync/language mocks, and same-window replacement for the initial launcher.
- Reworked vault switching to follow the handbook single-workspace contract: dirty notes are flushed before switching, conflicts/missing notes block the switch, late edits are rechecked after target preparation, and the current root is replaced only when durable state is clean.
- Added sidebar drag-resizing with the handbook 280 px default and 180/480 px bounds, a horizontal resize cursor, persistence on drag end, and always-available rail/top controls so hiding the tree cannot strand the user.
- Added a settings gear and Obsidian-shaped settings surface. Interface (sidebar visibility/width/status bar), editor font size and file-tree sorting are real persisted controls; updater/account/language/plugin areas are explicitly marked scaffold-only.
- Added settings/recent-vault backward-compatible serde defaults and regression tests; bundled both supplied Iteration 5 visual references under `docs/ui/`.
- Follow-up compiler correction from the native macOS Iteration 5 test: GPUI 0.2.2 stateful-only `overflow_y_scroll()` / `active()` calls now receive stable element IDs first; `render_settings_overlay` returns `Stateful<Div>` consistently, and vault-manager action buttons render their labels.
- Follow-up runtime correction from the next native macOS run: the app now avoids GPUI 0.2.2's truncating text-overflow path for dynamic Unicode chrome during live width changes, using one-line clipping instead; this removes the resize-triggered UTF-8 char-boundary panic path. Added a Cyrillic highlight-boundary regression and removed the redundant unused `DEFAULT_TREE_WIDTH` UI constant (the persisted core `SIDEBAR_DEFAULT_WIDTH` remains authoritative).
- Expanded `scripts/source-audit.sh`; current source audit passes 179 checks. No dependency versions changed.

## Iteration 4 — navigation flows, tree operations and durable view state — 2026-09-04

- Changed tabs into independent navigation flows with bounded Back/Forward history; normal note activation replaces the active flow, while tree context **Open in New Tab** is the explicit new-flow action.
- Added ADR-0002 for the narrow product deviation from handbook §19.5 while retaining `DocumentId` as loaded-document identity.
- Implemented file-tree sorting, collapse-all and sidebar visibility behavior, and removed remaining non-functional chrome controls from the active workspace.
- Completed tree context operations for Move, Move to Trash and Reveal; dirty affected notes flush before structural operations, and app-known move reconciliation preserves `FileId`/`DocumentId` identity through moved subtrees.
- Added per-file cursor/top-visible editor state to the 200-entry session LRU with one-second coalesced background persistence, change-only writes, final shutdown flush and protection against overwriting newer session schemas.
- Added exact list-position restore plus a conditional floating SVG scroll-to-top button.
- Reduced global-search rows to exactly two visual lines: file name plus one-line snippet with background-highlighted query matches and ellipsis overflow.
- Added move-identity/session regressions and expanded `scripts/source-audit.sh`; current source audit passes 139 checks.

## Iteration 3 — editor interaction and visual fidelity pass — 2026-09-03

- Follow-up correction: removed the unused `set_editor_cursor` helper that produced the native `dead_code` warning.
- Follow-up correction: rename now keeps the edited value mirrored in tree/title but paints the caret only on the surface that initiated rename; the old blue outline/extra rename padding was removed, and blur/Enter commit while Escape cancels.
- Follow-up correction: global search now exposes an explicit back-to-tree control.
- Follow-up correction: fenced-code classification now accepts arbitrary leading horizontal indentation (spaces/tabs) while retaining matching marker/width close rules and the backtick-info validation.
- Replaced placeholder/glyph chrome with embedded monochrome SVG assets for the activity rail, sidebar toolbar, tabs and editor toolbar; tree rows now follow the Obsidian-style disclosure-only layout and keep text/icons vertically centered.
- Fixed tab label clipping/ellipsis and synchronized active-tab selection with the file tree so switching tabs no longer leaves a second stale highlighted row.
- Replaced the synthetic text caret with a paint-only 1 px caret positioned from GPUI `TextLayout`; pointer clicks and drag selection now map shaped visible text back through `DisplayMap` to source offsets.
- Added source-backed mouse selection, Cmd/Ctrl copy/cut/paste/select-all actions and editor/tree right-click context menus.
- Made inline rename enter from the editor title, `F2`, tree context menu and Markdown tree double-click; single/double-click dispatch is separated so the second click no longer immediately clears rename state.
- Tightened fenced-code marker/close rules, kept blank lines on the same code surface, increased code padding/rounding and added a transient `Code copied` notice; the follow-up parser accepts Obsidian-style indented fences.
- Propagated fenced-code info-string language through `DisplayMap` and added lightweight syntax coloring for common languages using the already-pinned workspace `regex` dependency; no new dependency version was introduced.
- Extended source-level regression/audit coverage for code-fence parsing, hit testing, caret rendering, selection, rename dispatch, tab clipping, context menus, SVG assets and syntax-highlight span composition.

## Bootstrap runtime/UI correction pass v1.4 — 2026-09-03

- Replaced focus-dependent mouse action dispatch for visible create controls with direct GPUI entity click listeners; New Note/New Folder now start the domain create flow from the clicked control itself.
- Creation now targets the selected folder (or selected note/active note parent), immediately reconciles the vault, selects the created item, expands its parent and opens a new note.
- Added a nested-folder creation regression fixture.
- Replaced the old full-document scroll div with GPUI `ListState`/`list`, preserving variable row heights and letting GPUI handle pixel scrolling; the 32 ms background poll only redraws when state actually changes.
- Added soft wrapping for normal Markdown and capped the readable text column at 800 px; fenced code remains non-wrapping.
- Added GPUI 0.2.2 transparent titlebar/traffic-light positioning and a custom draggable tab strip so macOS chrome is integrated instead of stacked under the native titlebar.
- Rebuilt the top tab strip, editor toolbar, activity rail, tree toolbar/footer and transient placeholder notices around the supplied `ink-ref.png` composition.
- Sampled the reference surfaces/accent colors directly (`#1c2127`, `#181c20`, `#282c34`, `#272b2f`, pink `#ff82b2`, blue `#2f80f2`) and centralized them in `ui/shell.rs`.
- Markdown note extensions are hidden in tree/tab chrome while `.md` remains unchanged on disk.
- Fixed the two local warnings shown by `boot-fix3`: `NoteLoadFailed.path` is now surfaced in the error text and the unused `VaultModel::path_item` helper is removed.
- Preserved the `boot-fix3` native run and before-screenshot as build/UI evidence.

## Bootstrap GPUI compile correction pass v1.2 — 2026-09-03

- Re-exported `create_note`, `create_folder`, file operations and `full_reconcile` from the public `core::vault` boundary used by the app.
- Replaced invalid `const gpui::rgba(...)` theme initialization with a local `const fn` that constructs `gpui::Rgba` directly.
- Corrected GPUI 0.2.2 return types for `.id(...)` interactive elements (`Stateful<Div>`), including tree/rail/action buttons.
- Made the Quick Open result container stateful before calling `overflow_y_scroll()`.
- Removed the unused `AppContext` import that failed the handbook `-D warnings` clippy gate.
- Bundled the second real macOS compiler log under `docs/build/evidence/boot-fix2-macos-2026-09-03.md`.
- Added `scripts/source-audit.sh` for non-compiler repository/source hygiene checks. It is intentionally not a substitute for `cargo check`, tests, clippy, or the handbook runtime gates.

## Bootstrap compiler correction pass — 2026-09-03

- Fixed public re-exports required by `document::file_io` and vault/link consumers.
- Aligned `EditorAdapter` cursor/selection calls with published `floem-editor-core 0.2.0`.
- Made worker channel payload types explicit where inference failed under Rust 1.98.0.
- Fixed `notify-debouncer-full 0.7.0` event-path borrowing and removed warning-only code that broke `-D warnings`.
- Added the handbook-required 2 s `PollWatcher` fallback when the native watcher cannot start; symlink following is disabled for both watcher paths.
- Added `Hash` to `Revision`, required by `DisplayMapKey`.
- Removed bootstrap-only `clippy::pedantic` enablement; handbook gate remains `cargo clippy ... -D warnings`.
- Added the real macOS compiler log under `docs/build/evidence/`.

## 0.1.0 — bootstrap MVP

- GPUI desktop shell with launcher and vault workspace.
- Local vault metadata in `.inkvault/vault.json` (non-authoritative; ADR-0001).
- Markdown/image tree, tabbed note editor, 500 ms autosave and disk-conflict guard.
- Markdown parser worker + source-preserving projection prototype; the live UI is not yet `MarkdownTree`-driven.
- Nucleo Quick Open and SQLite FTS5 background index/search architecture.
- Settings/session persistence, diagnostics, CI and macOS packaging/release recipes.

- Iteration 29: added the bounded Read Aloud WASM provider contract and buildable multi-provider sample package.
