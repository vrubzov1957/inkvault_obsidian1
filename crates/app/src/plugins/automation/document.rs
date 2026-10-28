use super::types::{AutomationError, TextEdit};
use inkvault_core::{
    Revision, SourceOffset,
    document::{BatchEditError, Document, SourceTextEdit},
};

/// Commits one plugin edit plan through the existing editor transaction authority. There is no
/// unguarded mutation path: the expected revision is checked immediately before application and
/// the resulting edit is exactly one Undo transaction.
pub fn commit_edits(
    document: &mut Document,
    expected_revision: u64,
    edits: &[TextEdit],
) -> Result<bool, AutomationError> {
    let edits = edits
        .iter()
        .map(|edit| SourceTextEdit {
            range: SourceOffset(edit.range.start)..SourceOffset(edit.range.end),
            replacement: edit.replacement.clone(),
        })
        .collect::<Vec<_>>();
    match document
        .editor
        .apply_batch_as_transaction(Revision(expected_revision), &edits)
    {
        Ok(Some(_)) => {
            document.mark_edited();
            Ok(true)
        }
        Ok(None) => Ok(false),
        Err(BatchEditError::StaleRevision { .. }) => Err(AutomationError::Stale),
        Err(
            BatchEditError::InvalidRange { .. }
            | BatchEditError::InvalidUtf8Boundary { .. }
            | BatchEditError::OverlapOrUnsorted { .. },
        ) => Err(AutomationError::InvalidArgument(
            "edit plan contains an invalid, non-UTF-8 or overlapping range".into(),
        )),
        Err(BatchEditError::Editor(message)) => Err(AutomationError::Internal(message)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::{
        FileId, VaultRelativePath,
        document::{DecodedText, LineEnding},
        save::ContentFingerprint,
    };

    #[test]
    fn stale_revision_is_rejected_before_plugin_mutation() {
        let decoded = DecodedText {
            text: "hello".into(),
            line_ending: LineEnding::Lf,
            had_utf8_bom: false,
        };
        let mut document = Document::from_decoded(
            FileId(1),
            VaultRelativePath("note.md".into()),
            Some(std::path::PathBuf::from("note.md")),
            decoded,
            ContentFingerprint::from_bytes(b"hello"),
            inkvault_core::vault::storage::StorageVersion::Plain(ContentFingerprint::from_bytes(
                b"hello",
            )),
        );
        let current = document.editor.revision().0;
        document.editor.insert("!").expect("local edit");
        let result = commit_edits(
            &mut document,
            current,
            &[TextEdit {
                range: 0..5,
                replacement: "world".into(),
            }],
        );
        assert!(matches!(result, Err(AutomationError::Stale)));
    }
}
