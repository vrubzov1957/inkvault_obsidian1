use inkvault_core::{DocumentId, Revision, SourceOffset};
use std::{ops::Range, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

/// Which of the find bar's two fields owns a keystroke, a paste and the caret.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindField {
    /// The text being searched for.
    #[default]
    Query,
    /// The replacement text. Only reachable while the replace row is shown.
    Replace,
}

impl FindField {
    /// The other field, for Tab.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Query => Self::Replace,
            Self::Replace => Self::Query,
        }
    }
}

/// The largest `char` boundary at or below `offset`, so a caret can never split a code point.
#[must_use]
pub fn floor_char_boundary(text: &str, offset: usize) -> usize {
    if offset >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= offset)
        .last()
        .unwrap_or(0)
}

/// The smallest `char` boundary strictly above `offset`, so a forward delete removes one code point.
#[must_use]
pub fn next_char_boundary(text: &str, offset: usize) -> usize {
    if offset >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .find(|index| *index > offset)
        .unwrap_or(text.len())
}

/// The smallest `char` boundary strictly below `offset`, so a backspace removes one code point.
#[must_use]
pub fn previous_char_boundary(text: &str, offset: usize) -> usize {
    if offset == 0 {
        return 0;
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index < offset)
        .last()
        .unwrap_or(0)
}

#[derive(Clone, Debug)]
pub struct FindState {
    pub open: bool,
    pub input_focused: bool,
    pub query: String,
    pub options: FindOptions,
    pub active_index: usize,
    pub generation: u64,
    pub last_request: Option<(DocumentId, Revision, String, FindOptions)>,
    pub document: Option<DocumentId>,
    pub revision: Option<Revision>,
    pub result_query: String,
    pub result_options: FindOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
    /// Which field a keystroke or paste belongs to.
    pub field: FindField,
    /// Whether the replace row is expanded. The compact find bar stays the default; replace is
    /// opt-in because most finds are read-only.
    pub replace_visible: bool,
    pub replace_query: String,
    /// Caret byte offset in `query`. Always on a `char` boundary.
    pub query_caret: usize,
    /// Caret byte offset in `replace_query`. Always on a `char` boundary.
    pub replace_caret: usize,
}

impl Default for FindState {
    fn default() -> Self {
        Self {
            open: false,
            input_focused: false,
            query: String::new(),
            options: FindOptions::default(),
            active_index: 0,
            generation: 0,
            last_request: None,
            document: None,
            revision: None,
            result_query: String::new(),
            result_options: FindOptions::default(),
            ranges: Arc::from([]),
            error: None,
            field: FindField::Query,
            replace_visible: false,
            replace_query: String::new(),
            query_caret: 0,
            replace_caret: 0,
        }
    }
}

impl FindState {
    /// The text of the field that currently owns the keyboard.
    #[must_use]
    pub fn focused_text(&self) -> &str {
        match self.field {
            FindField::Query => &self.query,
            FindField::Replace => &self.replace_query,
        }
    }

    /// The caret byte offset in the focused field, clamped onto a `char` boundary.
    #[must_use]
    pub fn focused_caret(&self) -> usize {
        let (text, caret) = match self.field {
            FindField::Query => (self.query.as_str(), self.query_caret),
            FindField::Replace => (self.replace_query.as_str(), self.replace_caret),
        };
        floor_char_boundary(text, caret)
    }

    /// Move the focused field's caret to `caret`, clamped onto a `char` boundary.
    pub fn set_focused_caret(&mut self, caret: usize) {
        match self.field {
            FindField::Query => self.query_caret = floor_char_boundary(&self.query, caret),
            FindField::Replace => {
                self.replace_caret = floor_char_boundary(&self.replace_query, caret);
            }
        }
    }

    /// Insert `text` at the focused field's caret and leave the caret after it.
    pub fn insert_into_focused(&mut self, text: &str) {
        let caret = self.focused_caret();
        match self.field {
            FindField::Query => {
                self.query.insert_str(caret, text);
                self.query_caret = caret + text.len();
            }
            FindField::Replace => {
                self.replace_query.insert_str(caret, text);
                self.replace_caret = caret + text.len();
            }
        }
    }

    /// Replace `range` in the focused field with `text`, leaving the caret after the insertion.
    ///
    /// `range` is clamped to the field and to `char` boundaries, so a platform call carrying a stale
    /// UTF-16 range cannot split a code point.
    pub fn replace_in_focused(&mut self, range: Range<usize>, text: &str) {
        let (field, start, end) = {
            let source = self.focused_text();
            let start = floor_char_boundary(source, range.start);
            let end = floor_char_boundary(source, range.end.max(start));
            (self.field, start, end)
        };
        match field {
            FindField::Query => {
                self.query.replace_range(start..end, text);
                self.query_caret = start + text.len();
            }
            FindField::Replace => {
                self.replace_query.replace_range(start..end, text);
                self.replace_caret = start + text.len();
            }
        }
    }

    /// Delete one code point before the focused field's caret.
    pub fn backspace_focused(&mut self) {
        let caret = self.focused_caret();
        if caret == 0 {
            return;
        }
        let start = {
            let source = self.focused_text();
            previous_char_boundary(source, caret)
        };
        self.replace_in_focused(start..caret, "");
    }

    /// Delete one code point at the focused field's caret.
    pub fn delete_focused(&mut self) {
        let caret = self.focused_caret();
        let end = {
            let source = self.focused_text();
            next_char_boundary(source, caret)
        };
        if end == caret {
            return;
        }
        self.replace_in_focused(caret..end, "");
    }

    /// Move the focused field's caret one code point left.
    pub fn move_caret_left(&mut self) {
        let caret = self.focused_caret();
        let start = previous_char_boundary(self.focused_text(), caret);
        self.set_focused_caret(start);
    }

    /// Move the focused field's caret one code point right.
    pub fn move_caret_right(&mut self) {
        let caret = self.focused_caret();
        let end = next_char_boundary(self.focused_text(), caret);
        self.set_focused_caret(end);
    }

    /// Move the focused field's caret to the start of the field.
    pub fn caret_to_start(&mut self) {
        self.set_focused_caret(0);
    }

    /// Move the focused field's caret to the end of the field.
    pub fn caret_to_end(&mut self) {
        let end = self.focused_text().len();
        self.set_focused_caret(end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caret_helpers_never_split_a_code_point() {
        let text = "a😀b";
        // 😀 occupies bytes 1..5.
        assert_eq!(floor_char_boundary(text, 3), 1);
        assert_eq!(next_char_boundary(text, 1), 5);
        assert_eq!(previous_char_boundary(text, 5), 1);
        assert_eq!(floor_char_boundary(text, 99), text.len());
        assert_eq!(next_char_boundary(text, 99), text.len());
        assert_eq!(previous_char_boundary(text, 0), 0);
    }

    #[test]
    fn insertion_and_deletion_follow_the_focused_field() {
        let mut state = FindState {
            open: true,
            replace_visible: true,
            query: "vault".into(),
            query_caret: 5,
            ..FindState::default()
        };
        state.insert_into_focused("s");
        assert_eq!(state.query, "vaults");
        assert_eq!(state.query_caret, 6);

        state.field = FindField::Replace;
        state.insert_into_focused("хранилище");
        assert_eq!(state.replace_query, "хранилище");
        assert_eq!(state.replace_caret, "хранилище".len());
        assert_eq!(state.query, "vaults");

        state.backspace_focused();
        assert_eq!(state.replace_query, "хранилищ");
        assert_eq!(state.replace_caret, "хранилищ".len());
    }

    #[test]
    fn backspace_and_delete_stop_at_the_field_edges() {
        let mut state = FindState::default();
        state.backspace_focused();
        assert_eq!(state.query, "");
        state.delete_focused();
        assert_eq!(state.query, "");

        state.insert_into_focused("ab");
        state.set_focused_caret(0);
        state.delete_focused();
        assert_eq!(state.query, "b");
        assert_eq!(state.query_caret, 0);
    }

    #[test]
    fn replacing_a_stale_utf16_range_collapses_onto_char_boundaries() {
        let mut state = FindState {
            query: "a😀b".into(),
            query_caret: 0,
            ..FindState::default()
        };
        // A platform range that lands inside the emoji collapses onto its floor boundary rather
        // than panicking on a split code point.
        state.replace_in_focused(1..3, "X");
        assert_eq!(state.query, "aX😀b");
        assert_eq!(state.query_caret, 2);
        assert!(state.query.is_char_boundary(state.query_caret));
    }
}
