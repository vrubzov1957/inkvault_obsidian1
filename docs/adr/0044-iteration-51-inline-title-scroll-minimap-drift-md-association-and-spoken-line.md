# ADR-0044: Iteration 51 caret-scrolled inline title, scrollbar-locked minimap drift, Read Aloud panel memory across editor fullscreen, the `.md` system association with external-open routing, and the heuristic "line being spoken" highlight

- Status: Accepted
- Date: 2026-10-01
- Supersedes: one rule from **ADR-0023/iteration 23 research** — the deliberate deferral of the `.md`
  system association, quoted in Context §4 and now implemented. It also refines **ADR-0022**
  (minimap atlas and scroll hot path) by giving the sticky window a scrollbar-locked placement in the
  drift regime, and restates the ADR-0020 rule that manual scrolling ends Read Aloud follow for a
  second input: the caret. Nothing else is replaced. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.31`
  amendment section.

## Context

Six field reports from the same session with the packaged application. Four are small UI corrections,
one is a missing platform registration, and one is a heuristic that the requirement itself asks to
keep approximate.

### 1. The virtual filename clipped a long name

The inline title above the editor is a clipped single-line field. `render_inline_title_block` drew
the text straight into a `div().overflow_hidden().whitespace_nowrap()`, with no horizontal offset, so
a long name lost its tail **and** the caret that was editing it ran off the right edge. The file-tree
rename already solved exactly this: it shapes the line, derives
`rename_scroll_offset(caret_x, text_width, viewport_width)`, and shifts the text box left by that
offset.

The difference is where the width comes from. The tree reads the persisted `settings.sidebar_width`.
The inline title has no persisted width: the editor column is resizable, zoom-scaled and
minimap-dependent. Measuring during render is not available either — `TextLayout::position_for_index`
and `bounds` only answer after prepaint, and the offset is needed while the element is being *built*.

### 2. The drifting minimap and the scrollbar disagreed

The minimap atlas is content-addressed and bounded, then clipped to a sliding window of
`panel_height / pitch` visual rows. When the document is taller than that window the window follows
the viewport with an 18 % margin of its own invention, so the viewport marker inside the minimap and
the scrollbar thumb are two independent opinions about "where we are" — they drift apart and back
together as the reader scrolls.

When the document **fits** the panel there is no window and no drift, the marker sits at its natural
place, and the two are only indirectly related. That case is fine and the requirement explicitly
keeps it.

### 3. Editor fullscreen left the Read Aloud palette on top of the editor

Focus mode (`Cmd+Shift+Enter`) hides the tab strip, the sidebar and the status bar, and forces the
minimap off — but the Read Aloud palette is a floating overlay rendered unconditionally, so it stayed
covering the fullscreen editor.

### 4. The `.md` association was deliberately deferred, and the reason no longer holds

Iteration 23 recorded:

> GPUI 0.2.2 also exposes `Application::on_open_urls`, which is the platform hook needed for
> Finder/LaunchServices file-open events on macOS. Merely declaring an association would be unsafe
> here: the first external-file window owns a single managed-vault lock, so a repeated OS-open event
> must be routed into that live workspace rather than bootstrapping a second copy. Because this
> environment cannot compile or interaction-test that lifecycle, Iteration 23 deliberately leaves the
> package association disabled instead of registering a potentially broken default viewer.

The mirror workspace itself was built then and is complete: an opaque blake3 mirror id, a session
file linking mirror ↔ original, conflict-checked export on explicit save, and a CLI/argv entry point
that imports outside files into it. What was missing is exactly the two things the paragraph names:
the platform callback, and routing a repeated open into the live workspace without a second lock.

### 5. Read Aloud follow never touched the caret, and only scrolling ended it

`ensure_current_read_aloud_visible` computed the source line of `segment.source.start` and set
`pending_scroll_source_line`. It moved the viewport and nothing else — the caret stayed wherever the
user had left it. Auto-disable existed for scroll gestures only
(`disable_read_aloud_follow_for_manual_scroll`, called from the editor wheel, drag-autoscroll and
every minimap gesture) and for a document switch. Nothing disabled follow when the user typed or
clicked.

### 6. The spoken chunk had one flat highlight and no position hint

The whole current chunk is highlighted by merging `segment.source_ranges` into the search-match range
list. There is no indication of *where inside* the chunk the voice currently is.

The provider publishes no word-level timings. The one real number available is the chunk's measured
audio duration (`SynthesisMetrics::audio_seconds`, arriving with `SpeakEventKind::Prepared` and kept
per segment in the buffer). There is no elapsed-time clock in the application at all.

## Decision

### 1. The inline title captures its own painted width and reuses the tree's rename geometry

`WorkspaceWindow` gains `inline_title_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>`, captured by an
absolutely positioned `canvas` inside the title row — the same seam `minimap_interaction_bounds`
already uses. The editing branch shapes the line (bold, because the virtual filename is bold in every
state), computes `rename_scroll_offset` against that captured width, and wraps the text in
`div().relative().left(px(-rename_scroll))` exactly as the tree does. The caret canvas is a child of
that shifted box, so it travels with the text instead of needing a second correction.

Two consequences are deliberate:

- **The offset is recomputed from the caret every frame, and there is no persisted scroll state.**
  That is what makes "reset to show the start of the name" fall out for free: when the rename ends the
  offset is gone, and a caret at index 0 produces an offset of 0 anyway.
- **An unmeasured row produces an offset of 0, not a guess.** Only the first frame of a rename that
  began before any paint is in that state, and showing the start of the name is the safe fallback.

### 2. In the drift regime the window is placed so the marker lands on the scrollbar fraction

`follow_window_start` takes an `Option<f32>` marker fraction:

- `Some(fraction)` — the editor scrollbar is on screen. The window is placed at
  `viewport_start - fraction * visible_rows`, clamped to `total_rows - visible_rows`.
- `None` — no scrollbar. The previous 18 % margin follow runs unchanged, with its hysteresis, so a
  document that fits keeps byte-identical behaviour.

The marker itself is still painted from `(viewport_start - window_start)`, so this single placement is
what makes the marker and the scrollbar thumb coincide; no second geometry path and no change to the
marker drawing code. The lock is therefore a property of the *drift algorithm*, which is what the
requirement asked to correct.

**The clamp is the one place the lock can break, and it is documented rather than hidden.** The window
cannot scroll past its own end, so within the last few percent of the document the marker can sit
below the thumb. Measured: for a 10 000-row document with 1 000 visible rows and a 200-row viewport,
the clamp does not engage above roughly 92 % scroll progress.

A track click is now regime-dependent:

- drifting → **page up / page down** (above the marker pages up, below pages down), because a panel
  fraction no longer names a stable document position: the atlas under the pointer is a sliding window
  that has already been placed for the current viewport. The page step goes through the same
  `scroll_by` + logical-top bookkeeping the accelerated minimap wheel uses.
- not drifting → the existing exact jump, unchanged.

Marker drag is untouched in both regimes.

### 3. Entering editor fullscreen minimises the Read Aloud palette and remembers whether it was open

`read_aloud_panel_was_open` records the palette's visibility. `sync_editor_focus_mode_panels` is the
only place that reads or writes it, and it uses **minimise** semantics — hiding a palette must never
stop a speech session. The transition is a pure function (`focus_mode_panel_transition`) so the table
is testable without a window, and the remembered flag doubles as the idempotence guard: a repeated
entry cannot overwrite the memory with the already-minimised state.

Every path that ends focus mode routes through the helper, not just the toggle: `tick` clears the mode
when the workspace empties, and `close_tab` clears it when the last tab closes. A palette the user had
closed before entering stays closed.

### 4. The association is registered on all three platforms, and a repeated open is routed into the live window

**Registration.** `packager.json` declares `fileAssociations` for `md` and `markdown` with role
`editor`; cargo-packager 0.11.8 turns exactly that into `CFBundleDocumentTypes` with
`CFBundleTypeExtensions` and `CFBundleTypeRole`, **measured** by running the packager against a scratch
config and reading the emitted `Info.plist`. The Linux and Windows portable archives carry the payload
the user runs once (`inkvault.desktop` + `install-associations.sh` claiming
`text/markdown;text/x-markdown`, and `install-associations.ps1` registering `HKCU\Software\Classes`),
because a portable archive has no package manager to do it.

**Routing.** `App::on_open_urls` is registered in `main.rs` on the `Application` value, before `run`.
GPUI hands the callback no `App`, no window, and may invoke it from the platform thread, so it only
converts the values to paths and deposits them in a process-global queue
(`crates/app/src/platform/open_requests.rs`). `WorkspaceWindow::tick` drains it:

- **this window already owns the managed external workspace** → import in place, off the UI thread,
  reporting back through the existing event pipeline. The process already holds that vault's lock, so
  no second lock is taken and the refusal ADR-0023 feared cannot happen.
- **this window is a different vault** → hand the paths to the ordinary external-file entry point,
  which opens the managed workspace in its own window and fails closed with the existing landing error
  if the lock is held.

A whole re-imported session is delivered as one `ExternalWorkspaceReplaced` event rather than merged
entry by entry: an import also refreshes existing entries' fingerprints and repairs mirrors that
moved, and merging into the live clone would write those refreshes back out.

URL conversion is a pure, tested function. `file://` URLs are percent-decoded; a non-`localhost`
authority is **refused** rather than rewritten into a local path that does not exist; the Windows
`file:///C:/...` form loses the URL slash and keeps its drive letter; a scheme this application does
not handle is not treated as a path.

### 5. Follow owns the caret, and any caret the user moves ends follow

`ensure_current_read_aloud_visible` now also places the caret at the start of the chunk — a plain
caret, not a selection, because a selection would swallow the next keystroke — and records the offset
it wrote in `read_aloud_follow_caret`. It only records a placement the editor actually accepted: a
plan pinned to a superseded revision can name an offset the live document no longer has, and claiming
a placement that did not happen would disable follow on the next pump.

The detection is a **comparison in the event pump**, not a hook on each input path:

> if follow is on, playback is active, and the live caret differs from the offset follow placed, the
> user moved the caret — turn follow off.

One rule covers typing, clicking, IME commits, navigation commands and plugin edits, and it cannot
fire from follow's own placement because that placement records what it wrote. The user's constraint —
that a disabled follow must not move the caret — holds by construction, because the caret placement is
gated on `self.read_aloud.follow`.

### 6. The spoken-line band is a heuristic derived from the published audio duration

`read_aloud_chunk_started_at` is anchored at the audible boundary (`SpeakEventKind::Started`), and the
fraction is `elapsed / audio_seconds`. The fraction is applied to the chunk's own source byte span,
snapped to a character boundary, and turned into the byte range of the containing line. That range is
stored with the document and revision it came from, and painted as a lighter yellow band — the same
`SEARCH_MATCH_BG` token at a lower alpha, so no new theme role is introduced and the band stays
distinguishable inside the already-highlighted chunk.

The cost control is one line of code with a large effect: the pump replaces the cached estimate only
when the **line** changes, and only then reports a change. A ten-second chunk therefore costs one
comparison per pump instead of a repaint per frame, and no glyph is re-shaped until the band lands on
a different row. The estimate is `Option`, recomputed from owned data, and stored as a single tuple —
there is no per-frame allocation and nothing to leak.

This is explicitly a hint, not an authority. It is wrong at chunk boundaries and on chunks whose
spoken text diverges from the source, which is why it is painted as a band *inside* the authoritative
chunk highlight rather than replacing it.

## Consequences

- The inline title and the file-tree rename now scroll identically, and the shared geometry has one
  tested authority (`rename_scroll_offset`) instead of two.
- The minimap's drift regime is visually pinned to the scrollbar; the short-document regime and the
  marker's drag lifecycle are unchanged, and the atlas remains a pure transform with no repaint on the
  scroll path.
- The lock is not exact in the last few percent of a very long document. That is a documented
  consequence of the window being unable to scroll past its own end, not a bug to be "fixed" by
  reintroducing a second geometry path.
- Editor fullscreen no longer needs a per-panel special case: the palette memory is one helper every
  focus-mode exit routes through.
- InkVault is now a `.md` handler on macOS, and the portable archives ship the payload for Linux and
  Windows. The macOS bundle was verified by building it and reading the emitted `Info.plist`; the
  Linux and Windows payloads were verified by building the archives and inspecting their contents.
  Actually *installing* an association and observing Finder deliver a file to a running instance is
  **not** verified here — this environment cannot run the GUI.
- Read Aloud follow is now a caret-and-viewport follow, and the caret is what the user takes back to
  end it. The pump comparison is the single owner of that rule.
- The spoken-line band adds no per-frame work and no allocation, and it degrades to "no band" whenever
  the duration is unknown (MP3 payloads report `None` until a decoder exists), rather than guessing.
