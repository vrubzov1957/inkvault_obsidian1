use crate::theme::{ThemeColorRole, ThemeColorToken};
use gpui::Hsla;

/// The wash the top bar takes while read-only mode is on, as a theme role.
///
/// It used to be a fixed literal (`#8250DF` at 16 %) with an ADR saying in as many words that it was
/// "deliberately **not** a theme role". That was right while there was one theme family; the reader
/// then asked for the cast to belong to the theme — violet for InkVault, a harmonious blue for
/// Aurora, in both appearances. So it is a role now, and the built-in default *is* the old violet, so
/// every theme that does not name `read_only.topbar_tint` keeps exactly the colour it has today
/// (ADR-0009's compatibility rule: a new token falls back to the built-in appearance).
///
/// It stays a **wash**: `topbar_surface` composites it over the bar's own ground, which is what keeps
/// the theme's surface visible underneath and the cast consistent when a theme changes.
pub const READ_ONLY_TOPBAR_TINT: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::ReadOnlyTopbarTint);

/// The colour a locked tab's padlock is drawn in: the theme's muted icon grey.
///
/// Iteration 93 turned this from the accent to the ordinary grey a tab strip's other icons already
/// use (ADR-0170). The statement the glyph makes is carried by its *shape* — a padlock where a note
/// dot would be — and painting it in the accent made a locked tab read as the selected or live one,
/// which is a different statement in this shell: the accent marks the active control, and a lock is
/// a property of the tab rather than an activation. The padlock stays a glyph over a surface (so it
/// never takes the read-only wash), and the lock remains independent of read-only mode (ADR-0077).
#[must_use]
pub fn locked_icon_color() -> Hsla {
    Hsla::from(ICON_MUTED.rgba())
}

/// The surface `token` resolves to for the top bar, tinted while `read_only` is on.
///
/// One helper rather than three inline blends so the bar's three grounds (the left chrome, the
/// control strip and the bar itself) cannot drift apart: they may resolve to different tokens, but
/// they must take the *same* read-only treatment or the tint reads as a seam.
#[must_use]
pub fn topbar_surface(token: ThemeColorToken, read_only: bool) -> Hsla {
    let base = token.rgba();
    Hsla::from(if read_only {
        base.blend(READ_ONLY_TOPBAR_TINT.rgba())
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
/// The straight underline under a word an autocorrection just replaced. Neutral in every built-in
/// palette: the mark means "changed just now", not "wrong".
pub const CORRECTION_UNDERLINE: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::CorrectionUnderline);
pub const BORDER: ThemeColorToken = ThemeColorToken(ThemeColorRole::Border);
pub const SCROLLBAR_THUMB: ThemeColorToken = ThemeColorToken(ThemeColorRole::ScrollbarThumb);
pub const TEXT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Text);
pub const TEXT_CHROME: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextChrome);
pub const TEXT_MUTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextMuted);
/// Git-ignored file-list text: stronger than `TEXT_MUTED` and blended toward the sidebar ground.
pub const TEXT_IGNORED: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextIgnored);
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
