pub mod decorations;
pub mod lock;
pub mod metadata;
pub mod model;
pub mod operations;
pub mod reconcile;
pub mod scan;
pub mod storage;
pub mod watcher;

pub use decorations::{
    TreeLabelColor, VaultDecorations, decorations_dir_for_vault, load_vault_decorations,
    save_vault_decorations,
};
pub use lock::{
    VaultCacheCleanup, VaultInstanceLock, VaultOwner, cache_dir_for_vault,
    encrypted_cache_dir_for_vault, read_owner_in, remove_vault_cache, vault_key,
    vault_owner_if_busy,
};
pub use metadata::{
    NetworkImagePolicy, VaultDocumentMetadata, VaultMetadata, VaultPresentationSettings,
    ensure_metadata, save_metadata,
};
pub use model::{
    ImageKind, UnsupportedEntry, VaultDelta, VaultNode, VaultNodeFlags, VaultNodeKind,
    VaultTreeSnapshot,
};
pub use operations::{
    create_folder, create_note, move_to, move_to_trash, rename, validate_rename_stem,
};
pub use reconcile::{
    diff_vault_snapshots, full_reconcile, full_reconcile_after_rename,
    reconcile_snapshot_after_known_rename,
};
pub use scan::scan_vault;
pub use watcher::{VaultWatcher, WatcherHint};
