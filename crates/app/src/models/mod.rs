pub mod app_model;
pub mod editor_view_state;
mod find_state;
pub mod git_state;
pub mod search_state;
pub mod spelling_state;
pub mod vault_model;

pub use app_model::{AppModel, WorkspaceBlockTarget};
pub use editor_view_state::{EditScrollAnchor, EditorViewState};
pub use find_state::{FindEvent, FindField, FindOptions, FindRevealAnchor, FindState};
pub use git_state::{ActiveGitFileStatus, GitUiState, HistoricalPreview, PendingGitCommit};
pub use search_state::{
    PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind,
    SearchState, spotlight_results_surface_height,
};
pub use spelling_state::{
    AcceptOutcome, AcceptRefusal, DismissedWord, PendingRequest, RevertOutcome, ShownProposal,
    SpellingState, SystemPlan,
};
pub use vault_model::{TabId, VaultModel, unreferenced_tombstones};
