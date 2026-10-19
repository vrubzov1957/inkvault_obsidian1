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
        || selection.is_some_and(|range| range.start.0 < block_end && range.end.0 > block_start)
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
