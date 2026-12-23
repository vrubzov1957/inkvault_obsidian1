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
    apply_rename_pointer_selection(edit, cursor, event.click_count, event.modifiers.shift);
}

/// The selection one press of the pointer makes inside the rename lane.
///
/// The lane is an editor showing what the reader is typing, so it owes the gestures every other
/// input owes (iteration 109, item 1): a second press selects the word under the pointer, a third
/// selects the whole name, and a press with `Shift` extends from the caret the gesture started at.
/// Split from [`apply_rename_pointer_press`] because the count and the modifier are the whole rule
/// and a test can drive them without building a platform `MouseDownEvent`.
pub(super) fn apply_rename_pointer_selection(
    edit: &mut RenameEdit,
    cursor: usize,
    click_count: usize,
    shift: bool,
) {
    let cursor = clamp_char_boundary(&edit.value, cursor);
    if click_count >= 3 {
        edit.selection_anchor = Some(0);
        edit.cursor = edit.value.len();
    } else if click_count == 2 {
        let range = rename_word_range(&edit.value, cursor);
        edit.selection_anchor = Some(range.start);
        edit.cursor = range.end;
    } else if shift {
        if edit.selection_anchor.is_none() {
            edit.selection_anchor = Some(clamp_char_boundary(&edit.value, edit.cursor));
        }
        edit.cursor = cursor;
    } else {
        edit.selection_anchor = Some(cursor);
        edit.cursor = cursor;
    }
}

/// Extend the rename selection to `cursor` from the fixed `anchor` while the pointer is held
/// (iteration 125, item 2). Both ends snap to char boundaries; returning to the anchor clears the
/// selection instead of leaving an empty anchor behind.
pub(super) fn apply_rename_pointer_drag(edit: &mut RenameEdit, cursor: usize, anchor: usize) {
    let cursor = clamp_char_boundary(&edit.value, cursor);
    let anchor = clamp_char_boundary(&edit.value, anchor);
    edit.cursor = cursor;
    edit.selection_anchor = (anchor != cursor).then_some(anchor);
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

/// Whether the stem in the rename lane names an entry that already exists beside this one
/// (iteration 93, item 2).
///
/// Read from the **vault tree**, not from the filesystem. The tree is the snapshot every row of this
/// frame is painted against — so the red mark, the row the reader is looking at and the name they
/// are typing all describe the same folder — and `by_path` is one lookup, which is what makes the
/// question cheap enough to ask on every keystroke. A `stat` per keystroke would also answer for
/// files the vault does not show (ignored names, unsupported extensions) and would tell the reader
/// their note collides with something they cannot see.
///
/// Four answers are deliberately "no":
///
/// * an **empty** stem — the field is mid-composition, and a name that is not there yet collides
///   with nothing;
/// * the **unchanged** name — typing the current stem back into the field is not a collision;
/// * a stem that **cannot be a path** (`/`, `\`) — [`validate_rename_stem`] refuses it on commit, and
///   a path-shaped stem must not be turned into a folder lookup here;
/// * a name that differs only by **case** in a tree that holds one entry per path. A case-only rename
///   of the same note computes the same path and is caught above; two entries that differ only by
///   case cannot both be in a case-insensitive folder, and on a case-sensitive one they really are
///   two different names.
#[must_use]
pub(super) fn rename_target_conflicts(
    tree: &inkvault_core::vault::VaultTreeSnapshot,
    source: &VaultRelativePath,
    stem: &str,
    is_file: bool,
) -> bool {
    let stem = normalize_rename_stem(stem);
    if stem.is_empty() || stem.contains(['/', '\\']) || matches!(stem.as_str(), "." | "..") {
        return false;
    }
    let target = rename_target_relative_path(source, &stem, is_file);
    &target != source && tree.by_path(&target).is_some()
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

    /// A stem that is already a name in the **same** folder is a collision while typing, and the
    /// name the reader already has is not (iteration 93, item 2).
    #[test]
    fn a_stem_that_names_another_entry_beside_it_collides() {
        let node = |id: u64, path: &str| VaultNode {
            id: FileId(id),
            parent: None,
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            relative_path: VaultRelativePath(path.into()),
            kind: VaultNodeKind::Markdown,
            flags: inkvault_core::vault::VaultNodeFlags::None,
            created: None,
            modified: None,
            size: 0,
        };
        let tree = VaultTreeSnapshot::from_parts(
            1,
            Arc::from(vec![
                node(1, "notes/Obsidian.md"),
                node(2, "notes/Other.md"),
                node(3, "archive/Obsidian.md"),
            ]),
            Arc::from([]),
            Arc::from([]),
        );
        let source = VaultRelativePath("notes/Other.md".into());
        assert!(
            rename_target_conflicts(&tree, &source, "Obsidian", true),
            "a sibling with that name is a collision before Enter"
        );
        assert!(
            rename_target_conflicts(&tree, &source, "  Obsidian  ", true),
            "the stems are compared the way the commit normalizes them"
        );
        assert!(
            !rename_target_conflicts(&tree, &source, "Other", true),
            "the note's own name is not a collision with itself"
        );
        assert!(
            !rename_target_conflicts(&tree, &source, "Nothing", true),
            "a name nobody has is free"
        );
        // The same name in another folder is a different path, so it is free.
        assert!(!rename_target_conflicts(
            &tree,
            &VaultRelativePath("notes/Other.md".into()),
            "Missing",
            true
        ));
        // A folder rename asks about folders, and the extension is not appended there.
        let folder = VaultRelativePath("notes".into());
        assert!(!rename_target_conflicts(&tree, &folder, "notes", false));
        // Mid-composition answers: an empty stem, and a stem the commit will refuse anyway.
        assert!(!rename_target_conflicts(&tree, &source, "   ", true));
        assert!(!rename_target_conflicts(&tree, &source, "a/b", true));
    }

    /// The sidebar rename lane selects like every other input (iteration 109, item 1): one press
    /// places the caret, two select the word under the pointer, three select the whole name.
    #[test]
    fn a_second_press_selects_a_word_and_a_third_selects_the_whole_name() {
        let mut edit = edit_at(1);
        edit.value = "my note.md".into();
        apply_rename_pointer_selection(&mut edit, 4, 1, false);
        assert_eq!(edit.selection_anchor, Some(4));
        assert_eq!(edit.cursor, 4);
        assert_eq!(
            rename_selection_range(&edit),
            None,
            "one press only places the caret"
        );

        apply_rename_pointer_selection(&mut edit, 4, 2, false);
        assert_eq!(
            rename_selection_range(&edit),
            Some(3..7),
            "two presses pick the word"
        );

        apply_rename_pointer_selection(&mut edit, 4, 3, false);
        assert_eq!(
            rename_selection_range(&edit),
            Some(0..10),
            "three pick the name"
        );

        // Shift still extends from where the previous gesture left the caret.
        edit.selection_anchor = None;
        edit.cursor = 3;
        apply_rename_pointer_selection(&mut edit, 7, 1, true);
        assert_eq!(rename_selection_range(&edit), Some(3..7));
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
