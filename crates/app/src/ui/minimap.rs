use crate::{
    minimap::{
        MinimapSnapshot,
        model::MINIMAP_VISUAL_ROW_PITCH_PX,
        rasterizer::{MinimapPalette, rasterize},
    },
    ui::shell::{ACCENT, BG_EDITOR, CODE, EDITOR_TEXT, LINK, MINIMAP_CODE_BG, TEXT_MUTED},
};
use gpui::{RenderImage, Rgba, canvas, fill, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};

const MINIMAP_FOLLOW_MARGIN_FRACTION: f32 = 0.18;
/// Re-rasterizing the minimap texture for every one-row scroll step is expensive. Keep the
/// texture window on small visual-row quanta while the highlight itself still moves every frame.
const MINIMAP_TEXTURE_WINDOW_STEP_ROWS: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TextureSignature {
    document_id: inkvault_core::DocumentId,
    revision: inkvault_core::Revision,
    width: u32,
    height: u32,
    max_columns: u16,
    window_start_visual_row: u32,
    theme_generation: u64,
}

#[derive(Default)]
pub struct MinimapTextureCache {
    signature: Option<TextureSignature>,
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
}

/// Paint the projected visual snapshot as one cached image and keep the viewport highlight as a
/// separate overlay. Unlike the old whole-document compression, tall notes use a fixed-pitch
/// minimap window that follows the editor only when the highlight approaches a comfort margin.
/// Short notes stay packed at the top, so the highlight can never falsely travel through blank
/// minimap space just because the editor itself reached the bottom.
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
            let scale_factor = window.scale_factor().max(1.0);
            let logical_width = f32::from(bounds.size.width).max(1.0);
            let logical_height = f32::from(bounds.size.height).max(1.0);
            let width = (logical_width * scale_factor).ceil().max(1.0) as u32;
            let height = (logical_height * scale_factor).ceil().max(1.0) as u32;
            let visible_visual_rows = height.saturating_add(MINIMAP_VISUAL_ROW_PITCH_PX - 1)
                / MINIMAP_VISUAL_ROW_PITCH_PX;

            let window_start_visual_row = {
                let cache = texture_cache.borrow();
                follow_window_start(
                    snapshot.visual_row_count.max(1),
                    visible_visual_rows.max(1),
                    viewport_start_row,
                    viewport_end_row,
                    cache.window_start_visual_row,
                )
            };
            let signature = TextureSignature {
                document_id: snapshot.document_id,
                revision: snapshot.revision,
                width,
                height,
                max_columns: snapshot.max_columns,
                window_start_visual_row,
                theme_generation,
            };

            let image = {
                let mut cache = texture_cache.borrow_mut();
                cache.window_start_visual_row = window_start_visual_row;
                cache.visible_visual_rows = visible_visual_rows.max(1);
                if cache.signature != Some(signature) || cache.image.is_none() {
                    let bitmap =
                        rasterize(&snapshot, width, height, palette, window_start_visual_row);
                    debug_assert_eq!(bitmap.document_id, snapshot.document_id);
                    debug_assert_eq!(bitmap.revision, snapshot.revision);
                    let Some(buffer) =
                        image::RgbaImage::from_raw(bitmap.width, bitmap.height, bitmap.pixels)
                    else {
                        return;
                    };
                    let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                    if let Some(previous) = cache.image.replace(image.clone()) {
                        let _ = window.drop_image(previous);
                    }
                    cache.signature = Some(signature);
                }
                cache.image.clone()
            };

            if let Some(image) = image {
                let _ = window.paint_image(bounds, Default::default(), image, 0, false);
            }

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
        },
    )
    .size_full()
}

pub fn stable_viewport_visual_span(
    snapshot: &MinimapSnapshot,
    total_source_units: f32,
    visible_source_units: f32,
    top_source_units: f32,
) -> f32 {
    if total_source_units <= f32::EPSILON {
        return 1.0;
    }

    let source_to_visual = |source_units: f32| {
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
    };

    let visual_start = source_to_visual(top_source_units);
    let visual_end =
        source_to_visual((top_source_units + visible_source_units).min(total_source_units));
    (visual_end - visual_start).max(1.0)
}

fn follow_window_start(
    total_rows: u32,
    visible_rows: u32,
    viewport_start: f32,
    viewport_end: f32,
    previous_start: u32,
) -> u32 {
    let total_rows = total_rows.max(1);
    let visible_rows = visible_rows.max(1);
    if total_rows <= visible_rows {
        return 0;
    }
    let max_start = total_rows - visible_rows;
    let margin = ((visible_rows as f32) * MINIMAP_FOLLOW_MARGIN_FRACTION)
        .round()
        .max(4.0) as u32;
    let margin = margin.min(visible_rows.saturating_sub(1) / 2);
    let mut start = previous_start.min(max_start);
    let viewport_start = viewport_start.max(0.0).floor() as u32;
    let viewport_end = viewport_end.max(viewport_start as f32).ceil() as u32;

    if viewport_start < start.saturating_add(margin) {
        let desired = viewport_start.saturating_sub(margin);
        start = desired / MINIMAP_TEXTURE_WINDOW_STEP_ROWS * MINIMAP_TEXTURE_WINDOW_STEP_ROWS;
    } else if viewport_end > start.saturating_add(visible_rows).saturating_sub(margin) {
        let desired = viewport_end
            .saturating_add(margin)
            .saturating_sub(visible_rows);
        start = desired.saturating_add(MINIMAP_TEXTURE_WINDOW_STEP_ROWS - 1)
            / MINIMAP_TEXTURE_WINDOW_STEP_ROWS
            * MINIMAP_TEXTURE_WINDOW_STEP_ROWS;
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
    use super::{follow_window_start, palette, stable_viewport_visual_span};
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
        assert_eq!(follow_window_start(80, 400, 60.0, 80.0, 30), 0);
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
    fn long_minimap_uses_sticky_following_instead_of_whole_document_compression() {
        let visible = 100;
        assert_eq!(follow_window_start(1000, visible, 10.0, 30.0, 0), 0);
        assert_eq!(follow_window_start(1000, visible, 60.0, 75.0, 0), 0);
        let shifted = follow_window_start(1000, visible, 82.0, 96.0, 0);
        assert!(shifted > 0);
        assert!(shifted < 82);
        assert_eq!(shifted % super::MINIMAP_TEXTURE_WINDOW_STEP_ROWS, 0);
        let next = follow_window_start(1000, visible, 83.0, 97.0, shifted);
        assert_eq!(
            next, shifted,
            "small scrolls must reuse the same raster window"
        );
    }

    #[test]
    fn minimap_texture_window_moves_in_bounded_quanta() {
        let visible = 120;
        let first = follow_window_start(2000, visible, 100.0, 118.0, 0);
        let second = follow_window_start(2000, visible, 101.0, 119.0, first);
        assert_eq!(first, second);
        assert_eq!(first % super::MINIMAP_TEXTURE_WINDOW_STEP_ROWS, 0);
    }
}
