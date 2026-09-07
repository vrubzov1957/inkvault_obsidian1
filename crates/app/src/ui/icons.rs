use gpui::{Hsla, Svg, prelude::*, rems, svg};

pub const SEARCH: &str = "icons/search.svg";
pub const FOLDER: &str = "icons/folder.svg";
pub const CHEVRON_RIGHT: &str = "icons/chevron-right.svg";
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
pub const GIT_HISTORY: &str = "icons/git-history.svg";
pub const PLAY: &str = "icons/play.svg";
pub const BOOK_OPEN: &str = "icons/book-open.svg";
pub const FOCUS_EXPAND: &str = "icons/focus-expand.svg";
pub const MORE: &str = "icons/more.svg";
pub const CHECK: &str = "icons/check.svg";

#[must_use]
pub fn icon(path: &'static str, size: f32, color: impl Into<Hsla>) -> Svg {
    svg().size(rems(size / 16.0)).path(path).text_color(color)
}
