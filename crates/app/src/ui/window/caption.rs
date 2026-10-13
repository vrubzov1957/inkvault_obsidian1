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
#[cfg(target_os = "windows")]
pub(super) fn floating_windows_caption(window: &Window) -> Option<gpui::Div> {
    windows_caption_cluster(window).map(|cluster| {
        div()
            .absolute()
            .top_0()
            .right_0()
            .h(rems(WINDOWS_FLOATING_CAPTION_HEIGHT / 16.0))
            .flex_none()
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
