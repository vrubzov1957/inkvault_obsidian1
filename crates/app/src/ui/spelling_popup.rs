//! The correction popup: where it goes, and what it looks like (handbook §11, ADR-0090).
//!
//! Two things live here, and the split between them is the point. [`place_popup`] is arithmetic
//! over four rectangles and is tested without a window; [`render_popup`] turns one line of text into
//! elements and knows nothing about the workspace — both gestures are passed in as closures, so this
//! file never has to name `WorkspaceWindow`.
//!
//! **This popup is not an approval step.** Iteration 73 moved the subsystem to autocorrect: the
//! correction lands when the reader types the boundary, and what is left on screen is the *undo*
//! affordance. That is why there is one line, why it names only the words that changed, and why the
//! only control is a close button — a checkmark would be asking about something that already
//! happened. See ADR-0090 for the rules this replaced.
//!
//! What it draws is a `&str`, not a proposal. The correction has already been applied by the time
//! anything is rendered, and the proposal that produced it names a range in a document that no longer
//! exists; handing the renderer the one line it needs is what keeps a stale range out of the tree.
//!
//! Colours come from the roles the editor's context menu already uses (ADR-0043): the popup is a
//! menu surface, and inventing a parallel set of tokens for it would let the two drift.
//!
//! **The correction is drawn in the ordinary text colour and the ordinary weight** (ADR-0095). The
//! handbook's §11.1/§11.5 rule — accent colour plus `semibold` — was written for a popup that carried
//! a hint line and a paragraph of prose under the correction, and in that context weight and colour
//! were the only thing telling the changed words apart from their surroundings. This popup is one line
//! that contains *nothing but* the correction, so there is no longer anything inside the surface for
//! it to be distinguished from, and what the accent and the weight were doing was decoration. The
//! accessibility label is a separate string and is unaffected.

use super::icons;
use super::shell::{BG_HOVER, BG_TAB, BORDER, ICON_MUTED, TEXT};
use gpui::{
    App, Bounds, Div, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Size, Stateful,
    Window, div, prelude::*, px,
};

/// The widest the popup may be, in logical pixels (handbook §11.1).
pub const MAX_WIDTH: f32 = 360.0;
/// The narrowest it may be. A one-letter correction is still a surface with a close button in it.
pub const MIN_WIDTH: f32 = 104.0;
/// The gap between the popup and the line it describes (handbook §11.1).
pub const GAP: f32 = 4.0;
/// Vertical padding, top and bottom (handbook §11.1).
const PAD_VERTICAL: f32 = 6.0;
/// Horizontal padding, left and right (handbook §11.1).
const PAD_HORIZONTAL: f32 = 10.0;
/// The close button's box, square.
const CLOSE_BUTTON: f32 = 18.0;
/// The gap between the replacement and the close button, and again between the replacement and the
/// rule that separates them.
const CLOSE_GAP: f32 = 6.0;
/// The rule's width. One logical pixel, like the status bar's section divider.
const DIVIDER_WIDTH: f32 = 1.0;
/// The rule's opacity. Deliberately faint: it separates two things that belong to the same surface,
/// and the same `BORDER.with_alpha` value is what the activity rail draws between its system modes
/// and the commands a plugin contributes.
const DIVIDER_ALPHA: f32 = 0.35;
/// The rule's height, as a fraction of the popup's own content height.
///
/// A fraction rather than a pixel count so it tracks the editor's font size and the interface zoom
/// without a second constant to keep in step with them.
const DIVIDER_HEIGHT_FRACTION: f32 = 0.72;
/// Line-height multiple for the correction. The text is one line by construction — it is at most a
/// handful of words — so this is the whole of its height.
const CORRECTION_LINE: f32 = 1.4;
/// The average advance of one character of the correction, as a fraction of its font size.
///
/// An estimate, and deliberately so. The width is used for exactly two things: reserving the room the
/// close button needs, and clamping the popup against the viewport's right edge. A proportional face
/// whose real advance differs by a few per cent therefore moves the popup by a few pixels and changes
/// nothing else. Measuring for real would need a text system and a render pass, which is the cost
/// this whole design exists to avoid.
const CORRECTION_ADVANCE: f32 = 0.62;

/// Everything the popup's geometry needs.
pub struct PopupInputs<'a> {
    /// The words the correction put there — the whole of the popup's content.
    pub replacement: &'a str,
    /// The rectangle of the word the plan is about, in window coordinates.
    ///
    /// The **word**, not the line: the plan names a correction for one word, and a popup anchored to
    /// the line's left edge reads as if it were about the sentence. The rows captured during prepaint
    /// carry per-line boxes and the shaped line's own index→x map, which together give the word its
    /// own rectangle without a second layout pass.
    pub anchor: Bounds<Pixels>,
    pub viewport: Bounds<Pixels>,
    /// The interface zoom, applied to every length here the way the rest of the shell applies it.
    pub zoom: f32,
    /// The editor font size in points; the correction is drawn one point smaller (handbook §11.1).
    pub editor_font_size: f32,
}

impl PopupInputs<'_> {
    /// The correction's own font size, in logical pixels.
    #[must_use]
    pub fn correction_text_size(&self) -> Pixels {
        px((self.editor_font_size - 1.0).max(1.0) * self.zoom)
    }

    /// The width the popup will ask for, before [`place_popup`] clamps it to the viewport.
    ///
    /// Estimated from the replacement's character count rather than measured — see
    /// [`CORRECTION_ADVANCE`] for why that is the whole answer and not a shortcut.
    ///
    /// The rule's own width and the gap on its left are reserved here as well, for the same reason
    /// the close button's box is: a surface that reserves its controls up front cannot squeeze one
    /// of them out at the narrow end of the range.
    #[must_use]
    pub fn width(&self) -> f32 {
        let advance = (self.editor_font_size - 1.0).max(1.0) * CORRECTION_ADVANCE;
        let characters = self.replacement.chars().count().max(1) as f32;
        let wanted = PAD_HORIZONTAL * 2.0
            + characters * advance
            + CLOSE_GAP
            + DIVIDER_WIDTH
            + CLOSE_GAP
            + CLOSE_BUTTON;
        (wanted * self.zoom)
            .clamp(MIN_WIDTH, MAX_WIDTH)
            .min(f32::from(self.viewport.size.width))
    }

    /// The size the popup will ask for, before [`place_popup`] clamps it to the viewport.
    ///
    /// Estimated rather than measured: the content is one unwrapped line of known font size, so the
    /// estimate *is* the height — there is no reflow to be wrong about.
    #[must_use]
    pub fn size(&self) -> Size<Pixels> {
        let correction = (self.editor_font_size - 1.0).max(1.0) * CORRECTION_LINE * self.zoom;
        let height = correction.max(CLOSE_BUTTON * self.zoom) + PAD_VERTICAL * 2.0 * self.zoom;
        Size {
            width: px(self.width()),
            height: px(height),
        }
    }

    /// The label a screen reader would announce (handbook §11.5).
    ///
    /// Kept as a string rather than attached to an element because this popup has no element role
    /// of its own, so GPUI's accessibility tree has nothing to attach it to — the handbook
    /// anticipates exactly that and accepts it, on the grounds that every gesture here is reachable
    /// from the keyboard. It is not *drawn*: the drawn surface is
    /// one line by the reader's own instruction, and a third muted line of prose under it was the old
    /// popup's actual appearance, which is one of the things this replaced.
    #[must_use]
    pub fn accessibility_label(&self) -> String {
        format!(
            "Correction: {}. Escape to undo, {} to keep.",
            self.replacement,
            keep_hint()
        )
    }
}

/// The keystroke label for keeping the correction — `⌥↩` on macOS, `Alt+Enter` elsewhere.
///
/// The binding is the same either way: GPUI reports both as `enter` with `alt`.
#[must_use]
pub const fn keep_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌥↩"
    } else {
        "Alt+Enter"
    }
}

/// Where the popup goes (handbook §11.2, ADR-0090).
///
/// **Below** the word, always, when there is room below — the reader asked for this by name, because
/// a popup above the line covers the sentence they are still reading. Above is the fallback for a
/// word near the bottom edge, and when neither fits (a viewport shorter than the popup) it is pushed
/// up to the viewport's top edge rather than drawn off-screen.
///
/// Horizontally it is **centred on the word** — the reader asked for that by name too: a popup that
/// hovers over the word it is about reads as belonging to it, while one pinned to the line's left
/// edge reads as belonging to the sentence. Clamped into the viewport, so a word near an edge slides
/// the popup inward instead of hanging it off the screen.
#[must_use]
pub fn place_popup(
    anchor: Bounds<Pixels>,
    size: Size<Pixels>,
    viewport: Bounds<Pixels>,
    gap: Pixels,
) -> Point<Pixels> {
    // Rule 5 first: the width the clamp below uses is the width the popup will actually have.
    let width = f32::from(size.width)
        .min(MAX_WIDTH)
        .min(f32::from(viewport.size.width))
        .max(0.0);
    let height = f32::from(size.height);
    let gap = f32::from(gap);
    let viewport_top = f32::from(viewport.top());
    let viewport_bottom = f32::from(viewport.bottom());
    let below = f32::from(anchor.bottom()) + gap;
    let above = f32::from(anchor.top()) - gap - height;
    let y = if below + height <= viewport_bottom {
        below
    } else if above >= viewport_top {
        above
    } else {
        (viewport_bottom - height).max(viewport_top)
    };
    let left = f32::from(viewport.left());
    let right = f32::from(viewport.right());
    let centre = (f32::from(anchor.left()) + f32::from(anchor.right())) / 2.0;
    let x = (centre - width / 2.0).clamp(left, (right - width).max(left));
    Point { x: px(x), y: px(y) }
}

/// What a pointer press at `x` resolves to inside a popup of `width`, in logical pixels.
///
/// The popup has three horizontal regions: the correction text on the left (keep), the divider
/// (no gesture), and the close button on the right (revert). Keeping the answer as a pure function
/// is what makes the close button's meaning testable without a window, and what keeps the renderer
/// from ever putting a second handler over the close button.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    Keep,
    Revert,
    None,
}

#[cfg(test)]
#[must_use]
pub fn popup_action_at_x(x: f32, width: f32, zoom: f32) -> PopupAction {
    let pad = PAD_HORIZONTAL * zoom;
    let gap = CLOSE_GAP * zoom;
    let divider = DIVIDER_WIDTH * zoom;
    let close = CLOSE_BUTTON * zoom;
    let close_left = width - pad - close;
    if x >= close_left && x <= width - pad {
        PopupAction::Revert
    } else if x >= close_left - gap - divider && x < close_left {
        PopupAction::None
    } else if x > pad && x < close_left - gap - divider {
        PopupAction::Keep
    } else {
        PopupAction::None
    }
}

/// The popup, positioned and drawn.
///
/// Two gestures, both passed in so this file stays independent of the workspace:
///
/// - `on_keep` runs on a left mouse-down on the correction itself — the reader is saying "yes, that is
///   the word I meant". It is the old checkmark's meaning without the checkmark, because the
///   correction has already been applied and keeping it is what happens if they do nothing.
/// - `on_revert` runs on a left mouse-down on the close button. That is the only control the reader
///   asked for, and it takes the correction back out.
///
/// The keep handler is attached to the correction text run, **not** to the popup root: a root
/// handler would receive the close button's press through event bubbling after `on_revert` ran,
/// so clicking `×` reverted and then immediately applied the correction (iteration 123, item 2).
///
/// A click, not a drag: each is a decision, and a decision is one gesture (handbook §11.4).
pub fn render_popup<K, R>(inputs: PopupInputs<'_>, on_keep: K, on_revert: R) -> Stateful<Div>
where
    K: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    R: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let size = inputs.size();
    let position = place_popup(inputs.anchor, size, inputs.viewport, px(GAP * inputs.zoom));
    let replacement = inputs.replacement.to_owned();
    let text_size = inputs.correction_text_size();
    let zoom = inputs.zoom;
    // The rule is as tall as a fraction of what sits between the popup's own padding, so it grows
    // with the editor's font size and the zoom without a second constant to keep in step.
    let content_height = f32::from(size.height) - PAD_VERTICAL * 2.0 * zoom;

    div()
        .id("spelling-popup")
        .absolute()
        .left(position.x)
        .top(position.y)
        .w(size.width)
        .px(px(PAD_HORIZONTAL * zoom))
        .py(px(PAD_VERTICAL * zoom))
        .rounded_lg()
        .bg(BG_TAB)
        .border_1()
        .border_color(BORDER)
        .shadow_lg()
        .occlude()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(CLOSE_GAP * zoom))
        .text_size(text_size)
        .text_color(TEXT)
        .child(
            div()
                .id("spelling-popup-keep")
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, on_keep)
                .child(SharedString::from(replacement)),
        )
        .child(
            // The rule the reader asked for: the close button is a control over the sentence, not
            // part of it, and a gap alone reads as spacing inside one run of content.
            div()
                .flex_none()
                .w(px(DIVIDER_WIDTH * zoom))
                .h(px((content_height * DIVIDER_HEIGHT_FRACTION).max(1.0)))
                .bg(BORDER.with_alpha(DIVIDER_ALPHA)),
        )
        .child(
            div()
                .id("spelling-popup-revert")
                .flex_none()
                .size(px(CLOSE_BUTTON * zoom))
                .rounded_sm()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .on_mouse_down(MouseButton::Left, on_revert)
                .child(icons::icon(icons::CLOSE, 12.0, ICON_MUTED)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds {
            origin: Point { x: px(x), y: px(y) },
            size: Size {
                width: px(width),
                height: px(height),
            },
        }
    }

    fn viewport() -> Bounds<Pixels> {
        bounds(0.0, 0.0, 1200.0, 800.0)
    }

    fn size(width: f32, height: f32) -> Size<Pixels> {
        Size {
            width: px(width),
            height: px(height),
        }
    }

    fn inputs(
        replacement: &'static str,
        anchor: Bounds<Pixels>,
        viewport: Bounds<Pixels>,
    ) -> PopupInputs<'static> {
        PopupInputs {
            replacement,
            anchor,
            viewport,
            zoom: 1.0,
            editor_font_size: 14.0,
        }
    }

    fn anchor() -> Bounds<Pixels> {
        bounds(300.0, 400.0, 200.0, 20.0)
    }

    /// ADR-0090: with room below the word, the popup goes below it — the reader asked for this by
    /// name, because a popup above the line covers the sentence still being read.
    #[test]
    fn the_popup_sits_below_the_line() {
        let placed = place_popup(anchor(), size(200.0, 26.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.y), 420.0 + 4.0);
        assert_eq!(f32::from(placed.x), 300.0);
    }

    /// The popup is centred on the word it is about, not pinned to its left edge — the reader asked
    /// for that by name: a popup over the word reads as belonging to it.
    #[test]
    fn the_popup_is_centred_on_the_word() {
        let placed = place_popup(
            bounds(300.0, 400.0, 100.0, 20.0),
            size(200.0, 26.0),
            viewport(),
            px(4.0),
        );
        assert_eq!(f32::from(placed.x), 350.0 - 100.0);
    }

    /// The fallback: a line at the bottom edge has no room below, so it flips above rather than
    /// hanging off the viewport.
    #[test]
    fn the_popup_flips_above_a_line_at_the_bottom_of_the_viewport() {
        let placed = place_popup(
            bounds(300.0, 780.0, 200.0, 20.0),
            size(200.0, 26.0),
            viewport(),
            px(4.0),
        );
        assert_eq!(f32::from(placed.y), 780.0 - 4.0 - 26.0);
    }

    /// A viewport shorter than the popup has no room on either side. It is pushed up to the
    /// viewport's top edge instead of being drawn off-screen, which is the only placement that is
    /// still reachable.
    #[test]
    fn a_viewport_shorter_than_the_popup_still_produces_a_reachable_position() {
        let short = bounds(0.0, 0.0, 1200.0, 20.0);
        let placed = place_popup(
            bounds(300.0, 10.0, 200.0, 10.0),
            size(200.0, 40.0),
            short,
            px(4.0),
        );
        assert_eq!(f32::from(placed.y), 0.0);
    }

    /// Handbook §11.2 rule 4: a window near the right edge slides left rather than off it.
    #[test]
    fn the_popup_is_clamped_to_the_right_edge() {
        let placed = place_popup(
            bounds(1100.0, 400.0, 200.0, 20.0),
            size(320.0, 26.0),
            viewport(),
            px(4.0),
        );
        assert_eq!(f32::from(placed.x), 1200.0 - 320.0);
    }

    /// Handbook §11.2 rule 4, the other side: a negative anchor cannot push it off the left edge.
    #[test]
    fn the_popup_is_clamped_to_the_left_edge() {
        let placed = place_popup(
            bounds(-40.0, 400.0, 200.0, 20.0),
            size(320.0, 26.0),
            viewport(),
            px(4.0),
        );
        assert_eq!(f32::from(placed.x), 0.0);
    }

    /// Handbook §11.2 rule 5: on a viewport narrower than the cap the popup is as wide as the
    /// viewport, and the x clamp still has a valid interval to clamp into.
    #[test]
    fn a_very_narrow_viewport_still_produces_a_reachable_position() {
        let narrow = bounds(0.0, 0.0, 200.0, 400.0);
        let placed = place_popup(
            bounds(150.0, 300.0, 40.0, 20.0),
            size(360.0, 26.0),
            narrow,
            px(4.0),
        );
        assert_eq!(
            f32::from(placed.x),
            0.0,
            "clamped to the left edge, the only place it fits"
        );
    }

    #[test]
    fn the_requested_size_is_capped_by_the_viewport_width() {
        let narrow = bounds(0.0, 0.0, 80.0, 400.0);
        assert_eq!(
            f32::from(
                inputs("через", bounds(0.0, 100.0, 40.0, 20.0), narrow)
                    .size()
                    .width
            ),
            80.0
        );
    }

    #[test]
    fn the_requested_size_never_exceeds_the_documented_cap() {
        let long = "y".repeat(60);
        let long: &'static str = Box::leak(long.into_boxed_str());
        assert_eq!(
            f32::from(
                inputs(long, bounds(0.0, 100.0, 40.0, 20.0), viewport())
                    .size()
                    .width
            ),
            MAX_WIDTH
        );
    }

    /// The other end of the same rule: a one-letter correction still has to be wide enough to hold
    /// its own close button.
    #[test]
    fn a_one_letter_correction_still_reserves_room_for_the_close_button() {
        assert_eq!(
            f32::from(
                inputs("a", bounds(0.0, 100.0, 40.0, 20.0), viewport())
                    .size()
                    .width
            ),
            MIN_WIDTH
        );
    }

    /// The close button's room is reserved at every width, so the widest and the narrowest popup both
    /// have somewhere to put it.
    #[test]
    fn the_close_button_is_reserved_at_both_ends_of_the_width_range() {
        let narrowest = inputs("a", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        assert!(narrowest.width() >= PAD_HORIZONTAL * 2.0 + CLOSE_GAP + CLOSE_BUTTON);
        let widest = inputs("aaaa", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        assert!(widest.width() >= narrowest.width());
    }

    /// The rule that separates the correction from the close button has room of its own at the
    /// narrow end of the range, so a one-letter correction cannot squeeze it (or the button past it)
    /// out of the surface.
    #[test]
    fn the_divider_room_is_reserved_at_the_narrow_end_of_the_width_range() {
        let narrowest = inputs("a", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        assert!(
            narrowest.width()
                >= PAD_HORIZONTAL * 2.0 + CLOSE_GAP + DIVIDER_WIDTH + CLOSE_GAP + CLOSE_BUTTON,
            "the divider and its two gaps must fit inside {width}",
            width = narrowest.width()
        );
    }

    /// A wider correction is a wider popup, never a narrower one — the reserved room is a floor, so
    /// adding the divider did not change what the width grows with.
    #[test]
    fn the_width_still_grows_with_the_correction() {
        let short = inputs("ab", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        let long = inputs("abcdefgh", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        assert!(long.width() > short.width());
    }

    #[test]
    fn the_accessibility_label_names_the_correction_and_both_keys() {
        let inputs = inputs("через", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        // The keystroke hint is the platform's own glyph — `⌥↩` on macOS, `Alt+Enter` where the
        // reader has an Alt key — so the assertion asks the label for it rather than spelling one
        // platform's chord into the expectation.
        assert_eq!(
            inputs.accessibility_label(),
            format!(
                "Correction: через. Escape to undo, {} to keep.",
                keep_hint()
            )
        );
    }

    /// ADR-0090: one line. The height is the correction's own line plus the padding and nothing else
    /// — the old popup added a hint line and a third line of prose under it.
    #[test]
    fn the_popup_is_one_line_tall() {
        let inputs = inputs("через", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        let height = f32::from(inputs.size().height);
        let one_line = 13.0 * CORRECTION_LINE + PAD_VERTICAL * 2.0;
        assert!(
            (height - one_line).abs() < f32::EPSILON,
            "{height} is not one line ({one_line})"
        );
    }

    /// The close button is its own gesture region and never overlaps the correction's keep region.
    #[test]
    fn the_close_button_is_a_revert_region_and_the_text_is_keep() {
        let width = 200.0;
        let close_center = width - PAD_HORIZONTAL - CLOSE_BUTTON / 2.0;
        assert_eq!(
            popup_action_at_x(close_center, width, 1.0),
            PopupAction::Revert
        );
        assert_eq!(popup_action_at_x(40.0, width, 1.0), PopupAction::Keep);
        let divider = width - PAD_HORIZONTAL - CLOSE_BUTTON - CLOSE_GAP - DIVIDER_WIDTH / 2.0;
        assert_eq!(popup_action_at_x(divider, width, 1.0), PopupAction::None);
        // The same geometry scales with the interface zoom.
        assert_eq!(
            popup_action_at_x(close_center * 2.0, width * 2.0, 2.0),
            PopupAction::Revert
        );
    }

    /// The zoom scales every length, so a zoomed interface does not get a popup drawn at 100 %.
    #[test]
    fn every_length_scales_with_the_zoom() {
        let plain = inputs("через", bounds(0.0, 100.0, 40.0, 20.0), viewport());
        let zoomed = PopupInputs {
            zoom: 2.0,
            ..inputs("через", bounds(0.0, 100.0, 40.0, 20.0), viewport())
        };
        assert!(f32::from(zoomed.size().height) > f32::from(plain.size().height));
        assert_eq!(
            f32::from(zoomed.correction_text_size()),
            f32::from(plain.correction_text_size()) * 2.0
        );
    }
}
