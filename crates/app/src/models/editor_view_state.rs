use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    display_map::{
        DisplayMap, build_display_map_with_cursor, build_reading_display_map,
        build_source_display_map, inline_reveal_spans_at,
    },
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
    label: String,
}

#[derive(Clone)]
struct ProjectionCache {
    document_id: DocumentId,
    revision: Revision,
    reveal_line: usize,
    reading_mode: bool,
    show_source: bool,
    reveal_spans: Vec<Range<SourceOffset>>,
    map: Arc<DisplayMap>,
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
    pub top_visible_line: usize,
    pub scrolled_from_top: bool,
    source_snapshot: Option<SourceSnapshotCache>,
    document_stats: Option<DocumentStatsCache>,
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
        {
            return cache.label.clone();
        }

        let label = format!(
            "Words: {}   Characters: {}",
            source.split_whitespace().count(),
            source.chars().count()
        );
        self.document_stats = Some(DocumentStatsCache {
            document_id,
            revision,
            label: label.clone(),
        });
        label
    }

    pub fn projection_with_reveal(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
        reveal_line: usize,
        reveal_cursor: Option<SourceOffset>,
        reading_mode: bool,
        show_source: bool,
    ) -> Arc<DisplayMap> {
        // The precise-inline reveal model must not turn normal caret motion into an O(document)
        // reprojection. Cache by the *set of syntax ranges* containing the caret, not by its raw
        // byte offset. Moving inside plain text or within one link/image reuses the same map.
        let reveal_spans = if show_source {
            Vec::new()
        } else {
            reveal_cursor
                .map(|cursor| inline_reveal_spans_at(source, reveal_line, cursor))
                .unwrap_or_default()
        };
        if let Some(cache) = &self.projection
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.reveal_line == reveal_line
            && cache.reading_mode == reading_mode
            && cache.show_source == show_source
            && cache.reveal_spans == reveal_spans
        {
            return cache.map.clone();
        }

        let map = if reading_mode {
            Arc::new(build_reading_display_map(source, revision))
        } else if show_source {
            Arc::new(build_source_display_map(source, revision))
        } else {
            Arc::new(build_display_map_with_cursor(
                source,
                revision,
                reveal_line,
                reveal_cursor,
            ))
        };
        self.projection = Some(ProjectionCache {
            document_id,
            revision,
            reveal_line,
            reading_mode,
            show_source,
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

        assert_eq!(first, "Words: 2   Characters: 7");
        assert_eq!(cached, first);
        assert_eq!(refreshed, "Words: 3   Characters: 13");
    }

    #[test]
    fn current_snapshots_are_revision_and_document_addressed() {
        let mut state = EditorViewState::default();
        let source = state.source_snapshot(DocumentId(9), Revision(3), || "alpha\nbeta".into());
        let map = state.projection_with_reveal(
            DocumentId(9),
            Revision(3),
            &source,
            usize::MAX,
            None,
            false,
            false,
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
    fn projection_cache_distinguishes_reading_mode() {
        let mut state = EditorViewState::default();
        let source = "alpha\nbeta";
        let editing = state.projection_with_reveal(
            DocumentId(7),
            Revision(1),
            source,
            usize::MAX,
            None,
            false,
            false,
        );
        assert_eq!(editing.blocks.len(), 2);

        let reading = state.projection_with_reveal(
            DocumentId(7),
            Revision(1),
            source,
            usize::MAX,
            None,
            true,
            false,
        );
        assert_eq!(reading.blocks.len(), 1);
        assert_eq!(reading.blocks[0].visible_text(), "alpha beta");
    }
}
