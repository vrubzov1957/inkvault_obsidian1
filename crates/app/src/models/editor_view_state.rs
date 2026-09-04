use inkvault_core::{
    DocumentId, Revision,
    display_map::{DisplayMap, build_display_map},
};
use std::{collections::HashMap, sync::Arc, time::Instant};

#[derive(Clone)]
struct ProjectionCache {
    document_id: DocumentId,
    revision: Revision,
    reveal_line: usize,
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
    pub fn projection(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
    ) -> Arc<DisplayMap> {
        self.projection_with_reveal(document_id, revision, source, self.reveal_line)
    }

    pub fn projection_with_reveal(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
        reveal_line: usize,
    ) -> Arc<DisplayMap> {
        if let Some(cache) = &self.projection
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.reveal_line == reveal_line
        {
            return cache.map.clone();
        }

        let map = Arc::new(build_display_map(source, revision, reveal_line));
        self.projection = Some(ProjectionCache {
            document_id,
            revision,
            reveal_line,
            map: map.clone(),
        });
        map
    }

    pub fn invalidate_projection(&mut self) {
        self.projection = None;
    }
}
