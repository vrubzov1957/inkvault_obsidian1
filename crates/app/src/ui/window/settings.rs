//! The settings window — its own OS window, its own navigation and its own sections.
//!
//! Split out of `window.rs` in iteration 68. The code is moved verbatim; `use super::*` reaches the
//! helpers it already used when it lived in the parent module, including the shared
//! `SettingsSection` / `FontSettingTarget` enums, which the workspace's own settings overlay still
//! uses and which therefore stay in `mod.rs`.

use super::*;
use crate::i18n::{tr, tr_args};
use gpui::ScrollHandle;
use inkvault_core::session::Language;

/// Standalone settings root. Settings keep their own presentation state, while every mutation is
/// mirrored back to the originating workspace on that window's GPUI context. This keeps Settings
/// a real independent OS window instead of a modal layer over the editor.
pub struct SettingsWindow {
    settings: AppSettings,
    section: SettingsSection,
    tree_sort: TreeSortMode,
    available_fonts: Vec<String>,
    font_picker: Option<FontSettingTarget>,
    font_picker_list: ListState,
    /// The picker's filter query (iteration 79, item 5). Typed into a field above the list, so a
    /// catalog of a few hundred installed faces can be narrowed to the one the reader wants.
    ///
    /// The shared [`FilterField`] rather than a `String` (iteration 80, item 1): the field this
    /// replaced was a label with a caret drawn after it, so the caret sat one placeholder-width to
    /// the right of the text, never blinked, had no selection and could not be edited with the
    /// platform clipboard. The control already existed; it was simply not being used here.
    font_filter: FilterField,
    /// Whether the filter's caret is in the visible half of its blink.
    font_filter_caret_visible: bool,
    /// Whether a blink loop is already running, so a second one cannot double the rate.
    font_filter_blink_running: bool,
    /// The query the list was last built for. A repaint must not reset the list; a query change must.
    font_filter_list_query: String,
    font_filter_focus: gpui::FocusHandle,
    /// Where the field's text run was painted, so a press can be turned into a caret offset.
    ///
    /// A cell rather than a field: the painter learns the bounds and the pointer handler reads them,
    /// and both are the same `SettingsWindow`.
    font_filter_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    /// The anchor a drag selection extends from, in UTF-16 units. `None` between gestures.
    font_filter_drag_anchor: Option<usize>,
    font_catalog_loading: bool,
    target_workspace: AnyWindowHandle,
    plugin_store: PluginStore,
    plugin_catalog: PluginCatalog,
    plugin_operation_in_flight: bool,
    plugin_status: Option<String>,
    theme_preview_original: Option<ThemeSelection>,
    theme_operation_in_flight: bool,
    theme_status: Option<String>,
    /// The last thing that happened to the spelling user dictionary, or `None`. The list lives in a
    /// file outside the vault, so a failure to write it is the one thing this row can get wrong and
    /// the one thing the reader would otherwise never learn about.
    spelling_status: Option<String>,
    /// The target workspace's effective shell, as of the last refresh (ADR-0094).
    ///
    /// Cached because the Interface section is rebuilt on every keystroke and reading it needs the
    /// target window; refreshed when this window is built, after a profile selection and after every
    /// patch. The Interface rows render *this*, not the raw snapshot in `settings`: a locked row has
    /// to show the value the profile actually produces, which is precisely the value the reader
    /// cannot change from here.
    target_shell: EffectiveShell,
    /// The repository's size facts, once this window's own background read has answered.
    ///
    /// Measured here rather than read from the workspace because the workspace has no way to tell a
    /// Settings window that a number arrived: the two are separate entities with separate event
    /// loops, and a row that fills in on the reader's next stray mouse move is a row that looks
    /// broken. `None` until the read answers, and for a vault with no repository at all.
    repo_size: Option<crate::git::RepoDiskReport>,
    /// Whether that read is in flight, so a repaint of the section cannot start a second walk.
    repo_size_in_flight: bool,
    /// When the vault was last committed, once this window's own read has answered
    /// (iteration 91, item 3).
    ///
    /// The row that turns the timer on has to say when the last commit was, and that is a fact Git
    /// already knows — remembering "the moment this app last committed" would be wrong the first
    /// time the reader committed from a terminal and would be lost on restart. Measured here for
    /// the same reason as [`Self::repo_size`]: the workspace has no way to tell this window that a
    /// number arrived.
    last_commit: Option<LastCommit>,
    /// Whether that read is in flight, so a repaint cannot start a second `git log`.
    last_commit_in_flight: bool,
    /// This window asked the target workspace to initialize a repository (iteration 93, item 4).
    ///
    /// The init runs in the workspace — it owns the state, the notice and the auto-commit default —
    /// and its answer arrives through that window's own worker. This flag is what makes the row say
    /// "Initializing…" while that is true and re-read the answer a moment later, instead of showing
    /// the pre-init state until the reader happens to move the pointer.
    git_init_pending: bool,
    /// Horizontal scroll positions of the two theme rails (iteration 128, item 8). The theme
    /// cards used to be two vertical lists; with 50 built-in variants that pushed every other
    /// Appearance control far below the fold, so each appearance is a single horizontal rail.
    theme_light_scroll: ScrollHandle,
    theme_dark_scroll: ScrollHandle,
    _theme_appearance_subscription: gpui::Subscription,
}

/// What Git said about the vault's last commit (iteration 91, item 3).
///
/// Two different facts share one row, and only one of them is worth stating: "the branch has no
/// commits yet" is an answer, while "this window has not asked yet" is not. They are therefore
/// different values rather than the same `None` — a row that guessed "no commits yet" before the
/// worker answered would be wrong on every repository that has them.
#[derive(Clone, Debug, PartialEq, Eq)]
enum LastCommit {
    /// Git answered: the branch has no commits.
    NoneYet,
    /// Git answered with the commit's date, in the `%cI` form the history list also uses.
    At(String),
}

// The font picker's empty-state text (iteration 80, item 1) lives at its point of use, as
// `tr("Filter fonts…")`.
//
// It used to be a `const` here. The text is the Settings window's own string, not a
// `FilterTarget` placeholder: that enum is the *workspace's* routing table — the workspace sizes
// its per-field slot arrays from it and matches on it to find the focused field — and this field
// belongs to a different window that the workspace never paints. Borrowing the enum for an id and a
// placeholder would have forced a variant the workspace cannot serve.
//
// Iteration 95, item 4: a `const` cannot hold a message id — `tr` hands back a leaked table entry,
// not a literal — and that is exactly why this field stayed English in every language.

/// The font filter's text size in points, before the interface zoom.
///
/// One number, read by the painter *and* by the point-to-offset arithmetic. A second literal in
/// either place is a caret that lands in the wrong gap between two glyphs.
const FONT_FILTER_TEXT_SIZE: f32 = 11.5;

/// How long the Git row waits between looks at the target workspace after it asked for a `git init`
/// (iteration 93, item 4), and how many looks it takes. Five tries of 100 ms answer a loaded disk
/// without leaving a poll running.
const SETTINGS_GIT_INIT_POLL_MS: u64 = 100;
const SETTINGS_GIT_INIT_POLLS: usize = 5;

impl SettingsWindow {
    /// Read the target workspace's composed shell.
    ///
    /// `None` when the target window is gone — an in-window vault switch replaces the GPUI root and
    /// therefore the workspace entity, so a Settings window outliving its vault has no target at all.
    fn read_target_shell(&self, cx: &App) -> Option<EffectiveShell> {
        let target = self.target_workspace.downcast::<WorkspaceWindow>()?;
        target.read(cx).ok().map(|workspace| workspace.shell())
    }

    /// Re-read the target's shell into the cache. Called after anything that could change it.
    fn refresh_target_shell(&mut self, cx: &mut Context<Self>) {
        if let Some(shell) = self.read_target_shell(cx) {
            self.target_shell = shell;
        }
    }

    /// The value a shell row paints: the profile's answer when it owns the row, and the preference
    /// this window is about to apply otherwise (iteration 79, item 7).
    ///
    /// `target_shell` is refreshed **asynchronously** — `apply_to_workspace` spawns the write and only
    /// then re-reads the composed shell — so a row painted from it always shows the *previous* click.
    /// With a cyclic control that is indistinguishable from an inverted one: the reader clicks, the
    /// workspace changes, the label does not, and the next click advances from a value the label never
    /// showed. A free row therefore paints the same field its handler writes; a locked row still
    /// paints the profile's value, because that is the value the reader cannot change from here.
    fn shell_row_bool(&self, key: ShellKey, effective: bool, preference: bool) -> bool {
        if self.target_shell.is_locked(key) {
            effective
        } else {
            preference
        }
    }

    /// A shell row whose value is an enum: the profile's when it is locked, the preference otherwise.
    fn shell_row_minimap(&self, effective: MinimapMode, preference: MinimapMode) -> MinimapMode {
        if self.target_shell.is_locked(ShellKey::Minimap) {
            effective
        } else {
            preference
        }
    }

    /// Select a profile on the target workspace.
    ///
    /// Routed through the target's own `select_profile` rather than applied here: the profile is
    /// per-vault state and the workspace owns the transition (focus cleanup, panel close, metadata
    /// write). This window only asks and then re-reads the answer.
    fn select_target_profile(&mut self, profile: ShellProfile, cx: &mut Context<Self>) {
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                let _ = workspace.select_profile(profile, cx);
            });
            let _ = this.update(cx, |settings, cx| {
                settings.refresh_target_shell(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Toggle one of the *soft* rows on the target workspace.
    ///
    /// A soft row is not a snapshot field: the profile proposes a default and the reader's explicit
    /// choice is stored as a per-vault override, so the write has to go through the workspace's own
    /// setter rather than through `apply_to_workspace`. Going through the setter is also what makes
    /// the row honest when the profile owns it — the setter is the one place that refuses.
    fn set_target_shell_soft(&mut self, key: ShellKey, value: bool, cx: &mut Context<Self>) {
        self.set_target_shell_row(key, PrefValue::Bool(value), cx);
    }

    /// Write one shell row on the target workspace and paint the answer immediately.
    ///
    /// Two things happen before the write is dispatched, and both exist because the row is read
    /// before the spawned write lands (iteration 79, item 7):
    ///
    /// * the cached `target_shell` is updated, so a row painted from the composed shell shows the
    ///   value the reader just asked for;
    /// * the ordinary preference this window owns is updated as well, so the next
    ///   `apply_to_workspace` — which pushes the *whole* settings struct — cannot push the old value
    ///   back over the one the workspace just wrote.
    ///
    /// The write goes through the workspace's own setter rather than through `apply_to_workspace`
    /// because that is the one place that refuses a locked row and says why. A refusal leaves both
    /// copies untouched, which is the whole point of routing it there.
    fn set_target_shell_row(&mut self, key: ShellKey, value: PrefValue, cx: &mut Context<Self>) {
        if !self.target_shell.is_locked(key) {
            match (key, value) {
                (ShellKey::Spellcheck, PrefValue::Bool(on)) => self.target_shell.spellcheck = on,
                (ShellKey::CorrectionPopup, PrefValue::Bool(on)) => {
                    self.target_shell.correction_popup = on;
                }
                (ShellKey::FileTooltips, PrefValue::Bool(on)) => {
                    self.target_shell.file_tooltips = on;
                }
                (ShellKey::Minimap, PrefValue::Minimap(mode)) => {
                    self.target_shell.minimap_mode = mode;
                    self.settings.minimap_mode = mode;
                }
                _ => {}
            }
        }
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                let _ = workspace.set_shell_pref(key, value, cx);
            });
            let _ = this.update(cx, |settings, cx| {
                settings.refresh_target_shell(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// One Interface row whose value the active profile may own.
    ///
    /// A locked row shows the **effective** value and names the profile that fixed it, and it carries
    /// **no click handler at all** — not a disabled one. A handler that is merely disabled still
    /// exists, and the contract is that a hard-locked row cannot be written by any path; the honest
    /// rendering of that is a row that is not a control. The escape sentence is printed under it
    /// because a lock with no way out reads as a bug.
    fn shell_setting_row(
        &self,
        key: ShellKey,
        label: &'static str,
        description: &'static str,
        value: &'static str,
        id: &'static str,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Div {
        let settings = &self.settings;
        let shell = self.target_shell;
        let locked = shell.is_locked(key);
        let control = if locked {
            div()
                .id(SharedString::from(format!("{id}-locked")))
                .h(rems(34.0 / 16.0))
                .px_3()
                .rounded_md()
                .bg(BG_SELECTED)
                .border_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .gap_2()
                .text_size(ui_text_px(settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(icons::icon(icons::LOCK, 12.0, ICON_MUTED))
                .child(value)
        } else {
            Self::control_button(settings, id, value, on_click)
        };
        let row = Self::setting_row(settings, label, description).child(control);
        if locked {
            row.child(
                div()
                    .flex_none()
                    .text_size(ui_text_px(settings, 10.0))
                    .text_color(TEXT_MUTED)
                    // Iteration 95, item 4: the profile's own name is a message id too — "Standard"
                    // is a word on a button in this very window, so it cannot be spliced in raw.
                    .child(SharedString::from(tr_args(
                        "Fixed by {profile}. Choose Standard to change it.",
                        &[("profile", shell_profile_label(shell.profile))],
                    ))),
            )
        } else {
            row
        }
    }

    /// One claimed word, with the × that forgets it.
    ///
    /// The × is a plain button with no confirmation: what it removes is a word the reader typed once
    /// and can type again, and the row *is* the confirmation — the word sits next to it. A dialog
    /// here would cost more attention than the mistake it could prevent.
    fn dictionary_word_row(&self, word: &str, cx: &mut Context<Self>) -> gpui::Div {
        let owned = word.to_owned();
        div()
            .min_h(rems(38.0 / 16.0))
            .py_1()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .text_size(ui_text_px(&self.settings, 12.5))
                    .text_color(TEXT)
                    .child(owned.clone()),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "settings-dictionary-remove-{owned}"
                    )))
                    .size(rems(22.0 / 16.0))
                    .flex_none()
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.remove_dictionary_word(&owned, cx);
                    }))
                    .child(icons::icon(icons::CLOSE, 12.0, ICON_MUTED)),
            )
    }

    /// Forget one claimed word, and let the editor answer again.
    ///
    /// The file is written here, but the *underline* is the workspace's business: it caches the same
    /// list and has to re-run its pass, or the word stays clean until something unrelated happens to
    /// invalidate the cache. [`Self::apply_to_workspace`] is what reaches it.
    fn remove_dictionary_word(&mut self, word: &str, cx: &mut Context<Self>) {
        self.spelling_status = match crate::spelling::remove_from_user_dictionary(word) {
            Ok(true) => Some(tr_args("“{word}” removed.", &[("word", word)])),
            Ok(false) => Some(tr_args(
                "“{word}” was not in the dictionary.",
                &[("word", word)],
            )),
            Err(error) => Some(tr_args(
                "Could not save the dictionary: {error}",
                &[("error", &error.to_string())],
            )),
        };
        self.apply_to_workspace(cx);
        cx.notify();
    }

    /// The profile selector row: the first row of the Interface section.
    ///
    /// It leads the section because it decides what the rows *under* it mean: a reader who wonders
    /// why Tabs is not editable finds the answer above the question.
    fn render_shell_profile_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let profile = self.target_shell.profile;
        Self::setting_row(
            &self.settings,
            tr("Profile"),
            tr("Applies to this vault and is saved in vault.json. Code and Notes pin some shell rows; \
                locked rows are restored by selecting Standard."),
        )
        .child(div().flex_none().flex().items_center().gap_2().children(
            ShellProfile::ALL.into_iter().map(|candidate| {
                let selected = candidate == profile;
                div()
                    .id(SharedString::from(format!(
                        "settings-window-profile-{}",
                        candidate.id()
                    )))
                    .h(rems(34.0 / 16.0))
                    .px_3()
                    .rounded_md()
                    .bg(if selected { BG_SELECTED } else { BG_ROOT })
                    .border_1()
                    .border_color(if selected { ACCENT } else { BORDER })
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(ui_text_px(&self.settings, 11.5))
                    .text_color(if selected { TEXT } else { TEXT_CHROME })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_target_profile(candidate, cx);
                    }))
                    .child(shell_profile_label(candidate))
            }),
        ))
    }
}

/// The gradient tile and glyph for one Settings navigation row (iteration 128, item 8).
///
/// The colours are the saturated identity pairs of the Nexus/Rex settings sidebar rather than
/// theme tokens, so the tiles stay vivid in every palette and light/dark mode.
fn settings_section_icon(section: SettingsSection) -> (u32, u32, &'static str) {
    match section {
        SettingsSection::General => (0x6d5ef8ff, 0x22d3eeff, icons::SETTINGS_GENERAL),
        SettingsSection::Appearance => (0xf59e0bff, 0xec4899ff, icons::SETTINGS_APPEARANCE),
        SettingsSection::Interface => (0x06b6d4ff, 0xa855f7ff, icons::SETTINGS_THEMES),
        SettingsSection::Editor => (0x10b981ff, 0x3b82f6ff, icons::SETTINGS_TERMINAL),
        SettingsSection::FilesAndLinks => (0xf472b6ff, 0x8b5cf6ff, icons::SETTINGS_SHELL),
        SettingsSection::UserDictionary => (0x14b8a6ff, 0x6366f1ff, icons::SETTINGS_SEARCH),
        SettingsSection::Hotkeys => (0x64748bff, 0x94a3b8ff, icons::SETTINGS_SHORTCUTS),
        SettingsSection::CorePlugins => (0x6366f1ff, 0x06b6d4ff, icons::SETTINGS_ERGONOMICS),
        SettingsSection::CommunityPlugins => (0xfb7185ff, 0xf59e0bff, icons::SETTINGS_AI),
        SettingsSection::About => (0x0ea5e9ff, 0x6366f1ff, icons::SETTINGS_ABOUT),
    }
}

fn validate_tts_manifest_exports(
    manifest: &crate::plugins::manifest::PluginManifest,
    exports: &[inkvault_plugin_runtime::TtsProviderInfo],
) -> Result<(), String> {
    if exports.len() != manifest.tts_providers.len() {
        return Err(format!(
            "manifest declares {} TTS provider(s) but component exports {}",
            manifest.tts_providers.len(),
            exports.len()
        ));
    }
    for declared in &manifest.tts_providers {
        let exported = exports
            .iter()
            .find(|provider| provider.id == declared.id)
            .ok_or_else(|| format!("component does not export TTS provider `{}`", declared.id))?;
        let exported_voices = exported
            .voices
            .iter()
            .map(|voice| voice.id.as_str())
            .collect::<Vec<_>>();
        let declared_voices = declared
            .voices
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let exported_models = exported
            .models
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let declared_models = declared
            .models
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        if exported.name != declared.name
            || exported.default_voice_id != declared.default_voice
            || exported.default_model != declared.default_model
            || exported.requires_network != declared.requires_network
            || exported.supports_language != declared.supports_language
            || exported.supports_speed != declared.supports_speed
            || exported.supports_style != declared.supports_style
            || exported_voices != declared_voices
            || exported_models != declared_models
        {
            return Err(format!(
                "component metadata for TTS provider `{}` does not match plugin.toml",
                declared.id
            ));
        }
    }
    Ok(())
}

impl SettingsWindow {
    #[must_use]
    pub fn new(
        settings: AppSettings,
        tree_sort: TreeSortMode,
        mut available_fonts: Vec<String>,
        target_workspace: AnyWindowHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        available_fonts.extend([
            settings.ui_font_family.clone(),
            settings.tree_font_family.clone(),
            settings.editor_font_family.clone(),
            settings.code_font_family.clone(),
        ]);
        available_fonts = with_recommended_fonts(available_fonts);
        let font_catalog = FontCatalogWorker::spawn(available_fonts.clone());
        cx.spawn(async move |this, cx| {
            let Ok(result) = font_catalog.results.recv().await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.font_catalog_loading = false;
                    cx.notify();
                });
                return;
            };
            let _ = this.update(cx, move |settings, cx| {
                settings.font_catalog_loading = false;
                match result {
                    Ok(fonts) => {
                        // The read can land long after the picker was opened; keep the reader where
                        // they were instead of throwing the list back to the first entry (iteration
                        // 79, item 4).
                        let top =
                            list_top_name(&settings.font_picker_list, &settings.available_fonts);
                        settings.available_fonts = with_recommended_fonts(fonts);
                        reset_named_list_keeping_top(
                            &settings.font_picker_list,
                            top.as_deref(),
                            &settings.available_fonts,
                        );
                    }
                    Err(message) => {
                        tracing::warn!(%message, "installed font catalog failed in Settings");
                    }
                }
                cx.notify();
            });
        })
        .detach();
        let plugin_store = PluginStore::system();
        let plugin_catalog = plugin_store.discover();
        let section = SettingsSection::from_preference(settings.last_settings_section);
        // The target's composed shell, read once here and refreshed after anything that can change
        // it. The fallback is a Standard composition, which is what the rows show when the target
        // window is already gone — better than showing nothing at all in a window that is still up.
        let target_shell = target_workspace
            .downcast::<WorkspaceWindow>()
            .and_then(|target| target.read(cx).ok().map(|workspace| workspace.shell()))
            .unwrap_or_else(|| {
                resolve(ShellInput {
                    profile: &PersistedShellProfile::Missing,
                    base: &settings,
                    soft_overrides: ShellSoftOverrides::default(),
                    session: &VaultSession::default(),
                    runtime_surface: SidebarSurface::FilesTree,
                    base_sidebar_visible: true,
                    temporary_workspace: false,
                    focus_active: false,
                })
            });
        Self {
            settings,
            section,
            tree_sort,
            font_picker_list: ListState::new(available_fonts.len(), ListAlignment::Top, px(48.0)),
            available_fonts,
            font_picker: None,
            font_filter: FilterField::default(),
            font_filter_caret_visible: true,
            font_filter_blink_running: false,
            font_filter_list_query: String::new(),
            font_filter_focus: cx.focus_handle(),
            font_filter_bounds: Rc::new(RefCell::new(None)),
            font_filter_drag_anchor: None,
            font_catalog_loading: true,
            target_workspace,
            plugin_store,
            plugin_catalog,
            plugin_operation_in_flight: false,
            plugin_status: None,
            theme_preview_original: None,
            theme_operation_in_flight: false,
            theme_status: None,
            spelling_status: None,
            target_shell,
            repo_size: None,
            repo_size_in_flight: false,
            last_commit: None,
            last_commit_in_flight: false,
            git_init_pending: false,
            theme_light_scroll: ScrollHandle::new(),
            theme_dark_scroll: ScrollHandle::new(),
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    fn apply_to_workspace(&mut self, cx: &mut Context<Self>) {
        self.settings.normalize();
        let settings = self.settings.clone();
        let tree_sort = self.tree_sort;
        let target_workspace = self.target_workspace;
        let Some(target) = target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = target.update(cx, move |workspace, window, cx| {
                let reading_changed = workspace.app.settings.reading_mode != settings.reading_mode;
                let zoom_changed =
                    (workspace.app.settings.ui_zoom - settings.ui_zoom).abs() >= f32::EPSILON;
                let top_line = workspace.editor_list.logical_scroll_top().item_ix;
                let top_source_line = workspace.editor.source_line_for_block_index(top_line);
                let remember_view_before = workspace.app.settings.remember_sidebar_view_per_vault;
                let current_flat_view = workspace.preferred_sidebar_flat_files();
                workspace.app.settings = settings.clone();
                // Turning the per-vault memory on adopts the view already on screen instead of
                // waiting for the next click; turning it off copies that view back to the app-wide
                // fallback, so the next vault does not reopen on a stale choice (item 8).
                if settings.remember_sidebar_view_per_vault && !remember_view_before {
                    if workspace.vault.session.sidebar_flat_files.is_none() {
                        workspace.vault.session.sidebar_flat_files = Some(current_flat_view);
                        workspace.mark_session_dirty();
                    }
                } else if !settings.remember_sidebar_view_per_vault && remember_view_before {
                    workspace.app.settings.sidebar_flat_files = current_flat_view;
                }
                workspace.git.next_auto_commit_due = None;
                workspace.read_aloud.follow = settings.read_aloud.follow;
                workspace.read_aloud_backend = workspace
                    .read_aloud_backend_from_settings()
                    .unwrap_or(SpeechBackend::System);
                workspace.search.loose_search = settings.loose_search;
                // The ignored-word list is a file, not a settings field, so the workspace is told to
                // re-read it whenever settings are written — and a re-read now also means "the
                // pass's own answer is stale", so the cached list is replaced and the next pass is
                // allowed to run again. That is what makes a word taken out of the list become an
                // underlined word again instead of a silently clean one. The command coalesces, and
                // a few hundred bytes is cheap enough to re-read on every change rather than
                // tracking whether this particular change touched it.
                workspace.refresh_spelling_dictionary();
                workspace.app.sidebar_visible = settings.sidebar_visible;
                workspace.vault.tree_sort = tree_sort;
                workspace.sidebar_resize_active = false;
                if zoom_changed {
                    window.set_rem_size(px(BASE_REM_SIZE * settings.ui_zoom));
                }
                workspace.editor.invalidate_projection();
                workspace.editor_list_document = None;
                workspace.editor_list_revision = None;
                if reading_changed {
                    workspace.editor.pending_scroll_source_line = Some(top_source_line);
                    workspace.editor.pending_scroll_line = None;
                    workspace.editor.pending_scroll_offset_px = None;
                } else {
                    // The list is rebuilt below (`editor_list_document = None`), which drops its scroll
                    // offset, so *every* non-reading-mode setting change has to re-arm the top block
                    // or the editor snaps to the top of the note. This used to be `else if
                    // zoom_changed`, which left the spell-check toggle (and show-source, editor width,
                    // line numbers, minimap, tree sort, ...) with no anchor at all -- turning system
                    // spell checking off scrolled the reader to the start of the file.
                    workspace.editor.pending_scroll_line = Some(top_line);
                    workspace.editor.pending_scroll_source_line = None;
                    workspace.editor.pending_scroll_offset_px = None;
                }
                workspace.reset_minimap_for_navigation();
                workspace.mark_session_dirty();
                workspace.persist_app_settings();
                cx.notify();
            });
            // The rows render the *composed* shell, so the cache has to follow the patch. Without
            // this the label under a just-changed row would keep the previous value until the window
            // was reopened.
            let _ = this.update(cx, |settings, cx| {
                settings.refresh_target_shell(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn begin_theme_preview(&mut self) {
        if self.theme_preview_original.is_none() {
            self.theme_preview_original = Some(self.settings.theme.clone());
        }
    }

    fn preview_theme_mode(&mut self, mode: ThemeModePreference, cx: &mut Context<Self>) {
        self.begin_theme_preview();
        self.settings.theme.mode = mode;
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some(crate::i18n::tr_args(
            "Previewing {mode} mode — Apply keeps this selection.",
            &[(
                "mode",
                match mode {
                    ThemeModePreference::System => tr("System"),
                    ThemeModePreference::Light => tr("Light"),
                    ThemeModePreference::Dark => tr("Dark"),
                },
            )],
        ));
        cx.notify();
    }

    fn preview_theme_variant(
        &mut self,
        appearance: theme::ThemeAppearance,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_theme_preview();
        match appearance {
            theme::ThemeAppearance::Light => self.settings.theme.light = name.clone(),
            theme::ThemeAppearance::Dark => self.settings.theme.dark = name.clone(),
        }
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some(crate::i18n::tr_args(
            "Preview selection changed to {name}. The currently active appearance updates immediately.",
            &[("name", name.as_str())],
        ));
        cx.notify();
    }

    fn preview_default_theme(&mut self, cx: &mut Context<Self>) {
        self.begin_theme_preview();
        self.settings.theme = ThemeSelection::default();
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some(tr("Previewing InkVault default theme selection.").into());
        cx.notify();
    }

    fn commit_theme_preview(&mut self, cx: &mut Context<Self>) {
        if self.theme_preview_original.is_none() {
            return;
        }
        self.settings.normalize();
        let selection = self.settings.theme.clone();
        self.theme_preview_original = None;
        theme::commit_selection(cx, selection.clone());
        self.theme_status = Some(tr("Theme selection saved.").into());
        if let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() {
            cx.spawn(async move |_, cx| {
                let _ = target.update(cx, move |workspace, _, cx| {
                    workspace.app.settings.theme = selection;
                    // A color-only change is paint state: do not invalidate Markdown projection,
                    // editor list identity, source maps, or the search/index path.
                    workspace.persist_app_settings();
                    cx.notify();
                });
            })
            .detach();
        } else if let Err(error) = save_settings(&self.settings) {
            self.theme_status = Some(tr_args(
                "Theme settings could not be saved: {error}",
                &[("error", &error.to_string())],
            ));
        }
        cx.notify();
    }

    pub fn cancel_theme_preview(&mut self, cx: &mut Context<Self>) {
        let Some(original) = self.theme_preview_original.take() else {
            return;
        };
        self.settings.theme = original;
        theme::cancel_preview(cx);
        self.theme_status = Some(tr("Theme preview cancelled.").into());
        cx.notify();
    }

    fn reload_themes(&mut self, cx: &mut Context<Self>) {
        if self.theme_operation_in_flight {
            return;
        }
        self.theme_operation_in_flight = true;
        self.theme_status = Some(tr("Reloading local theme files…").into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = cx
                .background_executor()
                .spawn(async { theme::loader::load_registry() });
            let bundle = task.await;
            let diagnostic_count = bundle.diagnostics.len();
            let _ = this.update(cx, move |settings, cx| {
                theme::replace_registry(cx, bundle);
                settings.theme_operation_in_flight = false;
                settings.theme_status = Some(if diagnostic_count == 0 {
                    tr("Themes reloaded.").into()
                } else {
                    tr_args(
                        "Themes reloaded with {count} diagnostic(s).",
                        &[("count", &diagnostic_count.to_string())],
                    )
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn install_local_theme(&mut self, cx: &mut Context<Self>) {
        if self.theme_operation_in_flight {
            return;
        }
        let receiver = cx.prompt_for_paths(theme_prompt_options());
        self.theme_operation_in_flight = true;
        self.theme_status = Some(tr("Choose an InkVault theme-family JSON file…").into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.theme_operation_in_flight = false;
                    settings.theme_status = None;
                    cx.notify();
                });
                return;
            };
            let Some(selected) = paths.into_iter().next() else {
                let _ = this.update(cx, |settings, cx| {
                    settings.theme_operation_in_flight = false;
                    settings.theme_status = None;
                    cx.notify();
                });
                return;
            };
            let task = cx
                .background_executor()
                .spawn(async move { theme::loader::install_theme_file(&selected) });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.theme_operation_in_flight = false;
                match result {
                    Ok((destination, bundle)) => {
                        let diagnostic_count = bundle.diagnostics.len();
                        theme::replace_registry(cx, bundle);
                        settings.theme_status = Some(if diagnostic_count == 0 {
                            tr_args(
                                "Installed {path}.",
                                &[("path", &destination.display().to_string())],
                            )
                        } else {
                            tr_args(
                                "Installed {path} with {count} load diagnostic(s).",
                                &[
                                    ("path", &destination.display().to_string()),
                                    ("count", &diagnostic_count.to_string()),
                                ],
                            )
                        });
                    }
                    Err(error) => {
                        settings.theme_status = Some(tr_args(
                            "Theme install failed: {error}",
                            &[("error", &error)],
                        ));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn publish_plugin_catalog(
        target_workspace: AnyWindowHandle,
        catalog: PluginCatalog,
        cx: &mut App,
    ) {
        let Some(target) = target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        let _ = target.update(cx, move |workspace, _, cx| {
            workspace.reload_plugin_catalog(catalog, cx);
        });
    }

    fn run_plugin_command_from_settings(
        &self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace.run_plugin_command(plugin_id, command_id, cx);
            });
        })
        .detach();
    }

    fn configure_read_aloud_from_settings(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        let Some(plugin) = self
            .plugin_catalog
            .plugins
            .iter()
            .find(|plugin| plugin.manifest.id == plugin_id)
        else {
            self.plugin_status = Some(tr_args(
                "Plugin `{plugin}` is no longer installed.",
                &[("plugin", &plugin_id)],
            ));
            cx.notify();
            return;
        };
        if !plugin.enabled {
            self.plugin_status =
                Some(tr("Enable the TTS plugin before configuring Read Aloud.").into());
            cx.notify();
            return;
        }
        let Some(provider) = plugin.manifest.tts_providers.first() else {
            self.plugin_status = Some(tr("This plugin does not declare a TTS provider.").into());
            cx.notify();
            return;
        };
        self.settings.read_aloud.plugin_id = plugin_id.clone();
        self.settings.read_aloud.provider = provider.id.clone();
        self.settings.read_aloud.voice = provider.default_voice.clone();
        self.settings.read_aloud.model = provider.default_model.clone();
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            self.plugin_status =
                Some(tr("Workspace is unavailable; Read Aloud was not configured.").into());
            cx.notify();
            return;
        };
        self.plugin_status = Some(tr_args(
            "Read Aloud source: {provider}.",
            &[("provider", &provider.name)],
        ));
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace.configure_read_aloud_plugin(&plugin_id, cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn clear_read_aloud_consent_for_plugin(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        let prefix = format!("{plugin_id}|");
        self.settings
            .read_aloud
            .approved_origins
            .retain(|key| !key.starts_with(&prefix));
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            self.plugin_status =
                Some(tr("Workspace is unavailable; consent was not changed.").into());
            cx.notify();
            return;
        };
        self.plugin_status = Some(tr("Read Aloud network consent cleared for this plugin.").into());
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace
                    .app
                    .settings
                    .read_aloud
                    .approved_origins
                    .retain(|key| !key.starts_with(&prefix));
                workspace.persist_app_settings();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn set_plugin_secret_from_clipboard(
        &mut self,
        plugin_id: String,
        slot: String,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_operation_in_flight {
            return;
        }
        let Some(secret) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            self.plugin_status = Some(tr_args(
                "Clipboard does not contain text for {label}.",
                &[("label", &label)],
            ));
            cx.notify();
            return;
        };
        let secret = secret.trim_end_matches(['\r', '\n']).to_owned();
        if secret.is_empty() {
            self.plugin_status = Some(tr_args(
                "Clipboard value for {label} is empty.",
                &[("label", &label)],
            ));
            cx.notify();
            return;
        }
        self.plugin_operation_in_flight = true;
        self.plugin_status = Some(tr_args(
            "Storing {label} in the OS credential store…",
            &[("label", &label)],
        ));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = cx.background_executor().spawn(async move {
                tts_host::store_secret(&plugin_id, &slot, &secret)
                    .map_err(|error| error.to_string())
            });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_status = Some(match result {
                    Ok(()) => tr_args(
                        "Stored {label} in the OS credential store.",
                        &[("label", &label)],
                    ),
                    Err(error) => tr_args(
                        "Could not store {label}: {error}",
                        &[("label", &label), ("error", &error)],
                    ),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn clear_plugin_secret(
        &mut self,
        plugin_id: String,
        slot: String,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        self.plugin_status = Some(tr_args("Clearing {label}…", &[("label", &label)]));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = cx.background_executor().spawn(async move {
                tts_host::delete_secret(&plugin_id, &slot).map_err(|error| error.to_string())
            });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_status = Some(match result {
                    Ok(()) => tr_args("Cleared {label}.", &[("label", &label)]),
                    Err(error) => tr_args(
                        "Could not clear {label}: {error}",
                        &[("label", &label), ("error", &error)],
                    ),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn install_local_plugin(&mut self, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        let receiver = cx.prompt_for_paths(plugin_prompt_options());
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        self.plugin_operation_in_flight = true;
        self.plugin_status =
            Some(tr("Choose a compiled plugin component or package directory…").into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.plugin_operation_in_flight = false;
                    settings.plugin_status = None;
                    cx.notify();
                });
                return;
            };
            let Some(selected) = paths.into_iter().next() else {
                let _ = this.update(cx, |settings, cx| {
                    settings.plugin_operation_in_flight = false;
                    settings.plugin_status = None;
                    cx.notify();
                });
                return;
            };
            let background_store = store.clone();
            let task = cx.background_executor().spawn(async move {
                let result = background_store.install(&selected);
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(plugin) => tr_args(
                        "Installed {name} {version}. Enable it to expose its contributions.",
                        &[
                            ("name", &plugin.manifest.name),
                            ("version", &plugin.manifest.version),
                        ],
                    ),
                    Err(error) => tr_args(
                        "Plugin install failed: {error}",
                        &[("error", &error.to_string())],
                    ),
                });
                cx.notify();
            });
            cx.update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn set_plugin_enabled(&mut self, plugin_id: String, enabled: bool, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        cx.spawn(async move |this, cx| {
            let background_store = store.clone();
            let id_for_task = plugin_id.clone();
            let task = cx.background_executor().spawn(async move {
                let result: Result<(), String> = if enabled {
                    let catalog = background_store.discover();
                    let component = catalog
                        .plugins
                        .iter()
                        .find(|plugin| plugin.manifest.id == id_for_task)
                        .map(|plugin| (plugin.component_path.clone(), plugin.manifest.clone()))
                        .ok_or_else(|| format!("plugin `{id_for_task}` is not installed"));
                    component
                        .and_then(|(component_path, manifest)| {
                            let mut runtime = inkvault_plugin_runtime::PluginRuntime::new(
                                inkvault_plugin_runtime::RuntimeEngine::Pulley,
                            )
                            .map_err(|error| format!("component validation failed: {error}"))?;
                            if manifest.api == inkvault_plugin_runtime::TTS_PROVIDER_API {
                                let exports =
                                    runtime.tts_providers(&component_path).map_err(|error| {
                                        format!("component validation failed: {error}")
                                    })?;
                                validate_tts_manifest_exports(&manifest, &exports).map_err(
                                    |error| format!("component validation failed: {error}"),
                                )
                            } else {
                                runtime
                                    .validate_component_for_api(&component_path, &manifest.api)
                                    .map_err(|error| {
                                        format!("component validation failed: {error}")
                                    })
                            }
                        })
                        .and_then(|()| {
                            background_store
                                .set_enabled(&id_for_task, true)
                                .map_err(|error| error.to_string())
                        })
                } else {
                    background_store
                        .set_enabled(&id_for_task, false)
                        .map_err(|error| error.to_string())
                };
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(()) if enabled => tr_args("Enabled {plugin}", &[("plugin", &plugin_id)]),
                    Ok(()) => tr_args("Disabled {plugin}", &[("plugin", &plugin_id)]),
                    Err(error) => tr_args(
                        "Could not change {plugin}: {error}",
                        &[("plugin", &plugin_id), ("error", &error.to_string())],
                    ),
                });
                cx.notify();
            });
            cx.update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn uninstall_plugin(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        cx.spawn(async move |this, cx| {
            let background_store = store.clone();
            let id_for_task = plugin_id.clone();
            let task = cx.background_executor().spawn(async move {
                let result = background_store.uninstall(&id_for_task);
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(()) => tr_args("Uninstalled {plugin}", &[("plugin", &plugin_id)]),
                    Err(error) => tr_args(
                        "Could not uninstall {plugin}: {error}",
                        &[("plugin", &plugin_id), ("error", &error.to_string())],
                    ),
                });
                cx.notify();
            });
            cx.update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn cycle_font(&mut self, target: FontSettingTarget, forward: bool, cx: &mut Context<Self>) {
        if self.available_fonts.is_empty() {
            return;
        }
        let current = match target {
            FontSettingTarget::Interface => &self.settings.ui_font_family,
            FontSettingTarget::Tree => &self.settings.tree_font_family,
            FontSettingTarget::Editor => &self.settings.editor_font_family,
            FontSettingTarget::Code => &self.settings.code_font_family,
        };
        let current_index = self
            .available_fonts
            .iter()
            .position(|font| font == current)
            .unwrap_or(0);
        let next = if forward {
            (current_index + 1) % self.available_fonts.len()
        } else {
            current_index
                .checked_sub(1)
                .unwrap_or(self.available_fonts.len() - 1)
        };
        let family = self.available_fonts[next].clone();
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_family = family,
            FontSettingTarget::Tree => self.settings.tree_font_family = family,
            FontSettingTarget::Editor => self.settings.editor_font_family = family,
            FontSettingTarget::Code => self.settings.code_font_family = family,
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn adjust_font(&mut self, target: FontSettingTarget, delta: f32, cx: &mut Context<Self>) {
        match target {
            FontSettingTarget::Interface => {
                self.settings.ui_font_size = (self.settings.ui_font_size + delta).clamp(10.0, 22.0)
            }
            FontSettingTarget::Tree => {
                self.settings.tree_font_size =
                    (self.settings.tree_font_size + delta).clamp(10.0, 22.0)
            }
            FontSettingTarget::Editor => {
                self.settings.font_size = (self.settings.font_size + delta).clamp(12.0, 28.0)
            }
            FontSettingTarget::Code => {}
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn font_family_for_target(&self, target: FontSettingTarget) -> &str {
        match target {
            FontSettingTarget::Interface => &self.settings.ui_font_family,
            FontSettingTarget::Tree => &self.settings.tree_font_family,
            FontSettingTarget::Editor => &self.settings.editor_font_family,
            FontSettingTarget::Code => &self.settings.code_font_family,
        }
    }

    fn set_font_family(
        &mut self,
        target: FontSettingTarget,
        family: String,
        cx: &mut Context<Self>,
    ) {
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_family = family,
            FontSettingTarget::Tree => self.settings.tree_font_family = family,
            FontSettingTarget::Editor => self.settings.editor_font_family = family,
            FontSettingTarget::Code => self.settings.code_font_family = family,
        }
        self.close_font_picker();
        self.apply_to_workspace(cx);
        cx.notify();
    }

    /// Close the picker and stand its filter field down.
    ///
    /// `font_picker` and `font_filter.focused` are two halves of one fact — *the picker is open and
    /// the field has the keyboard* — and the blink loop reads both. Setting only the first leaves a
    /// loop that can never retire, and a field that still paints its border as focused. Every path
    /// that closes the picker goes through here.
    fn close_font_picker(&mut self) {
        self.font_picker = None;
        self.font_filter.focused = false;
        self.font_filter_drag_anchor = None;
    }

    const fn default_font_family(target: FontSettingTarget) -> &'static str {
        match target {
            FontSettingTarget::Interface => DEFAULT_UI_FONT_FAMILY,
            FontSettingTarget::Tree => DEFAULT_TREE_FONT_FAMILY,
            FontSettingTarget::Editor => DEFAULT_EDITOR_FONT_FAMILY,
            FontSettingTarget::Code => DEFAULT_CODE_FONT_FAMILY,
        }
    }

    fn reset_font_family(&mut self, target: FontSettingTarget, cx: &mut Context<Self>) {
        self.set_font_family(target, Self::default_font_family(target).to_owned(), cx);
    }

    /// One press of the code-block font size control: whole points, clamped, applied at once.
    fn adjust_code_font_offset(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.settings.code_font_size_offset =
            (self.settings.code_font_size_offset + delta).clamp(-6.0, 12.0);
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn reset_code_font_offset(&mut self, cx: &mut Context<Self>) {
        self.settings.code_font_size_offset = DEFAULT_CODE_FONT_SIZE_OFFSET;
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn reset_font_size(&mut self, target: FontSettingTarget, cx: &mut Context<Self>) {
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_size = DEFAULT_UI_FONT_SIZE,
            FontSettingTarget::Tree => self.settings.tree_font_size = DEFAULT_TREE_FONT_SIZE,
            FontSettingTarget::Editor => self.settings.font_size = DEFAULT_EDITOR_FONT_SIZE,
            FontSettingTarget::Code => return,
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn apply_editor_font_preset(&mut self, code_like: bool, cx: &mut Context<Self>) {
        self.settings.editor_font_family = if code_like {
            "PT Mono".into()
        } else {
            "PT Sans".into()
        };
        self.settings.code_font_family = "PT Mono".into();
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn remember_section(&mut self, section: SettingsSection, cx: &mut Context<Self>) {
        self.section = section;
        self.close_font_picker();
        self.settings.last_settings_section = section.preference();
        let preference = self.settings.last_settings_section;
        if let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() {
            cx.spawn(async move |_, cx| {
                let _ = target.update(cx, move |workspace, _, cx| {
                    workspace.app.settings.last_settings_section = preference;
                    workspace.settings_section = SettingsSection::from_preference(preference);
                    workspace.persist_app_settings();
                    cx.notify();
                });
            })
            .detach();
        } else if let Err(error) = save_settings(&self.settings) {
            tracing::warn!(%error, "could not persist last Settings section");
        }
        cx.notify();
    }

    /// The picker's filter field (iteration 79, item 5; rebuilt in iteration 80, item 1).
    ///
    /// A real field rather than a label: the picker is opened from a click on the font name, so the
    /// field takes focus on opening and the reader can start typing immediately. It is painted by
    /// hand for the same reason every other input in this application is — the caret, the selection
    /// and the pointer arithmetic are the app's own, and GPUI 0.2 has no text element to borrow.
    ///
    /// The geometry is the workspace's own filter field's geometry (`render_filter_field`), and it
    /// is that way for a reason: the caret is a **zero-width** child between the two halves of the
    /// text, so it is drawn where the next character will go instead of pushing the text one glyph
    /// to the right, and there is no `gap` on the row, for the same reason. The old field painted
    /// `placeholder-or-text` as one node and appended the caret after it, so with an empty query the
    /// caret sat one whole placeholder-width to the right of the position typing actually started
    /// at — the reported defect.
    fn render_font_filter_field(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let focused = self.font_filter_focus.is_focused(window);
        let query = self.font_filter.query.clone();
        let caret_utf16 = self.font_filter.caret_utf16();
        let caret_byte = utf8_offset_for_utf16_in_str(&query, caret_utf16, false);
        // The selection is painted, exactly as the workspace's own filter paints it. Without this
        // the field *has* a selection -- `select_all`, the arrows with Shift and the word jump all
        // set one -- but draws nothing for it, so every selection gesture looks dead and the
        // clipboard chords look broken.
        let selection = self
            .font_filter
            .normalized_range(&self.font_filter.selection_utf16)
            .unwrap_or(caret_utf16..caret_utf16);
        let selection_start_byte = utf8_offset_for_utf16_in_str(&query, selection.start, false);
        let selection_end_byte = utf8_offset_for_utf16_in_str(&query, selection.end, true);
        let selection_style = HighlightStyle {
            color: Some(Hsla::from(TEXT)),
            background_color: Some(Hsla::from(EDITOR_SELECTION_BG)),
            ..Default::default()
        };
        let (before_selection, after_selection) = selection_highlight_halves(
            caret_byte,
            selection_start_byte,
            selection_end_byte,
            self.font_filter.selection_reversed,
        );
        let mut before_highlights = Vec::new();
        if let Some(range) = before_selection {
            before_highlights.push((range, selection_style));
        }
        let before =
            StyledText::new(query[..caret_byte].to_owned()).with_highlights(before_highlights);
        // The placeholder is the *after* half only when there is no text at all, so it can never be
        // pushed to the right of the caret: an empty query has its caret at byte zero, which puts
        // the whole placeholder after it.
        let after_text = if query.is_empty() {
            tr("Filter fonts…").to_owned()
        } else {
            query[caret_byte..].to_owned()
        };
        let mut after_highlights = Vec::new();
        if let Some(range) = after_selection {
            after_highlights.push((range, selection_style));
        }
        let after = StyledText::new(after_text).with_highlights(after_highlights);
        let input_color = if query.is_empty() { TEXT_MUTED } else { TEXT };
        // The caret is painted by `caret_slot` — a bar, never a glyph (iteration 101, item 3).
        let caret_visible = focused && self.font_filter_caret_visible;
        let bounds = self.font_filter_bounds.clone();
        div()
            .id("settings-window-font-filter-row")
            .h(rems(30.0 / 16.0))
            .mx_3()
            .mb_2()
            .flex()
            .items_center()
            .child(
                div()
                    .id("settings-window-font-filter")
                    .relative()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .px_2()
                    .rounded_sm()
                    .bg(BG_SIDEBAR)
                    .border_1()
                    .border_color(if focused { ACCENT } else { BORDER })
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .cursor(CursorStyle::IBeam)
                    .text_size(ui_text_px(&self.settings, FONT_FILTER_TEXT_SIZE))
                    .text_color(input_color)
                    .track_focus(&self.font_filter_focus)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(Self::begin_font_filter_pointer),
                    )
                    .on_key_down(cx.listener(Self::handle_font_filter_key))
                    // The run of text is its own box so it can end where the control begins, and
                    // so the caret has a box of its own to be zero-width in.
                    .child(
                        div()
                            .id("settings-window-font-filter-text")
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .flex()
                            .items_center()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(before)
                            .child(caret_slot(caret_visible, rems(CARET_SLOT_HEIGHT / 16.0)))
                            .child(after),
                    )
                    // The control's slot, claimed only while there is something to clear: a control
                    // painted over the text it clears hides the last characters of the query.
                    .when(!query.is_empty(), |field| {
                        field.child(
                            div()
                                .flex_none()
                                .w(rems(SIDEBAR_FILTER_CLEAR_RESERVE / 16.0)),
                        )
                    })
                    // The text run's own bounds, so a press can be turned into a caret offset.
                    .child(
                        canvas(
                            move |element_bounds, _, _| {
                                *bounds.borrow_mut() = Some(element_bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top(px(0.0))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .left(px(0.0)),
                    )
                    // Painted last, so it is the control the pointer meets first, and only once the
                    // field has something to clear.
                    .when(!query.is_empty(), |field| {
                        field.child(
                            div()
                                .id("settings-window-font-filter-clear")
                                .absolute()
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .right(rems(SIDEBAR_FILTER_CLEAR_INSET / 16.0))
                                .w(rems(SIDEBAR_FILTER_CLEAR_SIZE / 16.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_font_filter(cx);
                                }))
                                .child(icons::icon(icons::CLOSE, 12.0, ICON_MUTED)),
                        )
                    }),
            )
    }

    /// The caret offset a point in the field maps to.
    ///
    /// The same arithmetic as the workspace's filter fields, at the same size the painter shapes
    /// the text at — `FONT_FILTER_TEXT_SIZE` through `ui_text_px`, not a second literal. The two
    /// must agree or the caret lands in the wrong gap between two glyphs, which is the whole reason
    /// the field is measured rather than approximated.
    fn font_filter_utf16_for_point(&self, point: Point<Pixels>, window: &Window) -> usize {
        let Some(bounds) = self.font_filter_bounds.borrow().as_ref().cloned() else {
            return self.font_filter.caret_utf16();
        };
        let x = (f32::from(point.x) - f32::from(bounds.origin.x)).max(0.0);
        let ui_font = font(self.settings.ui_font_family.clone());
        let font_id = window.text_system().resolve_font(&ui_font);
        let font_size = ui_text_px(&self.settings, FONT_FILTER_TEXT_SIZE);
        let mut width = 0.0_f32;
        let mut utf16 = 0usize;
        for ch in self.font_filter.query.chars() {
            let advance = window
                .text_system()
                .advance(font_id, font_size, ch)
                .map(|advance| f32::from(advance.width))
                .unwrap_or(f32::from(font_size) * 0.5);
            if x < width + advance * 0.5 {
                return utf16;
            }
            width += advance;
            utf16 = utf16.saturating_add(ch.len_utf16());
        }
        utf16
    }

    /// A press in the field: put the caret where the pointer is, and start a drag selection.
    ///
    /// Click count means what it means everywhere else in this application — two selects a word,
    /// three selects the whole field, a plain press starts a drag from that offset, and Shift
    /// extends the existing selection instead of replacing it.
    fn begin_font_filter_pointer(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let caret = self.font_filter_utf16_for_point(event.position, window);
        // Only a plain press starts a drag; the word and select-all gestures are complete here.
        self.font_filter_drag_anchor = None;
        if event.click_count >= 3 {
            self.font_filter.select_all();
        } else if event.click_count == 2 {
            let word = self.font_filter.word_utf16(caret);
            self.font_filter.set_selection(word.start, word.end);
        } else {
            let anchor = if event.modifiers.shift {
                let range = self
                    .font_filter
                    .normalized_range(&self.font_filter.selection_utf16)
                    .unwrap_or(caret..caret);
                if self.font_filter.selection_reversed {
                    range.end
                } else {
                    range.start
                }
            } else {
                caret
            };
            self.font_filter.set_selection(anchor, caret);
            self.font_filter_drag_anchor = Some(anchor);
        }
        self.font_filter.focused = true;
        window.focus(&self.font_filter_focus, cx);
        self.restart_font_filter_blink(cx);
    }

    /// Extend the field's selection while the left button is held.
    ///
    /// Driven from the window's own `on_mouse_move` rather than the field's: a drag that leaves the
    /// field — which is a 30 px strip — has to keep selecting, and a handler on the field would stop
    /// receiving moves the moment the pointer crossed its border.
    fn update_font_filter_drag(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(anchor) = self.font_filter_drag_anchor else {
            return;
        };
        let caret = self.font_filter_utf16_for_point(event.position, window);
        if caret != self.font_filter.caret_utf16() {
            self.font_filter.set_selection(anchor, caret);
            self.restart_font_filter_blink(cx);
        }
    }

    fn end_font_filter_drag(&mut self, cx: &mut Context<Self>) {
        if self.font_filter_drag_anchor.take().is_some() {
            cx.notify();
        }
    }

    /// The cross on the right of the field: empty it, keep the keyboard.
    fn clear_font_filter(&mut self, cx: &mut Context<Self>) {
        if self.font_filter.clear() {
            self.restart_font_filter_blink(cx);
        }
    }

    /// The picker's filter, edited as a real text field.
    ///
    /// Everything a single-line field owes the reader: the platform chords, the arrows with and
    /// without Shift, Home/End, Backspace/Delete, Enter to take the first match, Escape to clear and
    /// then close. The old handler matched only `escape`, `backspace` and `enter` and then **returned
    /// early on any modifier**, which is exactly why Cmd+A/C/V/X did nothing (iteration 80, item 1).
    fn handle_font_filter_key(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let extend = keystroke.modifiers.shift;
        if keystroke.modifiers.platform || keystroke.modifiers.control {
            match keystroke.key.as_str() {
                "a" => {
                    self.font_filter.select_all();
                    self.restart_font_filter_blink(cx);
                }
                "c" => {
                    if let Some(text) = self.font_filter.selected_text() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                }
                "x" => {
                    if let Some(text) = self.font_filter.selected_text() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                        self.font_filter.replace_text(None, "", None);
                        self.restart_font_filter_blink(cx);
                    }
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.font_filter.replace_text(None, &text, None);
                        self.restart_font_filter_blink(cx);
                    }
                }
                _ => {}
            }
            return;
        }
        if keystroke.modifiers.alt {
            return;
        }
        match keystroke.key.as_str() {
            "escape" => {
                if self.font_filter.query.is_empty() {
                    self.close_font_picker();
                } else if self.font_filter.clear() {
                    self.restart_font_filter_blink(cx);
                } else {
                    cx.notify();
                }
                return;
            }
            "enter" => {
                let query = self.font_filter.folded();
                if !query.is_empty()
                    && let Some(target) = self.font_picker
                    && let Some(family) = self
                        .available_fonts
                        .iter()
                        .find(|family| family.to_lowercase().contains(&query))
                        .cloned()
                {
                    self.set_font_family(target, family, cx);
                }
                return;
            }
            "backspace" => {
                if self.font_filter.delete_text(true) {
                    self.restart_font_filter_blink(cx);
                }
                return;
            }
            "delete" => {
                if self.font_filter.delete_text(false) {
                    self.restart_font_filter_blink(cx);
                }
                return;
            }
            "left" => {
                self.font_filter.move_caret(false, extend);
                self.restart_font_filter_blink(cx);
                return;
            }
            "right" => {
                self.font_filter.move_caret(true, extend);
                self.restart_font_filter_blink(cx);
                return;
            }
            "home" => {
                self.font_filter.move_caret_to_edge(false, extend);
                self.restart_font_filter_blink(cx);
                return;
            }
            "end" => {
                self.font_filter.move_caret_to_edge(true, extend);
                self.restart_font_filter_blink(cx);
                return;
            }
            // Not the field's to consume: a one-line field has no line above or below to move the
            // caret to. Enter is how the catalog is taken (`set_font_family` on the first match).
            "up" | "down" => return,
            _ => {}
        }
        if let Some(text) = keystroke.key_char.as_deref()
            && !text.is_empty()
            && !text.chars().any(char::is_control)
        {
            self.font_filter.replace_text(None, text, None);
            self.restart_font_filter_blink(cx);
        }
    }

    /// Put the caret back in the visible half of its blink and make sure a blink is running.
    ///
    /// Every edit and every caret move calls this, so the caret is solid while the reader is typing
    /// rather than disappearing mid-keystroke. One loop per Settings window, guarded by a flag: a
    /// second loop would toggle against the first and the caret would flicker at twice the rate.
    fn restart_font_filter_blink(&mut self, cx: &mut Context<Self>) {
        self.font_filter_caret_visible = true;
        cx.notify();
        if self.font_filter_blink_running {
            return;
        }
        self.font_filter_blink_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let keep_going = this
                    .update(cx, |settings, cx| {
                        if !settings.font_filter.focused || settings.font_picker.is_none() {
                            settings.font_filter_caret_visible = true;
                            settings.font_filter_blink_running = false;
                            cx.notify();
                            return false;
                        }
                        settings.font_filter_caret_visible = !settings.font_filter_caret_visible;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn render_standalone_font_picker(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(target) = self.font_picker else {
            return div().id("settings-window-font-picker-empty");
        };
        let selected = self.font_family_for_target(target).to_owned();
        // The filter narrows the catalog by substring, folded, exactly as the sidebar's name filter
        // does. The list is reset when the *query* changes (a new result set has a new first row) and
        // whenever its count disagrees — which is also what keeps a catalog that lands mid-typing from
        // leaving the list longer than the rows the closure can index.
        let query = self.font_filter.folded();
        let visible: Vec<String> = self
            .available_fonts
            .iter()
            .filter(|family| query.is_empty() || family.to_lowercase().contains(&query))
            .cloned()
            .collect();
        let query_changed = self.font_filter_list_query != query;
        self.font_filter_list_query = query.clone();
        if query_changed || self.font_picker_list.item_count() != visible.len() {
            self.font_picker_list.reset(visible.len());
        }
        let fonts = Arc::new(visible);
        let weak = cx.weak_entity();
        let row_text_size = ui_text_px(&self.settings, 12.0);
        let rows = list(
            self.font_picker_list.clone(),
            move |index, _window, _app| {
                let family = fonts[index].clone();
                let active = family == selected;
                let choice = family.clone();
                let row_weak = weak.clone();
                let highlights = font_filter_highlights(&query, &family);
                let mut row = div()
                    .id(SharedString::from(format!(
                        "settings-window-font-choice-{index}"
                    )))
                    .h(rems(36.0 / 16.0))
                    .mx_1()
                    .px_3()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(move |_, _, app| {
                        let _ = row_weak.update(app, |this, cx| {
                            this.set_font_family(target, choice.clone(), cx);
                        });
                    })
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_size(row_text_size)
                            .text_color(TEXT_MUTED)
                            .child(if active { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            // Catalog rows deliberately inherit the already loaded UI family.
                            // Only the selected setting control previews the candidate font.
                            .text_size(row_text_size)
                            .text_color(TEXT_CHROME)
                            .child(StyledText::new(family).with_highlights(highlights)),
                    );
                if active {
                    row = row.bg(BG_SELECTED);
                }
                row.into_any_element()
            },
        )
        .h(rems(440.0 / 16.0))
        .w_full();

        div()
            .id("settings-window-font-picker")
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .bg(gpui::rgba(0x00000066))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(430.0 / 16.0))
                    .max_h(rems(540.0 / 16.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(48.0 / 16.0))
                            .flex_none()
                            .px_4()
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 13.0))
                                    .text_color(TEXT)
                                    .child(target.title()),
                            )
                            .child(
                                div()
                                    .id("settings-window-font-picker-close")
                                    .size(rems(28.0 / 16.0))
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close_font_picker();
                                        cx.notify();
                                    }))
                                    .child(icons::icon(icons::CLOSE, 14.0, ICON_MUTED)),
                            ),
                    )
                    .child(self.render_font_filter_field(window, cx))
                    .child(rows)
                    .when(self.font_catalog_loading, |panel| {
                        panel.child(
                            div()
                                .h(rems(32.0 / 16.0))
                                .flex_none()
                                .px_3()
                                .border_t_1()
                                .border_color(BORDER)
                                .flex()
                                .items_center()
                                .text_size(ui_text_px(&self.settings, 11.0))
                                .text_color(TEXT_MUTED)
                                .child(tr("Loading installed fonts in the background…")),
                        )
                    }),
            )
    }

    fn control_button(
        settings: &AppSettings,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        Self::button_shape(settings, id, label, false, listener)
    }

    /// The one decision a block is asking for, drawn as an accent fill with the ground's own text
    /// colour on it (iteration 81, item 8).
    ///
    /// A previewed theme is a question — "keep this or not" — and the two answers used to be two
    /// identical grey buttons, so the row read as two peers of the maintenance controls beside it.
    /// The inverted fill is the shape every other surface in this app already uses for "this is the
    /// one": the selected tab, the enabled option toggles, the active row. It is the *accent* rather
    /// than a second grey so that the answer is findable without reading, and `BG_ROOT` as the text
    /// colour is what makes it readable on that fill in both appearances (the accent is a mid-tone in
    /// every bundled palette, so neither `TEXT` nor `TEXT_MUTED` clears it).
    fn primary_control_button(
        settings: &AppSettings,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        Self::button_shape(settings, id, label, true, listener)
    }

    fn button_shape(
        settings: &AppSettings,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        primary: bool,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        let id: SharedString = id.into();
        let label: SharedString = label.into();
        let (fill, text, border) = if primary {
            (ACCENT, BG_ROOT, ACCENT)
        } else {
            (BG_SELECTED, TEXT, BORDER)
        };
        div()
            .id(id)
            .h(rems(34.0 / 16.0))
            .px_3()
            .rounded_md()
            .bg(fill)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            // A primary button keeps its fill on hover and lifts instead: swapping it for the grey
            // hover wash would make the one control the eye is meant to find disappear under the
            // pointer that found it.
            .when(primary, |button| button.hover(|style| style.opacity(0.88)))
            .when(!primary, |button| button.hover(|style| style.bg(BG_HOVER)))
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(settings, 11.5))
            .text_color(text)
            .on_click(listener)
            .child(label)
    }

    fn setting_row(
        settings: &AppSettings,
        label: impl Into<gpui::SharedString>,
        description: impl Into<gpui::SharedString>,
    ) -> gpui::Div {
        let label = label.into();
        let description = description.into();
        div()
            .min_h(rems(74.0 / 16.0))
            .py_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_5()
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 12.5))
                            .text_color(TEXT)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 10.5))
                            .line_height(rems(1.0))
                            .text_color(TEXT_MUTED)
                            .child(description),
                    ),
            )
    }

    /// Measure the target vault's repository for the size row, once, off the UI thread.
    ///
    /// Not routed through the workspace's Git worker: that worker exists to serialise the commands
    /// that *write* — a `git mv`, a commit, a stage — and this is a read-only `ls-files` plus a walk
    /// of `.git`, which takes no index lock (`--no-optional-locks`) and cannot interleave badly with
    /// a write. What it must not do is run on the UI thread, which is where a `ls-files` over a
    /// vault of ten thousand notes would be felt.
    fn request_repo_size(&mut self, cx: &mut Context<Self>) {
        if self.repo_size.is_some() || self.repo_size_in_flight {
            return;
        }
        let Some(root) = self.target_repo_root(cx) else {
            return;
        };
        self.repo_size_in_flight = true;
        cx.spawn(async move |this, cx| {
            let task = cx
                .background_executor()
                .spawn(async move { crate::git::repo_disk_report(&root) });
            let report = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.repo_size_in_flight = false;
                // A walk that failed shows no row: a number the app could not compute is better
                // absent than guessed, and the reader has no action to take on the error.
                settings.repo_size = report.ok();
                cx.notify();
            });
        })
        .detach();
    }

    /// The target vault's root, but only when it actually has a repository.
    ///
    /// Without one there is no `.git` to measure and no history to reclaim, so the row would be a
    /// number about nothing.
    fn target_repo_root(&self, cx: &App) -> Option<std::path::PathBuf> {
        let target = self.target_workspace.downcast::<WorkspaceWindow>()?;
        let workspace = target.read(cx).ok()?;
        matches!(workspace.git.repo_state, GitRepoState::Ready)
            .then(|| workspace.vault.root.native.clone())
    }

    /// Ask Git when the vault was last committed, off the UI thread (iteration 91, item 3).
    ///
    /// Same route and same reasoning as [`Self::request_repo_size`]: a read-only `git log -1` with
    /// `--no-optional-locks`, spawned on the background executor because a process spawn on the UI
    /// thread is felt even when the process is fast.
    ///
    /// Asked once per section visit rather than once per window: the reader can turn the timer on,
    /// commit, and look again, and a number frozen at the first answer would then be wrong. The
    /// interval's own control clears [`Self::last_commit`] when it is clicked, which is the one
    /// moment the reader is looking straight at this row.
    fn request_last_commit(&mut self, cx: &mut Context<Self>) {
        if self.last_commit.is_some() || self.last_commit_in_flight {
            return;
        }
        let Some(root) = self.target_repo_root(cx) else {
            return;
        };
        self.last_commit_in_flight = true;
        cx.spawn(async move |this, cx| {
            let task = cx
                .background_executor()
                .spawn(async move { crate::git::head_commit(&root) });
            let answer = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.last_commit_in_flight = false;
                // A read that failed leaves the clause out: the row then says what it always said,
                // which is better than stating a date the app could not read.
                settings.last_commit = answer.ok().map(|at| match at {
                    Some(at) => LastCommit::At(at),
                    None => LastCommit::NoneYet,
                });
                cx.notify();
            });
        })
        .detach();
    }

    /// The target vault's Git state, read on demand.
    ///
    /// Read rather than cached, unlike [`Self::target_shell`]: the repository state is a fact about
    /// the folder that changes only when this window (or the workspace) initializes one, so a cached
    /// copy would be a copy that can go stale for exactly the one gesture this row exists for.
    fn read_target_git_state(&self, cx: &App) -> Option<GitRepoState> {
        let target = self.target_workspace.downcast::<WorkspaceWindow>()?;
        target
            .read(cx)
            .ok()
            .map(|workspace| workspace.git.repo_state.clone())
    }

    /// This vault's Git overrides, as the target workspace holds them (iteration 112, item 9).
    fn read_target_vault_git(&self, cx: &App) -> Option<(Option<u32>, Option<bool>)> {
        let target = self.target_workspace.downcast::<WorkspaceWindow>()?;
        target.read(cx).ok().map(|workspace| {
            (
                workspace.vault_metadata.git.auto_commit_interval_minutes,
                workspace.vault_metadata.git.auto_commit_media,
            )
        })
    }

    /// Write one of this vault's Git overrides through the workspace that owns them.
    fn write_target_vault_git(
        &mut self,
        interval: Option<Option<u32>>,
        media: Option<Option<bool>>,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        let _ = target.update(cx, move |workspace, _window, cx| {
            if let Some(minutes) = interval {
                workspace.set_vault_git_auto_commit_interval(minutes, cx);
            }
            if let Some(media) = media {
                workspace.set_vault_git_auto_commit_media(media, cx);
            }
            cx.notify();
        });
    }

    /// Ask the target workspace to initialize this vault's repository (iteration 93, item 4).
    ///
    /// The **workspace** does the work, not this window: it owns the repository state, the notice and
    /// the "a new repository starts committing hourly" rule, and a second implementation here would
    /// be a second answer to all three. The row then re-reads the workspace a few times — a
    /// Settings window is a separate entity and would otherwise keep painting the state it saw
    /// before the click until the reader happened to move the pointer.
    fn request_git_init(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        if target
            .update(cx, |workspace, _window, cx| {
                workspace.initialize_git_repo(cx)
            })
            .is_err()
        {
            return;
        }
        self.git_init_pending = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            // `git init` answers in tens of milliseconds; five tries cover a loaded disk without
            // turning the row into a permanent poll.
            for _ in 0..SETTINGS_GIT_INIT_POLLS {
                cx.background_executor()
                    .timer(Duration::from_millis(SETTINGS_GIT_INIT_POLL_MS))
                    .await;
                let answered = this.update(cx, |settings, cx| {
                    settings.git_init_pending = false;
                    cx.notify();
                    !matches!(
                        settings.read_target_git_state(cx),
                        Some(GitRepoState::Probing)
                    )
                });
                if answered.unwrap_or(true) {
                    break;
                }
            }
        })
        .detach();
    }

    /// The Git row of the Files-and-links card: the one place a vault can be given a repository
    /// when the workspace itself does not ask (iteration 93, item 4).
    ///
    /// It exists because the managed Temporary-files workspace must not prompt — its paths are
    /// managed mirrors of files that live elsewhere — and because a reader who dismissed the
    /// workspace's own callout needs somewhere to come back to. When Git is not installed at all the
    /// row states what to install and offers the download, which is the same guidance the workspace
    /// callout gives.
    fn git_repository_row(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let state = self.read_target_git_state(cx)?;
        let lfs_ready = crate::git::git_lfs_available();
        let note = match &state {
            GitRepoState::Ready if lfs_ready => {
                tr("Version history is on for this vault.").to_owned()
            }
            // The platform-specific install step is part of the note, not only of the button's
            // tooltip: a reader who runs the command in a terminal should not have to guess the
            // package manager (iteration 104, item 4).
            GitRepoState::Ready => format!(
                "{} {}",
                tr(
                    "Version history is on. Git LFS is not installed, so media is not stored in history."
                ),
                crate::git::git_lfs_missing_guidance()
            ),
            GitRepoState::NotRepository if lfs_ready => tr(
                "This vault has no repository yet. A repository keeps every saved version of every \
                 note, and one can be created here at any time.",
            )
            .to_owned(),
            GitRepoState::NotRepository => format!(
                "{} {}",
                tr(
                    "This vault has no repository yet. A repository created now keeps notes but not \
                     media — every file that is not a note or the vault file.",
                ),
                crate::git::git_lfs_missing_guidance()
            ),
            GitRepoState::Missing => crate::git::git_missing_guidance().to_owned(),
            GitRepoState::Probing => tr("Checking the repository…").to_owned(),
            GitRepoState::InheritedRepository { top_level } => tr_args(
                "This vault is inside another Git repository ({path}). Creating one here is \
                 disabled for safety.",
                &[("path", &top_level.display().to_string())],
            ),
            GitRepoState::Unavailable(message) | GitRepoState::Error(message) => {
                tr_args("Git unavailable: {message}", &[("message", message)])
            }
        };
        let mut row = Self::setting_row(&self.settings, tr("Version history (Git)"), note);
        if self.git_init_pending {
            return Some(
                row.child(
                    div()
                        .text_size(ui_text_px(&self.settings, 11.0))
                        .text_color(TEXT_MUTED)
                        .child(tr("Initializing…")),
                ),
            );
        }
        row = match state {
            GitRepoState::NotRepository if lfs_ready => row.child(Self::control_button(
                &self.settings,
                "settings-window-git-init",
                tr("Initialize"),
                cx.listener(|this, _, _, cx| this.request_git_init(cx)),
            )),
            // Git without Git LFS is a choice, not a single button (iteration 104, item 4): install
            // LFS and keep media, or initialize now and keep notes only. Both are offered here
            // because a reader who only has a terminal should not have to come back after installing.
            GitRepoState::NotRepository => row.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Self::control_button(
                        &self.settings,
                        "settings-window-git-lfs-install",
                        tr("Get Git LFS"),
                        cx.listener(|_, _, _, cx| {
                            cx.open_url(crate::git::git_lfs_download_url());
                        }),
                    ))
                    .child(Self::control_button(
                        &self.settings,
                        "settings-window-git-init-without-lfs",
                        tr("Initialize without Git LFS"),
                        cx.listener(|this, _, _, cx| this.request_git_init(cx)),
                    )),
            ),
            GitRepoState::Missing => row.child(Self::control_button(
                &self.settings,
                "settings-window-git-install",
                tr("Download Git"),
                cx.listener(|_, _, _, cx| cx.open_url(crate::git::git_download_url())),
            )),
            // A live repository without LFS still needs the install path: media will be refused
            // until it exists, and this row is where the reader looks for that answer.
            _ if !lfs_ready => row.child(Self::control_button(
                &self.settings,
                "settings-window-git-lfs-install",
                tr("Get Git LFS"),
                cx.listener(|_, _, _, cx| {
                    cx.open_url(crate::git::git_lfs_download_url());
                }),
            )),
            _ => row,
        };
        Some(row)
    }

    /// The clause the automatic-commit row adds when the timer is on (iteration 91, item 3).
    ///
    /// `None` when the timer is off — the reader asked for this fact *where the timed commit is
    /// enabled*, and a sentence about a timer that is off is noise — and when Git has not answered
    /// yet, because "unknown" and "never" are different facts.
    fn last_commit_clause(&self) -> Option<String> {
        if self.settings.git_auto_commit_interval_minutes == 0 {
            return None;
        }
        match self.last_commit.as_ref()? {
            LastCommit::At(at) => Some(tr_args(
                "Last commit: {date}.",
                &[("date", &git_history_date_label(at))],
            )),
            LastCommit::NoneYet => Some(tr("No commits yet.").to_owned()),
        }
    }

    /// The measured size of the repository, with the re-init advice when it is worth giving.
    ///
    /// Never a button. Re-initialising throws away the history the vault was paying to keep, and a
    /// control that does it from a settings row is one mis-click away from the only irreversible
    /// thing this app could offer. The row states the numbers and the recommendation; the reader
    /// acts on it with their own tools.
    fn repository_size_row(&self) -> Option<gpui::Div> {
        let report = self.repo_size?;
        let warning = report.suggests_reinit();
        Some(
            div()
                .min_h(rems(74.0 / 16.0))
                .py_3()
                .flex()
                .flex_col()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .text_size(ui_text_px(&self.settings, 12.5))
                        .text_color(if warning { WARNING } else { TEXT })
                        .child(tr("Repository size")),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.settings, 10.5))
                        // Wrapped and a little looser than the one-line rows above: the advice is a
                        // whole sentence, and a sentence at the row's own line height is a wall.
                        .line_height(rems(1.25))
                        .text_color(if warning { WARNING } else { TEXT_MUTED })
                        .child(repository_size_note(report)),
                ),
        )
    }

    fn nav_item(
        &self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.section == section;
        let (from, to, icon_path) = settings_section_icon(section);
        let mut row = div()
            .id(SharedString::from(format!(
                "standalone-settings-nav-{section:?}"
            )))
            .h(rems(34.0 / 16.0))
            .px_2()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .gap_2()
            .text_size(ui_text_px(&self.settings, 12.0))
            .text_color(if active { TEXT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.remember_section(section, cx);
            }));
        if active {
            row = row.bg(BG_SELECTED);
        }
        row.child(
            div()
                .size(rems(24.0 / 16.0))
                .flex_none()
                .rounded(rems(6.5 / 16.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::linear_gradient(
                    135.0,
                    gpui::linear_color_stop(gpui::rgba(from), 0.0),
                    gpui::linear_color_stop(gpui::rgba(to), 1.0),
                )
                .color_space(gpui::ColorSpace::Oklab))
                .child(icons::icon(icon_path, 12.5, gpui::rgba(0xffff_ffff))),
        )
        .child(section.title())
    }

    fn font_control(&self, target: FontSettingTarget, cx: &mut Context<Self>) -> gpui::Div {
        let family = self.font_family_for_target(target).to_owned();
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-prev-{target:?}")),
                "‹",
                cx.listener(move |this, _, _, cx| this.cycle_font(target, false, cx)),
            ))
            .child(
                div()
                    .id(SharedString::from(format!("settings-font-open-{target:?}")))
                    .h(rems(34.0 / 16.0))
                    .w(rems(180.0 / 16.0))
                    .min_w(rems(0.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_SELECTED)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .font_family(family.clone())
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_CHROME)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.font_picker = Some(target);
                        // Every opening starts from the whole catalog with the field ready to type.
                        this.font_filter.clear();
                        this.font_filter_list_query.clear();
                        this.font_filter.focused = true;
                        window.focus(&this.font_filter_focus, cx);
                        this.restart_font_filter_blink(cx);
                    }))
                    .child(family),
            )
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-next-{target:?}")),
                "›",
                cx.listener(move |this, _, _, cx| this.cycle_font(target, true, cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-reset-{target:?}")),
                "↺",
                cx.listener(move |this, _, _, cx| this.reset_font_family(target, cx)),
            ))
    }

    fn font_size_control(
        &self,
        target: FontSettingTarget,
        value: String,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-down-{target:?}")),
                "−",
                cx.listener(move |this, _, _, cx| this.adjust_font(target, -1.0, cx)),
            ))
            .child(
                div()
                    .w(rems(48.0 / 16.0))
                    .text_center()
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child(value),
            )
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-up-{target:?}")),
                "+",
                cx.listener(move |this, _, _, cx| this.adjust_font(target, 1.0, cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-reset-{target:?}")),
                "↺",
                cx.listener(move |this, _, _, cx| this.reset_font_size(target, cx)),
            ))
    }

    /// The code-block font size as an offset from the editor size: − / value / + / reset.
    ///
    /// An offset rather than a size of its own, because the code font's relationship to the prose
    /// around it is the thing the reader is choosing (iteration 112, item 14).
    fn code_font_offset_control(&self, cx: &mut Context<Self>) -> gpui::Div {
        let offset = self.settings.code_font_size_offset;
        let value = if offset == 0.0 {
            tr("Same as editor").to_owned()
        } else {
            format!("{offset:+.0} pt")
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(Self::control_button(
                &self.settings,
                "settings-code-font-down",
                "−",
                cx.listener(|this, _, _, cx| this.adjust_code_font_offset(-1.0, cx)),
            ))
            .child(
                div()
                    .w(rems(96.0 / 16.0))
                    .text_center()
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child(value),
            )
            .child(Self::control_button(
                &self.settings,
                "settings-code-font-up",
                "+",
                cx.listener(|this, _, _, cx| this.adjust_code_font_offset(1.0, cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                "settings-code-font-reset",
                "↺",
                cx.listener(|this, _, _, cx| this.reset_code_font_offset(cx)),
            ))
    }

    /// The interface language, as a row of mutually exclusive buttons.
    ///
    /// One button per language the build can draw, each named **in its own language**: a reader who
    /// has landed in a language they cannot read has to be able to recognise their own in the list, so
    /// these names are the one thing in the interface that is never translated
    /// ([`Language::native_name`]).
    ///
    /// Called only when [`crate::i18n::available`] holds more than one entry — see the call site.
    fn render_language_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        Self::setting_row(
            &self.settings,
            tr("Language"),
            tr("The interface language. English is the source language, and the fallback for every message a translation does not hold yet."),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .children(
                    crate::i18n::available()
                        .into_iter()
                        .map(|language| self.language_button(language, cx)),
                ),
        )
    }

    fn language_button(
        &self,
        language: Language,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.settings.language == language;
        let mut button = div()
            .id(SharedString::from(format!(
                "settings-language-{}",
                language.code()
            )))
            .h(rems(32.0 / 16.0))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(if active { ACCENT } else { BORDER })
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .text_size(ui_text_px(&self.settings, 10.5))
            .text_color(if active { ACCENT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| this.choose_language(language, cx)));
        if active {
            button = button.bg(BG_SELECTED);
        }
        button.child(language.native_name())
    }

    /// Switch the interface language.
    ///
    /// The layer is told first, because it is process-wide and the next frame of *every* window reads
    /// it. The settings file is told second, and it is told what the layer actually resolved to rather
    /// than what was clicked: `set_language` demotes a language with no catalog, and this one line is
    /// what keeps the file, the selected button and the text on screen from disagreeing afterwards.
    /// Recording the click instead would persist a language this build cannot draw, and the next
    /// launch would have to demote it again — a disagreement that only shows up after a restart.
    fn choose_language(&mut self, language: Language, cx: &mut Context<Self>) {
        crate::i18n::set_language(language);
        self.settings.language = crate::i18n::language();
        // The native menu and Dock menu are built once from translated labels, so the language
        // switch has to rebuild them or macOS keeps showing the previous language until restart.
        crate::platform::app_menu::install(cx);
        crate::bootstrap::install_dock_menu(&self.settings, cx);
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn theme_mode_button(
        &self,
        mode: ThemeModePreference,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.settings.theme.mode == mode;
        let mut button = div()
            .id(SharedString::from(format!("settings-theme-mode-{mode:?}")))
            .h(rems(32.0 / 16.0))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(if active { ACCENT } else { BORDER })
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .text_size(ui_text_px(&self.settings, 10.5))
            .text_color(if active { ACCENT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| this.preview_theme_mode(mode, cx)));
        if active {
            button = button.bg(BG_SELECTED);
        }
        button.child(label)
    }

    fn theme_variant_card(
        &self,
        meta: theme::ThemeMeta,
        active_name: &str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = match meta.appearance {
            theme::ThemeAppearance::Light => self.settings.theme.light == meta.name,
            theme::ThemeAppearance::Dark => self.settings.theme.dark == meta.name,
        };
        let active = active_name == meta.name;
        let name = meta.name.clone();
        let appearance = meta.appearance;
        let colors = meta.colors;
        let source_label = match &meta.source {
            theme::ThemeSource::User(path) => {
                path.file_name().and_then(|name| name.to_str()).map_or_else(
                    || tr("Local").to_owned(),
                    |name| tr_args("Local · {name}", &[("name", name)]),
                )
            }
            theme::ThemeSource::BuiltIn | theme::ThemeSource::Fallback => tr("Built-in").to_owned(),
        };
        let detail = match meta.author.as_deref() {
            Some(author) => format!("{} · {author} · {source_label}", meta.family),
            None => format!("{} · {source_label}", meta.family),
        };
        let dots = [
            colors.accent,
            colors.success,
            colors.warning,
            colors.error,
            colors.info,
            colors.link,
            colors.markdown_heading,
            colors.markdown_strong,
            colors.markdown_emphasis,
            colors.markdown_code,
            colors.syntax_keyword,
            colors.syntax_number,
        ];
        div()
            .id(SharedString::from(format!("settings-theme-{}", meta.name)))
            .w(rems(148.0 / 16.0))
            .flex_none()
            .p_1()
            .rounded_lg()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .flex_col()
            .gap_1()
            .tooltip(move |_, app| {
                app.new(|_| ControlTooltip {
                    text: SharedString::from(detail.clone()),
                })
                .into()
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.preview_theme_variant(appearance, name.clone(), cx)
            }))
            .child(
                div()
                    .w_full()
                    .h(rems(82.0 / 16.0))
                    .rounded_md()
                    .border_1()
                    // The selected variant wears the accent ring, like the reference theme rail;
                    // the applied one is named in the accent colour underneath.
                    .border_color(if selected { ACCENT } else { BORDER })
                    .bg(colors.background)
                    .px_2()
                    .py_2()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 21.0))
                                    .text_color(colors.text)
                                    .child("Aa"),
                            )
                            .child(
                                div()
                                    .mt_1()
                                    .px_2()
                                    .py_1()
                                    .rounded(rems(5.0 / 16.0))
                                    .border_1()
                                    .border_color(colors.border)
                                    .bg(colors.tab_inactive_background)
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(8.5))
                                            .text_color(colors.text_muted)
                                            .child("› —"),
                                    )
                                    .child(div().w(px(1.5)).h(px(10.0)).bg(colors.accent)),
                            ),
                    )
                    .child(
                        div().flex().items_center().gap(px(4.0)).children(
                            dots.into_iter()
                                .map(|color| div().size(px(5.0)).rounded_full().bg(color)),
                        ),
                    ),
            )
            .child(
                div()
                    .px_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(if active { ACCENT } else { TEXT_CHROME })
                    .child(meta.name),
            )
    }

    fn theme_controls(&self, cx: &mut Context<Self>) -> gpui::Div {
        let themes = theme::available_themes(cx);
        let active_name = theme::active_name_for_selection(cx, &self.settings.theme);
        let diagnostics = theme::diagnostics(cx);
        let theme_dir = theme::loader::theme_dir()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "application config directory unavailable".into());

        // Iteration 128, item 8: one horizontal rail per appearance, like the Nexus/Rex theme
        // pickers. `overflow_x_scroll` lets GPUI turn the vertical wheel delta into horizontal
        // travel, so a plain mouse wheel scrolls the rail without a horizontal gesture. The
        // rail's own wheel handler stops propagation after its scroll listener runs, otherwise
        // the outer `settings-window-content-scroll` also consumes the same wheel event and
        // scrolls the whole settings page vertically while the reader is browsing themes.
        let mut light_list = div()
            .id("settings-theme-light-rail")
            .w_full()
            .overflow_x_scroll()
            .track_scroll(&self.theme_light_scroll)
            .on_scroll_wheel(|_: &gpui::ScrollWheelEvent, _, cx| cx.stop_propagation())
            .flex()
            .flex_row()
            .items_start()
            .gap_3()
            .pb_2();
        let mut dark_list = div()
            .id("settings-theme-dark-rail")
            .w_full()
            .overflow_x_scroll()
            .track_scroll(&self.theme_dark_scroll)
            .on_scroll_wheel(|_: &gpui::ScrollWheelEvent, _, cx| cx.stop_propagation())
            .flex()
            .flex_row()
            .items_start()
            .gap_3()
            .pb_2();
        for meta in themes {
            let appearance = meta.appearance;
            let card = self.theme_variant_card(meta, &active_name, cx);
            match appearance {
                theme::ThemeAppearance::Light => light_list = light_list.child(card),
                theme::ThemeAppearance::Dark => dark_list = dark_list.child(card),
            }
        }

        // Iteration 79, item 8: the decision controls live in one block at the top, not at the
        // bottom of a long list. A reader who scrolls past twenty theme cards to find "Apply" has
        // already been told that the choice applied itself, and a preview with no visible way to
        // accept it reads as a bug. Apply and Cancel come first, on the left, because they are the
        // only two controls that answer "what happens to what I just picked"; Reset defaults stays
        // in the same row, on the right, with the two maintenance buttons it belongs with.
        let pending = self.theme_preview_original.is_some();
        let mut decision_row = div().w_full().flex().items_center().gap_2();
        if pending {
            decision_row = decision_row
                .child(Self::primary_control_button(
                    &self.settings,
                    "settings-theme-apply",
                    tr("Apply"),
                    cx.listener(|this, _, _, cx| this.commit_theme_preview(cx)),
                ))
                .child(Self::control_button(
                    &self.settings,
                    "settings-theme-cancel",
                    tr("Cancel"),
                    cx.listener(|this, _, _, cx| this.cancel_theme_preview(cx)),
                ));
        }
        decision_row = decision_row
            .child(div().flex_1())
            .child(Self::control_button(
                &self.settings,
                "settings-theme-install",
                if self.theme_operation_in_flight {
                    tr("Working…")
                } else {
                    tr("Install JSON…")
                },
                cx.listener(|this, _, _, cx| this.install_local_theme(cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                "settings-theme-reload",
                tr("Reload themes"),
                cx.listener(|this, _, _, cx| this.reload_themes(cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                "settings-theme-reset",
                tr("Reset defaults"),
                cx.listener(|this, _, _, cx| this.preview_default_theme(cx)),
            ));

        let decision_block = div()
            .w_full()
            .rounded_lg()
            .border_1()
            // The block wears the accent while a preview is pending, which is the one piece of state
            // the reader has to be able to see without reading a sentence.
            .border_color(if pending { ACCENT } else { BORDER })
            .px_3()
            .py_2()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 12.5))
                                    .text_color(TEXT)
                                    .child(tr("Color scheme")),
                            )
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 10.5))
                                    .text_color(if pending { ACCENT } else { TEXT_MUTED })
                                    .child(if pending {
                                        crate::i18n::tr_args(
                                            "Previewing {name} — not applied yet",
                                            &[("name", active_name.as_str())],
                                        )
                                    } else {
                                        crate::i18n::tr_args(
                                            "Active now: {name}",
                                            &[("name", active_name.as_str())],
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(self.theme_mode_button(
                                ThemeModePreference::System,
                                "System",
                                cx,
                            ))
                            .child(self.theme_mode_button(
                                ThemeModePreference::Light,
                                tr("Light"),
                                cx,
                            ))
                            .child(self.theme_mode_button(
                                ThemeModePreference::Dark,
                                tr("Dark"),
                                cx,
                            )),
                    ),
            )
            .child(decision_row);

        let mut content = div()
            .w_full()
            .py_3()
            .flex()
            .flex_col()
            .gap_3()
            .child(decision_block)
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("Light theme")),
            )
            .child(light_list)
            .child(
                div()
                    .pt_1()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("Dark theme")),
            )
            .child(dark_list)
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 9.5))
                    .text_color(TEXT_MUTED)
                    // A path is not language, so only the label in front of it is a message.
                    .child(tr_args(
                        "Local themes: {directory}",
                        &[("directory", &theme_dir.to_string())],
                    )),
            );
        if let Some(status) = &self.theme_status {
            content = content.child(
                div()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_CHROME)
                    .child(status.clone()),
            );
        }
        if !diagnostics.is_empty() {
            let first = diagnostics.first().cloned().unwrap_or_default();
            content = content.child(
                div()
                    .rounded_md()
                    .border_1()
                    .border_color(WARNING)
                    .px_3()
                    .py_2()
                    .text_size(ui_text_px(&self.settings, 9.5))
                    .text_color(WARNING)
                    .child(tr_args(
                        "{count} theme diagnostic(s). First: {first}",
                        &[("count", &diagnostics.len().to_string()), ("first", &first)],
                    )),
            );
        }
        content
    }

    fn section_content(&self, cx: &mut Context<Self>) -> gpui::Div {
        // The About section is its own card (iteration 104, item 2): the shared renderer already
        // builds one, and wrapping it in the section card would put a card inside a card.
        if self.section == SettingsSection::About {
            return div()
                .w_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(super::about::about_body(&self.settings));
        }
        let mut card = div()
            .w_full()
            .rounded_lg()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .px_5();
        match self.section {
            SettingsSection::General => {
                // Painted from the preference this window writes, not from `target_shell`: that
                // cache is refreshed asynchronously, so a row painted from it always shows the
                // previous click (iteration 79, item 7).
                let label = if self.shell_row_bool(
                    ShellKey::StatusReadouts,
                    self.target_shell.status_readouts_visible,
                    self.settings.show_status_bar,
                ) {
                    tr("On")
                } else {
                    tr("Off")
                };
                let loose_label = if self.settings.loose_search {
                    tr("On")
                } else {
                    tr("Off")
                };
                card = card
                    .child(
                        self.shell_setting_row(
                            ShellKey::StatusReadouts,
                            tr("Status readouts"),
                            tr("Show the save/indexing state and the document statistics inside the bottom status bar. The bar itself — including the sidebar toggles that live in it — has its own row under Interface."),
                            label,
                            "settings-window-status-bar",
                            cx.listener(|this, _, _, cx| {
                                this.settings.show_status_bar = !this.settings.show_status_bar;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Smart Match"),
                            tr("Allow typo correction and RU/EN keyboard-layout recovery. Turn off for strictly literal search."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-loose-search",
                            loose_label,
                            cx.listener(|this, _, _, cx| {
                                this.settings.loose_search = !this.settings.loose_search;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    );
            }
            SettingsSection::Appearance => {
                let zoom = format!("{}%", (self.settings.ui_zoom * 100.0).round() as u32);
                card = card
                    .child(self.theme_controls(cx))
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Interface zoom"),
                            tr("Scale shell and editor metrics together while preserving the current scroll anchor."),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-zoom-out",
                                    "−",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.ui_zoom =
                                            (this.settings.ui_zoom - UI_ZOOM_STEP).clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                ))
                                .child(
                                    div()
                                        .w(rems(58.0 / 16.0))
                                        .text_center()
                                        .text_size(ui_text_px(&self.settings, 11.0))
                                        .text_color(TEXT_MUTED)
                                        .child(zoom),
                                )
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-zoom-in",
                                    "+",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.ui_zoom =
                                            (this.settings.ui_zoom + UI_ZOOM_STEP).clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                )),
                        ),
                    );
            }
            SettingsSection::Interface => {
                let ui_size = format!("{:.0}", self.settings.ui_font_size);
                let tree_size = format!("{:.0}", self.settings.tree_font_size);
                // Same rule as the General section: the free rows paint the preference this window
                // is about to apply, the locked ones paint the profile's answer.
                let sidebar = if self.shell_row_bool(
                    ShellKey::SidebarVisible,
                    self.target_shell.sidebar_visible,
                    self.settings.sidebar_visible,
                ) {
                    tr("Shown")
                } else {
                    tr("Hidden")
                };
                let sidebar_width = format!("{:.0}px", self.settings.sidebar_width);
                let tabs = if self.shell_row_bool(
                    ShellKey::Tabs,
                    self.target_shell.tabs_visible,
                    self.settings.show_tabs,
                ) {
                    tr("Shown")
                } else {
                    tr("Hidden")
                };
                let two_line = if self.shell_row_bool(
                    ShellKey::FlatTwoLine,
                    self.target_shell.flat_two_line,
                    self.settings.flat_list_two_line,
                ) {
                    tr("On")
                } else {
                    tr("Off")
                };
                let remember_view = if self.settings.remember_sidebar_view_per_vault {
                    tr("On")
                } else {
                    tr("Off")
                };
                let vertical_tabs = if self.settings.vertical_tabs {
                    tr("On")
                } else {
                    tr("Off")
                };
                let tooltips = if self.target_shell.file_tooltips {
                    tr("On")
                } else {
                    tr("Off")
                };
                let floating_sidebars = if self.settings.floating_sidebars {
                    tr("On")
                } else {
                    tr("Off")
                };
                let name_filters = if self.shell_row_bool(
                    ShellKey::SidebarFilter,
                    self.target_shell.sidebar_filter_visible,
                    self.settings.name_filters_visible,
                ) {
                    tr("Shown")
                } else {
                    tr("Hidden")
                };
                let panel_actions = if self.shell_row_bool(
                    ShellKey::SidebarActions,
                    self.target_shell.sidebar_actions_visible,
                    self.settings.sidebar_actions_visible,
                ) {
                    tr("Shown")
                } else {
                    tr("Hidden")
                };
                let status_bar = if self.shell_row_bool(
                    ShellKey::StatusBar,
                    self.target_shell.status_bar_visible,
                    self.settings.status_bar_visible,
                ) {
                    tr("Shown")
                } else {
                    tr("Hidden")
                };
                // The language row is the one row in this section that may not be drawn at all: a
                // picker with a single option is not a choice. The question is asked of the layer,
                // which answers from the catalogs the binary embeds — with the Russian catalog
                // written, `available()` is two long and the row is here; a language added before
                // its catalog exists stays invisible until it can change a word.
                if crate::i18n::available().len() > 1 {
                    card = card
                        .child(self.render_language_row(cx))
                        .child(div().h(px(1.0)).bg(BORDER));
                }
                card = card
                    .child(self.render_shell_profile_row(cx))
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Interface font"),
                            tr("Use the arrows for quick changes, or click the font name to choose from the catalog."),
                        )
                        .child(self.font_control(FontSettingTarget::Interface, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Interface font size"),
                            tr("Toolbar, tab, status and settings chrome size."),
                        )
                        .child(self.font_size_control(
                            FontSettingTarget::Interface,
                            ui_size,
                            cx,
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("File tree font"),
                            tr("Use the arrows for quick changes, or click the font name to choose from the catalog."),
                        )
                        .child(self.font_control(FontSettingTarget::Tree, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("File tree font size"),
                            tr("Adjust file/folder row text without changing editor text."),
                        )
                        .child(self.font_size_control(
                            FontSettingTarget::Tree,
                            tree_size,
                            cx,
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::SidebarVisible,
                            tr("Sidebar"),
                            tr("Show or hide the vault navigation pane."),
                            sidebar,
                            "settings-window-sidebar-visible",
                            cx.listener(|this, _, _, cx| {
                                this.settings.sidebar_visible = !this.settings.sidebar_visible;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Floating sidebars"),
                            tr("When a side panel is hidden, reaching that window edge slides it in as an inset, rounded overlay — the editor keeps the whole width. A panel that is shown stays docked where it is, and each overlay shows the mode its panel was last in. Off is the ordinary shell, with hidden panels staying hidden."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-floating-sidebars",
                            floating_sidebars,
                            cx.listener(|this, _, _, cx| {
                                this.settings.floating_sidebars = !this.settings.floating_sidebars;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::Tabs,
                            tr("Horizontal tabs"),
                            tr("Show the tab strip below the top command bar. It is the horizontal one: the same open tabs can also be listed vertically in the right pane."),
                            tabs,
                            "settings-window-tabs-visible",
                            cx.listener(|this, _, _, cx| {
                                this.settings.show_tabs = !this.settings.show_tabs;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Vertical tabs"),
                            tr("List the open tabs down the right pane, where their names have room to be read in full. It is a mode of the right pane, not a second strip — pick it with the icon at the bottom of the pane, and it shows the same tabs, in the same order, with the same close, lock, colour and reorder. Off removes the mode and returns the pane to the outline."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-vertical-tabs",
                            vertical_tabs,
                            cx.listener(|this, _, _, cx| {
                                this.settings.vertical_tabs = !this.settings.vertical_tabs;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::FlatTwoLine,
                            tr("Two-line file list"),
                            tr("Draw the flat file list as two lines per file: the name, then a one-line preview of the note's text. Off keeps the ordinary single-line list."),
                            two_line,
                            "settings-window-flat-two-line",
                            cx.listener(|this, _, _, cx| {
                                this.settings.flat_list_two_line = !this.settings.flat_list_two_line;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Remember the file view per vault"),
                            tr("Keep the tree-or-flat-list choice with each vault instead of once for the whole app. Off keeps one app-wide choice, so switching vaults keeps the view you were just in. On, a vault reopens in its own last view; the app-wide choice remains the fallback until a vault records one."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-remember-file-view-per-vault",
                            remember_view,
                            cx.listener(|this, _, _, cx| {
                                this.settings.remember_sidebar_view_per_vault =
                                    !this.settings.remember_sidebar_view_per_vault;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::SidebarFilter,
                            tr("Name filter inputs"),
                            tr("Show the filter-by-name field above the file tree, above the flat file list and above the outline headings. One row for all three, because they are one feature. The font picker's filter is not covered — it is always visible, so a catalog of a few hundred faces can still be narrowed."),
                            name_filters,
                            "settings-window-name-filters",
                            cx.listener(|this, _, _, cx| {
                                this.settings.name_filters_visible =
                                    !this.settings.name_filters_visible;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::SidebarActions,
                            tr("Panel action rows"),
                            tr("Show the small button strips at the panels' edges: create-file and sort under the sidebar's file list, and the mode switcher at the bottom of the right pane. Both functions stay reachable — the tree's context menu creates a file, Settings names the pane's mode."),
                            panel_actions,
                            "settings-window-panel-actions",
                            cx.listener(|this, _, _, cx| {
                                this.settings.sidebar_actions_visible =
                                    !this.settings.sidebar_actions_visible;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::StatusBar,
                            tr("Bottom status bar"),
                            tr("Show the bar at the bottom of the workspace: the save and indexing state, the document statistics and the sidebar toggles. Hiding it hides those toggles with it — the keyboard shortcuts keep working, and the readouts' own row is separate."),
                            status_bar,
                            "settings-window-status-bar-visible",
                            cx.listener(|this, _, _, cx| {
                                this.settings.status_bar_visible =
                                    !this.settings.status_bar_visible;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::FileTooltips,
                            tr("File hover tooltips"),
                            tr("Show the card that appears over a file row — in the tree, the flat list, \
                             the Git changes list, the note header and the tab strip — after a short \
                             hover. Turning it off removes the card everywhere at once; the right-click \
                             menu still has everything it shows. The active profile supplies a default \
                             (off in Code and Notes); this choice is stored in the vault and wins over \
                             it."),
                            tooltips,
                            "settings-window-file-tooltips",
                            cx.listener(|this, _, _, cx| {
                                let next = !this.target_shell.file_tooltips;
                                this.set_target_shell_soft(ShellKey::FileTooltips, next, cx);
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Sidebar width"),
                            tr("Set the persisted width used when the sidebar is visible."),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-sidebar-narrower",
                                    "−",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.sidebar_width = (this.settings.sidebar_width
                                            - 16.0)
                                            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                ))
                                .child(
                                    div()
                                        .w(rems(62.0 / 16.0))
                                        .text_center()
                                        .text_size(ui_text_px(&self.settings, 11.0))
                                        .text_color(TEXT_MUTED)
                                        .child(sidebar_width),
                                )
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-sidebar-wider",
                                    "+",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.sidebar_width = (this.settings.sidebar_width
                                            + 16.0)
                                            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                )),
                        ),
                    );
            }
            SettingsSection::Editor => {
                let editor_size = format!("{:.0}", self.settings.font_size);
                let reading = if self.settings.reading_mode {
                    tr("On")
                } else {
                    tr("Off")
                };
                let spellcheck = if self.target_shell.spellcheck {
                    tr("On")
                } else {
                    tr("Off")
                };
                let autocorrect = if self.target_shell.correction_popup {
                    tr("On")
                } else {
                    tr("Off")
                };
                let vault_dictionary_state = if self.settings.vault_spelling_dictionary {
                    tr("On")
                } else {
                    tr("Off")
                };
                let ignored_words = crate::spelling::user_dictionary_lines();
                let ignored_count = ignored_words
                    .lines()
                    .filter(|line| !line.is_empty())
                    .count();
                let ignored_summary: SharedString = match &self.spelling_status {
                    Some(status) => status.clone().into(),
                    // A noun phrase plus the count, so no count is ungrammatical: the previous
                    // "4 word(s) ignored" was the developer's way of avoiding the plural rule, and
                    // it shipped as visible scaffolding in both languages.
                    None => tr_args(
                        "Ignored words: {count}",
                        &[("count", &ignored_count.to_string())],
                    )
                    .into(),
                };
                let minimap =
                    minimap_mode_label(self.shell_row_minimap(
                        self.target_shell.minimap_mode,
                        self.settings.minimap_mode,
                    ));
                let line_numbers = if self.shell_row_bool(
                    ShellKey::LineNumbers,
                    self.target_shell.line_numbers_visible,
                    self.settings.show_line_numbers,
                ) {
                    tr("On")
                } else {
                    tr("Off")
                };
                let minimap_width = format!("{:.0}px", self.settings.minimap_width);
                let source = if self.settings.show_markdown_source {
                    tr("On")
                } else {
                    tr("Off")
                };
                let width_mode = if self.settings.limit_editor_width {
                    tr("83 columns")
                } else {
                    tr("Full width")
                };
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Font presets"),
                            tr("Default uses PT Sans for notes and PT Mono for code. Code-like uses PT Mono for both."),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-font-preset-default",
                                    tr("Default"),
                                    cx.listener(|this, _, _, cx| {
                                        this.apply_editor_font_preset(false, cx);
                                    }),
                                ))
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-font-preset-code-like",
                                    tr("Code-like"),
                                    cx.listener(|this, _, _, cx| {
                                        this.apply_editor_font_preset(true, cx);
                                    }),
                                )),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Editor font"), tr("Use the arrows for quick changes, or click the font name to choose from the catalog."))
                            .child(self.font_control(FontSettingTarget::Editor, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Code font"), tr("Use the arrows or click the name; this family is used by fenced blocks and whole-document code languages."))
                            .child(self.font_control(FontSettingTarget::Code, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Editor font size"), tr("Adjust document text while retaining the selected UI scale."))
                            .child(self.font_size_control(
                                FontSettingTarget::Editor,
                                editor_size,
                                cx,
                            )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Code block font size"),
                            tr("Offset from the editor size, in points. Code blocks can also be zoomed temporarily with − and + on the block itself."),
                        )
                        .child(self.code_font_offset_control(cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Wrap long lines in code blocks"),
                            tr("On, a long code line wraps at the column edge. Off, it keeps its own width and the block scrolls sideways, the same gesture a wide table takes."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-code-wrap",
                            if self.settings.code_block_wrap { tr("On") } else { tr("Off") },
                            {
                                let wrap = self.settings.code_block_wrap;
                                cx.listener(move |this, _, _, cx| {
                                    this.settings.code_block_wrap = !wrap;
                                    this.apply_to_workspace(cx);
                                    cx.notify();
                                })
                            },
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Reading mode"), tr("Read-only rendered mode shared with the book control in the workspace toolbar."))
                            .child(Self::control_button(&self.settings, "settings-window-reading", reading, cx.listener(|this, _, _, cx| {
                                this.settings.reading_mode = !this.settings.reading_mode;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::Spellcheck,
                            tr("System spell checking"),
                            tr("Editor typo highlighting using macOS AppKit or the Windows Spell Checking API. Misspelled words are marked with a red wavy underline. The active profile supplies a default; this choice is stored in the vault and wins over it."),
                            spellcheck,
                            "settings-window-spellcheck",
                            cx.listener(|this, _, _, cx| {
                                let next = !this.target_shell.spellcheck;
                                this.set_target_shell_soft(ShellKey::Spellcheck, next, cx);
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(
                            ShellKey::CorrectionPopup,
                            tr("Correct as I type"),
                            tr("Fix a word as soon as you type the space after it, underlined in the accent \
                             until you type the next one. Escape or the popup's close button puts the \
                             original back and remembers the word; ⌥↩ keeps the correction; ⌘Z undoes \
                             it like any other edit. It uses the bundled Russian and English \
                             dictionaries together with the words already in this vault, so it works \
                             with system spell checking off and on platforms that have no system \
                             spell checker. Spelling suggestions for a word anywhere in the note are \
                             on the editor's right-click menu. The active profile supplies a default; \
                             this choice is stored in the vault and wins over it."),
                            autocorrect,
                            "settings-window-spelling-popup",
                            cx.listener(|this, _, _, cx| {
                                let next = !this.target_shell.correction_popup;
                                this.set_target_shell_soft(ShellKey::CorrectionPopup, next, cx);
                            }),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Ignored words"),
                            tr("Words listed here are never corrected. They live in \
                                spelling-user-dictionary.json in the app's configuration folder, \
                                outside any vault, so they are not synced with the notes."),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .text_size(ui_text_px(&self.settings, 11.5))
                                        .text_color(TEXT_CHROME)
                                        .child(ignored_summary),
                                )
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-spelling-ignored-clear",
                                    tr("Clear"),
                                    cx.listener(|this, _, _, cx| {
                                        this.spelling_status = Some(
                                            match crate::spelling::save_user_dictionary(
                                                &inkvault_core::spelling::UserDictionary::new(),
                                            ) {
                                                Ok(()) => tr("Ignored words cleared.").to_owned(),
                                                Err(error) => {
                                                    tracing::warn!(
                                                        %error,
                                                        "could not clear the spelling user dictionary"
                                                    );
                                                    format!(
                                                        "Could not clear ignored words: {error}"
                                                    )
                                                }
                                            },
                                        );
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                )),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Vault dictionary"),
                            tr("Use this vault's own word list (.inkvault/spelling.txt) in addition to the user-wide one, and add new words there. It travels with the vault, so a project's vocabulary stays with its notes."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-vault-dictionary",
                            vault_dictionary_state,
                            cx.listener(|this, _, _, cx| {
                                this.settings.vault_spelling_dictionary =
                                    !this.settings.vault_spelling_dictionary;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Editor width"), tr("Keep the readable 83-column cap or use all editor viewport width after gutters and minimap."))
                            .child(Self::control_button(&self.settings, "settings-window-editor-width", width_mode, cx.listener(|this, _, _, cx| {
                                this.settings.limit_editor_width = !this.settings.limit_editor_width;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Show source"), tr("Always show Markdown syntax markers instead of revealing them only near the caret."))
                            .child(Self::control_button(&self.settings, "settings-window-show-source", source, cx.listener(|this, _, _, cx| {
                                this.settings.show_markdown_source = !this.settings.show_markdown_source;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(ShellKey::LineNumbers, tr("Line numbers"), tr("Keep physical file numbers continuous in the outer gutter; fenced code gets its own local numbers inside the code surface."), line_numbers, "settings-window-line-numbers", cx.listener(|this, _, _, cx| {
                                this.settings.show_line_numbers = !this.settings.show_line_numbers;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            })),
                        )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        self.shell_setting_row(ShellKey::Minimap, tr("Minimap"), tr("Cycle Off, Auto and Always modes for the asynchronous document overview."), minimap, "settings-window-minimap", cx.listener(|this, _, _, cx| {
                                // Through the workspace's setter, not through `apply_to_workspace`:
                                // a cyclic row that advanced a preference the profile owns would
                                // change the value the reader sees again the moment they exit the
                                // profile, with nothing on screen to explain it (iteration 79,
                                // items 7 and 10).
                                let next = this.settings.minimap_mode.next();
                                this.set_target_shell_row(
                                    ShellKey::Minimap,
                                    PrefValue::Minimap(next),
                                    cx,
                                );
                            })),
                        )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, tr("Minimap width"), tr("Adjust the right-hand overview strip width."))
                            .child(
                                div().flex().items_center().gap_2()
                                    .child(Self::control_button(&self.settings, "settings-window-minimap-narrower", "−", cx.listener(|this, _, _, cx| {
                                        this.settings.minimap_width = (this.settings.minimap_width - MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    })))
                                    .child(div().w(rems(62.0 / 16.0)).text_center().text_size(ui_text_px(&self.settings, 11.0)).text_color(TEXT_MUTED).child(minimap_width))
                                    .child(Self::control_button(&self.settings, "settings-window-minimap-wider", "+", cx.listener(|this, _, _, cx| {
                                        this.settings.minimap_width = (this.settings.minimap_width + MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }))),
                            ),
                    );
            }
            SettingsSection::FilesAndLinks => {
                let auto_commit =
                    git_auto_commit_interval_label(self.settings.git_auto_commit_interval_minutes);
                // This vault's overrides are read from the workspace that owns them, every paint:
                // they are not part of `self.settings`, and a cached copy would lag the file.
                let vault_git = self.read_target_vault_git(cx);
                let vault_interval = vault_git.map(|(interval, _)| interval).unwrap_or(None);
                let vault_media = vault_git.map(|(_, media)| media).unwrap_or(None);
                // The row that turns the timer on also states when the vault was last committed
                // (iteration 91, item 3): a reader deciding whether a five-minute timer is doing
                // anything needs the date of the last commit, and it belongs next to the control
                // rather than in a second place they have to find.
                let auto_commit_note = match self.last_commit_clause() {
                    Some(clause) => tr_args(
                        "Off by default. When enabled, commit only paths reported by Git as \
                         changed. {clause}",
                        &[("clause", &clause)],
                    ),
                    None => tr(
                        "Off by default. When enabled, commit only paths reported by Git as \
                         changed.",
                    )
                    .to_owned(),
                };
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("File tree sort"),
                            tr("The sidebar sort button exposes the full sort menu; this setting cycles the default tree order."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-tree-sort",
                            tree_sort_label(self.tree_sort),
                            cx.listener(|this, _, _, cx| {
                                this.tree_sort = this.tree_sort.next();
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER));
                // The repository row leads the timer rows: it states the state they act on, and it is
                // the one place a vault the workspace does not prompt for (the managed
                // Temporary-files workspace) can still be given a repository (iteration 93, item 4).
                if let Some(row) = self.git_repository_row(cx) {
                    card = card.child(row).child(div().h(px(1.0)).bg(BORDER));
                }
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Automatic Git commits"),
                            auto_commit_note,
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-git-auto-commit",
                            auto_commit,
                            cx.listener(|this, _, _, cx| {
                                this.settings.git_auto_commit_interval_minutes =
                                    next_git_auto_commit_interval(
                                        this.settings.git_auto_commit_interval_minutes,
                                    );
                                // The date is re-read the next time this section paints: the reader
                                // has just changed the timer, so the clause is the one thing on
                                // this row they are looking at.
                                this.last_commit = None;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Media in automatic commits"),
                            tr("Off by default. Notes and the vault file stay ordinary Git; every other \
                             file is media and is committed through Git LFS. With this on, media joins \
                             the automatic commit; with it off, you commit media yourself — also through \
                             Git LFS."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-git-auto-commit-media",
                            if self.settings.git_auto_commit_media {
                                tr("On")
                            } else {
                                tr("Off")
                            },
                            cx.listener(|this, _, _, cx| {
                                this.settings.git_auto_commit_media =
                                    !this.settings.git_auto_commit_media;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    // Two rows that override the app-wide timer for this vault only
                    // (iteration 112, item 9). They come after the app rows because the app value
                    // is the default they inherit from, and the value label names that default.
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("This vault: automatic commits"),
                            tr("Overrides the app-wide timer for this vault only. Opening the same vault on another computer keeps this choice, because it is stored in the vault."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-vault-git-auto-commit",
                            vault_git_interval_label(
                                vault_interval,
                                self.settings.git_auto_commit_interval_minutes,
                            ),
                            cx.listener(move |this, _, _, cx| {
                                this.write_target_vault_git(
                                    Some(next_vault_git_interval(vault_interval)),
                                    None,
                                    cx,
                                );
                                this.last_commit = None;
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("This vault: media in automatic commits"),
                            tr("Overrides the app-wide choice for this vault only. The vault stores it, so the same media policy applies wherever the vault is opened."),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-vault-git-auto-commit-media",
                            match vault_media {
                                None => tr_args(
                                    "App default ({value})",
                                    &[(
                                        "value",
                                        if self.settings.git_auto_commit_media {
                                            tr("On")
                                        } else {
                                            tr("Off")
                                        },
                                    )],
                                ),
                                Some(true) => tr("On").to_owned(),
                                Some(false) => tr("Off").to_owned(),
                            },
                            cx.listener(move |this, _, _, cx| {
                                let next = match vault_media {
                                    None => Some(false),
                                    Some(false) => Some(true),
                                    Some(true) => None,
                                };
                                this.write_target_vault_git(None, Some(next), cx);
                                cx.notify();
                            }),
                        )),
                    );
                // The repository-size note is the one row in this section that is measured rather
                // than configured, so it is appended only once the worker has answered — an empty
                // row that fills in a frame later is worse than a row that appears a frame later.
                if let Some(row) = self.repository_size_row() {
                    card = card.child(div().h(px(1.0)).bg(BORDER)).child(row);
                }
            }
            SettingsSection::UserDictionary => {
                // Read at paint time rather than cached: this is the one section whose whole content
                // is a file the workspace also writes, and a cached copy would go stale the moment
                // the reader claims a word from the editor's right-click menu.
                let words = crate::spelling::claimed_words();
                let count = words.len();
                card = card.child(
                    div()
                        .py_4()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .text_size(ui_text_px(&self.settings, 11.5))
                        .line_height(rems(18.0 / 16.0))
                        .text_color(TEXT_MUTED)
                        // Iteration 95, item 4: the count used to be spliced into an English sentence
                        // with a hand-rolled `if count == 1 { "" } else { "s" }`, which is English's
                        // rule rather than the reader's. A noun phrase followed by the number is
                        // grammatical at every count in both languages, so no plural machinery is
                        // needed — and the same shape as the status bar's "Words: N".
                        .child(tr_args(
                            "Words the checker will not flag again: {count}",
                            &[("count", &count.to_string())],
                        ))
                        .child(tr(
                            "Right-click a marked word and choose Add to Dictionary, or type them \
                             into Editor → Ignored words. Removing one here marks it again.",
                        )),
                );
                if words.is_empty() {
                    card = card.child(
                        div()
                            .py_6()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(ui_text_px(&self.settings, 12.0))
                            .text_color(TEXT_MUTED)
                            .child(tr("Nothing here yet.")),
                    );
                } else {
                    for word in words.iter() {
                        card = card
                            .child(div().h(px(1.0)).bg(BORDER))
                            .child(self.dictionary_word_row(word, cx));
                    }
                }
            }
            SettingsSection::Hotkeys => {
                card = card.child(
                    div()
                        .py_5()
                        .text_size(ui_text_px(&self.settings, 11.5))
                        .line_height(rems(18.0 / 16.0))
                        .text_color(TEXT_MUTED)
                        .child(tr("Hotkey customization remains outside this iteration.")),
                );
            }
            SettingsSection::CorePlugins => {
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("Document Transform host"),
                            tr("InkVault owns document identity, revision checks, preview, Undo and persistence. Plugins receive only an immutable UTF-8 snapshot and return bounded source edits."),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(BG_SELECTED)
                                .text_size(ui_text_px(&self.settings, 10.5))
                                .text_color(TEXT_MUTED)
                                .child(tr("Experimental v0.1")),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            tr("WASM runtime"),
                            tr("Components execute off the GPUI foreground thread through a narrow Wasmtime Component Model boundary. No vault filesystem, network, process, GPUI or core object handles are granted by this profile."),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(BG_SELECTED)
                                .text_size(ui_text_px(&self.settings, 10.5))
                                .text_color(TEXT_MUTED)
                                .child(tr("Pulley first")),
                        ),
                    );
            }
            // Returned above, before the card is built. Named here as well because a `match` has to
            // be exhaustive and a future arm must not be able to forget it silently.
            SettingsSection::About => {}
            SettingsSection::CommunityPlugins => {
                let install_label = if self.plugin_operation_in_flight {
                    tr("Working…")
                } else {
                    tr("Install local plugin")
                };
                card = card.child(
                    div()
                        .py_4()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_5()
                        .child(
                            div()
                                .flex_1()
                                .min_w(rems(0.0 / 16.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(ui_text_px(&self.settings, 12.5))
                                        .text_color(TEXT)
                                        .child(tr("Local plugins")),
                                )
                                .child(
                                    div()
                                        .text_size(ui_text_px(&self.settings, 10.5))
                                        .line_height(rems(1.0))
                                        .text_color(TEXT_MUTED)
                                        .child(tr("Select a compiled .wasm component or its package directory. InkVault validates and copies known package files into its own plugin store before execution.")),
                                ),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-plugin-install",
                            install_label,
                            cx.listener(|this, _, _, cx| this.install_local_plugin(cx)),
                        )),
                );
                if let Some(status) = self.plugin_status.clone() {
                    card = card.child(div().h(px(1.0)).bg(BORDER)).child(
                        div()
                            .py_3()
                            .text_size(ui_text_px(&self.settings, 10.5))
                            .text_color(TEXT_MUTED)
                            .child(status),
                    );
                }
                for warning in self.plugin_catalog.warnings.iter().take(4) {
                    card = card.child(
                        div()
                            .py_2()
                            .text_size(ui_text_px(&self.settings, 10.0))
                            .text_color(WARNING)
                            .child(tr_args(
                                "Plugin package ignored: {warning}",
                                &[("warning", warning)],
                            )),
                    );
                }
                if self.plugin_catalog.plugins.is_empty() {
                    card = card.child(div().h(px(1.0)).bg(BORDER)).child(
                        div()
                            .py_5()
                            .text_size(ui_text_px(&self.settings, 11.0))
                            .text_color(TEXT_MUTED)
                            .child(tr("No local plugins installed. Build the sample in plugins/markdown-cleanup, then use Install local plugin.")),
                    );
                } else {
                    for plugin in self.plugin_catalog.plugins.clone() {
                        let plugin_id_toggle = plugin.manifest.id.clone();
                        let plugin_id_remove = plugin.manifest.id.clone();
                        let enabled = plugin.enabled;
                        let command_titles = plugin
                            .manifest
                            .commands
                            .iter()
                            .map(|command| command.title.as_str())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let provider_titles = plugin
                            .manifest
                            .tts_providers
                            .iter()
                            .map(|provider| provider.name.as_str())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let surface_summary = if !command_titles.is_empty() {
                            command_titles
                        } else if !provider_titles.is_empty() {
                            tr_args("TTS: {providers}", &[("providers", &provider_titles)])
                        } else {
                            plugin.manifest.api.clone()
                        };
                        let toggle = if enabled { tr("Disable") } else { tr("Enable") };
                        let visual_color = plugin_manifest_color(plugin.manifest.color.as_deref());
                        let visual_icon = if plugin.manifest.icon.is_some() {
                            icons::plugin_icon(&plugin.manifest.id, 22.0, visual_color)
                        } else {
                            icons::icon(icons::PLAY, 22.0, visual_color)
                        };
                        let mut plugin_card = div().py_4().flex().flex_col().gap_3();
                        plugin_card = plugin_card.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .size(rems(34.0 / 16.0))
                                        .rounded_md()
                                        .bg(BG_SELECTED)
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(visual_icon),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(rems(0.0 / 16.0))
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_size(ui_text_px(&self.settings, 12.5))
                                                        .text_color(TEXT)
                                                        .child(plugin.manifest.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(ui_text_px(&self.settings, 9.5))
                                                        .text_color(if enabled {
                                                            ACCENT
                                                        } else {
                                                            TEXT_MUTED
                                                        })
                                                        .child(if enabled {
                                                            tr("ENABLED")
                                                        } else {
                                                            tr("DISABLED")
                                                        }),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(ui_text_px(&self.settings, 10.0))
                                                .text_color(TEXT_MUTED)
                                                .child(format!(
                                                    "{} · {}",
                                                    plugin.manifest.id, plugin.manifest.version
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(ui_text_px(&self.settings, 10.0))
                                                .text_color(TEXT_MUTED)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(surface_summary),
                                        ),
                                )
                                .child({
                                    let mut controls = div().flex().items_center().gap_2();
                                    if enabled {
                                        for command in plugin.manifest.commands.iter().take(3) {
                                            let plugin_id_run = plugin.manifest.id.clone();
                                            let command_id_run = command.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-run-{}-{}",
                                                    plugin.manifest.id, command.id
                                                )),
                                                command.title.clone(),
                                                cx.listener(move |this, _, _, cx| {
                                                    this.run_plugin_command_from_settings(
                                                        plugin_id_run.clone(),
                                                        command_id_run.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                        }
                                        if !plugin.manifest.tts_providers.is_empty() {
                                            let plugin_id_configure = plugin.manifest.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-configure-tts-{}",
                                                    plugin.manifest.id
                                                )),
                                                tr("Configure Read Aloud"),
                                                cx.listener(move |this, _, _, cx| {
                                                    this.configure_read_aloud_from_settings(
                                                        plugin_id_configure.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                            let plugin_id_consent = plugin.manifest.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-clear-tts-consent-{}",
                                                    plugin.manifest.id
                                                )),
                                                tr("Forget TTS consent"),
                                                cx.listener(move |this, _, _, cx| {
                                                    this.clear_read_aloud_consent_for_plugin(
                                                        plugin_id_consent.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                        }
                                    }
                                    controls
                                        .child(Self::control_button(
                                            &self.settings,
                                            SharedString::from(format!(
                                                "settings-plugin-toggle-{}",
                                                plugin.manifest.id
                                            )),
                                            toggle,
                                            cx.listener(move |this, _, _, cx| {
                                                this.set_plugin_enabled(
                                                    plugin_id_toggle.clone(),
                                                    !enabled,
                                                    cx,
                                                )
                                            }),
                                        ))
                                        .child(Self::control_button(
                                            &self.settings,
                                            SharedString::from(format!(
                                                "settings-plugin-remove-{}",
                                                plugin.manifest.id
                                            )),
                                            tr("Remove"),
                                            cx.listener(move |this, _, _, cx| {
                                                this.uninstall_plugin(plugin_id_remove.clone(), cx)
                                            }),
                                        ))
                                }),
                        );

                        if !plugin.manifest.tts_providers.is_empty() {
                            let origins = plugin
                                .manifest
                                .network_origins
                                .iter()
                                .map(|origin| origin.origin.as_str())
                                .collect::<Vec<_>>()
                                .join(" · ");
                            plugin_card = plugin_card.child(
                                div()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .px_3()
                                    .py_2()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .text_size(ui_text_px(&self.settings, 10.0))
                                    .text_color(TEXT_MUTED)
                                    .child(if origins.is_empty() {
                                        tr("Offline TTS provider — note text is not sent to a network origin.")
                                            .to_owned()
                                    } else {
                                        // A host name is not language, so it travels as a slot.
                                        tr_args(
                                            "Declared TTS network origins: {origins}",
                                            &[("origins", &origins)],
                                        )
                                    })
                                    .child(if enabled {
                                        tr("Credentials are stored by the host in the OS credential store; plugin guests do not receive a credential-store handle.")
                                    } else {
                                        tr("Enable the plugin before configuring Read Aloud or credentials.")
                                    }),
                            );
                            if enabled {
                                for secret in &plugin.manifest.secrets {
                                    let plugin_id_store = plugin.manifest.id.clone();
                                    let slot_store = secret.id.clone();
                                    let label_store = secret.label.clone();
                                    let plugin_id_clear = plugin.manifest.id.clone();
                                    let slot_clear = secret.id.clone();
                                    let label_clear = secret.label.clone();
                                    plugin_card = plugin_card.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .text_size(ui_text_px(&self.settings, 10.5))
                                                    .text_color(TEXT)
                                                    .child(tr_args(
                                                        "{label}{optional}",
                                                        &[
                                                            ("label", &secret.label),
                                                            (
                                                                "optional",
                                                                if secret.optional {
                                                                    tr(" (optional)")
                                                                } else {
                                                                    ""
                                                                },
                                                            ),
                                                        ],
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(Self::control_button(
                                                        &self.settings,
                                                        SharedString::from(format!(
                                                            "settings-plugin-secret-set-{}-{}",
                                                            plugin.manifest.id, secret.id
                                                        )),
                                                        tr("Set from clipboard"),
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.set_plugin_secret_from_clipboard(
                                                                plugin_id_store.clone(),
                                                                slot_store.clone(),
                                                                label_store.clone(),
                                                                cx,
                                                            )
                                                        }),
                                                    ))
                                                    .child(Self::control_button(
                                                        &self.settings,
                                                        SharedString::from(format!(
                                                            "settings-plugin-secret-clear-{}-{}",
                                                            plugin.manifest.id, secret.id
                                                        )),
                                                        tr("Clear"),
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.clear_plugin_secret(
                                                                plugin_id_clear.clone(),
                                                                slot_clear.clone(),
                                                                label_clear.clone(),
                                                                cx,
                                                            )
                                                        }),
                                                    )),
                                            ),
                                    );
                                }
                            }
                        }
                        card = card.child(div().h(px(1.0)).bg(BORDER)).child(plugin_card);
                    }
                }
            }
        }
        card
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::sync_selection_color_tokens(cx, &self.settings.theme);
        window.set_rem_size(px(BASE_REM_SIZE * self.settings.ui_zoom));
        window.set_window_title(tr("InkVault Settings"));
        let nav = div()
            .w(rems(270.0 / 16.0))
            .h_full()
            .flex_none()
            .bg(BG_SIDEBAR)
            .border_r_1()
            .border_color(BORDER)
            .px_3()
            .pt(rems(58.0 / 16.0))
            .pb_3()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .px_2()
                    .pb_2()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("SETTINGS")),
            )
            .child(self.nav_item(SettingsSection::General, cx))
            .child(self.nav_item(SettingsSection::Appearance, cx))
            .child(self.nav_item(SettingsSection::Interface, cx))
            .child(self.nav_item(SettingsSection::Editor, cx))
            .child(self.nav_item(SettingsSection::FilesAndLinks, cx))
            .child(self.nav_item(SettingsSection::UserDictionary, cx))
            .child(self.nav_item(SettingsSection::Hotkeys, cx))
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("PLUGINS")),
            )
            .child(self.nav_item(SettingsSection::CorePlugins, cx))
            .child(self.nav_item(SettingsSection::CommunityPlugins, cx))
            // The build's own facts last, where macOS puts About (iteration 104, item 2).
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("APPLICATION")),
            )
            .child(self.nav_item(SettingsSection::About, cx));
        // The repository measurement is requested here rather than inside `section_content`, which
        // borrows `self` immutably, and only for the section that shows it: a `git ls-files` walk
        // per frame for every section would be a cost paid by readers who never open this one.
        if self.section == SettingsSection::FilesAndLinks {
            self.request_repo_size(cx);
            self.request_last_commit(cx);
        }
        let content = self.section_content(cx);
        let font_picker = self.render_standalone_font_picker(window, cx);
        div()
            .relative()
            .size_full()
            .bg(BG_ROOT)
            .font_family(self.settings.ui_font_family.clone())
            .flex()
            .child(nav)
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(46.0 / 16.0))
                            .flex_none()
                            .px_5()
                            .bg(BG_TAB)
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .text_size(ui_text_px(&self.settings, 13.0))
                            .text_color(TEXT_CHROME)
                            .child(tr_args(
                                "Settings — {section}",
                                &[("section", self.section.title())],
                            )),
                    )
                    .child(
                        div()
                            .id("settings-window-content-scroll")
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .overflow_y_scroll()
                            .px(rems(42.0 / 16.0))
                            .py(rems(34.0 / 16.0))
                            .child(content),
                    ),
            )
            .child(font_picker)
            // The drag selection is driven from the window, not from the field: a drag that leaves
            // the 30 px field must keep selecting, and a handler on the field stops receiving moves
            // at its border. Both handlers no-op unless a drag is actually in progress.
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.update_font_filter_drag(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_font_filter_drag(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_font_filter_drag(cx);
                }),
            )
            // The application menu's About item is dispatched to the focused window, which may be
            // this one (iteration 104, item 2). Handling it here means the menu never appears to do
            // nothing just because Settings happens to be in front.
            .on_action(cx.listener(|this, _: &AboutInkVault, _, cx| {
                super::about::open(this.settings.clone(), cx);
            }))
            .when_some(floating_windows_caption(window), |root, caption| {
                root.child(caption)
            })
    }
}

/// The match highlight for a font-catalog row, or nothing when the query does not occur.
///
/// The sidebar's [`filter_match_highlights`] is the same look, but it takes a `FilterField` and this
/// one takes the already-folded query the list was built for: the picker reuses the folded string
/// across every row, and folding a few hundred family names once per frame is work the field would
/// repeat for nothing.
///
/// The byte range is computed on the folded copy and returned only when folding did not change the
/// length: `to_lowercase` can expand a character (`İ`), and a range from the folded string would then
/// point into the middle of a different character in the painted one.
fn font_filter_highlights(
    query: &str,
    text: &str,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    if query.is_empty() {
        return Vec::new();
    }
    let folded = text.to_lowercase();
    if folded.len() != text.len() {
        return Vec::new();
    }
    folded
        .find(query)
        .map(|start| {
            vec![(
                start..start + query.len(),
                HighlightStyle {
                    color: Some(Hsla::from(TEXT)),
                    background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                    ..Default::default()
                },
            )]
        })
        .unwrap_or_default()
}

/// The sentence Settings shows about the repository's disk use.
///
/// Pure and separate from the row so both branches can be tested without a window. The threshold
/// itself is `RepoDiskReport::suggests_reinit`'s decision, not this function's: what is decided here
/// is only what to *say*, and the two must not be able to disagree.
fn repository_size_note(report: crate::git::RepoDiskReport) -> String {
    // Iteration 95, item 4: two sizes travel as slots, and the sentence around them is a message.
    // The "about N times" clause is a second message rather than a `format!` appended to the first,
    // because a translator has to be able to move the clause — and because appending English to a
    // translated sentence is exactly how the first half of a row ends up in one language.
    let head = tr_args(
        "The .git folder holds {git} while the tracked notes total {notes}.",
        &[
            ("git", &crate::git::format_bytes(report.git_bytes)),
            ("notes", &crate::git::format_bytes(report.live_bytes)),
        ],
    );
    if !report.suggests_reinit() {
        return head;
    }
    let ratio = report.git_bytes / report.live_bytes.max(1);
    let advice = tr_args(
        "That is about {ratio} times the notes themselves, so most of it is the history of files \
this vault no longer has. Re-initialising the repository would reclaim it — InkVault never does \
that on its own.",
        &[("ratio", &ratio.to_string())],
    );
    format!("{head} {advice}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::RepoDiskReport;

    #[test]
    fn a_repository_inside_the_threshold_gets_numbers_and_no_advice() {
        let note = repository_size_note(RepoDiskReport {
            git_bytes: 4 * 1024 * 1024,
            live_bytes: 900 * 1024,
            trash_bytes: 0,
        });
        assert!(note.starts_with("The .git folder holds 4.0 MB"));
        assert!(note.contains("900.0 KB"));
        assert!(
            !note.contains("Re-initialising"),
            "advice without a problem is noise: {note:?}"
        );
    }

    #[test]
    fn a_bloated_repository_is_told_the_ratio_and_that_nothing_happens_automatically() {
        let note = repository_size_note(RepoDiskReport {
            git_bytes: 1_200 * 1024 * 1024,
            live_bytes: 30 * 1024 * 1024,
            trash_bytes: 0,
        });
        assert!(note.contains("1.17 GB"), "{note:?}");
        assert!(note.contains("30.0 MB"), "{note:?}");
        assert!(note.contains("about 40 times"), "{note:?}");
        assert!(note.contains("Re-initialising"), "{note:?}");
        assert!(
            note.contains("never does that on its own"),
            "the advice must not read as an offer to do it: {note:?}"
        );
    }
}
