use inkvault_core::DocumentId;
use std::{collections::{HashMap, HashSet}, time::Instant};

#[derive(Default)]
pub struct EditorViewState {
    pub reveal_line: usize,
    pub dirty_since: HashMap<DocumentId, Instant>,
    pub save_in_flight: HashMap<DocumentId, u64>,
    pub pending_close: HashSet<DocumentId>,
}
