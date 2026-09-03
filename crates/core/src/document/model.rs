use super::{DecodedText, DocumentSnapshot, EditorAdapter, LineEnding};
use crate::{
    DocumentId, FileId, Revision, VaultRelativePath,
    save::{ContentFingerprint, SaveState},
};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct DiskState {
    pub base_fingerprint: Option<ContentFingerprint>,
    pub line_ending: LineEnding,
    pub had_utf8_bom: bool,
    pub save_state: SaveState,
}

pub struct Document {
    pub id: DocumentId,
    pub file_id: FileId,
    pub relative_path: VaultRelativePath,
    pub native_path: PathBuf,
    pub editor: EditorAdapter,
    pub disk: DiskState,
    pub last_saved_revision: Revision,
}

impl Document {
    #[must_use]
    pub fn from_decoded(
        file_id: FileId,
        relative_path: VaultRelativePath,
        native_path: PathBuf,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
    ) -> Self {
        Self {
            id: DocumentId::next(),
            file_id,
            relative_path,
            native_path,
            editor: EditorAdapter::new(&decoded.text),
            disk: DiskState {
                base_fingerprint: Some(fingerprint),
                line_ending: decoded.line_ending,
                had_utf8_bom: decoded.had_utf8_bom,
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

    pub fn reload_from_decoded(&mut self, decoded: DecodedText, fingerprint: ContentFingerprint) {
        self.editor = EditorAdapter::new(&decoded.text);
        self.disk.base_fingerprint = Some(fingerprint);
        self.disk.line_ending = decoded.line_ending;
        self.disk.had_utf8_bom = decoded.had_utf8_bom;
        self.disk.save_state = SaveState::Clean;
        self.last_saved_revision = self.editor.revision();
    }
}
