//! Chrome and content description for the right-hand pane.
//!
//! The pane is a *host*, not an outline widget. It owns its width, its header strip, its resize band
//! and the mode switcher at its bottom; what it shows is contributed by a [`RightPaneMode`]. That
//! split is the reason a future AI-chat panel or a plugin-provided surface is a mode rather than a
//! second pane: it inherits the toggle, the drag handle, the persistence and the switcher for free,
//! and the only code it adds is a variant plus a render arm in `WorkspaceWindow`.
//!
//! Nothing here touches `WorkspaceWindow` state — the pane's methods live next to the fields they
//! read. This module holds what can be reasoned about (and tested) without a window: the geometry
//! constants, the mode→content description, and the drag arithmetic.

use crate::i18n::tr;
use std::sync::Arc;

use inkvault_core::{
    markdown::OutlineHeading,
    session::{RIGHT_PANE_MAX_WIDTH, RIGHT_PANE_MIN_WIDTH, RightPaneMode},
};

use crate::ui::{icons, shell};
use gpui::{Div, Pixels, div, prelude::*, rems};

/// Width of the invisible grab band straddling the pane's left edge.
pub const RIGHT_PANE_RESIZE_GRAB_WIDTH: f32 = 11.0;
/// How much of that band lies *outside* the pane, i.e. over the editor. Mirrors the sidebar's band,
/// which straddles the seam for the same reason: the seam is a single-pixel target otherwise.
pub const RIGHT_PANE_RESIZE_GRAB_OUTSIDE: f32 = 4.0;
/// Hover group of the grab band, so the indicator line can appear on hover.
pub const RIGHT_PANE_RESIZE_GRAB_GROUP: &str = "right-pane-resize-grab";

// The pane's header strip has no height constant here, and that is deliberate (iteration 87, item
// 2). The strip *is* the heading filter's row, so its height is `filter_field::FILTER_ROW_HEIGHT` —
// the same number the sidebar's name filter and the Read Aloud proxy field are centred in. It used
// to be a pane-local 34 while the sidebar's row was 36, and the two fields, drawn by one function,
// sat one pixel apart. A height that belongs to a shared control does not live in a module that
// owns only one of the three surfaces.

/// Height of the mode-switcher strip at the bottom of the pane.
pub const RIGHT_PANE_SWITCHER_HEIGHT: f32 = 32.0;
/// Box of one mode-switch button. This is the sidebar toolbar's create/follow control size, which is
/// what the switcher is meant to match.
pub const RIGHT_PANE_SWITCH_SIZE: f32 = 26.0;
/// Icon size inside a mode-switch button.
pub const RIGHT_PANE_SWITCH_ICON: f32 = 15.0;
/// Height of one outline row, also the virtual list's row height.
pub const RIGHT_PANE_ROW_HEIGHT: f32 = 24.0;
/// Left padding of a level-1 outline row.
pub const RIGHT_PANE_INDENT_BASE: f32 = 10.0;
/// Horizontal step per heading level.
pub const RIGHT_PANE_INDENT_STEP: f32 = 12.0;

/// The content one mode contributes, resolved by the window before the pane frame is built.
///
/// A mode produces exactly one of these; the pane then owns how it is framed. Adding a mode means
/// adding a variant here and an arm in the window's body dispatch — no new pane, no new settings
/// field, no new persistence path.
#[derive(Clone)]
pub enum RightPaneContent {
    /// Headings of the active note, in document order.
    Outline {
        headings: Arc<[OutlineHeading]>,
        /// Index of the heading the caret currently sits in, for the anchor highlight.
        active: Option<usize>,
    },
    /// The open tabs, as a vertical list (iteration 87, item 9).
    ///
    /// It carries **no rows**, and that is the point: the rows are the vault's tabs, read at paint
    /// time, so a tab opened, closed, renamed, locked, recoloured or reordered anywhere else is
    /// already in this list on the next frame. Copying them into a content struct would be a second
    /// snapshot to keep in step with the first.
    Tabs,
    /// Nothing to show, with the reason to display.
    Empty(&'static str),
}

/// Left padding of an outline row, so nesting is readable without tree affordances.
#[must_use]
pub fn outline_row_indent(level: u8) -> f32 {
    let level = level.clamp(1, 6);
    RIGHT_PANE_INDENT_BASE + f32::from(level - 1) * RIGHT_PANE_INDENT_STEP
}

/// Width the pane should have after a drag of `dx` logical pixels.
///
/// A leftward drag (`dx < 0`) grows the pane, because the pane is docked to the right edge. The
/// result is clamped to the same independent range the settings enforce, so a drag can never store a
/// width that `AppSettings::normalize` would silently change on the next load.
///
/// The drag is expressed as a delta rather than as an absolute pointer position: `MouseMoveEvent`
/// carries no window size (`gpui-pre-0.3.9/src/interactive.rs`), and a right-docked pane's width is
/// `window_width - pointer_x`. The left sidebar can use an absolute x because its origin is the
/// window's left edge; this pane cannot, so `begin_right_pane_resize` captures the pointer and the
/// width and the arithmetic here is relative to that capture.
#[must_use]
pub fn width_after_drag(start_width: f32, dx: f32) -> f32 {
    (start_width - dx).clamp(RIGHT_PANE_MIN_WIDTH, RIGHT_PANE_MAX_WIDTH)
}

/// Icon for one pane mode.
#[must_use]
pub fn mode_icon(mode: RightPaneMode) -> &'static str {
    match mode {
        RightPaneMode::Outline => icons::OUTLINE,
        RightPaneMode::Tabs => icons::TABS_VERTICAL,
    }
}

/// Element id of one mode's switcher button.
///
/// Static strings rather than a formatted id: GPUI keys element state by id, and an id built per
/// frame from a format string is both an allocation and a chance for two modes to collide.
#[must_use]
pub fn mode_button_id(mode: RightPaneMode) -> &'static str {
    match mode {
        RightPaneMode::Outline => "right-pane-mode-outline",
        RightPaneMode::Tabs => "right-pane-mode-tabs",
    }
}

/// Whether the outline keeps the caret's heading in view.
///
/// A constant rather than a preference, and deliberately not a control: following the caret is what
/// an outline *is*, not a mode the reader enters. The switcher strip is the pane's chrome and will
/// host the controls of the modes that come after this one; a per-mode on/off switch there would
/// make one mode's reading behaviour look like a pane-level choice, and the strip is not where a
/// "keep my heading visible" decision belongs. Kept named so the behaviour is one greppable
/// decision instead of a literal buried in a branch.
pub const OUTLINE_FOLLOWS_CARET: bool = true;

/// Why the pane has nothing to show for `mode`.
#[must_use]
pub fn empty_message(mode: RightPaneMode) -> &'static str {
    match mode {
        RightPaneMode::Outline => tr("No headings in this note"),
        // A statement about the *shell*, not about the filter: the list is empty only when nothing
        // is open, and a filter that excluded every row is answered by the list itself rather than by
        // a message claiming there are no tabs.
        RightPaneMode::Tabs => tr("No open tabs"),
    }
}

/// The "nothing to show" body, shared by every mode so an empty pane still looks like the pane.
///
/// `text_size` is passed in rather than computed here because it has to be the settings-derived
/// `ui_text_px` value: heights use `rems`, which scales with the interface zoom automatically, and a
/// literal `px` text size would be the one part of the pane that does not.
#[must_use]
pub fn message_body(text: &'static str, text_size: Pixels) -> Div {
    div()
        .flex_1()
        .min_h(rems(0.0 / 16.0))
        .px_3()
        .pt_3()
        .text_size(text_size)
        .text_color(shell::TEXT_MUTED.with_alpha(0.8))
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_indent_grows_per_level_and_stops_at_six() {
        assert_eq!(outline_row_indent(1), RIGHT_PANE_INDENT_BASE);
        assert_eq!(
            outline_row_indent(2),
            RIGHT_PANE_INDENT_BASE + RIGHT_PANE_INDENT_STEP
        );
        // Levels beyond six (and zero, from a hand-written caller) must not produce an unbounded or
        // negative padding: `outline_headings` only ever emits 1..=6.
        assert_eq!(outline_row_indent(6), outline_row_indent(9));
        assert_eq!(outline_row_indent(0), outline_row_indent(1));
    }

    #[test]
    fn width_after_drag_clamps_and_grows_on_a_leftward_drag() {
        let start = RIGHT_PANE_MIN_WIDTH + 40.0;
        assert_eq!(width_after_drag(start, 0.0), start);
        // Dragging left widens the pane; dragging right narrows it.
        assert_eq!(width_after_drag(start, -20.0), start + 20.0);
        assert_eq!(width_after_drag(start, 20.0), start - 20.0);
        assert_eq!(width_after_drag(start, 10_000.0), RIGHT_PANE_MIN_WIDTH);
        assert_eq!(width_after_drag(start, -10_000.0), RIGHT_PANE_MAX_WIDTH);
    }

    #[test]
    fn every_mode_has_an_icon_an_id_and_an_empty_message() {
        for mode in RightPaneMode::ALL {
            assert!(!mode_icon(*mode).is_empty(), "{mode:?} has no icon");
            assert!(!mode_button_id(*mode).is_empty(), "{mode:?} has no id");
            assert!(
                !empty_message(*mode).is_empty(),
                "{mode:?} has no empty message"
            );
        }
    }

    #[test]
    fn mode_button_ids_are_unique() {
        let mut ids = RightPaneMode::ALL
            .iter()
            .map(|mode| mode_button_id(*mode))
            .collect::<Vec<_>>();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "two modes share a switcher button id");
    }
}
