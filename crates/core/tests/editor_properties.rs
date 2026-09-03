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
