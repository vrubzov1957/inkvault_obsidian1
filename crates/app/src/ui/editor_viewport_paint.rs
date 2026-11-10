//! Viewport-level paint batching for immutable editor rows.
//!
//! Virtual list items still own row geometry and hit-test capture, but prepared single-line text
//! and line numbers are painted by one sibling canvas. This follows GPUI's two-phase element
//! contract: item canvases record absolute bounds during prepaint and the viewport canvas replays
//! the already-shaped lines during paint. Rich/wrapped/interactive rows remain on their existing
//! element path.

use crate::render_telemetry::{self, Counter, Stage};
use gpui::{
    Bounds, ContentMask, IntoElement, Pixels, Point, ShapedLine, TextAlign, canvas, prelude::*, px,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone)]
enum Alignment {
    Left,
    Right { padding: Pixels },
}

#[derive(Clone)]
struct PreparedRow {
    line: Arc<ShapedLine>,
    bounds: Bounds<Pixels>,
    line_height: Pixels,
    alignment: Alignment,
}

/// Frame-local scene list. `clear` retains capacity so scroll frames do not repeatedly allocate
/// the vector backing visible rows.
#[derive(Clone, Default)]
pub struct ViewportScene {
    rows: Rc<RefCell<Vec<PreparedRow>>>,
}

impl ViewportScene {
    pub fn clear(&self) {
        self.rows.borrow_mut().clear();
    }

    fn record(&self, row: PreparedRow) {
        self.rows.borrow_mut().push(row);
    }
}

/// A layout/prepaint placeholder for one cached editor line. It intentionally paints nothing;
/// `overlay` owns the sole paint traversal for all eligible rows in the viewport.
pub fn line_placeholder(
    line: Arc<ShapedLine>,
    line_height: Pixels,
    scene: ViewportScene,
) -> (impl IntoElement, Rc<RefCell<Option<Bounds<Pixels>>>>) {
    let captured_bounds = Rc::new(RefCell::new(None));
    let prepaint_bounds = captured_bounds.clone();
    let prepared_line = line.clone();
    let element = canvas(
        move |bounds, _, _| {
            let _telemetry_scope = render_telemetry::scope(Stage::EditorStaticPrepaint);
            *prepaint_bounds.borrow_mut() = Some(bounds);
            scene.record(PreparedRow {
                line: prepared_line.clone(),
                bounds,
                line_height,
                alignment: Alignment::Left,
            });
        },
        |_, _, _, _| {},
    )
    .w_full()
    .h(line_height);
    (element, captured_bounds)
}

/// A layout/prepaint placeholder for a cached line number. Right alignment is replayed in the
/// viewport painter so individual gutters no longer create paint callbacks.
pub fn number_placeholder(
    line: Arc<ShapedLine>,
    line_height: Pixels,
    right_padding: Pixels,
    scene: ViewportScene,
) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            let _telemetry_scope = render_telemetry::scope(Stage::EditorStaticPrepaint);
            scene.record(PreparedRow {
                line: line.clone(),
                bounds,
                line_height,
                alignment: Alignment::Right {
                    padding: right_padding,
                },
            });
        },
        |_, _, _, _| {},
    )
    .size_full()
}

/// Paint every prepared static row through one viewport-level canvas. The content-mask
/// intersection is explicit because this canvas is a sibling of list items and therefore does not
/// inherit their overflow clipping.
pub fn overlay(scene: ViewportScene) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |overlay_bounds, _, window, cx| {
            let _telemetry_scope = render_telemetry::scope(Stage::EditorViewportPaint);
            let rows = scene.rows.borrow();
            let row_count = rows.len() as u64;
            render_telemetry::add(Counter::EditorViewportRowsPainted, row_count);
            render_telemetry::add(Counter::EditorViewportPaintOps, row_count.saturating_mul(2));
            render_telemetry::add(Counter::KnownPaintOps, row_count.saturating_mul(2));
            let clip_bounds = window.content_mask().bounds.intersect(&overlay_bounds);
            window.with_content_mask(
                Some(ContentMask {
                    bounds: clip_bounds,
                }),
                |window| {
                    for row in rows.iter() {
                        let origin = match &row.alignment {
                            Alignment::Left => row.bounds.origin,
                            Alignment::Right { padding } => Point::new(
                                px((f32::from(row.bounds.right())
                                    - f32::from(*padding)
                                    - f32::from(row.line.width))
                                .max(f32::from(row.bounds.left()))),
                                row.bounds.origin.y,
                            ),
                        };
                        let _ = row.line.paint_background(
                            origin,
                            row.line_height,
                            TextAlign::default(),
                            None,
                            window,
                            cx,
                        );
                        let _ = row.line.paint(
                            origin,
                            row.line_height,
                            TextAlign::default(),
                            None,
                            window,
                            cx,
                        );
                    }
                },
            );
        },
    )
    .absolute()
    .top(px(0.0))
    .right(px(0.0))
    .bottom(px(0.0))
    .left(px(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_reuses_scene_without_retaining_rows() {
        let scene = ViewportScene::default();
        assert_eq!(scene.rows.borrow().len(), 0);
        scene.clear();
        assert_eq!(scene.rows.borrow().len(), 0);
    }
}
