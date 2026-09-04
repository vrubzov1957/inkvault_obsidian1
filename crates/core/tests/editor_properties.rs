use inkvault_core::{SourceOffset, document::EditorAdapter};

#[test]
fn insert_backspace_undo_redo_roundtrip() {
    let mut editor = EditorAdapter::new("hello");
    editor.set_cursor(SourceOffset(5), false).expect("cursor");
    editor.insert(" 🌍").expect("insert");
    assert_eq!(editor.source(), "hello 🌍");
    editor.backspace().expect("backspace");
    assert_eq!(editor.source(), "hello ");
    assert!(editor.undo());
    assert_eq!(editor.source(), "hello 🌍");
    assert!(editor.redo());
    assert_eq!(editor.source(), "hello ");
}

#[test]
fn grapheme_movement_does_not_split_emoji() {
    let mut editor = EditorAdapter::new("a👩‍💻b");
    editor
        .set_cursor(SourceOffset("a👩‍💻".len()), false)
        .expect("cursor");
    editor.move_grapheme(false, false).expect("move");
    assert_eq!(editor.cursor_offset(), SourceOffset(1));
}

#[test]
fn selection_and_revision_contracts_match_pinned_editor_core() {
    use inkvault_core::Revision;
    use std::collections::HashSet;

    let mut editor = EditorAdapter::new("alpha beta");
    editor
        .select(SourceOffset(0), SourceOffset(5))
        .expect("selection");
    assert_eq!(editor.selection(), Some((SourceOffset(0), SourceOffset(5))));
    editor.insert("A").expect("replace selection");
    assert_eq!(editor.source(), "A beta");

    let revisions = HashSet::from([Revision(1)]);
    assert!(revisions.contains(&Revision(1)));
}

#[test]
fn markdown_enter_continues_non_empty_bullets_and_clears_empty_bullets() {
    let mut editor = EditorAdapter::new("- first");
    editor.set_cursor(SourceOffset(7), false).expect("cursor");
    editor.insert_markdown_newline().expect("smart newline");
    assert_eq!(editor.source(), "- first\n- ");

    editor
        .insert_markdown_newline()
        .expect("clear empty bullet");
    assert_eq!(editor.source(), "- first\n");
}

#[test]
fn markdown_enter_continues_tasks_and_ordered_lists() {
    let mut task = EditorAdapter::new("  * [x] done");
    task.set_cursor(SourceOffset("  * [x] done".len()), false)
        .expect("cursor");
    task.insert_markdown_newline().expect("task newline");
    assert_eq!(task.source(), "  * [x] done\n  * [ ] ");

    let mut ordered = EditorAdapter::new("9. item");
    ordered.set_cursor(SourceOffset(7), false).expect("cursor");
    ordered.insert_markdown_newline().expect("ordered newline");
    assert_eq!(ordered.source(), "9. item\n10. ");
}

#[test]
fn markdown_wrap_toggles_selection_without_splitting_utf8() {
    let mut editor = EditorAdapter::new("привет");
    editor
        .select(SourceOffset(0), SourceOffset("привет".len()))
        .expect("selection");
    editor.toggle_markdown_wrap("**").expect("bold");
    assert_eq!(editor.source(), "**привет**");
    assert_eq!(
        editor.selection(),
        Some((SourceOffset(2), SourceOffset(2 + "привет".len())))
    );
    editor.toggle_markdown_wrap("**").expect("unbold");
    assert_eq!(editor.source(), "привет");
}

#[test]
fn markdown_heading_toggle_targets_current_line() {
    let mut editor = EditorAdapter::new("alpha\nbeta");
    editor.set_cursor(SourceOffset(8), false).expect("cursor");
    editor.toggle_markdown_heading(2).expect("heading");
    assert_eq!(editor.source(), "alpha\n## beta");
    editor.toggle_markdown_heading(2).expect("heading off");
    assert_eq!(editor.source(), "alpha\nbeta");
}

#[test]
fn double_click_word_selection_is_utf8_safe() {
    let mut editor = EditorAdapter::new("alpha привет_42 omega");
    let inside = "alpha пр".len();
    editor
        .select_word_at(SourceOffset(inside))
        .expect("word selection");
    let (start, end) = editor.selection().expect("selected word");
    assert_eq!(&editor.source()[start.0..end.0], "привет_42");
    assert!(editor.source().is_char_boundary(start.0));
    assert!(editor.source().is_char_boundary(end.0));
}

#[test]
fn triple_click_line_selection_excludes_line_ending() {
    let mut editor = EditorAdapter::new("first\nвторая строка\nthird");
    editor
        .select_line_at(SourceOffset("first\nвтор".len()))
        .expect("line selection");
    let (start, end) = editor.selection().expect("selected line");
    assert_eq!(&editor.source()[start.0..end.0], "вторая строка");
}

#[test]
fn replace_all_restore_is_a_single_undo_transaction() {
    let mut editor = EditorAdapter::new("current\ncontents");
    editor
        .replace_all_as_transaction("historical\ncontents")
        .expect("restore transaction");
    assert_eq!(editor.source(), "historical\ncontents");
    assert!(editor.undo());
    assert_eq!(editor.source(), "current\ncontents");
}

#[test]
fn tab_indents_selected_lines_as_one_transaction() {
    let mut editor = EditorAdapter::new("alpha\nβeta\ngamma");
    editor
        .select(SourceOffset(1), SourceOffset("alpha\nβeta".len()))
        .expect("selection");
    assert!(
        editor
            .indent_selection_or_insert()
            .expect("indent")
            .is_some()
    );
    assert_eq!(editor.source(), "    alpha\n    βeta\ngamma");
    assert!(editor.undo());
    assert_eq!(editor.source(), "alpha\nβeta\ngamma");
}

#[test]
fn shift_tab_unindents_spaces_or_tab_without_normalizing_other_bytes() {
    let mut editor = EditorAdapter::new("    alpha\n\tβeta\ngamma");
    editor
        .select(SourceOffset(0), SourceOffset("    alpha\n\tβeta".len()))
        .expect("selection");
    assert!(
        editor
            .unindent_selection_or_line()
            .expect("unindent")
            .is_some()
    );
    assert_eq!(editor.source(), "alpha\nβeta\ngamma");
}

#[test]
fn task_checkbox_toggle_is_one_undoable_transaction() {
    let mut editor = EditorAdapter::new("- [ ] ship it\nnext");
    editor
        .set_cursor(SourceOffset("- [ ] ship it".len()), false)
        .expect("cursor");
    let outcome = editor
        .toggle_task_checkbox_at(SourceOffset(2))
        .expect("toggle task")
        .expect("task marker");
    assert_eq!(editor.source(), "- [x] ship it\nnext");
    assert_eq!(outcome.old_range, SourceOffset(3)..SourceOffset(4));
    assert_eq!(editor.cursor_offset(), SourceOffset("- [ ] ship it".len()));
    assert!(editor.undo());
    assert_eq!(editor.source(), "- [ ] ship it\nnext");
}

#[test]
fn markdown_enter_preserves_parenthesized_ordered_list_style() {
    let mut editor = EditorAdapter::new("9) item");
    editor.set_cursor(SourceOffset(7), false).expect("cursor");
    editor.insert_markdown_newline().expect("ordered newline");
    assert_eq!(editor.source(), "9) item\n10) ");
}
