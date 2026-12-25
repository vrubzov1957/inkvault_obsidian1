use gpui::Rgba;
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};

use super::color::parse_hex_color;

pub const DEFAULT_DARK_THEME: &str = "InkVault Classic Dark";
pub const DEFAULT_LIGHT_THEME: &str = "InkVault Light";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeAppearance {
    Light,
    Dark,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThemeFamilySpec {
    #[serde(rename = "$schema", default)]
    pub schema: Option<String>,
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub themes: Vec<ThemeSpec>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThemeSpec {
    pub name: String,
    pub appearance: ThemeAppearance,
    #[serde(default)]
    pub style: ThemeStyleRefinement,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub struct ColorSpec(pub String);

impl ColorSpec {
    pub fn parse(&self) -> Result<Rgba, String> {
        parse_hex_color(&self.0)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SyntaxStyleSpec {
    pub color: Option<ColorSpec>,
    #[serde(flatten)]
    pub unknown: BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ThemeStyleRefinement {
    #[serde(rename = "background")]
    pub background: Option<ColorSpec>,
    #[serde(rename = "surface.background")]
    pub surface_background: Option<ColorSpec>,
    #[serde(rename = "sidebar.background")]
    pub sidebar_background: Option<ColorSpec>,
    #[serde(rename = "tab_bar.background")]
    pub tab_bar_background: Option<ColorSpec>,
    #[serde(rename = "tab.active_background")]
    pub tab_active_background: Option<ColorSpec>,
    #[serde(rename = "tab.inactive_background")]
    pub tab_inactive_background: Option<ColorSpec>,
    #[serde(rename = "element.hover")]
    pub element_hover: Option<ColorSpec>,
    #[serde(rename = "element.selected")]
    pub element_selected: Option<ColorSpec>,
    #[serde(rename = "border")]
    pub border: Option<ColorSpec>,
    #[serde(rename = "text")]
    pub text: Option<ColorSpec>,
    #[serde(rename = "text.chrome")]
    pub text_chrome: Option<ColorSpec>,
    #[serde(rename = "text.muted")]
    pub text_muted: Option<ColorSpec>,
    /// Forgotten/ignored row text. Defaults to a blend of `text.muted` toward the sidebar ground,
    /// so on a light theme it is lighter and on a dark theme it is darker (iteration 129); a theme
    /// may state it explicitly with `text.ignored`.
    #[serde(rename = "text.ignored")]
    pub text_ignored: Option<ColorSpec>,
    #[serde(rename = "icon")]
    pub icon: Option<ColorSpec>,
    #[serde(rename = "icon.muted")]
    pub icon_muted: Option<ColorSpec>,
    #[serde(rename = "accent")]
    pub accent: Option<ColorSpec>,
    #[serde(rename = "link")]
    pub link: Option<ColorSpec>,
    #[serde(rename = "editor.background")]
    pub editor_background: Option<ColorSpec>,
    #[serde(rename = "editor.foreground")]
    pub editor_foreground: Option<ColorSpec>,
    #[serde(rename = "editor.selection.background")]
    pub editor_selection_background: Option<ColorSpec>,
    #[serde(rename = "editor.code_block.background")]
    pub editor_code_block_background: Option<ColorSpec>,
    #[serde(rename = "minimap.code_block.background")]
    pub minimap_code_block_background: Option<ColorSpec>,
    #[serde(rename = "scrollbar.thumb")]
    pub scrollbar_thumb: Option<ColorSpec>,
    #[serde(rename = "search.match_background")]
    pub search_match_background: Option<ColorSpec>,
    /// The fill and the outline stroke of the one match the find bar is on. Until the iteration-80
    /// correction there was no token for this role, so every theme fell back to the built-in yellow
    /// while the plain match took the theme's own colour -- the active match was the one thing in the
    /// editor the theme could not reach.
    #[serde(rename = "search.active_match_background")]
    pub active_search_match_background: Option<ColorSpec>,
    #[serde(rename = "markdown.highlight_background")]
    pub markdown_highlight_background: Option<ColorSpec>,
    #[serde(rename = "read_aloud.line_background")]
    pub read_aloud_line_background: Option<ColorSpec>,
    /// The straight underline under a word an autocorrection just replaced (iteration 81, item 11).
    ///
    /// Its own role because the mark means something no other colour in the palette means: *this
    /// word was changed a moment ago, and undo puts it back*. Until now it borrowed [`link`], which
    /// is right in the default palette and wrong wherever a theme's link is warm — Horizon's is
    /// `#E95378`, so a corrected word wore the colour of a rejected one. Every built-in variant
    /// states it as a **neutral** a step stronger than its muted text, which is what a temporary
    /// mark wants: noticeable in a glance, and not a diagnosis.
    #[serde(rename = "spelling.correction_underline")]
    pub spelling_correction_underline: Option<ColorSpec>,
    /// The wash the top bar takes while read-only mode is on. Carries its own alpha.
    #[serde(rename = "read_only.topbar_tint")]
    pub read_only_topbar_tint: Option<ColorSpec>,
    #[serde(rename = "warning")]
    pub warning: Option<ColorSpec>,
    #[serde(rename = "error")]
    pub error: Option<ColorSpec>,
    #[serde(rename = "success")]
    pub success: Option<ColorSpec>,
    #[serde(rename = "info")]
    pub info: Option<ColorSpec>,
    #[serde(default)]
    pub syntax: BTreeMap<String, SyntaxStyleSpec>,
    #[serde(flatten)]
    pub unknown: BTreeMap<String, serde_json::Value>,
}

const fn rgba(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 24) & 0xff) as f32 / 255.0,
        g: ((hex >> 16) & 0xff) as f32 / 255.0,
        b: ((hex >> 8) & 0xff) as f32 / 255.0,
        a: (hex & 0xff) as f32 / 255.0,
    }
}

/// The built-in read-only top-bar wash: the light palette's emphasis violet (`#8250DF`) at 16 %.
///
/// The literal the shell used before the tint became a theme role, kept here as the default so every
/// existing theme — bundled or user-written — resolves to exactly the colour it has today. A theme
/// that wants its own names `read_only.topbar_tint` (see `assets/themes/inkvault-aurora.json`).
pub const DEFAULT_READ_ONLY_TOPBAR_TINT: Rgba = Rgba {
    r: 130.0 / 255.0,
    g: 80.0 / 255.0,
    b: 223.0 / 255.0,
    a: 0.16,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeColors {
    pub background: Rgba,
    pub surface_background: Rgba,
    pub sidebar_background: Rgba,
    pub tab_bar_background: Rgba,
    pub tab_active_background: Rgba,
    pub tab_inactive_background: Rgba,
    pub element_hover: Rgba,
    pub element_selected: Rgba,
    pub editor_code_block_background: Rgba,
    pub minimap_code_block_background: Rgba,
    pub search_match_background: Rgba,
    /// The background of the *one* search match the find bar is currently on, as opposed to the
    /// background every match gets.
    ///
    /// Deliberately its own role rather than a brighter use of [`Self::search_match_background`].
    /// The two say different things: the plain colour says "this text matches", the active one says
    /// "and this is the one you are on". Sharing one colour left the counter naming a match the eye
    /// could not pick out of its neighbours, which is exactly the ambiguity the find bar's steppers
    /// were reshaped to remove.
    pub active_search_match_background: Rgba,
    /// The stroke around every find-bar match. A light grey in both palettes.
    ///
    /// The match set has no background of its own -- the outline *is* the highlight -- so this is a
    /// foreground-weight colour rather than a surface one: it has to stay legible as a 1 px line over
    /// the editor background, on top of whatever syntax colour the matched text happens to have. The
    /// alpha keeps a dense set of matches from turning into a grid.
    pub search_match_outline: Rgba,
    pub markdown_highlight_background: Rgba,
    /// Band over the Read Aloud "line being spoken".
    ///
    /// A **translucent wash in the palette's own hue**, not a fixed colour. Every built-in family
    /// names it (iteration 80, item 6): until then only four of the six did, so Classic and Aurora
    /// fell back to the warm default below and the band read as "always yellow" in palettes whose
    /// accent is violet, pink or blue. The fallback stays warm because that is the look Classic
    /// ships, and a family that says nothing still gets it.
    ///
    /// The alpha lives in the 0x2E–0x4D range: high enough to shift the ground under the text
    /// without hiding it, low enough that the row still reads as prose rather than as a selection.
    /// `every_built_in_variant_has_a_translucent_spoken_row_wash` is what keeps a new family from
    /// inheriting the fallback instead of choosing.
    pub read_aloud_line_background: Rgba,
    /// The straight underline under a word an autocorrection just replaced.
    ///
    /// Deliberately **neutral** in every built-in palette and deliberately not [`Self::link`]: the
    /// mark says "changed just now, undo restores it", and a hue borrowed from another meaning makes
    /// it say that meaning instead. Horizon is the case that named the role — its link is a warm
    /// red, so every corrected word read as an error.
    pub spelling_correction_underline: Rgba,
    /// The wash the top bar takes while read-only mode is on, composited over the bar's ground.
    ///
    /// Its own role so a theme family can name the cast (ADR-0065 originally made it a fixed literal
    /// on purpose; iteration 64 gives it to the theme). The built-in default is the violet every
    /// InkVault theme has always used, so a theme that does not name `read_only.topbar_tint` is
    /// unchanged.
    pub read_only_topbar_tint: Rgba,
    pub border: Rgba,
    pub scrollbar_thumb: Rgba,
    pub text: Rgba,
    pub text_chrome: Rgba,
    pub text_muted: Rgba,
    /// Git-ignored rows: `text.muted` blended halfway toward `sidebar.background`. Precomputed
    /// for the two fallback palettes to the same 8-bit values `apply_refinement` derives.
    pub text_ignored: Rgba,
    pub icon: Rgba,
    pub icon_muted: Rgba,
    pub accent: Rgba,
    pub link: Rgba,
    pub warning: Rgba,
    pub error: Rgba,
    pub success: Rgba,
    pub info: Rgba,
    pub editor_background: Rgba,
    pub editor_foreground: Rgba,
    pub editor_selection_background: Rgba,
    pub markdown_heading: Rgba,
    pub markdown_strong: Rgba,
    pub markdown_emphasis: Rgba,
    pub markdown_link: Rgba,
    pub markdown_code: Rgba,
    pub markdown_blockquote: Rgba,
    pub syntax_comment: Rgba,
    pub syntax_keyword: Rgba,
    pub syntax_string: Rgba,
    pub syntax_number: Rgba,
}

impl ThemeColors {
    #[must_use]
    pub const fn classic_dark() -> Self {
        Self {
            background: rgba(0x1c2127ff),
            surface_background: rgba(0x282c34ff),
            sidebar_background: rgba(0x181c20ff),
            tab_bar_background: rgba(0x282c34ff),
            tab_active_background: rgba(0x1c2127ff),
            // Iteration 88: the inactive ground is *darker* than the editor and the active tab,
            // so a tab recedes into a shelf under the strip instead of lifting off it. Iteration
            // 91's second correction states the step as a perceptual one — six points of CIE L*
            // (see the tab-ground contract in the loader) — which is what `#111518` is for this
            // palette; the JSON value it must keep matching byte for byte moved with it.
            tab_inactive_background: rgba(0x111518ff),
            element_hover: rgba(0x252a31ff),
            element_selected: rgba(0x272b2fff),
            editor_code_block_background: rgba(0x282c34ff),
            minimap_code_block_background: rgba(0x343a44ff),
            search_match_background: rgba(0x6f5d24ff),
            // The iteration-80 correction states the role in the theme JSON (`#9A7E30FF`); the
            // emergency fallback has to keep matching the portable classic palette byte for byte.
            active_search_match_background: rgba(0x9a7e30ff),
            search_match_outline: rgba(0xc3ccd8a6),
            markdown_highlight_background: rgba(0x5f5224cc),
            read_aloud_line_background: rgba(0xffe9a33c),
            // Stated byte for byte by `inkvault-classic.json` (the test pinning the fallback and the
            // portable palette to the same values caught the divergence the last time one moved).
            spelling_correction_underline: rgba(0xa8b0bbff),
            read_only_topbar_tint: DEFAULT_READ_ONLY_TOPBAR_TINT,
            border: rgba(0x35393fff),
            scrollbar_thumb: rgba(0x70778099),
            text: rgba(0xdadadaff),
            text_chrome: rgba(0xbfc6cfff),
            text_muted: rgba(0x9aa1aaff),
            text_ignored: rgba(0x595f65ff),
            icon: rgba(0xbfc6cfff),
            icon_muted: rgba(0x9aa1aaff),
            accent: rgba(0xff82b2ff),
            link: rgba(0x2f80f2ff),
            warning: rgba(0xe5b567ff),
            error: rgba(0xe06c75ff),
            success: rgba(0x98c379ff),
            info: rgba(0x61afefff),
            editor_background: rgba(0x1c2127ff),
            editor_foreground: rgba(0xdadadaff),
            editor_selection_background: rgba(0x313f5cff),
            markdown_heading: rgba(0x2f80f2ff),
            markdown_strong: rgba(0xff82b2ff),
            markdown_emphasis: rgba(0xff82b2ff),
            markdown_link: rgba(0x2f80f2ff),
            markdown_code: rgba(0xd7dae0ff),
            markdown_blockquote: rgba(0x9aa1aaff),
            syntax_comment: rgba(0x7f8790ff),
            syntax_keyword: rgba(0xc678ddff),
            syntax_string: rgba(0x98c379ff),
            syntax_number: rgba(0xd19a66ff),
        }
    }

    #[must_use]
    pub const fn light() -> Self {
        Self {
            background: rgba(0xfcfcfdff),
            surface_background: rgba(0xf1f3f5ff),
            sidebar_background: rgba(0xf4f5f7ff),
            tab_bar_background: rgba(0xeceff2ff),
            tab_active_background: rgba(0xfcfcfdff),
            // Iteration 88: the light-appearance counterpart of the dark change above. The
            // inactive tab is a shade *darker* than the white editor, so it recedes below the
            // strip; the active tab stays the editor colour. Iteration 91's second correction
            // states the step as the same six points of CIE L* the loader's tab-ground contract
            // demands, which is what `#E9EBEC` is — the same value the bundled InkVault Light
            // carries, so the emergency palette does not ship a contrast the real theme left
            // behind.
            tab_inactive_background: rgba(0xe9ebecff),
            element_hover: rgba(0xe9edf2ff),
            element_selected: rgba(0xe1e6ecff),
            editor_code_block_background: rgba(0xf1f3f5ff),
            minimap_code_block_background: rgba(0xdde3eaff),
            search_match_background: rgba(0xf2d96b99),
            active_search_match_background: rgba(0xf5b942e6),
            search_match_outline: rgba(0x6b7684b3),
            markdown_highlight_background: rgba(0xffe98acc),
            read_aloud_line_background: rgba(0xf2c94c4d),
            spelling_correction_underline: rgba(0x7c8794ff),
            read_only_topbar_tint: DEFAULT_READ_ONLY_TOPBAR_TINT,
            border: rgba(0xd0d5ddff),
            scrollbar_thumb: rgba(0x7b849080),
            text: rgba(0x24292fff),
            text_chrome: rgba(0x4c5561ff),
            text_muted: rgba(0x69727cff),
            text_ignored: rgba(0xafb4baff),
            icon: rgba(0x4c5561ff),
            icon_muted: rgba(0x69727cff),
            accent: rgba(0xb72c6dff),
            link: rgba(0x0969daff),
            warning: rgba(0x9a6700ff),
            error: rgba(0xcf222eff),
            success: rgba(0x1a7f37ff),
            info: rgba(0x0969daff),
            editor_background: rgba(0xfcfcfdff),
            editor_foreground: rgba(0x24292fff),
            editor_selection_background: rgba(0xd4e1f5ff),
            markdown_heading: rgba(0x0969daff),
            markdown_strong: rgba(0xb72c6dff),
            markdown_emphasis: rgba(0x8250dfff),
            markdown_link: rgba(0x0969daff),
            markdown_code: rgba(0x3a4653ff),
            markdown_blockquote: rgba(0x69727cff),
            syntax_comment: rgba(0x69727cff),
            syntax_keyword: rgba(0x8250dfff),
            syntax_string: rgba(0x116329ff),
            syntax_number: rgba(0x953800ff),
        }
    }

    #[must_use]
    pub fn contrast_warnings(self, theme_name: &str) -> Vec<String> {
        let pairs = [
            ("text/background", self.text, self.background),
            ("text.muted/background", self.text_muted, self.background),
            (
                "editor.foreground/editor.background",
                self.editor_foreground,
                self.editor_background,
            ),
        ];
        pairs
            .into_iter()
            .filter_map(|(label, foreground, background)| {
                let ratio = contrast_ratio(foreground, background);
                (ratio < 4.5).then(|| {
                    format!(
                        "theme {theme_name:?}: {label} contrast is {ratio:.2}:1 (recommended >= 4.5:1)"
                    )
                })
            })
            .collect()
    }

    pub fn apply_refinement(
        &mut self,
        style: &ThemeStyleRefinement,
        theme_name: &str,
        diagnostics: &mut Vec<String>,
    ) -> Result<(), String> {
        macro_rules! apply {
            ($field:ident, $token:literal) => {
                if let Some(spec) = &style.$field {
                    self.$field = spec.parse().map_err(|error| {
                        format!("theme {theme_name:?} token {}: {error}", $token)
                    })?;
                }
            };
        }

        apply!(background, "background");
        apply!(surface_background, "surface.background");
        apply!(sidebar_background, "sidebar.background");
        apply!(tab_bar_background, "tab_bar.background");
        apply!(tab_active_background, "tab.active_background");
        apply!(tab_inactive_background, "tab.inactive_background");
        apply!(element_hover, "element.hover");
        apply!(element_selected, "element.selected");
        apply!(border, "border");
        apply!(text, "text");
        apply!(text_chrome, "text.chrome");
        apply!(text_muted, "text.muted");
        apply!(text_ignored, "text.ignored");
        apply!(icon, "icon");
        apply!(icon_muted, "icon.muted");
        apply!(accent, "accent");
        apply!(link, "link");
        apply!(editor_background, "editor.background");
        apply!(editor_foreground, "editor.foreground");
        apply!(editor_selection_background, "editor.selection.background");
        apply!(editor_code_block_background, "editor.code_block.background");
        apply!(
            minimap_code_block_background,
            "minimap.code_block.background"
        );
        apply!(scrollbar_thumb, "scrollbar.thumb");
        apply!(search_match_background, "search.match_background");
        apply!(
            active_search_match_background,
            "search.active_match_background"
        );
        apply!(
            markdown_highlight_background,
            "markdown.highlight_background"
        );
        apply!(read_aloud_line_background, "read_aloud.line_background");
        apply!(
            spelling_correction_underline,
            "spelling.correction_underline"
        );
        apply!(read_only_topbar_tint, "read_only.topbar_tint");
        apply!(warning, "warning");
        apply!(error, "error");
        apply!(success, "success");
        apply!(info, "info");

        for key in style.unknown.keys() {
            diagnostics.push(format!(
                "theme {theme_name:?}: unknown color token {key:?} ignored"
            ));
        }

        for (key, value) in &style.syntax {
            if !value.unknown.is_empty() {
                diagnostics.push(format!(
                    "theme {theme_name:?} syntax {key:?}: unsupported style properties ignored"
                ));
            }
            let Some(color) = &value.color else {
                continue;
            };
            let color = color
                .parse()
                .map_err(|error| format!("theme {theme_name:?} syntax {key:?}: {error}"))?;
            match key.as_str() {
                "markdown.heading" => self.markdown_heading = color,
                "markdown.strong" => self.markdown_strong = color,
                "markdown.emphasis" => self.markdown_emphasis = color,
                "markdown.link" | "markdown.link_url" => self.markdown_link = color,
                "markdown.code" | "markdown.code_block" => self.markdown_code = color,
                "markdown.blockquote" => self.markdown_blockquote = color,
                "code.comment" => self.syntax_comment = color,
                "code.keyword" => self.syntax_keyword = color,
                "code.string" => self.syntax_string = color,
                "code.number" => self.syntax_number = color,
                _ => diagnostics.push(format!(
                    "theme {theme_name:?}: unknown syntax token {key:?} ignored"
                )),
            }
        }

        // A theme may override the generic text role without separately spelling editor text.
        if style.text.is_some() && style.editor_foreground.is_none() {
            self.editor_foreground = self.text;
        }
        if style.text_chrome.is_some() && style.icon.is_none() {
            self.icon = self.text_chrome;
        }
        if style.text_muted.is_some() && style.icon_muted.is_none() {
            self.icon_muted = self.text_muted;
        }
        // Derived after every other token so a theme that changes its sidebar ground or muted text
        // gets a matching ignored colour without a new token in every bundled JSON file.
        if style.text_ignored.is_none() {
            self.text_ignored = ignored_text_color(self.text_muted, self.sidebar_background);
        }
        Ok(())
    }
}

/// How far ignored row text moves from `text.muted` toward `sidebar.background`.
const IGNORED_TEXT_BACKGROUND_MIX: f32 = 0.5;

/// The theme-derived colour of a git-ignored row.
///
/// One blend, computed once when a theme is resolved and never on a render path. Rounding to
/// 8-bit channels keeps the fallback palettes and the portable classic theme byte-identical.
fn ignored_text_color(text_muted: Rgba, sidebar_background: Rgba) -> Rgba {
    let mix = |foreground: f32, background: f32| {
        let value = foreground * (1.0 - IGNORED_TEXT_BACKGROUND_MIX)
            + background * IGNORED_TEXT_BACKGROUND_MIX;
        ((value * 255.0).round() / 255.0).clamp(0.0, 1.0)
    };
    Rgba {
        r: mix(text_muted.r, sidebar_background.r),
        g: mix(text_muted.g, sidebar_background.g),
        b: mix(text_muted.b, sidebar_background.b),
        a: 1.0,
    }
}

fn contrast_ratio(foreground: Rgba, background: Rgba) -> f32 {
    let foreground = relative_luminance(foreground);
    let background = relative_luminance(background);
    let lighter = foreground.max(background);
    let darker = foreground.min(background);
    (lighter + 0.05) / (darker + 0.05)
}

fn relative_luminance(color: Rgba) -> f32 {
    fn linear(channel: f32) -> f32 {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeSource {
    Fallback,
    BuiltIn,
    User(PathBuf),
}

#[derive(Clone, Debug)]
pub struct ResolvedTheme {
    pub name: String,
    pub family: String,
    pub author: Option<String>,
    pub appearance: ThemeAppearance,
    pub colors: ThemeColors,
    pub source: ThemeSource,
}

#[derive(Clone, Debug)]
pub struct ThemeMeta {
    pub name: String,
    pub family: String,
    pub author: Option<String>,
    pub appearance: ThemeAppearance,
    pub source: ThemeSource,
    /// The resolved palette, kept with the metadata so Settings can draw a live preview card
    /// without resolving the theme a second time (iteration 128, item 8).
    pub colors: ThemeColors,
}

impl From<&ResolvedTheme> for ThemeMeta {
    fn from(theme: &ResolvedTheme) -> Self {
        Self {
            name: theme.name.clone(),
            family: theme.family.clone(),
            author: theme.author.clone(),
            appearance: theme.appearance,
            source: theme.source.clone(),
            colors: theme.colors,
        }
    }
}
