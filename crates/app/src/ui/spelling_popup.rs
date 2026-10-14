//! The correction popup: where it goes, and what it looks like (handbook §11).
//!
//! Two things live here, and the split between them is the point. [`place_popup`] is arithmetic
//! over four rectangles and is tested without a window; [`render_popup`] turns a proposal into
//! elements and knows nothing about the workspace — the accept gesture is passed in as a closure,
//! so this file never has to name `WorkspaceWindow`.
//!
//! Colours come from the roles the editor's context menu already uses (ADR-0043): the popup is a
//! menu surface, and inventing a parallel set of tokens for it would let the two drift. The one
//! thing the popup needs that the menu does not is "these words changed", and that is expressed
//! with the accent role **and** a heavier weight, so the change survives a monochrome screenshot
//! and a colour-blind reader (handbook §11.5).

use super::shell::{ACCENT, BG_TAB, BORDER, TEXT, TEXT_MUTED};
use gpui::{
    App, Bounds, Div, FontWeight, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Size,
    Stateful, Window, div, prelude::*, px,
};
use inkvault_core::spelling::SpellingProposal;

/// The widest the popup may be, in logical pixels (handbook §11.1).
pub const MAX_WIDTH: f32 = 360.0;
/// The gap between the popup and the line it describes (handbook §11.1).
pub const GAP: f32 = 4.0;
/// Vertical padding, top and bottom (handbook §11.1).
const PAD_VERTICAL: f32 = 6.0;
/// Horizontal padding, left and right (handbook §11.1).
const PAD_HORIZONTAL: f32 = 10.0;
/// The hint line's size, before the interface scale (handbook §11.1).
const HINT_TEXT_BASE: f32 = 11.0;
/// The hint line's own height budget.
const HINT_LINE: f32 = 16.0;
/// Line-height multiple for the correction itself. The text is one line by construction — the
/// window is at most 256 bytes and a wrap is forbidden — so this is the whole of its height.
const CORRECTION_LINE: f32 = 1.4;

/// Everything the popup's geometry needs.
pub struct PopupInputs<'a> {
    pub proposal: &'a SpellingProposal,
    /// The rectangle of the visual line the window sits on, in window coordinates.
    pub anchor: Bounds<Pixels>,
    pub viewport: Bounds<Pixels>,
    /// The interface zoom, applied to every length here the way the rest of the shell applies it.
    pub zoom: f32,
    /// The editor font size in points; the correction is drawn one point smaller (handbook §11.1).
    pub editor_font_size: f32,
    /// The keystroke label for this platform — `⌥↩` on macOS, `Alt+Enter` elsewhere.
    pub accept_hint: &'a str,
}

impl PopupInputs<'_> {
    /// The size the popup will ask for, before [`place_popup`] clamps it to the viewport.
    ///
    /// Estimated rather than measured: the content is one unwrapped line of known font size plus
    /// one line of known size, so the estimate *is* the height — there is no reflow to be wrong
    /// about. Measuring would need a text system and a render pass, which is exactly the cost this
    /// design avoids.
    #[must_use]
    pub fn size(&self) -> Size<Pixels> {
        let width = (MAX_WIDTH * self.zoom).min(f32::from(self.viewport.size.width));
        let correction = (self.editor_font_size - 1.0).max(1.0) * CORRECTION_LINE * self.zoom;
        let height = correction + HINT_LINE * self.zoom + PAD_VERTICAL * 2.0 * self.zoom;
        Size {
            width: px(width),
            height: px(height),
        }
    }

    /// The correction text, in the editor's own size minus one point.
    #[must_use]
    pub fn correction_text_size(&self) -> Pixels {
        px((self.editor_font_size - 1.0).max(1.0) * self.zoom)
    }

    /// The hint line's size, scaled by the interface font size.
    #[must_use]
    pub fn hint_text_size(&self) -> Pixels {
        px(HINT_TEXT_BASE * self.zoom)
    }

    /// The hint line, e.g. `⌥↩ to accept · Esc to dismiss`.
    #[must_use]
    pub fn hint(&self) -> String {
        format!("{} to accept · Esc to dismiss", self.accept_hint)
    }

    /// The label a screen reader announces (handbook §11.5).
    #[must_use]
    pub fn accessibility_label(&self) -> String {
        format!("Correction: {}. {}", self.proposal.corrected, self.hint())
    }

    /// The correction split into the pieces it is drawn from: unchanged text, and changed words.
    ///
    /// Built from `original` plus the change list rather than from `corrected` alone, because only
    /// the change list says *which* words moved. Ranges are absolute; the proposal's window is the
    /// origin they are measured against.
    #[must_use]
    pub fn segments(&self) -> Vec<(bool, &str)> {
        let original = self.proposal.original.as_str();
        let base = self.proposal.window.start.0;
        let mut segments = Vec::with_capacity(self.proposal.changes.len() * 2 + 1);
        let mut at = 0usize;
        for change in &self.proposal.changes {
            let start = change.range.start.0.saturating_sub(base);
            let end = change.range.end.0.saturating_sub(base);
            if start > at
                && let Some(unchanged) = original.get(at..start)
            {
                segments.push((false, unchanged));
            }
            segments.push((true, change.to.as_str()));
            at = end;
        }
        if let Some(tail) = original.get(at..) {
            segments.push((false, tail));
        }
        segments
    }
}

/// Where the popup goes (handbook §11.2).
///
/// Above the line when there is room for the whole popup above it, below otherwise — never
/// straddling it, because a popup that covers the words it is correcting is a popup the reader
/// cannot check. Horizontally it follows the line's left edge and is clamped into the viewport, so a
/// window near the right edge slides left instead of hanging off it.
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
    let anchor_top = f32::from(anchor.top());
    let viewport_top = f32::from(viewport.top());
    let y = if anchor_top - gap - height >= viewport_top {
        anchor_top - gap - height
    } else {
        f32::from(anchor.bottom()) + gap
    };
    let left = f32::from(viewport.left());
    let right = f32::from(viewport.right());
    let x = f32::from(anchor.left()).clamp(left, (right - width).max(left));
    Point { x: px(x), y: px(y) }
}

/// The popup, positioned and drawn.
///
/// `on_accept` runs on a left mouse-down anywhere inside the popup. A click, not a drag: the popup
/// is a decision, and a decision is one gesture (handbook §11.4). The listener is passed in rather
/// than reached for so that this file stays independent of the workspace.
pub fn render_popup<F>(inputs: PopupInputs<'_>, on_accept: F) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let size = inputs.size();
    let position = place_popup(inputs.anchor, size, inputs.viewport, px(GAP * inputs.zoom));
    let label = inputs.accessibility_label();
    let hint = inputs.hint();
    let text_size = inputs.correction_text_size();
    let hint_size = inputs.hint_text_size();
    let zoom = inputs.zoom;

    let mut correction = div().flex().flex_row().items_center().overflow_hidden();
    for (changed, text) in inputs.segments() {
        correction = correction.child(if changed {
            div()
                .text_color(ACCENT)
                .font_weight(FontWeight::SEMIBOLD)
                .child(SharedString::from(text.to_owned()))
        } else {
            div().child(SharedString::from(text.to_owned()))
        });
    }

    div()
        .id("spelling-popup")
        .absolute()
        .left(position.x)
        .top(position.y)
        .w(size.width)
        .px(px(PAD_HORIZONTAL * zoom))
        .py(px(PAD_VERTICAL * zoom))
        .rounded_md()
        .bg(BG_TAB)
        .border_1()
        .border_color(BORDER)
        .shadow_lg()
        .occlude()
        .text_size(text_size)
        .text_color(TEXT)
        .on_mouse_down(MouseButton::Left, on_accept)
        .child(correction)
        .child(
            div()
                .text_size(hint_size)
                .text_color(TEXT_MUTED)
                .child(SharedString::from(hint)),
        )
        .child(
            // The label is attached rather than drawn. GPUI 0.2.2 has no static-message role, and
            // handbook §11.5 accepts that because every gesture here is reachable from the
            // keyboard; keeping the string in the tree is what makes it available the day the role
            // exists.
            div()
                .text_size(hint_size)
                .text_color(TEXT_MUTED)
                .child(SharedString::from(label)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::SourceOffset;
    use inkvault_core::spelling::{EditKind, TokenChange};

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

    /// The handbook's §7.1 window and §5.1 correction, with the offsets the sentence really has:
    /// «Я использую json через тчерез» puts the window at byte 27 (`json` is another script, so it
    /// breaks the window) and the changed word at 38.
    ///
    /// The window is two tokens on purpose. A one-token window could not tell "the whole window is
    /// drawn" apart from "only the changed word is drawn", which is the thing the test below is
    /// about — and this fixture's first version was exactly that: a single token whose offsets were
    /// invented rather than counted, which is how it came to disagree with its own `original`.
    fn proposal() -> SpellingProposal {
        SpellingProposal {
            window: SourceOffset(27)..SourceOffset(50),
            original: "через тчерез".into(),
            corrected: "через через".into(),
            changes: vec![TokenChange {
                range: SourceOffset(38)..SourceOffset(50),
                from: "тчерез".into(),
                to: "через".into(),
                score_permille: 900,
                edit: EditKind::Other,
            }],
        }
    }

    fn inputs(anchor: Bounds<Pixels>, viewport: Bounds<Pixels>) -> PopupInputs<'static> {
        PopupInputs {
            proposal: Box::leak(Box::new(proposal())),
            anchor,
            viewport,
            zoom: 1.0,
            editor_font_size: 14.0,
            accept_hint: "⌥↩",
        }
    }

    /// Handbook §11.2 rule 2: with room above, the popup sits above the line.
    #[test]
    fn the_popup_sits_above_the_line_when_there_is_room() {
        let anchor = bounds(300.0, 400.0, 200.0, 20.0);
        let placed = place_popup(anchor, size(320.0, 60.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.y), 400.0 - 4.0 - 60.0);
        assert_eq!(f32::from(placed.x), 300.0);
    }

    /// Handbook §11.2 rule 3: at the top edge there is no room, so it flips below.
    #[test]
    fn the_popup_flips_below_a_line_at_the_top_of_the_viewport() {
        let anchor = bounds(300.0, 10.0, 200.0, 20.0);
        let placed = place_popup(anchor, size(320.0, 60.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.y), 30.0 + 4.0);
    }

    /// A popup whose top would land exactly on the viewport's top edge still goes above: the rule
    /// is `>=`, so the boundary case does not flip.
    #[test]
    fn a_popup_that_exactly_fits_above_the_line_stays_above_it() {
        let anchor = bounds(300.0, 64.0, 200.0, 20.0);
        let placed = place_popup(anchor, size(320.0, 60.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.y), 0.0);
    }

    /// Handbook §11.2 rule 4: a window near the right edge slides left rather than off it.
    #[test]
    fn the_popup_is_clamped_to_the_right_edge() {
        let anchor = bounds(1100.0, 400.0, 200.0, 20.0);
        let placed = place_popup(anchor, size(320.0, 60.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.x), 1200.0 - 320.0);
    }

    /// Handbook §11.2 rule 4, the other side: a negative anchor cannot push it off the left edge.
    #[test]
    fn the_popup_is_clamped_to_the_left_edge() {
        let anchor = bounds(-40.0, 400.0, 200.0, 20.0);
        let placed = place_popup(anchor, size(320.0, 60.0), viewport(), px(4.0));
        assert_eq!(f32::from(placed.x), 0.0);
    }

    /// Handbook §11.2 rule 5: on a viewport narrower than the cap the popup is as wide as the
    /// viewport, and the x clamp still has a valid interval to clamp into.
    #[test]
    fn a_very_narrow_viewport_still_produces_a_reachable_position() {
        let narrow = bounds(0.0, 0.0, 200.0, 400.0);
        let anchor = bounds(150.0, 300.0, 40.0, 20.0);
        let placed = place_popup(anchor, size(360.0, 60.0), narrow, px(4.0));
        assert_eq!(
            f32::from(placed.x),
            0.0,
            "clamped to the left edge, the only place it fits"
        );
    }

    #[test]
    fn the_requested_size_is_capped_by_the_viewport_width() {
        let narrow = bounds(0.0, 0.0, 240.0, 400.0);
        assert_eq!(
            f32::from(inputs(bounds(0.0, 100.0, 40.0, 20.0), narrow).size().width),
            240.0
        );
    }

    #[test]
    fn the_requested_size_never_exceeds_the_documented_cap() {
        assert_eq!(
            f32::from(
                inputs(bounds(0.0, 100.0, 40.0, 20.0), viewport())
                    .size()
                    .width
            ),
            MAX_WIDTH
        );
    }

    #[test]
    fn the_hint_names_the_platform_keystroke_and_the_escape_key() {
        let inputs = inputs(bounds(0.0, 100.0, 40.0, 20.0), viewport());
        assert_eq!(inputs.hint(), "⌥↩ to accept · Esc to dismiss");
        assert!(
            inputs
                .accessibility_label()
                .starts_with("Correction: через через."),
            "{}",
            inputs.accessibility_label()
        );
    }

    /// The drawn text has to be the whole corrected window, not just the words that changed: a
    /// popup that shows only the replacement gives the reader nothing to check it against.
    #[test]
    fn the_drawn_segments_are_the_whole_window_with_the_changed_word_marked() {
        let inputs = inputs(bounds(0.0, 100.0, 40.0, 20.0), viewport());
        let segments = inputs.segments();
        let text = segments.iter().map(|(_, text)| *text).collect::<String>();
        assert_eq!(text, "через через");
        assert_eq!(segments.iter().filter(|(changed, _)| *changed).count(), 1);
        assert_eq!(
            segments
                .iter()
                .find(|(changed, _)| *changed)
                .map(|(_, text)| *text),
            Some("через")
        );
    }
}
