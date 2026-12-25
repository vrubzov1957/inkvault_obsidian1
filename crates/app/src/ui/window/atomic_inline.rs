//! A picture is one object for every gesture that can reach it (iteration 110, item 1).
//!
//! The reader's report: a `Backspace` after a collapsed `![alt](target)` removed **one byte**, so a
//! file image lost a `)` and a base64 payload lost a character of its header — and the line stopped
//! being an image. What was left was a megabyte of text on one logical line, which cannot wrap where
//! the picture did, so the frame rate fell with it. The gesture and the thing on screen disagreed:
//! one arrow-key press, one glyph, one picture — but a deletion that took one byte of it.
//!
//! The rule is the one the table already states for `<br>` and `\|` ([`super::table_keys::
//! table_atomic_span`]): a construct drawn as one object is deleted and stepped over as one object.
//! Images get the same rule from the projection's own `VisualRun::Image`, whose `source` span is the
//! whole construct — so a base64 payload is deleted by its span, never by its bytes.
//!
//! Two gestures, one function each:
//!
//! * **Delete** ([`image_delete_span`]) — a caret touching a construct (from either side, or inside
//!   it) names the whole construct; a selection that **intersects** a construct grows to cover it
//!   wholly. A selection that merely ends where the construct begins does not touch it, because a
//!   reader who selected the words before a picture did not select the picture.
//! * **Step** ([`image_step_target`]) — one arrow key crosses the construct instead of walking into
//!   its payload. Without this a `Right` inside a base64 line moved the caret one invisible byte and
//!   the next keystroke typed into the payload.
//!
//! Both are pure and tested over a real projection; the window owns the edit and the undo record.

use super::*;

/// The `VisualRun::Image` spans of one block, in source order.
fn image_spans_in(block: &inkvault_core::display_map::VisualBlock) -> Vec<Range<SourceOffset>> {
    block
        .runs
        .iter()
        .filter_map(|run| match run {
            inkvault_core::display_map::VisualRun::Image { source, .. } => Some(source.clone()),
            _ => None,
        })
        .collect()
}

/// The block whose source covers `caret`, or the last one when the caret sits past every block.
///
/// The same lookup `table_atomic_span` uses: the projection's blocks are ordered by source, so this
/// is one binary search and no scan of the document.
fn block_index_at(map: &DisplayMap, caret: usize) -> usize {
    map.blocks
        .partition_point(|block| block.source.end.0 <= caret)
        .min(map.blocks.len().saturating_sub(1))
}

/// The construct a caret touches, in the direction the key works.
///
/// Two blocks are asked, not one: a caret at the very end of a line is at the **start** of the next
/// block as far as `partition_point` is concerned, so the picture that ends exactly at the caret
/// lives in the block before it. The direction decides which of the two answers first — `Delete`
/// wants the construct that starts at the caret, `Backspace` the one that ends there.
///
/// `forward` is the key's direction, not the caret's: `Delete` removes the construct starting at the
/// caret, `Backspace` the one ending at it. A caret **inside** a construct answers in both
/// directions, because a click on a picture resolves to a byte of its source and leaving that state
/// alone would let the next keystroke split the construct.
fn image_span_at(map: &DisplayMap, caret: usize, forward: bool) -> Option<Range<SourceOffset>> {
    let index = block_index_at(map, caret);
    let before = index.saturating_sub(1);
    let order = if forward {
        [index, before]
    } else {
        [before, index]
    };
    order.into_iter().find_map(|index| {
        let block = map.blocks.get(index)?;
        image_spans_in(block).into_iter().find(|span| {
            if forward {
                span.start.0 <= caret && caret < span.end.0
            } else {
                span.start.0 < caret && caret <= span.end.0
            }
        })
    })
}

/// The blocks whose source intersects `[from, to)`.
fn blocks_overlapping(
    map: &DisplayMap,
    from: usize,
    to: usize,
) -> impl Iterator<Item = &inkvault_core::display_map::VisualBlock> {
    let first = map
        .blocks
        .partition_point(|block| block.source.end.0 <= from);
    map.blocks[first..]
        .iter()
        .take_while(move |block| block.source.start.0 < to)
}

/// The source range a delete gesture must remove, when it touches a picture.
///
/// `selection` is the editor's anchor/head pair, in either order. A non-empty selection answers for
/// the whole gesture — the union of the selection and every construct it intersects — because the
/// reader asked for everything between the two ends, and half a picture is not a thing that exists.
///
/// `None` means "no picture here": the caller's ordinary grapheme deletion is the right answer.
#[must_use]
pub(super) fn image_delete_span(
    map: &DisplayMap,
    selection: Option<(SourceOffset, SourceOffset)>,
    caret: SourceOffset,
    forward: bool,
) -> Option<Range<SourceOffset>> {
    let Some((anchor, head)) = selection.filter(|(anchor, head)| anchor != head) else {
        return image_span_at(map, caret.0, forward);
    };
    let (from, to) = (anchor.0.min(head.0), anchor.0.max(head.0));
    let mut start = from;
    let mut end = to;
    let mut touched = false;
    for block in blocks_overlapping(map, from, to) {
        for span in image_spans_in(block) {
            // Strict on both sides: a selection that ends exactly where the picture starts is a
            // selection of the text before it.
            if span.start.0 < to && from < span.end.0 {
                start = start.min(span.start.0);
                end = end.max(span.end.0);
                touched = true;
            }
        }
    }
    touched.then_some(SourceOffset(start)..SourceOffset(end))
}

/// Where one arrow key lands when the caret is touching a picture.
///
/// Forward lands on the construct's end, backward on its start, so a caret can never come to rest
/// inside a payload it cannot see. `None` means the key is an ordinary grapheme step.
#[must_use]
pub(super) fn image_step_target(
    map: &DisplayMap,
    caret: SourceOffset,
    forward: bool,
) -> Option<SourceOffset> {
    let span = image_span_at(map, caret.0, forward)?;
    Some(if forward { span.end } else { span.start })
}

/// The window half: the rule above is pure, this is the half that owns the editor.
impl WorkspaceWindow {
    /// Delete the whole picture the gesture touches, if there is one.
    ///
    /// Asked ahead of the generic grapheme arms in `on_key_down`, because those are exactly the ones
    /// that work a byte at a time. Returns whether the picture took the key.
    pub(super) fn image_atomic_delete(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        if self.editor_is_read_only() {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(span) = self.image_atomic_span(forward) else {
            return false;
        };
        let outcome = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return false;
            };
            let Ok(outcome) = document.editor.replace(span.start.0..span.end.0, "") else {
                return false;
            };
            document.mark_edited();
            outcome
        };
        self.platform_edit_applied(document_id, &outcome, cx);
        true
    }

    /// Step the caret over a collapsed picture as one unit.
    ///
    /// The same rule as [`Self::image_atomic_delete`], for the arrows: a caret that lands *inside* a
    /// base64 payload is a caret in bytes nobody can see, and the next character typed there would
    /// make the picture stop being a picture. With a selection open the arrows collapse it instead,
    /// so this declines and lets the ordinary move do that.
    pub(super) fn image_atomic_step(&mut self, forward: bool, extend: bool) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        if self
            .vault
            .documents
            .get(&document_id)
            .and_then(|document| document.editor.selection())
            .is_some_and(|(anchor, head)| anchor != head)
        {
            return false;
        }
        let Some(target) = self.vault.documents.get(&document_id).and_then(|document| {
            let caret = document.editor.cursor_offset();
            self.editor
                .current_projection()
                .and_then(|map| image_step_target(map, caret, forward))
        }) else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if document.editor.set_cursor(target, extend).is_err() {
            return false;
        }
        self.vertical_caret_x = None;
        self.vertical_caret_column = None;
        self.sync_reveal_to_active_cursor();
        self.ensure_active_caret_visible();
        true
    }

    /// The span this gesture would remove, from the projection on screen.
    fn image_atomic_span(&self, forward: bool) -> Option<Range<SourceOffset>> {
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let caret = document.editor.cursor_offset();
        let selection = document.editor.selection();
        let map = self.editor.current_projection()?;
        image_delete_span(map, selection, caret, forward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::Revision;
    use inkvault_core::display_map::build_display_map_with_source_mode;

    fn map(source: &str) -> DisplayMap {
        build_display_map_with_source_mode(source, Revision(1), usize::MAX, None, false)
    }

    /// The same document read as source: no picture is rendered, so nothing is atomic.
    fn source_map(source: &str) -> DisplayMap {
        build_display_map_with_source_mode(source, Revision(1), usize::MAX, None, true)
    }

    fn at(source: &str, needle: &str) -> SourceOffset {
        SourceOffset(source.find(needle).expect("needle"))
    }

    /// A payload long enough that a per-byte scan would be obvious in the assertion, and shaped like
    /// a real one: `data:image/png;base64,` followed by the alphabet.
    fn payload(len: usize) -> String {
        let body = "iVBORw0KGgoAAAANSUhEUg".repeat(len / 22 + 1);
        format!("data:image/png;base64,{}", &body[..len])
    }

    fn document() -> String {
        format!(
            "# Pictures\n\nintro text\n\n![portrait](media/portrait.png)\n\n![shot]({})\n\ntail\n",
            payload(600)
        )
    }

    /// The construct's own bytes, so a test can name the range it expects without recomputing it.
    fn construct(source: &str, needle: &str) -> Range<SourceOffset> {
        let start = source.find(needle).expect("construct");
        let rest = &source[start..];
        let end = rest.find(')').expect("closing paren") + start + 1;
        SourceOffset(start)..SourceOffset(end)
    }

    #[test]
    fn a_backspace_after_a_picture_removes_the_whole_construct() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        let span = image_delete_span(&map(&source), None, picture.end, false)
            .expect("the caret is at the picture's end");
        assert_eq!(span, picture);
        assert_eq!(
            &source[span.start.0..span.end.0],
            "![portrait](media/portrait.png)"
        );
    }

    #[test]
    fn a_backspace_after_a_base64_picture_removes_the_payload_whole() {
        let source = document();
        let picture = construct(&source, "![shot]");
        let span = image_delete_span(&map(&source), None, picture.end, false)
            .expect("the caret is at the payload's end");
        assert_eq!(
            span, picture,
            "the whole base64 construct, not one byte of it"
        );
        assert!(
            span.end.0 - span.start.0 > 600,
            "the payload is inside the span"
        );
    }

    #[test]
    fn a_caret_inside_the_payload_deletes_the_construct_in_both_directions() {
        let source = document();
        let picture = construct(&source, "![shot]");
        // A caret well inside the base64 body: a click on the picture resolves here.
        let inside = SourceOffset(picture.start.0 + 40);
        assert_eq!(
            image_delete_span(&map(&source), None, inside, false),
            Some(picture.clone()),
            "Backspace from inside the payload"
        );
        assert_eq!(
            image_delete_span(&map(&source), None, inside, true),
            Some(picture),
            "Delete from inside the payload"
        );
    }

    #[test]
    fn a_forward_delete_at_the_picture_start_removes_it_whole() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        assert_eq!(
            image_delete_span(&map(&source), None, picture.start, true),
            Some(picture)
        );
    }

    #[test]
    fn a_selection_over_half_a_picture_deletes_the_picture_whole() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        // Two bytes into the construct, four bytes long: the mouse selected part of `![po`.
        let selection = (
            SourceOffset(picture.start.0 + 2),
            SourceOffset(picture.start.0 + 6),
        );
        assert_eq!(
            image_delete_span(
                &map(&source),
                Some(selection),
                SourceOffset(picture.start.0 + 2),
                false
            ),
            Some(picture)
        );
    }

    #[test]
    fn a_selection_that_covers_a_picture_and_text_deletes_both() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        let selection = (at(&source, "intro"), SourceOffset(picture.start.0 + 3));
        let span = image_delete_span(&map(&source), Some(selection), selection.0, false)
            .expect("the selection touches the picture");
        assert_eq!(span.start, at(&source, "intro"));
        assert_eq!(span.end, picture.end, "the picture is taken whole");
        assert_eq!(
            &source[span.start.0..span.end.0],
            "intro text\n\n![portrait](media/portrait.png)"
        );
    }

    #[test]
    fn a_selection_ending_where_the_picture_begins_does_not_touch_it() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        let selection = (at(&source, "intro"), picture.start);
        assert_eq!(
            image_delete_span(&map(&source), Some(selection), picture.start, false),
            None,
            "selecting the words before a picture is not selecting the picture"
        );
    }

    #[test]
    fn an_inline_picture_between_words_is_one_construct() {
        let source = "before ![a](b.png) after\n";
        let picture = construct(source, "![a]");
        let span = image_delete_span(&map(source), None, picture.end, false).expect("a construct");
        assert_eq!(span, picture);
        let selection = (
            SourceOffset(picture.start.0 + 1),
            SourceOffset(picture.start.0 + 2),
        );
        assert_eq!(
            image_delete_span(&map(source), Some(selection), selection.0, false),
            Some(picture),
            "a partial selection of an inline picture still takes the whole picture"
        );
    }

    #[test]
    fn two_pictures_are_two_constructs() {
        let source = "![](a.png) ![](b.png)\n";
        let first = construct(source, "![](a");
        let second = construct(source, "![](b");
        assert_eq!(
            image_delete_span(&map(source), None, first.end, false),
            Some(first.clone()),
            "the caret at the first picture's end names only the first"
        );
        // A selection over both takes both, in one span: the reader selected one thing.
        let selection = (
            SourceOffset(first.start.0 + 1),
            SourceOffset(second.start.0 + 1),
        );
        assert_eq!(
            image_delete_span(&map(source), Some(selection), selection.0, false),
            Some(first.start..second.end)
        );
    }

    #[test]
    fn source_mode_has_no_atomic_picture() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        assert_eq!(
            image_delete_span(&source_map(&source), None, picture.end, false),
            None,
            "reading the document as source shows the bytes, so they are ordinary text"
        );
    }

    #[test]
    fn text_beside_a_picture_is_still_deleted_by_the_grapheme() {
        let source = document();
        let picture = construct(&source, "![portrait]");
        assert_eq!(
            image_delete_span(&map(&source), None, SourceOffset(picture.end.0 + 1), false),
            None,
            "one byte past the construct is the newline, not the picture"
        );
        assert_eq!(
            image_delete_span(
                &map(&source),
                None,
                SourceOffset(picture.start.0 - 1),
                false
            ),
            None,
            "the byte before the construct belongs to the paragraph"
        );
    }

    #[test]
    fn a_picture_is_stepped_over_as_one_unit() {
        let source = document();
        let picture = construct(&source, "![shot]");
        assert_eq!(
            image_step_target(&map(&source), picture.start, true),
            Some(picture.end),
            "Right from the start lands after the payload, not inside it"
        );
        assert_eq!(
            image_step_target(&map(&source), picture.end, false),
            Some(picture.start),
            "Left from the end lands before the construct"
        );
        assert_eq!(
            image_step_target(&map(&source), picture.end, true),
            None,
            "the key past the construct is an ordinary step"
        );
        assert_eq!(
            image_step_target(&map(&source), picture.start, false),
            None,
            "and so is the key before it"
        );
    }

    /// Iteration 129, item 2: a wikilink embed is one atomic picture for the arrow keys too.
    /// Left from past the closing `]]` lands at the start of the construct (the start of the line),
    /// and Right from the start crosses the whole embed instead of walking into its target.
    #[test]
    fn a_wikilink_embed_is_stepped_over_as_one_unit() {
        let source = "intro\n![[media/photo.svg]]\ntail\n";
        let start = at(source, "![[");
        let end = SourceOffset(at(source, "]]").0 + 2);
        let map = map(source);
        assert_eq!(
            image_step_target(&map, end, false),
            Some(start),
            "Left from the right edge of the picture lands at its left edge"
        );
        assert_eq!(
            image_step_target(&map, start, true),
            Some(end),
            "Right from the left edge crosses the whole embed"
        );
        assert_eq!(
            image_step_target(&map, end, true),
            None,
            "a key past the embed is an ordinary step"
        );
    }

    #[test]
    fn a_caret_before_a_picture_steps_over_it_but_a_selection_does_not() {
        // The two gestures answer different questions, and this pins the boundary: the step moves a
        // caret and never grows a selection, while the delete rule takes the union of the selection
        // and the construct it touches.
        let source = document();
        let picture = construct(&source, "![portrait]");
        assert_eq!(
            image_step_target(&map(&source), picture.start, true),
            Some(picture.end)
        );
        assert_eq!(
            image_delete_span(&map(&source), None, picture.start, true),
            Some(picture.clone())
        );
        let selection = (
            SourceOffset(picture.start.0 + 1),
            SourceOffset(picture.start.0 + 3),
        );
        assert_eq!(
            image_delete_span(&map(&source), Some(selection), selection.0, false),
            Some(picture)
        );
    }
}
