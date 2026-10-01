# ADR-0045: Iteration 52 a single-visual-row "line being spoken" band, an explicit in-chunk position clock, a state-named tab lock row, and the Obsidian-style right pane with an outline mode

- Status: Accepted
- Date: 2026-10-01
- Supersedes: two rules from **ADR-0044 §6**, quoted in Context §1 and §2 and now replaced — the band
  is no longer a `HighlightStyle` byte range over a source line, and the in-chunk position is no
  longer "there is no elapsed-time clock in the application at all". It also refines **ADR-0039**
  (the sidebar resize dead zone) by giving the same band geometry a second, mirrored instance on the
  right seam, and it restates the ADR-0043 rule that a checkmark row names a state rather than an
  action. Nothing else is replaced. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.32`
  amendment section.

## Context

Four field reports from the same session with the packaged application: two are defects in the
Iteration 51 "line being spoken" heuristic and the TTS pause/resume path, one is a wording correction,
and one is a new piece of workspace chrome.

### 1. The spoken-line band covered every visual row of a wrapped source line

ADR-0044 §6 chose the shape: the audio fraction is converted to a byte offset, the offset is widened
to the containing **source line**, and that byte range is painted as a `HighlightStyle` background.

> That range is stored with the document and revision it came from, and painted as a lighter yellow
> band — the same `SEARCH_MATCH_BG` token at a lower alpha…

A `VisualBlock` is one source line (`crates/core/src/display_map/model.rs`), and the row is rendered
with `.whitespace_normal()` and `.w_full()`, so GPUI wraps it into as many visual rows as the text
needs. A `HighlightStyle` is a byte range over the row's *text*, and GPUI replays it on every visual
row the block wraps into. The band therefore banded the whole paragraph. In the note where the user
first saw it "split normally", the source line did not wrap, so source line and visual row coincided
by accident — which is exactly the report: "at first it split normally, then in another file it lit
the whole long line".

The same report also rejected the colour:

> the band is painted as a lighter yellow band — the same `SEARCH_MATCH_BG` token at a lower alpha

`search_match_background` in the classic dark palette is `#6f5d24`, a **dark** yellow. Composited at
α = 0.32 over the editor background it *darkens* the row. The requirement is the opposite: a lift so
faint it is barely visible.

### 2. Pause/Play did not resume inside the chunk

The report: pausing and pressing play "does not continue from where it stopped … it jumps to the next
chunk", except for pauses under about five seconds.

ADR-0044 §6 stated the cause of this one outright:

> There is no elapsed-time clock in the application at all.

`read_aloud_chunk_started_at` was set once on `SpeakEventKind::Started` and read as
`started_at.elapsed()`. Pausing did not touch it. The position inside the chunk therefore kept running
while the audio was suspended, and every consumer of it — the band, and the elapsed the OS media
session was told — inherited the drift. `sync_media_session` published a literal `Duration::ZERO` with
a real duration, so the system's scrubber sat at zero for a chunk that was part way through.

The user also asked for the reset rule explicitly: the position must be dropped "when a transition
between chunks, completion or stop happens — so that the mechanism does not interfere with anything".

### 3. The tab lock row described an action next to a checkmark

`checked_row("context-tab-lock", if locked { "Unlock" } else { "Lock" }, locked)`. The row already
carries a tick that says which state is true, so a command label reads as a second, contradictory
statement.

### 4. There is no right-hand pane

The workspace has a left sidebar with an activity rail, a toolbar, a footer and a mouse-resizable
width. It has no right-hand pane at all — no toggle, no second column, and no place for the
navigation surface the user asked for: an outline of the note's headings, each row a jump target.

The requirement also names the *future*: the pane will host more than an outline — "maybe an AI
chat-bot, maybe the contents of a plugin that requests this pane". So the shape of the pane is part of
the decision, not just its first content.

## Decision

### 1. The band is a quad over one visual row, painted from the shaped layout, behind the glyphs

The band can no longer be an entry in the row's highlight list, because the wrap points that split a
source line into visual rows exist only *after* the text has been shaped. It moves to paint time.

- `BlockDecorations.read_aloud_line: Option<Range<SourceOffset>>` becomes
  `read_aloud_offset: Option<SourceOffset>` — deliberately a **point**, not a range. A range invites
  the source-line widening back; a point cannot be widened without a deliberate edit.
- `prepare` maps that source offset onto the row's *visible* text (`PreparedBlock.read_aloud_byte`),
  which is where the source→visible mapping already lives and is already tested. The mapping is 1:1
  when the run is literal, and falls back to the run start for a replacement, so a hidden marker
  (`# `) cannot place the band inside a marker that is not on screen.
- The rich row render paints one quad at `position_for_index(byte).y` with the layout's
  `line_height()`, spanning the layout's `bounds().size.width`, in the new
  `ReadAloudLineBackground` role.
- The quad is a **canvas child inserted before the text child**. `Div::paint` iterates `self.children`
  in insertion order, so it lands *behind* the glyphs rather than tinting them — the inverse of the
  caret canvas in the same function, which is added after the text precisely so it paints on top.
- `source_line_range_at` is deleted. Its only caller was the widening this decision removes.

**The colour is a new theme role, not a reuse.** `ReadAloudLineBackground` is a light yellow at low
alpha in both palettes (classic dark `rgba(0xffe9a324)`, light `rgba(0xf2c94c38)`), wired through the
role enum, the `color()` match, the role-list test array, `ThemeColors`, both palette constructors and
the JSON override key `read_aloud.line_background`. The requirement's "very barely visible" is what
the alpha encodes, and it is the opposite sign of the search-match yellow: a *lift*, never a
darkening, in either theme.

### 2. The position inside the chunk is an explicit clock with three operations

`WorkspaceWindow` gains `read_aloud_chunk_elapsed: Duration` and
`read_aloud_pause_started_at: Option<Instant>`, and one pure function owns the arithmetic:

```rust
read_aloud_position(accumulated, running) = accumulated + running.unwrap_or_default()
```

`read_aloud_elapsed_in_chunk()` is that function applied to the frozen part and the still-growing part,
where the growing part is `None` exactly while a pause is outstanding. The three operations are:

- `pause_read_aloud_clock()` — fold the running part into the frozen part, clear the anchor, mark the
  pause. Called **before** the worker is signalled, so the estimate and the media session stop
  advancing at the same instant the audio does.
- `resume_read_aloud_clock()` — re-anchor at `Instant::now()`, so the clock continues from the frozen
  value rather than from the wall clock. It only does so **while the resume stays on the same chunk**;
  a resume that also applies a deferred `Finished` has moved to the next chunk, and the new chunk must
  not inherit the previous position. That decision is a pure predicate
  (`resume_keeps_the_chunk(anchored_index, current_index)`).
- `reset_read_aloud_clock()` — drop all three fields. Called from every boundary: stop, panel close,
  a fresh plan, and a real seek.

`SpeakEventKind::Started` re-anchors from scratch, which is what makes the reset rule complete: no
path needs to remember to clear the clock at a chunk transition, because the transition itself
installs a new one.

Two details are deliberate:

- **A no-op seek keeps its position.** `seek_read_aloud_to` returns early when the target index is
  already the current one, and the reset sits *after* that early return. A media-session "seek to the
  same chunk" is not a boundary, and resetting there would lose the position for no reason.
- **The media session is told a quantised elapsed.** `sync_media_session` publishes
  `Duration::from_secs(elapsed.as_secs())` for both `Playing` and `Paused`. Whole seconds, because
  the publish is change-gated and a sub-second elapsed would rebuild the framework dictionary on
  every pump for a value the system renders as a scrubber position.

**The deferred-`Finished` replay is kept, and this is why.** `ReadAloudState::completed()` defers a
`Finished` for the current segment while the status is `Paused`, and `resume()` applies it. The worker
commits to the next chunk as soon as a chunk's player exits, and it cannot un-commit; if the UI
ignored the deferred event, the audio would be on chunk *n + 1* while the UI still highlighted chunk
*n*. The replay is what keeps the two in step, and it is covered by
`finished_race_during_pause_does_not_advance_until_resume`. What changed is that the UI no longer
carries the *previous* chunk's position across that boundary — that was the defect, not the replay.

Reviewed and rejected: making `resume()` stay on the current chunk. It would desynchronise the UI from
a worker that has already moved on, and the case it appears to fix — a pause that lands mid-chunk —
cannot produce a `Finished` at all: `poll_playback` returns early while `state.paused`, and the
bounded playback deadline (minimum 120 s) is skipped entirely while paused.

### 3. A checkmark row names the state

`checked_row("context-tab-lock", if locked { "Locked" } else { "Unlocked" }, locked)`. The rule is the
one ADR-0043 established for the spelling rows: when the row itself renders the truth, the label
describes the truth. Both halves change, not just the one the report named — "Lock" next to a tick is
the same contradiction as "Unlock" next to a tick, and leaving one of them would make the pair read as
"the checked one is the action".

### 4. The right pane is a host with modes, and the outline is its first mode

**The pane is chrome; a mode is content.** The split is enforced by types, not by convention:

- `RightPaneMode` (`crates/core/src/session.rs`) is the identity of a content provider: `ALL` is the
  switcher order, `label()` is the tooltip, and the persisted name is its serde name.
- `RightPaneContent` (`crates/app/src/ui/right_pane.rs`) is what a mode contributes — today
  `Outline { headings, active }` or `Empty(reason)`.
- `render_right_pane_body` matches on the resolved content, and `right_pane_content` matches on the
  mode. **Those two matches are the extension seam.** A future mode is a variant in each plus a body
  renderer; it inherits the toggle, the width, the drag band, the persistence, the header and the
  switcher unchanged. A plugin-provided pane is the same shape with the content arriving from the
  plugin instead of from `outline_headings`.
- `crates/app/src/ui/right_pane.rs` holds only what can be reasoned about without a window: the
  geometry constants, the mode→icon/id/empty-message mapping, the drag arithmetic and the
  indent rule. The pane's *methods* stay next to the fields they read, because private fields of
  `WorkspaceWindow` are not reachable from a sibling module.

**Width, toggle and drag mirror the sidebar, with one measured difference.** The pane's width lives in
`AppSettings` (`right_pane_visible`, `right_pane_width`, `right_pane_mode`), is clamped by
`normalize()` to its own `RIGHT_PANE_MIN_WIDTH`/`RIGHT_PANE_MAX_WIDTH` range — independently of
`sidebar_width` — and is persisted by the same path. The toggle is a topbar control placed after the
editor-fullscreen control, as the requirement asked.

The drag is **delta-based**, unlike the sidebar's:

> `MouseMoveEvent` carries no window size (`gpui-0.2.2/src/interactive.rs`: `position`,
> `pressed_button`, `modifiers`).

The sidebar can compute its width from an absolute pointer x because it is anchored to the window's
left edge. A right-docked pane's width is `window_width - pointer_x`, and the window width is not on
the event, so `begin_right_pane_resize` captures `(pointer_x, width)` and
`right_pane::width_after_drag(start_width, dx)` does the rest — one pure, tested function that clamps
to the same range `normalize()` enforces.

**No runtime mirror.** The sidebar keeps `app.sidebar_visible` alongside the setting because the
settings window previews it. Nothing previews the right pane, and a vault's
`VaultPresentationSettings` deliberately does not carry it — the pane is app chrome, not vault state —
so the setting is the single source of truth and there is no second copy to disagree with.

**The outline is a plain line scan, not a parser query.** `crates/core/src/markdown/outline.rs` is a
pure function over the source: ATX headings only, fence-aware, closing-`#`-aware, `#hashtag`-rejecting.
Setext underlines are deliberately not recognised — an underline is ambiguous with a thematic break
and with front-matter delimiters, and guessing wrong puts a navigation target where the document has
no heading. The heading's offset points at its **text**, not at the `#` markers, so a click places the
caret where the reader would have put it.

The list is virtualized and revision-cached, for the same reasons the tree is: the pane rebuilds every
frame it is visible, and an outline of a few thousand headings must not build a few thousand elements
per frame. `EditorViewState::outline_snapshot` is revision-addressed like `document_stats_label`, the
`ListState` is spliced by heading offset so typing below a heading does not reset the pane's scroll,
and the pane gets its own `ScrollbarKind::RightPane` so the thumb is draggable and not a decoration.

Clicking a heading reuses the search-jump path: place the caret with
`document.editor.set_cursor(offset, false)`, hand the source line to `pending_scroll_source_line`,
invalidate the projection and reset the caret blink. A heading click therefore lands exactly where a
search-result click lands, including the caret reveal, and the keyboard returns to the editor.

**The mode switcher is the sidebar toolbar's control size.** `RIGHT_PANE_SWITCH_SIZE` is 26 px with a
15 px icon — the create/follow buttons the requirement pointed at — laid out centred and vertically
centred, the active mode in `ACCENT` and the rest in `ICON_MUTED`.

## Consequences

- The band is one visual row in every case, including a source line that wraps ten times, and it is a
  lift rather than a darkening in both themes. The cost is that the band is now painted rather than
  highlighted, so it exists only on the rich row path — which is where the spoken row already is,
  because the chunk highlight forces `editor_block_has_dynamic_decorations`.
- The estimate is still explicitly a hint: it is derived from a duration and a fraction, and it is
  wrong at chunk boundaries. It is painted inside the authoritative chunk highlight, never instead of
  it, and it disappears rather than guessing when the duration is unknown.
- Pause now freezes a real number, resume continues from it, and every boundary drops it. The OS
  scrubber moves with the audio instead of sitting at zero.
- A pause that lands after the chunk's player has already exited still advances to the next chunk on
  resume. That is the worker's commit, not the UI's, and the alternative desynchronises the two.
- The tab lock row now agrees with its own checkmark.
- The workspace has a second resizable column. Its first mode is an outline; the next mode is a
  variant, an arm and a body — no second pane, no second width, no second persistence path.
- **Not done, and recorded as such:** the outline pane has no wheel-zoom or keyboard navigation, no
  drag-to-reorder, and no "current heading" sticky pinning. The pane's list scrolls with the wheel and
  the thumb; nothing else in Obsidian's outline is implemented.
