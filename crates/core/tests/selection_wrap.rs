//! Typing an opening quote over a selection wraps it instead of replacing it (iteration 81,
//! item 9). The adapter owns the edit, so the wrap, the retained selection and the single undo
//! entry are all pinned here rather than through a window.

use inkvault_core::{SourceOffset, document::EditorAdapter};

const SOURCE: &str = "Hello world";

fn selecting(start: usize, end: usize) -> EditorAdapter {
    let mut editor = EditorAdapter::new(SOURCE);
    editor
        .select(SourceOffset(start), SourceOffset(end))
        .expect("the selection is inside the source");
    editor
}

#[test]
fn a_quote_over_a_selection_wraps_it_and_keeps_it_selected() {
    let mut editor = selecting(0, 5);
    let outcome = editor
        .wrap_selection_with_pair("\"", "\"")
        .expect("the edit lands")
        .expect("there was a selection to wrap");

    assert_eq!(editor.source(), "\"Hello\" world");
    assert_eq!(outcome.old_range, SourceOffset(0)..SourceOffset(5));
    assert_eq!(outcome.new_range, SourceOffset(0)..SourceOffset(7));
    // The selected word stays selected — the same shape as `Cmd+B`, so a second gesture can
    // build on the first instead of landing at the end of the wrapped text.
    assert_eq!(
        editor.selection(),
        Some((SourceOffset(1), SourceOffset(6))),
        "the wrapped word must stay selected"
    );
}

#[test]
fn a_typographic_pair_uses_its_own_closing_character() {
    let mut editor = selecting(6, 11);
    editor
        .wrap_selection_with_pair("\u{00ab}", "\u{00bb}")
        .expect("the edit lands")
        .expect("there was a selection to wrap");

    assert_eq!(editor.source(), "Hello \u{00ab}world\u{00bb}");
    // Offsets are bytes, and the guillemet is two of them — the selection must skip the whole
    // opening character, not one byte of it.
    assert_eq!(
        editor.selection(),
        Some((SourceOffset(8), SourceOffset(13)))
    );
}

#[test]
fn the_wrap_is_one_undo_entry_that_restores_the_selection_text() {
    let mut editor = selecting(0, 5);
    editor
        .wrap_selection_with_pair("\"", "\"")
        .expect("the edit lands")
        .expect("there was a selection to wrap");

    assert!(editor.undo(), "one wrap means one undo entry");
    assert_eq!(editor.source(), SOURCE);
    assert!(
        !editor.undo(),
        "there is nothing behind a single wrap to undo"
    );
}

#[test]
fn a_backwards_selection_wraps_the_same_range() {
    let mut editor = selecting(5, 0);
    editor
        .wrap_selection_with_pair("\"", "\"")
        .expect("the edit lands")
        .expect("there was a selection to wrap");

    assert_eq!(editor.source(), "\"Hello\" world");
    assert_eq!(editor.selection(), Some((SourceOffset(1), SourceOffset(6))));
}

#[test]
fn a_collapsed_caret_does_not_wrap_and_changes_nothing() {
    let mut editor = selecting(3, 3);
    assert!(
        editor
            .wrap_selection_with_pair("\"", "\"")
            .expect("no error")
            .is_none(),
        "a collapsed caret has nothing to wrap"
    );
    assert_eq!(editor.source(), SOURCE);
    assert!(
        !editor.undo(),
        "a refused wrap must not leave an undo entry behind"
    );
}
