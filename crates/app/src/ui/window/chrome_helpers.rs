//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use chrome_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// Split the plugin mode entries into the ones the rail shows inline and the ones behind the
/// overflow control.
///
/// Returns `(inline, overflow)`. `overflow` is empty when the whole set fits, which is what the rail
/// reads to decide whether to emit the overflow control at all — an overflow arrow over an empty
/// popup is a control that does nothing.
#[must_use]
pub(super) fn split_activity_rail_plugins(
    commands: Vec<ActivityRailPluginEntry>,
) -> (Vec<ActivityRailPluginEntry>, Vec<ActivityRailPluginEntry>) {
    let mut commands = commands;
    commands.truncate(MAX_ACTIVITY_RAIL_PLUGIN_MODES);
    if commands.len() <= ACTIVITY_RAIL_INLINE_PLUGIN_MODES {
        return (commands, Vec::new());
    }
    let overflow = commands.split_off(ACTIVITY_RAIL_INLINE_PLUGIN_MODES);
    (commands, overflow)
}

/// The vertical rule that separates one run of rail controls from the next.
///
/// Two callers, one shape: the rule the rail draws before its plugin modes, and the rule the bottom bar
/// draws between the sidebar toggle and the rail itself. Both say the same thing ("the icons either side
/// of this line are different kinds of control"), so a hand-written second copy would drift from the
/// first the moment either is tuned.
#[must_use]
pub(super) fn rail_section_divider() -> gpui::Div {
    div()
        .w(px(RAIL_SECTION_DIVIDER_WIDTH))
        .h(px(RAIL_SECTION_DIVIDER_HEIGHT))
        .flex_none()
        .mx_1()
        .bg(BORDER.with_alpha(RAIL_SECTION_DIVIDER_ALPHA))
}

/// The busy glyph to draw right now.
///
/// The glyph is a pure function of the wall clock, so any redraw for any reason produces the same
/// answer everywhere. All a busy surface has to do is keep frames coming: the Read Aloud launch
/// panel asks for an animation frame while synthesis is pending, and the sidebar search field is
/// kept turning by the event pump while a content query is outstanding.
#[must_use]
pub(super) fn loading_spinner_glyph() -> &'static str {
    const GLYPHS: [&str; 4] = ["◐", "◓", "◑", "◒"];
    let step = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            (elapsed.as_millis() / SPINNER_GLYPH_STEP.as_millis()) as usize
        });
    GLYPHS[step % GLYPHS.len()]
}

pub(super) fn activity_rail_plugin_key(plugin_id: &str, command_id: &str) -> String {
    format!("{plugin_id}::{command_id}")
}

pub(super) fn ordered_visible_activity_rail_keys(
    visible: Vec<String>,
    preferred: &[String],
) -> Vec<String> {
    let mut ordered = Vec::with_capacity(visible.len());
    for key in preferred {
        if visible.contains(key) && !ordered.contains(key) {
            ordered.push(key.clone());
        }
    }
    for key in visible {
        if !ordered.contains(&key) {
            ordered.push(key);
        }
    }
    ordered
}

pub(super) fn reordered_activity_rail_preference(
    visible: Vec<String>,
    preferred: &[String],
    source: &str,
    target: &str,
) -> Vec<String> {
    let visible_order = ordered_visible_activity_rail_keys(visible.clone(), preferred);
    let Some(source_index) = visible_order.iter().position(|key| key == source) else {
        return preferred.to_vec();
    };
    let Some(target_index) = visible_order.iter().position(|key| key == target) else {
        return preferred.to_vec();
    };
    if source_index == target_index {
        return preferred.to_vec();
    }
    let moving_down = source_index < target_index;

    // Reorder inside the complete persisted sequence, not a visible-only copy. Disabled plugin
    // contributions therefore retain their relative slot and reappear where the user left them
    // instead of being silently pushed to the end when another visible item is moved.
    let mut complete = Vec::with_capacity(preferred.len().saturating_add(visible.len()));
    for key in preferred {
        if !complete.contains(key) {
            complete.push(key.clone());
        }
    }
    for key in visible {
        if !complete.contains(&key) {
            complete.push(key);
        }
    }

    let Some(source_full_index) = complete.iter().position(|key| key == source) else {
        return preferred.to_vec();
    };
    let value = complete.remove(source_full_index);
    let Some(target_full_index) = complete.iter().position(|key| key == target) else {
        return preferred.to_vec();
    };
    let insert_index = if moving_down {
        target_full_index.saturating_add(1)
    } else {
        target_full_index
    };
    complete.insert(insert_index.min(complete.len()), value);
    complete
}

pub(super) fn minimap_wheel_scroll_distance(delta_y: f32) -> f32 {
    -delta_y * MINIMAP_WHEEL_SCROLL_MULTIPLIER
}

pub(super) fn tree_label_color(color: TreeLabelColor) -> Rgba {
    match color {
        TreeLabelColor::Red => gpui::rgba(0xff5f57ff),
        TreeLabelColor::Orange => gpui::rgba(0xff9f0aff),
        TreeLabelColor::Yellow => gpui::rgba(0xffd60aff),
        TreeLabelColor::Green => gpui::rgba(0x30d158ff),
        TreeLabelColor::Blue => gpui::rgba(0x0a84ffff),
        TreeLabelColor::Purple => gpui::rgba(0xbf5af2ff),
        TreeLabelColor::Gray => gpui::rgba(0x8e8e93ff),
    }
}

/// The ground of one tab: the theme's own active or inactive surface, tinted by the tab's colour
/// label when it has one.
///
/// One blend over a surface the tab would have painted anyway, so a labelled strip costs one
/// `Rgba::blend` per tab per frame over a handful of tabs. Nothing is cached, nothing is measured
/// and nothing on the row-shaping path is touched — the performance the report flagged as critical
/// is the editor's, and it does not see this.
///
/// A tab with no label returns the theme's surface **unchanged**, so an unlabelled strip is
/// byte-identical to what it was before labels existed.
pub(super) fn tab_ground(active: bool, color: Option<TreeLabelColor>) -> Rgba {
    let base = if active {
        BG_TAB_ACTIVE.rgba()
    } else {
        BG_TAB_INACTIVE.rgba()
    };
    tint_tab_ground(base, active, color)
}

/// The ground of one **vertical** tab row: the selected sidebar row when active, the sidebar
/// surface when inactive, tinted by the tab's colour label.
///
/// The right pane's list is a sidebar list (iteration 88, item 2), so it borrows the two grounds
/// every other sidebar row uses rather than the strip's. The label tint is the same pair of alphas
/// [`tab_ground`] uses, which is what keeps a labelled tab reading as the same label in both
/// orientations.
pub(super) fn vertical_tab_ground(active: bool, color: Option<TreeLabelColor>) -> Rgba {
    let base = if active {
        BG_SELECTED.rgba()
    } else {
        BG_SIDEBAR.rgba()
    };
    tint_tab_ground(base, active, color)
}

fn tint_tab_ground(base: Rgba, active: bool, color: Option<TreeLabelColor>) -> Rgba {
    let Some(color) = color else {
        return base;
    };
    let mut tint = tree_label_color(color);
    tint.a = if active {
        TAB_LABEL_TINT_ALPHA_ACTIVE
    } else {
        TAB_LABEL_TINT_ALPHA
    };
    base.blend(tint)
}

/// The name a notice gives one label colour, so the confirmation says which swatch landed.
pub(super) fn tab_label_color_name(color: TreeLabelColor) -> &'static str {
    match color {
        TreeLabelColor::Red => "red",
        TreeLabelColor::Orange => "orange",
        TreeLabelColor::Yellow => "yellow",
        TreeLabelColor::Green => "green",
        TreeLabelColor::Blue => "blue",
        TreeLabelColor::Purple => "purple",
        TreeLabelColor::Gray => "gray",
    }
}

/// Where a single-line field's selection highlight falls when its text is split at the caret.
///
/// A **forward** selection ends on the caret, so the whole span lies in the text before it; a
/// **reversed** one begins on the caret, so it lies in the text after it. The two halves are
/// therefore never both marked, and each returned range is relative to its own half's bytes.
///
/// The two equalities the split relies on are asserted rather than assumed: a caller that hands over a
/// selection which does not touch the caret would otherwise get a highlight in the wrong half with no
/// symptom, which is the kind of silent wrong that survives a screenshot.
pub(super) fn selection_highlight_halves(
    caret_byte: usize,
    selection_start_byte: usize,
    selection_end_byte: usize,
    reversed: bool,
) -> (Option<Range<usize>>, Option<Range<usize>>) {
    if selection_start_byte >= selection_end_byte {
        return (None, None);
    }
    if reversed {
        debug_assert_eq!(
            selection_start_byte, caret_byte,
            "a reversed selection begins on the caret"
        );
        (
            None,
            Some(0..selection_end_byte.saturating_sub(selection_start_byte)),
        )
    } else {
        debug_assert_eq!(
            selection_end_byte, caret_byte,
            "a forward selection ends on the caret"
        );
        (Some(selection_start_byte..selection_end_byte), None)
    }
}

pub(super) fn unix_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            duration.as_millis().min(i64::MAX as u128) as i64
        })
}

/// The ladder's last step. One definition, because the step and its label are the same fact stated
/// twice — arithmetic in the cycle, a phrase in the menu — and two literals would let them drift.
pub(super) const AUTO_COMMIT_ONCE_A_DAY_MINUTES: u32 = 24 * 60;

/// The next period in the auto-commit cycle: off, five minutes, then the longer ones, then a day.
///
/// Five minutes and "once a day" are the two the reader asked for (iteration 84): the old ladder
/// started at a quarter of an hour, which is coarser than a writer who wants their notes committed
/// while they work, and stopped at six hours, which is finer than a writer who wants one commit a
/// day and is willing to say so.
pub(super) fn next_git_auto_commit_interval(minutes: u32) -> u32 {
    match minutes {
        0 => 5,
        1..=5 => 15,
        6..=15 => 30,
        16..=30 => 60,
        31..=60 => 120,
        61..=120 => 360,
        121..=360 => AUTO_COMMIT_ONCE_A_DAY_MINUTES,
        _ => 0,
    }
}

pub(super) fn git_history_date_label(value: &str) -> String {
    let date = value.get(0..10).unwrap_or(value);
    let time = value.get(11..16).unwrap_or("");
    if time.is_empty() {
        date.to_owned()
    } else {
        format!("{date} {time}")
    }
}

pub(super) fn git_history_day_label(value: &str) -> String {
    value.get(0..10).unwrap_or(value).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A colour label is a **tint of the ground**, and a weaker one on the tab that is already
    /// receding (iteration 87, item 5).
    ///
    /// The tab grounds are the theme's job and `theme::loader` asserts their contract for every
    /// bundled variant. What is *this* module's job is the label: if the inactive tint were the
    /// stronger of the two, a labelled inactive tab would be the most saturated thing on the strip
    /// and the label would become the reason a reader can tell the tabs apart — which is exactly
    /// backwards. The two alphas are private to the window, which is why this assertion lives here
    /// and not beside the theme's.
    #[test]
    fn a_label_tints_the_inactive_tab_more_weakly_than_the_active_one() {
        // Both operands are constants, so the claims are const assertions — checked at every
        // compile, not only under `cargo test`. The messages carry no interpolation: const
        // asserts cannot call the formatting machinery, and the values are named constants a
        // reader can look up two lines above.
        const {
            assert!(
                TAB_LABEL_TINT_ALPHA < TAB_LABEL_TINT_ALPHA_ACTIVE,
                "the inactive tint must stay weaker than the active one"
            );
            assert!(
                TAB_LABEL_TINT_ALPHA > 0.0 && TAB_LABEL_TINT_ALPHA_ACTIVE <= 1.0,
                "both tints have to be visible and neither may overshoot"
            );
        }
    }

    /// A vertical tab row takes the sidebar's two grounds, not the strip's (iteration 88, item 2).
    ///
    /// The right pane's list is a sidebar list: its inactive row is the pane's own surface and its
    /// active row is the selected-row highlight the outline and the file tree already use. The
    /// label is the same tint over either base, so a coloured tab reads as the same label in both
    /// orientations.
    #[test]
    fn a_vertical_tab_row_borrows_the_sidebar_grounds() {
        assert_eq!(vertical_tab_ground(false, None), BG_SIDEBAR.rgba());
        assert_eq!(vertical_tab_ground(true, None), BG_SELECTED.rgba());
        let labelled_inactive = vertical_tab_ground(false, Some(TreeLabelColor::Blue));
        let labelled_active = vertical_tab_ground(true, Some(TreeLabelColor::Blue));
        assert_ne!(
            labelled_inactive,
            BG_SIDEBAR.rgba(),
            "a label must tint the inactive row too, or a coloured tab disappears from the list"
        );
        assert_ne!(
            labelled_active,
            BG_SELECTED.rgba(),
            "a label must tint the active row"
        );
        assert_ne!(
            labelled_inactive, labelled_active,
            "the two states have to stay tellable apart"
        );
    }
}
