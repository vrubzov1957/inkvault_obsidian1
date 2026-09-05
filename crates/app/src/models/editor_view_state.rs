use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    display_map::{DisplayMap, build_display_map_with_cursor, inline_reveal_spans_at},
};
use std::{collections::HashMap, ops::Range, sync::Arc, time::Instant};

#[derive(Clone)]
struct ProjectionCache {
    document_id: DocumentId,
    revision: Revision,
    reveal_line: usize,
    reveal_spans: Vec<Range<SourceOffset>>,
    map: Arc<DisplayMap>,
}

#[derive(Default)]
pub struct EditorViewState {
    pub reveal_line: usize,
    pub dirty_since: HashMap<DocumentId, Instant>,
    pub save_in_flight: HashMap<DocumentId, u64>,
    pub pending_scroll_line: Option<usize>,
    pub top_visible_line: usize,
    pub scrolled_from_top: bool,
    projection: Option<ProjectionCache>,
}

impl EditorViewState {
    pub fn projection_with_reveal(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
        reveal_line: usize,
        reveal_cursor: Option<SourceOffset>,
    ) -> Arc<DisplayMap> {
        // The precise-inline reveal model must not turn normal caret motion into an O(document)
        // reprojection. Cache by the *set of syntax ranges* containing the caret, not by its raw
        // byte offset. Moving inside plain text or within one link/image reuses the same map.
        let reveal_spans = reveal_cursor
            .map(|cursor| inline_reveal_spans_at(source, reveal_line, cursor))
            .unwrap_or_default();
        if let Some(cache) = &self.projection
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.reveal_line == reveal_line
            && cache.reveal_spans == reveal_spans
        {
            return cache.map.clone();
        }

        let map = Arc::new(build_display_map_with_cursor(
            source,
            revision,
            reveal_line,
            reveal_cursor,
        ));
        self.projection = Some(ProjectionCache {
            document_id,
            revision,
            reveal_line,
            reveal_spans,
            map: map.clone(),
        });
        map
    }

    pub fn invalidate_projection(&mut self) {
        self.projection = None;
    }
}
