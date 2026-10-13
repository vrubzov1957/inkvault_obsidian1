//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use text_utf16::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn clamp_char_boundary(text: &str, cursor: usize) -> usize {
    if cursor >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= cursor)
        .last()
        .unwrap_or(0)
}

pub(super) fn rename_word_class(ch: char) -> RenameWordClass {
    if ch.is_alphanumeric() || ch == '_' {
        RenameWordClass::Word
    } else if ch.is_whitespace() {
        RenameWordClass::Space
    } else {
        RenameWordClass::Punctuation
    }
}

pub(super) fn rename_word_range(value: &str, cursor: usize) -> Range<usize> {
    if value.is_empty() {
        return 0..0;
    }
    let cursor = clamp_char_boundary(value, cursor);
    let probe = if cursor == value.len() {
        previous_char_boundary(value, cursor)
    } else {
        cursor
    };
    let class = value[probe..]
        .chars()
        .next()
        .map(rename_word_class)
        .unwrap_or(RenameWordClass::Word);
    let mut start = probe;
    while start > 0 {
        let previous = previous_char_boundary(value, start);
        let Some(ch) = value[previous..start].chars().next() else {
            break;
        };
        if rename_word_class(ch) != class {
            break;
        }
        start = previous;
    }
    let mut end = next_char_boundary(value, probe);
    while end < value.len() {
        let next = next_char_boundary(value, end);
        let Some(ch) = value[end..next].chars().next() else {
            break;
        };
        if rename_word_class(ch) != class {
            break;
        }
        end = next;
    }
    start..end
}

/// The UTF-16 range of the word under `caret_utf16` in a one-line field's text.
///
/// The one-line search fields address their text in UTF-16 code units (that is what the platform
/// text-input protocol hands them), while word segmentation is a byte-oriented job on `&str`. This
/// bridges the two in one place, so the sidebar field, the find bar, the rename field and both list
/// filters all answer a double click with the same range.
#[must_use]
pub(crate) fn word_range_utf16(value: &str, caret_utf16: usize) -> Range<usize> {
    if value.is_empty() {
        return 0..0;
    }
    let caret_byte = utf8_offset_for_utf16_in_str(value, caret_utf16, false);
    let word = rename_word_range(value, caret_byte);
    value[..word.start].encode_utf16().count()..value[..word.end].encode_utf16().count()
}

pub(super) fn previous_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index < cursor)
        .last()
        .unwrap_or(0)
}

pub(super) fn next_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .find(|index| *index > cursor)
        .unwrap_or(text.len())
}

/// Resolve GPUI's platform replacement range without letting a collapsed native range discard an
/// InkVault selection. Cocoa/Windows text systems may report the insertion point as a collapsed
/// replacement range even while the editor owns a non-empty selection; ordinary typing/paste must
/// replace that selection. Active IME marked text remains authoritative for composition updates.
pub(super) fn editor_platform_replacement_range(
    editor: &EditorAdapter,
    requested_utf16: Option<&Range<usize>>,
    ime_marked: Option<Range<SourceOffset>>,
) -> Range<usize> {
    if let Some(marked) = ime_marked {
        return requested_utf16
            .and_then(|range| editor_source_range_from_utf16(editor, range))
            .unwrap_or(marked.start.0..marked.end.0);
    }
    let selection = editor_current_selection_range(editor);
    if selection.start != selection.end {
        return selection;
    }
    requested_utf16
        .and_then(|range| editor_source_range_from_utf16(editor, range))
        .unwrap_or(selection)
}

pub(super) fn editor_selection_anchor_offset(document: &Document) -> Option<usize> {
    let cursor = document.editor.cursor_offset();
    document
        .editor
        .selection()
        .filter(|(start, end)| start != end)
        .map(|(start, end)| if cursor == start { end.0 } else { start.0 })
}

pub(super) fn editor_current_selection_range(editor: &EditorAdapter) -> Range<usize> {
    editor
        .selection()
        .filter(|(start, end)| start != end)
        .map(|(start, end)| start.0.min(end.0)..start.0.max(end.0))
        .unwrap_or_else(|| {
            let cursor = editor.cursor_offset().0;
            cursor..cursor
        })
}

pub(super) fn editor_source_offset_from_utf16(
    editor: &EditorAdapter,
    utf16: usize,
    prefer_after: bool,
) -> Option<SourceOffset> {
    let mapper = CoordinateMapper::new(editor);
    let total = mapper.source_to_utf16(SourceOffset(editor.len())).ok()?.0;
    if utf16 > total {
        return None;
    }
    if let Ok(offset) = mapper.utf16_to_source(Utf16Offset(utf16)) {
        return Some(offset);
    }
    // The only in-range UTF-16 position that is not a valid scalar boundary is the code-unit
    // split inside a surrogate pair, so boundary affinity must move by at most one code unit.
    // Never walk arbitrarily across the document: a stale platform range must be rejected rather
    // than silently retargeted to unrelated text.
    let probe = if prefer_after {
        utf16.checked_add(1).filter(|probe| *probe <= total)?
    } else {
        utf16.checked_sub(1)?
    };
    mapper.utf16_to_source(Utf16Offset(probe)).ok()
}

pub(super) fn editor_source_range_from_utf16(
    editor: &EditorAdapter,
    range: &Range<usize>,
) -> Option<Range<usize>> {
    let start = editor_source_offset_from_utf16(editor, range.start, false)?.0;
    let end = editor_source_offset_from_utf16(editor, range.end, true)?.0;
    Some(start.min(end)..start.max(end))
}

pub(super) fn editor_utf16_range_from_source(
    editor: &EditorAdapter,
    range: Range<SourceOffset>,
) -> Option<Range<usize>> {
    let mapper = CoordinateMapper::new(editor);
    let start = mapper.source_to_utf16(range.start).ok()?.0;
    let end = mapper.source_to_utf16(range.end).ok()?.0;
    Some(start.min(end)..start.max(end))
}

pub(crate) fn utf8_offset_for_utf16_in_str(text: &str, utf16: usize, prefer_after: bool) -> usize {
    let total = text.encode_utf16().count();
    let target = utf16.min(total);
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units == target {
            return byte;
        }
        let next = units + ch.len_utf16();
        if target < next {
            return if prefer_after {
                byte + ch.len_utf8()
            } else {
                byte
            };
        }
        units = next;
    }
    text.len()
}
