use inkvault_core::{
    DocumentId, Revision,
    display_map::{DisplayMap, build_display_map},
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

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
    pub pending_close: HashSet<DocumentId>,
    pub pending_scroll_line: Option<usize>,
    projection: Option<ProjectionCache>,
}

impl EditorViewState {
    pub fn projection(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source: &str,
    ) -> Arc<DisplayMap> {
        if let Some(cache) = &self.projection
            && cache.document_id == document_id
            && cache.revision == revision
            && cache.reveal_line == self.reveal_line
        {
            return cache.map.clone();
        }

        let map = Arc::new(build_display_map(source, revision, self.reveal_line));
        self.projection = Some(ProjectionCache {
            document_id,
            revision,
            reveal_line: self.reveal_line,
            map: map.clone(),
        });
        map
    }

    pub fn invalidate_projection(&mut self) {
        self.projection = None;
    }
}
