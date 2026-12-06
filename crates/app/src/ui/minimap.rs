use crate::{
    minimap::model::MINIMAP_VISUAL_ROW_PITCH_PX,
    minimap::{
        MinimapSnapshot,
        rasterizer::{MinimapPalette, rasterize_sampled_atlas},
    },
    render_telemetry::{self, Counter, Stage},
    ui::shell::{ACCENT, BG_EDITOR, CODE, EDITOR_TEXT, LINK, MINIMAP_CODE_BG, TEXT_MUTED},
};
use gpui::{ContentMask, RenderImage, Rgba, canvas, fill, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};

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
    /// The panel's height in **document rows** at the fixed minimap scale -- `H_view / pitch`, the
    /// painter's exact value, not a ceiling of it. The band's height, the drift and the pointer
    /// gestures are all expressed against it, so it is one number with one owner rather than a second
    /// estimate made from the panel's pixel height. The exact value matters: a ceiling disagrees with
    /// the paint by up to one row, which is a whole band-height's worth of drift on a short note.
    panel_rows: f32,
}

impl MinimapTextureCache {
    /// The panel's height in document rows at the fixed minimap scale.
    #[must_use]
    pub fn panel_rows(&self) -> f32 {
        self.panel_rows.max(1.0)
    }

    /// The painted band in panel fractions -- the fixed-height highlight the pointer grabs.
    ///
    /// The editor's scrollbar is the source of truth (ADR-0072), so the band is a pure function of the
    /// scrollbar's own progress, the viewport's row count and the scale. Nothing here reads a window,
    /// because there is no window: the map is a fixed-scale atlas that is *translated*, not clipped.
    #[must_use]
    pub fn viewport_marker_fraction(
        &self,
        snapshot: &MinimapSnapshot,
        viewport_start_row: f32,
        viewport_rows: f32,
        progress: f32,
    ) -> (f32, f32) {
        let panel_rows = self.panel_rows();
        let (slider_rows, top_rows, _offset_rows) = minimap_scroll_geometry(
            snapshot.visual_row_count.max(1) as f32,
            viewport_start_row,
            viewport_rows,
            panel_rows,
            progress,
        );
        let top = (top_rows / panel_rows).clamp(0.0, 1.0);
        let height = (slider_rows / panel_rows).clamp(0.0, 1.0 - top);
        (top, top + height)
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

/// The minimap's scroll geometry, in **document rows**. One place, three numbers, all of them derived
/// from the editor's scrollbar -- the one authority (ADR-0072):
///
/// * `slider` -- the band's height, `H_slider / pitch`: the **viewport's own row count**, clamped to
///   the note and to the panel. It depends only on the viewport height, the scale and the document, so
///   it does **not** change during a scroll, and it is never derived from the viewport's end row --
///   that end is clamped into the document and collapsed the band to a sliver at the very bottom.
/// * `top` -- the band's top in panel rows, `p * (min(H_doc, H_view) - H_slider)`, where `p` is the
///   scrollbar's own progress. At `p = 0` it is `0` and at `p = 1` it is the whole free travel, so the
///   band touches the panel's top and bottom at the two ends of the note. Because `p` is the same
///   number the scrollbar thumb is placed from, the band and the thumb cannot disagree about where the
///   viewport is.
/// * `offset` -- the atlas translation, from [`minimap_map_offset`].
///
/// `viewport_rows` is a **count of rows**, not an end row. Passing the end instead is the bug this
/// signature exists to prevent.
#[must_use]
pub fn minimap_scroll_geometry(
    total_rows: f32,
    viewport_start_row: f32,
    viewport_rows: f32,
    panel_rows: f32,
    progress: f32,
) -> (f32, f32, f32) {
    let total = total_rows.max(1.0);
    let panel = panel_rows.max(1.0);
    let span = viewport_rows.max(1.0);
    let slider = span.min(total).min(panel);
    let travel = (total.min(panel) - slider).max(0.0);
    let top = progress.clamp(0.0, 1.0) * travel;
    let offset = minimap_map_offset(viewport_start_row, top, total, panel);
    (slider, top, offset)
}

/// The atlas translation in rows -- the drift, and the honest one.
///
/// The band is placed by the scrollbar's progress, so the map has to move by exactly as much as is
/// needed for the band to cover the row the editor's viewport starts at: `viewport_start_row` less the
/// band's own top. It is bounded to `H_map - H_view`, so the map's bottom edge can never leave the
/// panel -- which is what makes `p = 1` land the map's bottom edge on the panel's bottom edge, and
/// what stops the atlas from sliding past its own end when `viewport_start_row` saturates at the
/// document's last row.
///
/// On a **proportional** note (no wrapping, so the viewport's row and the scrollbar's unit advance
/// together) this reduces exactly to the specification's `p * (H_map - H_view)`: the two terms are
/// `p * (H_doc - H_view)` and `p * (H_view - H_slider)`, whose difference is `p * (H_map - H_view)`.
/// On a wrapped note it is the honest value rather than the proportional one, so the band keeps
/// covering the row the viewport actually starts at. It grows monotonically with the scroll, so the
/// map moves on any non-zero scroll rather than only at the edges.
#[must_use]
pub fn minimap_map_offset(
    viewport_start_row: f32,
    band_top_rows: f32,
    total_rows: f32,
    panel_rows: f32,
) -> f32 {
    let max_offset = (total_rows.max(1.0) - panel_rows.max(1.0)).max(0.0);
    (viewport_start_row - band_top_rows).clamp(0.0, max_offset)
}

/// Where a press at `local_ratio` of the panel lands in a **short** picture.
///
/// When the whole document fits the panel, the atlas is not clipped and does not drift: the picture
/// occupies the top `total_rows / panel_rows` of the panel and row `y` of the panel is row
/// `y / (total_rows / panel_rows)` of the document. A press below the picture is the document's end,
/// not a fraction of blank space. When the map is clipped (`total_rows >= panel_rows`) the panel and
/// the picture are the same height, so the ratio is already a document fraction.
#[must_use]
pub fn minimap_click_document_fraction(total_rows: f32, panel_rows: f32, local_ratio: f32) -> f32 {
    let total = total_rows.max(1.0);
    let panel = panel_rows.max(1.0);
    let local = local_ratio.clamp(0.0, 1.0);
    if total + 0.5 >= panel {
        return local;
    }
    (local * panel / total).clamp(0.0, 1.0)
}

/// How far the band can travel on the panel, as a panel fraction.
///
/// The band's top runs from the panel's top to `min(total_rows, panel_rows) - slider_rows`: on a
/// clipped map that is the panel's own travel, and on a short map it stops with the picture instead of
/// running into the blank space below it.
#[must_use]
pub fn minimap_band_travel_fraction(total_rows: f32, panel_rows: f32, slider_rows: f32) -> f32 {
    let panel = panel_rows.max(1.0);
    let travel = (total_rows.max(1.0).min(panel) - slider_rows.max(0.0)).max(0.0);
    (travel / panel).clamp(0.0, 1.0)
}

/// Paint a retained sampled-row atlas plus a separate viewport highlight.
///
/// `viewport_rows` is the viewport's own row count -- the number of document rows the reader can see --
/// and `progress` is the **editor scrollbar's** progress, `0.0` at the top of the note and `1.0` at its
/// bottom. The band is placed from that progress, so the band and the scrollbar thumb are the same
/// statement about the same viewport (ADR-0072); the map's translation is derived from it too, so the
/// band ends up covering the rows the editor is showing.
///
/// The atlas has at most the bounded minimap sample count (4096 rows), even for a much larger
/// document. It is stretched to the document's virtual fixed-pitch height and translated by the drift.
/// Therefore editor scrolling changes only a transform and the lightweight highlight geometry. Pixel
/// generation is keyed solely by immutable content/theme/device identity, following the same
/// retained-content principle used by Nexus' viewport scene caches.
pub fn render(
    snapshot: Arc<MinimapSnapshot>,
    viewport_start_row: f32,
    viewport_rows: f32,
    progress: f32,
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

            // The minimap is a **fixed-scale miniature**, the way Sublime Text's is: one document row is
            // `MINIMAP_VISUAL_ROW_PITCH_PX` device px, so the atlas is `H_map = H_doc * s` tall and is
            // *translated* by the drift rather than clipped to a window. Everything below is derived from
            // the editor's scrollbar -- the scrollbar is the source of truth (ADR-0072) -- so there is no
            // independent state to fall out of sync.
            let pitch = MINIMAP_VISUAL_ROW_PITCH_PX as f32;
            // The geometry uses the panel's *exact* height in rows (`logical_height * scale / pitch`),
            // not a ceiling. A ceiling would make `H_slider` shrink by up to a row near the bottom as the
            // band is clamped back inside the panel, which breaks "the band height is constant during a
            // scroll" and "the band never leaves the panel" (ADR-0072, acceptance criteria 5 and 6). The
            // same exact number is published to the cache, so the pointer gestures measure against the
            // panel the painter drew.
            let panel_rows = (logical_height * scale_factor / pitch).max(1.0);
            let total_rows = snapshot.visual_row_count.max(1) as f32;
            let (slider_rows, top_rows, offset_rows) = minimap_scroll_geometry(
                total_rows,
                viewport_start_row,
                viewport_rows,
                panel_rows,
                progress,
            );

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
                cache.panel_rows = panel_rows;
                cache.image_for_snapshot(&snapshot, identity, width, palette, window)
            };

            // `editor-minimap` already owns BG_EDITOR, so custom paint does not submit a redundant
            // background quad. Besides saving one quad per frame, this avoids passing a semantic
            // ThemeColorToken directly to `fill` (GPUI accepts concrete Hsla/Rgba there).
            if let Some(image) = image {
                let clip_bounds = window.content_mask().bounds.intersect(&bounds);
                window.with_content_mask(
                    Some(ContentMask {
                        bounds: clip_bounds,
                    }),
                    |window| {
                        // The atlas is drawn at its full `H_map` height and moved up by the drift, so at
                        // `p = 1` its bottom edge is exactly the panel's bottom edge.
                        let map_height = (total_rows * pitch) / scale_factor;
                        let y = -(offset_rows * pitch) / scale_factor;
                        let image_bounds = gpui::Bounds::new(
                            gpui::Point::new(bounds.origin.x, bounds.origin.y + px(y)),
                            size(bounds.size.width, px(map_height.max(1.0))),
                        );
                        let _ = window.paint_image(
                            image_bounds,
                            image_bounds,
                            Default::default(),
                            image,
                            0,
                            false,
                        );
                        render_telemetry::increment(Counter::MinimapPaintOps);
                        render_telemetry::increment(Counter::KnownPaintOps);
                    },
                );
            }

            // Keep the viewport band as a separate overlay over the retained atlas. It must never become
            // part of cached minimap pixels, otherwise every scroll frame invalidates the expensive
            // content image. Its height is `H_slider` -- the viewport's own row count -- fixed for as long
            // as the viewport, the scale and the document are; its top is `p` times the free travel, so it
            // touches the panel's top at `p = 0` and its bottom at `p = 1`. `p` is the editor scrollbar's
            // own progress, which is what makes the band and the thumb move as one.
            let top = (top_rows * pitch) / scale_factor;
            let viewport_height = ((slider_rows * pitch) / scale_factor).max(2.0);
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
        MinimapTextureCache, minimap_band_travel_fraction, minimap_click_document_fraction,
        minimap_map_offset, minimap_scroll_geometry, palette, visual_row_for_source_units,
    };
    use crate::minimap::MinimapSnapshot;
    use inkvault_core::{DocumentId, Revision};
    use std::sync::Arc;

    /// The long-note fixture the acceptance criteria are stated against.
    const TOTAL: f32 = 10_000.0;
    const SPAN: f32 = 27.0;
    const PANEL: f32 = 800.0;

    /// The row an unwrapped note's viewport starts at for a given progress. On such a note the
    /// scrollbar's own units and the map's visual rows advance together, which is the case the
    /// specification's formulas describe.
    fn proportional_start(total: f32, span: f32, progress: f32) -> f32 {
        progress * (total - span)
    }

    #[test]
    fn code_surface_is_visually_distinct_from_minimap_background() {
        let palette = palette();
        assert_ne!(palette.background, palette.code_background);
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

    /// Iteration 121: a short map is a complete picture, so a press names the row under the pointer.
    ///
    /// The panel may be much taller than the document's picture. Treating the panel fraction as a
    /// document fraction made every press land above the picture; the conversion has to divide by the
    /// share of the panel the picture covers, and a press in the blank space below it is the end.
    #[test]
    fn a_short_map_press_names_the_row_under_the_pointer() {
        // 300 document rows in a 1000-row panel: the picture covers the first 30 %. A press halfway
        // down the picture is the document's middle, not 15 %.
        assert!((minimap_click_document_fraction(300.0, 1000.0, 0.15) - 0.5).abs() < 0.001);
        assert!((minimap_click_document_fraction(300.0, 1000.0, 0.30) - 1.0).abs() < 0.001);
        // Below the picture is the document's end, never a fraction of blank space.
        assert_eq!(minimap_click_document_fraction(300.0, 1000.0, 0.80), 1.0);
        // A clipped map fills the panel, so the panel fraction is already a document fraction.
        assert!((minimap_click_document_fraction(2000.0, 1000.0, 0.42) - 0.42).abs() < 0.001);
    }

    /// Iteration 121: the band can only travel over its own picture on a short map.
    #[test]
    fn a_short_map_band_travels_only_over_its_picture() {
        // 300 rows of picture, a 60-row band, in a 1000-row panel: 240 rows of travel = 24 %.
        assert!((minimap_band_travel_fraction(300.0, 1000.0, 60.0) - 0.24).abs() < 0.001);
        // A clipped map keeps the panel's own travel: (1000 - 60) / 1000 = 94 %.
        assert!((minimap_band_travel_fraction(2000.0, 1000.0, 60.0) - 0.94).abs() < 0.001);
        // A document that fits the panel entirely has nowhere to travel.
        assert_eq!(minimap_band_travel_fraction(50.0, 1000.0, 60.0), 0.0);
    }

    /// Acceptance criteria 1 and 2: the band is flush with the panel's top at the start of the note and
    /// with its bottom at the end, so the last line of the document is always covered. The map's bottom
    /// edge is the panel's bottom edge at `p = 1`, which is what makes the drift "arrive".
    #[test]
    fn the_band_touches_the_panel_top_at_the_start_and_its_bottom_at_the_end() {
        let (_slider, top, offset) = minimap_scroll_geometry(TOTAL, 0.0, SPAN, PANEL, 0.0);
        assert_eq!(top, 0.0, "the band must start at the panel top");
        assert_eq!(offset, 0.0, "a note at its own top does not drift");

        let (slider, top, offset) = minimap_scroll_geometry(TOTAL, TOTAL - SPAN, SPAN, PANEL, 1.0);
        assert!(
            (top + slider - PANEL).abs() < 0.001,
            "the band must end at the panel bottom: {top} + {slider} != {PANEL}"
        );
        assert!(
            (offset - (TOTAL - PANEL)).abs() < 0.001,
            "the map's bottom edge must be the panel's bottom edge, offset was {offset}"
        );
    }

    /// Acceptance criterion 3, the worked example from the specification: `H_map = 1.5 * H_view` at 10 %
    /// scroll drifts the map by 5 % of the panel, and at the end the map's bottom is the panel's bottom.
    /// This is the guarantee that the honest, row-measured drift still *is* the specified one wherever
    /// the specified one is well defined.
    #[test]
    fn the_map_drifts_by_the_documented_fraction_of_the_panel() {
        let panel = 800.0f32;
        let total = panel * 1.5;
        let span = 100.0f32;
        let progress = 0.1f32;
        let start = proportional_start(total, span, progress);
        let (_slider, _top, offset) = minimap_scroll_geometry(total, start, span, panel, progress);
        assert!((offset - 0.05 * panel).abs() < 0.5, "offset was {offset}");
        let (_slider, _top, offset) =
            minimap_scroll_geometry(total, total - span, span, panel, 1.0);
        assert!(
            (offset - (total - panel)).abs() < 0.001,
            "offset was {offset}"
        );
    }

    /// Acceptance criterion 4: the drift is monotone, so the map never jumps back or sticks.
    #[test]
    fn the_map_drifts_monotonically_with_the_scroll() {
        let (total, span, panel) = (5_000.0f32, 27.0f32, 800.0f32);
        let mut previous = -1.0;
        for step in 0..=100 {
            let progress = step as f32 / 100.0;
            let start = proportional_start(total, span, progress);
            let (_slider, _top, offset) =
                minimap_scroll_geometry(total, start, span, panel, progress);
            assert!(offset >= previous, "offset went backwards at step {step}");
            previous = offset;
        }
    }

    /// Acceptance criterion 5: the band's height is a property of the viewport, the scale and the
    /// document -- not of the scroll position, and not of where the viewport's start row saturates.
    #[test]
    fn the_band_height_does_not_change_during_a_scroll() {
        let expected = SPAN.min(TOTAL).min(PANEL);
        for step in 0..=20 {
            let progress = step as f32 / 20.0;
            let start = proportional_start(TOTAL, SPAN, progress);
            let (slider, _top, _offset) =
                minimap_scroll_geometry(TOTAL, start, SPAN, PANEL, progress);
            assert!(
                (slider - expected).abs() < 1e-3,
                "band height changed at step {step}: {slider} != {expected}"
            );
        }
        // The end of the note is where the extent used to collapse: the viewport's start row saturates
        // at the document's last row there, so an extent derived from `end - start` shrank to the
        // editor's bottom padding -- a sliver of a band exactly when the reader was at the bottom.
        let (slider, _top, _offset) = minimap_scroll_geometry(TOTAL, TOTAL, SPAN, PANEL, 1.0);
        assert!(
            (slider - expected).abs() < 1e-3,
            "the band collapsed at the end of the note: {slider} != {expected}"
        );
    }

    /// Acceptance criterion 6: the band never leaves the panel.
    #[test]
    fn the_band_never_leaves_the_panel() {
        for step in 0..=50 {
            let progress = step as f32 / 50.0;
            let start = proportional_start(TOTAL, SPAN, progress);
            let (slider, top, _offset) =
                minimap_scroll_geometry(TOTAL, start, SPAN, PANEL, progress);
            assert!(top >= 0.0, "band above the panel at step {step}");
            assert!(
                top + slider <= PANEL + 0.001,
                "band below the panel at step {step}"
            );
        }
    }

    /// A note that fits the viewport never drifts and never scrolls, and its band covers the note.
    #[test]
    fn a_note_that_fits_the_viewport_never_drifts() {
        let (slider, top, offset) = minimap_scroll_geometry(80.0, 0.0, 400.0, 800.0, 0.0);
        assert_eq!(top, 0.0);
        assert_eq!(offset, 0.0);
        assert!(
            (slider - 80.0).abs() < 0.001,
            "the band covers the whole note"
        );
    }

    /// The drift's whole purpose: the band must sit over the row the editor's viewport starts at, so the
    /// picture under the band is the picture on screen. The band's *position* comes from the scrollbar's
    /// progress, and the map moves to meet it -- including on a wrapped note, where the viewport's row
    /// runs ahead of the scrollbar's own fraction.
    #[test]
    fn the_band_covers_the_row_the_viewport_starts_at() {
        for step in 0..=20 {
            let progress = step as f32 / 20.0;
            let start = proportional_start(TOTAL, SPAN, progress);
            let (_slider, top, offset) =
                minimap_scroll_geometry(TOTAL, start, SPAN, PANEL, progress);
            assert!(
                ((offset + top) - start).abs() < 0.001,
                "the band left the viewport's first row at step {step}"
            );
        }
        // A wrapped note: `start` is the wrap-mapped row and is deliberately not `p * (total - span)`.
        let start = 6_000.0;
        let (_slider, top, offset) = minimap_scroll_geometry(TOTAL, start, SPAN, PANEL, 0.6);
        assert!(
            ((offset + top) - start).abs() < 0.001,
            "the drift must be measured from the row, not from p"
        );
    }

    /// The atlas may never slide past its own end. `viewport_start_row` saturates at the document's last
    /// row when the editor scrolls into its bottom padding, so the raw difference would overshoot; the
    /// bound is `H_map - H_view`, and it is exactly reached at the end of the note.
    #[test]
    fn the_map_offset_never_leaves_the_panel() {
        let (_slider, _top, offset) = minimap_scroll_geometry(TOTAL, TOTAL, SPAN, PANEL, 1.0);
        assert!(
            (offset - (TOTAL - PANEL)).abs() < 0.001,
            "a saturated start row must not overshoot, offset was {offset}"
        );
        assert_eq!(
            minimap_map_offset(0.0, 0.0, 80.0, 800.0),
            0.0,
            "a map that fits the panel never drifts"
        );
    }

    /// The hit test must agree with the painted band, because the pointer gesture *is* the band.
    #[test]
    fn the_band_fraction_matches_the_painted_band() {
        let snapshot = MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(1),
            source_line_count: 10_000,
            visual_row_count: 10_000,
            max_columns: 83,
            source_visual_starts: Arc::from([]),
            sampled_rows: Arc::from([]),
        };
        let cache = MinimapTextureCache {
            identity: None,
            image: None,
            panel_rows: PANEL,
        };
        let (start, end) = cache.viewport_marker_fraction(&snapshot, 0.0, SPAN, 0.0);
        assert!((start - 0.0).abs() < 0.001);
        assert!((end - SPAN / PANEL).abs() < 0.001);
        let (start, end) = cache.viewport_marker_fraction(&snapshot, TOTAL - SPAN, SPAN, 1.0);
        assert!(
            (end - 1.0).abs() < 0.001,
            "the band must reach the panel bottom: {start}..{end}"
        );
    }
}
