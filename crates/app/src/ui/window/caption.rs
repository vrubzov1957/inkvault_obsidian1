//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use caption::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// The caption cluster for `window`: an empty drag strip, then minimize, maximize/restore, close.
///
/// gpui creates Windows windows without `WS_CAPTION` (`platform/windows/window.rs`), so Windows
/// never draws a title bar and there is nothing to fall back on -- every window in the app owns its
/// own caption. Tagging the buttons as [`WindowControlArea`]s is what makes them real rather than a
/// hand-rolled imitation: gpui answers `WM_NCHITTEST` with `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE`
/// and Windows performs the action itself, which is where the snap layouts, the maximize/restore
/// toggle and the standard button behaviour come from. App-side click handlers would have to
/// reimplement all of that and would still miss the parts only the window manager knows.
///
/// macOS draws the traffic lights inside the reserved left pad, so this resolves to nothing there
/// and the layouts keep exactly the shape they have always had.
pub(super) fn windows_caption_cluster(window: &Window) -> Option<gpui::Div> {
    #[cfg(target_os = "windows")]
    {
        // Read per frame rather than cached: gpui 0.2.2 has no window-state callback on Windows, but
        // maximizing resizes the client area, and that resize repaints us -- so the glyph is correct
        // on the very frame the window changes state.
        let maximize_icon = if window.is_maximized() {
            icons::WINDOW_RESTORE
        } else {
            icons::WINDOW_MAXIMIZE
        };
        let cluster = div()
            .h_full()
            .flex_none()
            .flex()
            // The topbar behind the cluster is `TabBarBackground` while the editor controls sit on
            // `SurfaceBackground`; without this the buttons sit on a slightly different rectangle.
            .bg(BG_TAB)
            .child(caption_button(
                "caption-minimize",
                icons::WINDOW_MINIMIZE,
                WindowControlArea::Min,
                false,
            ))
            .child(caption_button(
                "caption-maximize",
                maximize_icon,
                WindowControlArea::Max,
                false,
            ))
            .child(caption_button(
                "caption-close",
                icons::CLOSE,
                WindowControlArea::Close,
                true,
            ));
        Some(cluster)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        None
    }
}

/// A leaf region that asks the window manager to move the window.
///
/// `width` of `0.0` means `flex_1`: the pad takes whatever the row has left, which is the blank
/// space beside the breadcrumb. The element must have no children — gpui answers `WM_NCHITTEST`
/// from control-area hitboxes in paint order, and a drag region that contains a button would answer
/// `HTCAPTION` for the button too, so a wrapped button stops minimizing, maximizing and closing.
///
/// **The one builder for every drag region in the app**, on both platforms: the top bar's pads and
/// traffic-light pad, the breadcrumb's pads, and a floating caption's pad all come from here. That
/// is what makes the rule checkable — a second place that spells out `WindowControlArea::Drag` is a
/// place that can grow a child, and `no_drag_region_wraps_a_child` fails on it.
pub(super) fn drag_pad(id: &'static str, width: f32) -> gpui::Stateful<gpui::Div> {
    let pad = div()
        .id(id)
        .h_full()
        .min_w(rems(0.0 / 16.0))
        .window_control_area(WindowControlArea::Drag);
    if width > 0.0 {
        pad.w(rems(width / 16.0)).flex_none()
    } else {
        pad.flex_1()
    }
}

/// A blank region that fills whatever space its row has left and asks the window manager to move
/// the window — the empty-breadcrumb placeholder, which is the whole of an untitled bar.
///
/// A separate builder from [`drag_pad`] only because it is `flex_1` with a minimum width rather
/// than a fixed one; the rule it obeys is the same, and so is the guard: a drag region is a leaf.
pub(super) fn drag_fill(id: &'static str, min_width: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_1()
        .min_w(rems(min_width / 16.0))
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}

/// A piece of header **text** that is also a native window-move region.
///
/// The rule "a drag region is a leaf" exists because a parent's control area answers
/// `WM_NCHITTEST` before its children's, so a drag region that wraps a **button** swallows the
/// button's click. Text is not a control: it carries no hitbox and no handler, so a drag region whose
/// only child is a label moves the window and takes nothing away from anyone. That is the native
/// behaviour of a title bar — its text is part of the handle — and it is what the reader reached for
/// when the only visible fragment of the Windows header (the modified time) would not move the
/// window (iteration 90, item 6).
///
/// This is the one drag builder allowed to create a child, and `no_drag_region_wraps_a_child` names
/// it as the single exception in the same breath as it forbids every other one.
#[cfg(target_os = "windows")]
pub(super) fn drag_text(
    id: &'static str,
    text: impl Into<gpui::SharedString>,
    text_size: gpui::Pixels,
    color: impl Into<gpui::Hsla>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(text_size)
        .text_color(color)
        .window_control_area(WindowControlArea::Drag)
        .child(text.into())
}

/// How much blank header a floating caption offers as a drag handle, at 100% scaling.
///
/// Wide enough to hit without aiming, narrow enough that it stays in the corner where a title bar's
/// empty space would be; the window's content starts below the caption row.
#[cfg(target_os = "windows")]
const WINDOWS_FLOATING_DRAG_WIDTH: f32 = 96.0;

/// One caption button.
///
/// No click handler, by design: the control area is the handler. `danger` only tints the hover
/// fill, for the red close button Windows users reach for.
#[cfg(target_os = "windows")]
pub(super) fn caption_button(
    id: &'static str,
    icon_path: &'static str,
    area: WindowControlArea,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w(rems(WINDOWS_CAPTION_BUTTON_WIDTH / 16.0))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .child(icons::icon(icon_path, 11.0, TEXT_CHROME))
        .hover(move |style| {
            if danger {
                style.bg(ERROR.with_alpha(0.85))
            } else {
                style.bg(BG_HOVER)
            }
        })
}

/// The caption for a window with no topbar of its own, pinned to its top-right corner.
///
/// The root of both the landing and the settings window is `relative`, which is what lets the
/// cluster float above their content instead of displacing it.
///
/// The drag pad in front of the buttons is what makes these windows movable at all. They have no
/// top bar, so the floating cluster is their only header; without a leaf drag region the reader can
/// resize them from every edge and never move them. The pad is a sibling of the buttons rather than
/// a wrapper around them — a wrapper would answer `HTCAPTION` for the buttons too, and they would
/// stop minimizing, maximizing and closing.
#[cfg(target_os = "windows")]
pub(super) fn floating_windows_caption(window: &Window) -> Option<gpui::Div> {
    windows_caption_cluster(window).map(|cluster| {
        div()
            .absolute()
            .top_0()
            .right_0()
            .h(rems(WINDOWS_FLOATING_CAPTION_HEIGHT / 16.0))
            .flex_none()
            .flex()
            .child(drag_pad(
                "floating-caption-drag",
                WINDOWS_FLOATING_DRAG_WIDTH,
            ))
            .child(cluster)
    })
}

/// macOS counterpart of [`floating_windows_caption`]: nothing, because the traffic lights are already
/// in the left pad of these windows.
#[cfg(not(target_os = "windows"))]
pub(super) fn floating_windows_caption(window: &Window) -> Option<gpui::Div> {
    let _ = window;
    None
}
