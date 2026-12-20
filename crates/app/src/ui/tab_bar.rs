use crate::models::vault_model::TabId;
use gpui::prelude::*;
use gpui::{Bounds, Pixels, Point, canvas, px};
use inkvault_core::{document::Document, save::SaveState};
use std::{cell::RefCell, rc::Rc};

#[must_use]
pub fn tab_label(document: &Document) -> String {
    // Match Obsidian's note chrome: Markdown tabs show the note stem, not the storage extension.
    let name = document
        .relative_path
        .0
        .file_stem()
        .unwrap_or_else(|| document.relative_path.file_name());
    let mark = match document.disk.save_state {
        SaveState::Dirty { .. } | SaveState::Saving { .. } => " •",
        SaveState::Conflict { .. } | SaveState::Error { .. } => " !",
        _ => "",
    };
    format!("{name}{mark}")
}

/// Where one tab row was painted, in window coordinates.
///
/// The reorder gesture needs the rows' real boxes because the strip's tabs are flex-sized: their x
/// ranges exist only after layout, and the vertical list scrolls. Both surfaces therefore record
/// their rows during prepaint — the same capture the editor's pointer rows use — and the drop is
/// decided from the pointer against that record. A hover flag cannot do this job: `on_hover` is not
/// delivered while a button is held, which is exactly when a drag needs it (iteration 98, item 4).
#[derive(Clone, Copy, Debug)]
pub struct TabRowBounds {
    pub tab_id: TabId,
    /// The tab's own index in the vault's list.
    ///
    /// Carried rather than inferred from the row order: the vertical list is **filtered**, so the
    /// rows it paints are a subset and their positions say nothing about where a tab belongs in the
    /// model. A reorder computed from a filtered row order would drop the tab at the wrong index the
    /// moment the reader types in the pane's filter.
    pub index: usize,
    pub bounds: Bounds<Pixels>,
}

/// The one row that draws the insertion line for a gap, and which side of it the line sits on.
///
/// A **marker**, not a gap: the gap is a single number in `0..=N` and this is the single place it is
/// painted. Keeping the two apart is what removed the double line — see [`tab_gap_marker`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabMarker {
    pub tab_id: TabId,
    pub after: bool,
}

/// A zero-size overlay that records the row's painted box for the drag gesture.
///
/// Absolute, so it takes no room in the row, and it paints nothing, so it covers nothing. It is the
/// same capture the editor's pointer rows use, for the same reason: the geometry a gesture needs
/// exists only after layout, and the strip's tabs are flex-sized while the vertical list scrolls.
pub fn tab_row_bounds_capture(
    slot: Rc<RefCell<Vec<TabRowBounds>>>,
    tab_id: TabId,
    index: usize,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, _, _| {
            slot.borrow_mut().push(TabRowBounds {
                tab_id,
                index,
                bounds,
            });
        },
    )
    .absolute()
    .top(px(0.0))
    .right(px(0.0))
    .bottom(px(0.0))
    .left(px(0.0))
}

/// Records a horizontal tab's laid-out width for label ellipsis (iteration 123 follow-up).
///
/// The label budget needs the tab's real box, and tabs are flex-sized: the box exists only after
/// layout. The capture stores the width for the next render; when the width changed (first paint,
/// a resize, a tab opened or closed) it asks for one follow-up frame so the ellipsis settles
/// without waiting for an unrelated event. In steady state the compare finds equal widths and
/// does nothing.
pub fn tab_width_measure_capture(
    slot: Rc<RefCell<Vec<(TabId, f32)>>>,
    tab_id: TabId,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, _, cx| {
            let width = f32::from(bounds.size.width);
            let mut widths = slot.borrow_mut();
            if let Some((_, saved)) = widths.iter_mut().find(|(id, _)| *id == tab_id) {
                if (*saved - width).abs() > 0.25 {
                    *saved = width;
                    cx.refresh_windows();
                }
            } else {
                widths.push((tab_id, width));
                cx.refresh_windows();
            }
        },
    )
    .absolute()
    .top(px(0.0))
    .right(px(0.0))
    .bottom(px(0.0))
    .left(px(0.0))
}

/// How far `point` is from one row along the list's own axis. Zero inside the row, which is the
/// ordinary case; the distance is what picks a row when the pointer is in the padding past the last
/// one.
fn axis_distance(row: &TabRowBounds, point: Point<Pixels>, vertical: bool) -> f32 {
    if vertical {
        let y = f32::from(point.y);
        let top = f32::from(row.bounds.top());
        let bottom = f32::from(row.bounds.bottom());
        if y < top {
            top - y
        } else if y > bottom {
            y - bottom
        } else {
            0.0
        }
    } else {
        let x = f32::from(point.x);
        let left = f32::from(row.bounds.left());
        let right = f32::from(row.bounds.right());
        if x < left {
            left - x
        } else if x > right {
            x - right
        } else {
            0.0
        }
    }
}

/// The gap `point` names among `rows`, as an insertion index in `0..=N`.
///
/// **One number, not a (tab, side) pair.** N tabs have N+1 gaps and a pair has 2N ways to name them,
/// so every interior gap had two names — `after A` and `before B` — which are the same position in
/// the model but two different pixels on screen. That is the "double line, shifted a pixel or two"
/// the reader saw: the drag alternated between the two names as the pointer crossed the boundary.
///
/// The nearest row wins and the point's own half of it decides which side of that row's *index* the
/// gap falls on, so the gap past the last tab is `N` and the gap before the first is `0`.
pub fn tab_gap_for_point(
    rows: &[TabRowBounds],
    point: Point<Pixels>,
    vertical: bool,
) -> Option<usize> {
    let row = rows.iter().min_by(|left, right| {
        axis_distance(left, point, vertical).total_cmp(&axis_distance(right, point, vertical))
    })?;
    let centre = row.bounds.center();
    let along = if vertical { point.y } else { point.x };
    let middle = if vertical { centre.y } else { centre.x };
    Some(if along > middle {
        row.index + 1
    } else {
        row.index
    })
}

/// Where the line for `gap` is painted: **one** row, on one side.
///
/// The canonical position is the leading edge of the row whose own index is the gap; the gap after the
/// last row is the trailing edge of the last row. Nothing else may draw it — a second rule ("the row
/// before the gap draws it on its trailing edge") would draw every interior gap twice, one or two
/// pixels apart, which is exactly the defect this replaced.
///
/// A filtered list is handled by the same rule: if no visible row has the gap's index, the last
/// visible row *before* it carries the line, so the promise stays visible even when the row it refers
/// to is hidden.
#[must_use]
pub fn tab_gap_marker(rows: &[TabRowBounds], gap: usize) -> Option<TabMarker> {
    if let Some(row) = rows.iter().find(|row| row.index == gap) {
        return Some(TabMarker {
            tab_id: row.tab_id,
            after: false,
        });
    }
    if let Some(row) = rows
        .iter()
        .filter(|row| row.index < gap)
        .max_by_key(|row| row.index)
    {
        return Some(TabMarker {
            tab_id: row.tab_id,
            after: true,
        });
    }
    rows.iter()
        .min_by_key(|row| row.index)
        .map(|row| TabMarker {
            tab_id: row.tab_id,
            after: false,
        })
}

/// The index `move_tab` has to be given for a tab dragged from `from` to `gap`.
///
/// `move_tab` removes the tab and *then* inserts it, so a source before the gap has to aim one slot
/// lower — otherwise dropping a tab on the gap after its own neighbour would land it one place short
/// and the line would have promised a position the tab does not reach.
#[must_use]
pub fn tab_drop_target_index(from: usize, gap: usize) -> usize {
    if from < gap { gap - 1 } else { gap }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(tab: u64, top: f32, bottom: f32, left: f32, right: f32) -> TabRowBounds {
        TabRowBounds {
            tab_id: TabId(tab),
            index: (tab - 1) as usize,
            bounds: Bounds {
                origin: Point {
                    x: px(left),
                    y: px(top),
                },
                size: gpui::size(px(right - left), px(bottom - top)),
            },
        }
    }

    /// Three rows of a vertical list, 40 px each, plus the padding below the last one.
    fn column() -> Vec<TabRowBounds> {
        vec![
            row(1, 0.0, 40.0, 0.0, 200.0),
            row(2, 40.0, 80.0, 0.0, 200.0),
            row(3, 80.0, 120.0, 0.0, 200.0),
        ]
    }

    fn at(x: f32, y: f32) -> Point<Pixels> {
        Point { x: px(x), y: px(y) }
    }

    /// Every one of the N+1 gaps is reachable, including the one after the last row and the one
    /// before the first (iteration 98, item 4).
    #[test]
    fn every_gap_of_a_column_is_reachable_including_both_ends() {
        let rows = column();
        let gap = |y: f32| tab_gap_for_point(&rows, at(100.0, y), true);
        assert_eq!(
            gap(10.0),
            Some(0),
            "the upper half of the first row is gap 0"
        );
        assert_eq!(
            gap(30.0),
            Some(1),
            "the lower half of the first row is gap 1"
        );
        assert_eq!(
            gap(60.0),
            Some(1),
            "the upper half of row 2 is the same gap 1"
        );
        assert_eq!(gap(90.0), Some(2), "the upper half of row 3 is gap 2");
        // The reader's report: the end of the list. Past the last row there is nothing to hover, and
        // a rule that only named "before the hovered tab" could not express this gap at all.
        assert_eq!(
            gap(140.0),
            Some(3),
            "the padding below the last row is gap 3"
        );
        assert_eq!(
            gap(400.0),
            Some(3),
            "a pointer far below the list is still gap 3"
        );
    }

    /// The strip decides by x, the list by y — one function, one axis flag.
    #[test]
    fn a_strip_decides_by_the_pointer_x() {
        let rows = vec![
            row(1, 0.0, 28.0, 0.0, 100.0),
            row(2, 0.0, 28.0, 100.0, 200.0),
        ];
        assert_eq!(tab_gap_for_point(&rows, at(10.0, 14.0), false), Some(0));
        assert_eq!(tab_gap_for_point(&rows, at(90.0, 14.0), false), Some(1));
        assert_eq!(tab_gap_for_point(&rows, at(110.0, 14.0), false), Some(1));
        assert_eq!(
            tab_gap_for_point(&rows, at(260.0, 14.0), false),
            Some(2),
            "past the last tab is the gap after it"
        );
    }

    /// **The double line.** An interior gap has exactly one place on screen: the leading edge of the
    /// row it precedes. Naming it "after the row before" as well would paint it twice, one or two
    /// pixels apart — which is what the reader saw while dragging right (iteration 98, item 4).
    #[test]
    fn every_gap_is_painted_once_and_only_by_the_row_it_precedes() {
        let rows = column();
        let marker = |gap: usize| tab_gap_marker(&rows, gap);
        assert_eq!(
            marker(0),
            Some(TabMarker {
                tab_id: TabId(1),
                after: false
            }),
            "gap 0 is the leading edge of the first row"
        );
        assert_eq!(
            marker(1),
            Some(TabMarker {
                tab_id: TabId(2),
                after: false
            }),
            "gap 1 is the leading edge of row 2 — not the trailing edge of row 1"
        );
        assert_eq!(
            marker(2),
            Some(TabMarker {
                tab_id: TabId(3),
                after: false
            })
        );
        assert_eq!(
            marker(3),
            Some(TabMarker {
                tab_id: TabId(3),
                after: true
            }),
            "the last gap is the trailing edge of the last row"
        );
        // One row carries it, and only one: the marker names a single row for every gap.
        let mut seen = Vec::new();
        for gap in 0..=3 {
            let one = marker(gap).expect("every gap has a marker");
            assert!(
                !seen.contains(&(one.tab_id, one.after)),
                "two gaps share one drawing position"
            );
            seen.push((one.tab_id, one.after));
        }
    }

    /// A **filtered** list paints a subset, so a row carries its own model index and a gap between
    /// hidden rows is still drawn by the last visible row before it (iteration 98, item 4).
    #[test]
    fn a_filtered_list_still_marks_and_drops_at_the_model_index() {
        // Tabs 1 and 3 of a five-tab list are painted.
        let rows = vec![
            row(1, 0.0, 40.0, 0.0, 200.0),
            row(3, 40.0, 80.0, 0.0, 200.0),
        ];
        assert_eq!(
            tab_gap_marker(&rows, 1),
            Some(TabMarker {
                tab_id: TabId(1),
                after: true
            }),
            "the gap after tab 1, because tab 2 is not on screen"
        );
        assert_eq!(
            tab_gap_marker(&rows, 3),
            Some(TabMarker {
                tab_id: TabId(3),
                after: true
            }),
            "no visible row carries index 3, so the last visible row before it draws the line on its trailing edge"
        );
        assert_eq!(
            tab_gap_marker(&rows, 0),
            Some(TabMarker {
                tab_id: TabId(1),
                after: false
            })
        );
        // Dragging tab 1 to the gap after tab 3 is model index 2 once the source is removed — not the
        // slice position.
        assert_eq!(tab_drop_target_index(0, 3), 2);
    }

    /// The arithmetic `move_tab` needs, checked against the list it will be applied to.
    #[test]
    fn the_drop_index_accounts_for_the_removal() {
        // Dragging the first tab down: "gap after row 2" is index 1 once the source is removed.
        assert_eq!(tab_drop_target_index(0, 2), 1);
        // "After the last row" is the end of the list.
        assert_eq!(tab_drop_target_index(0, 3), 2);
        // Dragging the last tab up: the index is already the destination.
        assert_eq!(tab_drop_target_index(2, 0), 0);
        assert_eq!(tab_drop_target_index(2, 1), 1);
        // A gap that is the tab's own place is not a move.
        assert_eq!(tab_drop_target_index(1, 1), 1);
        assert_eq!(tab_drop_target_index(1, 2), 1);
    }
}
