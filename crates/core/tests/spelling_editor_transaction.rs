//! The minimal guard replacement, its refusals, its single undo entry, and its compatibility with the
//! existing rebase path (handbook §8.2, SP2 gate; named tests from §15.3 "Редактор").

use inkvault_core::{
    FileId, SourceOffset, VaultRelativePath,
    document::{DecodedText, Document, EditorAdapter, GuardedEdit, LineEnding, RangedEditError},
    save::{ContentFingerprint, SaveState},
};

/// The handbook's flagship sentence, with the typo in place.
const SOURCE: &str = "Я использую json тчерез ";

fn guarded(start: usize, end: usize, replacement: &str) -> GuardedEdit {
    GuardedEdit {
        range: SourceOffset(start)..SourceOffset(end),
        expected: SOURCE[start..end].to_owned(),
        replacement: replacement.to_owned(),
    }
}

fn document() -> Document {
    Document::from_decoded(
        FileId(1),
        VaultRelativePath("note.md".into()),
        Some(std::path::PathBuf::from("note.md")),
        DecodedText {
            text: SOURCE.into(),
            line_ending: LineEnding::Lf,
            had_utf8_bom: false,
        },
        ContentFingerprint::from_bytes(SOURCE.as_bytes()),
        inkvault_core::vault::storage::StorageVersion::Plain(ContentFingerprint::from_bytes(
            SOURCE.as_bytes(),
        )),
    )
}

#[test]
fn ranged_edit_round_trips_with_single_undo_entry() {
    let mut editor = EditorAdapter::new(SOURCE);
    let edit = guarded(27, 39, "через");
    let outcome = editor
        .apply_ranged_edits_as_transaction(&[edit])
        .expect("the guards match")
        .expect("the text changes");
    assert_eq!(editor.source(), "Я использую json через ");
    assert_eq!(outcome.old_range, SourceOffset(27)..SourceOffset(39));
    assert_eq!(outcome.new_range, SourceOffset(27)..SourceOffset(37));

    // G11: one undo restores the text byte for byte, and there is nothing behind it.
    assert!(editor.undo());
    assert_eq!(editor.source(), SOURCE);
    assert!(
        !editor.undo(),
        "one transaction means exactly one undo entry"
    );
}

#[test]
fn ranged_edit_refuses_guard_mismatch_without_change() {
    let mut editor = EditorAdapter::new(SOURCE);
    let edit = GuardedEdit {
        range: SourceOffset(27)..SourceOffset(39),
        // What the text *would* have been had it already been corrected.
        expected: "через".to_owned(),
        replacement: "через".to_owned(),
    };
    assert_eq!(
        editor
            .apply_ranged_edits_as_transaction(&[edit])
            .unwrap_err(),
        RangedEditError::GuardMismatch { index: 0 }
    );
    assert_eq!(editor.source(), SOURCE);
    assert!(!editor.undo(), "a refusal must not push an undo entry");
}

#[test]
fn ranged_edit_refuses_during_composition_before_any_change() {
    let mut editor = EditorAdapter::new(SOURCE);
    // A composition opened after the window leaves the window's own bytes where they were.
    editor
        .replace_composing(40..40, "x")
        .expect("a composition may open");
    let during = editor.source();
    assert!(editor.is_composing());
    assert_eq!(
        editor
            .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
            .unwrap_err(),
        RangedEditError::CompositionActive
    );
    // The composition is left open and the buffer is exactly what the composition produced.
    assert!(editor.is_composing());
    assert_eq!(editor.source(), during);
}

#[test]
fn ranged_edit_refuses_empty_and_unordered_lists() {
    let mut editor = EditorAdapter::new(SOURCE);
    assert_eq!(
        editor.apply_ranged_edits_as_transaction(&[]).unwrap_err(),
        RangedEditError::Empty
    );
    let later = guarded(27, 39, "через");
    let earlier = guarded(0, 2, "я");
    assert_eq!(
        editor
            .apply_ranged_edits_as_transaction(&[later, earlier])
            .unwrap_err(),
        RangedEditError::Unordered
    );
    assert_eq!(editor.source(), SOURCE);
}

#[test]
fn ranged_edit_refuses_a_split_character_boundary() {
    let mut editor = EditorAdapter::new(SOURCE);
    // Byte 28 is inside the two-byte `т`.
    let edit = GuardedEdit {
        range: SourceOffset(28)..SourceOffset(39),
        expected: String::new(),
        replacement: "через".to_owned(),
    };
    assert_eq!(
        editor
            .apply_ranged_edits_as_transaction(&[edit])
            .unwrap_err(),
        RangedEditError::InvalidBoundary { index: 0 }
    );
    assert_eq!(editor.source(), SOURCE);
}

#[test]
fn ranged_edit_keeps_caret_outside_span() {
    let mut editor = EditorAdapter::new(SOURCE);
    // A caret at the very start of the document is outside the window and must not move.
    editor.set_cursor(SourceOffset(0), false).expect("in range");
    editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
        .expect("applied");
    assert_eq!(editor.cursor_offset(), SourceOffset(0));

    // A caret after the window keeps its distance from the replaced text's end.
    let mut editor = EditorAdapter::new(SOURCE);
    editor
        .set_cursor(SourceOffset(40), false)
        .expect("in range");
    editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
        .expect("applied");
    assert_eq!(
        editor.cursor_offset(),
        SourceOffset(38),
        "40 - (39 - 27) + (37 - 27)"
    );

    // A caret inside the window moves to the end of the replacement (handbook §5.2.1).
    let mut editor = EditorAdapter::new(SOURCE);
    editor
        .set_cursor(SourceOffset(31), false)
        .expect("in range");
    editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
        .expect("applied");
    assert_eq!(editor.cursor_offset(), SourceOffset(37));
}

#[test]
fn ranged_edit_produces_rebase_compatible_delta() {
    let mut editor = EditorAdapter::new(SOURCE);
    let before = editor.revision();
    let outcome = editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
        .expect("applied")
        .expect("changed");

    // The three facts `rebase_source_ranges_after_edit` reads: the replaced span, the span that
    // replaced it, and a revision exactly one past the one the ranges were captured at.
    assert_eq!(outcome.old_range, SourceOffset(27)..SourceOffset(39));
    assert_eq!(outcome.new_range, SourceOffset(27)..SourceOffset(37));
    assert_eq!(outcome.revision.0, before.0 + 1);
    let shift = outcome.new_range.end.0 as isize - outcome.old_range.end.0 as isize;
    assert_eq!(shift, -2);

    // A range entirely before the window survives with no arithmetic at all, which is the whole
    // reason the span is minimal: with a whole-document replacement it would have been dropped.
    let highlight = SourceOffset(0)..SourceOffset(22);
    assert!(highlight.end.0 <= outcome.old_range.start.0);
    assert_eq!(
        &editor.source()[highlight.start.0..highlight.end.0],
        "Я использую "
    );
}

#[test]
fn ranged_edit_marks_document_dirty_through_regular_pipeline() {
    let mut document = document();
    assert!(matches!(document.disk.save_state, SaveState::Clean));
    let outcome = document
        .editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "через")])
        .expect("applied")
        .expect("changed");
    // The caller's half of the contract: an accepted correction is an ordinary edit, so it goes
    // through `mark_edited` and lands as `Dirty` at the new revision.
    document.mark_edited();
    assert_eq!(document.editor.revision(), outcome.revision);
    assert!(matches!(
        document.disk.save_state,
        SaveState::Dirty { revision } if revision == outcome.revision
    ));
    assert_eq!(document.editor.source(), "Я использую json через ");
}

#[test]
fn a_multi_change_transaction_is_still_one_undo_entry() {
    let source = "тчерез долджны ";
    let mut editor = EditorAdapter::new(source);
    let edits = [
        GuardedEdit {
            range: SourceOffset(0)..SourceOffset(12),
            expected: "тчерез".to_owned(),
            replacement: "через".to_owned(),
        },
        GuardedEdit {
            range: SourceOffset(13)..SourceOffset(27),
            expected: "долджны".to_owned(),
            replacement: "должны".to_owned(),
        },
    ];
    let outcome = editor
        .apply_ranged_edits_as_transaction(&edits)
        .expect("applied")
        .expect("changed");
    assert_eq!(editor.source(), "через должны ");
    // The span covers both changes and the gap between them, which is what makes the undo atomic.
    assert_eq!(outcome.old_range, SourceOffset(0)..SourceOffset(27));
    assert_eq!(outcome.new_range, SourceOffset(0)..SourceOffset(23));
    assert!(editor.undo());
    assert_eq!(editor.source(), source);
    assert!(!editor.undo());
}

/// Iteration 73: the reader typed a space, the engine corrected on it, and `Cmd+Z` has to take the
/// **correction** back and leave the space where the reader put it.
///
/// This is the layer the reader reported as broken ("cmd+z removes the space"). It is worth a test
/// rather than an argument because the two edits are one keystroke apart and the undo stack is the
/// only thing that can tell them apart. Simplenote's own rule is the same in spirit:
/// `NSTextView.registerUndoCheckpointAndPerform` wraps an automatic transformation in its own undo
/// group instead of folding it into the typing that triggered it, so undoing takes the
/// transformation back without taking the reader's keystroke with it.
#[test]
fn undoing_a_correction_leaves_the_space_the_reader_typed() {
    let mut editor = EditorAdapter::new("тчерез");
    // The trigger keystroke, as the platform input handler lands it: its own edit, its own undo.
    editor.replace(12..12, " ").expect("the space");
    editor
        .set_cursor(SourceOffset(13), false)
        .expect("in range");
    assert_eq!(editor.source(), "тчерез ");

    editor
        .apply_ranged_edits_as_transaction(&[GuardedEdit {
            range: SourceOffset(0)..SourceOffset(12),
            expected: "тчерез".to_owned(),
            replacement: "через".to_owned(),
        }])
        .expect("applied")
        .expect("changed");
    assert_eq!(editor.source(), "через ");

    // One Cmd+Z: the correction, and only the correction.
    assert!(editor.undo());
    assert_eq!(
        editor.source(),
        "тчерез ",
        "cmd+z must take the correction back, not the space the reader typed"
    );
    assert_eq!(
        editor.cursor_offset(),
        SourceOffset(13),
        "and it must not move the caret"
    );
    // A second Cmd+Z is the reader's own keystroke, which is theirs to undo.
    assert!(editor.undo());
    assert_eq!(editor.source(), "тчерез");
    assert!(!editor.undo());
}

#[test]
fn a_transaction_that_changes_nothing_is_not_an_edit() {
    let mut editor = EditorAdapter::new(SOURCE);
    let outcome = editor
        .apply_ranged_edits_as_transaction(&[guarded(27, 39, "тчерез")])
        .expect("the guard matches");
    assert!(outcome.is_none());
    assert_eq!(editor.source(), SOURCE);
    assert!(!editor.undo());
}
