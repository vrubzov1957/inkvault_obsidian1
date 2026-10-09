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
    /// How many document rows the panel shows at the fixed minimap scale. The band's height, the
    /// drift and the pointer gestures are all expressed against it, so it is one number with one
    /// owner rather than a second estimate made from the panel's pixel height.
    visible_visual_rows: u32,
}

impl MinimapTextureCache {
    /// The panel's row capacity at the fixed minimap scale.
    #[must_use]
    pub fn visible_row_capacity(&self) -> u32 {
        self.visible_visual_rows.max(1)
    }

    /// The painted band in panel fractions -- the fixed-height highlight the pointer grabs.
    ///
    /// The editor's scrollbar is the source of truth (ADR-0071), so the band is a pure function of the
    /// scroll progress and the scale: top is `p * (1 - s)` and height is `s`, where `s` is the band's
    /// share of the panel. Nothing here reads a window, because there is no window: the map is a
    /// fixed-scale atlas that is *translated*, not clipped.
    #[must_use]
    pub fn viewport_marker_fraction(
        &self,
        snapshot: &MinimapSnapshot,
        viewport_start_row: f32,
        viewport_end_row: f32,
    ) -> (f32, f32) {
        let panel_rows = self.visible_visual_rows.max(1) as f32;
        let (_p, slider_rows, top_rows) = minimap_scroll_geometry(
            snapshot.visual_row_count.max(1) as f32,
            viewport_start_row,
            viewport_end_row,
            panel_rows,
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
/// from the scroll position and the scale (ADR-0071):
///
/// * `p` -- the scroll progress, `scrollTop / (H_doc - H_view)`, clamped to `0..=1` and zero when the
///   note fits the viewport.
/// * `slider_rows` -- the band's height, `H_view * s` in rows, which is exactly the number of rows the
///   viewport shows. It depends only on the viewport height, the scale and the document, so it does
///   **not** change during a scroll.
/// * `top_rows` -- the band's top in panel rows, `p * (H_view - H_slider)` in rows, which is
///   `scrollTop * s - mapOffset`. At `p = 0` it is `0` and at `p = 1` it is `panel_rows - slider_rows`,
///   so the band touches the panel's top and bottom at the two ends of the note.
#[must_use]
pub fn minimap_scroll_geometry(
    total_rows: f32,
    viewport_start_row: f32,
    viewport_end_row: f32,
    panel_rows: f32,
) -> (f32, f32, f32) {
    let total = total_rows.max(1.0);
    let panel = panel_rows.max(1.0);
    let span = (viewport_end_row - viewport_start_row).max(1.0);
    let p = if total <= span {
        0.0
    } else {
        (viewport_start_row / (total - span)).clamp(0.0, 1.0)
    };
    let slider = span.min(total).min(panel);
    let top = p * (panel - slider).max(0.0);
    (p, slider, top)
}

/// The atlas translation in rows -- the drift: `p * (H_map - H_view)`, and zero when the map fits the
/// panel. It grows monotonically with `p`, so the map moves on any non-zero scroll rather than only at
/// the edges, and at `p = 1` the map's bottom coincides with the panel's bottom.
#[must_use]
pub fn minimap_map_offset(total_rows: f32, panel_rows: f32, p: f32) -> f32 {
    let map = total_rows.max(1.0);
    let panel = panel_rows.max(1.0);
    if map <= panel {
        0.0
    } else {
        p.clamp(0.0, 1.0) * (map - panel)
    }
}

/// Paint a retained sampled-row atlas plus a separate viewport highlight.
///
/// `bottom_padding_rows` is the editor's own bottom padding in **document rows** -- the same unit as
/// `visual_row_count` and as the marker's row positions. One panel pixel is one document row, so it is
/// also the height the free space paints at.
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

            // The minimap is a **fixed-scale miniature**, the way Sublime Text's is: one document row is
            // `MINIMAP_VISUAL_ROW_PITCH_PX` device px, so the atlas is `H_map = H_doc * s` tall and is
            // *translated* by the drift rather than clipped to a window. Everything below is derived from
            // the editor's scroll position -- the scrollbar is the source of truth (ADR-0071) -- so there
            // is no independent state to fall out of sync.
            let pitch = MINIMAP_VISUAL_ROW_PITCH_PX as f32;
            // The geometry uses the panel's *exact* height in rows (`logical_height * scale / pitch`),
            // not a ceiling. A ceiling would make `H_slider` shrink by up to a row near the bottom as the
            // band is clamped back inside the panel, which breaks "the band height is constant during a
            // scroll" and "the band never leaves the panel" (ADR-0071, acceptance criteria 5 and 6). The
            // atlas row budget still uses the ceiling so the sampled content always covers the panel.
            let panel_rows = (logical_height * scale_factor / pitch).max(1.0);
            let panel_capacity = panel_rows.ceil().max(1.0);
            let total_rows = snapshot.visual_row_count.max(1) as f32;
            let (p, slider_rows, top_rows) = minimap_scroll_geometry(
                total_rows,
                viewport_start_row,
                viewport_end_row,
                panel_rows,
            );
            let offset_rows = minimap_map_offset(total_rows, panel_rows, p);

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
                cache.visible_visual_rows = panel_capacity as u32;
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
                        // The atlas is drawn at its full `H_map` height and moved up by the drift, so at
                        // `p = 1` its bottom edge is exactly the panel's bottom edge.
                        let map_height = (total_rows * pitch) / scale_factor;
                        let y = -(offset_rows * pitch) / scale_factor;
                        let image_bounds = gpui::Bounds::new(
                            gpui::Point::new(bounds.origin.x, bounds.origin.y + px(y)),
                            size(bounds.size.width, px(map_height.max(1.0))),
                        );
                        let _ =
                            window.paint_image(image_bounds, Default::default(), image, 0, false);
                        render_telemetry::increment(Counter::MinimapPaintOps);
                        render_telemetry::increment(Counter::KnownPaintOps);
                    },
                );
            }

            // Keep the viewport band as a separate overlay over the retained atlas. It must never become
            // part of cached minimap pixels, otherwise every scroll frame invalidates the expensive
            // content image. Its height is `H_slider`, fixed for as long as the viewport, the scale and the
            // document are; its top is `p * (H_view - H_slider)`, so it touches the panel's top at `p = 0`
            // and its bottom at `p = 1`.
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
        MinimapTextureCache, minimap_map_offset, minimap_scroll_geometry, palette,
        visual_row_for_source_units,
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

    /// Acceptance criteria 1 and 2: the band is flush with the panel's top at the start of the note and
    /// with its bottom at the end, so the last line of the document is always covered.
    #[test]
    fn the_band_touches_the_panel_top_at_the_start_and_its_bottom_at_the_end() {
        let (total, span, panel) = (10_000.0f32, 27.0f32, 800.0f32);
        let (p, _slider, top) = minimap_scroll_geometry(total, 0.0, span, panel);
        assert_eq!(p, 0.0);
        assert_eq!(top, 0.0, "the band must start at the panel top");

        let (p, slider, top) = minimap_scroll_geometry(total, total - span, total, panel);
        assert!(
            (p - 1.0).abs() < 0.001,
            "the end of the note is p = 1, got {p}"
        );
        assert!(
            (top + slider - panel).abs() < 0.001,
            "the band must end at the panel bottom: {top} + {slider} != {panel}"
        );
    }

    /// Acceptance criterion 3, the worked example from the spec: `H_map = 1.5 * H_view` at 10 % scroll
    /// drifts the map by 5 % of the panel, and at the end the map's bottom is the panel's bottom.
    #[test]
    fn the_map_drifts_by_the_documented_fraction_of_the_panel() {
        let panel = 800.0f32;
        let total = panel * 1.5;
        let span = 100.0f32;
        let scroll = 0.1 * (total - span);
        let (p, _, _) = minimap_scroll_geometry(total, scroll, scroll + span, panel);
        assert!((p - 0.1).abs() < 0.001, "p was {p}");
        let offset = minimap_map_offset(total, panel, p);
        assert!((offset - 0.05 * panel).abs() < 0.5, "offset was {offset}");
        let offset = minimap_map_offset(total, panel, 1.0);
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
            let scroll = (total - span) * step as f32 / 100.0;
            let (p, _, _) = minimap_scroll_geometry(total, scroll, scroll + span, panel);
            let offset = minimap_map_offset(total, panel, p);
            assert!(offset >= previous, "offset went backwards at step {step}");
            previous = offset;
        }
    }

    /// Acceptance criterion 5: the band's height is a property of the viewport, the scale and the
    /// document -- not of the scroll position.
    #[test]
    fn the_band_height_does_not_change_during_a_scroll() {
        let (total, span, panel) = (10_000.0f32, 27.0f32, 800.0f32);
        // `H_slider` is a property of the viewport, scale and document only: it is
        // `span.min(total).min(panel)` and must not depend on the scroll position. The tolerance is
        // loose against the float noise introduced by reconstructing `viewport_end = scroll + span`
        // each step, but far below any real regression (a scroll-dependent band would shift by a row).
        let expected = span.min(total).min(panel);
        for step in 0..=20 {
            let scroll = (total - span) * step as f32 / 20.0;
            let (_, slider, _) = minimap_scroll_geometry(total, scroll, scroll + span, panel);
            assert!(
                (slider - expected).abs() < 1e-3,
                "band height changed at step {step}: {slider} != {expected}"
            );
        }
    }

    /// Acceptance criterion 6: the band never leaves the panel.
    #[test]
    fn the_band_never_leaves_the_panel() {
        let (total, span, panel) = (10_000.0f32, 27.0f32, 800.0f32);
        for step in 0..=50 {
            let scroll = (total - span) * step as f32 / 50.0;
            let (_, slider, top) = minimap_scroll_geometry(total, scroll, scroll + span, panel);
            assert!(top >= 0.0, "band above the panel at step {step}");
            assert!(
                top + slider <= panel + 0.001,
                "band below the panel at step {step}"
            );
        }
    }

    /// A note that fits the viewport never drifts and never scrolls, and its band covers the note.
    #[test]
    fn a_note_that_fits_the_viewport_never_drifts() {
        let (p, slider, top) = minimap_scroll_geometry(80.0, 0.0, 400.0, 800.0);
        assert_eq!(p, 0.0);
        assert_eq!(top, 0.0);
        assert!(
            (slider - 80.0).abs() < 0.001,
            "the band covers the whole note"
        );
        assert_eq!(minimap_map_offset(80.0, 800.0, 0.0), 0.0);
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
            visible_visual_rows: 800,
        };
        let (start, end) = cache.viewport_marker_fraction(&snapshot, 0.0, 27.0);
        assert!((start - 0.0).abs() < 0.001);
        assert!((end - 27.0 / 800.0).abs() < 0.001);
        let (start, end) = cache.viewport_marker_fraction(&snapshot, 9_973.0, 10_000.0);
        assert!(
            (end - 1.0).abs() < 0.001,
            "the band must reach the panel bottom: {start}..{end}"
        );
    }
}
