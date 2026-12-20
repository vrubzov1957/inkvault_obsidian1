use crate::VaultRelativePath;
use crate::vault::TreeLabelColor;
use atomic_write_file::AtomicWriteFile;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const RECENT_FILE_VIEW_LIMIT: usize = 200;
pub const SPOTLIGHT_FRECENCY_LIMIT: usize = 200;
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
pub const SIDEBAR_MAX_WIDTH: f32 = 480.0;
pub const SIDEBAR_DEFAULT_WIDTH: f32 = 280.0;
/// The right pane is narrower than the left sidebar by default: it holds navigation chrome, not the
/// vault tree.
pub const RIGHT_PANE_MIN_WIDTH: f32 = 160.0;
pub const RIGHT_PANE_MAX_WIDTH: f32 = 480.0;
pub const RIGHT_PANE_DEFAULT_WIDTH: f32 = 240.0;
pub const UI_ZOOM_MIN: f32 = 0.75;
pub const UI_ZOOM_MAX: f32 = 1.50;
pub const MINIMAP_DEFAULT_WIDTH: f32 = 48.0;
pub const MINIMAP_WIDTH_MIN: f32 = 40.0;
pub const MINIMAP_WIDTH_MAX: f32 = 96.0;
pub const MINIMAP_WIDTH_STEP: f32 = 8.0;
const LEGACY_MINIMAP_DEFAULT_WIDTH: f32 = 88.0;

pub const APP_SETTINGS_SCHEMA: u32 = 14;
pub const DEFAULT_UI_FONT_FAMILY: &str = "PT Sans";
pub const DEFAULT_TREE_FONT_FAMILY: &str = "PT Sans";
pub const DEFAULT_EDITOR_FONT_FAMILY: &str = "PT Sans";
pub const DEFAULT_CODE_FONT_FAMILY: &str = "PT Mono";
pub const DEFAULT_UI_FONT_SIZE: f32 = 13.0;
pub const DEFAULT_TREE_FONT_SIZE: f32 = 13.5;
pub const DEFAULT_EDITOR_FONT_SIZE: f32 = 16.0;
/// How much smaller fenced code is than the editor text by default (iteration 116). The reader's
/// report was that a block set at exactly the prose size reads louder than the paragraph around it;
/// two points below is the "slightly smaller" default they asked for, and the setting still has the
/// full −6..12 range.
pub const DEFAULT_CODE_FONT_SIZE_OFFSET: f32 = -2.0;

/// Stable Read Aloud instruction presets. The persisted value remains the provider-facing
/// instruction string so the existing `inkvault:tts-provider@0.1.0` ABI does not need to change.
/// The sidebar maps these exact values to human labels and treats any other non-empty value as a
/// legacy/custom instruction.
///
/// The empty value is the default: InkVault then sends no `instructions` field at all, which is the
/// only style request every supported engine accepts. OmniVoice in particular validates its
/// `instruct` against a closed tag vocabulary and answers `400` for prose, so a narration style must
/// be an explicit user choice rather than a silent default.
pub const READ_ALOUD_STYLE_AUTO: &str = "";
pub const READ_ALOUD_STYLE_NARRATOR: &str = "Professional narrator. Read clearly and naturally with a steady pace, consistent volume, and consistent emotion across all segments. Preserve the language of the text and use native pronunciation; do not switch languages or add a foreign accent.";
pub const READ_ALOUD_STYLE_NEUTRAL: &str = "Neutral clear reading. Keep a steady pace and volume across all segments. Preserve the language of the text and use native pronunciation; do not switch languages or add a foreign accent.";
pub const READ_ALOUD_STYLE_CALM: &str = "Calm warm narration. Keep the delivery measured and even across all segments, with clear diction and natural pauses. Preserve the language of the text and use native pronunciation; do not switch languages or add a foreign accent.";
pub const READ_ALOUD_STYLE_EXPRESSIVE: &str = "Expressive audiobook narration with natural emphasis, while keeping voice, volume, pace, and emotion coherent across all segments. Preserve the language of the text and use native pronunciation; do not switch languages or add a foreign accent.";

pub const READ_ALOUD_STYLE_PRESETS: [(&str, &str); 5] = [
    ("Auto", READ_ALOUD_STYLE_AUTO),
    ("Narrator", READ_ALOUD_STYLE_NARRATOR),
    ("Neutral", READ_ALOUD_STYLE_NEUTRAL),
    ("Calm", READ_ALOUD_STYLE_CALM),
    ("Expressive", READ_ALOUD_STYLE_EXPRESSIVE),
];

#[must_use]
pub fn read_aloud_style_label(style: &str) -> &'static str {
    READ_ALOUD_STYLE_PRESETS
        .iter()
        .find_map(|(label, value)| (*value == style).then_some(*label))
        .unwrap_or("Custom")
}

#[must_use]
pub fn next_read_aloud_style(style: &str) -> &'static str {
    let current = READ_ALOUD_STYLE_PRESETS
        .iter()
        .position(|(_, value)| *value == style);
    let next = current.map_or(0, |index| (index + 1) % READ_ALOUD_STYLE_PRESETS.len());
    READ_ALOUD_STYLE_PRESETS[next].1
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MinimapMode {
    #[default]
    Off,
    Auto,
    Always,
}

/// What the right-hand pane is showing.
///
/// Two variants today. It exists as an enum rather than a bool because the pane is a host for
/// several possible contents — an outline and the vertical tab list now, a chat panel or a
/// plugin-contributed surface later — and every one of those is a mode of the same pane, sharing its
/// width, its toggle and its position in the window. Adding one must not mean a second pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RightPaneMode {
    /// Headings of the active note, each one a navigation target.
    #[default]
    Outline,
    /// The open tabs, as a vertical list (iteration 87, item 9).
    ///
    /// A second *view* of the one tab model, not a second tab model: the rows activate, close, lock,
    /// colour, reorder and open the same context menu as the strip, through the same operations, so
    /// a change made in either place is a change in both. It is a mode rather than a replacement for
    /// the strip because the two answer different questions — the strip says "what is open" in the
    /// width it has, and the list says the same thing with room for the names.
    Tabs,
}

impl RightPaneMode {
    /// Every mode the pane can show, in the order the switcher presents them.
    pub const ALL: &'static [Self] = &[Self::Outline, Self::Tabs];

    /// Whether this mode is available with the vertical tab list switched `vertical_tabs`.
    ///
    /// The first mode that can be *turned off*, so the question had to become a method rather than
    /// a constant list. The answer is consulted twice and both times from the same place: the
    /// switcher draws only the modes this admits, and [`AppSettings::normalize`] falls back to
    /// [`Self::Outline`] when the stored mode is no longer admitted. One predicate, so the button
    /// that is drawn and the mode that is stored cannot disagree.
    #[must_use]
    pub const fn enabled(self, vertical_tabs: bool) -> bool {
        match self {
            Self::Outline => true,
            Self::Tabs => vertical_tabs,
        }
    }

    /// Human-readable name for the switcher's tooltip.
    ///
    /// The *persisted* identifier is the serde name (`"outline"`, from `rename_all = "snake_case"`),
    /// which is what a settings file and a future plugin manifest would name. This is the label the
    /// user reads, so the two are deliberately separate: renaming one must not migrate the other.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Outline => "Outline",
            Self::Tabs => "Tabs",
        }
    }
}

/// The language the interface is drawn in (iteration 94, item 5).
///
/// The type lives here, beside [`AppSettings`], because the *preference* is persisted in that file and
/// the core owns it. The catalogs do not: they are `crates/app/assets/locales/<code>.json`, because
/// the strings in them are the interface's, and the core has no interface.
///
/// A catalog is allowed to be **partial**. Every message id is its own English text, so a language
/// that has not translated a message falls back to the id and reads as English — which is why the
/// English table can be empty rather than a copy of the source. That is the whole reason the source
/// text is the key: a missing translation is a sentence in the wrong language, never a blank label or
/// a raw key on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// The source language. Its table is empty by construction.
    #[default]
    En,
    /// Russian.
    Ru,
}

impl Language {
    /// Every language this build ships, in the order a picker presents them.
    pub const ALL: &'static [Self] = &[Self::En, Self::Ru];

    /// The persisted identifier, and the catalog file's stem (`ru.json`).
    ///
    /// Separate from the reader-facing name for the same reason [`RightPaneMode::label`] is separate
    /// from its serde name: renaming one must not migrate the other.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    /// The language's name **in that language**, which is never translated.
    ///
    /// A reader who has landed in a language they cannot read has to be able to recognise their own
    /// in the list, so this is the one string in the interface that must not go through `tr`.
    #[must_use]
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TtsRequestMode {
    /// Let the host choose from provider characteristics. Local OpenAI-compatible synthesis is
    /// serialized because it commonly fronts one GPU; remote providers keep bounded parallel
    /// lookahead.
    #[default]
    Auto,
    Sequential,
    Parallel,
}

impl TtsRequestMode {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Sequential,
            Self::Sequential => Self::Parallel,
            Self::Parallel => Self::Auto,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Sequential => "Sequential",
            Self::Parallel => "Parallel",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeModePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsSectionPreference {
    #[default]
    General,
    Appearance,
    Interface,
    Editor,
    FilesAndLinks,
    UserDictionary,
    Hotkeys,
    CorePlugins,
    CommunityPlugins,
    /// The build's own facts (iteration 104, item 2). Persisted like every other section so
    /// reopening Settings returns the reader where they left it; a file written before this section
    /// existed deserialises to `General` exactly as it did before.
    About,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ThemeSelection {
    pub mode: ThemeModePreference,
    pub light: String,
    pub dark: String,
}

/// The dark appearance a fresh profile starts on (iteration 94, item 3).
///
/// A name rather than a palette: the palette lives in `assets/themes/inkvault-horizon.json` and the
/// registry resolves it, so this constant and the theme file are the two ends of one fact. The light
/// default is unchanged — the reader asked for the classic light to stay — which is why only the
/// dark name is spelled out here.
pub const DEFAULT_DARK_APPEARANCE: &str = "Horizon Dark";
/// The light appearance a fresh profile starts on. Unchanged by iteration 94.
pub const DEFAULT_LIGHT_APPEARANCE: &str = "InkVault Light";
/// The dark appearance every build before iteration 94 shipped as the default.
///
/// Kept as a named constant because the schema-14 migration has to recognise *exactly* this value:
/// a stored name that equals the old default is indistinguishable from a name nobody ever chose,
/// and that is the only case the migration is allowed to touch.
pub const PREVIOUS_DEFAULT_DARK_APPEARANCE: &str = "InkVault Classic Dark";

impl Default for ThemeSelection {
    fn default() -> Self {
        Self {
            mode: ThemeModePreference::System,
            light: DEFAULT_LIGHT_APPEARANCE.into(),
            dark: DEFAULT_DARK_APPEARANCE.into(),
        }
    }
}

impl<'de> Deserialize<'de> for ThemeSelection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Compat {
            Legacy(String),
            Current {
                #[serde(default)]
                mode: ThemeModePreference,
                #[serde(default = "default_light_theme_name")]
                light: String,
                #[serde(default = "default_dark_theme_name")]
                dark: String,
            },
        }

        let selection = match Compat::deserialize(deserializer)? {
            Compat::Legacy(value) => {
                let mode = match value.trim().to_ascii_lowercase().as_str() {
                    "light" => ThemeModePreference::Light,
                    "dark" => ThemeModePreference::Dark,
                    _ => ThemeModePreference::System,
                };
                Self {
                    mode,
                    ..Self::default()
                }
            }
            Compat::Current { mode, light, dark } => Self { mode, light, dark },
        };
        Ok(selection)
    }
}

fn default_light_theme_name() -> String {
    ThemeSelection::default().light
}

fn default_dark_theme_name() -> String {
    ThemeSelection::default().dark
}

impl MinimapMode {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Auto,
            Self::Auto => Self::Always,
            Self::Always => Self::Off,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Auto => "Auto",
            Self::Always => "Always",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadAloudSettings {
    /// Empty for the built-in system speech backend; otherwise the owning installed plugin id.
    pub plugin_id: String,
    pub provider: String,
    pub voice: String,
    pub model: String,
    pub speed: f32,
    /// Provider-facing instruction. Empty (`Auto`) is the default and means no `instructions` field
    /// is sent at all; `READ_ALOUD_STYLE_PRESETS` maps the built-in narration presets to labels.
    pub style: String,
    /// Host-side provider admission. `Auto` serializes local OpenAI-compatible requests while
    /// allowing bounded parallel lookahead for remote providers such as Edge/OpenAI/Gemini.
    pub request_mode: TtsRequestMode,
    /// User-facing target for the shared playback/recording chunk planner. The planner derives
    /// safe min/max bounds and still enforces the provider hard cap.
    pub chunk_target_chars: usize,
    pub follow: bool,
    /// Provider+origin consent keys. API credentials are stored separately in the OS credential store.
    pub approved_origins: Vec<String>,
    /// The proxy every plugin TTS request goes through, as the reader typed it: `socks5h://host:port`,
    /// `socks5://host:port`, `http://host:port`, or a bare `host:port`.
    ///
    /// Stored as the raw string rather than as a parsed address, so a half-typed value survives a
    /// settings write and the reader can keep editing it. An empty value — and an unusable one —
    /// both mean a direct connection; the resolution lives in `crate::plugins::proxy` on the app
    /// side, and the settings row is where the difference is explained to the reader.
    pub network_proxy: String,
}

impl Default for ReadAloudSettings {
    fn default() -> Self {
        Self {
            plugin_id: String::new(),
            provider: "system".into(),
            voice: String::new(),
            model: String::new(),
            speed: 1.0,
            style: READ_ALOUD_STYLE_AUTO.into(),
            request_mode: TtsRequestMode::Auto,
            chunk_target_chars: crate::speech::TARGET_SPEECH_SEGMENT_CHARS,
            follow: true,
            approved_origins: Vec::new(),
            network_proxy: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub schema: u32,
    pub theme: ThemeSelection,
    /// The interface language (iteration 94, item 5).
    ///
    /// A plain field with the container's `#[serde(default)]`, so a settings file written before this
    /// existed reads as [`Language::En`] — which is the source language and therefore exactly what
    /// that file was displaying. No schema bump is needed: the absence of the field and the value
    /// `en` mean the same thing, and neither one changes what the reader sees.
    pub language: Language,
    /// Editor font size. The serialized field name is retained for schema-1 compatibility.
    pub font_size: f32,
    pub ui_font_family: String,
    pub tree_font_family: String,
    pub editor_font_family: String,
    /// Font family used only for fenced code blocks.
    pub code_font_family: String,
    /// Points added to (or subtracted from) the editor font size for fenced code blocks.
    ///
    /// Relative rather than absolute, so changing the editor size keeps the reader's relationship
    /// between prose and code. [`DEFAULT_CODE_FONT_SIZE_OFFSET`] is a little smaller than the editor
    /// by default; `0` means a code block is exactly the editor's size. Additive with the container's
    /// serde default, so a settings file written before it reads as the default (iteration 112,
    /// item 14; the default moved to −2 in iteration 116).
    pub code_font_size_offset: f32,
    /// Whether a fenced code block soft-wraps a long line at the column edge.
    ///
    /// On by default, which is the shape the editor has always had. Off means a long line keeps its
    /// own width and the block gains horizontal scrolling: the reader can pan sideways with the same
    /// trackpad gesture a wide table takes, so a minified JSON line or a long shell command can be
    /// read to its end without turning one row into twenty (iteration 116, item 2).
    pub code_block_wrap: bool,
    /// Use the active vault's own spelling dictionary (`<vault>/.inkvault/spelling.txt`) in
    /// addition to the user-wide one, and write newly added words there.
    ///
    /// Off by default, so opening a vault cannot change what the spell-checker accepts until the
    /// reader asks for it (iteration 112, item 10). The file is one word per line and travels with
    /// the vault, which is the point: the vocabulary of a project belongs beside its notes.
    pub vault_spelling_dictionary: bool,
    pub ui_font_size: f32,
    pub tree_font_size: f32,
    /// Application-wide logical zoom. `1.0` is the baseline UI scale.
    pub ui_zoom: f32,
    pub sidebar_width: f32,
    pub sidebar_visible: bool,
    /// Show the name-filter input above the file tree, the flat file list and the outline
    /// headings (iteration 80, item 4).
    ///
    /// One row for all three fields on purpose: they are one feature — narrow a list of names that
    /// is already on screen — and three switches would ask the reader the same question three times.
    /// The font picker's filter in the Settings window is *not* this row's business and is always
    /// visible; a picker the reader cannot narrow is a catalog they have to scroll.
    pub name_filters_visible: bool,
    /// Show the panels' action rows: the create-file and sort toolbar under the sidebar's file
    /// list, and the mode switcher at the bottom of the right pane (iteration 80, item 4).
    ///
    /// Both strips are the same kind of chrome — a row of small buttons at the edge of a panel —
    /// and both have their function reachable elsewhere (the file is created by the tree's context
    /// menu, the pane's mode changes in Settings), so one row governs both.
    pub sidebar_actions_visible: bool,
    pub show_status_bar: bool,
    /// Show the bottom bar as a whole — its readouts *and* the sidebar toggles that live in it
    /// (iteration 80, item 4).
    ///
    /// Separate from [`Self::show_status_bar`] on purpose: that flag gates the readouts child and
    /// never a surface (ADR-0054 §3), because a readout preference is a statement about information,
    /// not about chrome. A whole-bar row is a statement about chrome, so it needs its own
    /// preference rather than a second meaning bolted onto the old one.
    pub status_bar_visible: bool,
    /// Global rendered-reading toggle. It follows the workspace rather than individual notes.
    pub reading_mode: bool,
    /// Global read-only lock. It blocks every editor mutation while leaving the caret, the selection
    /// and the rendered formatting exactly as they are — unlike `reading_mode`, which changes the
    /// presentation rather than the permissions. It follows the workspace rather than individual
    /// notes, so every note the reader navigates to is locked as well.
    pub read_only_mode: bool,
    /// Use the host operating system spelling dictionaries for editor typo decoration. Supported
    /// platform adapters are macOS AppKit and the Windows Spell Checking API.
    pub spellcheck: bool,
    /// Offer a one-keystroke correction popup above the line being typed on (handbook §5.4).
    ///
    /// Independent of `spellcheck` on purpose. The popup is driven by the bundled dictionaries and
    /// the vault's own vocabulary, so it works on every platform — including Linux, where the
    /// system spell-checking API does not exist — and turning the system decoration off is a
    /// statement about the underline, not about whether the reader wants the suggestion.
    ///
    /// A container-level `#[serde(default)]` gives a settings file written before this field existed
    /// the value in `Default`, which is `true`: the feature is the point of the iteration, and a
    /// reader who does not want it can turn it off in one click.
    pub spelling_autocorrect_popup: bool,
    pub minimap_mode: MinimapMode,
    /// Enable typo and keyboard-layout correction in global/Spotlight search.
    /// When disabled, search remains strictly literal as typed.
    pub loose_search: bool,
    /// Host-rendered Read Aloud provider/voice/model controls; secrets are never serialized here.
    pub read_aloud: ReadAloudSettings,
    /// Stable activity-rail order for built-in InkVault actions. Unknown values are retained so a
    /// newer build does not lose preferences when settings are opened by an older compatible
    /// build; the UI filters to the built-ins it actually knows how to render.
    pub activity_rail_system_order: Vec<String>,
    /// Stable activity-rail order for Community Plugin command contributions. Entries use the
    /// host-owned `plugin-id::command-id` key; disabled plugins remain in the preference so their
    /// previous position is restored when they are enabled again.
    pub activity_rail_plugin_order: Vec<String>,
    /// Automatically commit all Git-reported changes in the active vault. Zero disables it.
    /// The worker uses only `git status` output; InkVault never scans arbitrary files to infer
    /// changes for this feature.
    ///
    /// Since iteration 85 the timer no longer commits *everything* Git reports: notes and the
    /// vault's own `.inkvault/vault.json` always travel, a rescued copy in `.inkvault/trash/`
    /// always travels, and media is opted into with [`Self::git_auto_commit_media`].
    pub git_auto_commit_interval_minutes: u32,
    /// Whether the timed auto-commit also records media — every file that is not a note and not the
    /// vault's own configuration.
    ///
    /// **Off by default** since iteration 109 (iteration 104 had made it on). The timer protects the
    /// reader's notes, and a media file can be large: a pasted picture or a video is work the reader
    /// may not want in history yet, and a 15-minute timer that silently records it is a surprise.
    /// Media only ever travels through Git LFS (`is_media_path` in `git/command.rs` is the one rule,
    /// and the managed `.gitattributes` block is written from it), so turning this on cannot fold raw
    /// blobs into history; it only decides whether the timer picks media up at all.
    ///
    /// A plain `bool` with the container's serde default, so a file that never carried the field
    /// reads the current default — off. That is deliberate: a reader upgrading from an earlier build
    /// gets the calm default rather than an automatic commit of every picture they ever pasted.
    /// Turning it on is stored as `true` like any other preference and stays on.
    pub git_auto_commit_media: bool,
    /// Show physical source-line numbers in the editor gutter.
    pub show_line_numbers: bool,
    /// Keep the editor content centered at the readable-column cap instead of filling the viewport.
    pub limit_editor_width: bool,
    /// Keep Markdown syntax markers visible even when the caret is elsewhere.
    pub show_markdown_source: bool,
    /// Show the navigation-flow tab strip below the workspace command bar.
    ///
    /// This is the **horizontal** strip. Since iteration 87 there is also a vertical tab list, and
    /// that one lives in the right pane as a mode of its own rather than as a second setting here —
    /// the two are not two styles of one control, they are two views of one tab model, and the pane
    /// is where the second one belongs.
    pub show_tabs: bool,
    /// Offer the **vertical tab list** as a mode of the right pane (iteration 87, item 9).
    ///
    /// Off by default, and a plain `bool` with a serde default so an older settings file reads as
    /// "off" without a migration. It gates the mode, not the pane: with it off the pane keeps its
    /// outline and the switcher has one button, exactly as before.
    ///
    /// The setting is here rather than beside `show_tabs` because the two are not symmetric: the
    /// strip is shell chrome the reader either has or does not, while the list is one of the pane's
    /// modes and the pane is already a setting. A reader who wants the list turns on the pane and
    /// then the mode; a reader who wants the strip turns on the strip.
    pub vertical_tabs: bool,
    /// Draw the flat file list as two-line rows: the file name on the first line and a one-line text
    /// preview under it. Off is the ordinary single-line list, and it is the default — the two-line
    /// list is taller per row and asks the app to read every visible note, so it is opted into rather
    /// than imposed.
    ///
    /// A plain `bool` with a serde default, so no schema migration is needed: an older settings file
    /// simply deserializes this as `false`.
    pub flat_list_two_line: bool,
    /// The file view the sidebar was last in when the reader chose it: `false` is the tree, `true`
    /// is the flat list.
    ///
    /// This is the *file* view only (iteration 102, item 5). The Git panel, the trash and a plugin
    /// view are detours, and the reader asked for those not to be restored: a window that reopens
    /// on a stale Git panel reads as the app deciding what the reader wants to look at. A plain
    /// `bool` with the container's `#[serde(default)]`, so an older settings file opens on the tree,
    /// which is also the factory default.
    pub sidebar_flat_files: bool,
    /// Remember [`Self::sidebar_flat_files`] **per vault** instead of once for the whole app
    /// (iteration 118, item 8).
    ///
    /// Off by default, which is the behaviour every earlier version had: the next window opens in
    /// the file view the reader chose last, wherever that was. On, a vault with its own remembered
    /// view reopens that way and only a vault with no stored choice falls back to the app-wide flag.
    /// A plain `bool` with the container's serde default, so an older settings file reads as off.
    pub remember_sidebar_view_per_vault: bool,
    /// Show the right-hand pane. Its width is independent of the left sidebar's.
    pub right_pane_visible: bool,
    /// Reveal the two side panels as **floating overlays on a window-edge hover** instead of keeping
    /// them in the layout (iteration 81, item 2).
    ///
    /// Off is the ordinary shell: the sidebar and the right pane are children of the body row and
    /// take width from the editor for as long as they are visible. On, they leave the row entirely —
    /// the editor gets the whole width — and each one appears as an inset, rounded panel when the
    /// pointer reaches its window edge, showing whatever mode it was last in (`sidebar_panel_mode`,
    /// `right_pane_mode`). `sidebar_visible` and `right_pane_visible` keep their meaning: they say
    /// whether a panel is *available*, and this says how it is shown.
    ///
    /// A plain `bool` with a serde default, so an older settings file deserializes it as `false` and
    /// the shell it describes is the one it was saved with.
    pub floating_sidebars: bool,
    pub right_pane_width: f32,
    /// Which content the right pane shows. See [`RightPaneMode`].
    pub right_pane_mode: RightPaneMode,
    pub minimap_width: f32,
    pub minimap_max_columns: usize,
    /// Last settings category visited in either settings surface.
    pub last_settings_section: SettingsSectionPreference,
    pub last_vault: Option<PathBuf>,
    pub recent_vaults: Vec<PathBuf>,
    /// When each known vault was last opened, in Unix milliseconds (iteration 117, item 7).
    ///
    /// `recent_vaults` is already maintained newest-first, but its order is a consequence of every
    /// writer agreeing to insert at the front. The vault selector asks a stronger question — *which
    /// vault did I open most recently* — and this map is the answer even if a future writer appends
    /// instead. A path with no entry falls back to its position in `recent_vaults`.
    pub vault_last_opened_unix_ms: HashMap<PathBuf, u64>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema: APP_SETTINGS_SCHEMA,
            theme: ThemeSelection::default(),
            language: Language::default(),
            font_size: DEFAULT_EDITOR_FONT_SIZE,
            ui_font_family: DEFAULT_UI_FONT_FAMILY.into(),
            tree_font_family: DEFAULT_TREE_FONT_FAMILY.into(),
            editor_font_family: DEFAULT_EDITOR_FONT_FAMILY.into(),
            code_font_family: DEFAULT_CODE_FONT_FAMILY.into(),
            code_font_size_offset: DEFAULT_CODE_FONT_SIZE_OFFSET,
            code_block_wrap: true,
            vault_spelling_dictionary: false,
            ui_font_size: DEFAULT_UI_FONT_SIZE,
            tree_font_size: DEFAULT_TREE_FONT_SIZE,
            ui_zoom: 1.0,
            sidebar_width: SIDEBAR_DEFAULT_WIDTH,
            sidebar_visible: true,
            name_filters_visible: true,
            sidebar_actions_visible: true,
            show_status_bar: true,
            status_bar_visible: true,
            reading_mode: false,
            read_only_mode: false,
            spellcheck: cfg!(any(target_os = "macos", target_os = "windows")),
            spelling_autocorrect_popup: true,
            minimap_mode: MinimapMode::Off,
            loose_search: true,
            read_aloud: ReadAloudSettings::default(),
            activity_rail_system_order: Vec::new(),
            activity_rail_plugin_order: Vec::new(),
            git_auto_commit_interval_minutes: 0,
            git_auto_commit_media: false,
            show_line_numbers: false,
            limit_editor_width: true,
            show_markdown_source: true,
            show_tabs: false,
            vertical_tabs: false,
            flat_list_two_line: false,
            sidebar_flat_files: false,
            remember_sidebar_view_per_vault: false,
            right_pane_visible: false,
            floating_sidebars: false,
            right_pane_width: RIGHT_PANE_DEFAULT_WIDTH,
            right_pane_mode: RightPaneMode::Outline,
            minimap_width: MINIMAP_DEFAULT_WIDTH,
            minimap_max_columns: 96,
            last_settings_section: SettingsSectionPreference::General,
            last_vault: None,
            vault_last_opened_unix_ms: HashMap::new(),
            recent_vaults: Vec::new(),
        }
    }
}

fn current_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

fn truncate_utf8(value: &mut String, max_bytes: usize) {
    if value.len() <= max_bytes {
        return;
    }
    let mut end = max_bytes;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value.truncate(end);
}

impl AppSettings {
    pub fn normalize(&mut self) {
        if self.schema < APP_SETTINGS_SCHEMA {
            // Iteration 94 makes `Horizon Dark` the default dark appearance (item 3). Schemas up to
            // 13 wrote the *previous* default explicitly into every settings file, so a stored
            // `InkVault Classic Dark` is migrated to the new default. It is the same rule the font
            // migration below follows: a value that equals the old default is the only one that
            // cannot be told apart from "never chose", and it is the only one touched. A reader who
            // picked Classic Dark deliberately — or picks it again after this migration — keeps it,
            // because `normalize` only runs for an older schema.
            if self.schema <= 13 && self.theme.dark == PREVIOUS_DEFAULT_DARK_APPEARANCE {
                self.theme.dark = DEFAULT_DARK_APPEARANCE.into();
            }
            // Iteration 45 makes "Auto" — no `instructions` field at all — the Read Aloud default.
            // Schemas 11-12 forced the Narrator prose onto every install that had never picked a
            // style, because the field was hidden before schema 11 and that migration wrote the
            // value explicitly. Migrating exactly that value back to empty restores the new default
            // without touching any other preset a user selected deliberately; Narrator stays
            // available as a one-click preset. A legacy empty value now simply stays empty, which is
            // the new default rather than something to repair.
            if self.schema <= 12 && self.read_aloud.style == READ_ALOUD_STYLE_NARRATOR {
                self.read_aloud.style = READ_ALOUD_STYLE_AUTO.into();
            }
            // Iteration 25 restores the bundled PT defaults. Schema 2 wrote the Iteration-24
            // Inter/JetBrains defaults explicitly, so migrate only that exact default quartet.
            // Any custom family selection survives the schema bump unchanged.
            if self.schema == 2
                && self.ui_font_family == "Inter"
                && self.tree_font_family == "Inter"
                && self.editor_font_family == "Inter"
                && self.code_font_family == "JetBrains Mono"
            {
                self.ui_font_family = DEFAULT_UI_FONT_FAMILY.into();
                self.tree_font_family = DEFAULT_TREE_FONT_FAMILY.into();
                self.editor_font_family = DEFAULT_EDITOR_FONT_FAMILY.into();
                self.code_font_family = DEFAULT_CODE_FONT_FAMILY.into();
            }
            self.schema = APP_SETTINGS_SCHEMA;
        }
        self.sidebar_width = self
            .sidebar_width
            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
        self.right_pane_width = self
            .right_pane_width
            .clamp(RIGHT_PANE_MIN_WIDTH, RIGHT_PANE_MAX_WIDTH);
        // A mode whose feature is off cannot stay selected (iteration 87, item 9). The vertical tab
        // list is the first mode that can be *disabled*, and the switcher draws only the modes
        // `RightPaneMode::enabled` admits — so a stored `tabs` with the feature off would name a
        // mode with no button and no way back. Repaired here rather than at the switcher because
        // the mode is *persisted*: a value on disk has to mean the same thing on the next launch as
        // it did on the last.
        if !self.right_pane_mode.enabled(self.vertical_tabs) {
            self.right_pane_mode = RightPaneMode::Outline;
        }
        self.font_size = self.font_size.clamp(12.0, 28.0);
        // Whole points, bounded so a code block cannot become unreadable or swallow the window.
        // `normalize` also repairs a `NaN` from a hand-edited file to the default.
        self.code_font_size_offset = if self.code_font_size_offset.is_finite() {
            self.code_font_size_offset.round().clamp(-6.0, 12.0)
        } else {
            DEFAULT_CODE_FONT_SIZE_OFFSET
        };
        self.ui_font_size = self.ui_font_size.clamp(10.0, 22.0);
        self.tree_font_size = self.tree_font_size.clamp(10.0, 22.0);
        self.ui_zoom = self.ui_zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
        // Iteration 19 narrows the overview substantially. Migrate only the exact legacy default;
        // explicit custom widths keep their value (subject to the new safe bounds).
        if (self.minimap_width - LEGACY_MINIMAP_DEFAULT_WIDTH).abs() < f32::EPSILON {
            self.minimap_width = MINIMAP_DEFAULT_WIDTH;
        }
        self.minimap_width = self
            .minimap_width
            .clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
        self.minimap_max_columns = self.minimap_max_columns.clamp(48, 160);
        self.read_aloud.speed = self.read_aloud.speed.clamp(0.5, 2.0);
        self.read_aloud.chunk_target_chars =
            crate::speech::SpeechChunkPolicy::from_target(self.read_aloud.chunk_target_chars)
                .target;
        if self.read_aloud.provider.trim().is_empty() {
            self.read_aloud.provider = "system".into();
        }
        if self.read_aloud.provider == "system" {
            self.read_aloud.plugin_id.clear();
        }
        truncate_utf8(&mut self.read_aloud.plugin_id, 160);
        truncate_utf8(&mut self.read_aloud.provider, 128);
        truncate_utf8(&mut self.read_aloud.voice, 256);
        truncate_utf8(&mut self.read_aloud.model, 256);
        truncate_utf8(&mut self.read_aloud.style, 2048);
        // The proxy address is kept exactly as typed, only bounded. It is *not* repaired here: a
        // value that is not a usable address must survive a settings write so the reader can see
        // and fix what they typed, and the resolution that decides whether it is used happens on
        // the app side, where the answer can be shown to them.
        truncate_utf8(&mut self.read_aloud.network_proxy, 512);
        self.read_aloud
            .approved_origins
            .retain(|key| !key.trim().is_empty() && key.len() <= 1024);
        self.read_aloud.approved_origins.sort();
        self.read_aloud.approved_origins.dedup();
        self.read_aloud.approved_origins.truncate(64);
        // Iteration 34 renames the old folder/open-vault rail key to the explicit Tree view key.
        // Preserve the user's rail position instead of silently dropping the old stable key and
        // appending the Tree button at the end of the visible defaults.
        for key in &mut self.activity_rail_system_order {
            if key.trim() == "open-vault" {
                *key = "files-tree".into();
            }
        }
        normalize_activity_rail_order(&mut self.activity_rail_system_order, 32);
        normalize_activity_rail_order(&mut self.activity_rail_plugin_order, 512);
        self.git_auto_commit_interval_minutes = match self.git_auto_commit_interval_minutes {
            0 => 0,
            minutes => minutes.clamp(5, 24 * 60),
        };
        if self.ui_font_family.trim().is_empty() {
            self.ui_font_family = DEFAULT_UI_FONT_FAMILY.into();
        }
        if self.tree_font_family.trim().is_empty() {
            self.tree_font_family = DEFAULT_TREE_FONT_FAMILY.into();
        }
        if self.editor_font_family.trim().is_empty() {
            self.editor_font_family = DEFAULT_EDITOR_FONT_FAMILY.into();
        }
        if self.code_font_family.trim().is_empty() {
            self.code_font_family = DEFAULT_CODE_FONT_FAMILY.into();
        }

        if self.theme.light.trim().is_empty() {
            self.theme.light = ThemeSelection::default().light;
        }
        if self.theme.dark.trim().is_empty() {
            self.theme.dark = ThemeSelection::default().dark;
        }

        let mut deduplicated = Vec::with_capacity(self.recent_vaults.len());
        for path in self.recent_vaults.drain(..) {
            if !deduplicated.iter().any(|known: &PathBuf| known == &path) {
                deduplicated.push(path);
            }
        }
        self.recent_vaults = deduplicated;

        if let Some(last) = self.last_vault.clone() {
            self.remember_vault(last);
        }
    }

    pub fn remember_vault(&mut self, path: PathBuf) {
        self.recent_vaults.retain(|known| known != &path);
        self.recent_vaults.insert(0, path.clone());
        self.last_vault = Some(path.clone());
        // The selector's order is the timestamps', not the vector's (iteration 117, item 7). A
        // settings file written before this field existed simply has no entry and falls back to the
        // vector's own newest-first order.
        self.vault_last_opened_unix_ms
            .insert(path, current_unix_ms());
    }

    /// Remove a vault from launcher history without touching anything inside that vault.
    pub fn forget_vault(&mut self, path: &Path) {
        self.recent_vaults.retain(|known| known != path);
        self.vault_last_opened_unix_ms.remove(path);
        if self.last_vault.as_deref() == Some(path) {
            self.last_vault = self.recent_vaults.first().cloned();
        }
    }
}

fn normalize_activity_rail_order(order: &mut Vec<String>, max_entries: usize) {
    let mut normalized = Vec::with_capacity(order.len().min(max_entries));
    for mut key in order.drain(..) {
        key = key.trim().to_owned();
        truncate_utf8(&mut key, 320);
        if key.is_empty() || normalized.contains(&key) {
            continue;
        }
        normalized.push(key);
        if normalized.len() >= max_entries {
            break;
        }
    }
    *order = normalized;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeSortMode {
    #[default]
    NameAscending,
    NameDescending,
    ModifiedNewest,
    ModifiedOldest,
    CreatedNewest,
    CreatedOldest,
    Manual,
}

impl TreeSortMode {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::NameAscending => Self::NameDescending,
            Self::NameDescending => Self::ModifiedNewest,
            Self::ModifiedNewest => Self::ModifiedOldest,
            Self::ModifiedOldest => Self::CreatedNewest,
            Self::CreatedNewest => Self::CreatedOldest,
            Self::CreatedOldest | Self::Manual => Self::NameAscending,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::NameAscending => "Name A-Z",
            Self::NameDescending => "Name Z-A",
            Self::ModifiedNewest => "Modified newest",
            Self::ModifiedOldest => "Modified oldest",
            Self::CreatedNewest => "Created newest",
            Self::CreatedOldest => "Created oldest",
            Self::Manual => "Manual",
        }
    }
}

/// One pane of a split tab: the file it shows and its own back/forward history.
///
/// Added in iteration 123 (item 9). Older sessions have no `panes` key; restore builds a single
/// pane from the legacy `current_path`/`back`/`forward` fields in that case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionPane {
    pub current_path: VaultRelativePath,
    #[serde(default)]
    pub back: Vec<VaultRelativePath>,
    #[serde(default)]
    pub forward: Vec<VaultRelativePath>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTab {
    /// The active pane's path. Kept as a mirror of `panes[active_pane]` so older builds and the
    /// open-tab path list keep one obvious truth; `panes` is authoritative when it is non-empty.
    pub current_path: VaultRelativePath,
    #[serde(default)]
    pub back: Vec<VaultRelativePath>,
    #[serde(default)]
    pub forward: Vec<VaultRelativePath>,
    /// All panes of the tab, left to right (iteration 123, item 9).
    #[serde(default)]
    pub panes: Vec<SessionPane>,
    /// Index of the focused pane inside `panes`; the active pane owns the title and the editor.
    #[serde(default)]
    pub active_pane: usize,
    /// A locked tab refuses to close and refuses to switch the file it shows.
    ///
    /// Defaulted so a session written before tab locking existed deserializes in place with every
    /// tab unlocked, which is the state such a session was actually left in.
    #[serde(default)]
    pub locked: bool,
    /// The tab's colour label, if the reader gave it one.
    ///
    /// Defaulted, so a session written before tab colours existed deserialises in place with every
    /// tab uncoloured — which is the state such a session was actually left in. Kept on the tab
    /// rather than as a decoration keyed by path, because a tab is not a path: the colour has to
    /// travel with the tab through close, reopen and reorder exactly as `locked` does.
    #[serde(default)]
    pub color: Option<TreeLabelColor>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrecencyEntry {
    pub key: String,
    pub hits: u32,
    pub last_used_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileCursorScrollState {
    pub path: VaultRelativePath,
    pub cursor_offset: usize,
    /// Opposite edge of a non-empty selection. `None` means an insertion caret only.
    /// Kept optional so schema-1 session files from pre-selection builds deserialize in place.
    #[serde(default)]
    pub selection_anchor_offset: Option<usize>,
    pub top_line: usize,
    /// How far into `top_line`'s block the viewport's top edge sat, in rounded logical pixels.
    ///
    /// `top_line` alone names a whole block, and a block can wrap into several painted rows, so
    /// restoring without this value lands at the block's own top — a little *above* the place the
    /// reader left, which is the iteration-98 report. It is an integer rather than `f32` so the
    /// struct keeps `Eq` (the session is compared, and `f32` is not `Eq`).
    #[serde(default)]
    pub top_offset_px: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VaultSession {
    pub schema: u32,
    // Legacy v1 fields are intentionally retained so existing sessions can migrate in place.
    pub open_tabs: Vec<VaultRelativePath>,
    pub active_tab: Option<VaultRelativePath>,
    pub expanded_folders: Vec<VaultRelativePath>,
    pub tab_flows: Vec<SessionTab>,
    pub active_tab_index: Option<usize>,
    pub tree_sort: TreeSortMode,
    /// Independent ordering for the one-level Files view.
    pub flat_file_sort: TreeSortMode,
    /// Reveal the active note in whichever Files view is currently selected.
    pub sidebar_follow_active_file: bool,
    /// Top visible item restored independently for the hierarchical and flat Files views.
    pub sidebar_tree_top_path: Option<VaultRelativePath>,
    pub sidebar_flat_top_path: Option<VaultRelativePath>,
    /// The file view this vault was last left in: `None` until the reader chooses one while
    /// [`AppSettings::remember_sidebar_view_per_vault`] is on. Additive and serde-default, so an
    /// older session file keeps falling back to the app-wide setting.
    pub sidebar_flat_files: Option<bool>,
    pub per_file_cursor_and_scroll_lru: Vec<FileCursorScrollState>,
    /// Derived launcher history. These live in the app-support session cache, never in vault Markdown.
    pub spotlight_files: Vec<FrecencyEntry>,
    pub spotlight_commands: Vec<FrecencyEntry>,
    pub spotlight_queries: Vec<FrecencyEntry>,
    #[serde(skip)]
    persistence_blocked: bool,
}

impl Default for VaultSession {
    fn default() -> Self {
        Self {
            schema: 1,
            open_tabs: Vec::new(),
            active_tab: None,
            expanded_folders: Vec::new(),
            tab_flows: Vec::new(),
            active_tab_index: None,
            tree_sort: TreeSortMode::default(),
            flat_file_sort: TreeSortMode::default(),
            sidebar_follow_active_file: false,
            sidebar_tree_top_path: None,
            sidebar_flat_top_path: None,
            sidebar_flat_files: None,
            per_file_cursor_and_scroll_lru: Vec::new(),
            spotlight_files: Vec::new(),
            spotlight_commands: Vec::new(),
            spotlight_queries: Vec::new(),
            persistence_blocked: false,
        }
    }
}

impl VaultSession {
    #[must_use]
    pub const fn persistence_writable(&self) -> bool {
        !self.persistence_blocked
    }

    #[must_use]
    pub fn file_view_state(&self, path: &VaultRelativePath) -> Option<&FileCursorScrollState> {
        self.per_file_cursor_and_scroll_lru
            .iter()
            .rev()
            .find(|state| &state.path == path)
    }

    pub fn upsert_file_view_state(
        &mut self,
        path: VaultRelativePath,
        cursor_offset: usize,
        selection_anchor_offset: Option<usize>,
        top_line: usize,
        top_offset_px: u32,
    ) -> bool {
        if self.file_view_state(&path).is_some_and(|state| {
            state.cursor_offset == cursor_offset
                && state.selection_anchor_offset == selection_anchor_offset
                && state.top_line == top_line
                && state.top_offset_px == top_offset_px
        }) {
            return false;
        }

        self.per_file_cursor_and_scroll_lru
            .retain(|state| state.path != path);
        self.per_file_cursor_and_scroll_lru
            .push(FileCursorScrollState {
                path,
                cursor_offset,
                selection_anchor_offset,
                top_line,
                top_offset_px,
            });
        if self.per_file_cursor_and_scroll_lru.len() > RECENT_FILE_VIEW_LIMIT {
            let extra = self.per_file_cursor_and_scroll_lru.len() - RECENT_FILE_VIEW_LIMIT;
            self.per_file_cursor_and_scroll_lru.drain(0..extra);
        }
        true
    }

    pub fn touch_spotlight_file(&mut self, path: &VaultRelativePath, now_ms: i64) -> bool {
        touch_frecency(&mut self.spotlight_files, path.0.as_str(), now_ms)
    }

    pub fn touch_spotlight_command(&mut self, command_id: &str, now_ms: i64) -> bool {
        touch_frecency(&mut self.spotlight_commands, command_id, now_ms)
    }

    pub fn touch_spotlight_query(&mut self, query: &str, now_ms: i64) -> bool {
        let query = query.trim();
        if query.is_empty() {
            return false;
        }
        touch_frecency(&mut self.spotlight_queries, query, now_ms)
    }

    pub fn rewrite_path_prefix(&mut self, from: &VaultRelativePath, to: &VaultRelativePath) {
        for path in &mut self.open_tabs {
            rewrite_path(path, from, to);
        }
        if let Some(path) = self.active_tab.as_mut() {
            rewrite_path(path, from, to);
        }
        for path in &mut self.expanded_folders {
            rewrite_path(path, from, to);
        }
        if let Some(path) = self.sidebar_tree_top_path.as_mut() {
            rewrite_path(path, from, to);
        }
        if let Some(path) = self.sidebar_flat_top_path.as_mut() {
            rewrite_path(path, from, to);
        }
        for tab in &mut self.tab_flows {
            rewrite_path(&mut tab.current_path, from, to);
            for path in &mut tab.back {
                rewrite_path(path, from, to);
            }
            for path in &mut tab.forward {
                rewrite_path(path, from, to);
            }
            for pane in &mut tab.panes {
                rewrite_path(&mut pane.current_path, from, to);
                for path in &mut pane.back {
                    rewrite_path(path, from, to);
                }
                for path in &mut pane.forward {
                    rewrite_path(path, from, to);
                }
            }
        }
        for state in &mut self.per_file_cursor_and_scroll_lru {
            rewrite_path(&mut state.path, from, to);
        }
        for entry in &mut self.spotlight_files {
            let mut path = VaultRelativePath(entry.key.as_str().into());
            rewrite_path(&mut path, from, to);
            entry.key = path.0.to_string();
        }
    }
}

fn touch_frecency(entries: &mut Vec<FrecencyEntry>, key: &str, now_ms: i64) -> bool {
    if key.is_empty() {
        return false;
    }
    let hits = entries
        .iter()
        .find(|entry| entry.key == key)
        .map_or(1, |entry| entry.hits.saturating_add(1));
    entries.retain(|entry| entry.key != key);
    entries.push(FrecencyEntry {
        key: key.to_owned(),
        hits,
        last_used_ms: now_ms,
    });
    if entries.len() > SPOTLIGHT_FRECENCY_LIMIT {
        let extra = entries.len() - SPOTLIGHT_FRECENCY_LIMIT;
        entries.drain(0..extra);
    }
    true
}

fn rewrite_path(path: &mut VaultRelativePath, from: &VaultRelativePath, to: &VaultRelativePath) {
    if let Some(rewritten) = path.replacing_prefix(from, to) {
        path.0 = rewritten.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MainWindowState {
    pub fullscreen: bool,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

fn window_state_db_path() -> Option<PathBuf> {
    ProjectDirs::from("io", "inkvault", "InkVault")
        .map(|dirs| dirs.data_local_dir().join("system-state.sqlite"))
}

#[must_use]
pub fn load_main_window_state() -> Option<MainWindowState> {
    let path = window_state_db_path()?;
    let connection = rusqlite::Connection::open(path).ok()?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS main_window_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                fullscreen INTEGER NOT NULL,
                x REAL NOT NULL,
                y REAL NOT NULL,
                width REAL NOT NULL,
                height REAL NOT NULL
            );",
        )
        .ok()?;
    connection
        .query_row(
            "SELECT fullscreen, x, y, width, height FROM main_window_state WHERE id = 1",
            [],
            |row| {
                Ok(MainWindowState {
                    fullscreen: row.get::<_, i64>(0)? != 0,
                    x: row.get::<_, f64>(1)? as f32,
                    y: row.get::<_, f64>(2)? as f32,
                    width: row.get::<_, f64>(3)? as f32,
                    height: row.get::<_, f64>(4)? as f32,
                })
            },
        )
        .ok()
        .filter(|state| state.width >= 320.0 && state.height >= 240.0)
}

pub fn save_main_window_state(state: MainWindowState) -> Result<(), String> {
    let Some(path) = window_state_db_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let connection = rusqlite::Connection::open(&path).map_err(|error| error.to_string())?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS main_window_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                fullscreen INTEGER NOT NULL,
                x REAL NOT NULL,
                y REAL NOT NULL,
                width REAL NOT NULL,
                height REAL NOT NULL
            );",
        )
        .map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO main_window_state (id, fullscreen, x, y, width, height)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                 fullscreen = excluded.fullscreen,
                 x = excluded.x,
                 y = excluded.y,
                 width = excluded.width,
                 height = excluded.height",
            rusqlite::params![
                if state.fullscreen { 1_i64 } else { 0_i64 },
                f64::from(state.x),
                f64::from(state.y),
                f64::from(state.width),
                f64::from(state.height),
            ],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("io", "inkvault", "InkVault").map(|dirs| dirs.config_dir().to_path_buf())
}

pub fn load_settings() -> AppSettings {
    let mut settings = config_dir()
        .and_then(|dir| fs::read(dir.join("settings.json")).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(|settings: &AppSettings| (1..=APP_SETTINGS_SCHEMA).contains(&settings.schema))
        .unwrap_or_default();
    settings.normalize();
    settings
}

pub fn save_settings(settings: &AppSettings) -> std::io::Result<()> {
    let Some(dir) = config_dir() else {
        return Ok(());
    };
    fs::create_dir_all(&dir)?;
    write_json_atomic(&dir.join("settings.json"), settings)
}

pub fn load_vault_session(cache_dir: &Path) -> VaultSession {
    let path = cache_dir.join("session.json");
    let Ok(bytes) = fs::read(&path) else {
        return VaultSession::default();
    };
    let Ok(session) = serde_json::from_slice::<VaultSession>(&bytes) else {
        tracing::warn!(path = %path.display(), "vault session is corrupt; using defaults");
        return VaultSession::default();
    };
    if session.schema == 1 {
        return session;
    }
    if session.schema > 1 {
        tracing::warn!(
            path = %path.display(),
            schema = session.schema,
            "vault session schema is newer than this binary; persistence is disabled to avoid overwriting it"
        );
        let fallback = VaultSession {
            persistence_blocked: true,
            ..Default::default()
        };
        return fallback;
    }
    tracing::warn!(
        path = %path.display(),
        schema = session.schema,
        "unsupported vault session schema; using defaults"
    );
    VaultSession::default()
}

pub fn save_vault_session(cache_dir: &Path, session: &VaultSession) -> std::io::Result<()> {
    if !session.persistence_writable() {
        return Ok(());
    }
    fs::create_dir_all(cache_dir)?;
    write_json_atomic(&cache_dir.join("session.json"), session)
}

fn write_json_atomic(path: &Path, value: &impl Serialize) -> std::io::Result<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
    let mut file = AtomicWriteFile::open(path)?;
    file.write_all(&bytes)?;
    file.write_all(b"\n")?;
    file.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(value: &str) -> VaultRelativePath {
        VaultRelativePath(value.into())
    }

    #[test]
    fn view_state_is_changed_only_when_values_change_and_is_bounded() {
        let mut session = VaultSession::default();
        assert!(session.upsert_file_view_state(path("note.md"), 3, None, 1, 0));
        assert!(!session.upsert_file_view_state(path("note.md"), 3, None, 1, 0));
        assert!(session.upsert_file_view_state(path("note.md"), 4, None, 1, 0));
        assert!(session.upsert_file_view_state(path("note.md"), 4, Some(1), 1, 0));
        // The sub-block offset is part of the identity: a viewport that moved inside the same block
        // has moved, and recording only the line would lose the reader's exact place.
        assert!(session.upsert_file_view_state(path("note.md"), 4, Some(1), 1, 12));
        assert!(!session.upsert_file_view_state(path("note.md"), 4, Some(1), 1, 12));

        for index in 0..(RECENT_FILE_VIEW_LIMIT + 10) {
            session.upsert_file_view_state(path(&format!("{index}.md")), index, None, index, 0);
        }
        assert_eq!(
            session.per_file_cursor_and_scroll_lru.len(),
            RECENT_FILE_VIEW_LIMIT
        );
        assert!(session.file_view_state(&path("0.md")).is_none());
    }

    #[test]
    fn legacy_view_state_without_selection_anchor_deserializes() {
        let json = r#"{
          "schema": 1,
          "per_file_cursor_and_scroll_lru": [
            {"path":"note.md","cursor_offset":9,"top_line":4}
          ]
        }"#;
        let session: VaultSession = serde_json::from_str(json).expect("legacy session parse");
        let state = session
            .file_view_state(&path("note.md"))
            .expect("view state");
        assert_eq!(state.cursor_offset, 9);
        assert_eq!(state.selection_anchor_offset, None);
        assert_eq!(state.top_line, 4);
        assert_eq!(session.flat_file_sort, TreeSortMode::NameAscending);
        assert!(!session.sidebar_follow_active_file);
        assert_eq!(session.sidebar_tree_top_path, None);
        assert_eq!(session.sidebar_flat_top_path, None);
    }

    #[test]
    fn the_code_font_offset_defaults_to_two_points_smaller_and_normalises_to_whole_points() {
        let legacy = br#"{"schema":1}"#;
        let settings: AppSettings = serde_json::from_slice(legacy).expect("legacy settings parse");
        assert_eq!(
            settings.code_font_size_offset,
            DEFAULT_CODE_FONT_SIZE_OFFSET
        );
        assert!(settings.code_block_wrap);
        assert!(!settings.vault_spelling_dictionary);

        let mut rounded = AppSettings {
            code_font_size_offset: -4.4,
            ..AppSettings::default()
        };
        rounded.normalize();
        assert_eq!(rounded.code_font_size_offset, -4.0);

        let mut clamped = AppSettings {
            code_font_size_offset: 99.0,
            ..AppSettings::default()
        };
        clamped.normalize();
        assert_eq!(clamped.code_font_size_offset, 12.0);

        let mut repaired = AppSettings {
            code_font_size_offset: f32::NAN,
            ..AppSettings::default()
        };
        repaired.normalize();
        assert_eq!(
            repaired.code_font_size_offset,
            DEFAULT_CODE_FONT_SIZE_OFFSET
        );
    }

    #[test]
    fn an_explicit_code_font_offset_is_not_replaced_by_the_new_default() {
        let stored = br#"{"schema":1,"code_font_size_offset":0.0}"#;
        let settings: AppSettings = serde_json::from_slice(stored).expect("settings parse");
        assert_eq!(settings.code_font_size_offset, 0.0);
    }

    /// Code blocks wrap unless the reader turns wrapping off, and a stored `false` survives a round
    /// trip (iteration 116, item 2).
    #[test]
    fn code_blocks_wrap_by_default_and_the_choice_round_trips() {
        let settings: AppSettings =
            serde_json::from_slice(br#"{"schema":1}"#).expect("legacy settings parse");
        assert!(settings.code_block_wrap);
        let stored = serde_json::to_vec(&AppSettings {
            code_block_wrap: false,
            ..AppSettings::default()
        })
        .expect("serialize settings");
        let read: AppSettings = serde_json::from_slice(&stored).expect("settings parse");
        assert!(!read.code_block_wrap);
    }

    #[test]
    fn legacy_settings_load_missing_font_and_workspace_fields_from_defaults() {
        let legacy = br#"{"schema":1,"theme":"dark","font_size":16.0,"sidebar_width":360.0,"last_vault":null}"#;
        let settings: AppSettings = serde_json::from_slice(legacy).expect("legacy settings parse");
        assert!(settings.sidebar_visible);
        assert!(settings.show_status_bar);
        assert!(settings.recent_vaults.is_empty());
        assert_eq!(settings.ui_font_family, DEFAULT_UI_FONT_FAMILY);
        assert_eq!(settings.tree_font_family, DEFAULT_TREE_FONT_FAMILY);
        assert_eq!(settings.editor_font_family, DEFAULT_EDITOR_FONT_FAMILY);
        assert_eq!(settings.code_font_family, DEFAULT_CODE_FONT_FAMILY);
        assert_eq!(settings.ui_font_size, 13.0);
        assert_eq!(settings.tree_font_size, 13.5);
        assert_eq!(settings.ui_zoom, 1.0);
        assert!(!settings.reading_mode);
        assert_eq!(settings.minimap_mode, MinimapMode::Off);
        assert!(!settings.show_line_numbers);
        assert!(settings.limit_editor_width);
        assert!(settings.show_markdown_source);
        assert!(!settings.show_tabs);
        assert_eq!(settings.minimap_width, MINIMAP_DEFAULT_WIDTH);
        assert_eq!(settings.minimap_max_columns, 96);
        assert_eq!(settings.theme.mode, ThemeModePreference::Dark);
        assert_eq!(settings.theme.light, "InkVault Light");
        // A legacy `"theme":"dark"` names an *appearance*, not a theme: the file never chose a
        // palette, so it resolves to this build's default dark appearance (iteration 94, item 3).
        assert_eq!(settings.theme.dark, DEFAULT_DARK_APPEARANCE);
        assert_eq!(settings.read_aloud.request_mode, TtsRequestMode::Auto);
        assert_eq!(
            settings.last_settings_section,
            SettingsSectionPreference::General
        );
    }

    #[test]
    fn read_aloud_request_mode_cycles_and_round_trips() {
        assert_eq!(TtsRequestMode::Auto.next(), TtsRequestMode::Sequential);
        assert_eq!(TtsRequestMode::Sequential.next(), TtsRequestMode::Parallel);
        assert_eq!(TtsRequestMode::Parallel.next(), TtsRequestMode::Auto);

        let encoded =
            serde_json::to_string(&TtsRequestMode::Sequential).expect("serialize request mode");
        assert_eq!(encoded, "\"sequential\"");
        let decoded: TtsRequestMode =
            serde_json::from_str(&encoded).expect("deserialize request mode");
        assert_eq!(decoded, TtsRequestMode::Sequential);
    }

    #[test]
    fn current_theme_selection_round_trips_as_mode_plus_light_and_dark_names() {
        let selection = ThemeSelection {
            mode: ThemeModePreference::System,
            light: "Aurora Day".into(),
            dark: "Aurora Night".into(),
        };
        let json = serde_json::to_string(&selection).expect("serialize theme selection");
        let decoded: ThemeSelection =
            serde_json::from_str(&json).expect("deserialize theme selection");
        assert_eq!(decoded, selection);
        assert!(json.contains("Aurora Day"));
        assert!(json.contains("Aurora Night"));
    }

    /// The correction popup is on by default, on every platform, and a settings file written before
    /// the field existed gets the same answer as a fresh one (handbook §5.4).
    ///
    /// The default is `true` rather than the `bool` default `false`, which is the trap this test
    /// exists for: `#[serde(default)]` on the container takes a missing field from
    /// `AppSettings::default()`, so the value in `Default` **is** the migration.
    #[test]
    fn the_correction_popup_defaults_on_everywhere_and_survives_a_round_trip() {
        let mut settings = AppSettings::default();
        assert!(
            settings.spelling_autocorrect_popup,
            "the popup is the feature; it starts on"
        );
        settings.spelling_autocorrect_popup = false;
        let encoded = serde_json::to_string(&settings).expect("serialize settings");
        let decoded: AppSettings = serde_json::from_str(&encoded).expect("deserialize settings");
        assert!(
            !decoded.spelling_autocorrect_popup,
            "turning it off survives a round trip"
        );

        let legacy: AppSettings =
            serde_json::from_str(r#"{"schema":1}"#).expect("legacy settings parse");
        assert!(
            legacy.spelling_autocorrect_popup,
            "an upgrade must not silently disable the feature"
        );
        assert!(
            !legacy.read_only_mode,
            "and must not lock a vault the writer was editing"
        );
    }

    #[test]
    fn settings_section_preference_round_trips_and_defaults_for_legacy_settings() {
        let encoded = serde_json::to_string(&SettingsSectionPreference::Editor)
            .expect("serialize settings section");
        assert_eq!(encoded, "\"editor\"");
        let decoded: SettingsSectionPreference =
            serde_json::from_str(&encoded).expect("deserialize settings section");
        assert_eq!(decoded, SettingsSectionPreference::Editor);

        // The About section (iteration 104, item 2) is persisted like any other, and a settings file
        // written before it existed still opens on General.
        let about = serde_json::to_string(&SettingsSectionPreference::About)
            .expect("serialize the About section");
        assert_eq!(about, "\"about\"");
        let decoded: SettingsSectionPreference =
            serde_json::from_str(&about).expect("deserialize the About section");
        assert_eq!(decoded, SettingsSectionPreference::About);

        let legacy: AppSettings =
            serde_json::from_str(r#"{"schema":1}"#).expect("legacy settings parse");
        assert_eq!(
            legacy.last_settings_section,
            SettingsSectionPreference::General
        );
        assert_eq!(
            legacy.spellcheck,
            cfg!(any(target_os = "macos", target_os = "windows"))
        );
    }

    /// The read-only lock is a persisted, workspace-wide permission, and it defaults *off* for a
    /// settings file written before it existed — an upgrade must never lock a vault that the writer
    /// was happily editing a moment earlier.
    #[test]
    fn read_only_mode_round_trips_and_defaults_off_for_legacy_settings() {
        let mut settings = AppSettings::default();
        assert!(!settings.read_only_mode, "the lock starts off");
        settings.read_only_mode = true;
        let encoded = serde_json::to_string(&settings).expect("serialize settings");
        let decoded: AppSettings = serde_json::from_str(&encoded).expect("deserialize settings");
        assert!(decoded.read_only_mode, "the lock survives a round trip");

        let legacy: AppSettings =
            serde_json::from_str(r#"{"schema":1}"#).expect("legacy settings parse");
        assert!(
            !legacy.read_only_mode,
            "an older settings file is not locked"
        );
    }

    #[test]
    fn recent_vaults_are_deduplicated_newest_first_without_forgetting_known_vaults() {
        let mut settings = AppSettings::default();
        for index in 0..24 {
            settings.remember_vault(PathBuf::from(format!("/vault/{index}")));
        }
        settings.remember_vault(PathBuf::from("/vault/5"));

        assert_eq!(settings.recent_vaults.len(), 24);
        assert_eq!(settings.recent_vaults[0], PathBuf::from("/vault/5"));
        assert_eq!(settings.last_vault, Some(PathBuf::from("/vault/5")));
        assert!(
            settings
                .vault_last_opened_unix_ms
                .get(Path::new("/vault/5"))
                .is_some_and(|opened| *opened > 0),
            "an opened vault is stamped for the selector's order"
        );
    }

    /// A settings file written before the timestamp map existed has no entries, and the selector
    /// falls back to `recent_vaults`; the field must therefore be an additive default, not a
    /// required key (iteration 117, item 7).
    #[test]
    fn vault_open_timestamps_are_additive_for_legacy_settings() {
        let legacy: AppSettings =
            serde_json::from_str(r#"{"schema":1,"recent_vaults":["/vault/older"]}"#)
                .expect("legacy settings parse");
        assert!(legacy.vault_last_opened_unix_ms.is_empty());
        assert_eq!(legacy.recent_vaults, vec![PathBuf::from("/vault/older")]);
    }

    #[test]
    fn forgetting_vault_only_updates_launcher_history() {
        let mut settings = AppSettings::default();
        let first = PathBuf::from("/vault/first");
        let second = PathBuf::from("/vault/second");
        settings.remember_vault(first.clone());
        settings.remember_vault(second.clone());

        settings.forget_vault(&second);

        assert_eq!(settings.recent_vaults, vec![first.clone()]);
        assert_eq!(settings.last_vault, Some(first));
    }

    #[test]
    fn schema_two_iteration24_defaults_migrate_to_pt_without_overwriting_custom_fonts() {
        let mut old_default = AppSettings {
            schema: 2,
            ui_font_family: "Inter".into(),
            tree_font_family: "Inter".into(),
            editor_font_family: "Inter".into(),
            code_font_family: "JetBrains Mono".into(),
            ..AppSettings::default()
        };
        old_default.normalize();
        assert_eq!(old_default.schema, APP_SETTINGS_SCHEMA);
        assert_eq!(old_default.ui_font_family, "PT Sans");
        assert_eq!(old_default.tree_font_family, "PT Sans");
        assert_eq!(old_default.editor_font_family, "PT Sans");
        assert_eq!(old_default.code_font_family, "PT Mono");

        let mut custom = AppSettings {
            schema: 2,
            ui_font_family: "Inter".into(),
            tree_font_family: "Inter".into(),
            editor_font_family: "Menlo".into(),
            code_font_family: "JetBrains Mono".into(),
            ..AppSettings::default()
        };
        custom.normalize();
        assert_eq!(custom.editor_font_family, "Menlo");
        assert_eq!(custom.ui_font_family, "Inter");
    }

    /// Iteration 94, item 3: a fresh profile starts on the classic light and `Horizon Dark`, and a
    /// file written by a build that shipped the previous dark default is migrated — while a light
    /// choice and every other dark choice survive untouched.
    #[test]
    fn the_default_dark_appearance_is_horizon_and_the_previous_default_migrates() {
        let fresh = ThemeSelection::default();
        assert_eq!(fresh.light, DEFAULT_LIGHT_APPEARANCE);
        assert_eq!(fresh.dark, DEFAULT_DARK_APPEARANCE);
        assert_eq!(fresh.dark, "Horizon Dark");
        assert_eq!(fresh.light, "InkVault Light");
        assert_eq!(fresh.mode, ThemeModePreference::System);

        // The previous default is migrated, because a stored value equal to it cannot be told apart
        // from a value nobody ever chose.
        let mut previous_default = AppSettings {
            schema: 13,
            ..AppSettings::default()
        };
        previous_default.theme.dark = PREVIOUS_DEFAULT_DARK_APPEARANCE.into();
        previous_default.normalize();
        assert_eq!(previous_default.schema, APP_SETTINGS_SCHEMA);
        assert_eq!(previous_default.theme.dark, "Horizon Dark");

        // Another dark theme is a choice, and a choice is not migrated.
        let mut chosen = AppSettings {
            schema: 13,
            ..AppSettings::default()
        };
        chosen.theme.dark = "Catppuccin Mocha".into();
        chosen.theme.light = "Aurora Day".into();
        chosen.normalize();
        assert_eq!(chosen.theme.dark, "Catppuccin Mocha");
        assert_eq!(chosen.theme.light, "Aurora Day");

        // A file already on the current schema is not re-migrated: picking Classic Dark by hand
        // after the upgrade has to stick, and this is the assertion that says so.
        let mut picked_again = AppSettings {
            schema: APP_SETTINGS_SCHEMA,
            ..AppSettings::default()
        };
        picked_again.theme.dark = PREVIOUS_DEFAULT_DARK_APPEARANCE.into();
        picked_again.normalize();
        assert_eq!(picked_again.theme.dark, PREVIOUS_DEFAULT_DARK_APPEARANCE);
    }

    #[test]
    fn app_settings_normalize_sidebar_and_font_ranges() {
        let mut settings = AppSettings {
            sidebar_width: 900.0,
            font_size: 99.0,
            ui_font_size: 99.0,
            tree_font_size: 1.0,
            ui_zoom: 99.0,
            minimap_width: 999.0,
            minimap_max_columns: usize::MAX,
            ui_font_family: "   ".into(),
            tree_font_family: String::new(),
            editor_font_family: " ".into(),
            code_font_family: "\t".into(),
            ..AppSettings::default()
        };
        settings.normalize();
        assert_eq!(settings.sidebar_width, SIDEBAR_MAX_WIDTH);
        assert_eq!(settings.font_size, 28.0);
        assert_eq!(settings.ui_font_size, 22.0);
        assert_eq!(settings.tree_font_size, 10.0);
        assert_eq!(settings.ui_zoom, UI_ZOOM_MAX);
        assert_eq!(settings.minimap_width, MINIMAP_WIDTH_MAX);
        assert_eq!(settings.minimap_max_columns, 160);
        assert_eq!(settings.ui_font_family, DEFAULT_UI_FONT_FAMILY);
        assert_eq!(settings.tree_font_family, DEFAULT_TREE_FONT_FAMILY);
        assert_eq!(settings.editor_font_family, DEFAULT_EDITOR_FONT_FAMILY);
        assert_eq!(settings.code_font_family, DEFAULT_CODE_FONT_FAMILY);
        assert_eq!(settings.git_auto_commit_interval_minutes, 0);
    }

    #[test]
    fn read_aloud_chunk_target_defaults_and_clamps_to_shared_policy() {
        let mut settings = AppSettings::default();
        assert_eq!(
            settings.read_aloud.chunk_target_chars,
            crate::speech::TARGET_SPEECH_SEGMENT_CHARS
        );
        settings.read_aloud.chunk_target_chars = 1;
        settings.normalize();
        assert_eq!(
            settings.read_aloud.chunk_target_chars,
            crate::speech::CHUNK_TARGET_MIN_CHARS
        );
        settings.read_aloud.chunk_target_chars = usize::MAX;
        settings.normalize();
        assert_eq!(
            settings.read_aloud.chunk_target_chars,
            crate::speech::CHUNK_TARGET_MAX_CHARS
        );
    }

    #[test]
    fn right_pane_defaults_hidden_with_its_own_width_and_clamps_independently() {
        let mut settings = AppSettings::default();
        // The pane is opt-in: an install that never opened it must not grow a new column.
        assert!(!settings.right_pane_visible);
        assert_eq!(settings.right_pane_width, RIGHT_PANE_DEFAULT_WIDTH);
        assert_eq!(settings.right_pane_mode, RightPaneMode::Outline);

        settings.right_pane_width = 1.0;
        settings.normalize();
        assert_eq!(settings.right_pane_width, RIGHT_PANE_MIN_WIDTH);
        settings.right_pane_width = 100_000.0;
        settings.normalize();
        assert_eq!(settings.right_pane_width, RIGHT_PANE_MAX_WIDTH);

        // The two panes own their widths separately: normalising one must not touch the other.
        settings.sidebar_width = SIDEBAR_MAX_WIDTH;
        settings.right_pane_width = RIGHT_PANE_MIN_WIDTH;
        settings.normalize();
        assert_eq!(settings.sidebar_width, SIDEBAR_MAX_WIDTH);
        assert_eq!(settings.right_pane_width, RIGHT_PANE_MIN_WIDTH);
    }

    #[test]
    fn right_pane_settings_round_trip_and_an_absent_field_falls_back_to_the_default() {
        let settings = AppSettings {
            right_pane_visible: true,
            right_pane_width: 333.0,
            right_pane_mode: RightPaneMode::Outline,
            ..AppSettings::default()
        };
        let json = serde_json::to_string(&settings).expect("serialize");
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert!(parsed.right_pane_visible);
        assert_eq!(parsed.right_pane_width, 333.0);
        assert_eq!(parsed.right_pane_mode, RightPaneMode::Outline);

        // A settings file written before the pane existed has no key at all; the container-level
        // `#[serde(default)]` is what keeps that load working instead of failing closed.
        let legacy = format!(r#"{{"schema":{APP_SETTINGS_SCHEMA},"theme":"dark"}}"#);
        let parsed: AppSettings = serde_json::from_str(&legacy).expect("legacy deserialize");
        assert!(!parsed.right_pane_visible);
        assert_eq!(parsed.right_pane_width, RIGHT_PANE_DEFAULT_WIDTH);
        assert_eq!(parsed.right_pane_mode, RightPaneMode::Outline);
    }

    #[test]
    fn every_right_pane_mode_has_a_label_and_a_stable_wire_name() {
        for mode in RightPaneMode::ALL {
            assert!(!mode.label().is_empty());
        }
        assert!(RightPaneMode::ALL.contains(&RightPaneMode::default()));
        // The persisted name is the contract with an existing settings file: a mode that is renamed
        // in the UI must keep the name it was written under.
        assert_eq!(
            serde_json::to_string(&RightPaneMode::Outline).expect("serialize"),
            "\"outline\""
        );
    }

    /// Iteration 87, item 9: the vertical tab list is the first right-pane mode that can be turned
    /// off, so the stored mode has to be repaired when its feature is not there — otherwise a
    /// settings file can name a mode with no button, no body and no way back to the outline.
    #[test]
    fn a_mode_whose_feature_is_off_falls_back_to_the_outline() {
        // The predicate and the fallback must agree about every mode, which is why the predicate is
        // a method on the enum rather than a filter written out at each call site.
        assert!(RightPaneMode::Outline.enabled(false));
        assert!(RightPaneMode::Outline.enabled(true));
        assert!(!RightPaneMode::Tabs.enabled(false));
        assert!(RightPaneMode::Tabs.enabled(true));

        let mut settings = AppSettings {
            vertical_tabs: false,
            right_pane_mode: RightPaneMode::Tabs,
            ..AppSettings::default()
        };
        settings.normalize();
        assert_eq!(
            settings.right_pane_mode,
            RightPaneMode::Outline,
            "a stored tabs mode with the feature off must not survive a load"
        );

        // With the feature on the choice is the reader's and normalizing must not undo it.
        settings.vertical_tabs = true;
        settings.right_pane_mode = RightPaneMode::Tabs;
        settings.normalize();
        assert_eq!(settings.right_pane_mode, RightPaneMode::Tabs);
    }

    #[test]
    fn git_auto_commit_interval_defaults_off_and_clamps_enabled_values() {
        let mut settings = AppSettings::default();
        assert_eq!(settings.git_auto_commit_interval_minutes, 0);
        settings.git_auto_commit_interval_minutes = 1;
        settings.normalize();
        assert_eq!(settings.git_auto_commit_interval_minutes, 5);
        settings.git_auto_commit_interval_minutes = 10_000;
        settings.normalize();
        assert_eq!(settings.git_auto_commit_interval_minutes, 24 * 60);
    }

    /// Media stays out of the automatic commit unless the reader turns it on (iteration 109, item
    /// 4). A file written before the field existed reads the current default (off), and an explicit
    /// `true` is stored and survives — so the choice is a preference, not a migration.
    #[test]
    fn media_auto_commit_defaults_off_and_on_survives_a_round_trip() {
        assert!(!AppSettings::default().git_auto_commit_media);
        let older = r#"{"schema": 1, "git_auto_commit_interval_minutes": 15}"#;
        let settings: AppSettings = serde_json::from_str(older).expect("older settings parse");
        assert_eq!(settings.git_auto_commit_interval_minutes, 15);
        assert!(
            !settings.git_auto_commit_media,
            "a file written before the choice existed starts on the current default"
        );
        let explicit = r#"{"schema": 1, "git_auto_commit_media": true}"#;
        let settings: AppSettings = serde_json::from_str(explicit).expect("explicit setting");
        assert!(
            settings.git_auto_commit_media,
            "turning media into the automatic commit survives"
        );
        let encoded = serde_json::to_string(&settings).expect("serialize settings");
        let decoded: AppSettings = serde_json::from_str(&encoded).expect("deserialize settings");
        assert!(decoded.git_auto_commit_media);
    }

    #[test]
    fn activity_rail_preferences_normalize_and_deduplicate_stable_keys() {
        let mut settings = AppSettings {
            activity_rail_system_order: vec![
                " search ".into(),
                "open-vault".into(),
                "read-aloud".into(),
                "search".into(),
                String::new(),
            ],
            activity_rail_plugin_order: vec![
                " plugin.example::run ".into(),
                "plugin.example::run".into(),
                "plugin.example::other".into(),
            ],
            ..AppSettings::default()
        };
        settings.normalize();
        assert_eq!(
            settings.activity_rail_system_order,
            vec!["search", "files-tree", "read-aloud"]
        );
        assert_eq!(
            settings.activity_rail_plugin_order,
            vec!["plugin.example::run", "plugin.example::other"]
        );
    }

    #[test]
    fn read_aloud_settings_normalize_utf8_without_splitting_codepoints() {
        let mut settings = AppSettings::default();
        settings.read_aloud.plugin_id = "плагин🙂".repeat(64);
        settings.read_aloud.provider = "провайдер🙂".repeat(32);
        settings.read_aloud.voice = "голос🙂".repeat(80);
        settings.read_aloud.model = "модель🙂".repeat(80);
        settings.read_aloud.style = "тёплый рассказчик 🙂 ".repeat(256);
        settings.normalize();

        assert!(settings.read_aloud.plugin_id.len() <= 160);
        assert!(settings.read_aloud.provider.len() <= 128);
        assert!(settings.read_aloud.voice.len() <= 256);
        assert!(settings.read_aloud.model.len() <= 256);
        assert!(settings.read_aloud.style.len() <= 2048);
        assert!(
            settings
                .read_aloud
                .plugin_id
                .is_char_boundary(settings.read_aloud.plugin_id.len())
        );
        assert!(
            settings
                .read_aloud
                .style
                .is_char_boundary(settings.read_aloud.style.len())
        );
    }

    #[test]
    fn the_proxy_address_is_kept_verbatim_and_only_bounded() {
        let mut settings = AppSettings::default();
        assert_eq!(
            settings.read_aloud.network_proxy, "",
            "the default is no proxy at all"
        );

        // Whatever the reader typed survives normalization byte for byte — including a value the
        // host cannot use. Normalization is not the place that decides whether an address is good;
        // repairing it here would edit the reader's text under them, and clearing it would make a
        // typo look like a deliberate "no proxy".
        for typed in [
            "socks5h://127.0.0.1:2080",
            "socks5://proxy.local:1080",
            "http://proxy.local:3128",
            "127.0.0.1:2080",
            "socks5://127.0.0.1",
            "  socks5h://127.0.0.1:2080  ",
        ] {
            settings.read_aloud.network_proxy = typed.into();
            settings.normalize();
            assert_eq!(settings.read_aloud.network_proxy, typed);
        }

        // Only the length is bounded, and at a character boundary: the field is one line of text,
        // and a truncated address is a *wrong* address rather than a corrupt one.
        settings.read_aloud.network_proxy = "socks5h://хост🙂".repeat(128);
        settings.normalize();
        assert!(settings.read_aloud.network_proxy.len() <= 512);
        assert!(
            settings
                .read_aloud
                .network_proxy
                .is_char_boundary(settings.read_aloud.network_proxy.len())
        );
    }

    #[test]
    fn iteration_45_defaults_read_aloud_style_to_auto_and_releases_the_forced_narrator() {
        // A legacy install that never picked a style keeps the new empty default.
        let mut legacy = AppSettings {
            schema: 10,
            read_aloud: ReadAloudSettings {
                style: String::new(),
                ..ReadAloudSettings::default()
            },
            ..AppSettings::default()
        };
        legacy.normalize();
        assert_eq!(legacy.schema, APP_SETTINGS_SCHEMA);
        assert_eq!(legacy.read_aloud.style, READ_ALOUD_STYLE_AUTO);
        assert_eq!(read_aloud_style_label(&legacy.read_aloud.style), "Auto");

        // Schema 11-12 wrote the Narrator prose into settings that never chose a style; that exact
        // value migrates back to Auto.
        let mut forced = AppSettings {
            schema: 12,
            read_aloud: ReadAloudSettings {
                style: READ_ALOUD_STYLE_NARRATOR.into(),
                ..ReadAloudSettings::default()
            },
            ..AppSettings::default()
        };
        forced.normalize();
        assert_eq!(forced.read_aloud.style, READ_ALOUD_STYLE_AUTO);

        // A deliberate non-default preset survives the schema bump untouched.
        let mut chosen = AppSettings {
            schema: 12,
            read_aloud: ReadAloudSettings {
                style: READ_ALOUD_STYLE_CALM.into(),
                ..ReadAloudSettings::default()
            },
            ..AppSettings::default()
        };
        chosen.normalize();
        assert_eq!(chosen.read_aloud.style, READ_ALOUD_STYLE_CALM);

        assert_eq!(ReadAloudSettings::default().style, READ_ALOUD_STYLE_AUTO);
    }

    #[test]
    fn read_aloud_style_presets_cycle_and_keep_custom_values_identifiable() {
        assert_eq!(
            next_read_aloud_style(READ_ALOUD_STYLE_AUTO),
            READ_ALOUD_STYLE_NARRATOR
        );
        assert_eq!(
            next_read_aloud_style(READ_ALOUD_STYLE_NARRATOR),
            READ_ALOUD_STYLE_NEUTRAL
        );
        assert_eq!(
            next_read_aloud_style(READ_ALOUD_STYLE_EXPRESSIVE),
            READ_ALOUD_STYLE_AUTO
        );
        assert_eq!(
            next_read_aloud_style("legacy custom instruction"),
            READ_ALOUD_STYLE_AUTO
        );
        assert_eq!(read_aloud_style_label(READ_ALOUD_STYLE_AUTO), "Auto");
        assert_eq!(
            read_aloud_style_label("legacy custom instruction"),
            "Custom"
        );
    }

    #[test]
    fn newer_session_schema_is_not_overwritten_by_an_older_binary() {
        let temp = tempfile::tempdir().expect("tempdir");
        let original = br#"{"schema":2,"future_field":true}"#;
        fs::write(temp.path().join("session.json"), original).expect("write future session");

        let mut session = load_vault_session(temp.path());
        assert!(!session.persistence_writable());
        session.expanded_folders.push(path("docs"));
        save_vault_session(temp.path(), &session).expect("blocked save is a safe no-op");

        assert_eq!(
            fs::read(temp.path().join("session.json")).expect("future session remains"),
            original
        );
    }

    #[test]
    fn spotlight_frecency_is_bounded_and_increments_without_duplicate_keys() {
        let mut session = VaultSession::default();
        let note = path("note.md");
        assert!(session.touch_spotlight_file(&note, 10));
        assert!(session.touch_spotlight_file(&note, 20));
        assert_eq!(session.spotlight_files.len(), 1);
        assert_eq!(session.spotlight_files[0].hits, 2);
        assert_eq!(session.spotlight_files[0].last_used_ms, 20);

        for index in 0..(SPOTLIGHT_FRECENCY_LIMIT + 8) {
            session.touch_spotlight_query(&format!("query-{index}"), index as i64);
        }
        assert_eq!(session.spotlight_queries.len(), SPOTLIGHT_FRECENCY_LIMIT);
        assert!(
            session
                .spotlight_queries
                .iter()
                .all(|entry| entry.key != "query-0")
        );
    }

    #[test]
    fn rename_rewrites_spotlight_file_history_with_other_session_paths() {
        let mut session = VaultSession::default();
        session.touch_spotlight_file(&path("docs/a.md"), 1);
        session.rewrite_path_prefix(&path("docs"), &path("archive"));
        // The frecency key is a path string, so it carries the platform separator; the expectation is
        // built the same way the rewrite builds it, which keeps the assertion about the rename rather
        // than about a separator that differs on Windows.
        assert_eq!(
            session.spotlight_files[0].key,
            path("archive").0.join("a.md").to_string()
        );
    }

    #[test]
    fn rename_rewrites_session_paths_in_tabs_history_and_view_state() {
        let mut session = VaultSession {
            open_tabs: vec![path("docs/a.md")],
            active_tab: Some(path("docs/a.md")),
            expanded_folders: vec![path("docs")],
            tab_flows: vec![SessionTab {
                current_path: path("docs/a.md"),
                back: vec![path("docs/older.md")],
                forward: vec![],
                panes: vec![SessionPane {
                    current_path: path("docs/a.md"),
                    back: vec![path("docs/older.md")],
                    forward: vec![],
                }],
                active_pane: 0,
                locked: false,
                color: Some(TreeLabelColor::Purple),
            }],
            per_file_cursor_and_scroll_lru: vec![FileCursorScrollState {
                path: path("docs/a.md"),
                cursor_offset: 7,
                selection_anchor_offset: None,
                top_line: 2,
                top_offset_px: 0,
            }],
            sidebar_tree_top_path: Some(path("docs/older.md")),
            sidebar_flat_top_path: Some(path("docs/a.md")),
            ..VaultSession::default()
        };

        session.rewrite_path_prefix(&path("docs"), &path("archive"));
        assert_eq!(session.open_tabs, vec![path("archive/a.md")]);
        assert_eq!(session.tab_flows[0].back, vec![path("archive/older.md")]);
        assert_eq!(
            session.tab_flows[0].panes[0].back,
            vec![path("archive/older.md")]
        );
        assert_eq!(
            session.per_file_cursor_and_scroll_lru[0].path,
            path("archive/a.md")
        );
        assert_eq!(
            session.sidebar_tree_top_path,
            Some(path("archive/older.md"))
        );
        assert_eq!(session.sidebar_flat_top_path, Some(path("archive/a.md")));
    }

    /// A tab's colour label round-trips, and a session written before colours existed loads with
    /// every tab uncoloured rather than failing — the same in-place-migration promise `locked` makes.
    #[test]
    fn a_tab_colour_round_trips_and_an_older_session_loads_without_one() {
        let session = VaultSession {
            tab_flows: vec![
                SessionTab {
                    current_path: path("docs/a.md"),
                    back: vec![],
                    forward: vec![],
                    panes: vec![SessionPane {
                        current_path: path("docs/a.md"),
                        back: vec![],
                        forward: vec![],
                    }],
                    active_pane: 0,
                    locked: false,
                    color: Some(TreeLabelColor::Green),
                },
                SessionTab {
                    current_path: path("docs/b.md"),
                    back: vec![],
                    forward: vec![],
                    panes: vec![SessionPane {
                        current_path: path("docs/b.md"),
                        back: vec![],
                        forward: vec![],
                    }],
                    active_pane: 0,
                    locked: true,
                    color: None,
                },
            ],
            ..VaultSession::default()
        };
        let json = serde_json::to_string(&session).expect("a session serialises");
        let restored: VaultSession = serde_json::from_str(&json).expect("and deserialises");
        assert_eq!(restored.tab_flows, session.tab_flows);
        assert_eq!(restored.tab_flows[0].color, Some(TreeLabelColor::Green));
        assert_eq!(restored.tab_flows[1].color, None);

        // The pre-colour shape: a flow with no `color` key at all.
        let legacy = r#"{
            "schema": 1,
            "tab_flows": [
                { "current_path": "docs/a.md", "back": [], "forward": [], "locked": true }
            ]
        }"#;
        let restored: VaultSession =
            serde_json::from_str(legacy).expect("a session written before colours still loads");
        assert_eq!(restored.tab_flows.len(), 1);
        assert_eq!(restored.tab_flows[0].color, None);
        assert!(
            restored.tab_flows[0].locked,
            "the field that was already there must not be disturbed by the one that was added"
        );
    }

    /// Item 8 is additive: an older settings file reads the app-wide behaviour, and an older
    /// session keeps no per-vault choice. Once written, both survive a round trip.
    #[test]
    fn the_per_vault_file_view_preference_is_additive_and_round_trips() {
        let settings: AppSettings =
            serde_json::from_str("{}").expect("an empty settings object is the defaults");
        assert!(!settings.remember_sidebar_view_per_vault);

        let session: VaultSession =
            serde_json::from_str(r#"{"schema":1}"#).expect("an old session still loads");
        assert_eq!(session.sidebar_flat_files, None);

        let chosen = VaultSession {
            sidebar_flat_files: Some(true),
            ..VaultSession::default()
        };
        let text = serde_json::to_string(&chosen).expect("serialize");
        let restored: VaultSession = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(restored.sidebar_flat_files, Some(true));
    }
}
