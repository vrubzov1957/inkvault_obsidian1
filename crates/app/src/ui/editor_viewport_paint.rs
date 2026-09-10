//! Viewport-level paint batching for immutable editor rows.
//!
//! Virtual list items still own row geometry and hit-test capture, but retained single-line and
//! wrapped text plus line numbers are painted by one sibling canvas. This
//! follows GPUI's two-phase element contract: item canvases record absolute bounds during prepaint
//! and the viewport canvas replays already-shaped layouts during paint. Dynamic/interactive rows
//! and unsupported rich presentation remain on the existing high-level element path.

use crate::render_telemetry::{self, Counter, Stage};
use gpui::{
    Bounds, ContentMask, IntoElement, Pixels, Point, ShapedLine, TextAlign, WrappedLine, canvas,
    prelude::*, px,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone)]
enum Alignment {
    Left,
    Right { padding: Pixels },
}

#[derive(Clone)]
enum PreparedRow {
    Shaped {
        line: Arc<ShapedLine>,
        bounds: Bounds<Pixels>,
        line_height: Pixels,
        alignment: Alignment,
    },
    Wrapped {
        lines: Arc<[WrappedLine]>,
        bounds: Bounds<Pixels>,
        line_height: Pixels,
    },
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
            scene.record(PreparedRow::Shaped {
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

/// A fixed-height placeholder for retained wrapped text. GPUI's expensive wrap/layout result is
/// prepared only on a bounded cache miss; ordinary scroll frames merely capture current geometry
/// and replay the retained wrapped lines from the viewport canvas.
pub fn wrapped_placeholder(
    lines: Arc<[WrappedLine]>,
    line_height: Pixels,
    height: Pixels,
    scene: ViewportScene,
) -> (impl IntoElement, Rc<RefCell<Option<Bounds<Pixels>>>>) {
    let captured_bounds = Rc::new(RefCell::new(None));
    let prepaint_bounds = captured_bounds.clone();
    let prepared_lines = lines.clone();
    let element = canvas(
        move |bounds, _, _| {
            let _telemetry_scope = render_telemetry::scope(Stage::EditorStaticPrepaint);
            *prepaint_bounds.borrow_mut() = Some(bounds);
            scene.record(PreparedRow::Wrapped {
                lines: prepared_lines.clone(),
                bounds,
                line_height,
            });
        },
        |_, _, _, _| {},
    )
    .w_full()
    .h(height);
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
            scene.record(PreparedRow::Shaped {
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
            let paint_ops = rows.iter().fold(0u64, |ops, row| {
                let row_ops = match row {
                    PreparedRow::Shaped { .. } => 2,
                    PreparedRow::Wrapped { lines, .. } => u64::try_from(lines.len())
                        .unwrap_or(u64::MAX)
                        .saturating_mul(2),
                };
                ops.saturating_add(row_ops)
            });
            render_telemetry::add(Counter::EditorViewportRowsPainted, row_count);
            render_telemetry::add(Counter::EditorViewportPaintOps, paint_ops);
            render_telemetry::add(Counter::KnownPaintOps, paint_ops);
            let clip_bounds = window.content_mask().bounds.intersect(&overlay_bounds);
            window.with_content_mask(
                Some(ContentMask {
                    bounds: clip_bounds,
                }),
                |window| {
                    for row in rows.iter() {
                        match row {
                            PreparedRow::Shaped {
                                line,
                                bounds,
                                line_height,
                                alignment,
                            } => {
                                let origin = match alignment {
                                    Alignment::Left => bounds.origin,
                                    Alignment::Right { padding } => Point::new(
                                        px((f32::from(bounds.right())
                                            - f32::from(*padding)
                                            - f32::from(line.width))
                                        .max(f32::from(bounds.left()))),
                                        bounds.origin.y,
                                    ),
                                };
                                let _ = line.paint_background(origin, *line_height, window, cx);
                                let _ = line.paint(origin, *line_height, window, cx);
                            }
                            PreparedRow::Wrapped {
                                lines,
                                bounds,
                                line_height,
                            } => {
                                let mut origin = bounds.origin;
                                for line in lines.iter() {
                                    let _ = line.paint_background(
                                        origin,
                                        *line_height,
                                        TextAlign::Left,
                                        Some(*bounds),
                                        window,
                                        cx,
                                    );
                                    let _ = line.paint(
                                        origin,
                                        *line_height,
                                        TextAlign::Left,
                                        Some(*bounds),
                                        window,
                                        cx,
                                    );
                                    origin.y += line.size(*line_height).height;
                                }
                            }
                        }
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
