use crate::{
    minimap::{
        MinimapSnapshot,
        model::MINIMAP_VISUAL_ROW_PITCH_PX,
        rasterizer::{MinimapPalette, rasterize_sampled_atlas},
    },
    render_telemetry::{self, Counter, Stage},
    ui::{
        editor::EDITOR_BOTTOM_PADDING,
        shell::{ACCENT, BG_EDITOR, CODE, EDITOR_TEXT, LINK, MINIMAP_CODE_BG, TEXT_MUTED},
    },
};
use gpui::{ContentMask, RenderImage, Rgba, canvas, fill, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};

const MINIMAP_FOLLOW_MARGIN_FRACTION: f32 = 0.18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TextureIdentity {
    document_id: inkvault_core::DocumentId,
    revision: inkvault_core::Revision,
    width: u32,
    max_columns: u16,
    theme_generation: u64,
    scale_factor_bits: u32,
}

/// The minimap texture is content-addressed, not scroll-addressed. `image` is a compact atlas of
/// the bounded sampled rows for one immutable minimap snapshot. During scrolling GPUI only moves
/// that retained image under a clip and paints the viewport overlay; no bitmap allocation,
/// rerasterization or image upload is allowed on the scroll-position path.
#[derive(Default)]
pub struct MinimapTextureCache {
    identity: Option<TextureIdentity>,
    image: Option<Arc<RenderImage>>,
    window_start_visual_row: u32,
    visible_visual_rows: u32,
}

impl MinimapTextureCache {
    #[must_use]
    pub fn visual_row_for_pointer(&self, ratio: f32, snapshot: &MinimapSnapshot) -> f32 {
        let visible = self.visible_visual_rows.max(1);
        let local = ratio.clamp(0.0, 1.0) * visible.saturating_sub(1) as f32;
        (self.window_start_visual_row as f32 + local)
            .clamp(0.0, snapshot.visual_row_count.saturating_sub(1) as f32)
    }

    /// Return the currently painted viewport marker in local minimap fractions. The retained
    /// minimap follows a sliding visual-row window for very large documents, so hit testing the
    /// scrollbar-like marker must use this exact window rather than a whole-document ratio.
    #[must_use]
    pub fn viewport_marker_fraction(
        &self,
        snapshot: &MinimapSnapshot,
        viewport_start_row: f32,
        viewport_end_row: f32,
    ) -> (f32, f32) {
        let visible = self.visible_visual_rows.max(1) as f32;
        let window_start = self.window_start_visual_row as f32;
        let total = snapshot.visual_row_count.max(1) as f32;
        let viewport_start = viewport_start_row.clamp(0.0, total);
        let viewport_end = viewport_end_row.clamp(viewport_start, total);
        let start = ((viewport_start - window_start) / visible).clamp(0.0, 1.0);
        let end = ((viewport_end - window_start) / visible).clamp(start, 1.0);
        (start, end.max((start + 1.0 / visible).min(1.0)))
    }

    /// Whether the atlas is currently clipped to a sliding window, i.e. the document has more visual
    /// rows than the panel can show at the fixed pitch. The painter decides between a sliding window
    /// and a top-pinned atlas from exactly this predicate, and the pointer gesture has to pick the
    /// matching navigation model, so it lives with the geometry that owns it.
    #[must_use]
    pub fn is_drifting(&self, snapshot: &MinimapSnapshot) -> bool {
        snapshot.visual_row_count > self.visible_visual_rows.max(1)
    }

    fn image_for_snapshot(
        &mut self,
        snapshot: &MinimapSnapshot,
        identity: TextureIdentity,
        width: u32,
        palette: MinimapPalette,
        window: &mut gpui::Window,
    ) -> Option<Arc<RenderImage>> {
        if self.identity == Some(identity)
            && let Some(image) = self.image.as_ref()
        {
            render_telemetry::increment(Counter::MinimapAtlasCacheHits);
            return Some(image.clone());
        }

        let _telemetry_scope = render_telemetry::scope(Stage::MinimapAtlasBuild);
        render_telemetry::increment(Counter::MinimapAtlasRebuilds);
        // Content/theme/device identity changed. Build one bounded atlas once, then retain it for
        // every scroll frame of this snapshot. This is deliberately the only raster/upload site in
        // the minimap painter.
        let bitmap = rasterize_sampled_atlas(snapshot, width, palette);
        debug_assert_eq!(bitmap.document_id, snapshot.document_id);
        debug_assert_eq!(bitmap.revision, snapshot.revision);
        render_telemetry::add(Counter::MinimapAtlasBytes, bitmap.pixels.len() as u64);
        let buffer = image::RgbaImage::from_raw(bitmap.width, bitmap.height, bitmap.pixels)?;
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
        if let Some(previous) = self.image.replace(image.clone()) {
            let _ = window.drop_image(previous);
        }
        self.identity = Some(identity);
        Some(image)
    }
}

/// Paint a retained sampled-row atlas plus a separate viewport highlight.
///
/// The atlas has at most the bounded minimap sample count (4096 rows), even for a much larger
/// document. It is stretched to the document's virtual fixed-pitch height and clipped to the
/// current sticky minimap window. Therefore editor scrolling changes only a transform/clip and the
/// lightweight highlight geometry. Pixel generation is keyed solely by immutable content/theme/
/// device identity, following the same retained-content principle used by Nexus' viewport scene
/// caches.
pub fn render(
    snapshot: Arc<MinimapSnapshot>,
    viewport_start_row: f32,
    viewport_end_row: f32,
    marker_fraction: Option<f32>,
    theme_generation: u64,
    texture_cache: Rc<RefCell<MinimapTextureCache>>,
) -> impl IntoElement {
    // Resolve semantic tokens while the owning workspace is rendering. The paint closure may run
    // after another native window rendered, so reading thread-local theme tokens inside paint
    // would let one vault's colors leak into another window's minimap.
    let palette = palette();
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let _telemetry_scope = render_telemetry::scope(Stage::MinimapPaint);
            render_telemetry::increment(Counter::MinimapFrames);
            let scale_factor = window.scale_factor().max(1.0);
            let logical_width = f32::from(bounds.size.width).max(1.0);
            let logical_height = f32::from(bounds.size.height).max(1.0);
            let width = (logical_width * scale_factor).ceil().max(1.0) as u32;
            let height = (logical_height * scale_factor).ceil().max(1.0) as u32;
            let visible_visual_rows = height.saturating_add(MINIMAP_VISUAL_ROW_PITCH_PX - 1)
                / MINIMAP_VISUAL_ROW_PITCH_PX;

            // The drifting window gets the editor's own bottom padding as extra rows. The editor's
            // last block carries `EDITOR_BOTTOM_PADDING` px of free space, so at the bottom of a note
            // the reader can scroll past the last line into blank; without the same space here the
            // window ran out of track while the editor still had distance to travel, the scrollbar
            // lock clamped in the last few percent, and the marker's bottom edge jumped. The atlas is
            // still only `visual_row_count` rows tall, so the extra rows paint as the same free space
            // the editor shows. A document that fits is *not* padded -- it must not become scrollable
            // -- which is what `follow_window_start`'s own early return protects.
            let drifting = snapshot.visual_row_count > visible_visual_rows.max(1);
            let window_total_rows = if drifting {
                snapshot
                    .visual_row_count
                    .max(1)
                    .saturating_add(minimap_bottom_padding_rows(scale_factor))
            } else {
                snapshot.visual_row_count.max(1)
            };
            let window_start_visual_row = {
                let cache = texture_cache.borrow();
                follow_window_start(
                    window_total_rows,
                    visible_visual_rows.max(1),
                    viewport_start_row,
                    viewport_end_row,
                    marker_fraction,
                    cache.window_start_visual_row,
                )
            };
            let identity = TextureIdentity {
                document_id: snapshot.document_id,
                revision: snapshot.revision,
                width,
                max_columns: snapshot.max_columns,
                theme_generation,
                scale_factor_bits: scale_factor.to_bits(),
            };

            let image = {
                let mut cache = texture_cache.borrow_mut();
                cache.window_start_visual_row = window_start_visual_row;
                cache.visible_visual_rows = visible_visual_rows.max(1);
                cache.image_for_snapshot(&snapshot, identity, width, palette, window)
            };

            // `editor-minimap` already owns BG_EDITOR, so custom paint does not submit a redundant
            // background quad. Besides saving one quad per frame, this avoids passing a semantic
            // ThemeColorToken directly to `fill` (GPUI 0.2.2 accepts concrete Hsla/Rgba there).
            if let Some(image) = image {
                let clip_bounds = window.content_mask().bounds.intersect(&bounds);
                window.with_content_mask(
                    Some(ContentMask {
                        bounds: clip_bounds,
                    }),
                    |window| {
                        let pitch = MINIMAP_VISUAL_ROW_PITCH_PX as f32;
                        let virtual_height =
                            (snapshot.visual_row_count.max(1) as f32 * pitch) / scale_factor;
                        let y = -(window_start_visual_row as f32 * pitch) / scale_factor;
                        let image_bounds = gpui::Bounds::new(
                            gpui::Point::new(bounds.origin.x, bounds.origin.y + px(y)),
                            size(bounds.size.width, px(virtual_height.max(1.0))),
                        );
                        let _ =
                            window.paint_image(image_bounds, Default::default(), image, 0, false);
                        render_telemetry::increment(Counter::MinimapPaintOps);
                        render_telemetry::increment(Counter::KnownPaintOps);
                    },
                );
            }

            // Keep the viewport marker as a separate overlay over the retained atlas. It must
            // never become part of cached minimap pixels, otherwise every scroll frame invalidates
            // the expensive content image.
            let pitch = MINIMAP_VISUAL_ROW_PITCH_PX as f32;
            let start_device = ((viewport_start_row - window_start_visual_row as f32) * pitch)
                .clamp(0.0, height as f32);
            let end_device = ((viewport_end_row - window_start_visual_row as f32) * pitch)
                .clamp(start_device, height as f32);
            let top = start_device / scale_factor;
            let mut viewport_height = ((end_device - start_device) / scale_factor).max(2.0);
            if top + viewport_height > logical_height {
                viewport_height = (logical_height - top).max(1.0);
            }
            window.paint_quad(
                fill(
                    gpui::Bounds::new(
                        gpui::Point::new(bounds.origin.x, bounds.origin.y + px(top)),
                        size(bounds.size.width, px(viewport_height)),
                    ),
                    TEXT_MUTED.with_alpha(0.40),
                )
                .corner_radii(px(3.0)),
            );
            render_telemetry::increment(Counter::MinimapPaintOps);
            render_telemetry::increment(Counter::KnownPaintOps);
        },
    )
    .size_full()
}

/// Map the editor's stable source-line scroll units to exact minimap visual rows. This conversion
/// deliberately does not read virtual-list row measurements: those become available incrementally
/// during GPUI layout and made the minimap viewport thumb jump while scrolling upward.
#[must_use]
pub fn visual_row_for_source_units(
    snapshot: &MinimapSnapshot,
    total_source_units: f32,
    source_units: f32,
) -> f32 {
    if total_source_units <= f32::EPSILON {
        return 0.0;
    }
    let clamped = source_units.clamp(0.0, total_source_units);
    if clamped >= total_source_units - f32::EPSILON {
        return snapshot.visual_row_count.max(1) as f32;
    }
    let max_line = snapshot.source_line_count.saturating_sub(1) as usize;
    let line = (clamped.floor() as usize).min(max_line);
    let fraction = (clamped - clamped.floor()).clamp(0.0, 0.999);
    let start = snapshot.visual_start_row_for_source_line(line);
    let end = snapshot
        .visual_end_row_for_source_line(line)
        .max(start + 1.0);
    start + (end - start) * fraction
}

#[must_use]
pub fn stable_viewport_visual_span(
    snapshot: &MinimapSnapshot,
    total_source_units: f32,
    visible_source_units: f32,
    top_source_units: f32,
) -> f32 {
    if total_source_units <= f32::EPSILON {
        return 1.0;
    }
    let visual_start = visual_row_for_source_units(snapshot, total_source_units, top_source_units);
    let visual_end = visual_row_for_source_units(
        snapshot,
        total_source_units,
        (top_source_units + visible_source_units).min(total_source_units),
    );
    (visual_end - visual_start).max(1.0)
}

/// The viewport marker's extent, in the visual rows the minimap's vertical geometry is built from.
///
/// `source_unit_span` is [`stable_viewport_visual_span`]'s answer: the visual rows covered by the
/// viewport's *source lines*. `visible_visual_rows` is the viewport's own height expressed in rows of
/// body text. The two answer the same question and can only differ one way — a wrapped source line is
/// several visual rows, so mapping the viewport's row count through the source-unit map *over*-counts
/// it. The smaller value is therefore the honest extent, and on a note whose lines do not wrap the two
/// are equal, so nothing moves. Using the mapped span alone made the marker too tall on wrapped notes,
/// and its height changed as different amounts of wrapping scrolled into view.
#[must_use]
pub fn viewport_marker_visual_span(source_unit_span: f32, visible_visual_rows: f32) -> f32 {
    source_unit_span.min(visible_visual_rows).max(1.0)
}

/// The editor's own bottom padding, expressed in minimap visual rows.
///
/// The editor gives its last block `EDITOR_BOTTOM_PADDING` logical px of free space below the text, and
/// the minimap panel is the same logical height as the editor viewport, so the faithful conversion is
/// the padding times the device scale divided by the row pitch -- one row is `pitch / scale` logical px.
/// Giving the drifting window this much extra travel is what lets the scrollbar lock hold all the way
/// down instead of clamping, and it is why the panel shows the same free space below the last line that
/// the editor does.
#[must_use]
fn minimap_bottom_padding_rows(scale_factor: f32) -> u32 {
    (EDITOR_BOTTOM_PADDING * scale_factor.max(1.0) / MINIMAP_VISUAL_ROW_PITCH_PX as f32)
        .round()
        .max(0.0) as u32
}

/// Pick the sticky window start for the retained minimap atlas.
///
/// The atlas is at most `MAX_MINIMAP_ROWS` rows and is clipped to a sliding window of
/// `visible_rows`, so a document taller than the panel has to decide *where* that window sits. Two
/// regimes, and the caller decides which one applies by supplying `marker_fraction`:
///
/// - `Some(fraction)` — the editor scrollbar is on screen, so the minimap can be locked to it. The
///   window is placed so the viewport's first visual row lands at exactly `fraction` of the panel,
///   which is also where the scrollbar thumb's top edge sits. The viewport marker is still painted
///   from the viewport rows themselves, so this single placement is what makes the marker and the
///   scrollbar thumb coincide: `(viewport_start - start) / visible_rows == fraction`. The clamp to
///   `max_start` is the only case where they can diverge, and it can only bite within the last few
///   percent of the document (the window cannot scroll past its own end).
/// - `None` — no scrollbar (a document that fits, or a chrome-less surface). Fall back to the
///   margin follow: nudge the window only when the viewport approaches an edge, with hysteresis from
///   `previous_start` so the atlas never oscillates between two windows.
fn follow_window_start(
    total_rows: u32,
    visible_rows: u32,
    viewport_start: f32,
    viewport_end: f32,
    marker_fraction: Option<f32>,
    previous_start: u32,
) -> u32 {
    let total_rows = total_rows.max(1);
    let visible_rows = visible_rows.max(1);
    if total_rows <= visible_rows {
        return 0;
    }
    let max_start = total_rows - visible_rows;
    let viewport_start = viewport_start.max(0.0);

    if let Some(marker_fraction) = marker_fraction {
        let lead = marker_fraction.clamp(0.0, 1.0) * visible_rows as f32;
        return (viewport_start - lead).round().clamp(0.0, max_start as f32) as u32;
    }

    let margin = ((visible_rows as f32) * MINIMAP_FOLLOW_MARGIN_FRACTION)
        .round()
        .max(4.0) as u32;
    let margin = margin.min(visible_rows.saturating_sub(1) / 2);
    let mut start = previous_start.min(max_start);
    let viewport_start = viewport_start.floor() as u32;
    let viewport_end = viewport_end.max(viewport_start as f32).ceil() as u32;

    if viewport_start < start.saturating_add(margin) {
        start = viewport_start.saturating_sub(margin);
    } else if viewport_end > start.saturating_add(visible_rows).saturating_sub(margin) {
        start = viewport_end
            .saturating_add(margin)
            .saturating_sub(visible_rows);
    }
    start.min(max_start)
}

fn palette() -> MinimapPalette {
    MinimapPalette {
        // The minimap is a miniature of the editor surface. Using BG_TAB here made fenced-code
        // BG_CODE literally indistinguishable because both tokens were 0x282c34.
        background: bgra(BG_EDITOR),
        code_background: bgra(MINIMAP_CODE_BG),
        text: bgra(EDITOR_TEXT),
        link: bgra(LINK),
        code: bgra(CODE),
        accent: bgra(ACCENT),
        muted: bgra(TEXT_MUTED),
    }
}

fn bgra(color: impl Into<Rgba>) -> [u8; 4] {
    let color = color.into();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    [
        channel(color.b),
        channel(color.g),
        channel(color.r),
        channel(color.a),
    ]
}

#[cfg(test)]
mod tests {
    use super::{
        MinimapTextureCache, follow_window_start, minimap_bottom_padding_rows, palette,
        stable_viewport_visual_span, viewport_marker_visual_span, visual_row_for_source_units,
    };
    use crate::minimap::MinimapSnapshot;
    use inkvault_core::{DocumentId, Revision};
    use std::sync::Arc;

    #[test]
    fn code_surface_is_visually_distinct_from_minimap_background() {
        let palette = palette();
        assert_ne!(palette.background, palette.code_background);
    }

    #[test]
    fn short_minimap_never_scrolls_into_blank_panel_space() {
        assert_eq!(follow_window_start(80, 400, 60.0, 80.0, None, 30), 0);
        // A document that fits never drifts, with or without a scrollbar to lock to.
        assert_eq!(follow_window_start(80, 400, 60.0, 80.0, Some(0.5), 30), 0);
    }

    #[test]
    fn viewport_highlight_span_uses_stable_source_units_not_row_measurements() {
        let snapshot = MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(1),
            source_line_count: 4,
            visual_row_count: 7,
            max_columns: 83,
            source_visual_starts: Arc::from([0, 2, 3, 6, 7]),
            sampled_rows: Arc::from([]),
        };
        let first = stable_viewport_visual_span(&snapshot, 4.0, 1.5, 0.25);
        let repeated = stable_viewport_visual_span(&snapshot, 4.0, 1.5, 0.25);
        assert!((first - repeated).abs() <= f32::EPSILON);
        assert!(first > 1.0);

        let at_bottom = stable_viewport_visual_span(&snapshot, 4.0, 1.0, 3.0);
        assert!((at_bottom - 1.0).abs() <= f32::EPSILON);
    }

    #[test]
    fn viewport_marker_fraction_uses_the_retained_minimap_window() {
        let snapshot = MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(1),
            source_line_count: 1_000,
            visual_row_count: 1_000,
            max_columns: 83,
            source_visual_starts: Arc::from([]),
            sampled_rows: Arc::from([]),
        };
        let cache = MinimapTextureCache {
            identity: None,
            image: None,
            window_start_visual_row: 100,
            visible_visual_rows: 200,
        };
        let (start, end) = cache.viewport_marker_fraction(&snapshot, 150.0, 190.0);
        assert!((start - 0.25).abs() < 0.001);
        assert!((end - 0.45).abs() < 0.001);
    }

    #[test]
    fn source_units_map_deterministically_across_wrapped_lines() {
        let snapshot = MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(1),
            source_line_count: 4,
            visual_row_count: 7,
            max_columns: 83,
            source_visual_starts: Arc::from([0, 2, 3, 6, 7]),
            sampled_rows: Arc::from([]),
        };
        assert!((visual_row_for_source_units(&snapshot, 4.0, 0.5) - 1.0).abs() < 0.001);
        assert!((visual_row_for_source_units(&snapshot, 4.0, 2.5) - 4.5).abs() < 0.001);
        assert!((visual_row_for_source_units(&snapshot, 4.0, 4.0) - 7.0).abs() < 0.001);
    }

    #[test]
    fn long_minimap_follows_smoothly_without_quantized_texture_jumps() {
        // The margin-follow regime (no scrollbar to lock to) keeps its hysteresis: the window only
        // moves once the viewport approaches an edge, and then by at most a couple of rows.
        let visible = 100;
        assert_eq!(follow_window_start(1000, visible, 10.0, 30.0, None, 0), 0);
        assert_eq!(follow_window_start(1000, visible, 60.0, 75.0, None, 0), 0);
        let shifted = follow_window_start(1000, visible, 82.0, 96.0, None, 0);
        assert!(shifted > 0);
        assert!(shifted < 82);
        let next = follow_window_start(1000, visible, 83.0, 97.0, None, shifted);
        assert!(next >= shifted);
        assert!(next.saturating_sub(shifted) <= 2);
    }

    /// The marker's extent is the viewport's own row count whenever the source-unit map would
    /// over-count it — which is exactly the wrapped-note case the field report calls out. On an
    /// unwrapped note the two authorities agree, so nothing moves.
    #[test]
    fn the_marker_extent_is_the_viewport_row_count_on_a_wrapped_note() {
        // Ten source lines that wrap into twenty visual rows: the map turns the viewport's ten rows
        // into twenty, and the marker must stay at ten.
        assert!((viewport_marker_visual_span(20.0, 10.0) - 10.0).abs() < 0.001);
        // An unwrapped note: the two agree and the answer is that value.
        assert!((viewport_marker_visual_span(10.0, 10.0) - 10.0).abs() < 0.001);
        // A viewport taller than the note never yields a marker shorter than one row.
        assert!((viewport_marker_visual_span(0.4, 0.2) - 1.0).abs() < 0.001);
    }

    /// The drifting window's extra travel is the editor's own bottom padding converted to rows. It is
    /// what keeps the scrollbar lock from clamping at the very bottom, which is what made the marker's
    /// bottom edge jump while the editor still had free space below the last line.
    #[test]
    fn the_drifting_window_carries_the_editor_bottom_padding() {
        // 140 logical px at scale 2 is 280 device px, which is 140 rows at the 2 px pitch.
        assert_eq!(minimap_bottom_padding_rows(2.0), 140);
        assert_eq!(minimap_bottom_padding_rows(1.0), 70);
        // A missing scale factor still yields the padding rather than nothing.
        assert_eq!(minimap_bottom_padding_rows(0.0), 70);
    }

    /// The scrollbar-locked regime. The invariant that matters is not the window start itself but
    /// the marker position it produces: `(viewport_start - start) / visible_rows` must equal the
    /// fraction the editor scrollbar thumb sits at. These assertions are written against that
    /// fraction so a future change to the formula cannot silently break the visual lock.
    #[test]
    fn drift_window_places_the_viewport_on_the_scrollbar_fraction() {
        let total = 10_000u32;
        let visible = 1_000u32;
        for fraction in [0.0f32, 0.25, 0.5, 0.9] {
            // `viewport_start` is whatever the editor reports for the same scroll position; the
            // lock must hold for every one of them.
            let viewport_start = (fraction * (total - visible) as f32).round();
            let start = follow_window_start(total, visible, viewport_start, 0.0, Some(fraction), 0);
            let painted = (viewport_start - start as f32) / visible as f32;
            assert!(
                (painted - fraction).abs() <= 0.001,
                "fraction {fraction} painted at {painted}"
            );
        }
    }

    #[test]
    fn drift_window_never_scrolls_past_the_end_of_the_document() {
        let total = 1_000u32;
        let visible = 200u32;
        let max_start = total - visible;
        // A marker fraction of 1.0 is the extreme case: the window cannot move past its own end, so
        // the placement is clamped rather than allowed to run off the atlas.
        let start = follow_window_start(total, visible, 900.0, 1_000.0, Some(1.0), 0);
        assert!(start <= max_start);
        let start = follow_window_start(total, visible, 5.0, 25.0, Some(0.0), 0);
        assert_eq!(start, 5);
        // The top of the document is the one place the lock is exact for free.
        assert_eq!(
            follow_window_start(total, visible, 0.0, 20.0, Some(0.0), 0),
            0
        );
    }

    /// Scrolling down by one viewport must move the window by the same amount, otherwise the atlas
    /// would appear to slip under the pointer during a drag. This is what "drift algorithm" has to
    /// keep: a monotone, unit-slope response to the editor's own scroll position.
    #[test]
    fn drift_window_tracks_the_viewport_one_to_one() {
        let total = 5_000u32;
        let visible = 500u32;
        let first = follow_window_start(total, visible, 2_000.0, 2_200.0, Some(0.4), 0);
        let second = follow_window_start(total, visible, 2_010.0, 2_210.0, Some(0.4), first);
        assert_eq!(second as i64 - first as i64, 10);
    }
}
