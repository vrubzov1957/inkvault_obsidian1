use crate::{
    FileId, VaultRelativePath,
    vault::storage::{StorageLocation, UnsupportedReason},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc, time::SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageKind {
    Png,
    Jpeg,
    Webp,
    Gif,
    /// A vector picture. It is listed and opened like a raster; the decoder rasterises it on the
    /// image worker at its own size (iteration 116, item 6).
    Svg,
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
    /// A native path for a plain-folder entry, or a logical path for an encrypted entry. A
    /// decrypted path is never represented as a native path.
    pub location: StorageLocation,
    pub display_name: String,
    pub reason: UnsupportedReason,
}

/// O(1) lookup tables over one immutable snapshot.
///
/// A large vault has tens of thousands of nodes and the window asks `node(id)` / `by_path(path)` on
/// every frame, every reconcile and every preview sweep. Linear scans turned those paths into
/// O(nodes) work per row; the maps are built once when the snapshot is assembled and cloned through
/// the same `Arc` as the node list.
#[derive(Clone, Debug, Default)]
struct VaultTreeIndex {
    by_id: HashMap<FileId, usize>,
    by_path: HashMap<VaultRelativePath, usize>,
}

impl VaultTreeIndex {
    fn build(nodes: &[VaultNode]) -> Self {
        let mut index = Self {
            by_id: HashMap::with_capacity(nodes.len()),
            by_path: HashMap::with_capacity(nodes.len()),
        };
        for (position, node) in nodes.iter().enumerate() {
            index.by_id.insert(node.id, position);
            index.by_path.insert(node.relative_path.clone(), position);
        }
        index
    }
}

#[derive(Clone, Debug)]
pub struct VaultTreeSnapshot {
    pub version: u64,
    pub nodes: Arc<[VaultNode]>,
    pub root_children: Arc<[FileId]>,
    pub unsupported: Arc<[UnsupportedEntry]>,
    index: Arc<VaultTreeIndex>,
}

impl VaultTreeSnapshot {
    /// Assemble a snapshot and its O(1) lookup tables in one pass over the nodes.
    #[must_use]
    pub fn from_parts(
        version: u64,
        nodes: impl Into<Arc<[VaultNode]>>,
        root_children: impl Into<Arc<[FileId]>>,
        unsupported: impl Into<Arc<[UnsupportedEntry]>>,
    ) -> Self {
        let nodes = nodes.into();
        let index = Arc::new(VaultTreeIndex::build(&nodes));
        Self {
            version,
            nodes,
            root_children: root_children.into(),
            unsupported: unsupported.into(),
            index,
        }
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::from_parts(0, Arc::from([]), Arc::from([]), Arc::from([]))
    }
    #[must_use]
    pub fn node(&self, id: FileId) -> Option<&VaultNode> {
        self.index
            .by_id
            .get(&id)
            .and_then(|position| self.nodes.get(*position))
    }
    #[must_use]
    pub fn by_path(&self, path: &VaultRelativePath) -> Option<&VaultNode> {
        self.index
            .by_path
            .get(path)
            .and_then(|position| self.nodes.get(*position))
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
