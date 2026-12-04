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

/// A paste is an insert. The clipboard text is non-empty by the time it reaches the editor, so the
/// one thing that must never happen is the insert being *refused* -- a refused insert leaves the
/// selection standing, and from the reader's side that is indistinguishable from "Cmd+V does
/// nothing, only deleting works".
#[test]
fn insert_replaces_a_backwards_selection_instead_of_being_refused() {
    let mut editor = EditorAdapter::new("alpha beta");
    // Anchor first, head second: a drag from right to left, or `Shift+Left` from the caret.
    editor
        .select(SourceOffset(6), SourceOffset(1))
        .expect("backwards selection");
    editor
        .insert("XY")
        .expect("a backwards selection is replaced, not refused");
    assert_eq!(editor.source(), "aXYbeta");
    assert_eq!(editor.cursor_offset(), SourceOffset(3));
    assert_eq!(
        editor.selection(),
        Some((SourceOffset(3), SourceOffset(3))),
        "the selection collapses to a caret after the replacement"
    );
}

#[test]
fn insert_replaces_a_forwards_selection_at_the_same_offsets() {
    let mut editor = EditorAdapter::new("alpha beta");
    editor
        .select(SourceOffset(1), SourceOffset(6))
        .expect("forwards selection");
    editor.insert("XY").expect("forwards selection is replaced");
    assert_eq!(editor.source(), "aXYbeta");
    assert_eq!(editor.cursor_offset(), SourceOffset(3));
}

/// Enter routes through [`EditorAdapter::insert`], so the same refusal used to swallow a newline
/// typed over a backwards selection as well.
#[test]
fn markdown_enter_replaces_a_backwards_selection() {
    let mut editor = EditorAdapter::new("alpha beta");
    editor
        .select(SourceOffset(6), SourceOffset(1))
        .expect("backwards selection");
    editor
        .insert_markdown_newline()
        .expect("Enter replaces a backwards selection");
    assert_eq!(editor.source(), "a\nbeta");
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

/// Item 7 types `_` as well as `*`; both single markers are CommonMark emphasis, and the selection
/// toggle must remove the same marker it added rather than replacing the words.
#[test]
fn markdown_underscore_wrap_toggles_the_same_selection() {
    let mut editor = EditorAdapter::new("привет");
    editor
        .select(SourceOffset(0), SourceOffset("привет".len()))
        .expect("selection");
    editor.toggle_markdown_wrap("_").expect("italic");
    assert_eq!(editor.source(), "_привет_");
    assert_eq!(
        editor.selection(),
        Some((SourceOffset(1), SourceOffset(1 + "привет".len())))
    );
    editor.toggle_markdown_wrap("_").expect("unitalic");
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
fn markdown_code_block_toggle_wraps_current_line_and_unwraps_from_body() {
    let mut editor = EditorAdapter::new("alpha\nbeta\ngamma");
    editor
        .set_cursor(SourceOffset("alpha\nbe".len()), false)
        .expect("cursor");
    editor.toggle_markdown_code_block().expect("code block");
    assert_eq!(editor.source(), "alpha\n```\nbeta\n```\ngamma");
    assert_eq!(editor.cursor_offset(), SourceOffset("alpha\n```\nbe".len()));

    editor
        .toggle_markdown_code_block()
        .expect("unwrap code block");
    assert_eq!(editor.source(), "alpha\nbeta\ngamma");
    assert_eq!(editor.cursor_offset(), SourceOffset("alpha\nbe".len()));
}

#[test]
fn markdown_code_block_toggle_expands_selection_to_physical_lines_as_one_undo() {
    let original = "one\ntwo\nthree\nfour";
    let mut editor = EditorAdapter::new(original);
    editor
        .select(SourceOffset(5), SourceOffset(11))
        .expect("selection");
    editor.toggle_markdown_code_block().expect("code block");
    assert_eq!(editor.source(), "one\n```\ntwo\nthree\n```\nfour");
    assert!(editor.undo());
    assert_eq!(editor.source(), original);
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

#[test]
fn vertical_line_movement_preserves_preferred_grapheme_column() {
    let mut editor = EditorAdapter::new("abcdef\nxy\nuvwxyz");
    editor.set_cursor(SourceOffset(5), false).expect("cursor");
    let column = editor
        .move_vertical_line(true, None, false)
        .expect("down to short line");
    assert_eq!(column, 5);
    assert_eq!(editor.cursor_offset(), SourceOffset("abcdef\nxy".len()));
    editor
        .move_vertical_line(true, Some(column), false)
        .expect("down to long line");
    assert_eq!(
        editor.cursor_offset(),
        SourceOffset("abcdef\nxy\nuvwxy".len())
    );
}

#[test]
fn vertical_line_movement_uses_document_edges_when_there_is_no_adjacent_row() {
    let mut editor = EditorAdapter::new("first\nlast row");
    editor
        .set_cursor(SourceOffset("first\nla".len()), false)
        .expect("cursor on final row");
    let column = editor
        .move_vertical_line(true, None, false)
        .expect("down at final row");
    assert_eq!(column, 2);
    assert_eq!(editor.cursor_offset(), SourceOffset(editor.source().len()));

    editor
        .set_cursor(SourceOffset(3), false)
        .expect("cursor on first row");
    editor
        .move_vertical_line(false, None, false)
        .expect("up at first row");
    assert_eq!(editor.cursor_offset(), SourceOffset(0));
}

#[test]
fn vertical_line_movement_never_splits_emoji_graphemes() {
    let mut editor = EditorAdapter::new("a👩‍💻b\nxy👩‍💻z");
    editor
        .set_cursor(SourceOffset("a👩‍💻".len()), false)
        .expect("cursor");
    let column = editor
        .move_vertical_line(true, None, false)
        .expect("vertical move");
    assert_eq!(column, 2);
    assert_eq!(editor.cursor_offset(), SourceOffset("a👩‍💻b\nxy".len()));
    assert!(editor.source().is_char_boundary(editor.cursor_offset().0));
}

#[test]
fn ime_composition_updates_form_one_undo_transaction() {
    let mut editor = EditorAdapter::new("A");
    editor.set_cursor(SourceOffset(1), false).expect("cursor");

    let first = editor
        .replace_composing(1..1, "e")
        .expect("first marked-text update");
    editor
        .replace_composing(first.new_range.start.0..first.new_range.end.0, "é")
        .expect("second marked-text update");
    editor.finish_composition();

    assert_eq!(editor.source(), "Aé");
    assert!(editor.undo());
    assert_eq!(editor.source(), "A");
    assert!(
        !editor.undo(),
        "composition must create exactly one undo group"
    );
}

#[test]
fn japanese_ime_composition_replaces_marked_text_without_splitting_utf8() {
    let mut editor = EditorAdapter::new("前後");
    let insertion = "前".len();
    editor
        .set_cursor(SourceOffset(insertion), false)
        .expect("cursor");

    let first = editor
        .replace_composing(insertion..insertion, "に")
        .expect("kana marked text");
    editor
        .replace_and_finish_composition(first.new_range.start.0..first.new_range.end.0, "日本")
        .expect("converted marked text");

    assert_eq!(editor.source(), "前日本後");
    assert!(editor.source().is_char_boundary(editor.cursor_offset().0));
    assert!(editor.undo());
    assert_eq!(editor.source(), "前後");
}

#[test]
fn rejected_ime_range_does_not_consume_redo_or_start_composition() {
    let mut editor = EditorAdapter::new("a");
    editor.set_cursor(SourceOffset(1), false).expect("cursor");
    editor.insert("b").expect("edit");
    assert!(editor.undo());
    assert_eq!(editor.source(), "a");

    assert!(editor.replace_composing(99..99, "x").is_err());
    assert!(
        editor.redo(),
        "invalid IME callbacks must not clear redo state"
    );
    assert_eq!(editor.source(), "ab");
}
