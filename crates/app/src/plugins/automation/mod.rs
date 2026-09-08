pub mod commands;
pub mod document;
pub mod events;
pub mod frontmatter;
pub mod handles;
pub mod metadata;
pub mod storage;
pub mod types;
pub mod ui;

pub use commands::{
    CommandContext, CommandHostState, CommandPredicate, DynamicCommandRegistry, DynamicCommandSpec,
};
pub use document::commit_edits;
pub use events::{EventOrigin, PluginEvent, PluginEventKind, PluginEventQueue};
pub use frontmatter::{FrontmatterPatchOp, apply_frontmatter_patch};
pub use handles::AutomationSessionHandles;
pub use metadata::MetadataSnapshot;
pub use storage::AutomationStorage;
pub use types::{
    AutomationError, DocumentContext, DocumentRef, FileRef, SourceVersion, TextEdit, TextSnapshot,
};
pub use ui::{ChoiceItem, UiRequest, validate_request as validate_ui_request};
