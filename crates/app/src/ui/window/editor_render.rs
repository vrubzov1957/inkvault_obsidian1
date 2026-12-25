//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_render::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;
use crate::i18n::tr;

/// Which side of the glyphs a decoration layer is painted on.
///
/// Two layers, not one, because the two kinds of decoration cannot share a paint order: a filled
/// background has to be painted **before** the text element (so the glyphs land on top of it), and a
/// line under the glyphs has to be painted **after** it (so the wave is not buried under the
/// descenders of the very word it flags). A renderer that put them in one list would either hide the
/// selection under the text or draw the wave through it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DecorationLayer {
    Behind,
    Front,
}

/// The decoration paint layer for one shaped layout, or `None` when there is nothing to draw.
///
/// The decorations are painted rather than expressed as `HighlightStyle` runs (iteration 86,
/// item 5), because a run boundary is not free: GPUI's macOS shaper inserts a zero-width non-joiner
/// between two consecutive same-font runs, and a ZWNJ changes the advance of the space before it. As
/// runs, a selection moved the glyphs by a pixel or two and a wave landing on a line's first word
/// moved the whole line; as paint, the run set is the same whether they are there or not.
///
/// `visible_offset` is the row-relative byte at which `layout` begins — the same rebasing rule
/// [`find_match_outline_overlay`] documents, and for the same reason: a row whose Markdown marker
/// hangs is shaped as **two** layouts, and a table cell is shaped as one layout per cell, so a range
/// is only drawable in the layout whose byte space contains it. Ranges are clamped rather than
/// trusted, so a range can never name bytes this layout does not hold.
///
/// The layout's length is read **inside** the paint closure, never here: `TextLayout::len` unwraps
/// the shaped inner and panics before prepaint, and this function is called while the row is being
/// built.
/// The same overlay for a layout whose glyphs were painted with `text_align`.
///
/// `range_row_rects` measures a run from the layout's `left`, which is where a left-aligned row
/// starts and **not** where a centred or right-aligned one does. A table cell is the one caller that
/// aligns, so its underline used to start under the empty margin at the cell's left edge while the
/// text sat in the middle (iteration 112, item 3). Passing the alignment here shifts each row's
/// rectangle by the same amount GPUI's own paint uses.
pub(super) fn decoration_paint_overlay_aligned(
    layout: EditorTextLayout,
    visible_offset: usize,
    paint: &[(Range<usize>, editor_block::DecorationKind)],
    layer: DecorationLayer,
    align: Option<TextAlign>,
) -> Option<AnyElement> {
    let ranges = paint
        .iter()
        .filter(|(_, kind)| {
            let is_background = kind.is_background();
            (layer == DecorationLayer::Behind) == is_background
        })
        .map(|(range, kind)| (range.clone(), *kind))
        .collect::<Vec<_>>();
    if ranges.is_empty() {
        return None;
    }
    Some(
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let span = visible_offset..visible_offset.saturating_add(layout.len());
                // The underline line is resolved once per row: it is a property of the layout's own
                // metrics, so every mark on the row sits on it.
                let underline_top = layout.underline_offset();
                for (range, kind) in &ranges {
                    let start = range.start.max(span.start);
                    let end = range.end.min(span.end);
                    if start >= end {
                        continue;
                    }
                    let rects = match align {
                        Some(align) => layout
                            .aligned_range_row_rects(start - span.start..end - span.start, align),
                        None => layout.range_row_rects(start - span.start..end - span.start),
                    };
                    for rect in rects {
                        if let Some(underline) = editor_block::decoration_underline(*kind) {
                            window.paint_underline(
                                Point::new(rect.left(), rect.top() + underline_top),
                                rect.size.width,
                                &underline,
                            );
                        } else {
                            window
                                .paint_quad(fill(rect, editor_block::decoration_background(*kind)));
                        }
                    }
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

/// The two decoration layers for one shaped layout, as `(behind, front)`.
///
/// Returned together rather than asked for twice so that a caller cannot add one and forget the
/// other: a row that paints its selection but not its wave is a row whose wave vanished in an edit
/// that looked local, and the pair is the only thing that makes the two halves of one feature.
/// The selection band a row paints when it has no glyphs to paint it over (iteration 93, item 8).
///
/// One space wide, at the row's own left edge: a selection that crosses an empty line should look
/// like the space that would be there if the line had one, and not like a full-width highlight — the
/// reader asked for the first, and the second would make an empty line weigh more than a line of
/// text. The height is the row's, so the band is exactly the height of the selection above and below
/// it. `EDITOR_SELECTION_BG` is the same role the text selection uses, so the two are one band.
pub(super) fn selection_band(width: Pixels, height: Pixels) -> gpui::Div {
    div()
        .absolute()
        .left(rems(0.0 / 16.0))
        .top(rems(0.0 / 16.0))
        .w(width.max(px(1.0)))
        .h(height)
        .bg(EDITOR_SELECTION_BG)
}

pub(super) fn decoration_layers(
    layout: &EditorTextLayout,
    visible_offset: usize,
    paint: &[(Range<usize>, editor_block::DecorationKind)],
) -> (Option<AnyElement>, Option<AnyElement>) {
    decoration_layers_aligned(layout, visible_offset, paint, None)
}

/// The two decoration layers for a layout painted with `text_align` (a table cell).
pub(super) fn decoration_layers_aligned(
    layout: &EditorTextLayout,
    visible_offset: usize,
    paint: &[(Range<usize>, editor_block::DecorationKind)],
    align: Option<TextAlign>,
) -> (Option<AnyElement>, Option<AnyElement>) {
    (
        decoration_paint_overlay_aligned(
            layout.clone(),
            visible_offset,
            paint,
            DecorationLayer::Behind,
            align,
        ),
        decoration_paint_overlay_aligned(
            layout.clone(),
            visible_offset,
            paint,
            DecorationLayer::Front,
            align,
        ),
    )
}

pub(super) fn editor_shaped_number_canvas(
    line: Arc<ShapedLine>,
    line_height: Pixels,
    right_padding: Pixels,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let origin = Point::new(
                px(
                    (f32::from(bounds.right()) - f32::from(right_padding) - f32::from(line.width))
                        .max(f32::from(bounds.left())),
                ),
                bounds.origin.y,
            );
            let _ =
                line.paint_background(origin, line_height, TextAlign::default(), None, window, cx);
            let _ = line.paint(origin, line_height, TextAlign::default(), None, window, cx);
        },
    )
    .size_full()
}

pub(super) fn editor_shaped_line_canvas(
    line: Arc<ShapedLine>,
    line_height: Pixels,
) -> (impl IntoElement, EditorTextLayout) {
    let bounds = Rc::new(RefCell::new(None));
    let prepaint_bounds = bounds.clone();
    let paint_line = line.clone();
    let layout = EditorTextLayout::Shaped(EditorShapedLineLayout {
        line,
        bounds,
        line_height,
    });
    let element = canvas(
        move |canvas_bounds, _, _| {
            *prepaint_bounds.borrow_mut() = Some(canvas_bounds);
        },
        move |canvas_bounds, _, window, cx| {
            let _ = paint_line.paint_background(
                canvas_bounds.origin,
                line_height,
                TextAlign::default(),
                None,
                window,
                cx,
            );
            let _ = paint_line.paint(
                canvas_bounds.origin,
                line_height,
                TextAlign::default(),
                None,
                window,
                cx,
            );
        },
    )
    .w_full()
    .h(line_height);
    (element, layout)
}

pub(super) fn render_editor_surface_scrollbar(
    workspace: &WorkspaceWindow,
    weak: WeakEntity<WorkspaceWindow>,
) -> gpui::Stateful<gpui::Div> {
    let Some((_origin_y, viewport_height, visible_fraction, progress)) =
        workspace.scrollbar_metrics(ScrollbarKind::Editor)
    else {
        return div().id("editor-scrollbar-thumb");
    };
    let Some((thumb_top, thumb_height)) = vertical_scrollbar_geometry(
        viewport_height,
        visible_fraction,
        progress,
        SCROLLBAR_MIN_THUMB * workspace.app.settings.ui_zoom,
    ) else {
        return div().id("editor-scrollbar-thumb");
    };
    let zoom = workspace.app.settings.ui_zoom;
    let inset = SCROLLBAR_INSET * zoom;
    let width = SCROLLBAR_WIDTH * zoom;
    let track_weak = weak.clone();
    let hover_weak = weak.clone();
    let track_bounds = workspace.editor_scrollbar_bounds.clone();
    let thumb_bounds = workspace.editor_scrollbar_thumb_bounds.clone();
    let hovered_slot = workspace.editor_scrollbar_hovered.clone();
    let dragging = workspace
        .scrollbar_drag
        .is_some_and(|drag| drag.kind == ScrollbarKind::Editor);
    let track_bounds_capture = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            *track_bounds.borrow_mut() = Some(bounds);
            // The thumb is painted here, at the exact y the progress yields, rather than as a
            // positioned box: GPUI snaps every laid-out box to a device pixel, so a box can only
            // step while `progress` — and the content it represents — moves continuously. A path is
            // scaled to device pixels instead of snapped, so painting it in the track's canvas is
            // what lets the thumb move in fractions. The box below is only the hitbox now.
            let capsule = scrollbar_capsule_bounds(bounds, thumb_top, thumb_height, inset, width);
            *thumb_bounds.borrow_mut() = Some(capsule);
            // A path has no hover style, so the paint itself answers "is the pointer on the thumb".
            // A drag keeps the highlight even if the pointer slips out, as pointer capture would.
            let hovered = dragging || capsule.contains(&window.mouse_position());
            *hovered_slot.borrow_mut() = hovered;
            let color = if hovered {
                Hsla::from(TEXT_MUTED)
            } else {
                Hsla::from(SCROLLBAR_THUMB)
            };
            if let Some(path) = scrollbar_capsule_path(capsule) {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top(rems(0.0 / 16.0))
    .right(rems(0.0 / 16.0))
    .bottom(rems(0.0 / 16.0))
    .left(rems(0.0 / 16.0));
    let thumb = div()
        .id("editor-scrollbar-thumb")
        .absolute()
        .top(px(thumb_top + inset))
        .right(px(inset))
        .w(px(width))
        .h(px((thumb_height - inset * 2.0).max(width)))
        // No background: the capsule is painted by the track's canvas above, and a quad here would
        // cover it with a device-pixel-snapped rectangle at a slightly different position.
        .on_hover(move |_, _, app| {
            // The colour is decided by the pointer's position at paint time; this listener only
            // asks for the frame in which that decision changes (enter, leave, or a layout move
            // under a stationary pointer).
            let _ = hover_weak.update(app, |_, cx| cx.notify());
        })
        // The arrow, not the inherited I-beam. The bar is painted *inside* the editor body, which
        // sets `CursorStyle::IBeam` on itself, and gpui resolves a hovered cursor by walking the
        // paint order from the deepest hitbox outwards — so a bar that names no cursor of its own
        // shows the text caret, which is a statement about editing text that the bar cannot honour.
        // `Arrow` is the default cursor, not a resize affordance, so this neither reintroduces the
        // up/down glyph the bar used to show nor turns the bar into a splitter.
        .cursor(CursorStyle::Arrow)
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
            app.stop_propagation();
            let pointer_y = f32::from(event.position.y);
            let _ = weak.update(app, |workspace, cx| {
                workspace.begin_scrollbar_drag(ScrollbarKind::Editor, pointer_y, cx);
            });
        });
    // The empty track is a target too: a press above or below the thumb jumps to the clicked position,
    // animated through the scrollbar progress and identical to a minimap click (ADR-0071 fifth-correction
    // note). The thumb is the track's child, so its own press wins (see `render_scrollbar`).
    div()
        .id("editor-scrollbar-track")
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .w(px(width + inset * 2.0))
        .cursor(CursorStyle::Arrow)
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
            app.stop_propagation();
            let pointer_y = f32::from(event.position.y);
            let _ = track_weak.update(app, |workspace, cx| {
                workspace.jump_scrollbar_from_pointer(ScrollbarKind::Editor, pointer_y, cx);
            });
        })
        .child(track_bounds_capture)
        .child(thumb)
}

/// The scrollbar of one inactive split pane (iteration 123 follow-up).
///
/// The same capsule, track and drag contract as [`render_editor_surface_scrollbar`], addressed to
/// the pane's own list and drag state instead of the active editor's: an inactive pane is the same
/// editor, so it must show where in its document the reader is and let them move it, without
/// becoming editable. The ids carry the pane id so several panes on screen never collide.
pub(super) fn render_split_pane_scrollbar(
    workspace: &WorkspaceWindow,
    weak: WeakEntity<WorkspaceWindow>,
    pane_id: PaneId,
) -> gpui::Stateful<gpui::Div> {
    let thumb_id = SharedString::from(format!("split-pane-scrollbar-thumb-{}", pane_id.0));
    let Some(handle) = workspace.split_pane_handles.get(&pane_id).cloned() else {
        return div().id(thumb_id);
    };
    // A pane that has nothing to scroll draws no bar; drop the last painted track bounds so the
    // pane overlay does not keep reserving a dead strip for presses the scrollbar no longer owns.
    let clear_bounds = || {
        *handle.scrollbar_bounds.borrow_mut() = None;
        *handle.scrollbar_thumb_bounds.borrow_mut() = None;
        *handle.scrollbar_hovered.borrow_mut() = false;
    };
    let Some((_origin_y, viewport_height, visible_fraction, progress)) =
        workspace.split_pane_scrollbar_metrics(pane_id)
    else {
        clear_bounds();
        return div().id(thumb_id);
    };
    let Some((thumb_top, thumb_height)) = vertical_scrollbar_geometry(
        viewport_height,
        visible_fraction,
        progress,
        SCROLLBAR_MIN_THUMB * workspace.app.settings.ui_zoom,
    ) else {
        clear_bounds();
        return div().id(thumb_id);
    };
    let zoom = workspace.app.settings.ui_zoom;
    let inset = SCROLLBAR_INSET * zoom;
    let width = SCROLLBAR_WIDTH * zoom;
    let track_weak = weak.clone();
    let hover_weak = weak.clone();
    let track_bounds = handle.scrollbar_bounds.clone();
    let thumb_bounds = handle.scrollbar_thumb_bounds.clone();
    let hovered_slot = handle.scrollbar_hovered.clone();
    let dragging = workspace
        .split_scrollbar_drag
        .is_some_and(|drag| drag.pane_id == pane_id);
    let track_bounds_capture = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            *track_bounds.borrow_mut() = Some(bounds);
            let capsule = scrollbar_capsule_bounds(bounds, thumb_top, thumb_height, inset, width);
            *thumb_bounds.borrow_mut() = Some(capsule);
            let hovered = dragging || capsule.contains(&window.mouse_position());
            *hovered_slot.borrow_mut() = hovered;
            let color = if hovered {
                Hsla::from(TEXT_MUTED)
            } else {
                Hsla::from(SCROLLBAR_THUMB)
            };
            if let Some(path) = scrollbar_capsule_path(capsule) {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top(rems(0.0 / 16.0))
    .right(rems(0.0 / 16.0))
    .bottom(rems(0.0 / 16.0))
    .left(rems(0.0 / 16.0));
    let thumb = div()
        .id(thumb_id)
        .absolute()
        .top(px(thumb_top + inset))
        .right(px(inset))
        .w(px(width))
        .h(px((thumb_height - inset * 2.0).max(width)))
        .on_hover(move |_, _, app| {
            let _ = hover_weak.update(app, |_, cx| cx.notify());
        })
        .cursor(CursorStyle::Arrow)
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
            app.stop_propagation();
            let pointer_y = f32::from(event.position.y);
            let _ = weak.update(app, |workspace, cx| {
                workspace.begin_split_pane_scrollbar_drag(pane_id, pointer_y, cx);
            });
        });
    div()
        .id(SharedString::from(format!(
            "split-pane-scrollbar-track-{}",
            pane_id.0
        )))
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .w(px(width + inset * 2.0))
        .cursor(CursorStyle::Arrow)
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
            app.stop_propagation();
            let pointer_y = f32::from(event.position.y);
            let _ = track_weak.update(app, |workspace, cx| {
                workspace.jump_split_pane_scrollbar(pane_id, pointer_y, cx);
            });
        })
        .child(track_bounds_capture)
        .child(thumb)
}

/// The capsule the editor scrollbar thumb is painted as, in window coordinates.
///
/// `track` is the painted track, `thumb_top` the un-inset travel from its top (the same value the
/// hitbox is positioned with), and `thumb_height` the full thumb height before the inset is taken
/// off both ends. Built here rather than read back from the laid-out box because the box edge is
/// device-pixel snapped and would round the very fraction the path exists to preserve.
pub(super) fn scrollbar_capsule_bounds(
    track: Bounds<Pixels>,
    thumb_top: f32,
    thumb_height: f32,
    inset: f32,
    width: f32,
) -> Bounds<Pixels> {
    let left = f32::from(track.left()) + inset;
    let top = f32::from(track.top()) + inset + thumb_top;
    let height = (thumb_height - inset * 2.0).max(width);
    Bounds::from_corners(
        point(px(left), px(top)),
        point(px(left + width), px(top + height)),
    )
}

/// The capsule as a filled path, so the thumb can be painted at a fractional y.
///
/// Every quad GPUI paints is snapped to a device pixel, which would round the thumb's position back
/// to the same 0.5 logical px steps the laid-out box had. Paths are scaled to device pixels instead
/// of snapped, so this is the one primitive that preserves the fraction. The four corners are
/// quarter circles of radius `width / 2` (the bar is 7 px wide at 1x, so it is a capsule at any
/// height), approximated with the standard cubic control of `0.5522848 * radius`.
pub(super) fn scrollbar_capsule_path(rect: Bounds<Pixels>) -> Option<gpui::Path> {
    let x0 = f32::from(rect.left());
    let y0 = f32::from(rect.top());
    let x1 = f32::from(rect.right());
    let y1 = f32::from(rect.bottom());
    let width = x1 - x0;
    let height = y1 - y0;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let radius = (width.min(height) * 0.5).max(0.0);
    let control = radius * 0.552_284_8;
    let mut builder = gpui::PathBuilder::fill();
    builder.move_to(point(px(x0 + radius), px(y0)));
    builder.line_to(point(px(x1 - radius), px(y0)));
    builder.cubic_bezier_to(
        point(px(x1), px(y0 + radius)),
        point(px(x1 - radius + control), px(y0)),
        point(px(x1), px(y0 + radius - control)),
    );
    builder.line_to(point(px(x1), px(y1 - radius)));
    builder.cubic_bezier_to(
        point(px(x1 - radius), px(y1)),
        point(px(x1), px(y1 - radius + control)),
        point(px(x1 - radius + control), px(y1)),
    );
    builder.line_to(point(px(x0 + radius), px(y1)));
    builder.cubic_bezier_to(
        point(px(x0), px(y1 - radius)),
        point(px(x0 + radius - control), px(y1)),
        point(px(x0), px(y1 - radius + control)),
    );
    builder.line_to(point(px(x0), px(y0 + radius)));
    builder.cubic_bezier_to(
        point(px(x0 + radius), px(y0)),
        point(px(x0), px(y0 + radius - control)),
        point(px(x0 + radius - control), px(y0)),
    );
    builder.close();
    builder.build().ok()
}

/// The virtual filename as a styled line.
///
/// `color` is the colour every unselected run carries (the selected run uses the same colour over
/// the selection ground). It is a parameter rather than the element's text colour alone because a
/// selection highlight with its own colour would otherwise paint the selected part of a *conflicting*
/// name in the ordinary text colour, and the reader asked for the whole word to be red (iteration 93,
/// item 2).
pub(super) fn inline_title_styled_text(
    value: String,
    selection: Option<Range<usize>>,
    color: Hsla,
) -> StyledText {
    let len = value.len();
    let mut highlights = Vec::new();
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    if let Some(selection) = selection.filter(|range| range.start < range.end && range.end <= len) {
        if selection.start > 0 {
            highlights.push((0..selection.start, bold));
        }
        highlights.push((
            selection.clone(),
            HighlightStyle {
                color: Some(color),
                background_color: Some(Hsla::from(ACCENT.with_alpha(0.30))),
                font_weight: Some(FontWeight::BOLD),
                ..Default::default()
            },
        ));
        if selection.end < len {
            highlights.push((selection.end..len, bold));
        }
    } else if len > 0 {
        highlights.push((0..len, bold));
    }
    StyledText::new(value).with_highlights(highlights)
}

pub(super) fn render_inline_title_block(
    workspace: &WorkspaceWindow,
    weak: gpui::WeakEntity<WorkspaceWindow>,
    window: &mut Window,
) -> gpui::Stateful<gpui::Div> {
    let Some(file_id) = workspace.vault.active_file() else {
        return div().id("editor-inline-title");
    };
    let Some(path) = workspace.vault.path_for_file(file_id) else {
        return div().id("editor-inline-title");
    };
    let external_entry = workspace
        .external_workspace
        .as_ref()
        .and_then(|session| session.entry_for_cache(&path));
    let filename = external_entry
        .map(|entry| entry.display_name.clone())
        .unwrap_or_else(|| {
            path.0
                .file_stem()
                .unwrap_or_else(|| path.file_name())
                .to_owned()
        });
    // A rename in flight draws the stem the user typed: the document path still points at the old
    // snapshot path until the operation's reconcile lands, and without this the title would snap
    // back to the old name for the frames in between.
    let filename = workspace
        .pending_rename_preview
        .as_ref()
        .filter(|preview| preview.file_id == file_id)
        .map_or(filename, |preview| preview.stem.clone());
    let zoom = workspace.app.settings.ui_zoom;
    let font_size = workspace.app.settings.font_size * INLINE_TITLE_FONT_SCALE * zoom;
    let mut title = div()
        .id("editor-inline-title")
        .relative()
        .w_full()
        .h(px(INLINE_TITLE_ROW_HEIGHT * zoom))
        .flex_none()
        .pb(px(INLINE_TITLE_BOTTOM_PADDING * zoom))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(font_size))
        .line_height(px(
            (INLINE_TITLE_ROW_HEIGHT - INLINE_TITLE_BOTTOM_PADDING) * zoom
        ))
        .text_color(TEXT)
        .font_family(workspace.app.settings.editor_font_family.clone());

    // Painted bounds of this row. The editing branch needs the real width to keep the caret inside
    // a clipped single-line field, and the row is resizable/zoom-scaled/minimap-dependent, so there
    // is no persisted number to read instead. Same seam as `minimap_interaction_bounds`.
    let title_bounds = workspace.inline_title_bounds.clone();
    let bounds_capture = canvas(
        |_, _, _| (),
        move |bounds, _, _, _| {
            *title_bounds.borrow_mut() = Some(bounds);
        },
    )
    .absolute()
    .top(rems(0.0 / 16.0))
    .right(rems(0.0 / 16.0))
    .bottom(rems(0.0 / 16.0))
    .left(rems(0.0 / 16.0));

    if workspace.editor_is_historical_preview() || external_entry.is_some() {
        return title
            .child(inline_title_styled_text(filename, None, Hsla::from(TEXT)))
            .child(bounds_capture);
    }

    if let Some(edit) = workspace
        .rename_edit
        .as_ref()
        .filter(|edit| edit.file_id == file_id && edit.surface == RenameSurface::Header)
    {
        let cursor = clamp_char_boundary(&edit.value, edit.cursor);
        // A name that already exists beside this note is red while it is typed (iteration 93, item 2),
        // exactly as the tree and the flat list paint it.
        let rename_color = if workspace.rename_target_conflicts() {
            Hsla::from(ERROR)
        } else {
            Hsla::from(TEXT)
        };
        let text = inline_title_styled_text(
            edit.value.clone(),
            rename_selection_range(edit),
            rename_color,
        );
        let layout = text.layout().clone();
        // The virtual filename is a clipped single-line field, so without a horizontal offset a long
        // name hides both its tail and the caret that is editing it. Reuse the file-tree rename
        // geometry verbatim (same shaped width, same 8 px right guard) against this row's painted
        // width, so both rename surfaces scroll identically.
        //
        // The line is shaped here rather than measured through `TextLayout`: `position_for_index`
        // and `bounds` only answer after the element has been prepainted, and the offset has to be
        // known while the element is being *built*. Shaping is also what the tree rename does, and
        // the run is bold because the virtual filename is bold in every state.
        let shape_font = font(workspace.app.settings.editor_font_family.clone()).bold();
        let shape_runs = [TextRun {
            len: edit.value.len(),
            font: shape_font,
            color: rename_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
        let shaped = window.text_system().shape_line(
            edit.value.clone().into(),
            px(font_size),
            &shape_runs,
            None,
        );
        let text_width = f32::from(shaped.width);
        let caret_x = f32::from(shaped.x_for_index(cursor));
        // Until the row has been measured (only the first frame of a rename that started before any
        // paint) the offset stays 0 and the box keeps its natural width, so the name still starts at
        // the left edge. Every later frame has the real width.
        let (rename_scroll, rename_inner_width) = workspace
            .inline_title_bounds
            .borrow()
            .as_ref()
            .map(|bounds| {
                let viewport_width = f32::from(bounds.size.width);
                (
                    rename_scroll_offset(caret_x, text_width, viewport_width),
                    text_width.max(viewport_width) + 2.0,
                )
            })
            .unwrap_or((0.0, text_width + 2.0));
        let caret_layout = layout.clone();
        let click_layout = layout.clone();
        let drag_layout = layout;
        let rename_weak = weak.clone();
        let drag_weak = weak.clone();
        let release_weak = weak.clone();
        let release_out_weak = weak.clone();
        let outside_weak = weak;
        let caret = workspace.caret_visible.then(|| {
            canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    if let Some(position) = caret_layout.position_for_index(cursor) {
                        window.paint_quad(fill(
                            Bounds::new(position, size(px(1.0), caret_layout.line_height())),
                            TEXT.rgba(),
                        ));
                    }
                },
            )
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
        });
        title = title
            .text_color(rename_color)
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    app.stop_propagation();
                    let cursor = rename_cursor_for_position(&click_layout, event.position);
                    let _ = rename_weak.update(app, |this, cx| {
                        // A rename that is already in flight still has to take the keyboard away from
                        // whatever else holds it — this click path never reaches `begin_rename_on`,
                        // so the release has to happen here too (iteration 97, item 4).
                        this.release_filter_fields();
                        if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                            edit.file_id == file_id && edit.surface == RenameSurface::Header
                        }) {
                            apply_rename_pointer_press(edit, cursor, event);
                            this.reset_caret_blink();
                        }
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    });
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let cursor = rename_cursor_for_position(&drag_layout, event.position);
                let _ = drag_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        edit.cursor = clamp_char_boundary(&edit.value, cursor);
                        this.reset_caret_blink();
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = release_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                let _ = release_out_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_down_out(move |_, _, app| {
                let _ = outside_weak.update(app, |this, cx| {
                    let _ = this.commit_rename();
                    cx.notify();
                });
            })
            .child(
                // The caret canvas is a child of this shifted box, so it travels with the text and
                // keeps painting at the same index. This mirrors the file-tree rename exactly.
                div()
                    .relative()
                    .left(px(-rename_scroll))
                    .w(px(rename_inner_width))
                    .flex_none()
                    .child(text)
                    .when_some(caret, |content, caret| content.child(caret)),
            );
    } else {
        let click_text = inline_title_styled_text(filename.clone(), None, Hsla::from(TEXT));
        let click_layout = click_text.layout().clone();
        let drag_layout = click_layout.clone();
        let click_weak = weak.clone();
        let drag_weak = weak.clone();
        let release_weak = weak.clone();
        let release_out_weak = weak;
        title = title
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    app.stop_propagation();
                    let cursor = rename_cursor_for_position(&click_layout, event.position);
                    let _ = click_weak.update(app, |this, cx| {
                        this.begin_rename_on(file_id, RenameSurface::Header);
                        if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                            edit.file_id == file_id && edit.surface == RenameSurface::Header
                        }) {
                            apply_rename_pointer_press(edit, cursor, event);
                        }
                        this.reset_caret_blink();
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    });
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let cursor = rename_cursor_for_position(&drag_layout, event.position);
                let _ = drag_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        edit.cursor = clamp_char_boundary(&edit.value, cursor);
                        this.reset_caret_blink();
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = release_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                let _ = release_out_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .child(click_text);
    }

    title.child(bounds_capture)
}

/// The virtual filename row for an inactive split pane: the same styled title the active editor
/// paints, for the pane's own file, with no rename field, caret or pointer handlers.
///
/// A pane is read-only while it is inactive, so a click on its title must not open a rename on the
/// active file's name (the active file is a different note). The pane overlay already owns clicks.
pub(super) fn render_split_inline_title_block(
    workspace: &WorkspaceWindow,
    file_id: FileId,
    pane_id: PaneId,
) -> gpui::Stateful<gpui::Div> {
    let Some(path) = workspace.vault.path_for_file(file_id) else {
        return div().id(SharedString::from(format!(
            "split-pane-inline-title-{}",
            pane_id.0
        )));
    };
    let external_entry = workspace
        .external_workspace
        .as_ref()
        .and_then(|session| session.entry_for_cache(&path));
    let filename = external_entry
        .map(|entry| entry.display_name.clone())
        .unwrap_or_else(|| {
            path.0
                .file_stem()
                .unwrap_or_else(|| path.file_name())
                .to_owned()
        });
    let filename = workspace
        .pending_rename_preview
        .as_ref()
        .filter(|preview| preview.file_id == file_id)
        .map_or(filename, |preview| preview.stem.clone());
    let zoom = workspace.app.settings.ui_zoom;
    let font_size = workspace.app.settings.font_size * INLINE_TITLE_FONT_SCALE * zoom;
    div()
        .id(SharedString::from(format!(
            "split-pane-inline-title-{}",
            pane_id.0
        )))
        .relative()
        .w_full()
        .h(px(INLINE_TITLE_ROW_HEIGHT * zoom))
        .flex_none()
        .pb(px(INLINE_TITLE_BOTTOM_PADDING * zoom))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(font_size))
        .line_height(px(
            (INLINE_TITLE_ROW_HEIGHT - INLINE_TITLE_BOTTOM_PADDING) * zoom
        ))
        .text_color(TEXT)
        .font_family(workspace.app.settings.editor_font_family.clone())
        .child(inline_title_styled_text(filename, None, Hsla::from(TEXT)))
}

/// The two widths a row needs, which are deliberately **not** one number.
///
/// `resolved` is `min(available, cap)` as measured from the previous frame's viewport, and it is
/// what the numeric layouts are computed from: table cell widths, the inline image's scale, the code
/// strip's minimum. Those are pixel arithmetic and need a value.
///
/// `cap` is the readable column's typographic limit (83 `ch`), and it is a **layout constraint**, not
/// a measurement: the block is `w_full()` capped by it, so taffy resolves `min(available, cap)`
/// inside the pass that is running. Using `resolved` for that cap is what made a widening lag —
/// after the sidebar hid, the row was clamped to the width of the frame *before* it, so the first
/// frame after the toggle wrapped at the old column and the correction arrived one frame later
/// (iteration 93, item 9; iteration 92 had already cut the wait from ~500 ms to ~40 ms).
#[derive(Clone, Copy, Debug)]
pub(super) struct EditorColumnWidths {
    pub(super) resolved: f32,
    /// `None` when the reader has not limited the editor's width: the column is then simply the
    /// container's width, which needs no constraint at all.
    pub(super) cap: Option<f32>,
}

/// What one image row must draw.
///
/// The projection answers "there is a picture here" with a [`VisualRun::Image`], and since ADR-0249
/// it answers that **whatever the caret is doing** — a picture never reveals its Markdown under the
/// caret. So there is exactly one state to carry: `PreparedBlock::image` comes from the run, and the
/// resolution, the cache key and the scaling below have one input. (Before ADR-0249 this struct also
/// covered the caret-revealed state, re-derived from the source line; that second answer is gone.)
///
/// [`VisualRun::Image`]: inkvault_core::display_map::VisualRun::Image
struct ImageSubject {
    /// The whole construct in the **document** (`![alt](target)`), so a pointer can resolve to the
    /// byte before or after the picture even while the run itself is atomic.
    source: Range<usize>,
    /// The target's bytes in the **document**, so `source.get(..)` resolves it.
    target: Range<usize>,
    label: String,
    content_key: Option<inkvault_core::display_map::EmbeddedImageContentKey>,
}

/// Which edge of an image row the caret occupies.
///
/// A picture row paints no text layout, so there is no glyph index to ask. The source construct has
/// exactly two useful edges for a writing caret: before `![` and after the closing `)`. An interior
/// source offset belongs to the payload and is drawn at the start, because a base64 column is not a
/// place the reader can meaningfully put a caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageCaretSide {
    Before,
    After,
}

fn image_caret_side(
    source: &Range<usize>,
    caret: Option<inkvault_core::SourceOffset>,
) -> Option<ImageCaretSide> {
    let caret = caret?;
    if caret.0 < source.start || caret.0 > source.end {
        return None;
    }
    Some(if caret.0 >= source.end {
        ImageCaretSide::After
    } else {
        ImageCaretSide::Before
    })
}

/// The source line as the image's `</>` strip should draw it.
///
/// A two-megabyte base64 payload is not a useful quotation: drawing it makes the strip itself the
/// slowest row on screen and gives the reader no readable bytes. The excerpt keeps both ends — the
/// Markdown delimiters and the closing parenthesis are what tell the reader this is an image — and
/// says exactly how much was omitted. It is deliberately a display-only rule; the editor's text
/// path never receives this string.
fn image_source_excerpt(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let head = max_bytes * 3 / 4;
    let tail = max_bytes.saturating_sub(head + 1);
    let head = text.floor_char_boundary(head);
    let tail = text.ceil_char_boundary(text.len().saturating_sub(tail));
    format!(
        "{}… [{} bytes omitted] …{}",
        &text[..head],
        tail.saturating_sub(head),
        &text[tail..]
    )
}

/// The caret a picture row paints, at one of the construct's two edges.
///
/// A picture row paints no text layout, so there is no glyph to hang a caret on and no glyph index
/// to ask. The two edges of the construct are the only positions a reader can aim at, and drawing
/// the caret there is what makes the end of a picture reachable: without it the row showed no caret
/// at all, so the reader could not tell whether a click past the picture had put the caret after it
/// — the iteration-109 report, item 2b.
///
/// One line tall and one pixel wide, like every text row's caret: the row is a picture, but the
/// caret is still a caret, and a full-height bar over a photograph would be a scrollbar.
fn image_caret_bar(side: ImageCaretSide, width: f32, line_height: f32) -> gpui::Div {
    let left = match side {
        ImageCaretSide::Before => 0.0,
        // Inside the picture's own box, so a picture that fills the column cannot push its caret
        // past the row's clip. The last pixel column of a photograph is not a place the reader is
        // reading.
        ImageCaretSide::After => (width - 1.0).max(0.0),
    };
    div()
        .absolute()
        .top(rems(0.0 / 16.0))
        .left(px(left))
        .w(px(1.0))
        .h(px(line_height.max(1.0)))
        .bg(TEXT)
}

/// The scrim behind an image row's control pill.
///
/// A fixed black rather than a themed surface: the pill sits on a photograph in every palette, so a
/// themed background would be light-on-light in a light theme and the glyphs would vanish. The
/// hover value is darker rather than lighter for the same reason — the pill has to stay legible
/// over an unknown picture, and "darker" is the only direction that is always legible.
const IMAGE_CONTROL_SCRIM: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.55,
};
const IMAGE_CONTROL_SCRIM_HOVER: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.82,
};
/// The glyph colour inside the pill, for the reason above: a themed `TEXT` is dark in a light theme
/// and would be invisible on the scrim.
const IMAGE_CONTROL_GLYPH: Rgba = Rgba {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.94,
};

/// The most source bytes an image's `</>` strip draws before summarising the payload.
///
/// Eight KiB is already far more than one code strip can show, and it keeps a two-megabyte image
/// under the same frame budget as a small one.
const IMAGE_SOURCE_STRIP_MAX_BYTES: usize = 8 * 1024;
/// The box a small picture is drawn in, so its control pill has room beside it (item 2).
const SMALL_IMAGE_CANVAS_WIDTH: f32 = 96.0;
/// The placeholder a picture that cannot be shown occupies, wide enough to read as one.
const IMAGE_BADGE_MIN_WIDTH: f32 = 220.0;

/// The raw source line of an image row, drawn above the picture (iteration 97, item 7b).
///
/// Deliberately **not** `font_px_for_mode`: that helper exists so a caret row never jumps when
/// Markdown structure changes its metrics, and this strip is not a caret row — it is a quotation of
/// the line, so it keeps the source metrics in both modes. The code font and the code colour are the
/// same distinction `TextStyleId::Code` makes everywhere else: this is syntax, not prose.
fn image_source_strip(
    text: &str,
    code_font_family: &str,
    font_scale: f32,
    indent: f32,
) -> gpui::Div {
    let text = image_source_excerpt(text, IMAGE_SOURCE_STRIP_MAX_BYTES);
    use inkvault_core::display_map::TextStyleId;
    div()
        .w_full()
        .pl(px(indent))
        .pb(rems(2.0 / 16.0))
        .font_family(code_font_family.to_owned())
        .text_size(px(editor_block::font_px(TextStyleId::Code) * font_scale))
        .line_height(px(
            editor_block::line_height_px(TextStyleId::Code) * font_scale
        ))
        .text_color(editor_block::color(TextStyleId::Code))
        .child(text.to_owned())
}

/// One − or + control of a code block's temporary zoom.
///
/// The zoom lives on the window and is keyed by `(document, block)`, so the button only reports
/// which block it belongs to and which way it moves. It is deliberately not persisted and not
/// shared: the two blocks of one note can be read at two sizes (iteration 112, item 14).
fn code_zoom_button(
    index: usize,
    label: &'static str,
    delta: f32,
    document_id: DocumentId,
    weak: gpui::WeakEntity<WorkspaceWindow>,
) -> impl IntoElement {
    let button_weak = weak;
    div()
        .id(SharedString::from(format!("code-zoom-{index}-{label}")))
        .h(rems(22.0 / 16.0))
        .w(rems(18.0 / 16.0))
        .rounded_sm()
        .flex()
        .items_center()
        .justify_center()
        .text_size(rems(11.0 / 16.0))
        .text_color(TEXT_MUTED)
        .cursor_pointer()
        .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
        .child(label)
        .on_click(move |_, _, app| {
            app.stop_propagation();
            let _ = button_weak.update(app, |this, cx| {
                this.adjust_code_block_zoom(document_id, index, delta, cx);
            });
        })
}

/// The height ceiling a picture in the editor is allowed, in pixels.
///
/// Expressed as a number of **text lines**, not a pixel constant (iteration 97, item 3b): the
/// ceiling has to follow the reader's zoom and typography. Both the image row and the formula row
/// ask this one function, so a second hand-written ceiling cannot appear beside it.
fn image_ceiling_px(reading_mode: bool, font_scale: f32) -> f32 {
    editor_block::line_height_px_for_mode(
        inkvault_core::display_map::TextStyleId::Body,
        reading_mode,
    ) * font_scale
        * IMAGE_MAX_HEIGHT_LINES
}

/// How many text lines a **display** formula may occupy in reading mode.
const FORMULA_READING_HEIGHT_LINES: f32 = 4.0;

/// The height a **block** formula's row may take, by mode.
///
/// The two modes want opposite things and the reader said so. Non-reading mode is a source view where
/// every row is one text line; a `$$…$$` row that grew because its raster was 40 px tall broke that
/// rhythm, so the ceiling there is **exactly one line** and the picture is shrunk to fit — a
/// two-storey `\frac` or a matrix gets smaller instead of pushing the paragraph apart.
///
/// Reading mode is the finished document, where a display formula is meant to be *displayed*: the
/// ceiling is a few lines of the reading size, bounded so that a pathological raster cannot take the
/// viewport, and never enlarged past its raster scale.
fn formula_band_px(reading_mode: bool, font_scale: f32) -> f32 {
    let line = editor_block::line_height_px_for_mode(
        inkvault_core::display_map::TextStyleId::Body,
        reading_mode,
    ) * font_scale;
    // Both modes give a display formula up to the same bounded height (iteration 125, item 9).
    // The old non-reading one-line band shrank fractions and matrices to a single text line even
    // though the row is the formula's own block; the row now grows to the picture's height, capped
    // at [`FORMULA_READING_HEIGHT_LINES`] so a pathological raster cannot take the viewport.
    line * FORMULA_READING_HEIGHT_LINES
}

/// The colour an inline formula's source is covered with: the editor's own ground.
///
/// The overlay paints a rectangle over the span *before* the picture, so the LaTeX underneath cannot
/// show through the raster's own padding. Painting that rectangle in the editor's background is what
/// makes it invisible; a literal would draw a visible box on every theme but the default one. The
/// editor body is `bg(BG_EDITOR)` in both modes, and a table cell has no ground of its own, so one
/// colour is right for every surface a formula can sit on.
fn formula_mask() -> gpui::Hsla {
    gpui::Hsla::from(BG_EDITOR.rgba())
}

/// The scale one picture is drawn at inside the readable column.
///
/// Split out from the row so the ceiling can be tested without a text system, because the rule
/// **is** the numbers (iteration 97, item 3b): the defect was a fixed 420 px ceiling — fourteen
/// text lines — that squeezed a 500×643 portrait to a third of the column while Obsidian drew the
/// same file at its natural size. Never enlarged: a picture smaller than the column is shown at its
/// own size, because upscaling a raster only interpolates it.
fn image_display_scale(
    natural_width: f32,
    natural_height: f32,
    max_width: f32,
    max_height: f32,
) -> f32 {
    (max_width / natural_width.max(1.0))
        .min(max_height / natural_height.max(1.0))
        .min(1.0)
        .clamp(0.01, 1.0)
}

/// The rectangle one picture is drawn at, or `None` while there is no picture to draw.
///
/// Computed **once** per row and read by two consumers: the element that paints the picture, and
/// the pointer layout that answers "which edge of the picture did the reader click". A second
/// computation at either site would be a second answer to the same question, and the first time
/// they disagreed the caret would land on the wrong side of a picture the reader could see.
fn image_display_size(
    preview: &InlineImageState,
    max_width: f32,
    max_height: f32,
) -> Option<(f32, f32)> {
    let InlineImageState::Ready { width, height, .. } = preview else {
        return None;
    };
    let natural_width = (*width).max(1) as f32;
    let natural_height = (*height).max(1) as f32;
    // One number for both axes: the ceiling is a number of text lines, and the width is whatever
    // that height allows (ADR-0097's rule, still read here by the guard that pins it).
    let image_scale = image_display_scale(natural_width, natural_height, max_width, max_height);
    Some((
        (natural_width * image_scale).max(1.0),
        (natural_height * image_scale).max(1.0),
    ))
}

/// Everything one projected row needs to be prepared, including the formula-width lookup that
/// collapses inline math into a rendered-width placeholder (iteration 126).
pub(super) struct PreparedRowInputs<'a> {
    pub block: &'a VisualBlock,
    pub decorations: &'a editor_block::BlockDecorations,
    pub document_syntax_language: Option<&'a str>,
    pub document_code_like: bool,
    pub source: &'a str,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub line_index: usize,
    pub reading_mode: bool,
    pub editor_font_family: &'a str,
    pub editor_font_size: f32,
    pub ui_zoom: f32,
    pub readable_width: f32,
    pub inline_image_requests: &'a Sender<InlineImageRequest>,
    pub inline_image_cache: &'a Rc<RefCell<InlineImageCache>>,
}

/// Prepare one row, asking the inline-image cache for each formula's rendered size so a collapsed
/// formula's placeholder reserves exactly the picture's width instead of its LaTeX source width.
///
/// The placeholder's glyph advances are measured at the row's own font size (and measured per
/// frame only for rows that actually carry a formula). While a formula is pending or failed the
/// row keeps its LaTeX source text — the same fallback the renderer already uses when there is no
/// picture to draw.
#[must_use]
pub(super) fn prepare_editor_row(
    inputs: PreparedRowInputs<'_>,
    window: &mut Window,
) -> editor_block::PreparedBlock {
    let block = inputs.block;
    let has_inline_math = editor_block::block_has_inline_math(block);
    let font_scale = (inputs.editor_font_size.max(6.0) / 16.0).clamp(0.4, 3.0) * inputs.ui_zoom;
    let row_font_px =
        editor_block::font_px_for_mode(block.block_style, inputs.reading_mode) * font_scale;
    let formula_px = formula_raster_px(
        editor_block::font_px_for_mode(
            inkvault_core::display_map::TextStyleId::Body,
            inputs.reading_mode,
        ) * font_scale,
    );
    let line_height =
        editor_block::line_height_px_for_mode(block.block_style, inputs.reading_mode) * font_scale;
    let max_width = inline_formula_max_width(inputs.readable_width);
    let widths = if has_inline_math {
        let font_id = window
            .text_system()
            .resolve_font(&font(inputs.editor_font_family.to_owned()));
        let advance = |ch: char| {
            window
                .text_system()
                .advance(font_id, px(row_font_px), ch)
                .map(|advance| f32::from(advance.width))
                .unwrap_or(row_font_px * 0.3)
        };
        editor_block::InlineMathPlaceholderWidths {
            nbsp: advance('\u{00A0}'),
            narrow_nbsp: advance('\u{202F}'),
            combining: advance('\u{034F}'),
            ascii: std::array::from_fn(|index| {
                advance(editor_block::INLINE_MATH_PLACEHOLDER_ASCII[index])
            }),
        }
    } else {
        editor_block::InlineMathPlaceholderWidths {
            nbsp: 0.0,
            narrow_nbsp: 0.0,
            combining: 0.0,
            ascii: [0.0; editor_block::INLINE_MATH_PLACEHOLDER_ASCII.len()],
        }
    };
    let owner = InlineImageOwner {
        document_id: inputs.document_id,
        revision: inputs.revision,
        line_index: inputs.line_index,
    };
    let rendered_width = |latex: &str| -> Option<f32> {
        let state = formula_preview(
            latex,
            false,
            formula_px,
            inputs.inline_image_cache,
            inputs.inline_image_requests,
            owner,
        );
        match state {
            InlineImageState::Ready { width, height, .. } => {
                inline_formula_fit(width as f32, height as f32, max_width, line_height)
                    .map(|(width, _)| width)
            }
            InlineImageState::Pending | InlineImageState::Failed => None,
        }
    };
    let caret = inputs.decorations.caret;
    let collapse = |span: &Range<SourceOffset>| -> bool {
        let delimiter_len = inline_math_delimiter_len(inputs.source, span);
        !inline_math_revealed(caret, span, delimiter_len)
    };
    let inline_math_layout = has_inline_math.then_some(editor_block::InlineMathPrepare {
        collapse: &collapse,
        rendered_width: &rendered_width,
        widths,
    });
    match inline_math_layout.as_ref() {
        Some(layout) => editor_block::prepare_with_document_language_and_inline_math(
            block,
            inputs.decorations,
            inputs.document_syntax_language,
            inputs.document_code_like,
            Some(layout),
        ),
        None => editor_block::prepare_with_document_language(
            block,
            inputs.decorations,
            inputs.document_syntax_language,
            inputs.document_code_like,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_editor_block(
    block: &VisualBlock,
    source: &str,
    index: usize,
    block_count: usize,
    prepared: Arc<editor_block::PreparedBlock>,
    round_top: bool,
    round_bottom: bool,
    copy_range: Option<Range<usize>>,
    code_copy_confirmed: bool,
    source_owner: &Arc<str>,
    editor_font_size: f32,
    editor_font_family: &str,
    code_font_family: &str,
    // Extra points for fenced code blocks, relative to the editor size (item 14).
    code_font_size_offset: f32,
    reading_mode: bool,
    // The block's temporary − / + zoom. 1.0 for every block the reader has not touched, and for
    // everything that is not a code block.
    code_zoom: f32,
    // Whether this block is the fenced block the caret is in. The − / + controls are drawn only
    // then; COPY stays visible, because it is useful while merely reading (iteration 116, item 1b).
    code_controls_active: bool,
    // Whether a long code line wraps. Off: the row keeps its natural width and the block pans
    // sideways with the same gesture as a wide table (iteration 116, item 2).
    code_block_wrap: bool,
    // The opening fence row of this block, when this row is inside one. The wheel key.
    code_group: Option<usize>,
    // The block's shared horizontal offset, in pixels, before this row clamps it to the block's
    // measured overflow.
    code_scroll_x: f32,
    // The block's measured pan extent, shared by every row and by the wheel (iteration 117, item 4).
    code_block_overflow: &Rc<RefCell<HashMap<(DocumentId, usize), CodeBlockOverflow>>>,

    // The document is being read as **source**: every Markdown marker is visible everywhere, so the
    // projection never replaced an image with its source and there is nothing for the image row to
    // add. Read by the image branch alone (iteration 97, item 7).
    show_source: bool,
    // Whether this is the last row of its rendered table. The bottom-edge "add row" strip is drawn
    // only there, so it means "after the table" rather than "after this row" (iteration 102,
    // item 4c).
    table_last_row: bool,
    // The reader pinned this row's source strip with the `</>` control (iteration 97, item 7b).
    // The caller resolves it, because the pin lives on the window and a row must not borrow one.
    source_pinned: bool,
    show_line_numbers: bool,
    line_number_gutter_width: f32,
    outer_number_line: Option<Arc<ShapedLine>>,
    code_number_line: Option<Arc<ShapedLine>>,
    row_horizontal_padding: f32,
    shaped_line: Option<Arc<ShapedLine>>,
    fast_path_width: f32,
    ui_zoom: f32,
    indent_space_advance: f32,
    column_widths: EditorColumnWidths,
    table_metrics: &Rc<RefCell<EditorTableMetricsCache>>,
    // The horizontal offset of every rendered table this frame, keyed by document and table group.
    // Passed by reference from the frame's snapshot so the row closure never has to borrow the
    // workspace during prepaint.
    table_scroll_x: &HashMap<(DocumentId, usize), f32>,
    typography_generation: u64,
    inline_math_generation: u64,
    inline_title: Option<gpui::Stateful<gpui::Div>>,
    document_id: DocumentId,
    revision: Revision,
    inline_image_requests: &Sender<InlineImageRequest>,
    inline_image_cache: &Rc<RefCell<InlineImageCache>>,
    inline_image_context: &InlineImageContext,
    viewport_scene: &crate::ui::editor_viewport_paint::ViewportScene,
    // The cursor every text row of **this** block carries: `IBeam`, or `PointingHand` when the
    // pointer is over a link in it (iteration 98, item 2). A row is the hitbox gpui answers a cursor
    // from — the innermost hovered element wins — so the decision cannot live on the surface above.
    text_cursor: CursorStyle,
    weak: &gpui::WeakEntity<WorkspaceWindow>,
    window: &mut Window,
) -> (gpui::Stateful<gpui::Div>, Option<PendingEditorBlockLayout>) {
    let prepared = prepared.as_ref();
    let readable_width = column_widths.resolved;
    let style = prepared.primary_style;
    let is_code = prepared.is_code;
    let text_font_family = if prepared.use_code_font {
        code_font_family
    } else {
        editor_font_family
    };
    let code_local_gutter = if show_line_numbers && block.code_block.is_some() {
        28.0
    } else {
        0.0
    };
    let is_rule = prepared.is_rule;
    let is_blank = prepared.is_blank;
    let is_hidden_only = prepared.is_hidden_only;
    let caret_byte = prepared.caret_byte;
    let hanging_prefix_byte = prepared.hanging_prefix_byte;
    // Code blocks carry the reader's offset and their own temporary zoom on top of the editor
    // scale; nothing else does (iteration 112, item 14).
    let font_scale =
        ((editor_font_size + if is_code { code_font_size_offset } else { 0.0 }).max(6.0) / 16.0)
            .clamp(0.4, 3.0)
            * ui_zoom
            * if is_code { code_zoom } else { 1.0 };
    let mut text_layout = None;
    // The source line, read once. Two callers below need it: the indentation guides (source-column
    // geometry) and the image row, which re-derives its own picture from the line when the caret
    // has replaced the projected image with the source text.
    let source_line = source
        .get(block.source.start.0..block.source.end.0)
        .unwrap_or("");
    // Indentation guides represent source indentation, not presentation wrapping. Derive the
    // levels from the Markdown source line so hidden markers/replacements cannot invent guides.
    // The guide itself is clipped to the first shaped row below, so a soft-wrapped continuation
    // does not look like another source-level indent (matching Obsidian's source hierarchy cue).
    let indent_guides = if is_code {
        0
    } else {
        editor_block::indent_guide_count(source_line)
    };
    let image_indent = editor_block::indent_guide_step(indent_space_advance) * indent_guides as f32;
    // The CSS box an image row draws its picture in (iteration 130): the same pair the row
    // passes to `image_display_size` below. Sent with a decode request so SVG and raster images
    // rasterise for the size they are shown at; the logical size of the picture does not change.
    let image_target_box = ImageDisplayBox::new(
        (readable_width - image_indent).max(32.0),
        image_ceiling_px(reading_mode, font_scale),
    );
    let standalone_image = prepared.image.clone();
    // What this row must draw as a picture (iteration 97, item 7a; amended by ADR-0249).
    //
    // The projection answers "there is a picture here" with a `VisualRun::Image`, and since ADR-0249
    // it answers that **whatever the caret is doing**: a picture never reveals its Markdown under
    // the caret, so the run is present in both states and this row always knows its picture. The
    // source the reader wants is the `</>` control's (`source_pinned`), and a document read as
    // source has no pictures at all (`show_source`).
    let image_subject = standalone_image.as_ref().map(|image| ImageSubject {
        source: image.source.start.0..image.source.end.0,
        target: image.target.start.0..image.target.end.0,
        label: image.label.clone(),
        content_key: image.content_key,
    });
    // Whether this row's target is a URL rather than a vault path. Only a remote image can be
    // downloaded into `media/`, so only its badge offers the download control (iteration 112,
    // item 11). Checked on the source bytes, like every other target decision here.
    let remote_image = image_subject
        .as_ref()
        .and_then(|image| source.get(image.target.clone()))
        .is_some_and(|target| target.starts_with("http://") || target.starts_with("https://"));
    // The picture goes under a source strip only when the reader pinned it with `</>`; the strip is
    // built by the picture branch below, not by the text path, because the projection never turns
    // this line into text. A caret on the line is *not* a request for the source: clicking the
    // picture must keep the picture and hide the code, so an unpinned caret line is drawn exactly
    // like a collapsed one, and only the pin turns the strip on.
    let inline_preview = image_subject.as_ref().and_then(|image| {
        let owner = InlineImageOwner {
            document_id,
            revision,
            line_index: block.line_index,
        };
        // A projected content key exists exactly for a `data:` URI, and it is the identity the
        // cache already holds. Ask it **before** resolving the target: resolving copies the whole
        // base64 string into a new `InlineImageSource`, which on a two-megabyte image is a
        // megabyte-scale allocation on every frame even when the decoded picture is ready.
        if let Some(key) = image.content_key {
            let cached = inline_image_cache.borrow_mut().get(key, owner);
            if let Some(state) = cached {
                return Some(state);
            }
        }
        let target = source.get(image.target.clone())?;
        // A remote target is only resolvable once this note has said yes to the network. `None` is
        // the honest answer before that: the row paints its `IMAGE · …` label, exactly as it does
        // for a target that names nothing.
        let source_of_bytes = resolve_image_source(target, inline_image_context)?;
        if source_of_bytes.is_remote() && !inline_image_context.network_images.allows_network() {
            return None;
        }
        let key = source_of_bytes.cache_key(image.content_key);
        // One borrow covers the lookup and the refresh decision. `get` returns an owned state, so
        // the `RefMut` must not stay alive into the block below: calling `borrow_mut()` again while
        // the `if let` scrutinee temporary is still held panics with "RefCell already borrowed" on
        // the paint thread, which aborts the app (iteration 130 fix).
        let cached = {
            let mut cache = inline_image_cache.borrow_mut();
            match cache.get(key, owner) {
                Some(state) => {
                    // A wider column, zoom or window needs more device pixels than the cached
                    // raster holds: re-rasterise in the background once per 64 px bucket while the
                    // old raster stays on screen until the new one lands (iteration 130).
                    let refresh = matches!(state, InlineImageState::Ready { .. })
                        && cache.refresh_if_needed(
                            key,
                            owner,
                            image_target_box,
                            crate::inline_image::active_dpr(),
                        );
                    Some((state, refresh))
                }
                None => None,
            }
        };
        if let Some((state, refresh)) = cached {
            if refresh {
                let request = InlineImageRequest {
                    key,
                    source: source_of_bytes.clone(),
                    dpr: crate::inline_image::active_dpr(),
                    target_box: Some(image_target_box),
                };
                if inline_image_requests.try_send(request).is_err() {
                    inline_image_cache.borrow_mut().cancel_refresh(key);
                }
            }
            return Some(state);
        }
        let request = InlineImageRequest {
            key,
            source: source_of_bytes,
            dpr: crate::inline_image::active_dpr(),
            target_box: Some(image_target_box),
        };
        if inline_image_requests.try_send(request).is_ok() {
            inline_image_cache.borrow_mut().mark_pending(key, owner);
        }
        Some(InlineImageState::Pending)
    });
    // The block formula this row draws, if any (iteration 102, item 9). The projection only names a
    // formula while its source is collapsed, so a caret on the line turns this back into ordinary
    // text with both `$` markers visible — editing the LaTeX is the point of putting the caret there.
    let formula_subject = prepared.formula.as_ref();
    let formula_state = if !show_source && formula_subject.is_some() {
        let font_px = formula_raster_px(
            editor_block::font_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                reading_mode,
            ) * font_scale,
        );
        formula_subject.map(|formula| {
            formula_preview(
                &formula.latex,
                formula.display,
                font_px,
                inline_image_cache,
                inline_image_requests,
                InlineImageOwner {
                    document_id,
                    revision,
                    line_index: block.line_index,
                },
            )
        })
    } else {
        None
    };

    // The inline formulas this row draws **over** its own text (iteration 103, item 6). Asked for
    // here rather than inside the text branch because the answer decides two things: which spans are
    // painted over, and — from the same list — which spans' glyphs are made transparent underneath.
    // Asking twice would be a second source→visible map, and the two would disagree the first time a
    // formula failed to rasterize.
    //
    // A row that is one block formula is excluded by `prepare` itself (`inline_math` is empty for
    // it), so there is no overlap between the two picture paths.
    let inline_math_pictures = if prepared.inline_math.is_empty() {
        Vec::new()
    } else {
        inline_math_pictures(
            &prepared.inline_math,
            prepared.caret_source,
            source,
            formula_raster_px(
                editor_block::font_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale,
            ),
            inline_image_cache,
            inline_image_requests,
            InlineImageOwner {
                document_id,
                revision,
                line_index: block.line_index,
            },
        )
    };

    // The rectangle the picture is drawn in, resolved once (see [`image_display_size`]).
    let picture_size = inline_preview.as_ref().and_then(|preview| {
        image_display_size(
            preview,
            (readable_width - image_indent).max(32.0),
            image_ceiling_px(reading_mode, font_scale),
        )
    });
    // Which edge of the picture the caret is at, when this row holds it (iteration 109, item 2b).
    //
    // Two questions, asked separately on purpose. `caret_source` is the stable answer to "where is
    // the caret"; `caret_byte` is the blink gate, which is `None` for half of every second. A
    // position that flickered with the blink would make the caret jump between the picture's two
    // edges, so the edge is resolved from the source offset and only the *paint* is gated.
    let image_caret = prepared
        .caret_byte
        .and_then(|_| image_caret_side(&image_subject.as_ref()?.source, prepared.caret_source));
    // The picture this row draws, or `None` when there is nothing to draw (a target that names no
    // decodable image, or a note that has not allowed the network yet).
    //
    // A closure rather than a value because a row is built in **two** shapes — as the whole row when
    // the line is collapsed, and under the source line when it is revealed — and a `Div` cannot be
    // cloned. Everything it captures is `Copy`, or cloned inside the element it is put into.
    let picture = |with_controls: bool| -> Option<gpui::Div> {
        let subject = image_subject.as_ref()?;
        let preview = inline_preview.clone()?;
        Some(match preview {
            InlineImageState::Ready {
                image,
                width,
                height,
                ..
            } => {
                // The height ceiling is a number of **text lines**, not a pixel constant
                // (iteration 97, item 3b). It was `420.0 * ui_zoom`, which is 14 lines: a portrait
                // was therefore squeezed to a third of the column while Obsidian drew the same file
                // at its natural size, and the reader saw a postage stamp. Lines rather than pixels
                // because the ceiling has to follow the reader's zoom *and* typography — a reader on
                // 22 px text wants a taller picture for the same reason they want taller rows.
                //
                // 24 lines is a little over one screenful of text: enough that a 500x643 portrait
                // draws at its natural size in a normal column, and small enough that a 4000 px tall
                // scan still arrives as a picture rather than as a wall.
                let (display_width, display_height) = picture_size?;
                // A small picture gets a wider box, with the control pill beside it rather than
                // over it (iteration 112, item 2): at 16 px the two 20 px buttons would otherwise
                // cover the whole picture. The row still takes the box's width, so the text after
                // the image starts where a wide picture's text would.
                let canvas_width = if with_controls {
                    display_width
                        .max(SMALL_IMAGE_CANVAS_WIDTH)
                        .min((readable_width - image_indent).max(display_width))
                } else {
                    display_width
                };
                let render_image = image.clone();
                let group = SharedString::from(format!("image-controls-{}-{index}", document_id.0));
                let controls = with_controls.then(|| {
                    let control_weak = gpui::WeakEntity::clone(weak);
                    let expand_image = image.clone();
                    let expand_label = subject.label.clone();
                    let source_label = SharedString::from(tr("Show source"));
                    div()
                        .absolute()
                        .top(rems(6.0 / 16.0))
                        .right(rems(6.0 / 16.0))
                        .flex()
                        .items_center()
                        .gap_1()
                        .p(rems(2.0 / 16.0))
                        .rounded_md()
                        .bg(IMAGE_CONTROL_SCRIM)
                        .group_hover(group.clone(), |style| style.bg(IMAGE_CONTROL_SCRIM_HOVER))
                        // The pill is a control, not a hole in the text: a press on it must not
                        // move the caret into the image line, which is what the editor body would
                        // otherwise do with every press inside a row.
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .child(
                            div()
                                .id(SharedString::from(format!(
                                    "image-expand-{}-{index}",
                                    document_id.0
                                )))
                                .size(rems(20.0 / 16.0))
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .tooltip(|_, app| {
                                    app.new(|_| ControlTooltip {
                                        text: SharedString::from(tr("Open image fullscreen")),
                                    })
                                    .into()
                                })
                                .on_click(move |_, _, app| {
                                    app.stop_propagation();
                                    let _ = control_weak.update(app, |this, cx| {
                                        this.open_image_viewer(
                                            expand_image.clone(),
                                            width,
                                            height,
                                            expand_label.clone(),
                                            cx,
                                        );
                                    });
                                })
                                .child(icons::icon(icons::FOCUS_EXPAND, 13.0, IMAGE_CONTROL_GLYPH)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!(
                                    "image-source-{}-{index}",
                                    document_id.0
                                )))
                                .size(rems(20.0 / 16.0))
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .tooltip(move |_, app| {
                                    app.new(|_| ControlTooltip {
                                        text: source_label.clone(),
                                    })
                                    .into()
                                })
                                .on_click({
                                    let control_weak = gpui::WeakEntity::clone(weak);
                                    move |_, _, app| {
                                        app.stop_propagation();
                                        let _ = control_weak.update(app, |this, cx| {
                                            this.toggle_image_source_pin(document_id, index, cx);
                                        });
                                    }
                                })
                                .child(icons::icon(icons::CODE, 13.0, IMAGE_CONTROL_GLYPH)),
                        )
                });
                div()
                    .w_full()
                    .min_h(px(display_height))
                    .pl(px(image_indent))
                    .flex()
                    .items_start()
                    .cursor(text_cursor)
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .group(group)
                            .w(px(canvas_width))
                            .h(px(display_height))
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        let _ = window.paint_image(
                                            bounds,
                                            bounds,
                                            Default::default(),
                                            render_image.clone(),
                                            0,
                                            false,
                                        );
                                    },
                                )
                                .w(px(display_width))
                                .h(px(display_height)),
                            )
                            .when_some(controls, |picture_box, controls| {
                                picture_box.child(controls)
                            })
                            // The caret, over the picture: a press past the middle of the image puts
                            // the caret after the construct, and without a caret the row gave no
                            // sign that it had (iteration 109, item 2b). Drawn last so the control
                            // pill can never cover the position the reader is typing at.
                            .when_some(image_caret, |picture_box, side| {
                                picture_box.child(image_caret_bar(
                                    side,
                                    display_width,
                                    editor_block::line_height_px_for_mode(style, reading_mode)
                                        * font_scale,
                                ))
                            }),
                    )
            }
            InlineImageState::Pending => div()
                .w_full()
                .pl(px(image_indent))
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(px(editor_block::line_height_px_for_mode(
                    style,
                    reading_mode,
                ) * font_scale))
                .text_color(TEXT_MUTED)
                .cursor(text_cursor)
                .child(subject.label.clone()),
            InlineImageState::Failed => {
                // No auto-revealed source here either (the iteration-97 amendment): the row shows
                // its label, and the code is one press away — the same `</>` the healthy picture
                // carries, sitting to the right of the label where the reader is already looking.
                //
                // The label is a **badge** rather than a line of prose (iteration 112, item 2): a
                // bordered, rounded box wide enough to read as a placeholder for a picture, with
                // the `</>` control inside its own 20 px target instead of a one-rem square. It is
                // the only thing this row draws, so the row's height and the text after it follow
                // the box rather than the line box.
                let control_weak = gpui::WeakEntity::clone(weak);
                let source_label = SharedString::from(tr("Show source"));
                // A remote row can be saved into `media/` from here as well as from the note's
                // prompt (iteration 112, item 11). The same worker does the fetch and the rewrite.
                let download_weak = gpui::WeakEntity::clone(weak);
                let download_label = SharedString::from(tr("Download image to media"));
                div()
                    .w_full()
                    .pl(px(image_indent))
                    .font_family(text_font_family.to_owned())
                    .text_size(px(
                        editor_block::font_px_for_mode(style, reading_mode) * font_scale
                    ))
                    .line_height(px(editor_block::line_height_px_for_mode(
                        style,
                        reading_mode,
                    ) * font_scale))
                    .text_color(TEXT_MUTED)
                    .cursor(text_cursor)
                    .child(
                        div()
                            .min_w(rems(IMAGE_BADGE_MIN_WIDTH / 16.0))
                            .max_w(px(readable_width))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(BORDER)
                            .bg(BG_CODE)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(tr("IMAGE · preview unavailable"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "image-source-failed-{}-{index}",
                                                document_id.0
                                            )))
                                            .size(rems(20.0 / 16.0))
                                            .rounded_sm()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            // A press on the control is not a press on the line:
                                            // without this the editor body would move the caret
                                            // before the click ever lands.
                                            .on_mouse_down(MouseButton::Left, |_, _, app| {
                                                app.stop_propagation()
                                            })
                                            .tooltip(move |_, app| {
                                                app.new(|_| ControlTooltip {
                                                    text: source_label.clone(),
                                                })
                                                .into()
                                            })
                                            .on_click(move |_, _, app| {
                                                app.stop_propagation();
                                                let _ = control_weak.update(app, |this, cx| {
                                                    this.toggle_image_source_pin(
                                                        document_id,
                                                        index,
                                                        cx,
                                                    );
                                                });
                                            })
                                            .child(icons::icon(
                                                icons::CODE,
                                                12.0,
                                                IMAGE_CONTROL_GLYPH,
                                            )),
                                    )
                                    .when(remote_image, |controls| {
                                        controls.child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "image-download-failed-{}-{index}",
                                                    document_id.0
                                                )))
                                                .size(rems(20.0 / 16.0))
                                                .rounded_sm()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .hover(|style| style.bg(BG_HOVER))
                                                .on_mouse_down(MouseButton::Left, |_, _, app| {
                                                    app.stop_propagation()
                                                })
                                                .tooltip(move |_, app| {
                                                    app.new(|_| ControlTooltip {
                                                        text: download_label.clone(),
                                                    })
                                                    .into()
                                                })
                                                .on_click(move |_, _, app| {
                                                    app.stop_propagation();
                                                    let _ =
                                                        download_weak.update(app, |this, cx| {
                                                            this.start_image_localise(
                                                                document_id,
                                                                cx,
                                                            );
                                                        });
                                                })
                                                .child(icons::icon(
                                                    icons::TTS_DOWNLOAD,
                                                    12.0,
                                                    IMAGE_CONTROL_GLYPH,
                                                )),
                                        )
                                    }),
                            ),
                    )
            }
        })
    };
    // A typeset formula, or `None` while the worker is still rasterizing it (the row then keeps
    // drawing its plain text, so nothing disappears) and when the reader pinned its source.
    //
    // The picture is centred like Obsidian's display math. It is never enlarged past its raster
    // scale, and a formula wider than the column is shrunk to fit rather than clipped.
    let formula_picture = |with_controls: bool| -> Option<gpui::Div> {
        let formula = formula_subject?;
        if source_pinned {
            return None;
        }
        Some(match formula_state.clone()? {
            InlineImageState::Ready {
                image,
                width,
                height,
                ..
            } => {
                let natural_width = width.max(1) as f32;
                let natural_height = height.max(1) as f32;
                let max_width = (readable_width - image_indent).max(32.0);
                let band = formula_band_px(reading_mode, font_scale);
                let scale = (max_width / natural_width)
                    .min(band / natural_height)
                    .clamp(0.01, 1.0);
                let display_width = (natural_width * scale).max(1.0);
                let display_height = (natural_height * scale).max(1.0);
                // The row takes the picture's own height in both modes (already capped at
                // [`FORMULA_READING_HEIGHT_LINES`]), and never falls below one text line so a small
                // formula keeps the document rhythm (iteration 125, item 9).
                let single_line = editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale;
                let row_height = display_height.max(single_line);
                let render_image = image.clone();
                let group =
                    SharedString::from(format!("formula-controls-{}-{index}", document_id.0));
                let controls = with_controls.then(|| {
                    let control_weak = gpui::WeakEntity::clone(weak);
                    let source_label = SharedString::from(tr("Show source"));
                    div()
                        .absolute()
                        .top(rems(2.0 / 16.0))
                        .right(rems(4.0 / 16.0))
                        .flex()
                        .items_center()
                        .p(rems(2.0 / 16.0))
                        .rounded_md()
                        .bg(IMAGE_CONTROL_SCRIM)
                        .group_hover(group.clone(), |style| style.bg(IMAGE_CONTROL_SCRIM_HOVER))
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .child(
                            div()
                                .id(SharedString::from(format!(
                                    "formula-source-{}-{index}",
                                    document_id.0
                                )))
                                .size(rems(20.0 / 16.0))
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .tooltip(move |_, app| {
                                    app.new(|_| ControlTooltip {
                                        text: source_label.clone(),
                                    })
                                    .into()
                                })
                                .on_click(move |_, _, app| {
                                    app.stop_propagation();
                                    let _ = control_weak.update(app, |this, cx| {
                                        this.toggle_image_source_pin(document_id, index, cx);
                                    });
                                })
                                .child(icons::icon(icons::CODE, 13.0, IMAGE_CONTROL_GLYPH)),
                        )
                });
                div()
                    .w_full()
                    .h(px(row_height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor(text_cursor)
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .group(group)
                            .w(px(display_width))
                            .h(px(display_height))
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        let _ = window.paint_image(
                                            bounds,
                                            bounds,
                                            Default::default(),
                                            render_image.clone(),
                                            0,
                                            false,
                                        );
                                    },
                                )
                                .w(px(display_width))
                                .h(px(display_height)),
                            )
                            .when_some(controls, |picture_box, controls| {
                                picture_box.child(controls)
                            }),
                    )
            }
            InlineImageState::Pending => return None,
            InlineImageState::Failed => {
                // An unsupported construct is said out loud, not replaced by a guess: the worker
                // parsed the formula and `latex-rust` refused it, so the row names the fact and
                // keeps the source visible for the reader to correct.
                div()
                    .w_full()
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .pl(px(image_indent))
                    .font_family(code_font_family.to_owned())
                    .text_size(px(
                        editor_block::font_px_for_mode(style, reading_mode) * font_scale
                    ))
                    .line_height(px(editor_block::line_height_px_for_mode(
                        style,
                        reading_mode,
                    ) * font_scale))
                    .text_color(TEXT_MUTED)
                    .cursor(text_cursor)
                    .child(tr("FORMULA · this formula cannot be rendered"))
                    .child(div().child(formula.latex.clone()))
            }
        })
    };
    let mut collapsed_formula = formula_picture(true);
    // The collapsed row's picture. Taken by the image branch below rather than rebuilt there: a row
    // is built once, and `Div` has no `Clone`.
    let mut collapsed_picture = picture(true);
    let inner = if let Some(table) = block.table_row.as_ref() {
        if table.kind == MarkdownTableRowKind::Separator {
            // The Markdown delimiter row is structural syntax. Keep it represented by a compact
            // rule so source-line mapping remains stable without displaying raw `---` markers.
            div()
                .w_full()
                .h(px(1.0 * ui_zoom))
                .bg(BORDER)
                .cursor(text_cursor)
        } else {
            // One scope for the whole row (iteration 104, item 1): a table row is the one row that
            // builds a text element per cell, and the reader's report was that typing in it costs
            // far more than typing in prose. The stage and the two counters below are what makes
            // that claim measurable on their machine instead of a guess from this one.
            let _table_scope = render_telemetry::scope(Stage::EditorTableBuild);
            let is_header = table.kind == MarkdownTableRowKind::Header;
            let table_line_height = editor_block::line_height_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                reading_mode,
            ) * font_scale;
            let mut row = div()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .min_h(px(editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                // The frame clips; the cells inside it slide. A table whose min-content widths do
                // not fit is *not* squeezed below them (CSS stops there) — it scrolls (iteration
                // 86, item 3), and the clipping has to happen on the frame so that the row's own
                // borders stay put while its content moves under them.
                .overflow_hidden()
                .border_l_1()
                .border_r_1()
                .border_b_1()
                .border_color(BORDER)
                .font_family(text_font_family.to_owned())
                .text_size(px(editor_block::font_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                .line_height(px(editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                .text_color(TEXT)
                .cursor(text_cursor);
            if is_header {
                row = row.border_t_1().bg(BG_SELECTED.with_alpha(0.35));
            }
            // Column widths belong to the whole table, not to this row: the projection measured the
            // widest cell and the longest unbreakable word of every column, and every row of a table
            // carries the same shared metrics, so a table scrolled to its body still lines up with
            // the same table rendered with its header on screen.
            let table_body_px = editor_block::font_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                reading_mode,
            ) * font_scale;
            let metrics = table_column_metrics_px(
                &table.columns,
                table_metrics,
                typography_generation,
                inline_math_generation,
                readable_width.round().max(0.0) as u32,
                text_font_family,
                table_body_px,
                formula_raster_px(table_body_px),
                table_line_height,
                inline_formula_max_width(readable_width),
                inline_image_cache,
                inline_image_requests,
                InlineImageOwner {
                    document_id,
                    revision,
                    line_index: block.line_index,
                },
                window,
            );
            let cell_padding = TABLE_CELL_PADDING_X * ui_zoom;
            // The table's own border box, which is the text column less the gutter its "add column"
            // control lives in. The control is therefore outside the border and overlaps no cell
            // (iteration 103, item 1c); the price is that every table is this much narrower than
            // the prose around it, which is one constant away from being undone.
            let gutter = TABLE_ADD_COLUMN_GUTTER * ui_zoom;
            let table_width = table_border_box_width(readable_width, gutter);
            // Only what is left of the row after its own edge and every cell's chrome can hold text.
            let box_widths =
                table_cell_box_widths(&metrics.min, &metrics.max, table_width, cell_padding);
            // The width the cells actually need: their border boxes plus the row's own two edges.
            // When the content fits, `table_cell_box_widths` has already made this exactly
            // `table_width`, so the two agree and nothing scrolls; when it does not, this is
            // *wider*, and that surplus is what the row is allowed to slide.
            let natural_width =
                table_row_natural_width(&box_widths, TABLE_ROW_EDGE_WIDTH * ui_zoom);
            let strip_width = natural_width.max(table_width);
            let table_overflow =
                table_horizontal_overflow(&box_widths, table_width, TABLE_ROW_EDGE_WIDTH * ui_zoom);
            // Read through the clamp rather than trusting the stored number: a table that used to
            // overflow and now fits must draw at zero, not at a stale offset only its own content
            // can explain.
            let table_offset = clamp_table_scroll(
                table_scroll_x
                    .get(&(document_id, table.group))
                    .copied()
                    .unwrap_or(0.0),
                table_overflow,
            );
            // One geometry per cell, filled in by the cell itself at prepaint. The row carries them
            // rather than a layout of its own, because the table places the cells and there is no
            // single layout whose x-coordinates describe the row.
            let cell_geometries = Rc::new(RefCell::new(Vec::new()));
            // The one cell that owns the caret, if this row holds it. A table row has no layout of
            // its own, so the caret cannot be painted from `text_layout` the way every other row
            // paints it — the cell that owns the caret's **source** byte paints it instead
            // (iteration 103, item 1b). The choice is made by source byte rather than by visible
            // byte because one visible byte can name two source bytes: the end of one cell and the
            // start of the next are the same visible offset.
            let mut caret_cell: Option<(EditorTextLayout, usize)> = None;
            let mut strip = div()
                .relative()
                .left(px(-table_offset))
                .w(px(strip_width))
                .flex();
            for (cell_index, cell) in table.cells.iter().enumerate() {
                render_telemetry::increment(Counter::EditorTableCells);
                // Text now wraps instead of being clipped, so alignment has to be expressed on the
                // text itself: `justify_*` can only place the whole text block, which would leave
                // every wrapped line left-aligned. A column stack with `justify_center` centres the
                // text vertically (the row stretches every cell to its full height, so the cell
                // borders still meet), and its default `align-items: stretch` gives the text the
                // cell's full width, which is what `text_align` needs to align individual lines.
                let cell_align = match cell.alignment {
                    MarkdownTableAlignment::Center => TextAlign::Center,
                    MarkdownTableAlignment::Right => TextAlign::Right,
                    MarkdownTableAlignment::Default | MarkdownTableAlignment::Left => {
                        TextAlign::Left
                    }
                };
                let mut cell_view = div()
                    .w(px(box_widths.get(cell_index).copied().unwrap_or(0.0)))
                    .flex_shrink_0()
                    .px(px(cell_padding))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .text_align(cell_align);
                if cell_index > 0 {
                    cell_view = cell_view.border_l_1().border_color(BORDER);
                }
                // The cell draws the row's own prepared text, sliced to the bytes this cell owns.
                // The row's visible text is exactly the cells concatenated -- the projection hides
                // the pipes between them -- so the slice *is* the cell's text, and, unlike a string
                // rebuilt from the cell here, it carries the row's highlights: the writer's
                // selection, the search matches and the spoken chunk all address visible bytes of
                // the row, so the slice is the whole of what stands between a table and a
                // selection that paints.
                let slice = prepared.text.get(cell.visible.clone()).unwrap_or("");
                // A cell holds a line break when the source wrote `<br>` (iteration 105, item 2b):
                // the projection turns the tag into one visible newline, and the cell is drawn as a
                // column of text elements, one per line. GPUI shapes `\n` as zero width and does not
                // break on it, so the break has to be a second element rather than a byte in the
                // first one. A cell without a break runs this loop exactly once, with the whole
                // slice — the same work as before this existed.
                let mut segment_start = cell.visible.start;
                let mut segment_rest = slice;
                let mut segment_source_start = cell.source.start;
                loop {
                    let (head, tail) = match segment_rest.split_once('\n') {
                        Some((head, tail)) => (head, Some(tail)),
                        None => (segment_rest, None),
                    };
                    let segment_visible = segment_start..segment_start + head.len();
                    // Where this line's bytes are in the source. A break's visible newline stands
                    // for the four bytes of its tag, so the next line begins after the tag and this
                    // one ends where it begins — which is what keeps a caret at the break inside the
                    // cell rather than inside the tag.
                    let segment_source =
                        if tail.is_none() && segment_visible.start == cell.visible.start {
                            cell.source.clone()
                        } else {
                            let block_source_end = match tail {
                                Some(_) => visible_byte_to_source(block, segment_visible.end),
                                None => cell.source.end,
                            };
                            segment_source_start..block_source_end
                        };
                    let mut highlights =
                        clip_highlights(&prepared.highlights, segment_visible.clone());
                    if is_header {
                        // The header is bold. The weight is written onto the highlights the row
                        // already carries rather than added as a range of its own: those highlights
                        // partition the cell's bytes, and a second entry over the same byte would be
                        // a competing answer for it.
                        for (_, style) in highlights.iter_mut() {
                            style.font_weight = Some(FontWeight::BOLD);
                        }
                    }
                    let content = StyledText::new(head.to_owned()).with_highlights(highlights);
                    let layout = EditorTextLayout::Rich(content.layout().clone());
                    let visible_offset = segment_visible.start;
                    // The cell's own inline formulas. A table row has no layout to borrow, so a
                    // formula inside a cell is drawn from **the cell's** layout and byte offset —
                    // and the cell is `overflow_hidden`, so a picture can never spill into its
                    // neighbour. Without this the cell kept painting its LaTeX and the reader saw
                    // the source in a table and the typeset form everywhere else (iteration 103,
                    // item 6).
                    let cell_pictures = inline_math_pictures
                        .iter()
                        .filter(|picture| {
                            picture.visible.start >= segment_visible.start
                                && picture.visible.end <= segment_visible.end
                        })
                        .cloned()
                        .collect::<Vec<_>>();
                    if !cell_pictures.is_empty() {
                        render_telemetry::add(
                            Counter::EditorTableCellPictures,
                            cell_pictures.len() as u64,
                        );
                    }
                    let cell_formula_overlay = inline_math_overlay(
                        cell_pictures,
                        vec![(layout.clone(), visible_offset)],
                        table_line_height,
                        formula_mask(),
                    );
                    if caret_cell.is_none()
                        && let Some(caret) = prepared.caret_source
                        && caret.0 >= segment_source.start.0
                        && caret.0 <= segment_source.end.0
                    {
                        caret_cell = Some((layout.clone(), visible_offset));
                    }
                    // The row's own paint ranges, against this cell's layout. The ranges are
                    // row-relative and each overlay clamps to its own byte space, so the cell never
                    // has to clip them -- it only has to say where its slice begins.
                    // The cell's own alignment, not committed yet: the decoration overlay paints
                    // the run's underline from the layout's left edge unless it is told where the
                    // glyphs actually sit (iteration 112, item 3).
                    let (behind, front) = decoration_layers_aligned(
                        &layout,
                        visible_offset,
                        &prepared.paint,
                        Some(cell_align),
                    );
                    let cell_capture = cell_geometries.clone();
                    let captured_source = segment_source.clone();
                    // One line of the cell as its **own** box: the text, the paint layers, and the
                    // pointer capture that has to answer for this line only.
                    //
                    // The capture used to fill the whole cell, so every line of a broken cell
                    // registered the same rectangle. A click on the second line was therefore
                    // answered by the *first* line's layout, which clamped the pointer to its own
                    // end: the caret landed at the end of the line above, and the only way into the
                    // second line was an arrow (iteration 105, item 2c). `w_full` + `min_h` is what
                    // gives each line a box: the cell's whole width, one line tall, so a click
                    // anywhere on that line resolves through that line's own glyphs — and so a
                    // trailing `<br>` is a line the reader can see, click and type on.
                    let mut line_view = div()
                        .relative()
                        .w_full()
                        .min_h(px(table_line_height))
                        .flex_none();
                    line_view = line_view
                        .when_some(behind, |line, layer| line.child(layer))
                        .child(content)
                        .when_some(front, |line, layer| line.child(layer))
                        // Over the glyphs, under the pointer capture below: the cover has to paint
                        // *after* the text it hides, and the capture canvas paints nothing.
                        .when_some(cell_formula_overlay, |line, layer| line.child(layer))
                        .child(
                            canvas(
                                move |bounds, _, _| {
                                    cell_capture.borrow_mut().push(EditorPointerCellLayout {
                                        bounds,
                                        layout: layout.clone(),
                                        visible_offset,
                                        source: captured_source.clone(),
                                    });
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .top(rems(0.0 / 16.0))
                            .right(rems(0.0 / 16.0))
                            .bottom(rems(0.0 / 16.0))
                            .left(rems(0.0 / 16.0)),
                        );
                    cell_view = cell_view.child(line_view);
                    let Some(tail) = tail else { break };
                    segment_start = segment_visible.end + 1;
                    // The next line begins **after** the tag, and the tag is four bytes for one
                    // visible newline: asking the mapping for the byte past the break is the only
                    // answer that is not inside the tag (iteration 105, item 2c). `+ 1` here was
                    // the source byte after the tag's first letter, so a caret in the second line
                    // could land between `<b` and `r>` and split the tag on the next keystroke.
                    segment_source_start = visible_byte_to_source(block, segment_visible.end + 1);
                    segment_rest = tail;
                }
                strip = strip.child(cell_view);
            }
            text_layout = Some(PendingEditorBlockLayout {
                layout: None,
                visible_offset: 0,
                cells: cell_geometries,
                image: None,
            });
            // The strip is the scroll surface: it is the one element whose bounds are the table's
            // *content* width, so a wheel over any visible part of the row lands on it, and the
            // offset it writes is read back by every other row of the same table (keyed by
            // `table.group`) — which is what keeps the columns from shearing.
            //
            // The wheel is claimed in the **capture** phase, and that is the whole fix for the
            // reader's report (ADR-0129). `List::paint` paints its items *first* and registers its
            // own wheel listener *afterwards*, and `Window::dispatch_mouse_event` runs the bubble
            // phase in reverse registration order — so the editor's virtual list scrolls the note
            // before any row inside it ever sees the event, and a `stop_propagation` from a row's
            // `on_scroll_wheel` is always too late. The capture phase runs forwards, before the
            // bubble phase begins, and a capture handler that stops propagation prevents the bubble
            // phase from running at all. That is the only phase in which a list row can outrank the
            // list that contains it.
            let table_hover_group =
                SharedString::from(format!("table-hover-{}-{}", document_id.0, table.group));
            let strip: AnyElement = if table_overflow > 0.0 {
                let scroll_weak = (*weak).clone();
                let scroll_key = (document_id, table.group);
                strip
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let weak = scroll_weak.clone();
                                window.on_mouse_event(
                                    move |event: &ScrollEvent, phase, window, cx: &mut App| {
                                        // Capture only: the bubble pass would be the one the list
                                        // already wins.
                                        if phase != DispatchPhase::Capture
                                            || !bounds.contains(&event.position)
                                        {
                                            return;
                                        }
                                        // `line_height` is what gpui's own scroll listener passes,
                                        // so a line-based delta from a tilting wheel converts the
                                        // same way it would in an `overflow_*_scroll` container.
                                        // The previous code passed `px(0.0)`, which multiplies a
                                        // `Lines` delta by zero and drops the gesture entirely.
                                        let delta = event.delta.pixel_delta(window.line_height());
                                        let claimed = weak
                                            .update(cx, |workspace, cx| {
                                                workspace.scroll_table_from_wheel(
                                                    scroll_key,
                                                    delta,
                                                    table_overflow,
                                                    cx,
                                                )
                                            })
                                            .unwrap_or(false);
                                        if claimed {
                                            // The gesture is the table's, so the page must not
                                            // also move. Not claiming it leaves the event untouched
                                            // and the note scrolls as usual.
                                            cx.stop_propagation();
                                        }
                                    },
                                );
                            },
                        )
                        .absolute()
                        .top(rems(0.0 / 16.0))
                        .left(rems(0.0 / 16.0))
                        .size_full(),
                    )
                    .into_any_element()
            } else {
                strip.into_any_element()
            };
            // The row's own box: the bordered row, and — on the table's last row — the band its
            // "add row" control lives in.
            //
            // The band is a sibling **below** the row, not a child inside its border box
            // (iteration 105, item 3). Inside, it was the reason the table's bottom edge looked
            // broken: the row's bottom border was drawn under the band, while the cells' vertical
            // rules stopped at the top of it, so every column divider ended one band short of the
            // bottom line and the table looked like it was missing its own edge. Outside, the rules
            // and the border meet exactly, and the `+` reads as a control *under* the table — which
            // is where a reader looks for "add a row". The band still reserves its height whether
            // or not it is visible, so hovering never moves the note under the pointer.
            let mut frame = div()
                .w(px(table_width))
                .flex()
                .flex_col()
                .group(table_hover_group.clone())
                .child(row.child(strip));
            if table_last_row {
                let row_weak = gpui::WeakEntity::clone(weak);
                let row_group = table.group;
                frame = frame.child(
                    div()
                        .id(SharedString::from(format!(
                            "table-add-row-{}-{index}",
                            document_id.0
                        )))
                        .w_full()
                        .h(px(TABLE_ADD_ROW_BAND * ui_zoom))
                        .flex_none()
                        .opacity(0.0)
                        .group_hover(table_hover_group, |style| style.opacity(1.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .on_click(move |_, _, app| {
                            app.stop_propagation();
                            let _ = row_weak.update(app, |this, cx| {
                                this.add_table_row(document_id, row_group, cx);
                            });
                        })
                        .child(
                            // A chip rather than a bare glyph: the band is the clickable surface and
                            // a `+` floating in the middle of it says nothing about that. The chip
                            // is the band's background made visible (iteration 103, item 1d).
                            div()
                                .px(rems(6.0 / 16.0))
                                .rounded_sm()
                                .bg(BG_HOVER)
                                .text_size(rems(11.0 / 16.0))
                                .text_color(TEXT_MUTED)
                                .child("+"),
                        ),
                );
            }
            // The caret, painted from the cell that owns it. A table row has no layout of its own,
            // so this is the one row whose caret cannot come from `text_layout`; without it a cell
            // holding the caret looked exactly like a cell that did not (iteration 103, item 1b).
            if let Some(caret_byte) = caret_byte
                && let Some((caret_layout, caret_offset)) = caret_cell
            {
                let index = caret_byte.saturating_sub(caret_offset);
                frame = frame.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            // The clamp is read **here**, inside the paint closure, and not while
                            // the element is built: `TextLayout::len` unwraps the shaped inner,
                            // which is `None` until the cell's own text element has been
                            // prepainted — asking earlier panicked the whole window the first time
                            // the caret entered a table cell (iteration 103, item 1b).
                            let index = index.min(caret_layout.len());
                            // An **empty** cell has no glyph for the layout to name a position for,
                            // so the fallback is the cell's own content origin — which is exactly
                            // where a caret in an empty cell belongs.
                            let position = caret_layout
                                .caret_position_for_index(index)
                                .unwrap_or_else(|| caret_layout.bounds().origin);
                            window.paint_quad(fill(
                                gpui::Bounds::new(
                                    position,
                                    size(px(1.0), caret_layout.line_height()),
                                ),
                                TEXT.rgba(),
                            ));
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
            // The gutter: outside the frame's border box, so the `+` cannot land inside a cell.
            // It reveals on **this row's** hover rather than the table's, or hovering any row of a
            // ten-row table would light ten pluses at once (iteration 103, item 1c).
            let column_weak = gpui::WeakEntity::clone(weak);
            let column_group = table.group;
            let row_hover = SharedString::from(format!(
                "table-row-hover-{}-{}-{index}",
                document_id.0, table.group
            ));
            div()
                .relative()
                .w_full()
                .group(row_hover.clone())
                .child(frame)
                .child(
                    div()
                        .id(SharedString::from(format!(
                            "table-add-column-{}-{index}",
                            document_id.0
                        )))
                        .absolute()
                        .top_0()
                        .right_0()
                        .bottom_0()
                        .w(px(gutter))
                        .opacity(0.0)
                        .group_hover(row_hover, |style| style.opacity(1.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .on_click(move |_, _, app| {
                            app.stop_propagation();
                            let _ = column_weak.update(app, |this, cx| {
                                this.add_table_column(document_id, column_group, cx);
                            });
                        })
                        .child(
                            div()
                                .size(px((gutter - 4.0 * ui_zoom).max(8.0)))
                                .rounded_sm()
                                .bg(BG_HOVER)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(rems(11.0 / 16.0))
                                .text_color(TEXT_MUTED)
                                .child("+"),
                        ),
                )
        }
    } else if is_code {
        let line_height =
            px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
        // The row's top padding, named once because the caret on an **empty** code line has to start
        // exactly where the text of a non-empty one starts (iteration 87, item 3). It used to be two
        // literals — 10/3 here, 11/4 there — that had already drifted by one pixel, and the caret's
        // height was a third literal (20 px) that ignored the line height altogether.
        let pad_top = px(if reading_mode {
            (if round_top { 10.0 } else { 3.0 }) * ui_zoom
        } else {
            0.0
        });
        let code_available_width =
            (fast_path_width - (36.0 + code_local_gutter) * ui_zoom).max(1.0);
        let code_text_size = px(editor_block::font_px_for_mode(style, reading_mode) * font_scale);
        // Off the wrap path, the natural width of the row is what decides how far the block may pan.
        // Shaped once, here, from the same runs and size the row is drawn with; the table measures
        // its columns the same way and for the same reason — a guessed width would make the scroll
        // stop short of the last glyph (iteration 116, item 2).
        let code_text_width = if code_block_wrap || prepared.text.is_empty() {
            0.0
        } else {
            let runs = editor_shaped_text_runs(prepared, code_font_family);
            let shaped = window.text_system().shape_line(
                prepared.text.clone().into(),
                code_text_size,
                &runs,
                None,
            );
            f32::from(shaped.width)
        };
        let row_overflow = (code_text_width - code_available_width).max(0.0);
        // One extent for the whole block, not one per row (iteration 117, item 4). The widest row
        // seen for this revision and typography is the block's natural width, so a short row pans by
        // the same distance as the long one instead of clamping itself back to zero.
        let code_overflow = if code_block_wrap {
            0.0
        } else if let Some(group) = code_group {
            let key = (document_id, group);
            let mut measured = code_block_overflow.borrow_mut();
            let current = measured.get(&key).copied().filter(|known| {
                known.revision == revision && known.typography_generation == typography_generation
            });
            let pixels = code_block_overflow_of(current, row_overflow);
            measured.insert(
                key,
                CodeBlockOverflow {
                    revision,
                    typography_generation,
                    pixels,
                },
            );
            pixels
        } else {
            row_overflow
        };
        let code_offset = clamp_table_scroll(code_scroll_x, code_overflow);
        let cached_line = shaped_line
            .as_ref()
            .filter(|line| f32::from(line.width) <= code_available_width)
            .cloned();
        let mut row = div()
            .relative()
            .w_full()
            .min_w(rems(0.0 / 16.0))
            .min_h(px(if reading_mode {
                31.0 * ui_zoom
            } else {
                editor_block::line_height_px_for_mode(style, false) * font_scale
            }))
            .bg(BG_CODE)
            .pl(px((18.0 + code_local_gutter) * ui_zoom))
            .pr(rems(18.0 / 16.0))
            .pt(pad_top)
            .pb(px(if reading_mode {
                (if round_bottom { 10.0 } else { 3.0 }) * ui_zoom
            } else {
                0.0
            }))
            .font_family(code_font_family.to_owned())
            .text_size(code_text_size)
            .line_height(line_height)
            .text_color(CODE)
            .whitespace_normal()
            .cursor(text_cursor);
        if !code_block_wrap {
            // A code line with wrapping off keeps its own width: the text element measures itself
            // unwrapped and the row clips what does not fit. The shared offset slides every row of
            // the block by the same amount, which is what keeps a multi-row block aligned.
            row = row.whitespace_nowrap().overflow_hidden();
        }
        let mut content = div().relative().left(px(-code_offset));
        // Fenced code rows carry the same find-match outlines as ordinary text (iteration 123,
        // item 4). The outline is painted over the glyphs in both the cached and rich paths; before
        // this, only the active match's fill was visible inside code blocks.
        let find_outline;
        if let Some(line) = cached_line {
            let (text, layout) = editor_shaped_line_canvas(line, line_height);
            let (behind, front) = decoration_layers(&layout, 0, &prepared.paint);
            find_outline = find_match_outline_overlay(
                layout.clone(),
                0,
                &prepared.find_match_ranges,
                prepared.active_find_match.as_ref(),
            );
            content = content.when_some(behind, |content, layer| content.child(layer));
            content = content.child(text);
            content = content.when_some(front, |content, layer| content.child(layer));
            text_layout = Some(PendingEditorBlockLayout::text(layout, 0));
        } else {
            let text =
                StyledText::new(prepared.text.clone()).with_highlights(prepared.highlights.clone());
            let layout = EditorTextLayout::Rich(text.layout().clone());
            let (behind, front) = decoration_layers(&layout, 0, &prepared.paint);
            find_outline = find_match_outline_overlay(
                layout.clone(),
                0,
                &prepared.find_match_ranges,
                prepared.active_find_match.as_ref(),
            );
            content = content.when_some(behind, |content, layer| content.child(layer));
            content = content.child(text);
            content = content.when_some(front, |content, layer| content.child(layer));
            text_layout = Some(PendingEditorBlockLayout::text(layout, 0));
        }
        content = content.when_some(find_outline, |content, layer| content.child(layer));
        row = row.child(content);
        if !code_block_wrap && let Some(group) = code_group {
            let scroll_weak = (*weak).clone();
            let scroll_key = (document_id, group);
            row = row.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let weak = scroll_weak.clone();
                        window.on_mouse_event(
                            move |event: &ScrollEvent, phase, window, cx: &mut App| {
                                // Capture only: the editor's virtual list wins the bubble pass, as
                                // it does over a wide table, so a row can only outrank it here.
                                if phase != DispatchPhase::Capture
                                    || !bounds.contains(&event.position)
                                {
                                    return;
                                }
                                let delta = event.delta.pixel_delta(window.line_height());
                                let claimed = weak
                                    .update(cx, |workspace, cx| {
                                        workspace
                                            .scroll_code_block_from_wheel(scroll_key, delta, cx)
                                    })
                                    .unwrap_or(false);
                                if claimed {
                                    cx.stop_propagation();
                                }
                            },
                        );
                    },
                )
                .absolute()
                .top(rems(0.0 / 16.0))
                .left(rems(0.0 / 16.0))
                .right(rems(0.0 / 16.0))
                .bottom(rems(0.0 / 16.0)),
            );
        }
        if let Some(number_line) = code_number_line {
            row = row.child(
                div()
                    .absolute()
                    .left(px(8.0 * ui_zoom))
                    .top(px(if reading_mode {
                        (if round_top { 10.0 } else { 3.0 }) * ui_zoom
                    } else {
                        0.0
                    }))
                    .w(px(code_local_gutter * ui_zoom))
                    .h(line_height)
                    .overflow_hidden()
                    .child(editor_shaped_number_canvas(
                        number_line,
                        line_height,
                        px(6.0 * ui_zoom),
                    )),
            );
        }
        if round_top {
            row = row.rounded_t_md();
        }
        if round_bottom {
            row = row.rounded_b_md();
        }
        if let Some(caret_byte) = caret_byte {
            if prepared.text.is_empty() {
                row = row.child(
                    div()
                        .absolute()
                        .left(px((18.0 + code_local_gutter) * ui_zoom))
                        .top(pad_top)
                        .w(rems(1.0 / 16.0))
                        .h(line_height)
                        .bg(TEXT),
                );
            } else if let Some(caret_layout) = text_layout
                .as_ref()
                .and_then(|pending| pending.layout.clone())
            {
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) =
                                caret_layout.caret_position_for_index(caret_byte)
                            {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
        }
        if let Some(copy_range) = copy_range {
            let language = crate::ui::syntax::normalize_language(block.code_language.as_deref())
                .map(str::to_ascii_uppercase);
            let copy_source = Arc::clone(source_owner);
            let copy_weak = (*weak).clone();
            // Bound before the closure so the handler can name the note this block belongs to: the
            // confirmation is addressed by (document, block), because every note has a block 3.
            let copy_document = document_id;
            let copy_label = if code_copy_confirmed {
                "COPIED"
            } else {
                "COPY"
            };
            let copy_label_color = if code_copy_confirmed {
                ACCENT
            } else {
                TEXT_MUTED
            };
            row = row.child(
                div()
                    .absolute()
                    .top(rems(7.0 / 16.0))
                    .right(rems(10.0 / 16.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .when_some(language, |controls, language| {
                        controls.child(
                            div()
                                .h(rems(22.0 / 16.0))
                                .px_2()
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .text_size(rems(9.5 / 16.0))
                                .text_color(TEXT_MUTED)
                                .child(language),
                        )
                    })
                    // The temporary zoom, left of Copy and only for the block the caret is in
                    // (iteration 112, item 14; iteration 116, item 1). Two small glyph buttons
                    // rather than a slider: the row is 22 px tall, and a press has to be able to hit
                    // either end exactly.
                    .when(code_controls_active, |controls| {
                        controls
                            .child(code_zoom_button(
                                index,
                                "−",
                                -0.1,
                                document_id,
                                (*weak).clone(),
                            ))
                            .child(code_zoom_button(
                                index,
                                "+",
                                0.1,
                                document_id,
                                (*weak).clone(),
                            ))
                    })
                    .child(
                        // The control is drawn at its own size and **hit** at a larger one. The
                        // word COPY is only as wide as its glyphs, which is a target a reader has
                        // to aim at; the report asked for a bigger reacting area without a bigger
                        // drawn one. So the label becomes a pure visual (it carries no handlers and
                        // no id of its own) and an invisible cover laid over it — and a few pixels
                        // past it on every side — takes the press. The hover feedback stays on the
                        // label through a group, so the highlight is still exactly the size of the
                        // control. The cover's left inset is smaller than the row's gap so it can
                        // never reach the language chip beside it.
                        div()
                            .relative()
                            .flex_none()
                            .group(SharedString::from(format!("code-copy-group-{index}")))
                            .child(
                                div()
                                    .h(rems(22.0 / 16.0))
                                    .min_w(rems(CODE_COPY_CONTROL_MIN_WIDTH / 16.0))
                                    .px_2()
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(rems(10.0 / 16.0))
                                    .text_color(copy_label_color)
                                    .group_hover(
                                        SharedString::from(format!("code-copy-group-{index}")),
                                        |style| style.bg(BG_HOVER).text_color(TEXT),
                                    )
                                    .child(copy_label),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("code-copy-{index}")))
                                    .absolute()
                                    .top(px(-4.0))
                                    .bottom(px(-4.0))
                                    .right(px(-6.0))
                                    .left(px(-3.0))
                                    .cursor_pointer()
                                    .on_click(move |_, _, app| {
                                        app.stop_propagation();
                                        let copy_text = copy_source
                                            .get(copy_range.clone())
                                            .map(|body| body.strip_suffix('\n').unwrap_or(body))
                                            .unwrap_or("")
                                            .to_owned();
                                        app.write_to_clipboard(ClipboardItem::new_string(
                                            copy_text,
                                        ));
                                        let _ = copy_weak.update(app, |this, cx| {
                                            this.show_notice(tr("Code copied"));
                                            this.confirm_code_copy(copy_document, index, cx);
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            );
        }
        row
    } else if formula_subject.is_some() && source_pinned {
        // `</>` on a formula is the same promise it makes on an image: the row becomes its source,
        // in the code font, and the picture disappears. Unlike a caret this is pinned, so moving
        // the caret away does not hide the LaTeX again.
        image_source_strip(source_line, code_font_family, font_scale, image_indent)
    } else if let Some(picture) = collapsed_formula.take() {
        picture
    } else if let Some(picture) = collapsed_picture.take() {
        // The collapsed image row: the picture, and — when the reader pinned it — the raw source
        // line above it (iteration 97, item 7b). The strip is drawn here rather than by the text
        // machinery because the projection replaced the line with the picture: there is no text row
        // to hang it on, so it is a plain quotation of the source line.
        //
        // The row registers the picture's rectangle with the pointer layout, because this row has
        // no text layout for the pointer to measure against: without it a click anywhere on the
        // picture resolved to the construct's start, which is why the caret could never be put
        // *after* an image (iteration 109, item 2b).
        if let Some(subject) = image_subject.as_ref()
            && let Some((width, _)) = picture_size
        {
            text_layout = Some(PendingEditorBlockLayout::picture(
                EditorPointerImageLayout {
                    source: SourceOffset(subject.source.start)..SourceOffset(subject.source.end),
                    left: image_indent,
                    width,
                },
            ));
        }
        let mut row = div().w_full().flex().flex_col();
        if source_pinned {
            row = row.child(image_source_strip(
                source_line,
                code_font_family,
                font_scale,
                image_indent,
            ));
        }
        row.child(picture)
    } else if is_hidden_only {
        let row_height = px(if reading_mode {
            EDITOR_HIDDEN_LINE_HEIGHT * ui_zoom
        } else {
            editor_block::line_height_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                false,
            ) * font_scale
        });
        // A row with source content but nothing visible (a lone delimiter, an empty line inside a
        // fence) is an empty line to the reader, so a selection crossing it marks it the same way.
        let mut row = div().relative().w_full().h(row_height);
        if prepared.selection_covers_row {
            row = row.child(selection_band(px(indent_space_advance), row_height));
        }
        row
    } else if is_rule {
        // A rule is a border, not text: there are no glyphs for the selection layer to cover, so a
        // selected rule is marked by its whole row's ground — the row is the rule's extent, so the
        // band is the full width of the readable column and the rule's own height, rather than the
        // one-space band an empty line gets (an empty line has no width; a rule has all of it).
        // Iteration 94, item 1: the marker is the row's background and the row's background only, so
        // nothing about it depends on the text the projection still carries behind the border.
        div()
            .w_full()
            .h(px(if reading_mode {
                38.0 * ui_zoom
            } else {
                editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    false,
                ) * font_scale
            }))
            .flex()
            .items_center()
            .when(prepared.selection_covers_row, |row| {
                row.bg(EDITOR_SELECTION_BG)
            })
            .child(div().w_full().border_t_1().border_color(BORDER))
    } else if is_blank {
        // The row's own height, named once and used twice (iteration 87, item 3). The caret used to
        // be a literal 20 px in a row of 29, so the caret on an empty line was nine pixels shorter
        // than the caret in text — which is a caret of exactly the same kind in a row of exactly the
        // same height. The text caret is `caret_layout.line_height()`, and every text row sets
        // `.line_height()` to this same expression, so the two are now equal by construction rather
        // than by a number someone copied.
        let row_height = px(if reading_mode {
            EDITOR_BLANK_LINE_HEIGHT * ui_zoom
        } else {
            editor_block::line_height_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                false,
            ) * font_scale
        });
        let mut blank = div().relative().w_full().h(row_height).cursor(text_cursor);
        // The fake space: an empty line inside a selection is painted as if it held one space, which
        // is what every other editor does and what makes a dragged selection read as one band rather
        // than as a hole (iteration 93, item 8). Nothing is painted while nothing is selected, so an
        // empty line stays as invisible as it was.
        if prepared.selection_covers_row {
            blank = blank.child(selection_band(px(indent_space_advance), row_height));
        }
        if caret_byte == Some(0) {
            blank = blank.child(
                div()
                    .absolute()
                    .left(rems(0.0 / 16.0))
                    .top(rems(0.0 / 16.0))
                    .w(rems(1.0 / 16.0))
                    .h(row_height)
                    .bg(TEXT),
            );
        }
        blank
    } else {
        let line_height =
            px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
        // The row's highlight runs, untouched. The bytes of a typeset formula are covered by the
        // overlay itself rather than by a rewritten run: hiding them here would be a decision taken
        // before the layout has any geometry, and the overlay can refuse a span it cannot draw — the
        // two then disagree, and the reader sees an empty field where the LaTeX used to be
        // (iteration 103, item 6).
        let highlights = prepared.highlights.clone();
        let split_prefix = hanging_prefix_byte
            .map(|prefix| clamp_char_boundary(&prepared.text, prefix))
            .filter(|prefix| *prefix > 0 && *prefix < prepared.text.len());

        if let Some(prefix_byte) = split_prefix {
            let prefix = StyledText::new(prepared.text[..prefix_byte].to_owned())
                .with_highlights(clip_highlights(&highlights, 0..prefix_byte));
            let prefix_layout = EditorTextLayout::Rich(prefix.layout().clone());
            let body_text =
                StyledText::new(prepared.text[prefix_byte..].to_owned()).with_highlights(
                    clip_highlights(&highlights, prefix_byte..prepared.text.len()),
                );
            let layout = EditorTextLayout::Rich(body_text.layout().clone());
            text_layout = Some(PendingEditorBlockLayout::text(layout.clone(), prefix_byte));
            // Both halves of the row are outlined from the *same* range set. The ranges are
            // row-relative and each overlay clamps to its own half, so the split never has to be
            // applied to them -- it only has to be named. That is the difference between a marker
            // row whose match is drawn over the body it is actually in and one whose match is drawn
            // over the marker, or, as it was, not drawn at all: the overlay used to be built only on
            // the unsplit path, so every list item and every indented row lost its highlight.
            let find_ranges = prepared.find_match_ranges.as_slice();
            let active_find = prepared.active_find_match.as_ref();
            let prefix_outlines =
                find_match_outline_overlay(prefix_layout.clone(), 0, find_ranges, active_find);
            let body_outlines =
                find_match_outline_overlay(layout.clone(), prefix_byte, find_ranges, active_find);
            let mut row = div()
                .relative()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .flex()
                .items_start()
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(px(editor_block::line_height_px_for_mode(
                    style,
                    reading_mode,
                ) * font_scale))
                .text_color(editor_block::color(style))
                .cursor(text_cursor);
            // The decorations follow the same rule as the find outlines: both halves are painted
            // from the row's one range set, and each layer clamps to its own byte space. A marker
            // half whose selection was dropped is a list item that cannot be selected from its
            // first character.
            let (prefix_behind, prefix_front) =
                decoration_layers(&prefix_layout, 0, &prepared.paint);
            let (body_behind, body_front) =
                decoration_layers(&layout, prefix_byte, &prepared.paint);
            row = row
                .when_some(prefix_behind, |row, layer| row.child(layer))
                .when_some(body_behind, |row, layer| row.child(layer))
                .child(div().flex_none().whitespace_nowrap().child(prefix))
                .child(
                    div()
                        .flex_1()
                        .min_w(rems(0.0 / 16.0))
                        .whitespace_normal()
                        .child(body_text),
                )
                .when_some(prefix_front, |row, layer| row.child(layer))
                .when_some(body_front, |row, layer| row.child(layer));
            // The formula pictures, over the glyphs they replace and under the find outline and the
            // caret: an outline is a stroke over the text, and the caret has to stay visible on the
            // formula's own marker. Both halves are named because a hanging marker means the row is
            // two layouts, and a span is only drawable in the one whose byte space holds it.
            if let Some(overlay) = inline_math_overlay(
                inline_math_pictures.clone(),
                vec![(prefix_layout.clone(), 0), (layout.clone(), prefix_byte)],
                f32::from(line_height),
                formula_mask(),
            ) {
                row = row.child(overlay);
            }
            if let Some(outlines) = prefix_outlines {
                row = row.child(outlines);
            }
            if let Some(outlines) = body_outlines {
                row = row.child(outlines);
            }
            if let Some(caret_byte) = caret_byte {
                let (caret_layout, caret_index) = if caret_byte < prefix_byte {
                    (prefix_layout, caret_byte)
                } else {
                    (layout, caret_byte.saturating_sub(prefix_byte))
                };
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) =
                                caret_layout.caret_position_for_index(caret_index)
                            {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
            row
        } else {
            // The shaped-line fast path is skipped for a row that carries a formula. That path has
            // no per-run geometry at all — it is one pre-shaped line painted as a placeholder — so
            // the span a picture has to cover cannot be found on it (iteration 103, item 6). The
            // row is re-shaped instead, which is what the caret, the selection and every other
            // dynamic decoration already cost.
            let cached_line = shaped_line
                .as_ref()
                .filter(|line| f32::from(line.width) <= fast_path_width)
                .filter(|_| prepared.inline_math.is_empty())
                .cloned();
            let mut row = div()
                .relative()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(line_height)
                .text_color(editor_block::color(style))
                .cursor(text_cursor)
                .whitespace_normal();
            if let Some(line) = cached_line {
                let (text, bounds) = crate::ui::editor_viewport_paint::line_placeholder(
                    line.clone(),
                    line_height,
                    (*viewport_scene).clone(),
                );
                let shaped_layout = EditorTextLayout::Shaped(EditorShapedLineLayout {
                    line,
                    bounds,
                    line_height,
                });
                // The fast path is only taken for a row with **no** dynamic decorations, so this
                // pair is `(None, None)` in practice — but the chip behind an inline code span is a
                // paint layer too, and it is here even on a row nobody has touched. Asking for the
                // layers on both paths is what keeps the chip from disappearing the moment a row
                // stops being re-shaped.
                let (behind, front) = decoration_layers(&shaped_layout, 0, &prepared.paint);
                row = row.when_some(behind, |row, layer| row.child(layer));
                row = row.child(text);
                row = row.when_some(front, |row, layer| row.child(layer));
                text_layout = Some(PendingEditorBlockLayout::text(shaped_layout, 0));
            } else {
                let text =
                    StyledText::new(prepared.text.clone()).with_highlights(highlights.clone());
                let layout = text.layout().clone();
                let (behind, front) =
                    decoration_layers(&EditorTextLayout::Rich(layout.clone()), 0, &prepared.paint);
                // The "line being spoken" band is one *visual row*, so it cannot be an entry in
                // `prepared.highlights`: those are byte ranges over the row's text, and the wrap
                // points that would split a long source line into rows only exist once the layout
                // has shaped it. It is painted here instead, from the shaped layout.
                let band = prepared.read_aloud_byte.map(|byte| {
                    let band_layout = EditorTextLayout::Rich(layout.clone());
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            // No extent means no band. Falling back to the container width would
                            // paint a stripe across the whole column -- a wrong answer rather than a
                            // degraded one, and exactly the defect this replaced.
                            let Some((top, width)) = band_layout.spoken_row_extent(byte) else {
                                return;
                            };
                            // The row begins at the layout's left edge -- gpui paints every wrapped
                            // row from `origin.x` -- so the band needs the row's top and width and
                            // nothing else. The top comes from the same row index as the width, so
                            // the two can never disagree by a row.
                            window.paint_quad(fill(
                                gpui::Bounds::new(
                                    gpui::Point::new(band_layout.bounds().left(), top),
                                    size(width, band_layout.line_height()),
                                ),
                                READ_ALOUD_LINE_BG.rgba(),
                            ));
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0))
                    .size_full()
                });
                // Every find-bar match is *outlined* rather than filled, so the matched text keeps its
                // own background and the only filled match is the one the steppers are on. The
                // outline cannot be an entry in `prepared.highlights`: `HighlightStyle` has no border
                // field, so it has to be a quad painted over the text -- and a quad needs a
                // rectangle, which for a soft-wrapped match is one rectangle per visual row. The
                // row's whole visible text is one layout on this path, so it starts at byte zero.
                let match_outlines = find_match_outline_overlay(
                    EditorTextLayout::Rich(layout.clone()),
                    0,
                    &prepared.find_match_ranges,
                    prepared.active_find_match.as_ref(),
                );
                // Built here, while `layout` is still owned, and added to the row below in paint
                // order: the picture must go over the glyphs it replaces and under the find
                // outline, which is a stroke over the text.
                let formula_overlay = inline_math_overlay(
                    inline_math_pictures.clone(),
                    vec![(EditorTextLayout::Rich(layout.clone()), 0)],
                    f32::from(line_height),
                    formula_mask(),
                );
                text_layout = Some(PendingEditorBlockLayout::text(
                    EditorTextLayout::Rich(layout),
                    0,
                ));
                // Behind the glyphs, then the glyphs, then the two things that are drawn *over*
                // them. The order is the paint order and it is the whole feature: a background
                // added after the text would tint the letters, and a wave added before it would be
                // buried under the descenders.
                row = row.when_some(behind, |row, layer| row.child(layer));
                row = row.child(text);
                // The band is added *after* the text child, not before it. The spoken chunk is
                // already painted as a `search_match` background behind the glyphs, so a sibling
                // placed before it is covered completely — which is exactly why the band was
                // invisible over the chunk. Painting it on top makes it composite over the chunk
                // colour and therefore visible in both themes; the cost is the faint tint it leaves
                // on the glyphs of that one row.
                if let Some(band) = band {
                    row = row.child(band);
                }
                // The underline layer goes after the band: a wave is a line *under* the glyphs, and
                // the band is a rectangle behind them, so the wave has to be the later of the two.
                row = row.when_some(front, |row, layer| row.child(layer));
                // The formula pictures, over the glyphs they replace and under the find outline.
                // The caret is added by the caller below and therefore paints last, which is what
                // keeps it visible on a formula's own marker.
                if let Some(overlay) = formula_overlay {
                    row = row.child(overlay);
                }
                // The outline goes last: it is a stroke *over* the glyphs, so anything painted after
                // it would cut the box apart.
                if let Some(outlines) = match_outlines {
                    row = row.child(outlines);
                }
            }
            if let Some(caret_byte) = caret_byte
                && let Some(caret_layout) = text_layout
                    .as_ref()
                    .and_then(|pending| pending.layout.clone())
            {
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) =
                                caret_layout.caret_position_for_index(caret_byte)
                            {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
            if style == inkvault_core::display_map::TextStyleId::Quote {
                row = row
                    .border_l_2()
                    .border_color(BORDER)
                    .pl_3()
                    .text_color(TEXT_MUTED);
            }
            row
        }
    };
    // The pinned image row: the picture branch above draws the strip **above** the picture, in flow.
    // (Iteration 97, item 7a, as amended — the caret alone no longer turns the strip on, and since
    // ADR-0249 the caret never does; `</>` is the only producer.)
    //
    // In flow, not as an overlay: rows are painted in document order inside one virtualised list, so
    // an absolutely positioned strip would be painted *before* the rows below it and their glyphs
    // would cover it; and the list's height arithmetic is captured at prepaint, so a row that paints
    // outside its own box desynchronises the scrollbar. The consequence is that pinning the strip
    // grows the row by one text line instead of overlaying — stated in the report (worklog, D4).
    //
    // The picture under a revealed source keeps its `</>` control. Dropping it here was the
    // reader's "the code icon disappeared": once the control had pinned the strip, the only way
    // back was to move the caret off the line, which is exactly the gesture the pin exists to
    // avoid. The control is part of the picture in both shapes, so the toggle is always reachable.

    let heading_top = if reading_mode {
        match style {
            inkvault_core::display_map::TextStyleId::Heading1 => 18.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading2 => 14.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading3
            | inkvault_core::display_map::TextStyleId::Heading => 10.0 * ui_zoom,
            _ => 0.0,
        }
    } else {
        0.0
    };
    let heading_bottom = if reading_mode {
        match style {
            inkvault_core::display_map::TextStyleId::Heading1 => 8.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading2 => 6.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading3
            | inkvault_core::display_map::TextStyleId::Heading => 4.0 * ui_zoom,
            _ => 0.0,
        }
    } else {
        0.0
    };

    // Indent markers are source-column geometry: one level is exactly four literal source spaces.
    // Use GPUI's measured advance for the space glyph from the editor font. `ch` is the advance of
    // `0`, which is materially wider in proportional fonts and was the actual 2x offset bug.
    let inline_title_height = if inline_title.is_some() {
        INLINE_TITLE_ROW_HEIGHT * ui_zoom
    } else {
        0.0
    };
    let mut content = div().relative().w_full();
    if indent_guides > 0 {
        let guide_step = editor_block::indent_guide_step(indent_space_advance);
        let mut guide_layer = div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0));
        for level in 0..indent_guides {
            guide_layer = guide_layer.child(
                div()
                    .absolute()
                    .left(px(guide_step * (level + 1) as f32 - 1.0))
                    .top(px(inline_title_height + 2.0 * ui_zoom))
                    .h(px((editor_block::line_height_px_for_mode(
                        style,
                        reading_mode,
                    ) * font_scale
                        - 4.0)
                        .max(1.0)))
                    .w(px(1.0))
                    .bg(BORDER),
            );
        }
        content = content.child(guide_layer);
    }
    if let Some(title) = inline_title {
        content = content.child(title);
    }
    let mut content = content.child(inner);
    if reading_mode && is_code && round_top {
        content = content.mt_1();
    }
    if reading_mode && is_code && round_bottom {
        content = content.mb_1();
    }
    let top_padding = if index == 0 {
        EDITOR_TOP_PADDING * ui_zoom
    } else if is_code {
        0.0
    } else {
        heading_top
    };
    if top_padding > 0.0 {
        content = content.pt(px(top_padding));
    }
    let bottom_padding = if index + 1 == block_count {
        EDITOR_BOTTOM_PADDING * ui_zoom
    } else if is_code {
        0.0
    } else {
        heading_bottom
    };
    if bottom_padding > 0.0 {
        content = content.pb(px(bottom_padding));
    }

    // `w_full()` (set above) plus the typographic cap: the width the column actually gets is
    // resolved by layout in this pass, so a container that just grew is already obeyed by the text
    // that is being prepared now. Only the reader's own width limit is a number here, and that one
    // does not come from the viewport (see `EditorColumnWidths`).
    let content = content
        .when_some(column_widths.cap, |content, cap| content.max_w(px(cap)))
        .mx_auto();
    let mut row = div()
        .relative()
        .id(("editor-block", block.line_index))
        .w_full()
        .px(px(row_horizontal_padding * ui_zoom))
        .child(content);
    if let Some(number_line) = outer_number_line {
        let number_top = top_padding
            + if index == 0 {
                INLINE_TITLE_ROW_HEIGHT * ui_zoom
            } else {
                0.0
            }
            + if reading_mode && is_code {
                (if round_top { 10.0 } else { 3.0 }) * ui_zoom
            } else {
                0.0
            };
        let number_line_height =
            px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
        // This gutter is anchored to the editor viewport itself, not to the centered readable
        // column. With the tree visible it sits directly beside the tree; in editor-focus mode it
        // reaches the window's visible left edge. The thin bottom border separates source rows.
        row = row.child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(number_top))
                .w(px(line_number_gutter_width.max(1.0)))
                .h(number_line_height)
                .pr(px(8.0 * ui_zoom))
                .overflow_hidden()
                .border_b_1()
                .border_color(BORDER)
                .child(if is_code {
                    editor_shaped_number_canvas(number_line, number_line_height, px(0.0))
                        .into_any_element()
                } else {
                    crate::ui::editor_viewport_paint::number_placeholder(
                        number_line,
                        number_line_height,
                        px(0.0),
                        (*viewport_scene).clone(),
                    )
                    .into_any_element()
                }),
        );
    }

    (row, text_layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's portrait, measured from the real file: 500×643. At the readable column of a
    /// normal window (83 `ch` of the default body font, ~700 px) and the iteration-97 ceiling of 24
    /// body lines, the height term must no longer bind — the picture is drawn at its own size.
    ///
    /// The numbers here are the *old* ceiling and the new one, so a regression that restores the
    /// fixed 420 px is caught by the second assertion rather than by a screenshot.
    #[test]
    fn a_portrait_is_no_longer_squeezed_by_the_height_ceiling() {
        let max_width = 700.0;
        let line_height = editor_block::line_height_px_for_mode(
            inkvault_core::display_map::TextStyleId::Body,
            false,
        );
        let ceiling = line_height * IMAGE_MAX_HEIGHT_LINES;
        assert_eq!(
            image_display_scale(500.0, 643.0, max_width, ceiling),
            1.0,
            "a 500x643 portrait must draw at its natural size"
        );
        assert_eq!(
            image_display_scale(500.0, 643.0, max_width, 420.0),
            420.0 / 643.0,
            "the old fixed ceiling is what made it a postage stamp"
        );
    }

    /// The two terms still do their jobs: a picture wider than the column is scaled to the column,
    /// and one taller than the ceiling is scaled to the ceiling — and neither is ever enlarged.
    #[test]
    fn the_column_caps_the_width_and_the_ceiling_caps_the_height() {
        assert_eq!(
            image_display_scale(1600.0, 400.0, 700.0, 696.0),
            700.0 / 1600.0
        );
        assert_eq!(
            image_display_scale(200.0, 4000.0, 700.0, 696.0),
            696.0 / 4000.0
        );
        assert_eq!(image_display_scale(32.0, 32.0, 700.0, 696.0), 1.0);
        // A degenerate natural size cannot divide by zero, and a degenerate column still yields a
        // positive scale rather than an invisible picture.
        assert!(image_display_scale(0.0, 0.0, 700.0, 696.0) > 0.0);
        assert!(image_display_scale(100.0, 100.0, 0.0, 0.0) > 0.0);
    }

    /// A picture row has exactly two caret positions, and the construct's own span says which.
    ///
    /// This is the row the reader could not put a caret after: the projection collapses the image
    /// into one token, so there is no glyph index to ask and the caret is drawn at an edge. The
    /// edge is decided from the source offset, and an offset *inside* the payload is drawn at the
    /// start — a base64 column has no visible column to stand in.
    #[test]
    fn a_picture_has_exactly_two_caret_edges() {
        let source = 10..40;
        assert_eq!(
            image_caret_side(&source, Some(inkvault_core::SourceOffset(10))),
            Some(ImageCaretSide::Before),
            "the byte before `![` is the construct's start"
        );
        assert_eq!(
            image_caret_side(&source, Some(inkvault_core::SourceOffset(40))),
            Some(ImageCaretSide::After),
            "the byte after the closing `)` is the construct's end"
        );
        assert_eq!(
            image_caret_side(&source, Some(inkvault_core::SourceOffset(25))),
            Some(ImageCaretSide::Before),
            "a caret inside the payload has no visible column and is drawn at the start"
        );
        assert_eq!(
            image_caret_side(&source, Some(inkvault_core::SourceOffset(9))),
            None
        );
        assert_eq!(
            image_caret_side(&source, Some(inkvault_core::SourceOffset(41))),
            None
        );
        assert_eq!(image_caret_side(&source, None), None);
    }

    /// The `</>` strip quotes both ends of a two-megabyte payload and never the middle.
    ///
    /// The budget the iteration names is a frame budget, and the strip is one of the two places
    /// that used to draw the whole payload (the other is the projection, which now keeps a `data:`
    /// image collapsed while editing). A regression here is invisible on a small picture and
    /// catastrophic on a large one, so the assertion is about the *cap*, not about a rendering.
    #[test]
    fn a_megabyte_payload_is_quoted_as_an_excerpt() {
        let head = "![x](data:image/png;base64,";
        let payload = "A".repeat(2 * 1024 * 1024);
        let line = format!("{head}{payload})");
        let excerpt = image_source_excerpt(&line, IMAGE_SOURCE_STRIP_MAX_BYTES);
        assert!(
            excerpt.len() <= IMAGE_SOURCE_STRIP_MAX_BYTES + 64,
            "the strip must not draw the payload: {} bytes",
            excerpt.len()
        );
        assert!(excerpt.starts_with(head), "the opening Markdown survives");
        assert!(excerpt.ends_with(')'), "the closing parenthesis survives");
        assert!(
            excerpt.contains("bytes omitted"),
            "the excerpt says how much it left out"
        );
        // A short line is quoted whole: the excerpt is a ceiling, not a transformation.
        assert_eq!(image_source_excerpt("![x](a.png)", 64), "![x](a.png)");
    }

    /// The excerpt's cut points are byte offsets into UTF-8, so they move to a character boundary.
    ///
    /// A payload is ASCII base64, but the *label* is prose in whatever language the note is in — and
    /// a `str` slice at a byte that lands inside a Cyrillic letter panics. The rule is the same one
    /// the spell-check popup and the find bar use: a boundary moves to the next character, never
    /// splits one.
    #[test]
    fn an_excerpt_never_splits_a_character() {
        let line = format!("![Заголовок]({})", "я".repeat(4096));
        let excerpt = image_source_excerpt(&line, 100);
        assert!(excerpt.starts_with("![Заголовок]("));
        assert!(excerpt.is_char_boundary(0) && excerpt.is_char_boundary(excerpt.len()));
        // `str::from_utf8` on the excerpt's own bytes is implied by it being a `String`; the real
        // assertion is that building it did not panic and that both ends are intact.
        assert!(excerpt.ends_with(')'));
    }
}
