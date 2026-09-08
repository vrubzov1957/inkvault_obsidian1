use super::types::{FileRef, SourceVersion};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadingSnapshot {
    pub level: u8,
    pub text: String,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkSnapshot {
    pub target: String,
    pub display: Option<String>,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskSnapshot {
    pub checked: bool,
    pub text: String,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetadataSnapshot {
    pub file: FileRef,
    pub source_version: SourceVersion,
    pub metadata_generation: u64,
    pub frontmatter: Option<serde_json::Value>,
    pub tags: Vec<String>,
    pub headings: Vec<HeadingSnapshot>,
    pub links: Vec<LinkSnapshot>,
    pub tasks: Vec<TaskSnapshot>,
}

impl MetadataSnapshot {
    /// Every source range is meaningful only against this exact source version. Consumers must
    /// carry it back into guarded document/file mutation instead of treating ranges as durable.
    #[must_use]
    pub fn range_source_version(&self) -> &SourceVersion {
        &self.source_version
    }
}
