//! Host-independent value types for the preview Automation API.
//!
//! The installed-plugin gate still accepts only `document-transform@0.1.0`; these definitions let
//! native ports and conformance fixtures target the finite P2A contract without depending on GPUI,
//! core ids, SQLite handles or mutable host objects.

pub const AUTOMATION_PREVIEW_API_VERSION: &str = "inkvault:automation@0.1.0-preview";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileRef(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentRef(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceVersion {
    OpenDocument {
        document: DocumentRef,
        revision: u64,
    },
    ClosedFile {
        fingerprint: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub start_byte: u64,
    pub end_byte: u64,
    pub replacement: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandContext {
    #[default]
    Global,
    Document,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandPredicate {
    ActiveDocument,
    SelectionNonempty,
    WritableDocument,
    MarkdownFile,
    CapabilityAvailable(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DynamicCommand {
    pub stable_local_id: String,
    pub title: String,
    pub context: CommandContext,
    pub predicates: Vec<CommandPredicate>,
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
