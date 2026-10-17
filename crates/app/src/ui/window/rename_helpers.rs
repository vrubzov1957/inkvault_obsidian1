//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use rename_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn rename_cursor_for_position(layout: &TextLayout, position: Point<Pixels>) -> usize {
    let bounds = layout.bounds();
    let x = f32::from(position.x);
    if x <= f32::from(bounds.left()) + 0.5 {
        return 0;
    }
    if x >= f32::from(bounds.right()) - 0.5 {
        return layout.len();
    }
    layout
        .index_for_position(position)
        .unwrap_or_else(|nearest| nearest)
        .min(layout.len())
}

pub(super) fn apply_rename_pointer_press(
    edit: &mut RenameEdit,
    cursor: usize,
    event: &MouseDownEvent,
) {
    let cursor = clamp_char_boundary(&edit.value, cursor);
    if event.click_count >= 3 {
        edit.selection_anchor = Some(0);
        edit.cursor = edit.value.len();
    } else if event.click_count == 2 {
        let range = rename_word_range(&edit.value, cursor);
        edit.selection_anchor = Some(range.start);
        edit.cursor = range.end;
    } else if event.modifiers.shift {
        if edit.selection_anchor.is_none() {
            edit.selection_anchor = Some(clamp_char_boundary(&edit.value, edit.cursor));
        }
        edit.cursor = cursor;
    } else {
        edit.selection_anchor = Some(cursor);
        edit.cursor = cursor;
    }
}

pub(super) fn rename_selection_range(edit: &RenameEdit) -> Option<Range<usize>> {
    let anchor = clamp_char_boundary(&edit.value, edit.selection_anchor?);
    let cursor = clamp_char_boundary(&edit.value, edit.cursor);
    (anchor != cursor).then(|| anchor.min(cursor)..anchor.max(cursor))
}

pub(super) fn rename_prepare_selection(edit: &mut RenameEdit, extend: bool) {
    if extend && edit.selection_anchor.is_none() {
        edit.selection_anchor = Some(clamp_char_boundary(&edit.value, edit.cursor));
    } else if !extend {
        edit.selection_anchor = None;
    }
}

pub(super) fn rename_finish_selection(edit: &mut RenameEdit, extend: bool) {
    if !extend
        || edit
            .selection_anchor
            .is_some_and(|anchor| anchor == edit.cursor)
    {
        edit.selection_anchor = None;
    }
}

/// Move the caret to one end of the name, extending the selection when `extend` is set.
///
/// The rename field is one line, so `Up`/`Down` have no row to travel to; iteration 79 gives them the
/// meaning the reader asked for: `Shift+Up` selects everything left of the caret, `Shift+Down`
/// everything right of it, and the bare keys move the caret there. It is [`rename_prepare_selection`]
/// that keeps the anchor at the caret the gesture started from, so the selection grows from where the
/// reader was rather than from the document edge.
pub(super) fn rename_select_toward(edit: &mut RenameEdit, to_end: bool, extend: bool) {
    rename_prepare_selection(edit, extend);
    edit.cursor = if to_end { edit.value.len() } else { 0 };
    rename_finish_selection(edit, extend);
}

pub(super) fn rename_finish_pointer_selection(edit: &mut RenameEdit) {
    if edit.selection_anchor.is_some_and(|anchor| {
        clamp_char_boundary(&edit.value, anchor) == clamp_char_boundary(&edit.value, edit.cursor)
    }) {
        edit.selection_anchor = None;
    }
}

pub(super) fn delete_rename_selection(edit: &mut RenameEdit) -> bool {
    let Some(range) = rename_selection_range(edit) else {
        return false;
    };
    edit.value.replace_range(range.clone(), "");
    edit.cursor = range.start;
    edit.selection_anchor = None;
    true
}

pub(super) fn replace_rename_selection(edit: &mut RenameEdit, text: &str) {
    if let Some(range) = rename_selection_range(edit) {
        edit.value.replace_range(range.clone(), text);
        edit.cursor = range.start + text.len();
    } else {
        let cursor = clamp_char_boundary(&edit.value, edit.cursor);
        edit.value.insert_str(cursor, text);
        edit.cursor = cursor + text.len();
    }
    edit.selection_anchor = None;
}

pub(super) fn sanitize_save_suggestion(value: &str) -> String {
    let sanitized = value
        .chars()
        .filter_map(|ch| {
            if ch.is_control() {
                None
            } else if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                Some('_')
            } else {
                Some(ch)
            }
        })
        .collect::<String>();
    let sanitized = sanitized.trim().trim_matches('.');
    if sanitized.is_empty() {
        "Untitled".into()
    } else {
        sanitized.chars().take(64).collect()
    }
}

pub(super) fn normalize_rename_stem(value: &str) -> String {
    value.trim().to_owned()
}

pub(super) fn rename_scroll_offset(caret_x: f32, text_width: f32, viewport_width: f32) -> f32 {
    let viewport_width = viewport_width.max(1.0);
    let max_scroll = (text_width - viewport_width).max(0.0);
    let right_guard = 8.0_f32.min(viewport_width * 0.25);
    (caret_x - (viewport_width - right_guard))
        .max(0.0)
        .min(max_scroll)
}

/// The width a rename lane actually painted, or `estimate` while no frame has measured it yet.
///
/// The estimate is a hand-kept sum of the row's other children and it over-estimates, which is what
/// left the caret past the right edge: [`rename_scroll_offset`] clamps its travel to
/// `text_width − viewport_width`, so too large a viewport means too little scroll. The captured
/// width is the lane's own painted width, so it is exact for whatever depth, zoom and sidebar width
/// the row happens to have. A capture of a lane that is only as wide as its own short text is not a
/// problem: `max_scroll` is then zero and the offset is zero, which is the right answer.
pub(super) fn rename_lane_width(captured: Option<Bounds<Pixels>>, estimate: f32) -> f32 {
    captured
        .map(|bounds| f32::from(bounds.size.width))
        .filter(|width| *width > 1.0)
        .unwrap_or(estimate)
        .max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit_at(cursor: usize) -> RenameEdit {
        RenameEdit {
            file_id: FileId(1),
            relative_path: inkvault_core::VaultRelativePath("Note.md".into()),
            original_value: "Note".into(),
            value: "Note".into(),
            cursor,
            selection_anchor: None,
            surface: RenameSurface::Flat,
            focus_editor_after_commit: false,
        }
    }

    /// Iteration 79, item 13: `Shift+Up` selects everything left of the caret and `Shift+Down`
    /// everything right of it, growing from where the caret was.
    #[test]
    fn shift_up_and_down_select_toward_the_ends_of_the_name() {
        let mut edit = edit_at(2);
        rename_select_toward(&mut edit, false, true);
        assert_eq!(rename_selection_range(&edit), Some(0..2));
        assert_eq!(edit.cursor, 0);

        let mut edit = edit_at(2);
        rename_select_toward(&mut edit, true, true);
        assert_eq!(rename_selection_range(&edit), Some(2..4));
        assert_eq!(edit.cursor, 4);
    }

    /// The bare keys move the caret and leave nothing selected, exactly like `Home`/`End`.
    #[test]
    fn up_and_down_without_shift_only_move_the_caret() {
        let mut edit = edit_at(2);
        rename_select_toward(&mut edit, false, false);
        assert_eq!(edit.cursor, 0);
        assert_eq!(edit.selection_anchor, None);

        let mut edit = edit_at(2);
        rename_select_toward(&mut edit, true, false);
        assert_eq!(edit.cursor, 4);
        assert_eq!(edit.selection_anchor, None);
    }

    /// A second `Shift+Up` keeps the anchor where the gesture started instead of dragging it along.
    #[test]
    fn a_repeated_shift_gesture_keeps_its_anchor() {
        let mut edit = edit_at(2);
        rename_select_toward(&mut edit, false, true);
        rename_select_toward(&mut edit, true, true);
        assert_eq!(edit.selection_anchor, Some(2));
        assert_eq!(rename_selection_range(&edit), Some(2..4));
    }
}
