use crate::{
    minimap::{MinimapSegmentKind, MinimapSnapshot},
    ui::shell::{ACCENT, BG_SELECTED, CODE, LINK, TEXT_MUTED},
};
use gpui::{Rgba, canvas, fill, prelude::*, px, size};
use std::sync::Arc;

/// Paint the minimap as bounded geometry. No text shaping or document measurement happens here;
/// the source-derived snapshot was prepared by the background minimap worker.
pub fn render(
    snapshot: Arc<MinimapSnapshot>,
    viewport_start: f32,
    viewport_end: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width).max(1.0);
            let height = f32::from(bounds.size.height).max(1.0);
            let total_lines = snapshot.source_line_count.max(1) as f32;
            let columns = f32::from(snapshot.max_columns.max(1));
            let mut last_y = -1_i32;

            for row in snapshot.sampled_rows.iter() {
                let line_mid = (row.source_line_start as f32 + row.source_line_end as f32) * 0.5;
                let y = ((line_mid / total_lines) * height).floor() as i32;
                if y == last_y {
                    continue;
                }
                last_y = y;
                let y = y.clamp(0, (height - 1.0).max(0.0) as i32) as f32;
                for segment in row.segments.iter() {
                    let x0 = (f32::from(segment.start_column) / columns) * width;
                    let x1 = (f32::from(segment.end_column) / columns) * width;
                    let segment_width = (x1 - x0).max(1.0).min(width - x0.max(0.0));
                    if segment_width <= 0.0 {
                        continue;
                    }
                    window.paint_quad(fill(
                        gpui::Bounds::new(
                            gpui::Point::new(bounds.origin.x + px(x0), bounds.origin.y + px(y)),
                            size(px(segment_width), px(1.0)),
                        ),
                        segment_color(segment.kind),
                    ));
                }
            }

            let start = viewport_start.clamp(0.0, 1.0);
            let end = viewport_end.clamp(start, 1.0);
            let top = (start * height).clamp(0.0, height);
            let mut viewport_height = ((end - start) * height).max(18.0);
            if top + viewport_height > height {
                viewport_height = (height - top).max(1.0);
            }
            window.paint_quad(
                fill(
                    gpui::Bounds::new(
                        gpui::Point::new(bounds.origin.x, bounds.origin.y + px(top)),
                        size(bounds.size.width, px(viewport_height)),
                    ),
                    gpui::rgba(0x49515d66),
                )
                .corner_radii(px(3.0)),
            );
        },
    )
    .size_full()
}

fn segment_color(kind: MinimapSegmentKind) -> Rgba {
    match kind {
        MinimapSegmentKind::Text => TEXT_MUTED,
        MinimapSegmentKind::Heading => ACCENT,
        MinimapSegmentKind::List => LINK,
        MinimapSegmentKind::Code => CODE,
        MinimapSegmentKind::Accent => BG_SELECTED,
    }
}
