use super::super::model::ImageKind;
use crate::{VaultRelativePath, save::ContentFingerprint, vault::VaultTreeSnapshot};
use std::{path::PathBuf, sync::Arc, time::SystemTime};
use thiserror::Error;

/// Storage implementation selected for a vault. This is independent of the vault's UI identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultStorageKind {
    PlainFolder,
    CryptomatorV8,
}

/// Optimistic concurrency token over the exact bytes owned by a storage backend.
///
/// Plain files use their existing raw-byte fingerprint. Cryptomator entries use the fingerprint
/// of the ciphertext object selected by the crypto implementation (including `.c9s` indirection).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageVersion {
    Plain(ContentFingerprint),
    CryptomatorCiphertext { blake3: [u8; 32], len: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageEntryKind {
    Directory,
    Markdown,
    Image(ImageKind),
    OpaqueRegularFile,
    Symlink,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageLocation {
    PlainNative(PathBuf),
    VaultRelative(VaultRelativePath),
    External(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedReason {
    Symlink,
    NonUtf8Path,
    UnsupportedFileType,
    PathCollision,
    Oversized,
    InvalidPath,
    WindowsReservedName,
}

#[derive(Clone, Debug)]
pub struct LoadedObject {
    pub bytes: Arc<[u8]>,
    pub version: StorageVersion,
    pub kind: StorageEntryKind,
    /// When the backend last wrote this object, as the backend itself reports it.
    ///
    /// This is the *stored* object's timestamp, not the decrypted content's: for an encrypted vault it
    /// is the ciphertext entry's mtime. It exists so that a reader can record what a scan would report
    /// for the same path, which is what keeps the search index and the health audit comparing the same
    /// two numbers (ADR-0234). `None` means the backend could not stat it, which is also what a scan
    /// reports for such an entry.
    pub modified: Option<SystemTime>,
    /// Length of the stored object in bytes. Equal to `bytes.len()` for a plain vault; the ciphertext
    /// length for an encrypted one, because that is what `VaultNode::size` carries.
    pub stored_len: u64,
}

#[derive(Clone, Debug)]
pub struct StorageEntry {
    pub relative_path: VaultRelativePath,
    pub kind: StorageEntryKind,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub version: Option<StorageVersion>,
    pub visibility: EntryVisibility,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryVisibility {
    Visible,
    PreservedButHidden,
    InkVaultInternal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageCapabilities {
    pub can_open_external: bool,
    pub can_reveal_path: bool,
    pub supports_git: bool,
    pub supports_external_workspace: bool,
    pub supports_symlinks: bool,
    pub supports_live_multiwriter: bool,
    pub supports_app_trash: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageIoKind {
    PermissionDenied,
    NotFound,
    AlreadyExists,
    DiskFull,
    ReadOnly,
    Interrupted,
    Other,
}

/// Safe, user-presentable error categories. Do not store upstream error strings or paths here.
#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum StorageError {
    #[error("storage I/O failed ({kind:?})")]
    Io { kind: StorageIoKind },
    #[error("vault is already open in another InkVault window")]
    LockBusy,
    #[error("unsupported or unknown vault format")]
    UnsupportedFormat,
    #[error("unsupported password derivation parameters")]
    UnsupportedKdfParameters,
    #[error(
        "could not unlock this vault; the password may be incorrect or the vault may be damaged"
    )]
    AuthenticationFailed,
    #[error("encrypted container is corrupt or incomplete")]
    CorruptContainer,
    #[error("an encrypted object is corrupt or incomplete")]
    CorruptObject,
    #[error("invalid logical path")]
    InvalidPath,
    #[error("new vault passwords must contain at least 20 Unicode code points")]
    PassphraseTooShort,
    #[error("passwords do not match")]
    PassphraseMismatch,
    #[error("entry is missing")]
    Missing,
    #[error("an entry with that name already exists")]
    Collision,
    #[error("this entry type is not supported by the storage backend")]
    UnsupportedEntry,
    #[error("entry exceeds the 64 MiB v1 object limit")]
    ResourceLimit,
    #[error("storage is read-only")]
    ReadOnly,
    #[error("storage durability could not be confirmed")]
    SyncIncomplete,
    #[error("the vault requires recovery before it can be modified")]
    RecoveryRequired,
    #[error("encrypted search cache is unavailable")]
    EncryptedCacheUnavailable,
    #[error("storage worker is unavailable")]
    WorkerUnavailable,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum StorageSaveError {
    #[error("the stored version changed before the save")]
    Conflict { observed: Option<StorageVersion> },
    #[error("entry is missing")]
    Missing,
    #[error("storage save failed: {0}")]
    Failed(StorageError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TrashId(pub [u8; 16]);

#[derive(Clone, Debug, Default)]
pub struct ExportReport {
    pub files: u64,
    pub directories: u64,
    pub bytes: u64,
    pub verified: bool,
    pub issues: Vec<ExportIssue>,
}

#[derive(Clone, Debug)]
pub struct ExportIssue {
    pub location: StorageLocation,
    pub reason: UnsupportedReason,
}

/// Hard limit for the current whole-object crypto API. Check before reading/decrypting or allocating.
pub const MAX_OBJECT_BYTES: u64 = 64 * 1024 * 1024;

impl StorageIoKind {
    pub(crate) fn from_io(error: &std::io::Error) -> Self {
        use std::io::ErrorKind;
        match error.kind() {
            ErrorKind::PermissionDenied => Self::PermissionDenied,
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::AlreadyExists => Self::AlreadyExists,
            ErrorKind::WriteZero | ErrorKind::StorageFull => Self::DiskFull,
            ErrorKind::ReadOnlyFilesystem => Self::ReadOnly,
            ErrorKind::Interrupted => Self::Interrupted,
            _ => Self::Other,
        }
    }
}

impl From<ContentFingerprint> for StorageVersion {
    fn from(value: ContentFingerprint) -> Self {
        Self::Plain(value)
    }
}

impl StorageEntryKind {
    pub(crate) fn from_relative_path(path: &VaultRelativePath) -> Self {
        let extension = path.0.extension().unwrap_or_default().to_ascii_lowercase();
        match extension.as_str() {
            "md" => Self::Markdown,
            "png" => Self::Image(ImageKind::Png),
            "jpg" | "jpeg" => Self::Image(ImageKind::Jpeg),
            "webp" => Self::Image(ImageKind::Webp),
            "gif" => Self::Image(ImageKind::Gif),
            "svg" => Self::Image(ImageKind::Svg),
            _ => Self::OpaqueRegularFile,
        }
    }

    pub(crate) fn from_tree_kind(kind: &super::super::model::VaultNodeKind) -> Self {
        match kind {
            super::super::model::VaultNodeKind::Folder => Self::Directory,
            super::super::model::VaultNodeKind::Markdown => Self::Markdown,
            super::super::model::VaultNodeKind::Image(kind) => Self::Image(*kind),
        }
    }
}

impl From<&VaultTreeSnapshot> for Vec<StorageEntry> {
    fn from(tree: &VaultTreeSnapshot) -> Self {
        tree.nodes
            .iter()
            .map(|node| StorageEntry {
                relative_path: node.relative_path.clone(),
                kind: StorageEntryKind::from_tree_kind(&node.kind),
                size: node.size,
                modified: node.modified,
                version: None,
                visibility: EntryVisibility::Visible,
            })
            .collect()
    }
}
