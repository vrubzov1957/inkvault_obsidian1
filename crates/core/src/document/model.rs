use super::{DecodedText, DocumentSnapshot, EditorAdapter, LineEnding};
use crate::{
    DocumentId, FileId, Revision, VaultRelativePath,
    save::{ContentFingerprint, SaveState},
    vault::storage::StorageVersion,
};
use std::path::{Path, PathBuf};

/// Storage identity belongs to the application data plane, not to the editor buffer. An encrypted
/// document deliberately has no native plaintext path.
#[derive(Clone, Debug)]
pub enum DocumentBacking {
    Plain {
        native_path: PathBuf,
        version: StorageVersion,
    },
    Encrypted {
        version: StorageVersion,
    },
}

impl DocumentBacking {
    pub fn native_path(&self) -> Option<&Path> {
        match self {
            Self::Plain { native_path, .. } => Some(native_path),
            Self::Encrypted { .. } => None,
        }
    }
    pub fn storage_version(&self) -> StorageVersion {
        match self {
            Self::Plain { version, .. } | Self::Encrypted { version } => *version,
        }
    }
    pub fn set_storage_version(&mut self, version: StorageVersion) {
        match self {
            Self::Plain {
                version: current, ..
            }
            | Self::Encrypted { version: current } => *current = version,
        }
    }
    pub fn set_native_path(&mut self, path: PathBuf) {
        if let Self::Plain { native_path, .. } = self {
            *native_path = path;
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiskState {
    pub base_fingerprint: Option<ContentFingerprint>,
    pub line_ending: LineEnding,
    pub had_utf8_bom: bool,
    /// Latest version observed from the backend after a conflict; used by the explicit Keep Mine
    /// confirmation. This is not the editor's content fingerprint.
    pub conflict_storage_version: Option<StorageVersion>,
    pub save_state: SaveState,
}

pub struct Document {
    pub id: DocumentId,
    pub file_id: FileId,
    pub relative_path: VaultRelativePath,
    pub backing: DocumentBacking,
    pub editor: EditorAdapter,
    pub disk: DiskState,
    pub last_saved_revision: Revision,
}

impl Document {
    #[must_use]
    pub fn from_decoded(
        file_id: FileId,
        relative_path: VaultRelativePath,
        native_path: Option<PathBuf>,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
        storage_version: StorageVersion,
    ) -> Self {
        let backing = native_path.map_or(
            DocumentBacking::Encrypted {
                version: storage_version,
            },
            |native_path| DocumentBacking::Plain {
                native_path,
                version: storage_version,
            },
        );
        Self {
            id: DocumentId::next(),
            file_id,
            relative_path,
            backing,
            editor: EditorAdapter::new(&decoded.text),
            disk: DiskState {
                base_fingerprint: Some(fingerprint),
                line_ending: decoded.line_ending,
                had_utf8_bom: decoded.had_utf8_bom,
                conflict_storage_version: None,
                save_state: SaveState::Clean,
            },
            last_saved_revision: Revision(0),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot {
            document_id: self.id,
            revision: self.editor.revision(),
            source: self.editor.source(),
        }
    }

    pub fn mark_edited(&mut self) {
        if !matches!(self.disk.save_state, SaveState::Conflict { .. }) {
            self.disk.save_state = SaveState::Dirty {
                revision: self.editor.revision(),
            };
        }
    }

    pub fn reload_from_decoded(
        &mut self,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
        storage_version: StorageVersion,
    ) {
        // Advance the existing revision rather than rebuilding the adapter. `(document_id,
        // revision)` is the identity every revision-addressed cache and every revision-bound
        // speech plan keys on; a fresh adapter would reset it to `Revision(0)` and let the old
        // content answer for the new one. See `EditorAdapter::reload_source`.
        self.editor.reload_source(&decoded.text);
        self.disk.base_fingerprint = Some(fingerprint);
        self.backing.set_storage_version(storage_version);
        self.disk.conflict_storage_version = None;
        self.disk.line_ending = decoded.line_ending;
        self.disk.had_utf8_bom = decoded.had_utf8_bom;
        self.disk.save_state = SaveState::Clean;
        self.last_saved_revision = self.editor.revision();
    }
}
