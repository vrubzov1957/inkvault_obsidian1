use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    display_map::{
        DisplayMap, build_display_map_with_source_mode, build_plain_display_map,
        build_reading_display_map, inline_reveal_spans_at,
    },
    external_workspace::DocumentLanguage,
    markdown::{OutlineHeading, outline_headings},
};
use std::{collections::HashMap, ops::Range, sync::Arc, time::Instant};

#[derive(Clone)]
struct SourceSnapshotCache {
    document_id: DocumentId,
    revision: Revision,
    source: Arc<str>,
}

#[derive(Clone)]
struct DocumentStatsCache {
    document_id: DocumentId,
    revision: Revision,
    /// The language the label was built in. Part of the key, not decoration: the label is a
    /// translated sentence, so a cached one survives a language switch and shows the reader the
    /// previous language until the document is edited — which reads as "the switch did not work".
    language: inkvault_core::session::Language,
    label: String,
}

#[derive(Clone)]
struct OutlineCache {
    document_id: DocumentId,
    revision: Revision,
    headings: Arc<[OutlineHeading]>,
}

#[derive(Clone)]
struct ProjectionCache {
    document_id: DocumentId,
    revision: Revision,
    reveal_line: usize,
    reading_mode: bool,
    show_source: bool,
    language: DocumentLanguage,
    reveal_spans: Vec<Range<SourceOffset>>,
    map: Arc<DisplayMap>,
}

/// Where the viewport's top edge sat when an edit landed, named by the **content** under it.
///
/// The reader's place in a note is a place in the *text*, not a row number: inserting a paragraph
/// above the viewport renumbers every row below it, so a viewport restored by row index ends up over
/// different text than the reader was reading. A source line is stable across an insertion that does
/// not touch it, which is what makes it the right name for this. (This is the scroll anchor every
/// editor implements; it is one field here rather than a subsystem because this editor's geometry is
/// per-frame and there is nothing to retain.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditScrollAnchor {
    pub document_id: DocumentId,
    /// The revision the edit *produced*. The anchor is consumed by the first frame that renders this
    /// revision; an anchor left over from a superseded edit is dropped rather than applied late.
    pub revision: Revision,
    /// The source line the top row of the viewport started on, in the projection that was on screen
    /// when the edit landed.
    pub top_source_line: usize,
    /// How far into that row the viewport's top edge sat, in logical pixels.
    pub offset_in_item: f32,
}

#[derive(Default)]
pub struct EditorViewState {
    pub reveal_line: usize,
    pub dirty_since: HashMap<DocumentId, Instant>,
    pub save_in_flight: HashMap<DocumentId, u64>,
    pub pending_scroll_line: Option<usize>,
    /// Physical source-line anchor used when switching between editing and Reading mode, where
    /// several source lines can collapse into one visual paragraph block.
    pub pending_scroll_source_line: Option<usize>,
    /// How far into the anchored block the viewport's top edge sat, in logical pixels.
    ///
    /// Carried beside [`Self::pending_scroll_source_line`] because a source line names a whole
    /// block, and a block that wraps is several painted rows tall: without this the restore lands at
    /// the block's own top, a little above the reader's place (iteration 98, item 1). It is cleared
    /// by every other scroll request, so a stale offset can never move a scroll it does not belong
    /// to.
    pub pending_scroll_offset_px: Option<f32>,
    /// The content the viewport's top edge was over when the last edit landed.
    ///
    /// Armed by `platform_edit_applied` from the projection that is still on screen, and consumed by
    /// the next frame that lays the *new* revision out. It is what keeps an edit from moving the
    /// view: the reader's place is re-resolved against the new map instead of being carried across as
    /// a row index, which the edit has renumbered.
    pub pending_edit_scroll_anchor: Option<EditScrollAnchor>,
    /// Source byte that belongs in the *middle* of the viewport rather than against its top
    /// edge, and only when it is off screen at all.
    ///
    /// A find hit is a place to read, so the reader needs the note above and below it; a Reading
    /// mode switch or a link jump is a place to arrive at, and the top edge is the honest answer
    /// there. It is a field of its own rather than a flag on `pending_scroll_source_line` so that no
    /// other caller can inherit "centred" by setting the shared one, and so that a frame can never
    /// carry two scrolls.
    ///
    /// It is a **byte**, not a line, because a line is not a row: a soft-wrapped line is several
    /// visual rows and the hit is on exactly one of them, so only the byte says which row the
    /// viewport has to end up centred on. The line the block is looked up by is derived from it.
    pub pending_centred_scroll_offset: Option<usize>,
    /// Whether a centred reveal has already spent its one extra frame.
    ///
    /// A hit in a block no frame has laid out has no row to measure on the arrival frame. The
    /// tween's last frame puts that block at the viewport top (which already shows the hit) and
    /// arms one more centred request; the frame after the layout centres the row exactly. This flag
    /// bounds the refinement: if the block still has no rows after that frame — a collapsed
    /// construct, or a window that never painted — the request stops instead of re-arming forever.
    pub centred_scroll_refined: bool,
    /// Source-line caret reveal deferred until the post-edit DisplayMap/ListState is rebuilt.
    /// Enter can create a new tail row that the pre-edit virtual list does not know yet.
    pub pending_caret_reveal_source_line: Option<usize>,
    pub pending_caret_reveal_document: Option<DocumentId>,
    pub pending_caret_reveal_revision: Option<Revision>,
    pub pending_caret_reveal_cursor: Option<SourceOffset>,
    /// Whether the deferred reveal was armed by keyboard navigation rather than an edit
    /// (iteration 116, correction).
    ///
    /// The two have different landing rules: an edit keeps a two-row margin under the caret it is
    /// about to extend, while an arrow press lands on the edge so the next press crosses it. The
    /// deferred pass has to ask the question the request came from, or the follow-up frame undoes
    /// what the key press just did and the reader sees one press jump a block and the next one
    /// nudge a line.
    pub pending_caret_reveal_navigation: bool,
    /// When the deferred caret reveal stops asking for frames.
    ///
    /// A **deadline**, not a frame count (iteration 90, item 4). The block created by the edit is
    /// unmeasured on the frame the edit lands, so the reveal needs a second frame to place the caret
    /// exactly; a budget counted in frames therefore expires in wall-clock time that has nothing to
    /// do with the event it is waiting for. Eight frames at 60 Hz is 133 ms, which a slow frame, an
    /// occlusion, or a stalled prepaint can consume without the caret ever being answered for --
    /// and the old machine then *cancelled* the request, so the viewport was corrected only when a
    /// later keystroke re-armed it. That is the reader's report: the caret leaves the screen and the
    /// view follows several line breaks later, not on the keystroke that crossed the edge.
    ///
    /// A deadline is a statement about the reader's patience ("the view must be right within a
    /// moment of the keystroke"), and it leaves enough frames for the layout to arrive however long
    /// the frames themselves are. `caret_reveal_keeps_running` is the rule, so the reason a request
    /// survives is the answer it got, not a counter.
    pub pending_caret_reveal_until: Option<Instant>,
    pub top_visible_line: usize,
    pub scrolled_from_top: bool,
    /// The block the pointer is over, when it is over something a click would open.
    ///
    /// The editor's text is painted, not built out of divs, but each **block** is a div with its own
    /// cursor — and in gpui the innermost hovered element's cursor wins, so the decision has to reach
    /// the row rather than the surface above it (iteration 98, item 2). The pointer answers the
    /// question once per move, from the block under it, and only a **change** repaints.
    pub pointer_over_link_block: Option<usize>,
    source_snapshot: Option<SourceSnapshotCache>,
    document_stats: Option<DocumentStatsCache>,
    outline: Option<OutlineCache>,
    projection: Option<ProjectionCache>,
}

impl EditorViewState {
    /// Return one immutable source snapshot per document revision.
    ///
    /// GPUI's virtual `ListState` notifies its owning view while scrolling. `WorkspaceWindow`
    /// therefore renders repeatedly during a scroll gesture. Converting xi-rope to `String` on
    /// every one of those renders made scroll cost scale with the *whole document* even though the
    /// display map and list rows were already virtualized. Keep the snapshot revision-addressed so
    /// scroll-only frames clone an `Arc`, while edits naturally miss after the revision advances.
    pub fn source_snapshot<F>(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        load: F,
    ) -> Arc<str>
    where
        F: FnOnce() -> String,
    {
        if let Some(cache) = &self.source_snapshot
            && cache.document_id == document_id
            && cache.revision == revision
        {
            return cache.source.clone();
        }

        let source = Arc::<str>::from(load());
        self.source_snapshot = Some(SourceSnapshotCache {
            document_id,
            revision,
            source: source.clone(),
        });
        source
    }

    /// Cache the status-bar word/character scan by source revision. This used to rescan the entire
    /// note on every scroll-driven root render, which was particularly costly on large notes.
    pub fn document_stats_label(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
    ) -> String {
        if let Some(cache) = &self.document_stats
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.language == crate::i18n::language()
        {
            return cache.label.clone();
        }

        // Iteration 95, item 4: the label is a sentence, so it is translated. The counts are numbers
        // and travel as slots — a translator must not be able to reorder them into the wrong half of
        // the sentence without also seeing that they are slots.
        //
        // The character count walks bytes rather than `chars()` (iteration 105). This runs once per
        // revision, i.e. once per keystroke, over the whole note: a UTF-8 code point is exactly one
        // byte that is not a continuation byte, so the same number comes out of a loop the compiler
        // can vectorise.
        let characters = source
            .as_bytes()
            .iter()
            .filter(|byte| (**byte & 0xC0) != 0x80)
            .count();
        let label = crate::i18n::tr_args(
            "Words: {words}   Characters: {characters}",
            &[
                ("words", &source.split_whitespace().count().to_string()),
                ("characters", &characters.to_string()),
            ],
        );
        self.document_stats = Some(DocumentStatsCache {
            document_id,
            revision,
            language: crate::i18n::language(),
            label: label.clone(),
        });
        label
    }

    /// Cache the heading outline by source revision.
    ///
    /// The right pane rebuilds on every frame it is visible, and the outline is a full line scan of
    /// the note. Revision-addressing it means scroll- and caret-only frames clone an `Arc` instead of
    /// rescanning, while any edit naturally misses. Deliberately the same shape as
    /// [`Self::document_stats_label`]: the pane reads both in the same frame, and two caches with
    /// different invalidation rules would be a bug waiting to happen.
    pub fn outline_snapshot(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
    ) -> Arc<[OutlineHeading]> {
        if let Some(cache) = &self.outline
            && cache.document_id == document_id
            && cache.revision == revision
        {
            return cache.headings.clone();
        }

        let headings = Arc::<[OutlineHeading]>::from(outline_headings(source));
        self.outline = Some(OutlineCache {
            document_id,
            revision,
            headings: headings.clone(),
        });
        headings
    }

    #[allow(clippy::too_many_arguments)]
    pub fn projection_for_language(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
        reveal_line: usize,
        reveal_cursor: Option<SourceOffset>,
        reading_mode: bool,
        show_source: bool,
        language: &DocumentLanguage,
    ) -> Arc<DisplayMap> {
        // The precise-inline reveal model must not turn normal caret motion into an O(document)
        // reprojection. Cache by the *set of syntax ranges* containing the caret, not by its raw
        // byte offset. When source markers are globally visible, caret position is presentation-
        // irrelevant, so canonicalize it away and reuse one projection for the whole revision.
        let markdown = language.is_markdown();
        // Plain/code documents never hide Markdown markers, so caret/reveal location cannot alter
        // their projection. Canonicalize those cache coordinates just like Markdown Show Source
        // mode; otherwise moving a caret between source lines would rebuild the entire plain map.
        let projection_is_source_exact = !markdown || show_source;
        let effective_reveal_line = if projection_is_source_exact {
            usize::MAX
        } else {
            reveal_line
        };
        let effective_reveal_cursor = if projection_is_source_exact {
            None
        } else {
            reveal_cursor
        };
        let reveal_spans = if markdown {
            effective_reveal_cursor
                .map(|cursor| inline_reveal_spans_at(source, effective_reveal_line, cursor))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        if let Some(cache) = &self.projection
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.reveal_line == effective_reveal_line
            && cache.reading_mode == reading_mode
            && cache.show_source == show_source
            && cache.language == *language
            && cache.reveal_spans == reveal_spans
        {
            return cache.map.clone();
        }

        let map = if !markdown {
            Arc::new(build_plain_display_map(source, revision))
        } else if reading_mode {
            Arc::new(build_reading_display_map(source, revision))
        } else {
            Arc::new(build_display_map_with_source_mode(
                source,
                revision,
                effective_reveal_line,
                effective_reveal_cursor,
                show_source,
            ))
        };
        self.projection = Some(ProjectionCache {
            document_id,
            revision,
            reveal_line: effective_reveal_line,
            reading_mode,
            show_source,
            language: language.clone(),
            reveal_spans,
            map: map.clone(),
        });
        map
    }

    #[must_use]
    pub fn current_source_snapshot(
        &self,
        document_id: DocumentId,
        revision: Revision,
    ) -> Option<Arc<str>> {
        self.source_snapshot
            .as_ref()
            .filter(|cache| cache.document_id == document_id && cache.revision == revision)
            .map(|cache| cache.source.clone())
    }

    #[must_use]
    pub fn current_projection_snapshot(
        &self,
        document_id: DocumentId,
        revision: Revision,
    ) -> Option<Arc<DisplayMap>> {
        self.projection
            .as_ref()
            .filter(|cache| cache.document_id == document_id && cache.revision == revision)
            .map(|cache| cache.map.clone())
    }

    #[must_use]
    pub fn current_projection(&self) -> Option<&DisplayMap> {
        self.projection.as_ref().map(|cache| cache.map.as_ref())
    }

    /// Whether `map` is still the projection cached for the active revision. Painted row geometry
    /// carries its owning map, so this distinguishes current shaped layouts from ones captured
    /// before an edit re-projected the document.
    #[must_use]
    pub fn is_current_projection(&self, map: &Arc<DisplayMap>) -> bool {
        self.projection
            .as_ref()
            .is_some_and(|cache| Arc::ptr_eq(&cache.map, map))
    }

    #[must_use]
    pub fn source_line_for_block_index(&self, block_index: usize) -> usize {
        self.current_projection()
            .and_then(|map| map.blocks.get(block_index))
            .map_or(block_index, |block| block.line_index)
    }

    pub fn invalidate_projection(&mut self) {
        self.projection = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn source_snapshot_is_loaded_once_per_revision() {
        let mut state = EditorViewState::default();
        let loads = Cell::new(0usize);

        let first = state.source_snapshot(DocumentId(1), Revision(2), || {
            loads.set(loads.get() + 1);
            "alpha".to_owned()
        });
        let second = state.source_snapshot(DocumentId(1), Revision(2), || {
            loads.set(loads.get() + 1);
            "must not load".to_owned()
        });
        assert_eq!(loads.get(), 1);
        assert!(Arc::ptr_eq(&first, &second));

        let third = state.source_snapshot(DocumentId(1), Revision(3), || {
            loads.set(loads.get() + 1);
            "beta".to_owned()
        });
        assert_eq!(loads.get(), 2);
        assert_eq!(&*third, "beta");
    }

    #[test]
    fn document_stats_are_revision_addressed() {
        let mut state = EditorViewState::default();
        let first = state.document_stats_label(DocumentId(4), Revision(5), "one two");
        let cached = state.document_stats_label(DocumentId(4), Revision(5), "ignored");
        let refreshed = state.document_stats_label(DocumentId(4), Revision(6), "one two three");

        // Asserted against the message id rather than against "Words: 2   Characters: 7": the label
        // is translated now, and the tests in this binary run in threads — the one test that flips
        // the process-wide language would make a literal English assertion flake. What this test is
        // for is the *arithmetic* and the cache, and both are still pinned: the expected string is
        // built from the same two counts, so a wrong count or a stale cache still fails.
        let expected = |words: usize, characters: usize| {
            crate::i18n::tr_args(
                "Words: {words}   Characters: {characters}",
                &[
                    ("words", &words.to_string()),
                    ("characters", &characters.to_string()),
                ],
            )
        };
        assert_eq!(first, expected(2, 7));
        assert_eq!(cached, first);
        assert_eq!(refreshed, expected(3, 13));
    }

    #[test]
    fn outline_snapshot_is_revision_and_document_addressed() {
        let mut state = EditorViewState::default();
        let source = "# One\ntext\n## Two\n";
        let first = state.outline_snapshot(DocumentId(1), Revision(1), source);
        let cached = state.outline_snapshot(DocumentId(1), Revision(1), "### ignored\n");
        assert_eq!(first.len(), 2);
        assert!(Arc::ptr_eq(&first, &cached));
        assert_eq!(cached[1].text, "Two");

        // An edit advances the revision and the outline must follow it.
        let refreshed = state.outline_snapshot(DocumentId(1), Revision(2), "# Only\n");
        assert_eq!(refreshed.len(), 1);
        assert!(!Arc::ptr_eq(&first, &refreshed));

        // So must switching documents at the same revision number.
        let other = state.outline_snapshot(DocumentId(2), Revision(2), "## A\n## B\n");
        assert_eq!(other.len(), 2);
        assert!(!Arc::ptr_eq(&refreshed, &other));
    }

    #[test]
    fn current_snapshots_are_revision_and_document_addressed() {
        let mut state = EditorViewState::default();
        let source = state.source_snapshot(DocumentId(9), Revision(3), || "alpha\nbeta".into());
        let map = state.projection_for_language(
            DocumentId(9),
            Revision(3),
            &source,
            usize::MAX,
            None,
            false,
            false,
            &DocumentLanguage::Markdown,
        );

        let current_source = state
            .current_source_snapshot(DocumentId(9), Revision(3))
            .expect("matching source snapshot");
        let current_map = state
            .current_projection_snapshot(DocumentId(9), Revision(3))
            .expect("matching projection snapshot");
        assert!(Arc::ptr_eq(&source, &current_source));
        assert!(Arc::ptr_eq(&map, &current_map));
        assert!(
            state
                .current_source_snapshot(DocumentId(9), Revision(4))
                .is_none()
        );
        assert!(
            state
                .current_projection_snapshot(DocumentId(10), Revision(3))
                .is_none()
        );
    }

    #[test]
    fn projection_cache_distinguishes_show_source_mode() {
        let mut state = EditorViewState::default();
        let source = "# Heading with *emphasis*";
        let live = state.projection_for_language(
            DocumentId(8),
            Revision(1),
            source,
            usize::MAX,
            None,
            false,
            false,
            &DocumentLanguage::Markdown,
        );
        assert_eq!(live.blocks[0].visible_text(), "Heading with emphasis");

        let source_visible = state.projection_for_language(
            DocumentId(8),
            Revision(1),
            source,
            usize::MAX,
            None,
            false,
            true,
            &DocumentLanguage::Markdown,
        );
        assert_eq!(source_visible.blocks[0].visible_text(), source);
        assert!(!Arc::ptr_eq(&live, &source_visible));
    }

    #[test]
    fn show_source_projection_reuses_cache_across_caret_motion() {
        let mut state = EditorViewState::default();
        let source = "# Heading with *emphasis*";
        let first = state.projection_for_language(
            DocumentId(11),
            Revision(1),
            source,
            0,
            Some(SourceOffset(2)),
            false,
            true,
            &DocumentLanguage::Markdown,
        );
        let moved = state.projection_for_language(
            DocumentId(11),
            Revision(1),
            source,
            9,
            Some(SourceOffset(source.len())),
            false,
            true,
            &DocumentLanguage::Markdown,
        );

        assert!(Arc::ptr_eq(&first, &moved));
        assert_eq!(moved.blocks[0].visible_text(), source);
    }

    #[test]
    fn non_markdown_language_keeps_markdown_markers_literal() {
        let mut state = EditorViewState::default();
        let source = "# not a heading\nlet n = 42;";
        let language = DocumentLanguage::Code("rust".into());
        let map = state.projection_for_language(
            DocumentId(12),
            Revision(1),
            source,
            0,
            Some(SourceOffset(2)),
            false,
            false,
            &language,
        );

        assert_eq!(map.blocks.len(), 2);
        assert_eq!(map.blocks[0].visible_text(), "# not a heading");
        assert_eq!(map.blocks[1].visible_text(), "let n = 42;");
    }

    #[test]
    fn source_exact_language_projection_ignores_caret_line_for_cache_identity() {
        let mut state = EditorViewState::default();
        let source = "first\nsecond";
        let language = DocumentLanguage::PlainText;
        let first = state.projection_for_language(
            DocumentId(13),
            Revision(1),
            source,
            0,
            Some(SourceOffset(1)),
            false,
            false,
            &language,
        );
        let second = state.projection_for_language(
            DocumentId(13),
            Revision(1),
            source,
            1,
            Some(SourceOffset(8)),
            false,
            false,
            &language,
        );
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn projection_cache_distinguishes_reading_mode() {
        let mut state = EditorViewState::default();
        let source = "alpha\nbeta";
        let editing = state.projection_for_language(
            DocumentId(7),
            Revision(1),
            source,
            usize::MAX,
            None,
            false,
            false,
            &DocumentLanguage::Markdown,
        );
        assert_eq!(editing.blocks.len(), 2);

        let reading = state.projection_for_language(
            DocumentId(7),
            Revision(1),
            source,
            usize::MAX,
            None,
            true,
            false,
            &DocumentLanguage::Markdown,
        );
        assert_eq!(reading.blocks.len(), 1);
        assert_eq!(reading.blocks[0].visible_text(), "alpha beta");
    }
}
