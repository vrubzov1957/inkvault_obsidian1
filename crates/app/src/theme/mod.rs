mod color;
pub mod loader;
mod model;
mod registry;

use gpui::{App, Fill, Global, Hsla, Rgba, WindowAppearance};
use inkvault_core::session::{AppSettings, ThemeModePreference, ThemeSelection};
use std::{cell::Cell, sync::Arc};

pub use model::{
    DEFAULT_DARK_THEME, ResolvedTheme, ThemeAppearance, ThemeColors, ThemeMeta, ThemeSource,
};
use registry::ThemeRegistry;

pub struct GlobalTheme {
    registry: Arc<ThemeRegistry>,
    selection: ThemeSelection,
    preview_selection: Option<ThemeSelection>,
    active: Arc<ResolvedTheme>,
    system_appearance: ThemeAppearance,
    generation: u64,
    diagnostics: Arc<[String]>,
}

impl Global for GlobalTheme {}

thread_local! {
    static ACTIVE_COLORS: Cell<ThemeColors> = const { Cell::new(ThemeColors::classic_dark()) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeColorRole {
    Background,
    SidebarBackground,
    RailBackground,
    SurfaceBackground,
    TabBarBackground,
    TabActiveBackground,
    TabInactiveBackground,
    EditorBackground,
    EditorForeground,
    EditorSelectionBackground,
    ElementSelected,
    ElementHover,
    CodeBlockBackground,
    MinimapCodeBlockBackground,
    SearchMatchBackground,
    /// The match the find bar is currently on, as opposed to every match. A separate role because
    /// the two colours answer two questions: "does this match?" and "which one am I on?".
    ActiveSearchMatchBackground,
    /// The stroke around every find-bar match.
    ///
    /// The match *set* is drawn as an outline rather than a fill, so this is the only thing that
    /// makes a match visible at all: with a transparent background there is no second colour to fall
    /// back on, and a role that resolved to the editor background would silently hide every match.
    /// The active match's stroke is [`Self::ActiveSearchMatchBackground`] instead -- the outline is
    /// geometry, and only the colour says which one the steppers are on.
    SearchMatchOutline,
    MarkdownHighlightBackground,
    /// The band under the line Read Aloud is speaking right now. Deliberately its own role: the
    /// band has to read as a faint *lift* on the row, which is the opposite of the search-match
    /// yellow (a dark yellow in the classic dark palette) that it used to borrow.
    ReadAloudLineBackground,
    /// The straight underline under a word an autocorrection just replaced.
    ///
    /// Its own role rather than [`Self::Link`] because the mark says "changed a moment ago, undo
    /// puts it back" — a statement no other role makes. Borrowing the link colour was right in the
    /// default palette only: Horizon's link is a warm red, so a corrected word there read as a
    /// rejected one (iteration 81, item 11).
    CorrectionUnderline,
    /// The wash the top bar takes while read-only mode is on.
    ///
    /// Its own role so a theme family can name the cast: InkVault keeps the violet it has always
    /// had, Aurora names a blue that belongs to it. The value carries its own alpha, because it is
    /// composited over the bar's ground with `Rgba::blend` rather than painted as a surface. See
    /// `ui::shell::topbar_surface`.
    ReadOnlyTopbarTint,
    Border,
    ScrollbarThumb,
    Text,
    TextChrome,
    TextMuted,
    /// Git-ignored rows: `text.muted` blended toward the sidebar ground.
    TextIgnored,
    Icon,
    IconMuted,
    Accent,
    Link,
    Warning,
    Error,
    Success,
    MarkdownHeading,
    MarkdownStrong,
    MarkdownEmphasis,
    MarkdownLink,
    MarkdownCode,
    MarkdownBlockquote,
    SyntaxComment,
    SyntaxKeyword,
    SyntaxString,
    SyntaxNumber,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColorToken(pub ThemeColorRole);

impl ThemeColorToken {
    #[must_use]
    pub fn rgba(self) -> Rgba {
        current_colors().color(self.0)
    }

    #[must_use]
    pub fn with_alpha(self, alpha: f32) -> Rgba {
        let mut color = self.rgba();
        color.a = alpha.clamp(0.0, 1.0);
        color
    }
}

impl From<ThemeColorToken> for Rgba {
    fn from(value: ThemeColorToken) -> Self {
        value.rgba()
    }
}

impl From<ThemeColorToken> for Hsla {
    fn from(value: ThemeColorToken) -> Self {
        Hsla::from(value.rgba())
    }
}

impl From<ThemeColorToken> for Fill {
    fn from(value: ThemeColorToken) -> Self {
        Hsla::from(value.rgba()).into()
    }
}

impl ThemeColors {
    #[must_use]
    pub const fn color(self, role: ThemeColorRole) -> Rgba {
        match role {
            ThemeColorRole::Background => self.background,
            ThemeColorRole::SidebarBackground | ThemeColorRole::RailBackground => {
                self.sidebar_background
            }
            ThemeColorRole::SurfaceBackground => self.surface_background,
            ThemeColorRole::TabBarBackground => self.tab_bar_background,
            ThemeColorRole::TabActiveBackground => self.tab_active_background,
            ThemeColorRole::TabInactiveBackground => self.tab_inactive_background,
            ThemeColorRole::EditorBackground => self.editor_background,
            ThemeColorRole::EditorForeground => self.editor_foreground,
            ThemeColorRole::EditorSelectionBackground => self.editor_selection_background,
            ThemeColorRole::ElementSelected => self.element_selected,
            ThemeColorRole::ElementHover => self.element_hover,
            ThemeColorRole::CodeBlockBackground => self.editor_code_block_background,
            ThemeColorRole::MinimapCodeBlockBackground => self.minimap_code_block_background,
            ThemeColorRole::SearchMatchBackground => self.search_match_background,
            ThemeColorRole::ActiveSearchMatchBackground => self.active_search_match_background,
            ThemeColorRole::SearchMatchOutline => self.search_match_outline,
            ThemeColorRole::MarkdownHighlightBackground => self.markdown_highlight_background,
            ThemeColorRole::ReadAloudLineBackground => self.read_aloud_line_background,
            ThemeColorRole::CorrectionUnderline => self.spelling_correction_underline,
            ThemeColorRole::ReadOnlyTopbarTint => self.read_only_topbar_tint,
            ThemeColorRole::Border => self.border,
            ThemeColorRole::ScrollbarThumb => self.scrollbar_thumb,
            ThemeColorRole::Text => self.text,
            ThemeColorRole::TextChrome => self.text_chrome,
            ThemeColorRole::TextMuted => self.text_muted,
            ThemeColorRole::TextIgnored => self.text_ignored,
            ThemeColorRole::Icon => self.icon,
            ThemeColorRole::IconMuted => self.icon_muted,
            ThemeColorRole::Accent => self.accent,
            ThemeColorRole::Link => self.link,
            ThemeColorRole::Warning => self.warning,
            ThemeColorRole::Error => self.error,
            ThemeColorRole::Success => self.success,
            ThemeColorRole::MarkdownHeading => self.markdown_heading,
            ThemeColorRole::MarkdownStrong => self.markdown_strong,
            ThemeColorRole::MarkdownEmphasis => self.markdown_emphasis,
            ThemeColorRole::MarkdownLink => self.markdown_link,
            ThemeColorRole::MarkdownCode => self.markdown_code,
            ThemeColorRole::MarkdownBlockquote => self.markdown_blockquote,
            ThemeColorRole::SyntaxComment => self.syntax_comment,
            ThemeColorRole::SyntaxKeyword => self.syntax_keyword,
            ThemeColorRole::SyntaxString => self.syntax_string,
            ThemeColorRole::SyntaxNumber => self.syntax_number,
        }
    }
}

pub fn initialize(cx: &mut App, settings: &AppSettings) {
    let bundle = loader::load_registry();
    let registry = Arc::new(bundle.registry);
    let system_appearance = appearance_from_window(cx.window_appearance());
    let active = registry.resolve_selection(&settings.theme, system_appearance);
    let colors = active.colors;
    cx.set_global(GlobalTheme {
        registry,
        selection: settings.theme.clone(),
        preview_selection: None,
        active,
        system_appearance,
        generation: 1,
        diagnostics: bundle.diagnostics.into(),
    });
    set_current_colors(colors);
}

/// Install color tokens for one window's vault-owned selection without changing the app-global
/// registry/selection. This is the compatibility seam that lets multiple workspace windows render
/// different persisted vault themes while keeping the existing semantic `ThemeColorToken` API.
/// A live Settings preview remains intentionally global so the existing preview contract is
/// preserved; committed windows immediately return to their own selection on the next render.
pub fn sync_selection_color_tokens(cx: &App, selection: &ThemeSelection) {
    if let Some(theme) = cx.try_global::<GlobalTheme>() {
        let effective = theme.preview_selection.as_ref().unwrap_or(selection);
        let active = theme
            .registry
            .resolve_selection(effective, theme.system_appearance);
        set_current_colors(active.colors);
    }
}

#[must_use]
pub fn active_name_for_selection(cx: &App, selection: &ThemeSelection) -> String {
    cx.try_global::<GlobalTheme>()
        .map(|theme| {
            let effective = theme.preview_selection.as_ref().unwrap_or(selection);
            theme
                .registry
                .resolve_selection(effective, theme.system_appearance)
                .name
                .clone()
        })
        .unwrap_or_else(|| DEFAULT_DARK_THEME.to_owned())
}

#[must_use]
pub fn generation(cx: &App) -> u64 {
    cx.try_global::<GlobalTheme>()
        .map_or(0, |theme| theme.generation)
}

#[must_use]
pub fn available_themes(cx: &App) -> Vec<ThemeMeta> {
    cx.try_global::<GlobalTheme>()
        .map_or_else(Vec::new, |theme| theme.registry.list())
}

#[must_use]
pub fn diagnostics(cx: &App) -> Arc<[String]> {
    cx.try_global::<GlobalTheme>().map_or_else(
        || Arc::<[String]>::from(Vec::<String>::new()),
        |theme| theme.diagnostics.clone(),
    )
}

pub fn preview_selection(cx: &mut App, selection: ThemeSelection) {
    let colors = {
        let global = cx.global_mut::<GlobalTheme>();
        let active = global
            .registry
            .resolve_selection(&selection, global.system_appearance);
        global.preview_selection = Some(selection);
        update_active(global, active)
    };
    if let Some(colors) = colors {
        set_current_colors(colors);
        cx.refresh_windows();
    }
}

pub fn commit_selection(cx: &mut App, selection: ThemeSelection) {
    let colors = {
        let global = cx.global_mut::<GlobalTheme>();
        let active = global
            .registry
            .resolve_selection(&selection, global.system_appearance);
        global.selection = selection;
        global.preview_selection = None;
        update_active(global, active)
    };
    if let Some(colors) = colors {
        set_current_colors(colors);
        cx.refresh_windows();
    }
}

pub fn cancel_preview(cx: &mut App) {
    let colors = {
        let global = cx.global_mut::<GlobalTheme>();
        global.preview_selection = None;
        let active = global
            .registry
            .resolve_selection(&global.selection, global.system_appearance);
        update_active(global, active)
    };
    if let Some(colors) = colors {
        set_current_colors(colors);
        cx.refresh_windows();
    }
}

pub fn replace_registry(cx: &mut App, bundle: loader::ThemeLoadBundle) {
    let colors = {
        let global = cx.global_mut::<GlobalTheme>();
        global.registry = Arc::new(bundle.registry);
        global.diagnostics = bundle.diagnostics.into();
        let effective = global
            .preview_selection
            .as_ref()
            .unwrap_or(&global.selection)
            .clone();
        let active = global
            .registry
            .resolve_selection(&effective, global.system_appearance);
        update_active(global, active)
    };
    if let Some(colors) = colors {
        set_current_colors(colors);
    }
    cx.refresh_windows();
}

pub fn on_system_appearance(appearance: WindowAppearance, cx: &mut App) {
    let appearance = appearance_from_window(appearance);
    if cx.try_global::<GlobalTheme>().is_none() {
        return;
    }
    let colors = {
        let global = cx.global_mut::<GlobalTheme>();
        if global.system_appearance == appearance {
            return;
        }
        global.system_appearance = appearance;
        let effective = global
            .preview_selection
            .as_ref()
            .unwrap_or(&global.selection)
            .clone();
        if effective.mode != ThemeModePreference::System {
            return;
        }
        let active = global.registry.resolve_selection(&effective, appearance);
        update_active(global, active)
    };
    if let Some(colors) = colors {
        set_current_colors(colors);
        cx.refresh_windows();
    }
}

fn update_active(global: &mut GlobalTheme, active: Arc<ResolvedTheme>) -> Option<ThemeColors> {
    if global.active.name == active.name && global.active.colors == active.colors {
        return None;
    }
    global.active = active;
    global.generation = global.generation.wrapping_add(1).max(1);
    Some(global.active.colors)
}

#[must_use]
pub const fn appearance_from_window(appearance: WindowAppearance) -> ThemeAppearance {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeAppearance::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeAppearance::Dark,
    }
}

fn current_colors() -> ThemeColors {
    ACTIVE_COLORS.with(Cell::get)
}

fn set_current_colors(colors: ThemeColors) {
    ACTIVE_COLORS.with(|current| current.set(colors));
}

#[cfg(test)]
mod tests {
    use super::{ThemeColorRole, ThemeColors};

    #[test]
    fn semantic_roles_have_built_in_light_and_dark_values() {
        let roles = [
            ThemeColorRole::Background,
            ThemeColorRole::SidebarBackground,
            ThemeColorRole::SurfaceBackground,
            ThemeColorRole::TabBarBackground,
            ThemeColorRole::TabActiveBackground,
            ThemeColorRole::TabInactiveBackground,
            ThemeColorRole::EditorBackground,
            ThemeColorRole::EditorForeground,
            ThemeColorRole::EditorSelectionBackground,
            ThemeColorRole::ElementSelected,
            ThemeColorRole::ElementHover,
            ThemeColorRole::CodeBlockBackground,
            ThemeColorRole::MinimapCodeBlockBackground,
            ThemeColorRole::SearchMatchBackground,
            ThemeColorRole::ActiveSearchMatchBackground,
            ThemeColorRole::SearchMatchOutline,
            ThemeColorRole::MarkdownHighlightBackground,
            ThemeColorRole::ReadAloudLineBackground,
            ThemeColorRole::ReadOnlyTopbarTint,
            ThemeColorRole::Border,
            ThemeColorRole::ScrollbarThumb,
            ThemeColorRole::Text,
            ThemeColorRole::TextChrome,
            ThemeColorRole::TextMuted,
            ThemeColorRole::TextIgnored,
            ThemeColorRole::Icon,
            ThemeColorRole::IconMuted,
            ThemeColorRole::Accent,
            ThemeColorRole::Link,
            ThemeColorRole::Warning,
            ThemeColorRole::Error,
            ThemeColorRole::Success,
            ThemeColorRole::MarkdownHeading,
            ThemeColorRole::MarkdownStrong,
            ThemeColorRole::MarkdownEmphasis,
            ThemeColorRole::MarkdownLink,
            ThemeColorRole::MarkdownCode,
            ThemeColorRole::MarkdownBlockquote,
            ThemeColorRole::SyntaxComment,
            ThemeColorRole::SyntaxKeyword,
            ThemeColorRole::SyntaxString,
            ThemeColorRole::SyntaxNumber,
        ];
        for role in roles {
            let dark = ThemeColors::classic_dark().color(role);
            let light = ThemeColors::light().color(role);
            assert!(dark.a > 0.0);
            assert!(light.a > 0.0);
        }
    }

    /// Iteration 129, item 4: ignored row text is blended halfway from `text.muted` toward the
    /// sidebar ground, so on a light theme it is lighter and on a dark theme it is darker and the
    /// difference from muted text is visible.
    #[test]
    fn ignored_text_moves_toward_the_sidebar_ground_in_both_appearances() {
        let dark = ThemeColors::classic_dark();
        let light = ThemeColors::light();
        let luminance = |color: gpui::Rgba| 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
        assert!(
            luminance(dark.text_ignored) < luminance(dark.text_muted),
            "dark ignored text must be darker than muted text"
        );
        assert!(
            luminance(light.text_ignored) > luminance(light.text_muted),
            "light ignored text must be lighter than muted text"
        );
        assert!(
            luminance(dark.text_ignored) > luminance(dark.sidebar_background)
                && luminance(light.text_ignored) < luminance(light.sidebar_background),
            "ignored text stays between muted text and the sidebar ground"
        );
    }
}
