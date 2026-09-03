pub mod lock;
pub mod metadata;
pub mod model;
pub mod operations;
pub mod reconcile;
pub mod scan;
pub mod watcher;

pub use lock::{VaultInstanceLock, cache_dir_for_vault, vault_key};
pub use metadata::{VaultMetadata, ensure_metadata};
pub use model::{
    ImageKind, UnsupportedEntry, VaultDelta, VaultNode, VaultNodeFlags, VaultNodeKind,
    VaultTreeSnapshot,
};
pub use operations::{create_folder, create_note, move_to, move_to_trash, rename};
pub use reconcile::full_reconcile;
pub use scan::scan_vault;
pub use watcher::{VaultWatcher, WatcherHint};
