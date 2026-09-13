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
pub const CLOSE: &str = "icons/x.svg";
pub const ARROW_LEFT: &str = "icons/arrow-left.svg";
pub const ARROW_RIGHT: &str = "icons/arrow-right.svg";
pub const ARROW_UP: &str = "icons/arrow-up.svg";
pub const COLLAPSE: &str = "icons/collapse.svg";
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
pub const BOOK_OPEN: &str = "icons/book-open.svg";
pub const TTS_SPEAKER: &str = "icons/tts-speaker.svg";
pub const READ_ALOUD_MINIMIZE: &str = "icons/read-aloud-minimize.svg";
pub const FOCUS_EXPAND: &str = "icons/focus-expand.svg";
pub const MORE: &str = "icons/more.svg";
pub const CHECK: &str = "icons/check.svg";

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
