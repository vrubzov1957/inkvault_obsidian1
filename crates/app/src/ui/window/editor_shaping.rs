//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_shaping::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn editor_block_layout_for_line(
    layouts: &[EditorBlockLayout],
    line_index: usize,
) -> Option<&EditorBlockLayout> {
    // This is frame-local geometry and normally contains only the materialized viewport rows.
    // A compact linear scan is cheaper than rebuilding/hash-touching a map on every scroll frame,
    // and mirrors Nexus' painted-item geometry ownership.
    layouts
        .iter()
        .find(|layout| layout.line_index == line_index)
}

/// The range sets a painted row can be decorated by, as one value.
///
/// Grouped for the same reason `editor_block::HighlightOverlays` is: four parallel slice arguments
/// are four arguments a caller can transpose without the compiler noticing, and the arity is what
/// pushed this function past the argument-count lint in the first place.
pub(super) struct DynamicDecorationRanges<'a> {
    pub(super) search_matches: &'a [Range<SourceOffset>],
    pub(super) find_matches: &'a [Range<SourceOffset>],
    pub(super) misspellings: &'a [Range<SourceOffset>],
    /// The words an autocorrection just replaced (ADR-0090).
    pub(super) corrections: &'a [Range<SourceOffset>],
}

pub(super) fn editor_block_has_dynamic_decorations(
    block: &VisualBlock,
    caret: Option<SourceOffset>,
    selection: Option<&Range<SourceOffset>>,
    ranges: DynamicDecorationRanges<'_>,
    read_aloud_offset: Option<SourceOffset>,
) -> bool {
    let block_start = block.source.start.0;
    let block_end = block.source.end.0;
    let overlaps = |ranges: &[Range<SourceOffset>]| {
        ranges
            .iter()
            .any(|range| range.start.0 < block_end && range.end.0 > block_start)
    };
    caret.is_some_and(|caret| caret.0 >= block_start && caret.0 <= block_end)
        // The *same* predicate the renderer asks before it paints a selection band, not a second
        // spelling of it (iteration 94, item 1). The interval test that stood here
        // (`start < block_end && end > block_start`) answers "does the selection overlap this row's
        // bytes", which is the right question for a row that owns bytes and the wrong one for a row
        // that owns none: an empty line's `source` is `n..n`, so a selection that *starts* at `n` is
        // rejected by `start < block_end` even though it runs straight through the row. That row then
        // took the static cache with `BlockDecorations::default()`, and
        // `PreparedBlock::selection_covers_row` -- the flag the band is painted from -- was computed
        // from no selection at all. Asking the renderer's own function makes the gate and the paint
        // one answer, so a case the interval misses cannot become a row the paint never sees.
        || editor_block::selection_covers_block(selection, &block.source)
        || overlaps(ranges.search_matches)
        // The find bar's matches are outlined rather than highlighted, so they do not appear in
        // `prepared.highlights` at all -- which is exactly why they have to be asked about
        // separately. Without this the block would take the cached static path and every match
        // outline on it would vanish.
        || overlaps(ranges.find_matches)
        || overlaps(ranges.misspellings)
        // The correction underline is a `HighlightStyle`, so it would survive the static path only if
        // the cached block had been prepared with it -- and the cache key is the revision, not the
        // applied record. A block holding a correction therefore has to be asked about by name, the
        // same way the find outlines are.
        || overlaps(ranges.corrections)
        // The spoken-row band is painted from the shaped layout, so the row that carries it must
        // stay on the rich path where a `TextLayout` exists.
        || read_aloud_offset.is_some_and(|offset| offset.0 >= block_start && offset.0 <= block_end)
}

pub(super) fn editor_block_is_shaped_line_eligible(prepared: &editor_block::PreparedBlock) -> bool {
    !prepared.text.is_empty()
        && !prepared.text.contains('\n')
        && !prepared.is_rule
        && !prepared.is_code
        && !prepared.is_blank
        && !prepared.is_hidden_only
        && prepared.image.is_none()
        && prepared.hanging_prefix_byte.is_none()
        && prepared.primary_style != inkvault_core::display_map::TextStyleId::Quote
        && prepared
            .highlights
            .iter()
            .all(|(_, style)| style.fade_out.is_none())
}

pub(super) fn editor_shaped_text_runs(
    prepared: &editor_block::PreparedBlock,
    font_family: &str,
) -> Vec<TextRun> {
    let base_color = Hsla::from(editor_block::color(prepared.primary_style));
    let base_font = font(font_family.to_owned());
    let mut runs = Vec::with_capacity(
        prepared
            .highlights
            .len()
            .saturating_mul(2)
            .saturating_add(1),
    );
    let mut cursor = 0usize;

    let push_base = |runs: &mut Vec<TextRun>, len: usize| {
        if len == 0 {
            return;
        }
        runs.push(TextRun {
            len,
            font: base_font.clone(),
            color: base_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    };

    for (range, style) in &prepared.highlights {
        // `TextRun::len` is a byte count and GPUI slices the line with it, so a length that ends
        // inside a character aborts the process in the platform text system. `prepare` snaps its
        // boundaries (iteration 84); this is the second lock on the same door, because the cost of
        // being wrong here is not a wrong colour, it is the window disappearing.
        let start = prepared
            .text
            .floor_char_boundary(range.start.min(prepared.text.len()));
        let end = prepared
            .text
            .ceil_char_boundary(range.end.min(prepared.text.len()));
        if start >= end || end <= cursor {
            continue;
        }
        let start = start.max(cursor);
        push_base(&mut runs, start.saturating_sub(cursor));

        let mut run_font = base_font.clone();
        if let Some(weight) = style.font_weight {
            run_font.weight = weight;
        }
        if let Some(font_style) = style.font_style {
            run_font.style = font_style;
        }
        runs.push(TextRun {
            len: end - start,
            font: run_font,
            color: style.color.unwrap_or(base_color),
            background_color: style.background_color,
            underline: style.underline,
            strikethrough: style.strikethrough,
        });
        cursor = end;
    }
    push_base(&mut runs, prepared.text.len().saturating_sub(cursor));
    if runs.is_empty() && !prepared.text.is_empty() {
        push_base(&mut runs, prepared.text.len());
    }
    #[cfg(debug_assertions)]
    {
        // The invariant GPUI needs, stated where it is created: every run boundary is a character
        // boundary and the runs cover the row exactly. A test that feeds a misaligned decoration
        // through `prepare` fails here with a byte offset instead of taking the harness down.
        let mut boundary = 0usize;
        for run in &runs {
            boundary += run.len;
            debug_assert!(
                prepared.text.is_char_boundary(boundary),
                "a font run ends inside a character at byte {boundary} of {:?}",
                prepared.text
            );
        }
        debug_assert_eq!(
            boundary,
            prepared.text.len(),
            "the runs must cover the whole row"
        );
    }
    runs
}

pub(super) fn shape_editor_static_line(
    prepared: &editor_block::PreparedBlock,
    font_family: &str,
    editor_font_size: f32,
    ui_zoom: f32,
    reading_mode: bool,
    window: &mut Window,
) -> ShapedLine {
    let font_scale = (editor_font_size / 16.0).clamp(0.75, 1.75) * ui_zoom;
    let text: SharedString = prepared.text.clone().into();
    let runs = editor_shaped_text_runs(prepared, font_family);
    window.text_system().shape_line(
        text,
        px(editor_block::font_px_for_mode(prepared.primary_style, reading_mode) * font_scale),
        &runs,
        None,
    )
}

pub(super) fn shape_editor_number(
    value: usize,
    font_family: &str,
    editor_font_size: f32,
    ui_zoom: f32,
    window: &mut Window,
) -> ShapedLine {
    let font_scale = (editor_font_size / 16.0).clamp(0.75, 1.75) * ui_zoom;
    let text = value.to_string();
    let shared: SharedString = text.clone().into();
    let runs = [TextRun {
        len: text.len(),
        font: font(font_family.to_owned()),
        color: Hsla::from(TEXT_MUTED),
        background_color: None,
        underline: None,
        strikethrough: None,
    }];
    window.text_system().shape_line(
        shared,
        px(editor_block::font_px(inkvault_core::display_map::TextStyleId::Body) * font_scale),
        &runs,
        None,
    )
}

pub(super) fn code_block_rounding(map: &DisplayMap, index: usize) -> (bool, bool) {
    let Some(block) = map.blocks.get(index) else {
        return (false, false);
    };
    let Some(part) = block.code_block else {
        return (false, false);
    };
    let previous = index.checked_sub(1).and_then(|i| map.blocks.get(i));
    let next = map.blocks.get(index + 1);

    // Fence marker visibility is an editing affordance, not block geometry. Keep the same
    // connected code surface and outer spacing whether the active code group reveals ```/~~~
    // source markers or hides them. This avoids the inactive state degenerating into three
    // detached background strips and keeps focus changes layout-stable.
    let round_top = match part {
        CodeBlockPart::OpeningFence => true,
        CodeBlockPart::Body => previous.is_none_or(|previous| previous.code_block.is_none()),
        CodeBlockPart::ClosingFence => false,
    };
    let round_bottom = match part {
        CodeBlockPart::ClosingFence => true,
        CodeBlockPart::Body => next.is_none_or(|next| next.code_block.is_none()),
        CodeBlockPart::OpeningFence => false,
    };
    (round_top, round_bottom)
}

/// The opening-fence row of the fenced block `index` belongs to.
///
/// A fenced block is a contiguous run of rows, and every identity the block owns — its painted
/// surface, its copy range and the reader's temporary zoom — has to be resolved from that run rather
/// than from the row the pointer happened to press. The opening fence is the row that carries the
/// block's chrome, so it is the natural anchor: it is stable while the caret moves through the body,
/// which is what lets one `−`/`+` press resize every row (iteration 116, item 1).
///
/// `None` for a row outside a fence, which is every ordinary paragraph, heading and table.
pub(super) fn code_block_group_anchor(map: &DisplayMap, index: usize) -> Option<usize> {
    map.blocks.get(index)?.code_block?;
    let mut anchor = index;

    while anchor > 0 && map.blocks.get(anchor - 1)?.code_block.is_some() {
        anchor -= 1;
    }
    Some(anchor)
}

/// Whether the caret's reveal line sits inside the fenced block that owns `index`.
///
/// The projection reveals a block's ``` markers exactly while the caret is on one of its rows
/// (`active_code_group` in the display-map builder), so this asks the same question from the render
/// side. The `−`/`+` controls are chrome for the block the reader is working in, not for every code
/// block on the screen; COPY stays visible because it is useful while merely reading (iteration 116,
/// item 1b).
#[must_use]
pub(super) fn code_block_is_active(map: &DisplayMap, index: usize) -> bool {
    let Some(anchor) = code_block_group_anchor(map, index) else {
        return false;
    };
    if map.reveal_line == usize::MAX || map.reveal_line < anchor {
        return false;
    }
    map.blocks
        .iter()
        .skip(anchor)
        .take_while(|block| block.code_block.is_some())
        .any(|block| block.line_index == map.reveal_line)
}

pub(super) fn code_block_copy_range(
    map: &DisplayMap,
    source: &str,
    index: usize,
) -> Option<Range<usize>> {
    let block = map.blocks.get(index)?;
    // The opening fence row always owns the code-block chrome, even while the literal fence
    // markers are hidden. Keeping language/COPY on one structural row prevents duplicate headers
    // when the first body row is visible underneath the persistent rounded opening surface.
    let opening_index = match block.code_block {
        Some(CodeBlockPart::OpeningFence) => index,
        _ => return None,
    };
    let opening = map.blocks.get(opening_index)?;
    let source_len = source.len();
    let body_start = if source.as_bytes().get(opening.source.end.0) == Some(&b'\n') {
        opening.source.end.0.saturating_add(1)
    } else {
        opening.source.end.0
    }
    .min(source_len);
    let body_end = map.blocks[opening_index + 1..]
        .iter()
        .find(|block| block.code_block == Some(CodeBlockPart::ClosingFence))
        .map_or(source_len, |block| block.source.start.0);
    if body_start > body_end || body_end > source_len {
        return None;
    }
    Some(body_start..body_end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::display_map::build_display_map;

    /// A row the display map gives no bytes must reach the **dynamic** decoration path when a
    /// selection covers it (iteration 94, item 1).
    ///
    /// This is the gate, not the paint: `prepare` computes `selection_covers_row` from the
    /// decorations it is handed, and a row that takes the static cache is handed
    /// `BlockDecorations::default()` — so a gate that says "no decorations" for a selected row is a
    /// band that can never be painted, however correct the paint code is.
    ///
    /// The assertions below are chosen to fail on the interval test this replaced
    /// (`start < block_end && end > block_start`). An empty row's `source` is `n..n`, so that test
    /// asked `start < n` where the right question is `start <= n`: a selection that begins exactly at
    /// `n` and runs past it — a drag from the start of the empty line into the next one — was
    /// rejected, and the row it covers took the static cache with no decorations. The test was too
    /// strict in exactly one place, so the guard below pins that place rather than the general shape.
    #[test]
    fn an_empty_row_inside_a_selection_takes_the_dynamic_path() {
        // `a\n\nb\n`: the blank row is the byte range of its own line break, which is zero bytes long
        // in the projection the renderer sees.
        let map = build_display_map("a\n\nb\n", inkvault_core::Revision(1), usize::MAX);
        let blank = map
            .blocks
            .iter()
            .find(|block| block.source.start.0 == block.source.end.0)
            .expect("the map projects an empty row");
        let blank_offset = blank.source.start;

        let gate = |selection: Option<Range<SourceOffset>>| {
            editor_block_has_dynamic_decorations(
                blank,
                None,
                selection.as_ref(),
                DynamicDecorationRanges {
                    search_matches: &[],
                    find_matches: &[],
                    misspellings: &[],
                    corrections: &[],
                },
                None,
            )
        };

        // A drag that starts on the empty line and runs into the next one. This is the assertion the
        // old interval test failed: `blank_offset < blank.source.end.0` is `n < n`.
        assert!(
            gate(Some(blank_offset..SourceOffset(blank_offset.0 + 1))),
            "a selection that begins on the empty row must prepare it with decorations"
        );
        // A selection crossing it from above, and one that spans the whole document.
        assert!(gate(Some(
            SourceOffset(0)..SourceOffset(blank_offset.0 + 1)
        )));
        assert!(gate(Some(SourceOffset(0)..SourceOffset(4))));

        // A selection that stops at the empty row's edge covers none of it: the row is a line break,
        // and the selection ends before that break. (The interval test this replaced agreed here; the
        // assertion is kept because the predicate that replaced it is a different function and must
        // answer this case the same way.)
        assert!(!gate(Some(SourceOffset(0)..blank_offset)));
        // A caret sitting on the row is not a selection, and a caret elsewhere is not either.
        assert!(!gate(Some(blank_offset..blank_offset)));

        // A caret *on* the row does take the dynamic path, and must keep doing so: that is how the
        // caret bar on an empty line is painted. A caret elsewhere asks for nothing.
        assert!(editor_block_has_dynamic_decorations(
            blank,
            Some(blank_offset),
            None,
            DynamicDecorationRanges {
                search_matches: &[],
                find_matches: &[],
                misspellings: &[],
                corrections: &[],
            },
            None,
        ));
        assert!(!editor_block_has_dynamic_decorations(
            blank,
            Some(SourceOffset(0)),
            None,
            DynamicDecorationRanges {
                search_matches: &[],
                find_matches: &[],
                misspellings: &[],
                corrections: &[],
            },
            None,
        ));
    }

    /// The same gate answers for a row that owns bytes: a selection over a paragraph still takes the
    /// dynamic path, and one that ends before it does not.
    #[test]
    fn a_text_row_keeps_its_overlap_rule() {
        let map = build_display_map("alpha\n\nbeta\n", inkvault_core::Revision(1), usize::MAX);
        let text = map.blocks.first().expect("the map projects the first row");
        let inside = SourceOffset(1)..SourceOffset(3);
        assert!(editor_block_has_dynamic_decorations(
            text,
            None,
            Some(&inside),
            DynamicDecorationRanges {
                search_matches: &[],
                find_matches: &[],
                misspellings: &[],
                corrections: &[],
            },
            None,
        ));
        assert!(!editor_block_has_dynamic_decorations(
            text,
            None,
            None,
            DynamicDecorationRanges {
                search_matches: &[],
                find_matches: &[],
                misspellings: &[],
                corrections: &[],
            },
            None,
        ));
    }

    /// Every row of one fence resolves the same zoom anchor: the opening fence.
    ///
    /// The reader's defect was that `−`/`+` changed only the row it sits on, because the anchor was
    /// the pressed row's index. A body row must name the opening row instead, and the fence of a
    /// second block must name its own opening row — not the first block's.
    #[test]
    fn a_code_row_resolves_its_block_from_the_opening_fence() {
        let map = build_display_map(
            "before\n\n```rust\nalpha\nbeta\n```\n\nafter\n\n```sh\none\n```\n",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let opening: Vec<usize> = map
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.code_block == Some(CodeBlockPart::OpeningFence))
            .map(|(index, _)| index)
            .collect();
        assert_eq!(opening.len(), 2);
        for index in opening[0]..=opening[0] + 3 {
            assert_eq!(
                code_block_group_anchor(&map, index),
                Some(opening[0]),
                "row {index} belongs to the first block"
            );
        }
        for index in opening[1]..opening[1] + 2 {
            assert_eq!(
                code_block_group_anchor(&map, index),
                Some(opening[1]),
                "row {index} belongs to the second block"
            );
        }
        assert_eq!(code_block_group_anchor(&map, 0), None, "prose has no fence");
    }

    /// The `−`/`+` controls belong to the block the caret is in, and to no other block.
    ///
    /// The projection reveals fences exactly while the caret is on one of the block's rows; the
    /// buttons ask the same question. A caret in the first block must not light the controls of the
    /// second, and a caret in prose lights none.
    #[test]
    fn code_controls_follow_the_caret_into_one_block_only() {
        let source = "before\n\n```rust\nalpha\nbeta\n```\n\nafter\n\n```sh\none\n```\n";
        let opening = |line| {
            let map = build_display_map(source, inkvault_core::Revision(1), line);
            map.blocks
                .iter()
                .enumerate()
                .filter(|(_, block)| block.code_block == Some(CodeBlockPart::OpeningFence))
                .map(|(index, _)| index)
                .collect::<Vec<_>>()
        };
        let first = opening(3);
        let map = build_display_map(source, inkvault_core::Revision(1), 3);
        assert!(code_block_is_active(&map, first[0]));
        assert!(code_block_is_active(&map, first[0] + 1));
        assert!(!code_block_is_active(&map, first[1]));

        let map = build_display_map(source, inkvault_core::Revision(1), 0);
        assert!(
            !map.blocks
                .iter()
                .enumerate()
                .any(|(index, _)| { code_block_is_active(&map, index) })
        );
    }
}
