//! The `Cmd/Ctrl+K` chord and the two case transforms (iteration 109, item 6).
//!
//! Sublime Text arms a chord with `Cmd+K`: the next chord is read as a continuation, and anything
//! that is not a continuation simply runs as it would have. This module is the pure half of that —
//! which chord selects a transform, and what a transform does to a string. The window owns the one
//! bit of state (`pending_chord`) and the editor transaction.
//!
//! The prefix is deliberately **not** a keymap binding. GPUI's keymap resolves a complete chord in
//! one dispatch; a prefix needs a state that survives between two keystrokes, and a keymap entry for
//! `cmd-k` would also make the key unreachable to anything that wants it while the editor is not
//! focused. The window's key-down chain is already the place surfaces take the keyboard in order,
//! so the chord lives there.

use super::*;

/// Which way a selected run of text is rewritten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CaseTransform {
    Lowercase,
    Uppercase,
}

impl CaseTransform {
    /// The transformed text.
    ///
    /// Rust's Unicode case mapping, not ASCII: a note is prose in whatever language the reader
    /// writes, and `to_lowercase` is what the rest of the editor already uses (the search folding
    /// path). A character whose uppercase form has a different byte length is handled by the
    /// transaction, which replaces a byte range rather than rewriting in place.
    #[must_use]
    pub(super) fn apply(self, text: &str) -> String {
        match self {
            Self::Lowercase => text.to_lowercase(),
            Self::Uppercase => text.to_uppercase(),
        }
    }
}

/// The transform `Cmd/Ctrl+<key>` selects while a chord is armed.
///
/// `Cmd+L` and `Cmd+U` are the two chords the task names. Shift and Alt are refused: `Cmd+Shift+L`
/// is a different chord in every editor that uses it, and a state that silently absorbed it would
/// make this feature eat a shortcut it was never given.
#[must_use]
pub(super) fn chord_case_transform(
    key: &str,
    platform: bool,
    control: bool,
    alt: bool,
    shift: bool,
) -> Option<CaseTransform> {
    if alt || shift || !(platform || control) {
        return None;
    }
    match key {
        "l" => Some(CaseTransform::Lowercase),
        "u" => Some(CaseTransform::Uppercase),
        _ => None,
    }
}

/// Whether this keystroke is the chord's prefix (`Cmd/Ctrl+K`).
#[must_use]
pub(super) fn is_chord_prefix(
    key: &str,
    platform: bool,
    control: bool,
    alt: bool,
    shift: bool,
) -> bool {
    !alt && !shift && (platform || control) && key == "k"
}

impl WorkspaceWindow {
    /// Rewrite the selected source run in `transform`'s case, as one undoable transaction.
    ///
    /// No selection means no change: "make the selection lowercase" is about text the reader has
    /// already chosen, and applying it to the word under the caret would be a second, unrequested
    /// rule. Read-only and a Git preview both refuse through the ordinary edit guards, so the chord
    /// cannot rewrite a snapshot the reader is only looking at.
    pub(super) fn transform_selection_case(
        &mut self,
        transform: CaseTransform,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            return false;
        }
        if self.editor_is_historical_preview() {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        let Some((a, b)) = document.editor.selection() else {
            return false;
        };
        if a == b {
            return false;
        }
        let start = a.0.min(b.0);
        let end = a.0.max(b.0);
        let source = document.editor.source().to_string();
        if start > end
            || end > source.len()
            || !source.is_char_boundary(start)
            || !source.is_char_boundary(end)
        {
            return false;
        }
        let replacement = transform.apply(&source[start..end]);
        if replacement == source[start..end] {
            return true;
        }
        let revision = document.editor.revision();
        let replacement_len = replacement.len();
        let edits = [SourceTextEdit {
            range: SourceOffset(start)..SourceOffset(end),
            replacement,
        }];
        let result = self.vault.documents.get_mut(&document_id).map(|document| {
            let outcome = document.editor.apply_batch_as_transaction(revision, &edits);
            if matches!(outcome, Ok(Some(_))) {
                document.mark_edited();
            }
            outcome
        });
        match result {
            Some(Ok(Some(outcome))) => {
                // The batch maps a selection that covers the replaced range to the end of the
                // replacement, which collapses it. Sublime keeps the transformed run selected, so
                // the next keystroke can replace it again; restore that run explicitly after the
                // transaction has landed.
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    let _ = document
                        .editor
                        .select(SourceOffset(start), SourceOffset(start + replacement_len));
                }
                self.platform_edit_applied(document_id, &outcome, cx);
                true
            }
            Some(Ok(None)) => true,
            Some(Err(error)) => {
                self.show_notice(tr_args(
                    "Case change rejected: {error}",
                    &[("error", &error.to_string())],
                ));
                false
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_named_chords_select_a_transform() {
        assert_eq!(
            chord_case_transform("l", true, false, false, false),
            Some(CaseTransform::Lowercase)
        );
        assert_eq!(
            chord_case_transform("u", false, true, false, false),
            Some(CaseTransform::Uppercase)
        );
        // A bare `L` is text; the chord has to carry the platform modifier.
        assert_eq!(chord_case_transform("l", false, false, false, false), None);
        // Neither a shifted nor an altered chord is the continuation.
        assert_eq!(chord_case_transform("l", true, false, false, true), None);
        assert_eq!(chord_case_transform("u", true, false, true, false), None);
        assert_eq!(chord_case_transform("k", true, false, false, false), None);
    }

    #[test]
    fn the_prefix_is_cmd_or_ctrl_k() {
        assert!(is_chord_prefix("k", true, false, false, false));
        assert!(is_chord_prefix("k", false, true, false, false));
        assert!(!is_chord_prefix("k", false, false, false, false));
        assert!(!is_chord_prefix("k", true, false, false, true));
        assert!(!is_chord_prefix("l", true, false, false, false));
    }

    #[test]
    fn the_transform_is_unicode_case_mapping() {
        assert_eq!(CaseTransform::Uppercase.apply("привет note"), "ПРИВЕТ NOTE");
        assert_eq!(CaseTransform::Lowercase.apply("ПРИВЕТ NOTE"), "привет note");
        // A mapping that changes byte length is the reason the caller replaces a range.
        assert_eq!(CaseTransform::Uppercase.apply("straße"), "STRASSE");
    }
}
