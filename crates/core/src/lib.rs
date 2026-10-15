pub mod display_map;
pub mod document;
pub mod errors;
pub mod external_workspace;
pub mod ids;
pub mod links;
pub mod markdown;
pub mod paths;
pub mod quick_open;
pub mod save;
pub mod session;
pub mod shell;
pub mod speech;
pub mod spelling;
pub mod vault;

pub use errors::{CoreError, CoreResult};
pub use ids::{
    DocumentId, FileId, QueryGeneration, Revision, SourceOffset, TextPoint, Utf16Offset, VaultId,
};

pub use paths::{TrackedFile, VaultRelativePath, VaultRoot};
