use crate::{Revision, SourceOffset};
use std::ops::Range;
use thiserror::Error;

/// One UTF-8 byte-range replacement against the immutable source snapshot that produced a
/// transform proposal. The host validates plugin output into this type before any editor mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceTextEdit {
    pub range: Range<SourceOffset>,
    pub replacement: String,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum BatchEditError {
    #[error("transform is stale: expected revision {expected:?}, current revision {current:?}")]
    StaleRevision {
        expected: Revision,
        current: Revision,
    },
    #[error("invalid transform range {start}..{end} for source length {len}")]
    InvalidRange {
        start: usize,
        end: usize,
        len: usize,
    },
    #[error("transform range {start}..{end} does not fall on UTF-8 boundaries")]
    InvalidUtf8Boundary { start: usize, end: usize },
    #[error("transform edits overlap or are not sorted at byte {start}")]
    OverlapOrUnsorted { start: usize },
    #[error("editor rejected the validated batch: {0}")]
    Editor(String),
}
