use crate::{
    minimap::{MinimapSegmentKind, MinimapSnapshot, model::MinimapRow},
    ui::shell::{ACCENT, BG_SELECTED, CODE, LINK, TEXT_MUTED},
};
use gpui::{Rgba, Window, canvas, fill, prelude::*, px, size};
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

            // Multiple sampled source rows can collapse into the same physical minimap pixel.
            // Iteration 8 kept the first row, so an empty/weak row could hide a heading or a much
            // denser line. Resolve collisions by keeping the row with the strongest visual signal.
            let mut pending: Option<(&MinimapRow, i32, u32)> = None;
            for row in snapshot.sampled_rows.iter() {
                let line_mid = (row.source_line_start as f32 + row.source_line_end as f32) * 0.5;
                let y = ((line_mid / total_lines) * height).floor() as i32;
                let score = row_visual_score(row);
                match pending {
                    Some((pending_row, pending_y, pending_score)) if pending_y == y => {
                        if score > pending_score {
                            pending = Some((row, y, score));
                        } else {
                            pending = Some((pending_row, pending_y, pending_score));
                        }
                    }
                    Some((pending_row, pending_y, _)) => {
                        paint_row(
                            window,
                            bounds,
                            width,
                            height,
                            columns,
                            pending_row,
                            pending_y,
                        );
                        pending = Some((row, y, score));
                    }
                    None => pending = Some((row, y, score)),
                }
            }
            if let Some((row, y, _)) = pending {
                paint_row(window, bounds, width, height, columns, row, y);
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

fn paint_row(
    window: &mut Window,
    bounds: gpui::Bounds<gpui::Pixels>,
    width: f32,
    height: f32,
    columns: f32,
    row: &MinimapRow,
    y: i32,
) {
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

fn row_visual_score(row: &MinimapRow) -> u32 {
    row.segments.iter().fold(0_u32, |score, segment| {
        let width = u32::from(segment.end_column.saturating_sub(segment.start_column));
        score
            .saturating_add(width)
            .saturating_add(kind_priority(segment.kind) * 16)
            .saturating_add(4)
    })
}

fn kind_priority(kind: MinimapSegmentKind) -> u32 {
    match kind {
        MinimapSegmentKind::Text => 1,
        MinimapSegmentKind::Accent => 2,
        MinimapSegmentKind::List => 3,
        MinimapSegmentKind::Heading | MinimapSegmentKind::Code => 4,
    }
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
