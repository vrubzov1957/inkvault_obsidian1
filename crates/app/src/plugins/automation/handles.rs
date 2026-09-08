use super::types::{AutomationError, DocumentRef, FileRef};
use inkvault_core::{DocumentId, FileId};
use std::collections::HashMap;

/// Session-scoped translation table between trusted core identities and opaque guest handles.
/// Dropping this table invalidates every handle; no runtime id is ever serialized to plugin data.
#[derive(Clone, Debug, Default)]
pub struct AutomationSessionHandles {
    next_file: u64,
    next_document: u64,
    files_by_ref: HashMap<FileRef, FileId>,
    refs_by_file: HashMap<FileId, FileRef>,
    documents_by_ref: HashMap<DocumentRef, DocumentId>,
    refs_by_document: HashMap<DocumentId, DocumentRef>,
}

impl AutomationSessionHandles {
    #[must_use]
    pub fn file_ref(&mut self, file_id: FileId) -> FileRef {
        if let Some(existing) = self.refs_by_file.get(&file_id) {
            return *existing;
        }
        self.next_file = self.next_file.wrapping_add(1).max(1);
        let reference = FileRef(self.next_file);
        self.refs_by_file.insert(file_id, reference);
        self.files_by_ref.insert(reference, file_id);
        reference
    }

    pub fn resolve_file(&self, reference: FileRef) -> Result<FileId, AutomationError> {
        self.files_by_ref
            .get(&reference)
            .copied()
            .ok_or(AutomationError::NotFound)
    }

    #[must_use]
    pub fn document_ref(&mut self, document_id: DocumentId) -> DocumentRef {
        if let Some(existing) = self.refs_by_document.get(&document_id) {
            return *existing;
        }
        self.next_document = self.next_document.wrapping_add(1).max(1);
        let reference = DocumentRef(self.next_document);
        self.refs_by_document.insert(document_id, reference);
        self.documents_by_ref.insert(reference, document_id);
        reference
    }

    pub fn resolve_document(&self, reference: DocumentRef) -> Result<DocumentId, AutomationError> {
        self.documents_by_ref
            .get(&reference)
            .copied()
            .ok_or(AutomationError::NotFound)
    }

    pub fn remap_file(&mut self, previous: FileId, current: FileId) {
        let Some(reference) = self.refs_by_file.remove(&previous) else {
            return;
        };
        self.refs_by_file.insert(current, reference);
        self.files_by_ref.insert(reference, current);
    }

    pub fn forget_document(&mut self, document_id: DocumentId) {
        if let Some(reference) = self.refs_by_document.remove(&document_id) {
            self.documents_by_ref.remove(&reference);
        }
    }

    pub fn clear(&mut self) {
        self.files_by_ref.clear();
        self.refs_by_file.clear();
        self.documents_by_ref.clear();
        self.refs_by_document.clear();
        // Counters intentionally keep increasing during the owning object lifetime so a stale
        // reference cannot become valid again after `clear` by numeric reuse.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_opaque_stable_within_session_and_remappable() {
        let mut handles = AutomationSessionHandles::default();
        let first = handles.file_ref(FileId(7));
        assert_eq!(handles.file_ref(FileId(7)), first);
        handles.remap_file(FileId(7), FileId(9));
        assert_eq!(handles.resolve_file(first), Ok(FileId(9)));
    }

    #[test]
    fn clear_invalidates_old_handles_without_numeric_reuse() {
        let mut handles = AutomationSessionHandles::default();
        let stale = handles.file_ref(FileId(1));
        handles.clear();
        assert!(matches!(
            handles.resolve_file(stale),
            Err(AutomationError::NotFound)
        ));
        assert_ne!(handles.file_ref(FileId(2)), stale);
    }
}
