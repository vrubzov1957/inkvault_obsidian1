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

/// The ground of one tab in the strip (iteration 91, item 2).
///
/// **Every** tab is the strip's own ground; only the active one is lifted off it. That is the
/// Zed model the reader asked for: a strip of one colour with the tab you are reading standing a
/// shade lighter, instead of a row of chips each carrying its own tint.
///
/// The two roles are the theme's, and the contract they already satisfy is the one this needs —
/// `tab.active_background` is the editor's ground (so the note continues into its tab) and
/// `tab.inactive_background` is darker (so an inactive tab recedes into the shelf). The strip
/// paints `BG_TAB_INACTIVE` as its own ground, which is what makes an inactive tab disappear into
/// it: "единого цвета" is a statement about the *pair*, not about a literal.
///
/// A tab's colour label is **not** here any more. It is a stripe along the tab's top edge
/// ([`TAB_LABEL_STRIPE_WIDTH`]), so labelling a tab changes its colour without changing its ground —
/// which is exactly the "no colour/saturation change while inactive" the reader asked to turn off.
pub(super) fn tab_ground(active: bool) -> Rgba {
    if active {
        BG_TAB_ACTIVE.rgba()
    } else {
        BG_TAB_INACTIVE.rgba()
    }
}

/// The ground of one **vertical** tab row: the selected sidebar row when active, the sidebar
/// surface when inactive.
///
/// The right pane's list is a sidebar list (iteration 88, item 2), so it borrows the two grounds
/// every other sidebar row uses rather than the strip's. Its colour label is a stripe on the inner
/// right edge for the same reason the strip's is a stripe on top: the ground states *where the tab
/// is*, the label states *which tab it is*, and neither borrows the other's surface.
pub(super) fn vertical_tab_ground(active: bool) -> Rgba {
    if active {
        BG_SELECTED.rgba()
    } else {
        BG_SIDEBAR.rgba()
    }
}

/// The width of a tab's colour-label stripe, in points before the interface zoom.
///
/// A pixel and a half: a hairline that reads as a colour without reading as a border. The reader's
/// second correction made it thinner and fainter on purpose — "мы немного обозначаем чтобы быстро
/// человек мог найти, но не акцентируем внимания" — so the stripe is now a cue you find, not a
/// mark that competes with the label. The stripe is painted **inside** the tab (an absolutely
/// positioned child), so a labelled tab is exactly as tall as an unlabelled one — the reader asked
/// for that explicitly ("не раздувая высоту таба, а внутри области таба скорее").
pub(super) const TAB_LABEL_STRIPE_WIDTH: f32 = 1.5;

/// How much of the swatch survives in the stripe, on an inactive tab and on the active one.
///
/// The stripe is a *line*, so it is faded by compositing the swatch over the tab's own ground
/// rather than by tinting the ground: the ground states where the tab is (and is the theme's
/// business), the line states which tab it is. An inactive tab carries the fainter version — a
/// quarter of the swatch, enough to recognise a colour at a glance — and the active tab carries
/// the stronger one, so the tab the reader is in is the one whose colour is actually legible.
/// Both are well below full opacity, which is the point: this marks, it does not announce.
pub(super) const TAB_LABEL_STRIPE_ALPHA: f32 = 0.28;
pub(super) const TAB_LABEL_STRIPE_ALPHA_ACTIVE: f32 = 0.62;

/// The colour of a tab's label stripe: the swatch, faded into the ground it is drawn on.
///
/// Composited here rather than left as an alpha channel on the painted quad, because the stripe is
/// a child of the tab and its answer must not depend on what the compositor happens to have behind
/// it: the two grounds are known, so the result is a plain opaque colour.
pub(super) fn tab_label_stripe(color: TreeLabelColor, active: bool) -> Rgba {
    tab_ground(active).blend(faded_swatch(color, active))
}

/// The same stripe for a **vertical** tab row, which stands on the sidebar grounds rather than the
/// strip's (see [`vertical_tab_ground`]).
pub(super) fn vertical_tab_label_stripe(color: TreeLabelColor, active: bool) -> Rgba {
    vertical_tab_ground(active).blend(faded_swatch(color, active))
}

fn faded_swatch(color: TreeLabelColor, active: bool) -> Rgba {
    let alpha = if active {
        TAB_LABEL_STRIPE_ALPHA_ACTIVE
    } else {
        TAB_LABEL_STRIPE_ALPHA
    };
    Rgba {
        a: alpha,
        ..tree_label_color(color)
    }
}

/// The name a notice gives one label colour, so the confirmation says which swatch landed.
pub(super) fn tab_label_color_name(color: TreeLabelColor) -> &'static str {
    match color {
        TreeLabelColor::Red => tr("red"),
        TreeLabelColor::Orange => tr("orange"),
        TreeLabelColor::Yellow => tr("yellow"),
        TreeLabelColor::Green => tr("green"),
        TreeLabelColor::Blue => tr("blue"),
        TreeLabelColor::Purple => tr("purple"),
        TreeLabelColor::Gray => tr("gray"),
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

/// The height of a single-line field's caret bar, in points before the interface zoom.
///
/// The same number the find fields paint since iteration 94, so every field's caret is the same
/// bar: one shape, one height, nothing for a reader to compare between two fields.
pub(super) const CARET_SLOT_HEIGHT: f32 = 16.0;

/// The caret of a single-line field: a bar painted at the insertion point, inside a box that takes
/// no layout space (ADR-0177).
///
/// **A caret is a quad, not a glyph.** The fields used to paint a `▏` here, and a glyph carries two
/// things a caret must not have: an advance width, which is what the layout gives the run after it,
/// and an ink width of its own (one eighth of the em), which lands on the first pixels of the glyph
/// that follows. The reader saw the result as the characters after the caret moving by a couple of
/// pixels (iteration 101, item 3) — the same report the two find fields closed in iteration 94 by
/// painting a bar, which is why the shape here is copied from them rather than invented again.
///
/// The slot is emitted whether or not the caret is visible and is zero-width either way, so the
/// blink can change a colour and nothing else. `slot_height` is the box the bar fills: each field
/// passes the height it paints its own text in, so the caret matches the line it annotates.
#[must_use]
pub(super) fn caret_slot(visible: bool, slot_height: impl Into<gpui::Length> + Clone) -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .w(px(0.0))
        .h(slot_height)
        .when(visible, |slot| {
            slot.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .w(px(1.0))
                    .h_full()
                    .bg(TEXT),
            )
        })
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

/// The period a vault starts with when the reader gives it its first repository (iteration 93,
/// item 3).
///
/// Hourly rather than the five-minute step the ladder starts at: the point of enabling history for
/// a vault is that it accumulates on its own, and a five-minute cadence would fill a fresh history
/// with dozens of one-paragraph commits before the reader had read the toast that announced it. It
/// is a *default*, not a lock — the Settings row cycles away from it like any other step.
pub(super) const AUTO_COMMIT_AFTER_INIT_MINUTES: u32 = 60;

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

/// Which window-control arrangement a platform has, as far as the **landing window's** top inset
/// is concerned.
///
/// The distinction is not "which operating system" but "does the app draw over the same pixels the
/// system's own controls occupy". Only macOS does (`bootstrap.rs` asks for a transparent title bar
/// and places the traffic lights at `(16, 16)` over the app's own surface). Windows creates its
/// windows without `WS_CAPTION` and paints its caption cluster at the top **right**, so the left
/// column needs no reservation; Linux is untested on this host, and gpui's Linux window takes the
/// same undecorated path as Windows, so it answers the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WindowControlArrangement {
    /// The traffic lights are drawn over the app's own top-left corner while windowed.
    ///
    /// `cfg_attr` rather than a blanket `allow`, mirroring [`Self::NoReservedCorner`]: on Windows
    /// this arm is only built by the tests below, and a release build there would otherwise report
    /// it as dead code — which is what the reader saw when packaging for Windows.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    MacosTrafficLights,
    /// The window manager's controls are outside the client area, or drawn by the app at the top
    /// right: nothing overlaps the landing window's own content.
    ///
    /// `cfg_attr` rather than a blanket `allow`: on macOS this arm is only built by the tests below,
    /// and on every other platform it is the arm the `cfg` in `window_control_arrangement`
    /// constructs.
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    NoReservedCorner,
}

/// The arrangement this build runs under. One `cfg` site, so a platform added later has one place
/// to answer rather than a `#[cfg]` per renderer.
pub(super) const fn window_control_arrangement() -> WindowControlArrangement {
    #[cfg(target_os = "macos")]
    {
        WindowControlArrangement::MacosTrafficLights
    }
    #[cfg(not(target_os = "macos"))]
    {
        WindowControlArrangement::NoReservedCorner
    }
}

/// The blank header the landing window leaves above each of its two columns, in points at 100%.
///
/// The two numbers are the heights the columns' first rows need to clear the macOS traffic lights
/// where `bootstrap.rs` puts them (`(16, 16)` plus the three 12 pt buttons): the sidebar's "Recent
/// Vaults" heading and the main column's own top edge. Fullscreen is the case the reader named —
/// the lights are gone with the menu bar and the window starts at the display's own top — so the
/// reservation there is zero. A windowed macOS app keeps it.
pub(super) const fn landing_top_insets(
    arrangement: WindowControlArrangement,
    fullscreen: bool,
) -> LandingTopInsets {
    match arrangement {
        WindowControlArrangement::MacosTrafficLights if !fullscreen => LandingTopInsets {
            sidebar: 66.0,
            main: 70.0,
        },
        _ => LandingTopInsets {
            sidebar: 0.0,
            main: 0.0,
        },
    }
}

/// The landing window's two top insets. A named pair rather than a tuple so a call site cannot swap
/// them and put the main column's number over the sidebar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LandingTopInsets {
    pub(super) sidebar: f32,
    pub(super) main: f32,
}

/// What the **workspace** top bar leaves in front of its first control.
///
/// The landing window and the workspace reserve the same corner for the same reason, but they ask
/// different questions about it: the landing window asks *where its first row starts* (a vertical
/// inset), and the workspace asks *what the system's own window controls own* — horizontally, and
/// whether the bar needs a native drag handle there at all. Iteration 93 answered the first and left
/// the second reserving 76 px in fullscreen, which is the defect the reader reported: native
/// fullscreen has no traffic lights and no title bar, so the strip was 76 px of nothing in front of
/// the vault selector.
///
/// Three numbers, because three different things live in that corner and they do not coincide:
///
/// * [`Self::pad`] is a **native drag region** — a leaf the window manager answers `HTCAPTION` for.
///   macOS windowed needs one because the traffic lights sit in it; Linux needs one because gpui
///   creates undecorated windows there and the strip is the only way to move the window; Windows
///   needs a narrow one for the same reason as Linux. macOS fullscreen needs none: a fullscreen
///   window cannot be moved.
/// * [`Self::clearance`] is **space the system's controls own**, which the controls row must leave
///   when the left chrome is hidden (editor focus mode). It is 76 px on macOS windowed and zero
///   everywhere else — Windows' 12 px pad is a drag handle, not clearance, and Linux draws no
///   controls of its own over the app's pixels.
/// * [`Self::padding`] is the bar's own inset, used where there is no pad so the first control is not
///   flush against the window edge.
///
/// One function answers all three for every platform, and the renderer has no `#[cfg]` left: the
/// three arms used to be two `cfg` blocks in `render_topbar` plus a constant, which is how the
/// fullscreen case went missing in the first place. The numbers are measured from where
/// `bootstrap.rs` puts the lights (`(16, 16)` plus three 12 pt buttons and their gaps).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TopbarLead {
    /// Width of the leading native drag region, `0.0` when the bar has none.
    pub(super) pad: f32,
    /// The element id of that region. Unused when `pad` is zero, but always named so a call site
    /// cannot invent a second id for the same strip.
    pub(super) pad_id: &'static str,
    /// The bar's own left padding.
    pub(super) padding: f32,
    /// Space the controls row must leave for the system's own window controls.
    pub(super) clearance: f32,
}

/// The element id of the macOS traffic-light strip. Kept as a constant because the pad is also the
/// native drag region there and a second spelling would be a second hitbox.
///
/// macOS **and** Linux use it; Windows names its strip `topbar-drag-left` (see [`topbar_lead`]), so
/// the constant is absent there rather than defined and unused. The gate is on the constant, not on
/// the call sites, which are already platform-gated.
#[cfg(not(target_os = "windows"))]
pub(super) const TRAFFIC_LIGHT_DRAG_ID: &str = "traffic-light-drag";

pub(super) const fn topbar_lead(fullscreen: bool) -> TopbarLead {
    #[cfg(target_os = "macos")]
    {
        if fullscreen {
            // No lights, no title bar, and a fullscreen window cannot be dragged: the bar starts at
            // its own padding.
            TopbarLead {
                pad: 0.0,
                pad_id: TRAFFIC_LIGHT_DRAG_ID,
                padding: 8.0,
                clearance: 0.0,
            }
        } else {
            TopbarLead {
                pad: 76.0,
                pad_id: TRAFFIC_LIGHT_DRAG_ID,
                padding: 0.0,
                clearance: 76.0,
            }
        }
    }
    // Windows draws its own caption cluster at the top **right** and creates the window without
    // `WS_CAPTION`, so the left column clears nothing — but the window still has to be movable, and
    // the bar's own padding is the inset Windows expects.
    #[cfg(target_os = "windows")]
    {
        let _ = fullscreen;
        TopbarLead {
            pad: 12.0,
            pad_id: "topbar-drag-left",
            padding: 8.0,
            clearance: 0.0,
        }
    }
    // Linux takes gpui's undecorated path too, and the strip is its drag handle; it draws no window
    // controls of its own over the app's pixels, so there is nothing to clear. A fullscreen Linux
    // window is left as it is: this host cannot measure it, and changing an untested path to match a
    // tested one is how a platform-specific defect is born.
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let _ = fullscreen;
        TopbarLead {
            pad: 76.0,
            pad_id: TRAFFIC_LIGHT_DRAG_ID,
            padding: 0.0,
            clearance: 76.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tab's ground states *where it is*, and its label states *which tab it is* (iteration 91,
    /// item 2; the fade and the thinner line are its second correction).
    ///
    /// The reader asked for two things at once: one colour for every tab, with only the active one
    /// lifted, and the custom tab colour kept — as a stripe rather than as a wash. So the ground
    /// must be a function of the active flag **alone**, and the stripe must be a *faded* swatch: a
    /// cue you find at a glance, not a mark that competes with the label. A tint that survived on
    /// the inactive ground would make a labelled inactive tab the most saturated thing on the strip
    /// again, which is the defect the stripe removes.
    #[test]
    fn a_tab_ground_answers_only_the_active_flag_and_the_label_is_a_faded_stripe() {
        assert_eq!(tab_ground(false), BG_TAB_INACTIVE.rgba());
        assert_eq!(tab_ground(true), BG_TAB_ACTIVE.rgba());
        assert_ne!(
            tab_ground(false),
            tab_ground(true),
            "the tab the reader is reading has to be tellable from the ones they are not"
        );
        let inactive_stripe = tab_label_stripe(TreeLabelColor::Purple, false);
        let active_stripe = tab_label_stripe(TreeLabelColor::Purple, true);
        assert_ne!(
            inactive_stripe,
            tree_label_color(TreeLabelColor::Purple),
            "the stripe is a faded swatch, not the swatch itself"
        );
        // Opaque *and* faded: the fade is composited into the ground, so the painted quad carries
        // no alpha of its own and cannot depend on what the compositor has behind it.
        assert_eq!(inactive_stripe.a, 1.0);
        assert_eq!(active_stripe.a, 1.0);
        // The active tab's line is the stronger of the two, and both stay below the swatch.
        assert!(
            distance(active_stripe, tab_ground(true))
                > distance(inactive_stripe, tab_ground(false)),
            "the tab the reader is in must carry the more legible of the two stripes"
        );
        assert!(
            distance(active_stripe, tab_ground(true))
                < distance(tree_label_color(TreeLabelColor::Purple), tab_ground(true))
        );
        // A const block rather than a runtime assert: the width is a compile-time constant, so this
        // is the compiler's assertion, and clippy is right that an `assert!` on a literal is a test
        // that can never fail at the moment it runs.
        const {
            assert!(
                TAB_LABEL_STRIPE_WIDTH >= 1.0 && TAB_LABEL_STRIPE_WIDTH <= 2.0,
                "the stripe is a hairline, not a border and not a band"
            );
        };
    }

    /// How far apart two colours are, as the largest channel difference — the same measure the
    /// theme's tab-ground contract uses, so the two answers cannot disagree about "faded".
    fn distance(left: Rgba, right: Rgba) -> f32 {
        (left.r - right.r)
            .abs()
            .max((left.g - right.g).abs())
            .max((left.b - right.b).abs())
    }

    /// A vertical tab row takes the sidebar's two grounds, not the strip's (iteration 88, item 2),
    /// and its label is a stripe on the inner right edge (iteration 91, item 2).
    #[test]
    fn a_vertical_tab_row_borrows_the_sidebar_grounds() {
        assert_eq!(vertical_tab_ground(false), BG_SIDEBAR.rgba());
        assert_eq!(vertical_tab_ground(true), BG_SELECTED.rgba());
        assert_ne!(
            vertical_tab_ground(false),
            vertical_tab_ground(true),
            "the two states have to stay tellable apart"
        );
        // The ground is the same answer for a labelled tab: the label moved to the stripe.
        assert_eq!(vertical_tab_ground(false), BG_SIDEBAR.rgba());
    }

    /// The vault chooser reserves the traffic-light strip only where the system actually draws over
    /// its own pixels: windowed macOS. Windows, Linux and macOS fullscreen all start at the top
    /// (iteration 93, item 6).
    #[test]
    fn only_a_windowed_mac_lands_below_the_traffic_lights() {
        let mac = landing_top_insets(WindowControlArrangement::MacosTrafficLights, false);
        assert!(mac.sidebar > 0.0 && mac.main > 0.0);
        assert!(
            mac.main >= mac.sidebar,
            "the main column starts as low as the sidebar, never above it"
        );

        let mac_fullscreen = landing_top_insets(WindowControlArrangement::MacosTrafficLights, true);
        assert_eq!(mac_fullscreen.sidebar, 0.0);
        assert_eq!(mac_fullscreen.main, 0.0);

        let elsewhere = landing_top_insets(WindowControlArrangement::NoReservedCorner, false);
        assert_eq!(elsewhere.sidebar, 0.0);
        assert_eq!(elsewhere.main, 0.0);
        // A window that has no reservation in windowed mode has none in fullscreen either: the
        // inset is a property of the controls, not of the window's mode.
        assert_eq!(
            landing_top_insets(WindowControlArrangement::NoReservedCorner, true),
            elsewhere
        );
    }

    /// The workspace top bar reserves the traffic-light strip only where the lights are drawn over
    /// its own pixels, and in fullscreen they are not (iteration 94, item 4).
    ///
    /// The reader's report was precise: the strip stayed in macOS fullscreen, where there is no
    /// traffic light and no title bar to drag. Iteration 93 fixed the vault *chooser* and left the
    /// workspace reserving 76 px unconditionally, which is exactly the frame the reader saw.
    ///
    /// The test is written per platform rather than as one set of numbers, because the three
    /// platforms want three different things from that corner and a shared expectation would have to
    /// be loosened until it pinned nothing.
    #[test]
    fn the_top_bar_leaves_a_strip_only_where_the_lights_are() {
        // Every platform keeps the first control off the window edge, one way or the other.
        for fullscreen in [false, true] {
            let lead = topbar_lead(fullscreen);
            assert!(
                lead.pad > 0.0 || lead.padding > 0.0,
                "the bar always leads with a strip or with padding, never with nothing"
            );
        }

        #[cfg(target_os = "macos")]
        {
            let windowed = topbar_lead(false);
            assert_eq!(windowed.pad, 76.0, "windowed macOS clears the lights");
            assert_eq!(windowed.pad_id, TRAFFIC_LIGHT_DRAG_ID);
            assert_eq!(windowed.padding, 0.0);
            assert_eq!(
                windowed.clearance, windowed.pad,
                "the strip is both the drag region and the clearance"
            );

            let fullscreen = topbar_lead(true);
            assert_eq!(
                fullscreen.pad, 0.0,
                "native fullscreen draws no lights, so there is nothing to clear"
            );
            assert_eq!(
                fullscreen.clearance, 0.0,
                "and focus mode must not reserve a strip either"
            );
            assert!(
                fullscreen.padding > 0.0,
                "the selector keeps the bar's own inset instead of sitting on the display edge"
            );
            assert_ne!(
                fullscreen, windowed,
                "the whole point of the item: the two modes must not lay out the same"
            );
        }

        #[cfg(target_os = "windows")]
        {
            // Windows draws its caption at the top right and needs the pad only to be movable.
            let lead = topbar_lead(false);
            assert_eq!(lead.pad_id, "topbar-drag-left");
            assert!(lead.pad > 0.0, "the window has to stay movable");
            assert!(lead.padding > 0.0, "the bar keeps its own inset");
            assert_eq!(
                lead.clearance, 0.0,
                "nothing of the system's is drawn over the left corner"
            );
            assert_eq!(
                topbar_lead(true),
                lead,
                "a Windows window's lead does not depend on the fullscreen flag"
            );
        }

        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        {
            // Linux: the strip is the drag handle of an undecorated window, and nothing of the
            // system's is drawn over it.
            let lead = topbar_lead(false);
            assert_eq!(lead.pad, 76.0);
            assert_eq!(lead.pad_id, TRAFFIC_LIGHT_DRAG_ID);
            assert_eq!(lead.clearance, 76.0);
        }
    }

    /// One date formatter for both surfaces that state a commit's date (iteration 91, item 3).
    ///
    /// The Git history list parses `%cI` (`2026-10-21T18:42:11+03:00`) while a `%ci` reading
    /// (`2026-10-21 18:42:11 +0300`) is what Git's porcelain format gives; the settings row and the
    /// popup must read the same either way, or the same commit shows two different times in two
    /// places. Both forms agree because the first sixteen bytes are the date and the time in both,
    /// and that is exactly what this pins.
    #[test]
    fn a_commit_date_reads_the_same_from_strict_iso_and_from_porcelain() {
        assert_eq!(
            git_history_date_label("2026-10-21T18:42:11+03:00"),
            "2026-10-21 18:42"
        );
        assert_eq!(
            git_history_date_label("2026-10-21 18:42:11 +0300"),
            "2026-10-21 18:42"
        );
        // A value that carries no time at all is a date, not a truncated one.
        assert_eq!(git_history_date_label("2026-10-21"), "2026-10-21");
        assert_eq!(git_history_date_label(""), "");
        assert_eq!(
            git_history_day_label("2026-10-21T18:42:11+03:00"),
            "2026-10-21"
        );
    }
}
