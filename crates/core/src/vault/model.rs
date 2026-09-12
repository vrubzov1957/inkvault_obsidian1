use crate::{FileId, VaultRelativePath};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc, time::SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageKind {
    Png,
    Jpeg,
    Webp,
    Gif,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultNodeFlags {
    None,
    ReadOnly,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultNodeKind {
    Folder,
    Markdown,
    Image(ImageKind),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VaultNode {
    pub id: FileId,
    pub parent: Option<FileId>,
    pub name: String,
    pub relative_path: VaultRelativePath,
    pub kind: VaultNodeKind,
    pub flags: VaultNodeFlags,
    pub created: Option<SystemTime>,
    pub modified: Option<SystemTime>,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct UnsupportedEntry {
    pub native_path: PathBuf,
    pub display_name: String,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct VaultTreeSnapshot {
    pub version: u64,
    pub nodes: Arc<[VaultNode]>,
    pub root_children: Arc<[FileId]>,
    pub unsupported: Arc<[UnsupportedEntry]>,
}

impl VaultTreeSnapshot {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            version: 0,
            nodes: Arc::from([]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        }
    }
    #[must_use]
    pub fn node(&self, id: FileId) -> Option<&VaultNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
    #[must_use]
    pub fn by_path(&self, path: &VaultRelativePath) -> Option<&VaultNode> {
        self.nodes.iter().find(|n| &n.relative_path == path)
    }
}

#[derive(Clone, Debug)]
pub struct FileObservation {
    pub path: VaultRelativePath,
    pub created: Option<SystemTime>,
    pub modified: Option<SystemTime>,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub enum VaultDelta {
    Created(FileObservation),
    Changed(FileObservation),
    Renamed {
        file_id: Option<FileId>,
        from: VaultRelativePath,
        to: VaultRelativePath,
    },
    Deleted {
        file_id: Option<FileId>,
        path: VaultRelativePath,
    },
    UnsupportedChanged,
}
