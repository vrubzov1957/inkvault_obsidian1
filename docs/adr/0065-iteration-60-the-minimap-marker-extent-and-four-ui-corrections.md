# ADR-0065 — Iteration 60: the minimap marker's extent is the viewport's own row count, and four UI corrections

**Status:** accepted

**Supersedes:** one rule in ADR-0039 and one rule in ADR-0042.

ADR-0039 decided that the editor's frame geometry keeps one authority per quantity, and for the extent:

> "**Extent** (`visible_units`) always comes from the stable source-line estimate. It must not change
> under a wheel gesture, and the constant-metric estimate is the only source that cannot."

The **scrollbar thumb's** extent still obeys that rule verbatim. The **minimap marker's** extent is
narrowed below: it is now the *smaller* of that stable source-unit span and the viewport's own row count,
because the source-unit map over-counts a viewport on a note whose lines wrap. The rule's invariant — the
extent must not change under a wheel gesture — is preserved: the new term is
`editor_page_metric_row_height()`, a pure function of the settings, so it cannot change mid-gesture either.

ADR-0042 decided, of the link underline:

> "it is the plain underline the misspelling overlay later replaces with its red wave — so a misspelled
> link still reads as a misspelling."

That clause is **reversed**: a link is never waved. Everything else in ADR-0042 stands.

## Context

Six field reports, all about surfaces iterations 57–59 touched. Four were unambiguous defects with an
established mechanism; one (the minimap) had a mechanism established from the source; one (a `//` link at a
wrap boundary) could not be reproduced from the source at all and is recorded as open, not fixed.

## Decision

### 1. The minimap marker's extent is a visual-row count, not a source-line count mapped into visual rows

`minimap_viewport_rows` built the marker's height from
`stable_viewport_visual_span(snapshot, total_source_units, visible_source_units, top_source_units)`, where
`visible_source_units` is `(viewport_height / estimated_row)` — **a count of unwrapped rows read as a count
of source lines**. `stable_viewport_visual_span` then maps that many source lines through the snapshot's
wrap map. A wrapped source line is several visual rows, so on a wrapped note the mapped span is *larger*
than the number of rows the editor can show: the marker was too tall, and its height changed as different
amounts of wrapping scrolled into view — the reported wrong height, and the reported "jump" at the marker's
bottom edge.

The viewport's extent is a property of the viewport alone: one row of body text is
`editor_page_metric_row_height()` px (the same settings-derived pitch `editor_scrollbar_units` uses), so
the viewport covers `viewport_height / editor_page_metric_row_height()` rows. The new
`ui::minimap::viewport_marker_visual_span(source_unit_span, visible_visual_rows)` returns
`min(...).max(1.0)`: the map can only ever *over*-count the viewport's rows, so the smaller value is the
honest extent, and on an unwrapped note the two are equal and nothing moves.

The marker's **position** (`start`, from `visual_row_for_source_units(top_source_units)`) and the
`at_real_bottom` snap are deliberately **untouched**: they are the scrollbar's own document-end claim and
ADR-0039's rule about them stands.

**Consequence, recorded because it is real:** the scrollbar thumb and the minimap marker can now disagree
about *height* on a wrapped note. ADR-0039 asserted they "cannot disagree about position or height", and
that was true while both read `frame.visible_units`. It is not true any more, and the reason is
structural: the minimap owns an immutable wrap map (`MinimapSnapshot`), and the scrollbar does not and must
not — the snapshot arrives asynchronously, so a thumb whose extent depended on it would resize when the
snapshot landed, which is exactly the flicker ADR-0039 exists to prevent. The marker is the surface the
field report names, so the marker gets the accurate extent and the thumb keeps the stable one.

### 2. A link is never the misspelling overlay's subject

`decorations.misspellings` are whole-document source ranges from the platform scan, which knows no
Markdown structure. A flagged word inside a link label therefore got the red wave, and the wave *replaced*
the link's own underline — the only cue that makes a link a link. The exclusion now sits where the run's
own style is known: `prepare_with_document_language` skips `TextStyleId::Link` runs exactly as it already
skipped `Code` runs.

### 3. A settings change keeps the editor's top

`apply_to_workspace` unconditionally rebuilds the editor list (`invalidate_projection`,
`editor_list_document = None`), which drops its scroll offset, but armed a scroll anchor only for a
reading-mode or zoom change. A spell-check toggle is neither, so turning system spell checking off scrolled
the reader to the start of the note. Every non-reading-mode change now re-arms the top block; the
reading-mode branch keeps its source-line anchor, because reading mode is the change that moves the wrap
points.

### 4. The Undo that follows a single find-bar replacement returns to the change site

A replacement is applied as one transaction, and `EditorAdapter::undo` restores the pre-edit **cursor** as
well as the rope — so undoing a replacement left the reader wherever the caret had happened to sit, not at
the text that came back. A single replacement now records `ReplaceUndoReveal { document_id, revision,
offset }`, and `edit_history` consumes it for the next Undo, revealing the offset through the same centred
scroll the find bar's own hit uses. The revision is part of the anchor on purpose: any intervening edit
bumps it, so an Undo that is not undoing that replacement cannot claim the site. A replace-all records
nothing — a change spread over the whole note has no one site to return to.

### 5. Read-only mode tints the top bar

The lock had no chrome signal beyond a 12 px breadcrumb glyph. The top bar's three grounds (the left
chrome, the control strip and the bar itself) are now painted through `shell::topbar_surface(token,
read_only)`, which composites a fixed translucent violet (`READ_ONLY_TOPBAR_TINT`, `#8250DF` at 16 %) over
the theme's own surface with `Rgba::blend`. It is deliberately **not** a theme role: the point of the tint
is that it is the *same* unmistakable signal in every theme, so it must not be a surface a theme can
repaint. It is gated on `AppSettings::read_only_mode` — the lock the menu toggles — not on reading mode,
which has its own rendered signal. It is a paint-only change; nothing about the layout or the state moves,
which is the promise ADR-0057 makes about the toggle.

### 6. The `//` wrap report is recorded as open

See the worklog (`docs/working/inkvault-iteration-60-worklog.md`, item 4). Every path that could place a
glyph left of the alignment column resets the wrapped row to the *layout's* left edge by construction, so
the report could not be reproduced from the source. The two candidate mechanisms — a block that does not
take the hanging-prefix split, and GPUI's wrap-boundary underline half-glyph shift in `paint_line` — are
written down with the repro each needs. No change was made: a speculative one would move every wrapped row.

## Consequences

* The minimap marker's height is now correct on wrapped notes and stable while scrolling; on unwrapped
  notes nothing changed. The thumb and the marker can differ in height on wrapped notes (see above).
* The marker's position, the scrollbar thumb, the `at_real_bottom` snap and the drift-window lock are
  untouched, so no scroll behaviour regressed.
* Turning any setting off or on leaves the reader where they were; the reading-mode anchor is unchanged.
* A flagged word inside a link keeps its underline and is not waved. A flagged word in prose is waved
  exactly as before.
* One Undo after a single replace moves the viewport; a replace-all's Undo does not, and neither does an
  Undo that follows any other edit (the revision no longer matches).
* The read-only tint costs no state and no layout; it is three `.bg()` calls through one helper.

## Verification

* `scripts/source-audit.sh` guards (new): `Iteration 60 the minimap marker extent is the viewport row
  count and not the wrapped source-unit span` (`PY60A`), `Iteration 60 a link keeps its underline and is
  never waved as a misspelling` (`PY60B`), `Iteration 60 a settings change keeps the editor top instead of
  snapping to the start` (`PY60C`), `Iteration 60 the undo after a single find-bar replacement returns to
  the change site` (`PY60D`), `Iteration 60 read-only mode tints the top bar` (`PY60E`), and the bundling
  guard.
* Unit tests: `ui::minimap::the_marker_extent_is_the_viewport_row_count_on_a_wrapped_note`,
  `ui::editor_block::a_link_keeps_its_underline_and_is_never_waved_as_a_misspelling`.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-60.json`), non-vacuous on the
  first run. `cargo deny` is not installed and was **not run**.
* No automated test can press `Cmd+Z` or render the top bar: this repo has no gpui test harness
  (`TestAppContext` appears nowhere). The guards pin the structure; the reader's rebuild confirms the
  behaviour.
