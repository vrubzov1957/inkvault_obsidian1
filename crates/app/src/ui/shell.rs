use crate::theme::{ThemeColorRole, ThemeColorToken};
use gpui::{Hsla, Rgba};

/// The wash the top bar takes while read-only mode is on.
///
/// Deliberately a fixed overlay rather than a theme role. The whole point of the tint is that it is
/// the *same* unmistakable signal in every theme, so it must not be a surface a theme can repaint;
/// it is composited over the bar's own background with `Rgba::blend`, which leaves the theme's
/// surface visible underneath and keeps the cast consistent when a theme changes. `#8250DF` at 16 %
/// — the light palette's emphasis violet — reads as a purple cast over both a dark and a light bar
/// without disturbing the glyphs or the icons drawn on top of it.
pub const READ_ONLY_TOPBAR_TINT: Rgba = Rgba {
    r: 130.0 / 255.0,
    g: 80.0 / 255.0,
    b: 223.0 / 255.0,
    a: 0.16,
};

/// The surface `token` resolves to for the top bar, tinted while `read_only` is on.
///
/// One helper rather than three inline blends so the bar's three grounds (the left chrome, the
/// control strip and the bar itself) cannot drift apart: they may resolve to different tokens, but
/// they must take the *same* read-only treatment or the tint reads as a seam.
#[must_use]
pub fn topbar_surface(token: ThemeColorToken, read_only: bool) -> Hsla {
    let base = token.rgba();
    Hsla::from(if read_only {
        base.blend(READ_ONLY_TOPBAR_TINT)
    } else {
        base
    })
}

// Semantic color handles. Their values are resolved from the foreground-owned GlobalTheme at
// render time; first-party UI code keeps stable token names instead of carrying raw RGB literals.
pub const BG_ROOT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Background);
pub const BG_SIDEBAR: ThemeColorToken = ThemeColorToken(ThemeColorRole::SidebarBackground);
// There is deliberately no `BG_RAIL` here. The mode rail was a vertical column with a ground of its
// own, and it is now a strip inside the bottom bar; giving it its own token was what let the strip
// paint a second colour over the bar's. `ThemeColorRole::RailBackground` still exists and still
// resolves (to the sidebar colour, see `theme::ThemeColors::color`), so a theme that names it is not
// broken — the shell simply has no surface left that reads it.
pub const BG_TAB: ThemeColorToken = ThemeColorToken(ThemeColorRole::SurfaceBackground);
pub const BG_TAB_BAR: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabBarBackground);
pub const BG_TAB_ACTIVE: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabActiveBackground);
pub const BG_TAB_INACTIVE: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabInactiveBackground);
pub const BG_EDITOR: ThemeColorToken = ThemeColorToken(ThemeColorRole::EditorBackground);
pub const EDITOR_SELECTION_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::EditorSelectionBackground);
pub const BG_SELECTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::ElementSelected);
pub const BG_HOVER: ThemeColorToken = ThemeColorToken(ThemeColorRole::ElementHover);
pub const BG_CODE: ThemeColorToken = ThemeColorToken(ThemeColorRole::CodeBlockBackground);
pub const MINIMAP_CODE_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MinimapCodeBlockBackground);
pub const SEARCH_MATCH_BG: ThemeColorToken = ThemeColorToken(ThemeColorRole::SearchMatchBackground);
/// The one match the find bar is on. Distinct from [`SEARCH_MATCH_BG`] so "matches" and "the match
/// you are on" do not read as the same statement.
pub const ACTIVE_SEARCH_MATCH_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::ActiveSearchMatchBackground);
/// The stroke around every find-bar match. The match *set* is an outline with no fill of its own, so
/// this is what makes a match visible; only the active one is additionally filled with
/// [`ACTIVE_SEARCH_MATCH_BG`].
pub const SEARCH_MATCH_OUTLINE: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::SearchMatchOutline);
pub const MARKDOWN_HIGHLIGHT_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MarkdownHighlightBackground);
pub const READ_ALOUD_LINE_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::ReadAloudLineBackground);
pub const BORDER: ThemeColorToken = ThemeColorToken(ThemeColorRole::Border);
pub const SCROLLBAR_THUMB: ThemeColorToken = ThemeColorToken(ThemeColorRole::ScrollbarThumb);
pub const TEXT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Text);
pub const TEXT_CHROME: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextChrome);
pub const TEXT_MUTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextMuted);
pub const EDITOR_TEXT: ThemeColorToken = ThemeColorToken(ThemeColorRole::EditorForeground);
pub const ICON: ThemeColorToken = ThemeColorToken(ThemeColorRole::Icon);
pub const ICON_MUTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::IconMuted);
pub const ACCENT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Accent);
pub const LINK: ThemeColorToken = ThemeColorToken(ThemeColorRole::Link);
pub const WARNING: ThemeColorToken = ThemeColorToken(ThemeColorRole::Warning);
pub const ERROR: ThemeColorToken = ThemeColorToken(ThemeColorRole::Error);
pub const SUCCESS: ThemeColorToken = ThemeColorToken(ThemeColorRole::Success);
pub const CODE: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownCode);
pub const MARKDOWN_HEADING: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownHeading);
pub const MARKDOWN_STRONG: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownStrong);
pub const MARKDOWN_EMPHASIS: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownEmphasis);
pub const MARKDOWN_LINK: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownLink);
pub const MARKDOWN_BLOCKQUOTE: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MarkdownBlockquote);
pub const SYNTAX_COMMENT: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxComment);
pub const SYNTAX_KEYWORD: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxKeyword);
pub const SYNTAX_STRING: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxString);
pub const SYNTAX_NUMBER: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxNumber);

// Default family for new/legacy settings. Users can choose installed families per surface.
pub const UI_FONT_FAMILY: &str = "PT Sans";
