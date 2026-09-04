use inkvault_core::{DocumentId, Revision};
use std::sync::Arc;

pub const MAX_MINIMAP_ROWS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimapSegmentKind {
    Text,
    Heading,
    List,
    Code,
    Accent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinimapSegment {
    pub start_column: u16,
    pub end_column: u16,
    pub kind: MinimapSegmentKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimapRow {
    pub source_line_start: u32,
    pub source_line_end: u32,
    pub segments: Arc<[MinimapSegment]>,
}

#[derive(Clone, Debug)]
pub struct MinimapSnapshot {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source_line_count: u32,
    pub max_columns: u16,
    pub sampled_rows: Arc<[MinimapRow]>,
}
