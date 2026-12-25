use super::spelling::inserted_text_closes_a_word;
use super::*;

/// Iteration 102, item 4e: a selection over a rendered table copies the **source** pipe table.
///
/// The renderer draws the cells and hides the pipes, but the selection is recorded in source bytes
/// (that is what the editor's caret model is), and the clipboard slices those bytes directly. This
/// pins the rule before someone "helpfully" switches copy to the projected text: dragging across a
/// table must yield Markdown that pastes back as a table.
#[test]
fn copying_a_selection_over_a_rendered_table_yields_markdown() {
    let source = "| Name | Count |\n| --- | --- |\n| Vault | 2 |";
    let range = editor_selection_source_range(Some((SourceOffset(0), SourceOffset(source.len()))))
        .expect("a dragged selection has a range");
    assert_eq!(&source[range.clone()], source);
    assert!(source[range].contains("| --- | --- |"));

    // Selecting one cell copies the cell's text and nothing invented around it.
    let name = source.find("Name").expect("cell");
    let range = editor_selection_source_range(Some((
        SourceOffset(name),
        SourceOffset(name + "Name".len()),
    )))
    .expect("a word selection has a range");
    assert_eq!(&source[range], "Name");

    assert_eq!(
        editor_selection_source_range(Some((SourceOffset(3), SourceOffset(3)))),
        None
    );
    assert_eq!(editor_selection_source_range(None), None);
}

/// A word is closed by a separator, and Enter inside a list is one.
///
/// The defect this asserts against: `insert_markdown_newline` writes the newline **and the next
/// item's marker** as a single edit, so the insert is `"\n- "` rather than `"\n"`. The rule used to
/// accept only exactly one non-alphanumeric character, so the last word of a bullet was never
/// corrected while the same word at the end of a plain line was (iteration 80, item 3).
#[test]
fn enter_in_a_list_closes_the_word_before_it() {
    // The one-character separators, which is what a space and a plain Enter are.
    assert!(inserted_text_closes_a_word(" "));
    assert!(inserted_text_closes_a_word("\n"));
    assert!(inserted_text_closes_a_word("\t"));
    assert!(inserted_text_closes_a_word("    "), "Tabs indent unit");
    // Enter in a list: the newline plus the next item marker, as one edit.
    assert!(inserted_text_closes_a_word("\n- "));
    assert!(inserted_text_closes_a_word("\n* "));
    assert!(inserted_text_closes_a_word("\n+ "));
    assert!(inserted_text_closes_a_word("\n1. "));
    // A paragraph break and an indented newline are boundaries too.
    assert!(inserted_text_closes_a_word("\n\n"));
    assert!(inserted_text_closes_a_word("\n    "));
    // Letters never close a word, however many arrive at once.
    assert!(!inserted_text_closes_a_word("a"));
    assert!(!inserted_text_closes_a_word("ab"));
    assert!(!inserted_text_closes_a_word("text"));
}

/// The find counter reads as a sentence, and it never names a hit the match set does not have.
#[test]
fn find_counter_reads_as_a_sentence_and_clamps_a_stale_index() {
    assert_eq!(find_count_label(0, 72), "1 of 72 matches");
    assert_eq!(find_count_label(71, 72), "72 of 72 matches");
    // One hit is still "1 of 1 match": the noun follows the total, not the position.
    assert_eq!(find_count_label(0, 1), "1 of 1 match");
    // Nothing found is a statement, not a zeroed fraction.
    assert_eq!(find_count_label(0, 0), "No matches");
    // An index left over from a larger match set clamps instead of naming a hit that is gone.
    assert_eq!(find_count_label(9, 3), "3 of 3 matches");
    // And the slash form is the defect this asserts against.
    assert!(!find_count_label(3, 20).contains('/'));
}

/// A page turn is one viewport less the overlap, and the overlap is the same distance on every
/// page — which is what keeps the last lines of the previous screen in view.
#[test]
fn a_page_step_is_one_viewport_less_the_overlap() {
    let viewport_height = 800.0;
    let overlap = PAGE_SCROLL_OVERLAP_LINES * 29.0;
    let viewport_bottom = 120.0 + viewport_height;
    let target = editor_page_target_y(viewport_bottom, viewport_height, overlap).unwrap();
    // Exactly `overlap` pixels of the previous screen stay on screen, whatever the viewport is.
    assert!((viewport_bottom - target - overlap).abs() < 0.001);
    // The step is a distance, so it is the same on every page: the arithmetic does not consult
    // the content at all.
    let step = viewport_height - overlap;
    let mut previous = target;
    for page in 1..6 {
        let bottom = viewport_bottom + step * page as f32;
        let target = editor_page_target_y(bottom, viewport_height, overlap).unwrap();
        assert!((bottom - target - overlap).abs() < 0.001);
        assert!((target - previous - step).abs() < 0.001);
        previous = target;
    }
    // A viewport the overlap would swallow has no step at all, rather than a negative one.
    assert_eq!(editor_page_target_y(100.0, 10.0, 29.0), None);
    assert_eq!(editor_page_target_y(100.0, 29.0, 29.0), None);
}

/// A stand-in for the virtual list: fixed-height blocks, and the item boxes the list would paint
/// at a given scroll position.
///
/// The geometry mirrors `List::prepaint_items`: the item at the scroll top is painted with its top
/// at `viewport_top - offset_in_item`, every following item sits immediately below it, and the
/// paint runs on until the viewport plus its overdraw is covered. A block's own vertical padding
/// is inside its item box, so the boxes here are the whole items.
struct PageSim {
    heights: Vec<f32>,
    viewport_top: f32,
    viewport_height: f32,
    overlap: f32,
}

impl PageSim {
    fn top_of(&self, index: usize) -> f32 {
        self.heights[..index.min(self.heights.len())].iter().sum()
    }

    /// The absolute content offset a `ListOffset` names — the only quantity that can be compared
    /// across turns, because an item index alone says nothing about how far the viewport moved.
    fn content(&self, offset: ListOffset) -> f32 {
        self.top_of(offset.item_ix) + f32::from(offset.offset_in_item)
    }

    /// The inverse of [`Self::content`]: the `ListOffset` that puts content offset `content` at
    /// the scroll top. Used to name a position the list has scrolled away from, which is what a
    /// frame captured before the last scroll is.
    fn offset_at(&self, content: f32) -> ListOffset {
        let content = content.max(0.0);
        let mut top = 0.0;
        for (index, height) in self.heights.iter().enumerate() {
            if top + height > content {
                return ListOffset {
                    item_ix: index,
                    offset_in_item: px(content - top),
                };
            }
            top += height;
        }
        ListOffset {
            item_ix: self.heights.len().saturating_sub(1),
            offset_in_item: px(0.0),
        }
    }

    fn rows(&self, snapshot: ListOffset) -> Vec<EditorPointerRowLayout> {
        let mut rows = Vec::new();
        let mut y = self.viewport_top - f32::from(snapshot.offset_in_item);
        let mut index = snapshot.item_ix;
        let paint_until = self.viewport_top + self.viewport_height + EDITOR_LIST_OVERDRAW_PX;
        while index < self.heights.len() && y < paint_until {
            rows.push(pointer_row(row_bounds(y, self.heights[index]), index));
            y += self.heights[index];
            index += 1;
        }
        rows
    }

    /// One page down, through the real functions, with `snapshot` the frame they are given.
    fn page_down(&self, current: ListOffset, snapshot: ListOffset) -> Option<ListOffset> {
        let viewport_bottom = self.viewport_top + self.viewport_height;
        let target_y = editor_page_target_y(viewport_bottom, self.viewport_height, self.overlap)?;
        editor_page_offset_for_y(
            &self.rows(snapshot),
            self.heights.len(),
            self.viewport_top,
            viewport_bottom,
            target_y,
            current,
        )
    }
}

fn page_sim() -> PageSim {
    // Seven different block heights, so a page essentially never lands on a block boundary — the
    // case where a boundary-snapping implementation would look correct.
    PageSim {
        heights: (0..400).map(|i| 18.0 + (i % 7) as f32 * 6.0).collect(),
        viewport_top: 100.0,
        viewport_height: 800.0,
        overlap: 58.0,
    }
}

/// How far behind the reader the frame a turn measures against can be, in pixels.
///
/// The rows cover the viewport plus the list's overdraw, so a frame captured up to that far above
/// the reader still holds the row for the block they are scrolled to, and the turn still names the
/// right place. The two non-zero entries are the ones the app actually produces: an animated page
/// turn covers about 30 % of a page in its first frame (the ease-out curve spends most of the
/// distance early), and a frame a whole turn old is what a skipped render would leave behind.
fn page_frame_lags(sim: &PageSim) -> [f32; 3] {
    let step = sim.viewport_height - sim.overlap;
    [0.0, 0.3 * step, step]
}

/// Five page downs move the viewport by exactly five steps, and five page ups return to the
/// origin — however old the frame each turn was measured against.
///
/// This is the assertion the reported drift fails, and it has to hold on two counts at once: each
/// turn moves the reader by the *same* distance, and the recorded chain is evenly spaced, so
/// walking the history back is the exact inverse of walking it forward.
///
/// The whole walk is repeated once per frame lag because a frame older than the reader's position
/// is the normal case, not an edge case. A step that is only correct while the frame happens to be
/// current is a step that drifts in the app — which is exactly the report.
#[test]
fn five_pages_down_and_five_pages_back_return_to_the_origin() {
    let sim = page_sim();
    let step = sim.viewport_height - sim.overlap;
    for missed in page_frame_lags(&sim) {
        let origin = ListOffset {
            item_ix: 0,
            offset_in_item: px(0.0),
        };
        let mut current = origin;
        // The page history: one entry per position the reader has been shown, oldest first.
        let mut history = vec![origin];
        for turn in 1..=5 {
            // The frame names where the content sat `missed` pixels above the reader.
            let frame = sim.offset_at(sim.content(current) - missed);
            let next = sim
                .page_down(current, frame)
                .unwrap_or_else(|| panic!("missed {missed} turn {turn} found no move"));
            let moved = sim.content(next) - sim.content(current);
            assert!(
                (moved - step).abs() < 0.001,
                "missed {missed} turn {turn} moved {moved}, expected {step}"
            );
            history.push(next);
            current = next;
        }
        for pair in history.windows(2) {
            let spacing = sim.content(pair[1]) - sim.content(pair[0]);
            assert!(
                (spacing - step).abs() < 0.001,
                "missed {missed}: remembered positions {spacing} apart, expected {step}"
            );
        }
        // Five page ups are five pops, and the last one is where the walk started.
        while history.len() > 1 {
            history.pop();
        }
        let landed = history[0];
        assert_eq!(landed.item_ix, origin.item_ix, "missed {missed}");
        assert!(
            (sim.content(landed) - sim.content(origin)).abs() < 0.001,
            "missed {missed}: five pages down and back did not return to the origin"
        );
    }
}

/// The overlap is a real distance on every page: the previous screen's bottom always ends up
/// exactly `overlap` pixels below the new screen's top, so the reader keeps the same two lines
/// every time instead of "one line, then none". Checked at every frame lag for the same reason as
/// the walk above — the overlap is a promise about the screen, not about the frame that measured
/// it.
#[test]
fn every_page_keeps_the_same_overlap() {
    let sim = page_sim();
    for missed in page_frame_lags(&sim) {
        let mut current = ListOffset {
            item_ix: 0,
            offset_in_item: px(0.0),
        };
        for turn in 1..=5 {
            let frame = sim.offset_at(sim.content(current) - missed);
            let next = sim
                .page_down(current, frame)
                .unwrap_or_else(|| panic!("missed {missed} turn {turn} found no move"));
            let previous_bottom = sim.content(current) + sim.viewport_height;
            let kept = previous_bottom - sim.content(next);
            assert!(
                (kept - sim.overlap).abs() < 0.001,
                "missed {missed} turn {turn} kept {kept}, expected {}",
                sim.overlap
            );
            current = next;
        }
    }
}

/// A page step names the same content position however old the frame it was measured against.
///
/// This is the contract the content-space arithmetic exists for, and it earns a test of its own
/// because it is the only thing standing between a page step and a compounding error. Comparing
/// the target y against the rows' window positions directly makes the anchor cancel out of the
/// arithmetic, leaving `content(frame) + step` — a page measured from wherever the frame was
/// captured rather than from where the reader is. A frame one animated frame behind then asks for
/// a position short of a page, and a frame a whole turn behind asks for the position the reader is
/// already at, which is no move at all; that turn falls through to the block-boundary line metric
/// instead, and the switch is what reads as the view drifting further with every press.
#[test]
fn a_page_step_is_the_same_distance_however_old_the_frame_is() {
    let sim = page_sim();
    let step = sim.viewport_height - sim.overlap;
    let mut current = ListOffset {
        item_ix: 0,
        offset_in_item: px(0.0),
    };
    for _ in 0..4 {
        current = sim.page_down(current, current).expect("a page down");
    }
    let expected = sim.content(current) + step;
    for missed in page_frame_lags(&sim) {
        let frame = sim.offset_at(sim.content(current) - missed);
        let target = sim
            .page_down(current, frame)
            .unwrap_or_else(|| panic!("a frame {missed} px behind found no move"));
        assert!(
            (sim.content(target) - expected).abs() < 0.001,
            "a frame {missed} px behind named {}, expected {expected}",
            sim.content(target)
        );
    }
    // Once the frame is old enough that it no longer holds the row for the block the reader is
    // scrolled to, there is nothing left to measure from. The turn is refused rather than
    // answered from a frame that never showed the reader's position — a page short by an unknown
    // amount is the drift this whole function exists to avoid.
    let beyond = sim
        .offset_at(sim.content(current) - (sim.viewport_height + EDITOR_LIST_OVERDRAW_PX + step));
    assert!(
        sim.page_down(current, beyond).is_none(),
        "a frame that no longer covers the reader's block still named a target"
    );
}

/// The page target is named as the painted block that *contains* the target y plus the pixel
/// offset into that block — the only address the list accepts, and the one that lets a page land
/// in the middle of a block instead of on a boundary.
#[test]
fn a_page_target_lands_inside_the_block_that_contains_it() {
    let rows = [
        pointer_row(row_bounds(0.0, 58.0), 0),
        pointer_row(row_bounds(58.0, 29.0), 1),
        pointer_row(row_bounds(87.0, 116.0), 2),
    ];
    let start = ListOffset {
        item_ix: 0,
        offset_in_item: px(0.0),
    };
    // 187 is 100 px into the third block, which starts at 87. The offset is measured from the
    // block's own top, not from the viewport's, because that is what `offset_in_item` means.
    let target = editor_page_offset_for_y(&rows, 3, 0.0, 800.0, 187.0, start).unwrap();
    assert_eq!(target.item_ix, 2);
    assert!((f32::from(target.offset_in_item) - 100.0).abs() < 0.001);
    // A target inside the first row belongs to the first row, at its own offset.
    let target = editor_page_offset_for_y(&rows, 3, 0.0, 800.0, 10.0, start).unwrap();
    assert_eq!(target.item_ix, 0);
    assert!((f32::from(target.offset_in_item) - 10.0).abs() < 0.001);
    // A target below the viewport means the frame is not the screen the reader is on, and the
    // turn must be refused rather than guessed.
    assert!(editor_page_offset_for_y(&rows, 3, 0.0, 800.0, 900.0, start).is_none());
    assert!(editor_page_offset_for_y(&rows, 3, 0.0, 800.0, -4.0, start).is_none());
    // A row naming a block the list no longer has is not an address; the last row that is still
    // a real block wins, so a stale frame degrades to a shorter page rather than a panic.
    let target = editor_page_offset_for_y(&rows, 2, 0.0, 800.0, 187.0, start).unwrap();
    assert_eq!(target.item_ix, 1);
    assert!((f32::from(target.offset_in_item) - 129.0).abs() < 0.001);
    assert!(editor_page_offset_for_y(&[], 3, 0.0, 800.0, 187.0, start).is_none());
    // With no row for the block the reader is scrolled to, the frame cannot say where they are —
    // the page is measured *from* the reader, so there is nothing to measure from. Refusing is
    // the honest answer; the alternative is naming a place the frame never showed.
    let elsewhere = ListOffset {
        item_ix: 9,
        offset_in_item: px(0.0),
    };
    assert!(editor_page_offset_for_y(&rows, 3, 0.0, 800.0, 187.0, elsewhere).is_none());
}

/// Two offsets name the same position only within the sub-pixel slack a layout round trip can
/// introduce, and never across blocks.
#[test]
fn two_page_offsets_are_the_same_only_within_a_sub_pixel() {
    let at = |item_ix, offset: f32| ListOffset {
        item_ix,
        offset_in_item: px(offset),
    };
    assert!(editor_list_offsets_match(at(3, 100.0), at(3, 100.4)));
    assert!(!editor_list_offsets_match(at(3, 100.0), at(3, 100.5)));
    // The same pixel offset in a different block is a different position.
    assert!(!editor_list_offsets_match(at(3, 100.0), at(4, 100.0)));
}

/// A centred find reveal lands the hit's row half a viewport below the top of the viewport, and it
/// gets there **by index** rather than through the list's measured-height summary.
///
/// This is the defect the fix answers: `ListState::scroll_by` resolves its distance through a
/// summary in which every block between the document start and a far hit is counted as zero height,
/// so the pull-up lands short — above the hit — and the reader is shown a screen that does not
/// contain the match. The landing computed here is `(item, pixels into item)`, which the list
/// honours as written whatever it has measured.
#[test]
fn a_centred_reveal_names_its_landing_by_index() {
    // One block per source line, so a source-line position is a block plus a fraction of a line.
    let source = "l0\nl1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\n";
    let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);
    let item_count = map.blocks.len();
    let metric = 29.0_f32;
    let height = |_: usize| metric;

    // A hit on line 10 of a 400 px viewport: half a viewport is 200 px, which is 200/29 lines, so
    // the viewport top has to sit 200/29 lines above line 10 — i.e. just past line 3.
    let half_viewport = 200.0_f32;
    let target_units = 10.0 - half_viewport / metric;
    let landing = editor_offset_for_units(&map, target_units, item_count, height);
    assert_eq!(landing.item_ix, 3);
    let expected = (target_units - 3.0) * metric;
    assert!(
        (f32::from(landing.offset_in_item) - expected).abs() < 0.01,
        "offset {} should be {expected}",
        f32::from(landing.offset_in_item)
    );
    // The landing is *above* the hit, so the hit's row sits a whole half-viewport below the
    // viewport top: that is what "centred" means, and it is what `scroll_by` failed to deliver.
    assert!(target_units < 10.0);

    // A position inside a block is expressed as a fraction of that block, and the offset never
    // leaves the block it names.
    let inside = editor_offset_for_units(&map, 4.5, item_count, height);
    assert_eq!(inside.item_ix, 4);
    assert!((f32::from(inside.offset_in_item) - metric / 2.0).abs() < 0.01);

    // A pull-up past the start of the document clamps onto the first block at its own top rather
    // than producing a negative offset, which is the list's own "stop at the document start" rule.
    let clamped = editor_offset_for_units(&map, -40.0, item_count, height);
    assert_eq!(clamped.item_ix, 0);
    assert_eq!(f32::from(clamped.offset_in_item), 0.0);

    // A position past the last block clamps to the last block.
    let past_end = editor_offset_for_units(&map, 1_000.0, item_count, height);
    assert_eq!(past_end.item_ix, item_count - 1);

    // No items is not a position; the empty list gets the only offset it has.
    let empty = editor_offset_for_units(&map, 3.0, 0, height);
    assert_eq!(empty.item_ix, 0);
    assert_eq!(f32::from(empty.offset_in_item), 0.0);
}

/// The block height the caller supplies is the one that decides how tall a line is, so a wrapped
/// block — one that paints several rows for one source line — moves the landing by its real height
/// and not by the settings estimate.
#[test]
fn a_centred_reveal_uses_the_block_s_own_line_height() {
    let source = "wrapped\nplain\n";
    let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);
    let item_count = map.blocks.len();
    // Block 0 is three painted rows tall, block 1 is one.
    let height = |block: usize| if block == 0 { 87.0 } else { 29.0 };

    // Half a viewport above line 1 with a 174 px viewport is 87 px, which is exactly one block-0
    // line: the viewport top lands on block 0's top.
    let landing = editor_offset_for_units(&map, 1.0 - 87.0 / 87.0, item_count, height);
    assert_eq!(landing.item_ix, 0);
    assert!(f32::from(landing.offset_in_item).abs() < 0.01);

    // A position half way through the wrapped block is half of *its* height, not half of 29.
    let half = editor_offset_for_units(&map, 0.5, item_count, height);
    assert_eq!(half.item_ix, 0);
    assert!((f32::from(half.offset_in_item) - 43.5).abs() < 0.01);
}

/// The content positions one animated turn passes through, ending on the landing.
///
/// Mirrors the tween's frame loop: every frame but the last is a point on the path, and the last
/// is the landing itself — which, for a turn that has a path, is the point the curve was already
/// heading for rather than a correction of it.
fn animated_page_turn(
    sim: &PageSim,
    path: EditorPagePath,
    landing: ListOffset,
    frames: u8,
) -> Vec<f32> {
    (1..=frames)
        .map(|step| {
            let offset = if step == frames {
                landing
            } else {
                path.at(editor_scroll_eased(step, frames))
            };
            sim.content(offset)
        })
        .collect()
}

/// The distance each frame of a turn moved, the first measured from the reader's own position.
fn page_frame_steps(start: f32, positions: &[f32]) -> Vec<f32> {
    let mut previous = start;
    let mut steps = Vec::with_capacity(positions.len());
    for &position in positions {
        steps.push((position - previous).abs());
        previous = position;
    }
    steps
}

/// Assert the three things a page turn has to be, from one place so both directions are held to
/// the same standard: it begins where the reader is, it ends exactly on the landing, and it
/// decelerates the whole way there.
///
/// The deceleration is the assertion the report fails, and it is worth saying why it is the right
/// shape of assertion. A cubic ease-out is concave, so its frame-to-frame distances are
/// *non-increasing* — that is what "decelerates" means numerically, and it is the only property
/// that catches a turn whose last frame is a correction: a correction arrives after frames that
/// had slowed to nearly nothing, so the distances go down and then suddenly up again.
fn assert_page_turn_is_one_motion(
    sim: &PageSim,
    path: EditorPagePath,
    landing: ListOffset,
    start: ListOffset,
    positions: &[f32],
    direction: &str,
) {
    let start_content = sim.content(start);
    let landing_content = sim.content(landing);
    let last = positions.last().copied().unwrap_or(f32::NAN);
    assert!(
        (last - landing_content).abs() < 0.001,
        "{direction}: the turn ended at {last}, the landing is {landing_content}"
    );
    // Frame zero is the reader's own position. A turn whose first frame is anywhere else jumps
    // before it starts moving, which is the other half of the same defect.
    let begins = sim.content(path.at(0.0));
    assert!(
        (begins - start_content).abs() < 0.001,
        "{direction}: the turn began at {begins}, the reader is at {start_content}"
    );
    // No frame leaves the span between the reader and the landing, in either direction.
    let span = landing_content - start_content;
    let sign = span.signum();
    for (index, &position) in positions.iter().enumerate() {
        let travelled = (position - start_content) * sign;
        assert!(
            travelled >= -0.001 && travelled <= span.abs() + 0.001,
            "{direction}: frame {} at {position} is outside the turn",
            index + 1
        );
    }
    let steps = page_frame_steps(start_content, positions);
    for (index, pair) in steps.windows(2).enumerate() {
        assert!(
            pair[1] <= pair[0] + 0.001,
            "{direction}: frame {} moved {} after {}, so the turn is not decelerating",
            index + 2,
            pair[1],
            pair[0]
        );
    }
}

/// A page turn animates as one motion: it starts on the reader, ends on the landing, and slows
/// down into it — in both directions, at every frame lag.
///
/// This is the test for "the animation runs and *then* it slips back a couple of lines". The old
/// mechanism interpolated the travel through source lines, which puts every frame but the last on
/// a block boundary, and then applied the real pixel landing: a jump of up to a whole block,
/// arriving after frames that had already slowed to under a pixel. The reader sees the page settle
/// and then move again, which is worse than no animation — the arrival is the one frame that has
/// to be right, and it arrives late.
///
/// Both directions are checked because both were wrong for the same reason and are fixed by the
/// same thing: a turn's travel is a pixel span, and a source line cannot express one. A page up
/// has the extra problem that its destination is above the viewport, so no frame has painted it —
/// which is why its path is built from the remembered position rather than measured.
#[test]
fn a_page_turn_animates_as_one_decelerating_motion_in_both_directions() {
    let sim = page_sim();
    let step = sim.viewport_height - sim.overlap;
    let frames = EDITOR_SCROLL_TWEEN_FRAMES;
    for missed in page_frame_lags(&sim) {
        let mut current = ListOffset {
            item_ix: 0,
            offset_in_item: px(0.0),
        };
        // A few turns in, so the reader is deep enough that a block boundary is visibly not
        // where they are.
        for _ in 0..3 {
            current = sim.page_down(current, current).expect("a page down");
        }

        // Down: the reader travels one page below themselves.
        let frame = sim.offset_at(sim.content(current) - missed);
        let landing = sim.page_down(current, frame).expect("a page down");
        let path = editor_page_down_path(current, step);
        let positions = animated_page_turn(&sim, path, landing, frames);
        assert_page_turn_is_one_motion(&sim, path, landing, current, &positions, "down");

        // Up: the reader travels back onto the position one page above them. Its path is built
        // from the destination, so the animation can begin on the reader even though no frame
        // holds the destination.
        let above = sim.offset_at(sim.content(current) - step);
        let path = editor_page_up_path(above, step);
        let positions = animated_page_turn(&sim, path, above, frames);
        assert_page_turn_is_one_motion(&sim, path, above, current, &positions, "up");
    }
}

/// The mechanism this replaced, kept as a test that fails if the fix is undone.
///
/// Interpolating the travel through source lines put every frame but the last on a block
/// boundary; the last frame then had to move from that boundary to the real landing. The
/// distances therefore decelerate to nearly nothing and then spike, which is exactly the "it
/// animates and then slips back" the report describes — and it is asserted *here* as well as
/// denied in the test above, so the two together pin the behaviour from both sides instead of one
/// of them quietly passing while the other is deleted.
#[test]
fn the_old_line_interpolation_slips_after_the_animation_ends() {
    let sim = page_sim();
    let frames = EDITOR_SCROLL_TWEEN_FRAMES;
    let mut current = ListOffset {
        item_ix: 0,
        offset_in_item: px(0.0),
    };
    for _ in 0..3 {
        current = sim.page_down(current, current).expect("a page down");
    }
    let landing = sim.page_down(current, current).expect("a page down");
    // Every interpolated frame scrolls a *block* to the top, so each one sits exactly
    // `offset_in_item` above where the turn asked to go.
    let positions: Vec<f32> = (1..=frames)
        .map(|step| {
            if step == frames {
                sim.content(landing)
            } else {
                let eased = editor_scroll_eased(step, frames);
                let item = current.item_ix
                    + ((landing.item_ix - current.item_ix) as f32 * eased).round() as usize;
                sim.top_of(item.min(sim.heights.len() - 1))
            }
        })
        .collect();
    let steps = page_frame_steps(sim.content(current), &positions);
    let last = *steps.last().expect("frames");
    let before = steps[steps.len() - 2];
    assert!(
        last > before + 1.0,
        "the old mechanism was expected to slip on its last frame: it moved {last} after {before}"
    );
}

/// A page down and the page up that undoes it are inverses, animation included.
///
/// The landing-level walk is already covered above; this checks the *frames*. Each page up starts
/// its animation on the reader — one page below the position it is returning to — and ends on
/// that position exactly, so walking down and back up is a round trip that leaves nothing behind.
/// A span that disagreed with the turn that was actually travelled would show up here as a first
/// frame somewhere other than where the reader is, which is the small version of the same drift.
#[test]
fn a_page_up_animates_from_the_reader_onto_the_remembered_position() {
    let sim = page_sim();
    let step = sim.viewport_height - sim.overlap;
    let frames = EDITOR_SCROLL_TWEEN_FRAMES;
    let origin = ListOffset {
        item_ix: 0,
        offset_in_item: px(0.0),
    };
    for missed in page_frame_lags(&sim) {
        let mut history = vec![origin];
        let mut current = origin;
        for _ in 0..4 {
            let frame = sim.offset_at(sim.content(current) - missed);
            let target = sim.page_down(current, frame).expect("a page down");
            history.push(target);
            current = target;
        }
        // Walking back: each page up animates from where the reader is onto the position the
        // history recorded, and that position becomes the reader's.
        for index in (0..history.len() - 1).rev() {
            let destination = history[index];
            let path = editor_page_up_path(destination, step);
            let positions = animated_page_turn(&sim, path, destination, frames);
            assert_page_turn_is_one_motion(&sim, path, destination, current, &positions, "page up");
            current = destination;
        }
        assert!(
            (sim.content(current) - sim.content(origin)).abs() < 0.001,
            "missed {missed}: four pages down and back did not return to the origin"
        );
    }
}

/// The find bar's two rows walk one column template, so the field -- the only flexible column --
/// resolves to the same width on both and `replace ↓` sits under `↓`.
///
/// "One template" is not enough on its own, and that is what this test is for. The rows do *not*
/// have the same number of children: the query row ends with two steppers, the replace-mode
/// toggle and the close button, while the replace row ends with two steppers and `All`, which
/// spans the query row's last two columns. So the template only lines the rows up if the replace
/// row's shorter trailing run is made up for -- one child *and* one gap fewer, hence `All` being
/// one gap wider than the two columns it covers. The test resolves each row's field width from
/// its own child list, which is the only way to catch a change that keeps the template valid and
/// still drifts a column.
#[test]
fn find_bar_columns_leave_a_usable_field_width_on_both_rows() {
    assert_eq!(
        FIND_BAR_COLUMNS[FIND_BAR_FIELD_COLUMN], 0.0,
        "the field is the one flexible column"
    );
    // The panel spans the window, so what the two rows divide between them is "whatever the window
    // is wide": any positive width proves the same thing the old fixed width did. One value, named,
    // keeps the arithmetic below readable.
    let rows_width = 1_000.0;
    // The fixed columns each row carries, in render order. One term per *child*, so the number of
    // gaps follows from the child count; `All` is one child that happens to span two columns and
    // therefore carries the gap between them inside itself.
    let query_fixed: f32 = FIND_BAR_COLUMNS[0]
        + FIND_BAR_COLUMNS[2]
        + FIND_BAR_COLUMNS[3]
        + FIND_BAR_COLUMNS[4]
        + FIND_BAR_COLUMNS[5]
        + FIND_BAR_COLUMNS[6];
    let replace_fixed: f32 = FIND_BAR_COLUMNS[0]
        + FIND_BAR_COLUMNS[2]
        + FIND_BAR_COLUMNS[3]
        + FIND_BAR_COLUMNS[4]
        + FIND_BAR_ALL_WIDTH;
    let query_field = rows_width - 6.0 * FIND_BAR_GAP - query_fixed;
    let replace_field = rows_width - 5.0 * FIND_BAR_GAP - replace_fixed;
    assert_eq!(
        query_field, replace_field,
        "the two rows must resolve their field to the same width, or `replace ↓` drifts off `↓`"
    );
    assert!(
        query_field >= 160.0,
        "a window narrow enough to leave the field only {query_field}px has no room for the panel"
    );
    // The trailing square controls are one size on both rows; a change to any one of them would
    // shift a column on one row only.
    for index in [3, 4, 5, 6] {
        assert_eq!(
            FIND_BAR_COLUMNS[index], FIND_BAR_CONTROL_SIZE,
            "column {index} must stay a square control"
        );
    }
    assert_eq!(FIND_BAR_COLUMNS[2], FIND_BAR_ACTION_WIDTH);
    assert_eq!(FIND_BAR_COLUMNS[0], FIND_BAR_OPTIONS_WIDTH);
}

/// A match that soft-wraps is one outline per visual row, and the row split follows the same
/// "a boundary byte opens the row below" rule the paint does.
///
/// The case that matters is the range *ending* on a boundary: it must not open the row below,
/// because the last byte it covers is on the row above. Asking about `end` instead of `end - 1`
/// produces an extra, empty segment -- an outline drawn around nothing.
#[test]
fn a_match_is_split_into_one_segment_per_visual_row() {
    // Two wrap boundaries: the line is three rows, `0..10`, `10..20`, `20..30`.
    let boundaries = [10, 20];
    assert_eq!(match_row_segments(&boundaries, 30, 2..5), vec![(0, 2, 5)]);
    // Entirely inside one row.
    assert_eq!(
        match_row_segments(&boundaries, 30, 12..18),
        vec![(1, 12, 18)]
    );
    // Across a boundary: two segments, each clipped to its own row.
    assert_eq!(
        match_row_segments(&boundaries, 30, 8..13),
        vec![(0, 8, 10), (1, 10, 13)]
    );
    // Ending exactly on a boundary stays on the row above.
    assert_eq!(match_row_segments(&boundaries, 30, 8..10), vec![(0, 8, 10)]);
    // Starting exactly on a boundary opens the row below.
    assert_eq!(
        match_row_segments(&boundaries, 30, 10..13),
        vec![(1, 10, 13)]
    );
    // Across both boundaries: three segments.
    assert_eq!(
        match_row_segments(&boundaries, 30, 5..25),
        vec![(0, 5, 10), (1, 10, 20), (2, 20, 25)]
    );
    // The line's end clamps, and an empty or inverted range produces nothing rather than a
    // zero-width outline.
    assert_eq!(
        match_row_segments(&boundaries, 30, 25..99),
        vec![(2, 25, 30)]
    );
    assert!(match_row_segments(&boundaries, 30, 4..4).is_empty());
    assert!(match_row_segments(&boundaries, 30, 9..9).is_empty());
    // No boundaries at all: the whole line is one row.
    assert_eq!(match_row_segments(&[], 30, 3..7), vec![(0, 3, 7)]);
}

/// The pattern's syntax is shaded one character at a time, and an escape protects what follows.
#[test]
fn find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape() {
    assert!(find_regex_shaded_ranges("vault").is_empty());
    assert_eq!(find_regex_shaded_ranges("(a)"), vec![0..1, 2..3]);
    // `[0-9]{2}` is `[` at 0, `]` at 4, `{` at 5, `}` at 7 -- the digits and the dash between
    // them are not syntax.
    assert_eq!(
        find_regex_shaded_ranges("[0-9]{2}"),
        vec![0..1, 4..5, 5..6, 7..8]
    );
    // Every anchor and quantifier is syntax too, not just the brackets.
    assert_eq!(
        find_regex_shaded_ranges("^a.*b$"),
        vec![0..1, 2..3, 3..4, 5..6]
    );
    assert_eq!(find_regex_shaded_ranges("a|b?+"), vec![1..2, 3..4, 4..5]);
    // A backslash is syntax and the character it protects is not: `\.` searches for a full stop,
    // so the `.` has to read as text while the `\` reads as the escape it is.
    assert_eq!(
        find_regex_shaded_ranges(r"a\.b"),
        vec![1..2],
        "the escape is shaded and the full stop it protects is not"
    );
    assert_eq!(find_regex_shaded_ranges(r"\\."), vec![0..1, 2..3]);
    // A trailing backslash escapes nothing yet and is still drawn as syntax: the next character
    // the writer types is the one it will apply to.
    assert_eq!(find_regex_shaded_ranges(r"a\"), vec![1..2]);
    // Multi-byte characters must not shift the offsets off a `char` boundary.
    let text = "хранилище[a]";
    for range in find_regex_shaded_ranges(text) {
        assert!(text.is_char_boundary(range.start));
        assert!(text.is_char_boundary(range.end));
    }
    assert_eq!(&text[find_regex_shaded_ranges(text)[0].clone()], "[");
}

/// A row's visible text never contains a line ending, which is what lets `range_row_rects` treat
/// its range as already being in the layout's byte space.
///
/// This is the premise the find outline rests on, and it is asserted rather than assumed because
/// the shape of the code used to assume the opposite: a rebase on "the line the layout handed
/// back" implies a row whose visible text spans several source lines, and there is none. Editing
/// mode projects one block per source line and `SourceLine::raw` excludes the terminator; Reading
/// mode joins a soft-broken paragraph with a `" "` *replacement*, not with the newline it stands
/// for. A projection that ever changed that would have to reintroduce a rebase, and this is the
/// test that would fail first.
#[test]
fn a_rows_visible_text_never_contains_a_line_ending() {
    let source = "# Heading\n\n- item one\n  continued on an indented row\n\n```rust\nfn main() {}\n```\n\nparagraph with a soft\nbreak inside it\n";
    let maps = [
        inkvault_core::display_map::build_display_map(source, Revision(1), 0),
        inkvault_core::display_map::build_reading_display_map(source, Revision(1)),
        inkvault_core::display_map::build_plain_display_map(source, Revision(1)),
    ];
    for map in &maps {
        for block in &map.blocks {
            let visible = block.visible_text();
            assert!(
                !visible.contains('\n') && !visible.contains('\r'),
                "a row's visible text must be one line, got {visible:?}"
            );
        }
    }
    // A revealed heading marker is a text run too, and it is the case that puts `#` at byte
    // zero -- the marker the outline must not land on.
    let revealed = inkvault_core::display_map::build_display_map(source, Revision(1), 0);
    assert!(
        revealed.blocks[0].visible_text().starts_with('#'),
        "the caret's own line reveals its marker"
    );
}

/// The strip reports a replacement in characters, on both sides of the edit, and only a batch
/// carries a match count.
#[test]
fn a_replacement_is_summarised_in_characters() {
    let source = "name: Ada";
    let longer = vec![SourceTextEdit {
        range: SourceOffset(6)..SourceOffset(9),
        replacement: "Grace Hopper".to_owned(),
    }];
    assert_eq!(
        replacement_summary(source, &longer),
        "Replaced 3 characters with 12 characters"
    );
    let shorter = vec![SourceTextEdit {
        range: SourceOffset(6)..SourceOffset(9),
        replacement: "Bo".to_owned(),
    }];
    assert_eq!(
        replacement_summary(source, &shorter),
        "Replaced 3 characters with 2 characters"
    );
    let one = vec![SourceTextEdit {
        range: SourceOffset(6)..SourceOffset(7),
        replacement: "E".to_owned(),
    }];
    assert_eq!(
        replacement_summary(source, &one),
        "Replaced 1 character with 1 character",
        "a count of one is a word, not a digit"
    );
    let batch = vec![
        SourceTextEdit {
            range: SourceOffset(0)..SourceOffset(1),
            replacement: "N".to_owned(),
        },
        SourceTextEdit {
            range: SourceOffset(6)..SourceOffset(7),
            replacement: "E".to_owned(),
        },
    ];
    assert_eq!(
        replacement_summary(source, &batch),
        "Replaced 2 characters with 2 characters · 2 matches"
    );
    // A range the source does not cover contributes nothing rather than panicking.
    let out_of_range = vec![SourceTextEdit {
        range: SourceOffset(90)..SourceOffset(99),
        replacement: String::new(),
    }];
    assert_eq!(
        replacement_summary(source, &out_of_range),
        "Replaced 0 characters with 0 characters"
    );
}

fn rename_edit(value: &str, cursor: usize) -> RenameEdit {
    RenameEdit {
        file_id: FileId(1),
        relative_path: VaultRelativePath("note.md".into()),
        original_value: value.to_owned(),
        value: value.to_owned(),
        cursor,
        selection_anchor: None,
        surface: RenameSurface::Header,
        focus_editor_after_commit: false,
    }
}

#[test]
fn plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings() {
    assert_eq!(normalize_editor_paste_text("a\nb"), "a\nb");
    assert_eq!(normalize_editor_paste_text("a\n\nb\n"), "a\n\nb\n");
    assert_eq!(normalize_editor_paste_text("\n  a  \n"), "\n  a  \n");
    assert_eq!(normalize_editor_paste_text("a\r\nb\rc"), "a\nb\nc");
}

/// A paste is an `EditorAdapter::insert` of the clipboard text. Whichever way the selection was
/// made, the insert must land and the selection must be gone: a refused insert left the selection
/// standing, which the reader sees as "Cmd+V does nothing, only deleting works".
#[test]
fn paste_over_a_selection_replaces_it_in_both_directions() {
    for (anchor, head) in [(1usize, 6usize), (6, 1)] {
        let mut editor = EditorAdapter::new("alpha beta");
        editor
            .select(SourceOffset(anchor), SourceOffset(head))
            .expect("selection");
        let outcome = editor.insert("XY").expect("the clipboard text lands");
        assert_eq!(editor.source(), "aXYbeta");
        assert_eq!(outcome.new_range, SourceOffset(1)..SourceOffset(3));
        assert_eq!(editor.cursor_offset(), SourceOffset(3));
    }
}

#[test]
fn rename_normalization_trims_only_outer_unicode_whitespace() {
    assert_eq!(normalize_rename_stem("  note  "), "note");
    assert_eq!(normalize_rename_stem("\n\tnote name\u{2003}"), "note name");
    assert_eq!(normalize_rename_stem("note  name"), "note  name");
    assert_eq!(normalize_rename_stem(" \r\n\t"), "");
}

#[test]
fn rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret() {
    let value = "ab😀cd";
    let mut edit = rename_edit(value, "ab😀".len());
    edit.selection_anchor = Some("ab".len());
    assert_eq!(
        rename_selection_range(&edit),
        Some("ab".len().."ab😀".len())
    );

    replace_rename_selection(&mut edit, "Z");

    assert_eq!(edit.value, "abZcd");
    assert_eq!(edit.cursor, "abZ".len());
    assert_eq!(edit.selection_anchor, None);
}

#[test]
fn spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word() {
    let mut editor = EditorAdapter::new("bad good typo");
    let ranges: Arc<[Range<SourceOffset>]> = Arc::from([
        SourceOffset(0)..SourceOffset(3),
        SourceOffset(9)..SourceOffset(13),
    ]);

    editor
        .set_cursor(SourceOffset(4), false)
        .expect("cursor before insertion");
    let inserted = editor.insert("very ").expect("insert");
    let rebased = rebase_source_ranges_after_edit(&ranges, &inserted, "very ");
    assert_eq!(
        rebased.as_ref(),
        &[
            SourceOffset(0)..SourceOffset(3),
            SourceOffset(14)..SourceOffset(18),
        ]
    );

    editor
        .set_cursor(SourceOffset(1), false)
        .expect("cursor inside misspelling");
    let inside = editor.insert("x").expect("insert inside");
    let rebased = rebase_source_ranges_after_edit(&rebased, &inside, "x");
    assert_eq!(rebased.as_ref(), &[SourceOffset(15)..SourceOffset(19)]);
}

/// Iteration 117, item 4: a block's pan extent is the widest row seen, so a short row never shrinks
/// it. The revision/typography reset lives in the caller; this pins the arithmetic it feeds.
#[test]
fn a_code_blocks_pan_extent_only_grows_within_a_measurement() {
    let first = CodeBlockOverflow {
        revision: Revision(7),
        typography_generation: 2,
        pixels: 120.0,
    };
    assert_eq!(code_block_overflow_of(Some(first), 40.0), 120.0);
    assert_eq!(code_block_overflow_of(Some(first), 300.0), 300.0);
    assert_eq!(code_block_overflow_of(None, -9.0), 0.0);
    assert_eq!(code_block_overflow_of(None, f32::NAN), 0.0);
}

/// Iteration 117, item 2: the active find hit follows the surviving match rather than the old index.
#[test]
fn a_rebased_find_set_keeps_naming_the_same_match() {
    let old = [
        SourceOffset(2)..SourceOffset(5),
        SourceOffset(10)..SourceOffset(13),
        SourceOffset(20)..SourceOffset(23),
    ];
    // The first match was dropped by the edit: the second is now first.
    let surviving = vec![
        SourceOffset(10)..SourceOffset(13),
        SourceOffset(20)..SourceOffset(23),
    ];
    assert_eq!(
        super::find::rebased_active_find_index(Some(old[0].clone()), &surviving),
        0
    );
    assert_eq!(
        super::find::rebased_active_find_index(Some(old[1].clone()), &surviving),
        0
    );
    // The active match survived at index 1: the answer is still one.
    assert_eq!(
        super::find::rebased_active_find_index(Some(old[2].clone()), &surviving),
        1
    );
    // The last match went with the edited text: the set's last surviving match is named.
    assert_eq!(
        super::find::rebased_active_find_index(Some(old[2].clone()), &surviving[..1]),
        0
    );
    assert_eq!(
        super::find::rebased_active_find_index(Some(old[0].clone()), &[]),
        0
    );
}

#[test]
fn spellcheck_rebase_drops_ranges_crossed_by_deletion() {
    let mut editor = EditorAdapter::new("one two three");
    let ranges: Arc<[Range<SourceOffset>]> = Arc::from([
        SourceOffset(0)..SourceOffset(3),
        SourceOffset(4)..SourceOffset(7),
        SourceOffset(8)..SourceOffset(13),
    ]);
    editor
        .select(SourceOffset(2), SourceOffset(9))
        .expect("selection");
    let outcome = editor.backspace().expect("delete").expect("edit");
    let rebased = rebase_source_ranges_after_edit(&ranges, &outcome, "");
    assert_eq!(rebased.as_ref(), &[]);
}

/// ADR-0091: the space that closes a flagged word lands exactly at the range's end, and the
/// boundary apply reads the rebased ranges synchronously — before any later pass can re-flag
/// the word. An insertion at the end must therefore keep the range: the word's own bytes did
/// not move. (`>` here is what made the boundary autocorrection silently dead.)
#[test]
fn spellcheck_rebase_keeps_a_range_when_the_boundary_lands_at_its_end() {
    // «делаь» is ten bytes, «потом» ten more at 11..21.
    let mut editor = EditorAdapter::new("делаь потом");
    let ranges: Arc<[Range<SourceOffset>]> = Arc::from([
        SourceOffset(0)..SourceOffset(10),
        SourceOffset(11)..SourceOffset(21),
    ]);

    editor
        .set_cursor(SourceOffset(10), false)
        .expect("cursor behind «делаь»");
    let spaced = editor.insert(" ").expect("the boundary keystroke");
    assert_eq!(editor.source(), "делаь  потом");
    let rebased = rebase_source_ranges_after_edit(&ranges, &spaced, " ");
    assert_eq!(
        rebased.as_ref(),
        &[
            SourceOffset(0)..SourceOffset(10),
            SourceOffset(12)..SourceOffset(22),
        ],
        "the closed word survives the separator behind it; the word ahead shifts"
    );

    // The same for the newline boundary: the word it closes keeps its range.
    editor
        .set_cursor(SourceOffset(22), false)
        .expect("cursor at «потом»'s end");
    let entered = editor.insert("\n").expect("newline boundary");
    let rebased = rebase_source_ranges_after_edit(&rebased, &entered, "\n");
    assert_eq!(
        rebased.as_ref(),
        &[
            SourceOffset(0)..SourceOffset(10),
            SourceOffset(12)..SourceOffset(22),
        ]
    );

    // An insertion strictly *inside* a flagged word still drops it — only the range that
    // changed goes, and the ranges behind it shift.
    editor
        .set_cursor(SourceOffset(2), false)
        .expect("cursor inside «делаь»");
    let inside = editor.insert("x").expect("insert inside the word");
    let rebased = rebase_source_ranges_after_edit(&rebased, &inside, "x");
    assert_eq!(
        rebased.as_ref(),
        &[SourceOffset(13)..SourceOffset(23)],
        "«делаь» is gone, «потом» moved one byte right"
    );
}

/// A letter typed behind a flagged word *extends* it, so the range goes with the keystroke.
///
/// The reported defect: typing quickly, the wave stayed under the first half of a longer word for a
/// couple of seconds, until the next pass answered. ADR-0091's boundary rule kept any range whose
/// end the insertion touched; only a separator closes a word, so only a separator may keep it.
#[test]
fn spellcheck_rebase_drops_a_range_when_the_boundary_keystroke_extends_the_word() {
    let mut editor = EditorAdapter::new("делаь потом");
    let ranges: Arc<[Range<SourceOffset>]> = Arc::from([
        SourceOffset(0)..SourceOffset(10),
        SourceOffset(11)..SourceOffset(21),
    ]);

    editor
        .set_cursor(SourceOffset(10), false)
        .expect("cursor behind «делаь»");
    let typed = editor.insert("т").expect("a letter extends the word");
    assert_eq!(editor.source(), "делаьт потом");
    let rebased = rebase_source_ranges_after_edit(&ranges, &typed, "т");
    assert_eq!(
        rebased.as_ref(),
        &[SourceOffset(13)..SourceOffset(23)],
        "«делаь» became «делаьт»: its wave must go, «потом» still shifts"
    );
}

#[test]
fn external_save_suggestion_is_cross_platform_safe() {
    assert_eq!(sanitize_save_suggestion("draft: one/two"), "draft_ one_two");
    assert_eq!(sanitize_save_suggestion("..."), "Untitled");
}

#[test]
fn rename_delete_selection_handles_reverse_selection() {
    let mut edit = rename_edit("alpha", 1);
    edit.selection_anchor = Some(4);
    assert!(delete_rename_selection(&mut edit));
    assert_eq!(edit.value, "aa");
    assert_eq!(edit.cursor, 1);
    assert_eq!(edit.selection_anchor, None);
}

#[test]
fn platform_utf16_boundary_adapter_only_repairs_surrogate_split() {
    let editor = EditorAdapter::new("a😀b");

    assert_eq!(
        editor_source_offset_from_utf16(&editor, 2, false),
        Some(SourceOffset(1))
    );
    assert_eq!(
        editor_source_offset_from_utf16(&editor, 2, true),
        Some(SourceOffset(5))
    );
    assert_eq!(
        editor_source_offset_from_utf16(&editor, 5, false),
        None,
        "out-of-document UTF-16 offsets must not be retargeted to EOF"
    );
    assert_eq!(editor_source_range_from_utf16(&editor, &(5..5)), None);
}

#[test]
fn selected_character_count_is_utf8_safe_and_normalizes_reverse_selection() {
    let source = "ab😀жz";
    let start = "ab".len();
    let end = "ab😀ж".len();
    assert_eq!(
        selected_character_count(source, Some((SourceOffset(start), SourceOffset(end)))),
        Some(2)
    );
    assert_eq!(
        selected_character_count(source, Some((SourceOffset(end), SourceOffset(start)))),
        Some(2)
    );
    assert_eq!(
        selected_character_count(source, Some((SourceOffset(start), SourceOffset(start)))),
        None
    );
}

#[test]
fn activity_rail_order_keeps_sections_local_and_new_items_stable() {
    let visible = vec![
        "plugin-a::one".to_owned(),
        "plugin-b::one".to_owned(),
        "plugin-c::one".to_owned(),
        "plugin-d::one".to_owned(),
    ];
    let reordered =
        reordered_activity_rail_preference(visible.clone(), &[], "plugin-b::one", "plugin-c::one");
    assert_eq!(
        reordered,
        vec![
            "plugin-a::one",
            "plugin-c::one",
            "plugin-b::one",
            "plugin-d::one",
        ]
    );
    assert_eq!(
        ordered_visible_activity_rail_keys(visible, &reordered),
        reordered
    );
}

#[test]
fn activity_rail_order_retains_hidden_plugin_position_during_visible_reorder() {
    let visible = vec!["plugin-a::one".to_owned(), "plugin-b::one".to_owned()];
    let preferred = vec![
        "disabled::command".to_owned(),
        "plugin-b::one".to_owned(),
        "plugin-a::one".to_owned(),
    ];
    let reordered =
        reordered_activity_rail_preference(visible, &preferred, "plugin-b::one", "plugin-a::one");
    assert_eq!(
        reordered,
        vec!["disabled::command", "plugin-a::one", "plugin-b::one",]
    );
    let reenabled = ordered_visible_activity_rail_keys(
        vec![
            "plugin-a::one".to_owned(),
            "plugin-b::one".to_owned(),
            "disabled::command".to_owned(),
        ],
        &reordered,
    );
    assert_eq!(reenabled, reordered);
}

#[test]
fn minimap_wheel_accelerates_and_preserves_native_scroll_direction() {
    assert_eq!(minimap_wheel_scroll_distance(-12.0), 48.0);
    assert_eq!(minimap_wheel_scroll_distance(12.0), -48.0);
    assert_eq!(minimap_wheel_scroll_distance(0.0), 0.0);
}

/// Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the
/// Read Aloud highlight for the rest of the session. The plan is deliberately immutable
/// (ADR-0035), so the paint gate has to accept the explicitly accepted live revision as well as
/// an exact plan/revision match — and it must still withhold the highlight after a *later*
/// edit, which is what makes the prompt appear again.
#[test]
fn read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision() {
    let spoken = DocumentId(7);
    let other = DocumentId(8);
    let plan = Some((spoken, Revision(3)));

    // Ordinary case: the live document is still the revision the plan was built from.
    assert!(read_aloud_highlight_for_revision(
        plan,
        None,
        spoken,
        Revision(3)
    ));
    // Another note is on screen; the highlight belongs to the spoken document only.
    assert!(!read_aloud_highlight_for_revision(
        plan,
        None,
        other,
        Revision(3)
    ));
    // The note was edited and the prompt has not been answered yet (or "Update & Continue"
    // replaced the plan at the new revision, in which case the plan tuple itself changes).
    assert!(!read_aloud_highlight_for_revision(
        plan,
        None,
        spoken,
        Revision(4)
    ));
    // "Keep Old Text": the immutable plan keeps playing, so the highlight keeps following it.
    assert!(read_aloud_highlight_for_revision(
        plan,
        Some((spoken, Revision(4))),
        spoken,
        Revision(4)
    ));
    // A later edit asks again, and the previous acceptance must not keep painting a plan whose
    // ranges no longer describe the visible text.
    assert!(!read_aloud_highlight_for_revision(
        plan,
        Some((spoken, Revision(4))),
        spoken,
        Revision(5)
    ));
    // A stale acceptance for a different note never leaks onto this one.
    assert!(!read_aloud_highlight_for_revision(
        plan,
        Some((other, Revision(4))),
        spoken,
        Revision(4)
    ));
    // No active plan means no highlight, whatever the acceptance state says.
    assert!(!read_aloud_highlight_for_revision(
        None,
        Some((spoken, Revision(4))),
        spoken,
        Revision(4)
    ));
}

#[test]
fn live_temporary_edits_override_a_persisted_synced_status() {
    assert_eq!(
        effective_external_status(ExternalFileStatus::Synced, true),
        ExternalFileStatus::Dirty
    );
    assert_eq!(
        effective_external_status(ExternalFileStatus::Synced, false),
        ExternalFileStatus::Synced
    );
    assert_eq!(
        effective_external_status(ExternalFileStatus::Unsourced, true),
        ExternalFileStatus::Unsourced
    );
}

#[test]
fn document_scrollbar_progress_uses_stable_whole_document_units() {
    assert_eq!(scrollbar_progress_from_units(970.0, 1_000.0, 30.0), 1.0);
    assert!((scrollbar_progress_from_units(485.0, 1_000.0, 30.0) - 0.5).abs() < 0.0001);
    assert_eq!(scrollbar_progress_from_units(0.0, 1_000.0, 30.0), 0.0);
    assert_eq!(scrollbar_progress_from_units(0.0, 12.0, 12.0), 0.0);
}

/// Iteration 121: the thumb's position is a point in the document's **visual rows**, obtained block
/// by block from the list's own offset. It is not read from a captured row, and it is not a source
/// line.
///
/// A source line is the wrong unit twice over. In a wrapped paragraph one source line paints many
/// rows, so sizing the block by its source span makes the thumb crawl through the paragraph; the
/// short hard-broken lines after it then advance once per line, and the speed change is the jump the
/// reader reported. The mapping below uses the block's **visual-row span** as the numerator and its
/// **painted height** as the denominator, which is the same ratio in every block (one row per row of
/// text) and therefore one constant speed down the whole note.
#[test]
fn the_thumb_position_is_a_visual_row_inside_the_current_block() {
    // Half-way through a block that contributes 10 rows is five rows in.
    assert!((visual_row_position(40.0, 10.0, 100.0, 200.0) - 45.0).abs() < 1e-6);
    // The block's bottom edge is exactly the next block's prefix — no gap, no overlap.
    assert!((visual_row_position(40.0, 10.0, 200.0, 200.0) - 50.0).abs() < 1e-6);
    // Offsets are magnitudes; GPUI's own autoscroll can store a negative one.
    assert!((visual_row_position(0.0, 10.0, -100.0, 200.0) - 5.0).abs() < 1e-6);
    // A block with no painted height still maps without dividing by zero.
    assert!(visual_row_position(0.0, 4.0, 0.0, 0.0).is_finite());
}

/// The point of the per-block mapping: a fixed pixel step advances the same number of rows per pixel
/// through a block of wrapped prose and a block of short hard-broken lines.
///
/// This is the exact regression the field reported. In a wrapped paragraph a block can be 810 px
/// tall and contribute 27 rows (`0.0333 rows/px`); a short line can be 30 px tall and contribute one
/// row (also `0.0333 rows/px`). The old source-line mapping gave the paragraph one row for the same
/// 810 px, so it advanced about 27 times slower inside it and then leapt when the short lines began.
#[test]
fn wrapped_and_short_blocks_advance_the_thumb_at_the_same_speed() {
    for step_px in [4.0_f32, 12.0, 24.0, 30.0] {
        let wrapped = visual_row_position(0.0, 27.0, step_px, 810.0);
        let short = visual_row_position(0.0, 1.0, step_px, 30.0);
        assert!(
            (wrapped - short).abs() < 1e-4,
            "a {step_px} px step moved {wrapped} wrapped rows and {short} short rows"
        );
    }
}

/// The inverse is the exact inverse: `progress -> offset -> progress` is the identity for every
/// block, and the block edges are continuous.
#[test]
fn the_visual_row_mapping_round_trips_and_is_continuous_at_block_edges() {
    let spans = [27.0_f32, 1.0, 1.0, 8.0, 4.0];
    let (prefix, total) = visual_row_prefix(&spans);
    assert!((total - 41.0).abs() < 1e-6);
    let heights = [810.0_f32, 30.0, 30.0, 240.0, 120.0];

    let mut edge = 0.0;
    for (block, (&span, &height)) in spans.iter().zip(heights.iter()).enumerate() {
        let before = prefix[block];
        assert!(
            (before - edge).abs() < 1e-6,
            "prefix {block} was not continuous"
        );
        for fraction in [0.0_f32, 0.001, 0.25, 0.5, 0.75, 0.999] {
            let target = before + fraction * span;
            let offset = visual_row_offset(before, span, target, height);
            let back = visual_row_position(before, span, offset, height);
            assert!(
                (back - target).abs() < 1e-3,
                "block {block} fraction {fraction}: {target} came back as {back}"
            );
        }
        // The bottom of a block names the next block's top, exactly.
        let bottom = visual_row_position(before, span, height, height);
        assert!((bottom - (before + span)).abs() < 1e-4);
        edge += span;
    }

    // A target inside a block resolves to that block, not to a document-wide average.
    assert_eq!(visual_row_block_index(&prefix, 0.0), 0);
    assert_eq!(visual_row_block_index(&prefix, 26.9), 0);
    assert_eq!(visual_row_block_index(&prefix, 27.0), 1);
    assert_eq!(visual_row_block_index(&prefix, 29.5), 3);
    assert_eq!(visual_row_block_index(&prefix, 1_000.0), 4);
}

/// The extent is the viewport's share of the document, in the same rows — a browser's
/// `clientHeight / scrollHeight`, not a count of the lines that happen to be on screen.
#[test]
fn the_thumb_extent_is_the_viewport_share_of_the_visual_rows() {
    // Ten of a hundred rows: a tenth of the track.
    assert!((scrollbar_visible_rows(100.0, 10.0) - 10.0).abs() < 1e-6);
    // A viewport taller than the document is the whole document, not more than the track.
    assert!((scrollbar_visible_rows(20.0, 90.0) - 20.0).abs() < 1e-6);
    // Even a document of one row keeps a non-empty thumb.
    assert!((scrollbar_visible_rows(1.0, 0.0) - 1.0).abs() < 1e-6);
}

/// Iteration 121: a press on the empty track names a place, and the place becomes the **centre of
/// the thumb** — not its top.
///
/// The thumb's centre starts `visible / 2` below the track's top and has `1 - visible` of the track
/// left to travel, so the progress is `(click - visible / 2) / (1 - visible)`. Leaving out the
/// division made a press on a short document — where the thumb is a large share of the track — land
/// above the pointer.
#[test]
fn a_track_press_centres_the_thumb_on_the_pointer() {
    assert!((scrollbar_track_progress(0.0, 0.5) - 0.5).abs() < 0.0001);
    assert!((scrollbar_track_progress(0.2, 0.5) - 0.5).abs() < 0.0001);
    assert!((scrollbar_track_progress(0.5, 0.5) - 0.5).abs() < 0.0001);
    assert!((scrollbar_track_progress(0.5, 0.75) - 1.0).abs() < 0.0001);
    assert!((scrollbar_track_progress(0.5, 0.25) - 0.0).abs() < 0.0001);
    assert!((scrollbar_track_progress(1.0, 0.4) - 0.0).abs() < 0.0001);
}

#[test]
fn the_wrap_model_reads_the_width_the_glyphs_have() {
    // 700 px of readable column at 7 px per character is 100 columns — not the 83 the readable cap
    // names and not the 96 the setting names.
    assert_eq!(editor_wrap_columns(700.0, 7.0), 100);
    // A wide window with `limit_editor_width` off is still the editor's own width.
    assert_eq!(editor_wrap_columns(1_400.0, 7.0), 200);
    // A window too narrow to hold text reports the floor rather than a row count in the millions.
    assert_eq!(editor_wrap_columns(20.0, 7.0), 16);
    // A metric that has not been measured yet is not an answer.
    assert_eq!(editor_wrap_columns(700.0, 0.0), 0);
    assert_eq!(editor_wrap_columns(f32::NAN, 7.0), 0);
}

/// Iteration 81, item 4, corrected twice (ADR-0109): the coarse reveal must not treat a row's
/// edges as the caret.
///
/// A long wrapped paragraph is **one block and one row**. The first correction refused a row
/// *taller* than the viewport; the reader's report persisted, because a wrapped row that *fits*
/// the viewport but is only partly on screen got the same edge-aligned yank — every typed character
/// pulled the block's top edge back to the viewport's top even though the caret was comfortably
/// visible. The rule is now one refusal: a row the viewport cuts is the reader's own place, and its
/// edges say nothing about where the caret sits inside it. Only a row entirely outside the viewport
/// — a block an edit materialized below the fold or recalled from above — is revealable by edges.
/// The first attempt at this item tried to address the caret's own line inside the block instead,
/// which never matched (a captured row carries its block's *first* source line, not an offset
/// inside it) and turned every keystroke into a one-row nudge in the direction of travel.
#[test]
fn the_coarse_reveal_declines_a_row_the_viewport_cuts() {
    // A paragraph two screens tall: both edges are outside, and neither may move the view.
    assert_eq!(
        coarse_reveal_scroll_delta(-500.0, 1_500.0, 0.0, 800.0, 0.0),
        None,
        "a row taller than the viewport is a cut row, and cut rows are not revealable by edges"
    );
    // A row fully inside says nothing, which is what keeps a caller from accumulating a drift.
    assert_eq!(
        coarse_reveal_scroll_delta(100.0, 140.0, 0.0, 800.0, 0.0),
        None
    );
    // The report's case: a row that fits and starts above the viewport. The caret typing into it
    // is visible; aligning the row's top edge with the viewport's top is the per-keystroke jump.
    assert_eq!(
        coarse_reveal_scroll_delta(-40.0, 20.0, 0.0, 800.0, 0.0),
        None,
        "a row cut by the viewport top is not revealable by its edges"
    );
    // The mirror case: a row cut by the viewport bottom.
    assert_eq!(
        coarse_reveal_scroll_delta(790.0, 850.0, 0.0, 800.0, 0.0),
        None
    );
    // A row entirely above is unambiguous: bring its top edge to the viewport's top edge.
    assert_eq!(
        coarse_reveal_scroll_delta(-100.0, -50.0, 0.0, 800.0, 0.0),
        Some(-100.0)
    );
    // A row entirely below: its bottom edge lands on the viewport's bottom edge.
    assert_eq!(
        coarse_reveal_scroll_delta(850.0, 900.0, 0.0, 800.0, 0.0),
        Some(100.0)
    );
    // A viewport that has not been laid out yet is not a measurement.
    assert_eq!(coarse_reveal_scroll_delta(10.0, 30.0, 0.0, 0.0, 0.0), None);
}

/// Iteration 90, item 4: the deferred reveal is a **target** with a deadline, not a frame countdown.
///
/// The old machine allowed eight frames and cancelled the request when they ran out. A frame that
/// could not answer (the shaped layout still describing the previous revision, the painted rows
/// still at the previous scroll offset) spent one of them, so 133 ms of frames could be consumed
/// without the caret ever being answered for — and then the request was dropped, which is why the
/// viewport was corrected only several keystrokes later. The rule is asked with the answer, not with
/// a counter: a settled caret ends it immediately, and a move or an unanswered frame keeps going
/// until the deadline.
#[test]
fn the_deferred_caret_reveal_runs_until_the_caret_is_settled_or_the_deadline_passes() {
    // Settled: nothing is owed, however early it is.
    assert!(!caret_reveal_keeps_running(
        CaretReveal::Settled,
        Duration::from_millis(0)
    ));
    // The old budget (eight frames, ~133 ms) is well inside the deadline: an unanswered frame at
    // 150 ms must still be followed by another attempt rather than cancelled.
    for answer in [CaretReveal::Moved, CaretReveal::Unresolved] {
        assert!(
            caret_reveal_keeps_running(answer, Duration::from_millis(150)),
            "{answer:?} past the old eight-frame budget still deserves the frame that answers"
        );
        assert!(
            !caret_reveal_keeps_running(answer, CARET_REVEAL_BUDGET),
            "{answer:?} must not outlive the deadline"
        );
    }
    // A delta of zero is a caret already in view; anything larger is a move this frame issued.
    assert_eq!(CaretReveal::from_delta(0.0), CaretReveal::Settled);
    assert_eq!(CaretReveal::from_delta(0.4), CaretReveal::Settled);
    assert_eq!(CaretReveal::from_delta(-12.0), CaretReveal::Moved);
}

/// Iteration 90, item 4: a row revealed by its edges leaves room, and the room never pushes the row
/// out of the viewport.
#[test]
fn the_coarse_reveal_leaves_room_and_is_idempotent() {
    // A 20 px row below an 800 px viewport, revealed with two rows of room: it lands 40 px above
    // the bottom edge.
    assert_eq!(
        coarse_reveal_scroll_delta(850.0, 870.0, 0.0, 800.0, 40.0),
        Some(110.0)
    );
    // After that scroll the row is inside the viewport, so the next call declines — the margin
    // never accumulates into a drift.
    assert_eq!(
        coarse_reveal_scroll_delta(740.0, 760.0, 0.0, 800.0, 40.0),
        None
    );
    // A row nearly as tall as the viewport is still brought fully in; the margin fits in the 100 px
    // of room that is left over.
    assert_eq!(
        coarse_reveal_scroll_delta(800.0, 1_500.0, 0.0, 800.0, 40.0),
        Some(740.0)
    );
}

/// Iteration 116, correction: keyboard navigation travels the **exact** distance that brings the
/// caret's row wholly inside the viewport.
///
/// The reader's report was that the first press past the fold nudged the view abruptly by a line and
/// later presses moved a whole block. Both are the same defect seen through two rules: the shaped
/// pass answered a cut row with a few pixels of raw `scroll_by`, while the index landing answered the
/// next row with a block-sized travel. A measured row needs neither a margin nor a rule split — it
/// needs the minimal correction, animated. This pins that rule, including the two inputs it must
/// refuse rather than answer with a number.
#[test]
fn a_measured_navigation_row_travels_the_minimal_distance_that_reveals_it() {
    // Wholly inside: nothing is owed, and a second call would invent a drift.
    assert_eq!(minimal_reveal_scroll_delta(100.0, 140.0, 0.0, 800.0), 0.0);
    assert_eq!(minimal_reveal_scroll_delta(0.0, 800.0, 0.0, 800.0), 0.0);
    // Cut by the bottom edge: the row's bottom lands on the viewport's bottom, no margin.
    assert_eq!(minimal_reveal_scroll_delta(790.0, 850.0, 0.0, 800.0), 50.0);
    // Cut by the top edge: the mirror correction, and it is negative.
    assert_eq!(minimal_reveal_scroll_delta(-40.0, 20.0, 0.0, 800.0), -40.0);
    // Entirely below is the same rule as cut by the bottom: the minimal travel, not the row's top.
    assert_eq!(minimal_reveal_scroll_delta(850.0, 900.0, 0.0, 800.0), 100.0);
    // Entirely above: negative, and it names the row's top edge because that is what is hidden.
    assert_eq!(
        minimal_reveal_scroll_delta(-100.0, -50.0, 0.0, 800.0),
        -100.0
    );
    // A viewport that has not been laid out, and a degenerate row, are not measurements.
    assert_eq!(minimal_reveal_scroll_delta(10.0, 30.0, 0.0, 0.0), 0.0);
    assert_eq!(minimal_reveal_scroll_delta(30.0, 10.0, 0.0, 800.0), 0.0);
    assert_eq!(minimal_reveal_scroll_delta(f32::NAN, 30.0, 0.0, 800.0), 0.0);
    // The two rules really are different: the coarse one declines the cut row this one answers.
    assert_eq!(
        coarse_reveal_scroll_delta(790.0, 850.0, 0.0, 800.0, 0.0),
        None
    );
}

/// Iteration 91, second correction: a row the capture has not painted is revealed by the **painted
/// window**, and the answer is settled exactly when the caret's index is inside it.
///
/// The defect this replaces: the earlier pass compared the caret's index against a row count divided
/// out of one estimated row height, which is a statement about a document whose every block is one
/// visual row. On a note that soft-wraps, the viewport holds fewer blocks than that quotient, so a
/// caret just below the fold was answered "already visible" — the reveal declared itself settled,
/// the request was cancelled, and the caret stayed outside no matter how long the reader kept
/// typing. That is the report's shape: eight Enters, a jump, and a caret that never comes back.
///
/// The window is a measurement, so the test states it as one: a viewport that showed eight whole
/// blocks keeps seven of them (plus the margin's two) above the caret's block, whatever those blocks
/// individually weigh.
#[test]
fn an_unpainted_row_lands_by_the_painted_window_and_is_settled_inside_it() {
    let landing = |offset: Option<ListOffset>| {
        offset.map(|offset| (offset.item_ix, f32::from(offset.offset_in_item)))
    };
    // Eight whole blocks were on screen; the caret sits on a row below the last painted one.
    let window = EditorPaintedWindow {
        first_ix: 100,
        last_ix: 107,
        fully_visible: 8,
    };
    // The landing keeps `8 - 1 - 2 = 5` blocks above the caret's, so the caret's block is the last
    // visible one with two blocks of room under it — a run of eight blocks that fit once and
    // therefore fit again.
    assert_eq!(
        landing(unpainted_row_landing(120, &window, 2)),
        Some((115, 0.0))
    );
    // The row immediately past the visible run is the reported case (iteration 116, item 4): the
    // list painted it in its overdraw band, but the window now names only the rows the reader can
    // see, so it must land like any other off-screen row rather than be answered "already visible".
    assert_eq!(
        landing(unpainted_row_landing(108, &window, 2)),
        Some((103, 0.0))
    );
    // A row above the painted run arrives `margin` blocks below the top edge.
    assert_eq!(
        landing(unpainted_row_landing(90, &window, 2)),
        Some((88, 0.0))
    );
    // A margin larger than the distance saturates rather than wrapping above the note's start.
    assert_eq!(
        landing(unpainted_row_landing(1, &window, 2)),
        Some((0, 0.0))
    );
    // Inside the painted run — including the two ends — the caret is on screen already, however the
    // row came to be unpainted: the current frame invalidated it, and the next one paints it.
    // (`ListOffset` has no `PartialEq`, so "none" is asked rather than compared.)
    assert!(unpainted_row_landing(100, &window, 2).is_none());
    assert!(unpainted_row_landing(104, &window, 2).is_none());
    assert!(unpainted_row_landing(107, &window, 2).is_none());
    // A viewport that showed no whole block (one block taller than the window) still reveals: the
    // caret's own block becomes the first visible one rather than the viewport refusing to move.
    let window = EditorPaintedWindow {
        first_ix: 40,
        last_ix: 44,
        fully_visible: 0,
    };
    assert_eq!(
        landing(unpainted_row_landing(50, &window, 2)),
        Some((50, 0.0))
    );
}

/// Iteration 124: an unpainted target is estimated one row at a time only when it is the next row
/// outside the visible window; a farther target (a paste, a cleanup apply) lands once by index.
///
/// The defect this pins: iteration 123 routed every unpainted target through the one-row estimate,
/// so a paste far below the viewport started a small travel, finished it, asked again, and repeated
/// that until the reveal deadline while the caret stayed off screen. Adjacency separates the two
/// honest cases without splitting the rule: local navigation crosses one row, a far jump lands.
#[test]
fn an_unpainted_row_uses_the_one_row_estimate_only_when_it_is_adjacent() {
    let window = EditorPaintedWindow {
        first_ix: 100,
        last_ix: 107,
        fully_visible: 8,
    };
    // The next row below the visible run, and the next row above it, are adjacent crossings.
    assert!(unpainted_row_is_adjacent(108, &window));
    assert!(unpainted_row_is_adjacent(99, &window));
    // A row farther below or above is a landing, not a one-row step.
    assert!(!unpainted_row_is_adjacent(109, &window));
    assert!(!unpainted_row_is_adjacent(120, &window));
    assert!(!unpainted_row_is_adjacent(90, &window));
    // Rows inside the visible run are measured or settled, never estimated.
    assert!(!unpainted_row_is_adjacent(100, &window));
    assert!(!unpainted_row_is_adjacent(107, &window));
    // There is no row above the first block: the window start is not a negative index.
    let top = EditorPaintedWindow {
        first_ix: 0,
        last_ix: 7,
        fully_visible: 8,
    };
    assert!(!unpainted_row_is_adjacent(usize::MAX, &top));
    assert!(unpainted_row_is_adjacent(8, &top));
    // The far case lands once against the fully visible window, not by repeated estimates.
    assert_eq!(
        unpainted_row_landing(
            120,
            &EditorPaintedWindow {
                first_ix: 100,
                last_ix: 107,
                fully_visible: 8,
            },
            0
        )
        .map(|offset| offset.item_ix),
        Some(113)
    );
}

/// Iteration 91, item 4: the reveal lands on an **index**, and that is what makes it exact.
///
/// The defect the delta alone could not fix: `ListState::scroll_by` resolves its distance through the
/// list's measured-height summary, and a virtual list measures only what it paints, so the summary is
/// a lower bound on the document. A distance that crosses unpainted rows therefore lands *short* —
/// above the row it was asked to reveal — which is the report exactly: eight Enters, the editor
/// jumps, and the caret is still outside the viewport.
///
/// The run a landing keeps above the caret is the painted window's own count, not a quotient of the
/// viewport by one row height: the coarse pass knows the caret's own painted height, and dividing by
/// *it* on a note that wraps keeps more blocks above the caret than the viewport can show, which put
/// the caret's row back below the bottom edge — "revealed, and still outside".
#[test]
fn a_reveal_lands_on_the_row_index_rather_than_on_a_measured_distance() {
    // Eight whole blocks were on screen.
    let fully_visible = 8_usize;
    let target = 130_usize;
    // `ListOffset` is not `PartialEq`, so each landing is compared as the pair it is.
    let landing = |offset: Option<ListOffset>| {
        offset.map(|offset| (offset.item_ix, f32::from(offset.offset_in_item)))
    };
    // Downward, no margin: the caret's row is the last visible one, i.e. seven blocks above it.
    assert_eq!(
        landing(reveal_landing_offset(target, 290.0, fully_visible, 0)),
        Some((target - 7, 0.0))
    );
    // With the two-row margin the reveal keeps, the row arrives two blocks above the bottom edge.
    assert_eq!(
        landing(reveal_landing_offset(target, 290.0, fully_visible, 2)),
        Some((target - 5, 0.0))
    );
    // Upward: the row arrives at the top, with the margin above it.
    assert_eq!(
        landing(reveal_landing_offset(90, -290.0, fully_visible, 2)),
        Some((88, 0.0))
    );
    // A window larger than the distance saturates rather than wrapping above the note's start.
    assert_eq!(
        landing(reveal_landing_offset(1, 290.0, fully_visible, 0)),
        Some((0, 0.0))
    );
    // No move is "nothing to travel to" — and may not be read as a settled caret, which is why the
    // answer is an `Option` rather than a zero offset.
    assert_eq!(
        landing(reveal_landing_offset(target, 0.0, fully_visible, 0)),
        None
    );
}

/// Iteration 63 correction: the thumb's progress and a drag's target are the two directions of
/// one mapping, and the round trip must be the identity.
///
/// The defect this pins is not a rounding error. The inverse direction used to take the offset
/// inside a block from GPUI's `bounds_for_item` — the **measured** height of that one row — which
/// answers `None` for every row that has not been laid out, and then collapsed the offset to
/// `px(0.0)`. During a drag the aimed-at block is routinely unrendered, so the position snapped to
/// the top of each block in turn and the note advanced in steps one block tall. That is the jerk
/// the reader reported.
///
/// Both directions now share `stable_block_height`, so for any row height, any block span and any
/// point inside the block the two compose to the identity. A round trip that is the identity is
/// what makes the mapping continuous, and a continuous mapping is what makes a drag track the
/// pointer instead of stepping.
///
/// The identity is stated against the fraction the units **encode**, not against the nominal
/// fraction they were built from. `block_start + fraction * span` is an `f32`, and at
/// `block_start = 900` the spacing is already `2^-14` — so `900.001` is stored as
/// `900.0009765625` and recovers as `0.0009765625`. That is the input's own resolution, not the
/// mapping's error, and it is ~0.0015 px on a 24 px row. Do not loosen the tolerance below to
/// absorb it; the second half of the test is where the input is exact.
#[test]
fn a_scrollbar_unit_survives_the_round_trip_through_a_block_offset() {
    for estimated_row in [18.0_f32, 24.0, 29.0, 44.0] {
        for span in [1_usize, 2, 7, 40] {
            for block_start in [0_usize, 13, 900] {
                for fraction in [0.0_f32, 0.001, 0.25, 0.5, 0.998] {
                    let units = block_start as f32 + fraction * span as f32;
                    let offset =
                        stable_offset_within_block(units, block_start, estimated_row, span);
                    // GPUI reads `offset_in_item` as a distance *into* the block and clamps it at
                    // zero (`list.rs:707`), subtracting it from the item's origin (`list.rs:813`).
                    // A negative value would push the block down instead of scrolling past it.
                    assert!(
                        offset >= px(0.0),
                        "row {estimated_row} span {span} start {block_start}: \
                         the in-block offset must be a non-negative distance, got {offset:?}"
                    );
                    let back = stable_fraction_within_block(offset, estimated_row, span);
                    let encoded = ((units - block_start as f32) / span as f32).clamp(0.0, 0.999);
                    assert!(
                        (back - encoded).abs() < 1e-6,
                        "row {estimated_row} span {span} start {block_start}: \
                         {encoded} came back as {back}"
                    );
                }
            }
        }
    }

    // With no cancellation the input is exactly representable, and the round trip returns it.
    for estimated_row in [18.0_f32, 24.0, 29.0, 44.0] {
        for span in [1_usize, 2, 7, 40] {
            for fraction in [0.0_f32, 0.001, 0.25, 0.5, 0.998] {
                let units = fraction * span as f32;
                let offset = stable_offset_within_block(units, 0, estimated_row, span);
                let back = stable_fraction_within_block(offset, estimated_row, span);
                assert!(
                    (back - fraction).abs() < 1e-6,
                    "row {estimated_row} span {span}: {fraction} came back as {back}"
                );
            }
        }
    }
}

/// The block height is one definition, and it never collapses to zero — a zero height would divide
/// by zero in the forward direction and make the offset meaningless in the inverse one.
#[test]
fn a_stable_block_height_is_at_least_one_row() {
    assert_eq!(stable_block_height(24.0, 1), 24.0);
    assert_eq!(stable_block_height(24.0, 3), 72.0);
    // A block that spans no source line at all still has a row's worth of height.
    assert_eq!(stable_block_height(24.0, 0), 24.0);
    assert_eq!(stable_block_span(&(7..7)), 1);
    assert_eq!(stable_block_span(&(7..12)), 5);
}

/// Iteration 121: the frame resolver is a pure statement about the document and the viewport, so a
/// wheel gesture cannot move the extent and cannot reverse the position.
///
/// The old resolver took three extra arguments — a measured capture, a flag saying whether the list
/// had moved, and an authority enum choosing between them — and that is exactly what made the thumb
/// alternate formulas mid-gesture. The unit is now one document-wide row model, and the position is
/// a monotonic point in it.
#[test]
fn the_scrollbar_frame_cannot_change_its_extent_or_reverse_during_a_wheel_gesture() {
    const TOTAL: f32 = 2_000.0;
    const VISIBLE: f32 = 30.0;
    const STEP: f32 = 12.0;
    let mut previous = 0.0_f32;
    for tick in 0..=40 {
        let top = tick as f32 * STEP;
        let frame = editor_scrollbar_frame_units(TOTAL, VISIBLE, top);
        assert_eq!(frame.total_units, TOTAL);
        assert_eq!(frame.visible_units, VISIBLE);
        assert!(frame.top_units >= previous, "tick {tick} went backwards");
        assert!(
            (frame.top_units - top).abs() < 1e-6,
            "tick {tick} did not report the position it was given"
        );
        assert!(!frame.at_real_bottom);
        previous = frame.top_units;
    }
    // The very bottom of the document is the one frame that reports the end.
    let at_end = editor_scrollbar_frame_units(TOTAL, VISIBLE, TOTAL - VISIBLE);
    assert!(at_end.at_real_bottom);
}

/// The frame clamps into its own document rather than accepting a position from a different one.
#[test]
fn the_scrollbar_frame_clamps_a_position_from_a_stale_document() {
    let frame = editor_scrollbar_frame_units(100.0, 30.0, 1_000.0);
    assert_eq!(frame.total_units, 100.0);
    assert_eq!(frame.visible_units, 30.0);
    assert_eq!(frame.top_units, 100.0);
    assert!(frame.at_real_bottom);

    let empty = editor_scrollbar_frame_units(0.0, 90.0, -5.0);
    assert_eq!(empty.total_units, 1.0);
    assert_eq!(empty.visible_units, 1.0);
    assert!(empty.at_real_bottom);
}

/// Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose
/// lines wrap is not sized as if each of them fitted on one row.
///
/// This is the quantity the drag's gain is made of. The inverse direction multiplies the fraction
/// inside a block by the block's height, and the forward direction divides by the same number; if
/// that height counts source lines instead of painted ones, a block of wrapped prose is short by
/// the wrap factor and a drag moves the note at that fraction of the pointer's rate inside the
/// block, then jumps at the block's end. Sizing it from the capture's own painted rows is what puts
/// the wrap factor in — and it needs no wrap model, because the paint already applied one.
#[test]
fn a_block_is_as_tall_as_its_wrapped_lines_paint() {
    let painted = |top: f32, height: f32, block_index: usize| {
        pointer_row(
            Bounds::new(
                Point {
                    x: px(0.0),
                    y: px(top),
                },
                size(px(400.0), px(height)),
            ),
            block_index,
        )
    };
    // Block 0 is prose that wraps three times per source line; block 1 is a single plain row.
    let rows = vec![
        painted(0.0, 87.0, 0),
        painted(87.0, 87.0, 0),
        painted(174.0, 29.0, 1),
    ];
    assert_eq!(measured_block_line_height(&rows, 0), Some(87.0));
    assert_eq!(measured_block_line_height(&rows, 1), Some(29.0));
    // A block no frame has painted has no measured height, and the caller must fall back.
    assert_eq!(measured_block_line_height(&rows, 2), None);
    // Rows that carry no usable height are ignored rather than dragging the mean to zero.
    let degenerate = vec![painted(0.0, 0.0, 3), painted(0.0, 40.0, 3)];
    assert_eq!(measured_block_line_height(&degenerate, 3), Some(40.0));

    // The two directions of the mapping agree on the measured height, so the round trip still is
    // the identity — and the block is three times the height the source-line estimate gave it.
    let span = 2;
    let metric = 29.0_f32;
    let wrapped = stable_block_height(87.0, span);
    assert!((wrapped - 3.0 * stable_block_height(metric, span)).abs() < 0.001);
    let offset = stable_offset_within_block(1.0, 0, 87.0, span);
    assert!((f32::from(offset) - 87.0).abs() < 0.001);
    assert!((stable_fraction_within_block(offset, 87.0, span) - 0.5).abs() < 1e-6);
}

/// An unpainted block is as tall as **all** of its visual rows, not as one row.
///
/// The visual-row mapping divides a block's own pixel offset by this number and multiplies the
/// quotient by the block's row span, so the denominator is the block's whole painted height. A
/// one-row fallback therefore magnifies a position inside an unpainted paragraph by its span: the
/// thumb jumped forward for the frame before the block was measured and snapped back afterwards (the
/// field's occasional slow stutter under a fast wheel), and a click that named a row inside such a
/// block landed at the block's top (the late settle when the app was still cold). The measured branch
/// is still the authority; the estimate only has to be the right *kind* of number.
#[test]
fn an_unpainted_block_is_estimated_as_its_whole_span() {
    let row_height = 29.0_f32;
    let span = 10.0_f32;
    assert_eq!(
        block_height_or_estimate(Some(312.0), row_height, span),
        312.0,
        "a painted block answers with its own height"
    );
    assert_eq!(
        block_height_or_estimate(None, row_height, span),
        290.0,
        "an unpainted block is ten rows tall, not one"
    );
    assert_eq!(
        block_height_or_estimate(None, row_height, 0.0),
        row_height,
        "a degenerate span still leaves one row"
    );

    // One row into a ten-row unpainted block is one row of the document, not ten.
    let height = block_height_or_estimate(None, row_height, span);
    let position = visual_row_position(100.0, span, row_height, height);
    assert!(
        (position - 101.0).abs() < 0.01,
        "one row of pixels must be one visual row, got {position}"
    );
    // The inverse names the same pixel offset, so the round trip stays the identity.
    let offset = visual_row_offset(100.0, span, 101.0, height);
    assert!(
        (offset - row_height).abs() < 0.01,
        "the inverse must return the same row of pixels, got {offset}"
    );
}

/// The thumb capsule keeps the fraction the scrollbar progress produced.
///
/// The defect this pins (iteration 121, correction): the thumb was a laid-out box, and GPUI snaps
/// layout and quads to device pixels, so its top moved in 0.5 logical px steps while `progress` moved
/// continuously — at the slow tail of a trackpad gesture that reads as the thumb stepping a few times
/// a second. The capsule is painted as a path, which is scaled to device pixels rather than snapped,
/// so the fraction survives into the primitive.
#[test]
fn the_editor_scrollbar_thumb_capsule_keeps_its_fractional_position() {
    let track = Bounds::from_corners(point(px(1165.0), px(36.0)), point(px(1180.0), px(673.0)));
    let capsule = scrollbar_capsule_bounds(track, 184.25, 28.0, 4.0, 7.0);
    assert!((f32::from(capsule.left()) - 1169.0).abs() < 1e-6);
    assert!((f32::from(capsule.right()) - 1176.0).abs() < 1e-6);
    assert!((f32::from(capsule.top()) - 224.25).abs() < 1e-6);
    assert!((f32::from(capsule.bottom()) - 244.25).abs() < 1e-6);

    let path = scrollbar_capsule_path(capsule).expect("a non-degenerate capsule builds");
    assert!(
        (f32::from(path.bounds.top()) - 224.25).abs() < 1e-3,
        "the painted path must keep the fractional top, got {}",
        path.bounds.top()
    );
    assert!(
        (f32::from(path.bounds.bottom()) - 244.25).abs() < 1e-3,
        "the painted path must keep the fractional bottom, got {}",
        path.bounds.bottom()
    );

    // A quarter-pixel more progress is a different painted path: this is the motion the box could
    // not express when its edge rounded back to the same device pixel.
    let later = scrollbar_capsule_bounds(track, 184.5, 28.0, 4.0, 7.0);
    let later_path = scrollbar_capsule_path(later).expect("a non-degenerate capsule builds");
    assert!(
        f32::from(later_path.bounds.top()) > f32::from(path.bounds.top()),
        "a later scroll must paint lower"
    );
    assert!(
        scrollbar_capsule_path(Bounds::from_corners(
            point(px(0.0), px(0.0)),
            point(px(0.0), px(0.0)),
        ))
        .is_none(),
        "a collapsed capsule has nothing to paint"
    );
}

/// A hit deep inside a single soft-wrapped source line is centred on its own row.
///
/// The unit-space pull-up cannot express "1100 px into a block that is one source line tall"; it
/// used to leave such a hit below the viewport entirely. The row geometry can, because it names a
/// pixel offset into the block the list already addresses.
#[test]
fn a_find_hit_deep_inside_a_wrapped_line_is_centred_on_its_row() {
    let rows = [
        pointer_row(row_bounds(0.0, 200.0), 0),
        pointer_row(row_bounds(200.0, 2400.0), 1),
    ];
    let offset = centred_offset_from_rows(&rows, 2, 1, px(1500.0), 800.0)
        .expect("the painted rows describe the wrapped line");
    assert_eq!(offset.item_ix, 1);
    // Row top is 200 + 1500 = 1700; the viewport top has to be 400 px above it.
    assert!((f32::from(offset.offset_in_item) - 1100.0).abs() < 0.5);

    // A hit in the first half of the line pulls the viewport above the block, and then the offset
    // belongs to the previous block rather than to a negative distance.
    let rows = [
        pointer_row(row_bounds(100.0, 400.0), 0),
        pointer_row(row_bounds(500.0, 300.0), 1),
    ];
    let offset = centred_offset_from_rows(&rows, 2, 1, px(10.0), 800.0)
        .expect("the previous block is painted");
    assert_eq!(offset.item_ix, 0);
    assert!((f32::from(offset.offset_in_item) - 10.0).abs() < 0.5);
}

/// A hit in a block no frame has painted yet is not centred by guessing through source units.
///
/// The regression (iteration 115, correction pass): a hit in a later paragraph made the centred
/// reveal fall back to "half a viewport back, in source lines". A wrapped block counts as one line
/// there, so the subtraction crossed into the previous block — or past the document start — and the
/// viewport jumped above the hit, often to offset 0. The row geometry has no answer for a block that
/// has never been laid out, and the reveal keeps that block's own top, which is guaranteed to be on
/// screen, asking again once the block has painted.
#[test]
fn a_hit_in_a_block_no_frame_has_painted_refuses_to_guess_a_pull_up() {
    // Frames painted the first paragraph only. The anchor is the second one: nothing in this
    // snapshot can say how far half a viewport is from its top.
    let rows = [pointer_row(row_bounds(0.0, 1489.0), 0)];
    assert!(
        centred_offset_from_rows(&rows, 3, 2, px(0.0), 257.0).is_none(),
        "a block the frame never laid out has no row to centre"
    );
    // What the retired fallback did instead: it treated a wrapped block as one line, so pulling
    // half a viewport back from the second paragraph's line 2 resolved above the document start.
    let metric = 29.0_f32;
    let target_units = 2.0 - (257.0 / 2.0) / metric;
    assert!(
        target_units < 0.0,
        "the naive pull-up resolves above the document start, which is why it jumped to offset 0"
    );
}

/// Centring degrades explicitly when the painted rows cannot answer.
///
/// "No answer" is not "nothing to do": the caller keeps the unit-space rule, which is bounded and
/// visible even when it is not exactly centred. These are the inputs that reach that fallback.
#[test]
fn row_centring_declines_inputs_it_cannot_measure() {
    // No rows painted yet, a zero item count or a degenerate viewport: no answer.
    assert!(centred_offset_from_rows(&[], 1, 0, px(10.0), 800.0).is_none());
    assert!(
        centred_offset_from_rows(
            &[pointer_row(row_bounds(0.0, 40.0), 0)],
            0,
            0,
            px(10.0),
            800.0
        )
        .is_none()
    );
    assert!(
        centred_offset_from_rows(
            &[pointer_row(row_bounds(0.0, 40.0), 0)],
            1,
            0,
            px(10.0),
            0.0
        )
        .is_none()
    );
    // The anchor's block was not painted: the row geometry cannot place a hit it has never seen.
    assert!(
        centred_offset_from_rows(
            &[pointer_row(row_bounds(0.0, 40.0), 0)],
            4,
            3,
            px(0.0),
            800.0
        )
        .is_none()
    );
    // A hit at the start of the document asks for a top that the list cannot scroll above; the
    // first painted row is the clamp and the hit stays visible rather than being refused.
    let rows = [pointer_row(row_bounds(0.0, 40.0), 0)];
    let offset = centred_offset_from_rows(&rows, 1, 0, px(0.0), 800.0)
        .expect("the first painted row is the clamp");
    assert_eq!(offset.item_ix, 0);
    assert_eq!(f32::from(offset.offset_in_item), 0.0);
}

/// The hit's row is exactly half a viewport into its block: no pull-up, no drift.
#[test]
fn a_hit_on_the_middle_row_of_a_tall_block_lands_without_a_pull_up() {
    let rows = [pointer_row(row_bounds(100.0, 1600.0), 0)];
    let offset =
        centred_offset_from_rows(&rows, 1, 0, px(400.0), 800.0).expect("the tall block is painted");
    assert_eq!(offset.item_ix, 0);
    // Row top 500, desired top 100: the viewport top is the block's own top, so the pull-up is
    // exactly zero and the row sits on the middle line.
    assert_eq!(f32::from(offset.offset_in_item), 0.0);
}

fn pointer_row(bounds: Bounds<Pixels>, block_index: usize) -> EditorPointerRowLayout {
    EditorPointerRowLayout {
        bounds,
        block_index,
        line_index: block_index,
        layout: None,
        visible_offset: 0,
        cells: Rc::new(RefCell::new(Vec::new())),
        image: None,
    }
}

/// One table cell as the pointer sees it. The layout is an empty one: which cell answers for a
/// point depends only on where the cell was painted, never on what is written in it.
fn pointer_cell(left: f32, width: f32, visible_offset: usize) -> EditorPointerCellLayout {
    EditorPointerCellLayout {
        bounds: Bounds::new(
            Point {
                x: px(left),
                y: px(0.0),
            },
            size(px(width), px(20.0)),
        ),
        layout: EditorTextLayout::Rich(TextLayout::default()),
        visible_offset,
        // A one-byte cell whose text sits at `visible_offset` in the row and at byte 0 of a
        // one-line source. The tests that need a different span set it explicitly.
        source: SourceOffset(0)..SourceOffset(1),
    }
}

/// Iteration 129, item 3: a rendered table row is measured through its cell segments. A byte on a
/// cell boundary belongs to the segment that opens there, an empty segment claims its own offset,
/// and a byte past the row falls back to the last segment.
#[test]
fn table_segment_at_byte_prefers_the_cell_that_opens_at_a_boundary() {
    let spans = [(0usize, 5usize), (5, 4), (10, 0)];
    assert_eq!(table_segment_at_byte(spans.into_iter(), 0), Some(0));
    assert_eq!(table_segment_at_byte(spans.into_iter(), 4), Some(0));
    assert_eq!(
        table_segment_at_byte(spans.into_iter(), 5),
        Some(1),
        "the first byte of the second cell is measured in that cell, not at the end of the first"
    );
    assert_eq!(table_segment_at_byte(spans.into_iter(), 8), Some(1));
    assert_eq!(
        table_segment_at_byte(spans.into_iter(), 10),
        Some(2),
        "an empty segment owns its visible offset"
    );
    assert_eq!(
        table_segment_at_byte([(0usize, 5usize)].into_iter(), 9),
        Some(0),
        "past the end falls back to the last segment"
    );
}

fn row_bounds(top: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(
        Point {
            x: px(0.0),
            y: px(top),
        },
        size(px(120.0), px(height)),
    )
}

/// Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the
/// painted band, otherwise the selection stops growing exactly when it should autoscroll.
#[test]
fn drag_selection_resolves_the_closest_row_outside_the_painted_band() {
    let rows = [
        pointer_row(row_bounds(100.0, 20.0), 0),
        pointer_row(row_bounds(120.0, 20.0), 1),
        pointer_row(row_bounds(140.0, 20.0), 2),
    ];
    let point = |y: f32| Point {
        x: px(10.0),
        y: px(y),
    };

    // Inside the band the plain hit test still wins.
    let inside = editor_pointer_row_for_selection(&rows, point(125.0)).expect("row under pointer");
    assert_eq!(inside.block_index, 1);
    assert!(editor_pointer_row_for_point(&rows, point(125.0)).is_some());

    // Below the band the closest row is the last painted one, so the selection reaches its end.
    let below = editor_pointer_row_for_selection(&rows, point(400.0)).expect("closest row below");
    assert_eq!(below.block_index, 2);
    assert!(editor_pointer_row_for_point(&rows, point(400.0)).is_none());

    // Above the band it is the first painted row, so the selection reaches its start.
    let above = editor_pointer_row_for_selection(&rows, point(-40.0)).expect("closest row above");
    assert_eq!(above.block_index, 0);

    // An empty band has nothing to resolve against.
    assert!(editor_pointer_row_for_selection(&[], point(0.0)).is_none());
}

/// Iteration 63: a rendered Markdown table row has no layout of its own — the table places the
/// cells, so the second column's glyphs are not where a layout of the concatenated cells would
/// put them. The cell under the pointer therefore has to answer for the row, and the reason this
/// is a test rather than an assumption is that the two rules it encodes are both load-bearing:
/// a point inside a cell must name *that* cell, and a point in the row's chrome — a column
/// divider, the padding around the table — must name the **nearest** cell rather than nothing,
/// which is what keeps a drag-selection alive as the pointer crosses a column boundary.
#[test]
fn a_table_row_answers_with_the_cell_under_the_pointer() {
    // Three 100px columns with a 1px divider between them, as the renderer lays them out.
    let cells = [
        pointer_cell(0.0, 100.0, 0),
        pointer_cell(101.0, 100.0, 5),
        pointer_cell(202.0, 100.0, 10),
    ];
    let at = |x: f32| Point {
        x: px(x),
        y: px(10.0),
    };
    // Answer with the chosen cell's left edge, which is what distinguishes the three.
    let chosen =
        |x: f32| pointer_cell_for_point(&cells, at(x)).map(|cell| f32::from(cell.bounds.left()));

    // Inside a cell, that cell answers — at its first byte and at its last.
    assert_eq!(chosen(0.0), Some(0.0));
    assert_eq!(chosen(99.9), Some(0.0));
    assert_eq!(chosen(101.0), Some(101.0));
    assert_eq!(chosen(150.0), Some(101.0));
    assert_eq!(chosen(250.0), Some(202.0));
    assert_eq!(chosen(302.0), Some(202.0));

    // In the 1px divider, the nearer of the two neighbours answers. Neither is zero distance, so
    // this is the nearest-cell rule and not the containment rule.
    assert_eq!(chosen(100.2), Some(0.0));
    assert_eq!(chosen(100.8), Some(101.0));

    // Outside the table entirely the edge cell answers, so a drag that leaves the table keeps
    // selecting instead of dying at its edge.
    assert_eq!(chosen(-500.0), Some(0.0));
    assert_eq!(chosen(5000.0), Some(202.0));

    // No cells is no cell answer, so the caller falls back to the row's own layout instead of
    // being handed a cell that does not exist.
    assert!(pointer_cell_for_point(&[], at(10.0)).is_none());
}

/// Iteration 103, item 1a: a click inside an **empty** cell names a byte inside that cell.
///
/// The row's visible text is its cells concatenated, so the pipes and the padding between two cells
/// occupy no visible width. An empty cell's visible range has zero length, so the ordinary mapping
/// answers the end of the run before it — the hidden chrome *ahead* of the cell — and the next
/// keystroke landed in the previous cell. The reader's `+` column produced exactly this: a cell that
/// looked clickable and typed into its neighbour.
///
/// The mapped bytes below are the ones the projection really produces, measured in
/// `a_click_inside_a_table_cell_names_a_byte_inside_that_cell` (`crates/core/tests`): for
/// `| a | b |  |` the empty third cell sits at 11, and the plain mapping answers 3.
#[test]
fn a_click_in_an_empty_table_cell_puts_the_caret_inside_it() {
    let mut cell = pointer_cell(202.0, 100.0, 2);
    cell.source = SourceOffset(11)..SourceOffset(11);
    assert_eq!(
        pointer_cell_source_offset(SourceOffset(3), &cell),
        SourceOffset(11),
        "the empty cell answers its own insertion point, not the previous cell's end"
    );
    // A cell that does hold text still answers inside itself: a mapped byte past its end is pulled
    // back to the end rather than left in the next cell's chrome.
    let mut filled = pointer_cell(101.0, 100.0, 1);
    filled.source = SourceOffset(6)..SourceOffset(7);
    assert_eq!(
        pointer_cell_source_offset(SourceOffset(6), &filled),
        SourceOffset(6)
    );
    assert_eq!(
        pointer_cell_source_offset(SourceOffset(9), &filled),
        SourceOffset(7)
    );
}

/// Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of
/// the viewport, and keep a usable direction on a viewport shorter than two bands.
#[test]
fn drag_selection_autoscroll_ramps_from_the_viewport_edges() {
    // A 400px viewport at y = 100, so the bands are [100, 124] and [476, 500].
    assert_eq!(editor_drag_autoscroll_step(300.0, 100.0, 400.0), None);
    assert_eq!(editor_drag_autoscroll_step(124.0, 100.0, 400.0), None);
    assert_eq!(editor_drag_autoscroll_step(476.0, 100.0, 400.0), None);

    // Inside the bottom band the speed grows from the inner edge outward, and it saturates at the
    // viewport edge instead of growing without bound as the pointer keeps moving away.
    let grazing = editor_drag_autoscroll_step(480.0, 100.0, 400.0).expect("bottom band");
    assert!(grazing > 0.0 && grazing < EDITOR_DRAG_AUTOSCROLL_MAX_STEP);
    assert_eq!(
        editor_drag_autoscroll_step(500.0, 100.0, 400.0),
        Some(EDITOR_DRAG_AUTOSCROLL_MAX_STEP)
    );
    assert_eq!(
        editor_drag_autoscroll_step(900.0, 100.0, 400.0),
        Some(EDITOR_DRAG_AUTOSCROLL_MAX_STEP)
    );

    // The top band is the same ramp with the opposite sign.
    let top_grazing = editor_drag_autoscroll_step(120.0, 100.0, 400.0).expect("top band");
    assert!(top_grazing < 0.0 && top_grazing > -EDITOR_DRAG_AUTOSCROLL_MAX_STEP);
    assert_eq!(
        editor_drag_autoscroll_step(100.0, 100.0, 400.0),
        Some(-EDITOR_DRAG_AUTOSCROLL_MAX_STEP)
    );
    assert_eq!(
        editor_drag_autoscroll_step(-100.0, 100.0, 400.0),
        Some(-EDITOR_DRAG_AUTOSCROLL_MAX_STEP)
    );

    // A viewport too short to hold two bands still autoscrolls instead of dead-locking: the bands
    // are halved, so the midpoint is the only place that does not scroll.
    assert!(editor_drag_autoscroll_step(0.0, 0.0, 20.0).is_some());
    assert!(editor_drag_autoscroll_step(20.0, 0.0, 20.0).is_some());
    assert_eq!(editor_drag_autoscroll_step(10.0, 0.0, 20.0), None);
    // A viewport that has not been laid out yet never scrolls.
    assert_eq!(editor_drag_autoscroll_step(0.0, 0.0, 0.0), None);
}

#[test]
fn caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge() {
    assert_eq!(caret_visibility_scroll_delta(20.0, 20.0, 0.0, 100.0), 0.0);
    assert!(caret_visibility_scroll_delta(-2.0, 20.0, 0.0, 100.0) < 0.0);
    assert!(caret_visibility_scroll_delta(88.0, 20.0, 0.0, 100.0) > 0.0);
}

#[test]
fn edit_reveal_never_recenters_a_caret_that_is_already_visible() {
    assert_eq!(caret_visibility_scroll_delta(70.0, 18.0, 0.0, 100.0), 0.0);
    assert!(caret_visibility_scroll_delta(88.0, 18.0, 0.0, 100.0) > 0.0);
}

#[test]
fn platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range() {
    let mut editor = EditorAdapter::new("alpha beta");
    editor
        .select(SourceOffset(0), SourceOffset(5))
        .expect("selection");
    assert_eq!(
        editor_platform_replacement_range(&editor, Some(&(5..5)), None),
        0..5
    );
}

#[test]
fn list_prefix_source_positions_map_to_body_visual_column_zero() {
    assert_eq!(editor_body_layout_local_byte(0, 6, 18), 0);
    assert_eq!(editor_body_layout_local_byte(5, 6, 18), 0);
    assert_eq!(editor_body_layout_local_byte(9, 6, 18), 3);
    assert_eq!(editor_body_layout_local_byte(99, 6, 18), 18);
}

#[test]
fn rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte() {
    assert_eq!(rename_word_range("alpha beta", 2), 0..5);
    assert_eq!(rename_word_range("alpha beta", 7), 6..10);
    assert_eq!(rename_word_range("тест file", 1), 0..8);
    assert_eq!(rename_word_range("alpha", 0), 0..5);
}

#[test]
fn word_range_utf16_matches_the_rename_segmenter_in_field_offsets() {
    // "alpha beta" in UTF-16 offsets: the same word the rename field would pick, expressed in
    // the units the one-line search fields actually address.
    assert_eq!(word_range_utf16("alpha beta", 2), 0..5);
    assert_eq!(word_range_utf16("alpha beta", 7), 6..10);
    assert_eq!(word_range_utf16("alpha", 0), 0..5);
    assert_eq!(word_range_utf16("", 0), 0..0);
}

#[test]
fn word_range_utf16_counts_astral_characters_as_surrogate_pairs() {
    // "😀" is two UTF-16 units, so the offsets of everything after it shift by one relative to
    // its character index -- exactly the conversion the search field depends on.
    let value = "😀 word";
    assert_eq!(value.encode_utf16().count(), 7);
    assert_eq!(word_range_utf16(value, 4), 3..7);
    assert_eq!(word_range_utf16(value, 0), 0..2);
}

#[test]
fn word_range_utf16_stays_inside_the_field_and_on_its_boundaries() {
    for value in ["alpha beta", "тест file", "😀 word", "a", "  ", ""] {
        let total = value.encode_utf16().count();
        for caret in 0..=total {
            let range = word_range_utf16(value, caret);
            assert!(range.start <= range.end, "{value:?} @{caret} -> {range:?}");
            assert!(range.end <= total, "{value:?} @{caret} -> {range:?}");
            // Both ends must be splittable into UTF-16, which for a scalar value means they land
            // on char boundaries of the original text.
            let start = utf8_offset_for_utf16_in_str(value, range.start, false);
            let end = utf8_offset_for_utf16_in_str(value, range.end, false);
            assert!(value.is_char_boundary(start) && value.is_char_boundary(end));
        }
    }
}

#[test]
fn code_block_header_controls_are_owned_only_by_opening_fence() {
    let source = "```shell\ncommand\n```";
    let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);

    let range = code_block_copy_range(&map, source, 0).expect("opening fence owns copy");
    assert_eq!(source.get(range), Some("command\n"));
    assert_eq!(code_block_copy_range(&map, source, 1), None);
    assert_eq!(code_block_copy_range(&map, source, 2), None);
}

#[test]
fn code_block_copy_range_does_not_skip_source_without_opening_newline() {
    let source = "```shell";
    let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);

    let range = code_block_copy_range(&map, source, 0).expect("opening fence owns copy");
    assert_eq!(range, source.len()..source.len());
}

#[test]
fn code_block_rounding_is_stable_when_fence_markers_toggle() {
    let source = "```shell\ncommand\n```";
    let inactive = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);
    let focused = inkvault_core::display_map::build_display_map(source, Revision(1), 1);

    let inactive_rounding = (0..inactive.blocks.len())
        .map(|index| code_block_rounding(&inactive, index))
        .collect::<Vec<_>>();
    let focused_rounding = (0..focused.blocks.len())
        .map(|index| code_block_rounding(&focused, index))
        .collect::<Vec<_>>();

    assert_eq!(inactive_rounding, focused_rounding);
    assert_eq!(
        inactive_rounding,
        vec![(true, false), (false, false), (false, true)]
    );
}

#[test]
fn match_centred_window_keeps_the_match_and_spends_the_slack_before_it() {
    // A 400-char value whose 10-char match sits in the middle, measured at 10 px per char, in a
    // 300 px line: the budget is 30 chars, so the window is 30 chars wide and the 20 chars of
    // slack are spent a third before the match.
    let window = match_centred_char_window(400, 200, 10, 4000.0, 300.0).expect("window");
    assert_eq!(window.end - window.start, 30);
    assert!(
        window.start <= 200 && window.end >= 210,
        "the match must stay inside the excerpt: {window:?}"
    );
    assert_eq!(window.start, 200 - (30 - 10) / 3);
}

#[test]
fn match_centred_window_places_the_match_left_of_centre() {
    // Placing the match left of centre is what lets the caller clip the tail without losing it.
    let window = match_centred_char_window(400, 200, 4, 4000.0, 300.0).expect("window");
    let before = 200 - window.start;
    let after = window.end - 204;
    assert!(
        before < after,
        "expected more context after the match than before it: {before} vs {after}"
    );
}

#[test]
fn match_centred_window_never_clips_the_front_of_a_long_match() {
    // A match longer than the whole line keeps its head rather than its middle: the reader needs
    // the beginning of the occurrence, and the caller's tail clip must not eat into it.
    let window = match_centred_char_window(400, 100, 80, 4000.0, 100.0).expect("window");
    assert_eq!(window.start, 100);
    assert_eq!(window.end, 110);
}

#[test]
fn match_centred_window_clamps_at_the_end_of_the_value() {
    let window = match_centred_char_window(20, 18, 2, 400.0, 300.0).expect("window");
    assert_eq!(window.end, 20);
    assert!(window.start < 18);
}

#[test]
fn match_centred_window_refuses_degenerate_inputs() {
    // Nothing to centre on: an empty value, an empty match, a match past the end, a degenerate
    // measurement and a line with no room all fall back to the caller's head-anchored cut.
    assert_eq!(match_centred_char_window(0, 0, 0, 0.0, 300.0), None);
    assert_eq!(match_centred_char_window(10, 2, 0, 100.0, 300.0), None);
    assert_eq!(match_centred_char_window(10, 10, 1, 100.0, 300.0), None);
    assert_eq!(match_centred_char_window(10, 2, 1, 0.0, 300.0), None);
    assert_eq!(match_centred_char_window(10, 2, 1, 100.0, 0.0), None);
}

#[test]
fn match_centred_window_is_a_strict_subrange_of_the_value() {
    for char_count in [1usize, 2, 7, 40, 400] {
        for focus_start in 0..char_count {
            for focus_chars in [1usize, 3, char_count] {
                let Some(window) = match_centred_char_window(
                    char_count,
                    focus_start,
                    focus_chars,
                    10.0 * char_count as f32,
                    300.0,
                ) else {
                    continue;
                };
                assert!(window.start < window.end, "{window:?}");
                assert!(window.end <= char_count, "{window:?} exceeds {char_count}");
                assert!(
                    window.start <= focus_start,
                    "the window must not start after the match: {window:?} focus={focus_start}"
                );
            }
        }
    }
}

/// Following the active file must not move a list the reader is already looking at.
///
/// The defect this asserts against (iteration 84, item 3): every activation armed centring, so a
/// click on a row that was already on screen re-centred the list under the cursor. The rule is
/// geometry, and the geometry is what is tested here — a row inside the viewport is left alone, and
/// only a row the viewport clips or does not contain is centred.
#[test]
fn following_reveals_a_row_only_when_the_viewport_does_not_hold_it() {
    let viewport = Bounds {
        origin: gpui::point(px(0.0), px(100.0)),
        size: gpui::size(px(300.0), px(200.0)),
    };
    let row = |top: f32, height: f32| Bounds {
        origin: gpui::point(px(0.0), px(top)),
        size: gpui::size(px(300.0), px(height)),
    };

    assert!(row_rect_is_visible(row(120.0, 20.0), viewport), "inside");
    assert!(
        row_rect_is_visible(row(100.0, 200.0), viewport),
        "a row that exactly fills the viewport is visible, not clipped"
    );
    assert!(
        row_rect_is_visible(row(99.8, 20.0), viewport),
        "sub-pixel layout rounding must not read as clipped"
    );
    assert!(
        !row_rect_is_visible(row(90.0, 20.0), viewport),
        "a row cut by the top edge is not fully visible"
    );
    assert!(
        !row_rect_is_visible(row(290.0, 20.0), viewport),
        "a row cut by the bottom edge is not fully visible"
    );
    assert!(
        !row_rect_is_visible(row(400.0, 20.0), viewport),
        "a row below the viewport is not visible"
    );
    assert!(
        !row_rect_is_visible(row(0.0, 20.0), viewport),
        "a row above the viewport is not visible"
    );
}

/// The filter row is the tab strip's height, and every surface that paints a filter gets that one
/// number (iteration 87, item 2).
///
/// Two separate defects, one constant. The **seam**: the tab strip and the sidebar's filter are the
/// two rows that meet above the file list, and a filter row even a few pixels shorter makes the
/// sidebar's top edge step in under the strip. The **parity**: `render_filter_field` centres a
/// `FILTER_INPUT_HEIGHT` box in its row, so a row of 34 above the right pane and 36 above the
/// sidebar put the two fields — drawn by the same function, with the same padding — one pixel apart.
/// The reader measured the second and reported it as "the right pane's field sits a couple of pixels
/// higher"; the first is why the number cannot simply be lowered to 34 everywhere.
#[test]
fn the_filter_row_is_the_tab_strips_height() {
    assert_eq!(
        FILTER_ROW_HEIGHT, TABBAR_HEIGHT,
        "a shorter filter row steps the sidebar's top edge in under the tab strip"
    );
    const {
        assert!(
            FILTER_INPUT_HEIGHT < FILTER_ROW_HEIGHT,
            "the box has to fit inside the row it is centred in"
        );
    }
}

/// The last row's right half is the block's end (iteration 88, item 3).
///
/// Hidden trailing markers paint no width, so a bolded word's visible end is the only place a
/// reader can aim at to reach the source end after the closing `**`. The threshold is the
/// **midpoint of the final glyph**, not the glyph band's right edge: a click on the right half of
/// the last letter is a click at the end, while its left half still resolves through the interior
/// hit test to the byte before the hidden run. Plain text is unchanged, because the interior hit
/// test already answers the end there.
#[test]
fn a_click_on_the_last_glyph_s_right_half_reaches_the_block_end() {
    // The band: left edge 100, last glyph spans 108..116, so its midpoint is 112.
    assert_eq!(
        pointer_edge_in_band(99.0, 100.0, 112.0, 0, 1),
        PointerEdge::Before,
        "a click left of the first row's band is before the block"
    );
    assert_eq!(
        pointer_edge_in_band(111.9, 100.0, 112.0, 0, 1),
        PointerEdge::Within,
        "the left half of the last glyph stays in the interior"
    );
    assert_eq!(
        pointer_edge_in_band(112.0, 100.0, 112.0, 0, 1),
        PointerEdge::After,
        "the midpoint — the very edge the reader aimed at — reaches the block end"
    );
    assert_eq!(
        pointer_edge_in_band(500.0, 100.0, 112.0, 0, 1),
        PointerEdge::After,
        "and so does the empty margin beyond it"
    );
    assert_eq!(
        pointer_edge_in_band(500.0, 100.0, 112.0, 0, 2),
        PointerEdge::Within,
        "a continuation row's margin is a row edge, not a block edge"
    );
}

/// Iteration 89, item 7: a document shorter than the viewport must not flash a scrollbar while an
/// edit's new row is still unpainted.
///
/// The defect is the age of the evidence, not the arithmetic. The row model can briefly describe a
/// document one row longer than the one that was painted, so pressing Enter on a short note reports
/// "ten of eleven rows visible" for exactly one frame — a scrollable document by the unit
/// arithmetic and a document that fits by every pixel on screen.
///
/// The list's measured maximum offset settles it: zero means every measured row fits, which is a
/// statement about the same prepaint seen from the other side. The fitting frame therefore answers
/// `visible == total`, and the thumb is not drawn — not a shorter thumb, none at all.
#[test]
fn a_document_that_fits_its_viewport_never_flashes_a_scrollbar() {
    let stale = editor_scrollbar_frame_units(11.0, 10.0, 0.0);
    assert!(
        stale.visible_units < stale.total_units,
        "the model is one row short of the painted document — the one-frame flash"
    );
    let fits = editor_scrollbar_frame_content_fits(stale, 0.0);
    assert_eq!(fits.visible_units, fits.total_units);
    assert!(
        vertical_scrollbar_geometry(800.0, fits.visible_units / fits.total_units, 0.0, 20.0)
            .is_none(),
        "nothing to drag: the bar is absent, not short"
    );
    // A document that really does scroll keeps the units it was given: the reconciliation is not a
    // clamp on the extent, and a one-frame-short visible count on a long note still describes a
    // track.
    let scrollable = editor_scrollbar_frame_content_fits(stale, 120.0);
    assert_eq!(scrollable.visible_units, 10.0);
    assert!(
        vertical_scrollbar_geometry(
            800.0,
            scrollable.visible_units / scrollable.total_units,
            0.0,
            20.0
        )
        .is_some(),
        "a note with scrollable distance left keeps its bar"
    );
    // A list that has not been laid out answers with no number at all, and no number is not a
    // measurement that the document fits.
    assert_eq!(
        editor_scrollbar_frame_content_fits(stale, f32::NAN).visible_units,
        10.0
    );
}

/// Iteration 89, item 4; refined in iteration 90, item 6: no drag region may wrap an **interactive**
/// child, and exactly one builder may wrap text.
///
/// Windows answers `WM_NCHITTEST` from control-area hitboxes in paint order, and a region that
/// carries `HTCAPTION` **and** contains a button answers for the button too — the button stops
/// minimizing, maximizing and closing. The rule is structural, so the guard is a scan of the one
/// file that builds control areas.
///
/// A label is the one honest exception: text has no hitbox of its own, so a caption's modified time
/// can both show itself and move the window, which is what a title bar's text does everywhere. That
/// exception is named ([`drag_text`]) and is pinned to exactly one child — the text argument — so a
/// second drag builder cannot quietly appear under cover of "it is only text".
#[test]
fn no_drag_region_wraps_a_child() {
    let caption = include_str!("caption.rs");
    let lines: Vec<&str> = caption.lines().collect();
    let mut drag_regions = 0;
    let mut text_regions = 0;
    for (index, line) in lines.iter().enumerate() {
        // The prose above each pad names the area it creates; only the builder is the claim.
        if line.trim_start().starts_with("//") || !line.contains("WindowControlArea::Drag") {
            continue;
        }
        drag_regions += 1;
        let start = (0..=index)
            .rev()
            .find(|&candidate| {
                let trimmed = lines[candidate].trim_start();
                trimmed.starts_with("fn ")
                    || trimmed.starts_with("pub(super) fn ")
                    || trimmed.starts_with("pub(crate) fn ")
            })
            .expect("every control area is built inside a function");
        let end = ((start + 1)..lines.len())
            .find(|&candidate| lines[candidate] == "}")
            .expect("a top-level function closes at column zero");
        let body = lines[start..=end].join("\n");
        if lines[start].contains("fn drag_text") {
            text_regions += 1;
            assert_eq!(
                body.matches(".child(").count(),
                1,
                "the text drag region may build exactly its label, not a control: {body}"
            );
            assert!(
                body.contains(".child(text.into())"),
                "the text drag region's only child is the text it was given: {body}"
            );
            continue;
        }
        assert!(
            !body.contains(".child("),
            "{} builds a drag region around a child, which makes the child stop answering: {body}",
            lines[start]
        );
    }
    assert_eq!(
        text_regions, 1,
        "`drag_text` is the single text-bearing drag region"
    );
    assert!(
        drag_regions >= 3,
        "the fixed pad, the filler and the text region are the drag regions this guards"
    );
    // Buttons name their area through a parameter, so the scan above is exactly the drag regions.
    assert!(
        caption.contains(".window_control_area(area)"),
        "the caption buttons are still control areas, not handlers"
    );
    let window = include_str!("mod.rs");
    assert!(
        !window.contains(".window_control_area("),
        "control areas are built in caption.rs only, where the no-child rule is checked"
    );
    assert!(
        window.contains("drag_text("),
        "the header's own text uses the text drag region, so the visible fragment moves the window"
    );
}

/// Iteration 90, item 7: the create gesture's follow-up waits for the note to actually be on
/// screen.
///
/// A pinned tab answers `RefusedLocked` and keeps showing the old file. Running the follow-up
/// anyway ("put the caret at the start of the new note") is what moved the *pinned* note's caret to
/// its first line. An answer alone is not enough either: the model has to agree that the active tab
/// shows the created file.
#[test]
fn a_created_notes_follow_up_waits_for_it_to_be_on_screen() {
    let created = FileId(7);
    assert!(!created_note_is_on_screen(
        NavigationOutcome::RefusedLocked,
        Some(FileId(3)),
        created
    ));
    assert!(!created_note_is_on_screen(
        NavigationOutcome::Unsupported,
        Some(created),
        created
    ));
    assert!(created_note_is_on_screen(
        NavigationOutcome::Opened,
        Some(created),
        created
    ));
    assert!(created_note_is_on_screen(
        NavigationOutcome::AlreadyShown,
        Some(created),
        created
    ));
    assert!(
        !created_note_is_on_screen(NavigationOutcome::Opened, Some(FileId(3)), created),
        "the model is the authority on what the tab shows"
    );
}

/// Iteration 116, correction 3: a held arrow key is one continuous reveal travel.
///
/// The report was that the crossing animation vanished after the first press, and sometimes at
/// random while pressing down. The travel used to be a one-shot tween started per request, so a
/// press that landed inside the previous tween either restarted the eased curve from zero or was
/// dropped by the "same distance" guard. The travel is now retargeted instead: a new press adds its
/// distance, a fresh measurement of the same line replaces it.
#[test]
fn a_reveal_travel_is_retargeted_by_the_caret_line_and_never_restarted() {
    // No travel: the request is the whole distance.
    assert_eq!(retarget_reveal_travel(None, 4, 25.0), (4, 25.0));
    // A new press while 25 px are still owed: the caret moved one row further, so both are owed.
    assert_eq!(retarget_reveal_travel(Some((4, 25.0)), 5, 29.0), (5, 54.0));
    // The deferred pass re-asking for the same line: this is a fresh measurement, not another
    // press, so it replaces what is left instead of adding to it.
    assert_eq!(retarget_reveal_travel(Some((4, 25.0)), 4, 12.0), (4, 12.0));
    // Upward distances are negative and add just the same.
    assert_eq!(
        retarget_reveal_travel(Some((9, -8.0)), 10, -29.0),
        (10, -37.0)
    );
    // An approximate estimate corrected by a measurement of the same line: the correction wins,
    // including when it points the other way (the estimate overshot).
    assert_eq!(retarget_reveal_travel(Some((7, -29.0)), 7, 3.0), (7, 3.0));
}

/// Iteration 116, correction 3: the reveal travel eases out geometrically and converges, so one
/// driver loop is the whole animation.
#[test]
fn a_reveal_travel_applies_a_fraction_of_its_remainder_each_frame() {
    // Repeating the step is monotone towards zero and never crosses it.
    let mut remaining = 29.0_f32;
    let mut frames = 0;
    while remaining.abs() > 0.5 {
        let step = reveal_travel_step(remaining);
        assert!(
            step.abs() < remaining.abs() + f32::EPSILON,
            "a step never overshoots what is owed"
        );
        remaining -= step;
        frames += 1;
        assert!(
            frames < 40,
            "the travel converges instead of running forever"
        );
    }
    // The same 126 ms feel the page turn has: nine 14 ms frames carry ~97% of the distance.
    let eased = (0..9).fold(29.0_f32, |left, _| left - reveal_travel_step(left));
    assert!(eased < 29.0 * 0.1, "nine frames carry the whole travel");
    // A negative travel converges the same way, and degenerate input asks for no motion.
    assert!(reveal_travel_step(-29.0) < 0.0);
    assert_eq!(reveal_travel_step(f32::NAN), 0.0);
    assert_eq!(reveal_travel_step(0.0), 0.0);
}

/// Initial indexing trusts committed metadata that already matches the tree node's `(mtime, size)`
/// pair instead of re-reading and re-upserting every note on each open. This is the startup path
/// that used to rewrite 54k notes (741 MB) on a large vault even when nothing had changed.
#[test]
fn initial_index_skips_unchanged_metadata_and_preserves_existing_body() {
    use inkvault_core::{
        QueryGeneration, VaultRoot,
        vault::{
            scan_vault,
            storage::{PlainFolderStorage, VaultStorage},
        },
    };
    use inkvault_search_index::{IndexDocument, IndexWriter, SearchDatabase};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let temp = std::env::temp_dir().join(format!(
        "inkvault-iter122-initial-index-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&temp).expect("temp vault");
    std::fs::write(temp.join("note.md"), "noteactualbody").expect("note");
    std::fs::write(temp.join("fresh.md"), "freshbodyword").expect("fresh note");
    let root = VaultRoot::open(&temp).expect("vault root");
    let tree = scan_vault(&root, 1).expect("tree scan");
    let storage: Arc<dyn VaultStorage> = Arc::new(PlainFolderStorage::open(root.clone()));
    let index_path = temp.join("cache").join("index.sqlite");
    let writer = IndexWriter::spawn(index_path.clone(), 64).expect("writer");
    let note_node = tree
        .by_path(&inkvault_core::VaultRelativePath("note.md".into()))
        .expect("note node");
    let stored = StoredFileMeta::from_node(note_node);
    writer
        .upsert_latest(IndexDocument {
            relative_path: "note.md".into(),
            file_name: "note.md".into(),
            title: None,
            body: "sentinelmarker".into(),
            mtime_ns: stored.mtime_ns,
            size_bytes: stored.size_bytes,
            content_hash: None,
        })
        .expect("seed index");
    writer.flush().expect("flush seed");

    let (tx, rx) = async_channel::bounded(64);
    start_initial_index(storage, tree, None, writer.clone(), tx, false);
    let finished = loop {
        if let AppEvent::IndexFinished {
            indexed,
            total,
            failed,
        } = rx.recv_blocking().expect("event channel")
        {
            break (indexed, total, failed);
        }
    };
    assert_eq!(finished, (2, 2, 0));
    writer.flush().expect("flush initial index");
    let database = SearchDatabase::open(&index_path).expect("read index");
    assert_eq!(
        database
            .search(QueryGeneration(1), "sentinelmarker")
            .expect("search skipped body")
            .len(),
        1,
        "an unchanged note must not be re-read and overwritten"
    );
    assert!(
        database
            .search(QueryGeneration(2), "noteactualbody")
            .expect("search source body")
            .is_empty()
    );
    assert_eq!(
        database
            .search(QueryGeneration(3), "freshbodyword")
            .expect("search fresh body")
            .len(),
        1,
        "a missing note is still read and indexed"
    );
    writer.shutdown();
    drop(database);
    let _ = std::fs::remove_dir_all(&temp);
}

/// Iteration 123, item 8: a first click that brings focus into the find field selects all of its
/// text; a click on an already focused field, Shift-click or a multi-click keeps ordinary caret or
/// word placement so the reader can append to the query.
#[test]
fn a_find_field_click_that_acquires_focus_selects_all() {
    use super::find::find_pointer_selects_all;
    assert!(find_pointer_selects_all(false, 1, false));
    assert!(!find_pointer_selects_all(true, 1, false));
    assert!(!find_pointer_selects_all(false, 2, false));
    assert!(!find_pointer_selects_all(false, 1, true));
}

/// Iteration 123, item 9 / iteration 129, item 1: a tab holds ordered panes; "Open in Split" adds a
/// pane to the active tab and makes it active; a locked tab refuses pane-layout changes **and**
/// changing the file of its active pane, while switching focus between panes stays allowed.
#[test]
fn split_panes_open_activate_close_and_respect_the_tab_lock() {
    use inkvault_core::{
        VaultRelativePath, VaultRoot,
        session::VaultSession,
        vault::{
            VaultDecorations, VaultInstanceLock, scan_vault,
            storage::{PlainFolderStorage, VaultStorage},
        },
    };
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let temp = std::env::temp_dir().join(format!(
        "inkvault-iter123-split-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&temp).expect("temp vault");
    for name in ["a.md", "b.md", "c.md"] {
        std::fs::write(temp.join(name), format!("body of {name}")).expect("note");
    }
    let root = VaultRoot::open(&temp).expect("vault root");
    let tree = scan_vault(&root, 1).expect("tree scan");
    let lock = VaultInstanceLock::acquire(&root).expect("instance lock");
    let storage: Arc<dyn VaultStorage> = Arc::new(PlainFolderStorage::open(root.clone()));
    let mut model = VaultModel::new(
        root,
        tree,
        lock,
        VaultSession::default(),
        VaultDecorations::default(),
        storage,
        None,
    );
    let file = |model: &VaultModel, name: &str| {
        model
            .tree
            .by_path(&VaultRelativePath(name.into()))
            .expect("tree node")
            .id
    };
    let a = file(&model, "a.md");
    let b = file(&model, "b.md");
    let c = file(&model, "c.md");

    let tab = model.open_new_tab(a);
    let first = model.active_pane_id().expect("first pane");
    let second = model.open_in_split(b).expect("second pane");
    assert_eq!(model.active_tab, Some(tab));
    assert_eq!(model.active_tab().expect("tab").panes.len(), 2);
    assert_eq!(model.active_file(), Some(b), "the new pane becomes active");
    assert_eq!(
        model.pane_showing_file(a),
        Some((tab, first)),
        "the sidebar finds the file in its pane"
    );
    assert_eq!(model.tab_for_pane(second), Some(tab));

    // One file, one pane per tab (iteration 123 follow-up): neither "Open in Split" nor
    // navigation accepts a second copy of a file the tab already shows in another pane.
    assert!(model.active_tab_shows_file_in_other_pane(a));
    assert_eq!(
        model.open_in_split(a),
        None,
        "a file already shown in the tab is never duplicated"
    );
    assert_eq!(
        model.open_in_split(b),
        None,
        "even the active pane's own file is refused as a split duplicate"
    );
    assert_eq!(model.navigate_active(a), tab);
    assert_eq!(
        model.active_file(),
        Some(b),
        "navigation to a file open in another pane is refused"
    );

    assert!(model.activate_pane(first));
    assert_eq!(model.active_file(), Some(a));
    assert!(model.set_tab_locked(tab, true));
    assert_eq!(
        model.open_in_split(c),
        None,
        "a locked tab refuses new panes"
    );
    assert!(model.navigate_active(c) == tab);
    assert_eq!(
        model.active_file(),
        Some(a),
        "a locked tab refuses to change the file in its active pane"
    );
    assert_eq!(
        model.active_tab().expect("tab").current_file(),
        Some(a),
        "the tab title stays on the locked pane's file"
    );
    assert!(
        model.activate_pane(second),
        "switching focus between panes of a locked tab is allowed"
    );
    assert_eq!(model.active_file(), Some(b));
    assert!(model.activate_pane(first));
    assert_eq!(model.active_file(), Some(a));
    assert!(
        !model.close_pane(second),
        "a locked tab refuses pane removal"
    );

    assert!(model.set_tab_locked(tab, false));
    assert!(model.close_pane(second));
    assert_eq!(model.active_tab().expect("tab").panes.len(), 1);
    assert_eq!(model.active_file(), Some(a));
    assert!(model.navigate_active(c) == tab);
    assert_eq!(
        model.active_file(),
        Some(c),
        "an unlocked tab navigates its pane again"
    );
    // History changes the file too, so a locked tab refuses it at the model backstop as well.
    assert!(model.set_tab_locked(tab, true));
    assert_eq!(
        model.go_back(),
        None,
        "a locked tab refuses history navigation"
    );
    assert_eq!(model.active_file(), Some(c));
    assert!(model.set_tab_locked(tab, false));
    assert_eq!(model.go_back(), Some(a));
    assert!(
        !model.close_pane(first),
        "the last pane is never closed here"
    );

    // Session persistence keeps panes and the active pane, and a legacy flow still loads.
    let mut panes_model_tab = model.active_tab().expect("tab").clone();
    panes_model_tab
        .panes
        .push(crate::models::vault_model::TabPane {
            id: PaneId(99),
            current_file: Some(a),
            back: vec![b],
            forward: Vec::new(),
        });
    panes_model_tab.active_pane = 1;
    assert_eq!(panes_model_tab.current_file(), Some(a));
}

/// The inactive split pane's scrollbar maps progress to a list offset and back as the identity
/// (iteration 123 follow-up).
///
/// A pane's scrollbar reads the pane's own list, its own visual-row model and its own captured
/// rows. The defect this guards: if the two directions disagreed about the extent, dragging an
/// inactive pane's thumb would jump instead of tracking the pointer — the same failure the active
/// editor's scrollbar was built to avoid.
#[test]
fn split_pane_scrollbar_round_trips_visual_rows() {
    let list = ListState::new(0, ListAlignment::Top, px(EDITOR_LIST_OVERDRAW_PX));
    let item_count = 4usize;
    list.reset(item_count);
    let block_rows = vec![2.0_f32, 1.0, 4.0, 1.0];
    let (prefix_rows, total_rows) = visual_row_prefix(&block_rows);
    let model = EditorVisualRowsModel {
        document_id: DocumentId(1),
        columns: 80,
        block_count: item_count,
        source_line_count: 4,
        code_block_wrap: true,
        reading_mode: false,
        show_markdown_source: false,
        revision: Revision(1),
        measured_at: Instant::now(),
        block_rows,
        prefix_rows,
        total_rows,
    };
    let row_height = 20.0_f32;
    let viewport_height = 60.0_f32;
    let frame = split_scrollbar_frame_units(
        &list,
        Some(&model),
        &[],
        row_height,
        viewport_height,
        item_count,
    );
    assert_eq!(frame.total_units, total_rows);
    assert_eq!(
        frame.visible_units, 3.0,
        "the viewport holds three visual rows"
    );
    assert_eq!(frame.top_units, 0.0);
    assert!(!frame.at_real_bottom);

    for target_progress in [0.25_f32, 0.5, 0.75] {
        let offset = split_scrollbar_target_offset(
            &list,
            Some(&model),
            &[],
            row_height,
            target_progress,
            viewport_height,
            item_count,
        );
        list.scroll_to(offset);
        let frame = split_scrollbar_frame_units(
            &list,
            Some(&model),
            &[],
            row_height,
            viewport_height,
            item_count,
        );
        let progress =
            scrollbar_progress_from_units(frame.top_units, frame.total_units, frame.visible_units);
        assert!(
            (progress - target_progress).abs() < 0.01,
            "progress {progress} should round-trip from {target_progress}"
        );
    }

    // The bottom request is the past-the-end item, which ListState clamps to the real bottom
    // (bottom padding included), and the frame then reports the end.
    let end = split_scrollbar_target_offset(
        &list,
        Some(&model),
        &[],
        row_height,
        1.0,
        viewport_height,
        item_count,
    );
    assert_eq!(end.item_ix, item_count);
    list.scroll_to(ListOffset {
        item_ix: item_count - 1,
        offset_in_item: px(0.0),
    });
    let bottom = split_scrollbar_frame_units(
        &list,
        Some(&model),
        &[],
        row_height,
        viewport_height,
        item_count,
    );
    let max_top = bottom.total_units - bottom.visible_units;
    list.scroll_to(ListOffset {
        item_ix: item_count - 1,
        offset_in_item: px(20.0),
    });
    let at_end = split_scrollbar_frame_units(
        &list,
        Some(&model),
        &[],
        row_height,
        viewport_height,
        item_count,
    );
    assert!(
        at_end.top_units >= max_top - 0.01 || at_end.at_real_bottom,
        "the last block's bottom offset reaches the end of the track"
    );

    // Without a model that matches the list, one row per block is the honest fallback and the
    // target still names an item inside the list.
    let fallback =
        split_scrollbar_frame_units(&list, None, &[], row_height, viewport_height, item_count);
    assert_eq!(fallback.total_units, item_count as f32);
    let fallback_target = split_scrollbar_target_offset(
        &list,
        None,
        &[],
        row_height,
        0.5,
        viewport_height,
        item_count,
    );
    assert!(fallback_target.item_ix < item_count);
}

/// A pane switch saves the leaving pane's scroll and restores the entering pane's from the same
/// anchor: the source line of the top block plus the sub-block pixel offset.
#[test]
fn split_pane_scroll_anchor_round_trips_through_the_projection() {
    let source = "first line\nsecond line\nthird line\nfourth line\nfifth line\nsixth line";
    let map = build_plain_display_map(source, Revision(1));
    let list = ListState::new(
        map.blocks.len(),
        ListAlignment::Top,
        px(EDITOR_LIST_OVERDRAW_PX),
    );
    let target_ix = 3.min(map.blocks.len() - 1);
    let offset_px = 7.0_f32;
    list.scroll_to(ListOffset {
        item_ix: target_ix,
        offset_in_item: px(offset_px),
    });
    let (top_line, saved_offset_px) = split_pane_scroll_anchor(&list, &map);
    assert_eq!(top_line, map.blocks[target_ix].line_index);
    assert_eq!(saved_offset_px, 7);

    // A fresh list (a surface created for the pane that just became inactive) restores the same
    // place from the anchor alone.
    let restored = ListState::new(
        map.blocks.len(),
        ListAlignment::Top,
        px(EDITOR_LIST_OVERDRAW_PX),
    );
    restored.scroll_to(split_pane_scroll_offset(
        &map,
        top_line,
        saved_offset_px as f32,
    ));
    let top = restored.logical_scroll_top();
    assert_eq!(top.item_ix, target_ix);
    assert_eq!(f32::from(top.offset_in_item), offset_px);

    // The same anchor resolves against a re-projected document: the source line names the block,
    // not the old index.
    let reparsed = build_plain_display_map(&format!("intro\n{source}"), Revision(2));
    let shifted = split_pane_scroll_offset(&reparsed, top_line, saved_offset_px as f32);
    assert_eq!(
        reparsed.blocks[shifted.item_ix].line_index, top_line,
        "the restored block carries the saved source line"
    );
    assert_eq!(f32::from(shifted.offset_in_item), offset_px);
}
