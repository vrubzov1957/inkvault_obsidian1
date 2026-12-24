use gpui::{Hsla, SharedString, Svg, prelude::*, rems, svg};

pub const SEARCH: &str = "icons/search.svg";
pub const SEARCH_REGEX: &str = "icons/search-regex.svg";
pub const SEARCH_MATCH_CASE: &str = "icons/search-match-case.svg";
pub const SEARCH_WHOLE_WORD: &str = "icons/search-whole-word.svg";
pub const SEARCH_SMART_MATCH: &str = "icons/search-smart-match.svg";
pub const FOLDER: &str = "icons/folder.svg";
pub const CHEVRON_DOWN: &str = "icons/chevron-down.svg";
pub const CHEVRON_UP: &str = "icons/chevron-up.svg";
pub const EDIT: &str = "icons/edit.svg";
pub const FOLDER_PLUS: &str = "icons/folder-plus.svg";
pub const SORT: &str = "icons/sort.svg";
pub const PANEL_LEFT: &str = "icons/panel-left.svg";
/// Mirror of [`PANEL_LEFT`], for the right-hand pane's toggle.
pub const PANEL_RIGHT: &str = "icons/panel-right.svg";
/// The right pane's outline mode: one full-width row over indented children.
pub const OUTLINE: &str = "icons/outline.svg";
/// The right pane's tabs mode: three stacked tabs, the first one filled (iteration 87, item 9).
///
/// The *shape* is the label. A glyph of a single tab would read as "open a tab", and the mode is the
/// list of tabs the strip already holds — so the icon is a column of them, with the top one solid to
/// say which is active.
pub const TABS_VERTICAL: &str = "icons/tabs-vertical.svg";
pub const CLOSE: &str = "icons/x.svg";
/// The Windows caption glyphs.
///
/// gpui opens Windows windows without `WS_CAPTION`, so there is no system title bar and the app has
/// to draw minimize/maximize/restore itself (see `render_windows_caption`). macOS draws the traffic
/// lights inside the reserved left pad instead and never reads these, hence the cfg: unused
/// constants are compile warnings, and this crate builds with `-D warnings`.
#[cfg(target_os = "windows")]
pub const WINDOW_MINIMIZE: &str = "icons/window-minimize.svg";
#[cfg(target_os = "windows")]
pub const WINDOW_MAXIMIZE: &str = "icons/window-maximize.svg";
/// Shown in place of [`WINDOW_MAXIMIZE`] while the window is maximized.
#[cfg(target_os = "windows")]
pub const WINDOW_RESTORE: &str = "icons/window-restore.svg";
pub const ARROW_LEFT: &str = "icons/arrow-left.svg";
pub const ARROW_RIGHT: &str = "icons/arrow-right.svg";
pub const ARROW_UP: &str = "icons/arrow-up.svg";
/// Expand every folder in the tree: two chevrons pointing away from each other.
///
/// A pair, not one chevron. One chevron is the shape a tree row uses to expand *itself*, and this
/// control acts on the whole tree; two facing outward read as "out, everywhere" and two facing
/// inward as "in, everywhere", which is the distinction the button's own state has to carry.
pub const EXPAND_ALL: &str = "icons/expand-all.svg";
/// Collapse every folder in the tree: the same pair turned to face each other.
pub const COLLAPSE_ALL: &str = "icons/collapse-all.svg";
pub const SETTINGS: &str = "icons/settings.svg";
pub const GIT_BRANCH: &str = "icons/git-branch.svg";
pub const FILES_FLAT: &str = "icons/files-flat.svg";
pub const TREE_FOLDER: &str = "icons/tree-folder.svg";
pub const TREE_FILE: &str = "icons/tree-file.svg";
pub const TRIANGLE_RIGHT: &str = "icons/triangle-right.svg";
pub const TRIANGLE_DOWN: &str = "icons/triangle-down.svg";
pub const PLAY: &str = "icons/play.svg";
pub const TTS_PLAY: &str = "icons/tts-play.svg";
pub const TTS_PAUSE: &str = "icons/tts-pause.svg";
pub const TTS_RETRY: &str = "icons/tts-retry.svg";
pub const TTS_PREVIOUS: &str = "icons/tts-previous.svg";
pub const TTS_NEXT: &str = "icons/tts-next.svg";
pub const TTS_PREVIOUS_PARAGRAPH: &str = "icons/tts-previous-paragraph.svg";
pub const TTS_NEXT_PARAGRAPH: &str = "icons/tts-next-paragraph.svg";
pub const TTS_FOLLOW: &str = "icons/tts-follow.svg";
pub const TTS_SPEAKER: &str = "icons/tts-speaker.svg";
/// Render-to-file: a down arrow onto a line — the browser's "download" shape. The control saves
/// the spoken note as an audio file, and a speaker glyph (its predecessor) read as "playback
/// volume" next to a row that is already full of playback controls.
pub const TTS_DOWNLOAD: &str = "icons/tts-download.svg";
pub const READ_ALOUD_MINIMIZE: &str = "icons/read-aloud-minimize.svg";
pub const FOCUS_EXPAND: &str = "icons/focus-expand.svg";
/// The sidebar's "follow the active file" control: a **crosshair** (a ring, a centre dot and four
/// ticks).
///
/// It used to borrow [`FOCUS_EXPAND`], whose two arrows point away from each other — the shape of
/// "make this bigger", which is the image row's fullscreen control beside it. A follow control is
/// about *locating* something, not enlarging it, so it gets the target shape every map and list uses
/// for "bring the selection into view" (iteration 98, item 7).
pub const FOLLOW_ACTIVE: &str = "icons/follow-active.svg";
/// The image row's "show the source" control: `</>` — the shape every editor uses for "this is
/// code". It sits beside [`FOCUS_EXPAND`] on an image row and toggles the raw `![alt](target)` line
/// above the picture, which is why it must not be mistaken for the expand control: two chevrons
/// pointing away are "bigger", a slash between two angle brackets is "the text behind it"
/// (iteration 97, item 7).
pub const CODE: &str = "icons/code.svg";
pub const MORE: &str = "icons/more.svg";
pub const CHECK: &str = "icons/check.svg";
/// The padlock painted inside a locked tab. A locked tab refuses to close and refuses to change
/// the file it shows, so the glyph has to be visible without hovering or opening a menu.
pub const LOCK: &str = "icons/lock.svg";
/// Discard a file's changes: a counter-clockwise arrow returning to its own tail — the shape every
/// editor uses for "revert to the last saved state" (iteration 73, item 9).
pub const REVERT: &str = "icons/revert.svg";

/// Iteration 128, item 8: coloured settings-navigation icons imported from the Nexus/Rex icon set.
/// The SVG paths are white strokes; the navigation row paints them on its own gradient tile.
pub const SETTINGS_GENERAL: &str = "icons/settings-general.svg";
pub const SETTINGS_APPEARANCE: &str = "icons/settings-appearance.svg";
pub const SETTINGS_THEMES: &str = "icons/settings-themes.svg";
pub const SETTINGS_TERMINAL: &str = "icons/settings-terminal.svg";
pub const SETTINGS_SHELL: &str = "icons/settings-shell.svg";
pub const SETTINGS_SEARCH: &str = "icons/settings-search.svg";
pub const SETTINGS_SHORTCUTS: &str = "icons/settings-shortcuts.svg";
pub const SETTINGS_ERGONOMICS: &str = "icons/settings-ergonomics.svg";
pub const SETTINGS_AI: &str = "icons/settings-ai.svg";
pub const SETTINGS_ABOUT: &str = "icons/settings-about.svg";

// The find bar's own glyphs. A chevron is the wrong shape for the replace-mode toggle -- a bare
// downward chevron reads as "expand this row", which is what it does, but it is also the shape the
// match steppers use, and the two controls do unrelated things. These three are the bar's controls
// only, so none of them can be confused with a navigation arrow elsewhere in the shell. (The bar's
// two width glyphs retired with the bar itself: a bottom panel spans the window, so there is no
// width left to toggle -- iteration 80, item 8.)
/// Toggle the replace row: two opposed arrows, the shape every editor uses for "replace".
pub const FIND_REPLACE_TOGGLE: &str = "icons/find-replace-toggle.svg";
/// Replace the active match and step to the previous one: an up arrow carrying a text mark.
pub const FIND_REPLACE_UP: &str = "icons/find-replace-up.svg";
/// Replace the active match and step to the next one.
pub const FIND_REPLACE_DOWN: &str = "icons/find-replace-down.svg";

/// Every bundled icon path, listed through the constants above so this array cannot drift from
/// them. `assets::Assets` is a whitelist: a path that is missing there resolves to `None` and the
/// `Svg` element paints nothing, which shows up in the UI as an empty control rather than as an
/// error. `assets::tests::every_declared_icon_resolves_through_the_asset_source` iterates this
/// array, so a new icon constant that was never registered fails the build instead of shipping.
///
/// The list is a subset of the bundled files, not a mirror of them: `book-open.svg` is still
/// registered in `assets.rs` (the directory walk in `assets::tests` requires that) but no longer
/// has a constant, because iteration 57 removed the toolbar reading-mode control that was its only
/// user. A registered file with no constant is legal; the reverse is not.
///
/// Test-only: nothing in the production UI needs to enumerate icons, and compiling it into the
/// binary would make it dead code there.
#[cfg(test)]
pub const ALL: &[&str] = &[
    SEARCH,
    SEARCH_REGEX,
    SEARCH_MATCH_CASE,
    SEARCH_WHOLE_WORD,
    SEARCH_SMART_MATCH,
    FOLDER,
    CHEVRON_DOWN,
    CHEVRON_UP,
    EDIT,
    FOLDER_PLUS,
    SORT,
    PANEL_LEFT,
    PANEL_RIGHT,
    OUTLINE,
    TABS_VERTICAL,
    CLOSE,
    ARROW_LEFT,
    ARROW_RIGHT,
    ARROW_UP,
    EXPAND_ALL,
    COLLAPSE_ALL,
    SETTINGS,
    GIT_BRANCH,
    FILES_FLAT,
    TREE_FOLDER,
    TREE_FILE,
    TRIANGLE_RIGHT,
    TRIANGLE_DOWN,
    PLAY,
    TTS_PLAY,
    TTS_PAUSE,
    TTS_RETRY,
    TTS_PREVIOUS,
    TTS_NEXT,
    TTS_PREVIOUS_PARAGRAPH,
    TTS_NEXT_PARAGRAPH,
    TTS_FOLLOW,
    TTS_SPEAKER,
    TTS_DOWNLOAD,
    READ_ALOUD_MINIMIZE,
    FOCUS_EXPAND,
    FOLLOW_ACTIVE,
    CODE,
    MORE,
    CHECK,
    LOCK,
    REVERT,
    SETTINGS_GENERAL,
    SETTINGS_APPEARANCE,
    SETTINGS_THEMES,
    SETTINGS_TERMINAL,
    SETTINGS_SHELL,
    SETTINGS_SEARCH,
    SETTINGS_SHORTCUTS,
    SETTINGS_ERGONOMICS,
    SETTINGS_AI,
    SETTINGS_ABOUT,
    FIND_REPLACE_TOGGLE,
    FIND_REPLACE_UP,
    FIND_REPLACE_DOWN,
    #[cfg(target_os = "windows")]
    WINDOW_MINIMIZE,
    #[cfg(target_os = "windows")]
    WINDOW_MAXIMIZE,
    #[cfg(target_os = "windows")]
    WINDOW_RESTORE,
];

#[must_use]
pub fn icon(path: impl Into<SharedString>, size: f32, color: impl Into<Hsla>) -> Svg {
    svg().size(rems(size / 16.0)).path(path).text_color(color)
}

#[must_use]
pub fn plugin_icon(plugin_id: &str, size: f32, color: impl Into<Hsla>) -> Svg {
    icon(
        SharedString::from(format!("plugin-icons/{plugin_id}.svg")),
        size,
        color,
    )
}
