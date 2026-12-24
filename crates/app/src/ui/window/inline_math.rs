//! Inline formulas: a typeset picture drawn **over** the span it replaces (iteration 103, item 6).
//!
//! A `$…$` formula in the middle of a sentence cannot be allowed to change the row's layout. The
//! projection has already decided which bytes are visible and where every glyph sits, the caret is a
//! **visible** byte index into that text, and re-shaping a row because a picture arrived would move
//! the caret out from under the reader. So the picture is painted over the source span, inside the
//! box the source text already occupies, and the source glyphs under it are covered for exactly as
//! long as the picture is there.
//!
//! Three consequences, all deliberate:
//!
//! * The row's **height** never changes. [`inline_formula_fit`] caps the picture at one line height,
//!   so a formula with a two-storey `\frac` is shrunk instead of pushing the paragraph apart.
//! * The row's **width** never changes. The same rule caps the picture at the width of its own
//!   source text, so a formula can never overlap the word after it.
//! * Nothing is ever clipped and nothing is ever enlarged: a formula that does not fit its box is
//!   scaled down, which is the only one of the three options that cannot produce an artifact.
//!
//! What that costs is stated in the iteration report rather than hidden here: a formula whose
//! typeset form is much narrower than its LaTeX leaves symmetric padding on both sides, and a
//! formula whose source soft-wraps across two visual rows is drawn as one picture over the widest
//! row of its own footprint, with the rest of that footprint covered. Both are visible and neither is
//! broken.
//!
//! The reveal rule is the fourth consequence: while the caret touches the formula the picture is not
//! drawn at all, so the LaTeX is editable in place — the same contract `==highlight==` and
//! `**bold**` already make with their markers.
//!
//! ## Why the source is covered by a rectangle and not by a transparent run
//!
//! Hiding the source glyphs in the highlight set and painting the picture in a paint closure are two
//! decisions in two different phases, and they *disagree*: the run set is built while the element is
//! built, when the layout has no geometry yet, so it cannot know that a span soft-wrapped across two
//! rows — which is exactly the case the overlay refuses. The result was the reader's report: an
//! empty field, with the picture absent **and** the LaTeX gone.
//!
//! `color: Some(transparent_black())` is not a way out either; it is a no-op, because
//! `TextStyle::highlight` folds a run's colour in with `Hsla::blend` and blending an alpha-zero
//! colour answers the original. `fade_out` does work, but it has the same phase problem.
//!
//! So the hiding is painted, in the same loop that paints the picture, after the same geometry test:
//! a quad of the editor's own ground over the span, then the picture. One decision, one place. A span
//! the overlay refuses keeps its source glyphs, which is the contract the reader asked for — if a
//! formula cannot be drawn, show the LaTeX.

use super::*;
use crate::inline_image::InlineImageState;
use std::sync::Arc;

/// One formula that has been rasterized and is ready to be painted over its span.
///
/// The picture is carried rather than looked up again at paint time: the cache is a `RefCell` owned
/// by the window, and a paint closure runs while the frame is being drawn — borrowing it there would
/// make the overlay depend on the cache not being borrowed by the row builder above it.
#[derive(Clone)]
pub(super) struct InlineMathPicture {
    /// The span of [`editor_block::PreparedBlock::text`] the picture replaces.
    pub visible: Range<usize>,
    pub image: Arc<gpui::RenderImage>,
    pub width: u32,
    pub height: u32,
    /// Whether the cover may reach past the span on this side. It may only reach into whitespace:
    /// the bleed exists to hide a glyph's ink and the spell wave, but a parenthesis written flush
    /// against the formula has ink of its own in the same pixels, and covering it is the reader's
    /// "the brackets are cut" report (iteration 119, item 5).
    pub bleed_left: bool,
    pub bleed_right: bool,
    /// Whether the span holds a rendered-width placeholder (iteration 126). A collapsed picture is
    /// left-aligned in its span because the span already has the picture's width; a legacy
    /// (table/revealed fallback) picture stays centred in its wider LaTeX span.
    pub collapsed: bool,
    /// Fraction of the raster height above the TeX baseline, when the raster is a formula.
    pub baseline_fraction: Option<f32>,
}

/// How large to draw a formula inside its span, keeping a collapsed picture at its natural width
/// when the placeholder undershot by at most the tolerance (otherwise a 1–2 px rounding error in
/// the placeholder would shrink the whole formula, which is how `\rightarrow` became tiny).
#[must_use]
pub(super) fn inline_formula_draw_size(
    natural_width: f32,
    natural_height: f32,
    span_width: f32,
    line_height: f32,
    collapsed: bool,
) -> Option<(f32, f32)> {
    if !natural_width.is_finite()
        || !natural_height.is_finite()
        || !span_width.is_finite()
        || !line_height.is_finite()
        || natural_width <= 0.0
        || natural_height <= 0.0
        || span_width <= 0.0
        || line_height <= 0.0
    {
        return None;
    }
    if collapsed && natural_width <= span_width + 3.0 {
        let scale = (line_height / natural_height).min(1.0);
        if scale <= 0.0 {
            return None;
        }
        return Some((
            (natural_width * scale).max(1.0),
            (natural_height * scale).max(1.0),
        ));
    }
    inline_formula_fit(natural_width, natural_height, span_width, line_height)
}

/// Top edge for an inline picture inside a line band of `band` pixels starting at `rect_top`.
///
/// A formula with a known baseline fraction sits on the text baseline (`baseline_offset` from the
/// band top), clamped to the band so no glyph is clipped. A non-formula picture, or a malformed
/// fraction, keeps the previous vertical centring.
#[must_use]
pub(super) fn inline_formula_top(
    rect_top: f32,
    band: f32,
    baseline_offset: f32,
    picture_height: f32,
    baseline_fraction: Option<f32>,
) -> f32 {
    let max_top = rect_top + (band - picture_height).max(0.0);
    match baseline_fraction {
        Some(fraction) if fraction.is_finite() => {
            let fraction = fraction.clamp(0.0, 1.0);
            (rect_top + baseline_offset - picture_height * fraction).clamp(rect_top, max_top)
        }
        _ => rect_top + (band - picture_height) / 2.0,
    }
}

/// How large to draw a formula inside a span of `span_width` × `line_height`.
///
/// Answers `None` for a span with no width (an empty formula, or a byte range that resolved to
/// nothing) and for any non-finite input, so the caller paints nothing rather than a NaN rectangle.
///
/// The natural size is the **logical CSS** size: the worker rasterizes at `96 * dpr` (at least
/// [`crate::inline_image::FORMULA_DPI`]) and divides by that effective scale before caching, so the
/// picture is laid out at its CSS size on both 1× and Retina displays and only the physical samples
/// change.
#[must_use]
pub(super) fn inline_formula_fit(
    natural_width: f32,
    natural_height: f32,
    span_width: f32,
    line_height: f32,
) -> Option<(f32, f32)> {
    if !natural_width.is_finite()
        || !natural_height.is_finite()
        || !span_width.is_finite()
        || !line_height.is_finite()
    {
        return None;
    }
    if natural_width <= 0.0 || natural_height <= 0.0 || span_width <= 0.0 || line_height <= 0.0 {
        return None;
    }
    let width = natural_width;
    let height = natural_height;
    // Never enlarged: `1.0` is the ceiling, and the two ratios below are the fit. `min` rather than
    // two branches because a formula that is both too tall and too wide must be shrunk by whichever
    // bound bites harder, not by one of them and then the other.
    let scale = (span_width / width).min(line_height / height).min(1.0);
    // Every input is finite and positive by the guards above, so the ratio cannot be NaN; `<= 0.0`
    // is the "no room at all" case and the only one that produces a zero-size rectangle.
    if scale <= 0.0 {
        return None;
    }
    Some(((width * scale).max(1.0), (height * scale).max(1.0)))
}

/// The largest width a collapsed inline formula may occupy on one row (iteration 126).
///
/// The placeholder must fit the column with room for a hanging list indent and for the formula
/// not to become a word wider than its own line; a very wide formula is scaled down like a tall
/// one instead of wrapping inside itself.
#[must_use]
pub(super) fn inline_formula_max_width(readable_width: f32) -> f32 {
    if !readable_width.is_finite() || readable_width <= 0.0 {
        return 24.0;
    }
    (readable_width * 0.85).max(24.0)
}

/// How far the source-cover quad reaches past the measured run on each side.
///
/// A text run's rectangle comes from glyph **advances**, while the ink of the first and last glyph
/// (and the spell-check wave under them) can reach a pixel or two past those advances. The cover
/// used to stop exactly on the advance, so a corner of the source `\` and of the red underline stayed
/// visible around a typeset formula. The bleed scales with the line and is bounded, so a zoomed
/// editor gets the same optical overlap rather than a fixed device-pixel fringe (item 3).
#[must_use]
pub(super) fn inline_formula_mask_bleed(line_height: f32) -> f32 {
    (line_height * 0.125).clamp(1.0, 3.0)
}

/// The quad that covers one visual row of a formula's source, slightly wider than the measured run.
///
/// Only the horizontal edges grow: the row's vertical band is already the full line box, and growing
/// it would paint over the neighbouring row's descenders.
#[must_use]
pub(super) fn inline_formula_mask_bounds(
    rect: &gpui::Bounds<Pixels>,
    line_height: Pixels,
    bleed_left: bool,
    bleed_right: bool,
) -> gpui::Bounds<Pixels> {
    let bleed = inline_formula_mask_bleed(f32::from(line_height));
    let left = if bleed_left { bleed } else { 0.0 };
    let right = if bleed_right { bleed } else { 0.0 };
    gpui::Bounds::new(
        Point::new(rect.origin.x - px(left), rect.origin.y),
        size(rect.size.width + px(left + right), line_height),
    )
}

/// Which horizontal sides of a formula may take the source-cover bleed.
///
/// The bleed hides a pixel of the source glyph's ink and the spell wave, but it must not paint over
/// a neighbouring glyph. A formula written flush against `(` or `,` therefore gets no bleed on that
/// side; a formula surrounded by spaces (or at a line edge) keeps it. The span is the whole `$…$`,
/// so the character inspected is the one the reader sees next to the formula, not the marker.
#[must_use]
pub(super) fn inline_formula_bleed_sides(
    source: &str,
    span: &Range<SourceOffset>,
    delimiter_len: usize,
) -> (bool, bool) {
    // `span` is the Math run's content and excludes the `$`/`$$` markers (iteration 125, item 9).
    // Inspecting the byte next to the content previously found the hidden `$` marker and refused
    // every bleed, which let the source glyph's ink stick out a couple of pixels beside the SVG.
    // The character that matters is the one beyond the closing/opening marker.
    let before = source
        .get(..span.start.0.saturating_sub(delimiter_len))
        .and_then(|text| text.chars().next_back())
        .is_none_or(char::is_whitespace);
    let after = source
        .get(span.end.0.saturating_add(delimiter_len)..)
        .and_then(|text| text.chars().next())
        .is_none_or(char::is_whitespace);
    (before, after)
}

/// Where a `width`-wide picture starts inside a span of `rect_width` at `rect_left`.
///
/// **Centred**, because the picture and the source are different widths and the difference has to go
/// somewhere. Left-aligning it left the whole difference on the right, so `$\rho \approx 1.2$` read
/// as a short word followed by a suspicious gap — the reader's "ширина отличается" report. Centring
/// splits the difference, which is what makes a run of formulas in a sentence look spaced rather
/// than misaligned, and it is the same choice the block-formula row already makes for display math.
///
/// A picture wider than its span (only possible when the span was narrower than the raster at the
/// same scale, which the fit forbids) is pinned to the left rather than centred out of the box.
#[must_use]
pub(super) fn inline_formula_left(rect_left: f32, rect_width: f32, width: f32) -> f32 {
    let slack = rect_width - width;
    if slack <= 0.0 {
        rect_left
    } else {
        rect_left + slack / 2.0
    }
}

/// Where a picture starts in its span: flush left for a rendered-width placeholder, centred for a
/// span that still carries LaTeX source width (iteration 126).
#[must_use]
pub(super) fn inline_formula_picture_left(
    rect_left: f32,
    rect_width: f32,
    width: f32,
    collapsed: bool,
) -> f32 {
    if collapsed {
        rect_left
    } else {
        inline_formula_left(rect_left, rect_width, width)
    }
}

/// The length of the `$` marker that opens `span`, read from the document source.
///
/// One byte for `$…$`, two for `$$…$$`. It is read from the source rather than assumed because it is
/// the only thing that says how far **left** of the content a caret still counts as touching the
/// formula: the projection reveals the opening marker for a caret anywhere in `start - len ..= start`,
/// and a picture drawn over a formula the reader is editing is the one artifact this feature must not
/// produce.
#[must_use]
pub(super) fn inline_math_delimiter_len(source: &str, span: &Range<SourceOffset>) -> usize {
    let start = span.start.0;
    if start >= 2 && source.get(start - 2..start) == Some("$$") {
        2
    } else {
        1
    }
}

/// Whether the caret is touching the formula at `span`, which means "show the LaTeX, not the picture".
///
/// Touching includes both markers and both edges, exactly like the projection's own reveal rule for
/// every other Markdown construct: a caret just before the `$` is as much "on the formula" as one
/// inside it, because the projection has already revealed the marker for that caret.
#[must_use]
pub(super) fn inline_math_revealed(
    caret: Option<SourceOffset>,
    span: &Range<SourceOffset>,
    delimiter_len: usize,
) -> bool {
    let Some(caret) = caret else {
        return false;
    };
    let start = span.start.0.saturating_sub(delimiter_len);
    let end = span.end.0.saturating_add(delimiter_len);
    caret.0 >= start && caret.0 <= end
}

/// The overlay that covers every ready formula's source and paints its picture, or `None` when there
/// is nothing to draw.
///
/// One canvas for the whole row rather than one per formula: a canvas is a paint callback, and a row
/// with four formulas would otherwise pay four callbacks and four element allocations for the same
/// work. The layouts are passed as `(layout, visible offset)` pairs because a row whose Markdown
/// marker hangs is shaped as **two** layouts, and a span is only drawable in the layout whose byte
/// space holds it.
///
/// ## A formula whose source wraps
///
/// The rectangle comes from [`EditorTextLayout::range_row_rects`], the same call the find-match
/// outline uses, which answers one rectangle per **visual row**. A formula in a narrow table cell
/// wraps — `F = \frac{1}{2}\rho C_d A v^2` needs more width than a column has — and the first
/// version of this function refused more than one rectangle, which left the cell showing its LaTeX
/// forever. It does not refuse any more:
///
/// * the picture is drawn **once**, in the **widest** rectangle the span occupies, scaled to that
///   rectangle's width and to one line height. The widest one because a span that starts near the end
///   of a row has a narrow first segment, and a picture scaled to it would be unreadably small;
/// * every rectangle the span occupies is **covered**, so the LaTeX cannot show beside the picture;
/// * the row's height does not change, because every rectangle already exists — the cover paints over
///   what is there and the picture is capped at one line.
///
/// The cost is that the rest of the span's footprint is empty: a two-row formula shows one typeset
/// line and one blank line's worth of space. That is the honest trade — the alternative is re-flowing
/// the line to fit a picture, which would move the caret (ADR-0220).
///
/// `mask` is the colour the cover is painted with. It is the editor's own ground, passed in rather
/// than looked up, because a theme token resolves against the window's theme and this module has no
/// window.
pub(super) fn inline_math_overlay(
    pictures: Vec<InlineMathPicture>,
    layouts: Vec<(EditorTextLayout, usize)>,
    line_height: f32,
    mask: Hsla,
) -> Option<AnyElement> {
    if pictures.is_empty() || layouts.is_empty() || line_height <= 0.0 {
        return None;
    }
    Some(
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let band = px(line_height);
                for picture in &pictures {
                    // The layout that owns this span. `len` is read here, inside the paint closure,
                    // because `TextLayout::len` unwraps its shaped inner and panics before prepaint.
                    let Some((layout, offset)) = layouts.iter().find(|(layout, offset)| {
                        picture.visible.start >= *offset
                            && picture.visible.end <= offset.saturating_add(layout.len())
                    }) else {
                        continue;
                    };
                    let (Some(start), Some(end)) = (
                        picture.visible.start.checked_sub(*offset),
                        picture.visible.end.checked_sub(*offset),
                    ) else {
                        continue;
                    };
                    let rects = layout.range_row_rects(start..end);
                    // The widest segment the span occupies is where the picture goes: the segments
                    // of a wrapped span are never equal, and the narrow one is the one that would
                    // make the formula unreadable.
                    let Some(target) = rects
                        .iter()
                        .max_by(|left, right| {
                            f32::from(left.size.width).total_cmp(&f32::from(right.size.width))
                        })
                        .copied()
                    else {
                        continue;
                    };
                    let Some((width, height)) = inline_formula_draw_size(
                        picture.width as f32,
                        picture.height as f32,
                        f32::from(target.size.width),
                        line_height,
                        picture.collapsed,
                    ) else {
                        continue;
                    };
                    // The cover, then the picture: the same loop, the same geometry, so the two can
                    // never disagree about whether this span is drawn. One quad per segment, not one
                    // union box — a union of two rows would paint over the text *beside* the formula
                    // on both of them.
                    for rect in &rects {
                        window.paint_quad(fill(
                            inline_formula_mask_bounds(
                                rect,
                                band,
                                picture.bleed_left,
                                picture.bleed_right,
                            ),
                            mask,
                        ));
                    }
                    // Align a formula raster to the surrounding text baseline when the worker
                    // supplied the baseline fraction; clamp to the line band so tall or short
                    // formulas never paint outside their row. Non-formula pictures stay centred.
                    let top = px(inline_formula_top(
                        f32::from(target.top()),
                        line_height,
                        f32::from(layout.baseline_offset()),
                        height,
                        picture.baseline_fraction,
                    ));
                    let left = px(inline_formula_picture_left(
                        f32::from(target.left()),
                        f32::from(target.size.width),
                        width,
                        picture.collapsed,
                    ));
                    // `paint_image` answers whether the image could be uploaded this frame; a
                    // picture that is not ready yet simply does not appear, and the next frame tries
                    // again — the same contract the block-formula row accepts.
                    let image_bounds =
                        gpui::Bounds::new(Point::new(left, top), size(px(width), px(height)));
                    let _ = window.paint_image(
                        image_bounds,
                        image_bounds,
                        Default::default(),
                        picture.image.clone(),
                        0,
                        false,
                    );
                }
            },
        )
        .absolute()
        .top(rems(0.0 / 16.0))
        .left(rems(0.0 / 16.0))
        .size_full()
        .into_any_element(),
    )
}

/// The pictures for one row: every formula span that is not being edited and is already rasterized.
///
/// `Pending` and `Failed` are both "no picture", and both fall back to the source text — which is
/// what the row already draws, so a formula that cannot be typeset degrades to the LaTeX the reader
/// typed rather than to a hole. That is the whole fallback contract: `latex-rust` refusing a
/// construct, the embedded face having no glyph for a character, and a raster that came back with no
/// ink at all are all the same answer here.
pub(super) fn inline_math_pictures(
    spans: &[editor_block::PreparedInlineMath],
    caret: Option<SourceOffset>,
    source: &str,
    font_px: u32,
    cache: &RefCell<InlineImageCache>,
    requests: &Sender<InlineImageRequest>,
    owner: InlineImageOwner,
) -> Vec<InlineMathPicture> {
    let mut pictures = Vec::new();
    for span in spans {
        let delimiter_len = inline_math_delimiter_len(source, &span.source);
        if inline_math_revealed(caret, &span.source, delimiter_len) {
            continue;
        }
        let state = formula_preview(&span.latex, false, font_px, cache, requests, owner);
        if let InlineImageState::Ready {
            image,
            width,
            height,
            baseline_fraction,
        } = state
        {
            let (bleed_left, bleed_right) =
                inline_formula_bleed_sides(source, &span.source, delimiter_len);
            pictures.push(InlineMathPicture {
                visible: span.visible.clone(),
                image,
                width,
                height,
                bleed_left,
                bleed_right,
                collapsed: span.collapsed,
                baseline_fraction,
            });
        }
    }
    pictures
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(range: Range<usize>) -> Range<SourceOffset> {
        SourceOffset(range.start)..SourceOffset(range.end)
    }

    /// The reader's report: a typeset formula left a corner of the source glyph and of the red
    /// spell wave visible at the edges. The cover now extends a small, line-scaled bleed on both
    /// horizontal edges while keeping the row's own vertical band.
    #[test]
    fn the_formula_cover_bleeds_past_the_measured_run_without_growing_vertically() {
        let rect = gpui::Bounds::new(Point::new(px(10.0), px(4.0)), size(px(40.0), px(17.0)));
        let band = px(17.0);
        let bleed = inline_formula_mask_bleed(17.0);
        assert!((1.0..=3.0).contains(&bleed));
        let cover = inline_formula_mask_bounds(&rect, band, true, true);
        assert_eq!(f32::from(cover.origin.x), 10.0 - bleed);
        assert_eq!(f32::from(cover.origin.y), 4.0);
        assert_eq!(f32::from(cover.size.width), 40.0 + bleed * 2.0);
        assert_eq!(cover.size.height, band);
        // Flush against a bracket the cover stops at the measured edge on that side.
        let flush = inline_formula_mask_bounds(&rect, band, false, false);
        assert_eq!(f32::from(flush.origin.x), 10.0);
        assert_eq!(f32::from(flush.size.width), 40.0);
        let left_only = inline_formula_mask_bounds(&rect, band, true, false);
        assert_eq!(f32::from(left_only.origin.x), 10.0 - bleed);
        assert_eq!(f32::from(left_only.size.width), 40.0 + bleed);
        // The bleed follows the line rather than a fixed device-pixel fringe.
        assert!(inline_formula_mask_bleed(34.0) > inline_formula_mask_bleed(17.0));
        assert_eq!(inline_formula_mask_bleed(0.0), 1.0);
    }

    /// A collapsed formula whose placeholder undershot by at most 3 px keeps its natural width
    /// instead of shrinking the whole raster (the `\rightarrow` report), while a genuine overflow
    /// still fits the span.
    #[test]
    fn a_collapsed_formula_keeps_natural_width_within_the_placeholder_tolerance() {
        let (width, height) = inline_formula_draw_size(17.0, 14.0, 18.5, 24.0, true).expect("fits");
        assert_eq!((width, height), (17.0, 14.0));
        let (shrunk_width, _) =
            inline_formula_draw_size(80.0, 20.0, 40.0, 24.0, true).expect("fits");
        assert!(shrunk_width <= 40.001, "{shrunk_width}");
        // Non-collapsed pictures keep the historical centred fit.
        let (legacy_width, _) =
            inline_formula_draw_size(80.0, 20.0, 40.0, 24.0, false).expect("fits");
        assert!(legacy_width <= 40.001, "{legacy_width}");
        assert!(inline_formula_draw_size(0.0, 20.0, 40.0, 24.0, true).is_none());
    }

    /// A formula raster is placed on the surrounding text baseline (using its TeX baseline
    /// fraction) and clamped inside the line band so tall pictures are never clipped.
    #[test]
    fn a_formula_raster_sits_on_the_text_baseline_and_stays_inside_the_band() {
        // top 10, band 24, baseline offset 18, height 16, fraction 0.75:
        // top = 10 + 18 - 16 * 0.75 = 16, which lies between rect_top (10) and max_top (18).
        assert_eq!(inline_formula_top(10.0, 24.0, 18.0, 16.0, Some(0.75)), 16.0);
        // Near the top the formula clamps to the band top rather than painting above the row.
        assert_eq!(inline_formula_top(10.0, 24.0, 2.0, 16.0, Some(0.9)), 10.0);
        // Near the bottom it clamps to the band bottom.
        assert_eq!(inline_formula_top(10.0, 24.0, 30.0, 16.0, Some(0.2)), 18.0);
        // A non-formula or malformed fraction keeps the previous vertical centring.
        assert_eq!(inline_formula_top(10.0, 24.0, 18.0, 16.0, None), 14.0);
        assert_eq!(
            inline_formula_top(10.0, 24.0, 18.0, 16.0, Some(f32::NAN)),
            14.0
        );
    }

    /// The reader's second report: `($\sum |I + iQ|^2$)` lost the brackets because the cover's
    /// bleed painted over them. The bleed belongs to whitespace only.
    #[test]
    fn the_cover_bleeds_only_into_whitespace() {
        let source = "ей ($\\sum |I + iQ|^2$), увидим";
        let open = source.find('$').expect("opening marker");
        let close = source.rfind('$').expect("closing marker");
        assert_eq!(
            inline_formula_bleed_sides(source, &span(open + 1..close), 1),
            (false, false)
        );
        let spaced = "ей $\\sum$ видим";
        let open = spaced.find('$').expect("opening marker");
        let close = spaced.rfind('$').expect("closing marker");
        assert_eq!(
            inline_formula_bleed_sides(spaced, &span(open + 1..close), 1),
            (true, true)
        );
        // The marker itself is hidden and is not the neighbour: a formula against a word still
        // refuses bleed on that side, and a line edge allows it on both sides.
        let glued = "x$y$z";
        assert_eq!(
            inline_formula_bleed_sides(glued, &span(2..3), 1),
            (false, false)
        );
        let alone = "$x$";
        assert_eq!(
            inline_formula_bleed_sides(alone, &span(1..2), 1),
            (true, true)
        );
    }

    #[test]
    fn a_formula_is_never_drawn_larger_than_its_line() {
        // The worker divides the HiDPI raster back to logical CSS size before caching, so the fit
        // receives CSS pixels (80×20 here) and draws a single-line formula at 1:1 inside a 24 px
        // line. The physical samples are 120×30 at 144 DPI or 160×40 on Retina, not the layout size.
        let (width, height) = inline_formula_fit(80.0, 20.0, 400.0, 24.0).expect("fits");
        assert_eq!(height, 20.0);
        assert_eq!(width, 80.0);
    }

    #[test]
    fn a_tall_formula_is_shrunk_to_one_line_instead_of_pushing_the_row_apart() {
        // Two lines of raster, four times the height of the band: the cap is the line height and the
        // width shrinks with it, so the picture keeps its aspect ratio.
        let (width, height) = inline_formula_fit(100.0, 90.0, 400.0, 24.0).expect("fits");
        assert!((height - 24.0).abs() < 0.001, "{height}");
        let ratio = width / height;
        assert!((ratio - 100.0 / 90.0).abs() < 0.001, "{ratio}");
    }

    #[test]
    fn a_formula_wider_than_its_source_is_shrunk_to_the_source_width() {
        let (width, height) = inline_formula_fit(600.0, 20.0, 50.0, 24.0).expect("fits");
        assert!((width - 50.0).abs() < 0.001, "{width}");
        assert!(height < 24.0);
    }

    #[test]
    fn nothing_is_drawn_for_a_box_with_no_room() {
        assert!(inline_formula_fit(10.0, 10.0, 0.0, 24.0).is_none());
        assert!(inline_formula_fit(0.0, 10.0, 10.0, 24.0).is_none());
        assert!(inline_formula_fit(10.0, 10.0, 10.0, 0.0).is_none());
        assert!(inline_formula_fit(f32::NAN, 10.0, 10.0, 24.0).is_none());
    }

    /// The picture sits in the middle of the span, and the two gaps add up to the slack.
    ///
    /// This is the reader's width report turned into an assertion: a typeset formula is usually
    /// narrower than its LaTeX, and the difference has to be split rather than all left on one side.
    #[test]
    fn a_narrower_picture_is_centred_in_its_span() {
        assert_eq!(inline_formula_left(100.0, 80.0, 40.0), 120.0);
        // Exactly filling the span, and wider than it, both answer the span's own left edge: a
        // picture must never start left of the box it replaces.
        assert_eq!(inline_formula_left(100.0, 40.0, 40.0), 100.0);
        assert_eq!(inline_formula_left(100.0, 40.0, 60.0), 100.0);
    }

    /// A collapsed formula's span is already the rendered width, so the picture starts at the
    /// span's left edge; the legacy fallback keeps the centred placement.
    #[test]
    fn a_collapsed_picture_is_left_aligned_in_its_placeholder_span() {
        assert_eq!(inline_formula_picture_left(100.0, 80.0, 40.0, true), 100.0);
        assert_eq!(inline_formula_picture_left(100.0, 80.0, 40.0, false), 120.0);
        assert_eq!(inline_formula_max_width(700.0), 595.0);
        assert_eq!(inline_formula_max_width(0.0), 24.0);
    }

    #[test]
    fn the_caret_reveals_the_formula_from_its_own_markers_inward() {
        let formula = span(10..13);
        // `$x^2$`: the markers are bytes 9 and 13.
        assert!(!inline_math_revealed(None, &formula, 1));
        assert!(!inline_math_revealed(Some(SourceOffset(8)), &formula, 1));
        assert!(inline_math_revealed(Some(SourceOffset(9)), &formula, 1));
        assert!(inline_math_revealed(Some(SourceOffset(11)), &formula, 1));
        assert!(inline_math_revealed(Some(SourceOffset(13)), &formula, 1));
        assert!(inline_math_revealed(Some(SourceOffset(14)), &formula, 1));
        assert!(!inline_math_revealed(Some(SourceOffset(15)), &formula, 1));
    }

    #[test]
    fn a_display_marker_is_two_bytes_of_reveal() {
        let formula = span(12..13);
        assert!(inline_math_revealed(Some(SourceOffset(10)), &formula, 2));
        assert!(!inline_math_revealed(Some(SourceOffset(9)), &formula, 2));
    }

    #[test]
    fn the_delimiter_length_is_read_from_the_source() {
        let source = "a $x$ and $$y$$";
        // `x` is at 3..4, its `$` at 2; `y` is at 12..13, its `$$` at 10..12.
        assert_eq!(inline_math_delimiter_len(source, &span(3..4)), 1);
        assert_eq!(inline_math_delimiter_len(source, &span(12..13)), 2);
        // A span at the very start of the source has no bytes to its left and cannot panic.
        assert_eq!(inline_math_delimiter_len("$x$", &span(1..2)), 1);
        assert_eq!(inline_math_delimiter_len("", &span(0..0)), 1);
    }
}
