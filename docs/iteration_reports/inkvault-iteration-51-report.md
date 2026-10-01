# InkVault — Iteration 51 report

**Date:** 2026-10-01  
**Status: SUCCESS (native gates all green: audit `PASS=710 FAIL=0`, clippy clean, `cargo fmt --check`
clean, 540 tests passed / 0 failed, and every new or changed audit guard proven non-vacuous. The six
behaviours are source-verified and unit-tested; no GUI interaction was possible in this environment —
see "Checks" and "Known limitations".)**

Baseline: commit `81521bb` (iteration 50). Working doc written before the first edit:
`docs/working/inkvault-iteration-51-worklog.md`.

## Diagnosis

Six field reports from the same session with the packaged application. Each one was reproduced in the
source **before** any edit, and they turned out to be six different kinds of gap:

1. a clipped single-line field with no scroll state at all;
2. two indicators of the same position (minimap marker and scrollbar thumb) that had no shared
   authority;
3. a transient mode that hid the shell but not a floating panel;
4. a platform capability that was deliberately deferred in iteration 23, for a reason that no longer
   holds;
5. a follow feature that moved the viewport and never the caret, and that only scrolling could end;
6. a highlight that could not say *where inside* the chunk the voice is, from a provider that
   publishes no word-level timings.

## Что сделано

### 1. The virtual filename scrolls with the caret and resets to the start of the name

`WorkspaceWindow` gained `inline_title_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>`, captured by an
absolutely positioned `canvas` inside the title row — the same seam `minimap_interaction_bounds`
already used. The row's width cannot come from settings the way the tree's does: the editor column is
resizable, zoom-scaled and minimap-dependent.

The editing branch now shapes the line (bold, because the virtual filename is bold in every state),
computes `rename_scroll_offset` against the captured width, and wraps the text in
`div().relative().left(px(-rename_scroll))` — the file-tree rename's geometry, reused verbatim. The
caret canvas is a child of that shifted box, so it travels with the text.

`TextLayout::position_for_index` and `bounds` were **not** used for the measurement: they only answer
after prepaint, and the offset is needed while the element is being built. Shaping is also what the
tree does, so the two rename surfaces now share one tested geometry authority.

"Reset to show the start of the name" needed no separate code: the offset is recomputed from the caret
every frame and there is no persisted scroll state, so it disappears when the rename ends — and a caret
at index 0 already produces an offset of 0.

### 2. A drifting minimap is locked to the scrollbar; a track click pages

`follow_window_start` gained a marker-fraction argument, and the drift algorithm is what changed:

- **drifting** (`Some(fraction)`) — the window is placed at
  `viewport_start - fraction * visible_rows`, clamped to `total_rows - visible_rows`. Because the
  marker is still painted from `(viewport_start - window_start)`, that one placement is what makes the
  marker land exactly on the scrollbar thumb's fraction. No second geometry path, no change to the
  marker drawing, and the atlas stays a pure transform with no repaint on the scroll path.
- **a document that fits** (`None`, no scrollbar) — the previous 18 % margin follow runs unchanged,
  hysteresis included, so the short-document behaviour is byte-identical.

`editor_scrollbar_thumb_fraction` derives the fraction from the existing
`scrollbar_metrics` + `vertical_scrollbar_geometry` pair; `minimap_is_drifting` exposes the painter's
own predicate so the pointer gesture and the painter cannot disagree about which regime is active.

A track click is now regime-dependent. Off-marker click on a **drifting** minimap pages up or down
(above the marker pages up, below pages down) through the same `scroll_by` + logical-top bookkeeping
the accelerated minimap wheel uses, and it disables Read Aloud follow like every other manual scroll.
On a document that fits, the exact jump is kept. Marker drag is untouched in both regimes.

**Measured limit:** the window cannot scroll past its own end, so the lock is inexact within the last
few percent of a very long document. For 10 000 rows / 1 000 visible / a 200-row viewport the clamp
does not engage above roughly 92 % progress. This is documented in ADR-0044 and in the handbook
amendment rather than papered over with a second geometry path.

### 3. Editor fullscreen minimises the Read Aloud palette and restores it only if it was open

`read_aloud_panel_was_open` records the palette's visibility and
`sync_editor_focus_mode_panels` is the only code that reads or writes it. It uses **minimise**
semantics — hiding a palette must never stop a speech session — and the remembered flag doubles as the
idempotence guard, so a repeated entry cannot overwrite the memory with the already-minimised state.
The transition table is a pure function (`focus_mode_panel_transition`) so it is testable without a
window.

Every path that ends focus mode routes through the helper, not just the toggle: `tick` clears the mode
when the workspace empties, and `close_tab` clears it when the last tab closes. A palette the user had
closed before entering stays closed.

### 4. The `.md` association is registered, and a repeated open is routed into the live window

**Registration.** `packager.json` declares `fileAssociations` for `md` and `markdown` with role
`editor`. The Linux and Windows portable archives carry the payload the user runs once, because a
portable archive has no package manager: `inkvault.desktop` + `install-associations.sh` claiming
`text/markdown;text/x-markdown` via `xdg-mime`, and `install-associations.ps1` registering
`HKCU\Software\Classes\.md` → `InkVault.md` → `shell\open\command`.

**Routing.** `App::on_open_urls` is registered on the `Application` value in `main.rs`, before `run`.
GPUI hands that callback no `App`, no window, and may invoke it from the platform thread, so it only
converts the values to paths and deposits them in a process-global queue
(`crates/app/src/platform/open_requests.rs`). `WorkspaceWindow::tick` drains it:

- this window already owns the managed external workspace → import in place, off the UI thread,
  reporting back through the existing event pipeline. The process already holds that vault's lock, so
  the second-lock refusal iteration 23 feared cannot happen.
- this window is a different vault → hand the paths to the ordinary external-file entry point, which
  opens the managed workspace in its own window and still fails closed if the lock is held.

A whole re-imported session arrives as one `ExternalWorkspaceReplaced` event rather than being merged
entry by entry: an import also refreshes existing fingerprints and repairs moved mirrors, and merging
into the live clone would write those refreshes back out.

URL conversion is pure and tested: `file://` URLs are percent-decoded; a non-`localhost` authority is
**refused** rather than rewritten into a local path that does not exist; the Windows `file:///C:/...`
form loses the URL slash and keeps its drive letter; a scheme this application does not handle is not
treated as a path.

### 5. Follow owns the caret, and any caret the user moves ends follow

`ensure_current_read_aloud_visible` now also places the caret at the start of the chunk — a plain
caret, not a selection, because a selection would swallow the next keystroke — and records the offset
it wrote. It records a placement only when the editor actually accepted it: a plan pinned to a
superseded revision can name an offset the live document no longer has, and claiming a placement that
did not happen would disable follow on the next pump.

Detection is a **comparison in the event pump**, not a hook on each input path: if follow is on,
playback is active, and the live caret differs from the offset follow placed, the user moved the caret
and follow turns off. One rule covers typing, clicking, IME commits, navigation commands and plugin
edits, and it cannot fire from follow's own placement. The requirement that a disabled follow must not
move the caret holds by construction, because the placement is gated on `self.read_aloud.follow`.

### 6. The "line being spoken" band is a cheap, bounded heuristic

`read_aloud_chunk_started_at` is anchored at the audible boundary, and the fraction is
`elapsed / audio_seconds` — the chunk's measured audio duration is the one real number the provider
publishes. The fraction is applied to the chunk's own source byte span, snapped to a character
boundary, and turned into the byte range of the containing line. That range is stored with the
document and revision it came from and painted as a lighter yellow band inside the already-highlighted
chunk (the same `SEARCH_MATCH_BG` token at a lower alpha, so no new theme role).

The cost control is one comparison: the pump replaces the cached estimate only when the **line**
changes, and only then requests a repaint. A ten-second chunk therefore costs one comparison per pump
instead of a repaint per frame, no glyph is re-shaped until the band moves to another row, and the
estimate is a single `Option` tuple of owned data with nothing to leak. It disappears rather than
guessing when the duration is unknown (MP3 payloads report `None` until a decoder exists).

## Изменённые / новые файлы

| path | what and why |
|---|---|
| `crates/app/src/ui/window.rs` | `inline_title_bounds` + the shifted title box and shaped offset; `editor_scrollbar_thumb_fraction`, `minimap_is_drifting`, `page_editor_viewport`, the drift-aware track click; `read_aloud_panel_was_open` + `sync_editor_focus_mode_panels` + `focus_mode_panel_transition` and its three call sites; `drain_open_requests`, `spawn_import_external_paths`, the `ExternalWorkspaceReplaced` handler; `read_aloud_follow_caret` + caret placement + `disable_read_aloud_follow_for_manual_caret`; `read_aloud_chunk_started_at` / `read_aloud_started_index` / `read_aloud_line`, `estimate_read_aloud_line`, `update_read_aloud_line`, `read_aloud_offset_in_chunk`, `source_line_range_at`; 5 new tests |
| `crates/app/src/ui/minimap.rs` | `follow_window_start` takes the marker fraction; `MinimapTextureCache::is_drifting`; `render` takes the fraction; 3 new tests, 2 existing tests updated to the new signature |
| `crates/app/src/ui/editor_block.rs` | `BlockDecorations::read_aloud_line`, `HighlightOverlays::read_aloud_line`, `READ_ALOUD_LINE_ALPHA`, the visible-range projection and the band's paint order (after search matches, before the selection) |
| `crates/app/src/platform/open_requests.rs` *(new)* | process-global open-request queue, `file://` → path conversion, 3 tests |
| `crates/app/src/platform/mod.rs` | registers the new module |
| `crates/app/src/main.rs` | registers `Application::on_open_urls` before `run` |
| `crates/app/src/app_events.rs` | `AppEvent::ExternalWorkspaceReplaced` |
| `packager.json` | `fileAssociations` for `md` / `markdown`, role `editor` |
| `scripts/package_portable.py` | Linux desktop entry + install script, Windows registry script |
| `scripts/source-audit.sh` | the iteration-23 "no association" assertion is retired and replaced by positive assertions on the exact JSON shape and the per-platform payloads; 7 new iteration-51 guards |
| `docs/adr/0044-…-spoken-line.md` *(new)* | the architecture record |
| `docs/adr/README.md` | index entry |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | append-only `35.31. Iteration 51` amendment (nothing above it changed) |
| `docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md` | §4 records the deferral **and** its resolution; the stale "association disabled" claim is gone |
| `docs/release/cross-platform-packaging.md` | the association table and how a repeated open is routed |
| `docs/working/inkvault-iteration-51-worklog.md` *(new)* | the working doc |

## Важные архитектурные решения

- **Two indicators of the same position are pinned by placement, not by a second geometry path.** The
  minimap window is placed so its own marker lands on the scrollbar's fraction; the marker keeps being
  painted from the viewport rows.
- **A navigation gesture follows the regime it is in.** Paging on a drifting minimap, exact jump on a
  document that fits.
- **A clipped single-line field owns no scroll state.** The offset is derived from the caret every
  frame, which is why the reset behaviour is free.
- **A transient mode remembers panel visibility** instead of recomputing it, in one helper every
  focus-mode exit routes through.
- **A platform capability is registered where the platform delivers it and routed where the lock
  lives** — into the live window when it already owns the workspace, otherwise to the ordinary entry
  point.
- **A URL we cannot open is refused, not rewritten.**
- **Follow owns what it moves, and one comparison detects the user taking it back.**
- **A heuristic that cannot be exact must be cheap, bounded and visibly approximate** — painted inside
  the authoritative chunk highlight, never instead of it.
- **A guard that forbids a capability is retired with the capability, not weakened.**

## Checks

| command | result | note |
|---|---|---|
| `bash ./scripts/source-audit.sh` | **passed** | `PASS=710 FAIL=0 TOTAL=80000ms` (iteration 50: 695) |
| guard non-vacuity probe (`/tmp/guard_probe51b.py`) | **passed** | 8/8: clean=pass → injected=fail → restored=pass for every new or changed guard |
| first-pass probe (`/tmp/guard_probe51.py`) | **4/8, probe defect** | four cases reported "vacuous". All four were the probe's fault, not the guards': `.left(px(-rename_scroll))` and `marker_fraction: Option<f32>` each appear twice (the tree rename, the second signature), and two mutations (`ExternalWorkspaceReplaced` → `…Renamed`, `fn sync_editor_focus_mode_panels` → `…_renamed`) left the original string as a *prefix*, so a substring grep still matched. The corrected probe mutates the exact construct and reaches 8/8. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** | clean |
| `cargo fmt --all --check` | **passed** | clean |
| `cargo test --workspace --locked` | **passed** | 540 passed / 0 failed |
| `cargo-packager -c <scratch config> -f app` + `Info.plist` inspection | **passed** | `CFBundleDocumentTypes` with `CFBundleTypeExtensions = [md, markdown]` and `CFBundleTypeRole = Editor` |
| `python3 scripts/package_portable.py --platform linux --binary target/release/inkvault` + archive listing | **passed** | archive contains `inkvault.desktop` and `install-associations.sh` |
| `python3 scripts/package_portable.py --platform windows --binary target/release/inkvault` + archive listing | **passed** | archive contains `install-associations.ps1` |
| installing an association on a real host and opening a `.md` from the file manager | **not-run** | this environment cannot run the GUI |
| GUI gesture traces for items 1, 2, 3, 5, 6 | **not-run** | same reason |
| `cargo deny check` | **not-run** | not installed on this host |

## Exact build / run / manual verification commands

```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"
bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p inkvault-app --locked            # or: just dev
python3 /tmp/guard_probe51b.py                # guard non-vacuity
```

Manual verification of the six items (needs a GUI):

1. Open a note whose name is longer than the editor column; click the inline title and move the caret
   to the end — the title scrolls with the caret; click away — the name starts at the left edge again.
2. Open a very long note (minimap drifting): the minimap marker and the scrollbar thumb stay at the
   same level while scrolling; clicking above/below the marker pages up/down. Open a short note: the
   marker sits at its natural place and clicking jumps exactly there.
3. Start Read Aloud so its palette is on screen, press `Cmd+Shift+Enter`, then press it again — the
   palette is hidden while fullscreen and returns on exit. Close the palette first and repeat — it
   stays closed.
4. `just package-macos`, then `open dist/InkVault.app`, quit it, and double-click a `.md` file — it
   opens in the managed external workspace. Repeat while the app is already running with that
   workspace open — the file is imported into the live window, no second lock error.
5. With follow on, each chunk boundary puts the caret at the start of the chunk. Move the caret or
   scroll once — follow turns off and no later chunk moves the caret.
6. While Read Aloud plays a long chunk, a lighter yellow band tracks the line most likely being read.

## Known limitations

- **The minimap lock is inexact in the last few percent of a very long document.** The window cannot
  scroll past its own end; the clamp is the only case where the marker and the thumb can diverge.
- **The spoken-line band is a heuristic.** It is wrong at chunk boundaries and on chunks whose spoken
  text diverges from the source, which is why it is painted inside the authoritative chunk highlight.
  It is absent whenever the provider reports no audio duration (MP3 payloads today).
- **The `.md` association is registered but not installed-and-observed here.** The macOS bundle's
  `Info.plist` and both portable archives were inspected; a real host install and a file-manager open
  remain unverified.
- **The Read Aloud caret placement is skipped when the plan's document is not loaded**, which is the
  same condition that already disables follow.
- A second InkVault process is still refused by the vault lock; the OS association routes into the
  *running* instance, it does not add cross-process forwarding.

## Что важно следующей итерации

1. **Run the GUI verification list above on a target host.** Every one of the six behaviours is
   source-verified and unit-tested, and none of them has been seen working. The `.md` association in
   particular has a whole lifecycle (install → launch → repeated open → save-back) that only a real
   host can exercise.
2. **Re-check the minimap lock at the document end.** If the clamp is visible in practice, the honest
   fix is a scaled-to-fit minimap for the drift regime, which is an ADR-level change, not a tweak to
   the placement formula.
3. **Consider a decoder for MP3 payloads** so the spoken-line band is available for every provider
   rather than only those that report `audio_seconds`.
4. **A Read Aloud follow keybinding still does not exist.** `ToggleReadAloudFollow` is reachable from
   the toolbar and the settings panel only.
5. `cargo deny check` is still not installed on this host; the dependency surface did not change this
   iteration (no new crate), so the previous evaluation stands.
