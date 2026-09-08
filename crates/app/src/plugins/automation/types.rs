use std::ops::Range;

/// Session-scoped plugin file handle. Guests must persist paths or their own ids, never this value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileRef(pub u64);

/// Session/document-scoped plugin document handle. Invalid after close or vault switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentRef(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceVersion {
    OpenDocument {
        document: DocumentRef,
        revision: u64,
    },
    ClosedFile {
        /// Opaque host fingerprint. The guest compares or returns it but never interprets it.
        fingerprint: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSnapshot {
    pub file: FileRef,
    pub relative_path: String,
    pub source_version: SourceVersion,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentContext {
    pub document: DocumentRef,
    pub file: FileRef,
    pub revision: u64,
    pub selection: Range<usize>,
    pub writable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutomationError {
    NotFound,
    Stale,
    InvalidArgument(String),
    Policy(String),
    Unsupported(String),
    Busy(String),
    Cancelled,
    Internal(String),
}
