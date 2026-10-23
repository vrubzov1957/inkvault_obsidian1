//! The workspace adapter for the shell policy.
//!
//! Everything that reads or writes the shell composition goes through this file. The *rules* are in
//! `inkvault_core::shell` and are pure; what lives here is the part that needs a workspace — the
//! inputs the resolver reads, the single setter that refuses a locked row, the panel choke point,
//! and the notice that says why a request was refused.
//!
//! The point of the choke points is that a renderer never has to ask "which profile is this?". A
//! renderer reads [`WorkspaceWindow::shell`] and paints what it says. A rule added to a renderer is a
//! rule that cannot be table-tested and that the next profile will contradict.

use super::*;
use crate::i18n::tr;
use inkvault_core::shell::{
    AllowedSidebarSurfaces, EffectiveShell, PersistedShellProfile, PrefValue, ShellError,
    ShellInput, ShellKey, ShellProfile, ShellSoftOverrides, SidebarSurface, key_is_locked, resolve,
};

/// How long a repeated shell notice is suppressed. Long enough that a per-frame rejection cannot
/// produce a flicker, short enough that a second, deliberate attempt is still answered.
const SHELL_NOTICE_DEDUP_WINDOW: Duration = Duration::from_millis(1000);

/// What a shell notice is *about*, which is half of its deduplication identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShellNoticeKind {
    /// A write to a row the profile owns.
    LockedRow,
    /// A temporary surface the profile does not allow.
    BlockedSurface,
    /// A stored profile id this build does not know.
    UnknownProfile,
    /// A profile action asked of the Temporary-files workspace.
    UnsupportedWorkspace,
}

/// One-entry memo of the last shell notice.
///
/// The identity is `(kind, profile, vault)` rather than the message, because the message is the part
/// that varies with the row and the identity is the part that says "this is the same refusal again".
/// A reader who presses the same locked control twice in a second gets one notice; a reader who
/// presses two different locked controls gets two.
#[derive(Default)]
pub(super) struct ShellNoticeDeduper {
    last: Option<(ShellNoticeKind, ShellProfile, String, Instant)>,
}

impl ShellNoticeDeduper {
    /// Whether a notice with this identity may be shown now, recording it when it may.
    pub(super) fn should_show(
        &mut self,
        kind: ShellNoticeKind,
        profile: ShellProfile,
        vault_id: &str,
        now: Instant,
    ) -> bool {
        let repeated =
            self.last
                .as_ref()
                .is_some_and(|(last_kind, last_profile, last_vault, at)| {
                    *last_kind == kind
                        && *last_profile == profile
                        && last_vault == vault_id
                        && now.duration_since(*at) < SHELL_NOTICE_DEDUP_WINDOW
                });
        if !repeated {
            self.last = Some((kind, profile, vault_id.to_owned(), now));
        }
        !repeated
    }
}

impl WorkspaceWindow {
    /// The effective shell for this frame.
    ///
    /// Read by every renderer instead of the raw preference it shadows. Refreshed by
    /// [`WorkspaceWindow::refresh_effective_shell`] after an input changes and once at the top of
    /// `render`, which is what makes it impossible for a frame to paint a stale composition.
    pub(super) fn shell(&self) -> EffectiveShell {
        self.effective_shell
    }

    /// The sidebar panel the window is holding, as a shell surface.
    pub(super) fn shell_surface(&self) -> SidebarSurface {
        if self.read_aloud_settings_open {
            return SidebarSurface::ReadAloud;
        }
        if self.search.mode == SearchMode::Global {
            return SidebarSurface::GlobalSearch;
        }
        match self.sidebar_panel_mode {
            SidebarPanelMode::Tree => SidebarSurface::FilesTree,
            SidebarPanelMode::FlatFiles => SidebarSurface::FlatFiles,
            SidebarPanelMode::GitChanges => SidebarSurface::GitChanges,
            // The trash is painted by its own branch, before the surface is resolved: it is a
            // detour from the file list, not a surface a profile can pin. Answering `FilesTree`
            // here keeps the resolver total without pretending the profile owns the trash.
            SidebarPanelMode::Trash => SidebarSurface::FilesTree,
        }
    }

    /// Whether the sidebar is painting the flat file list.
    ///
    /// This is the **painted** surface, not the panel the window is holding: `render_sidebar` paints
    /// `resolved_surface(shell_surface())`, and a profile that pins the file surface (`Code`, `Notes`)
    /// paints the flat list while `sidebar_panel_mode` is still whatever the window started with or
    /// last chose. A pump that has to know which list is on screen must ask *this* question — asking
    /// `sidebar_panel_mode` instead leaves it working on a list nobody can see and never on the one
    /// they can, which is the iteration-77 bug: with a pinned profile the preview reads were never
    /// requested at all, so every second line stayed empty until a mode switch moved the runtime field.
    ///
    /// `self.shell()` is the same `Copy` value the last frame painted from (`refresh_effective_shell`
    /// is the first statement of `render`, and the constructor seeds it with a real `resolve`), so the
    /// answer cannot disagree with the pixels for longer than a frame — and for the startup case it is
    /// already right on the very first pump.
    pub(super) fn sidebar_paints_flat_files(&self) -> bool {
        self.shell().resolved_surface(self.shell_surface()) == SidebarSurface::FlatFiles
    }

    /// The vault's soft overrides, read out of the metadata the window owns.
    fn shell_soft_overrides(&self) -> ShellSoftOverrides {
        self.vault_metadata
            .presentation
            .as_ref()
            .map_or_else(ShellSoftOverrides::default, |presentation| {
                presentation.shell_soft_overrides
            })
    }

    fn shell_input(&self) -> ShellInput<'_> {
        ShellInput {
            profile: &self.shell_profile,
            base: &self.app.settings,
            soft_overrides: self.shell_soft_overrides(),
            session: &self.vault.session,
            runtime_surface: self.shell_surface(),
            base_sidebar_visible: self.app.sidebar_visible,
            temporary_workspace: self.is_temporary_workspace(),
            focus_active: self.editor_focus_mode_active(),
        }
    }

    /// Recompute the effective shell. Cheap enough to run once per frame: it reads a handful of
    /// fields and writes one `Copy` struct.
    pub(super) fn refresh_effective_shell(&mut self) {
        self.effective_shell = resolve(self.shell_input());
    }

    /// The profile that owns `key`, if any.
    pub(super) fn locked_by(&self, key: ShellKey) -> Option<ShellProfile> {
        key_is_locked(self.effective_shell.profile, key).then_some(self.effective_shell.profile)
    }

    pub(super) fn effective_spellcheck(&self) -> bool {
        self.effective_shell.spellcheck
    }

    pub(super) fn effective_correction_popup(&self) -> bool {
        self.effective_shell.correction_popup
    }

    /// Whether the hover card over a file row may appear (iteration 79, item 10).
    ///
    /// Every surface that can start one asks this, and `begin_file_tooltip` asks it again as the
    /// single gate: a surface that forgets cannot paint a card the profile suppressed.
    pub(super) fn effective_file_tooltips(&self) -> bool {
        self.effective_shell.file_tooltips
    }

    pub(super) fn effective_minimap_mode(&self) -> MinimapMode {
        self.effective_shell.minimap_mode
    }

    pub(super) fn effective_line_numbers(&self) -> bool {
        self.effective_shell.line_numbers_visible
    }

    pub(super) fn effective_flat_two_line(&self) -> bool {
        self.effective_shell.flat_two_line
    }

    pub(super) fn effective_follow_active_file(&self) -> bool {
        self.effective_shell.follow_active_file
    }

    /// The right pane's *composed* visibility. The pane's own setting is the base value and is
    /// untouched: a profile that hides the pane must not turn the reader's preference off.
    pub(super) fn effective_right_pane_visible(&self) -> bool {
        self.effective_shell.right_pane_visible
    }

    /// Whether the profile is a minimal one, i.e. anything other than Standard.
    pub(super) fn shell_is_profiled(&self) -> bool {
        self.effective_shell.profile != ShellProfile::Standard
    }

    /// Show a shell notice, deduplicated by `(kind, profile, vault)`.
    ///
    /// A user gesture that lands on a locked row always produces one notice — the reader asked, and
    /// silence would read as a dead control. The deduper is what keeps a *programmatic* refusal that
    /// repeats every frame from painting a notice per frame.
    pub(super) fn shell_notice(&mut self, kind: ShellNoticeKind, message: impl Into<String>) {
        let now = Instant::now();
        let vault_id = self.vault_metadata.vault_id.clone();
        if self
            .shell_notice_deduper
            .should_show(kind, self.effective_shell.profile, &vault_id, now)
        {
            self.show_notice(message);
        } else {
            tracing::debug!(?kind, "suppressed a repeated shell notice");
        }
    }

    /// The one setter for a shell row.
    ///
    /// Refuses a locked row without touching any state, which is the invariant the whole feature
    /// rests on: a hard lock is not a disabled control, it is a value no path may write. The two
    /// soft rows write the vault's override instead of the profile's default, which is what lets the
    /// reader disagree with the profile without leaving it.
    pub(super) fn set_shell_pref(
        &mut self,
        key: ShellKey,
        value: PrefValue,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if let Some(profile) = self.locked_by(key) {
            let error = ShellError::LockedBy { profile, key };
            self.shell_notice(ShellNoticeKind::LockedRow, error.to_string());
            cx.notify();
            return Err(error);
        }
        match (key, value) {
            (ShellKey::Spellcheck, PrefValue::Bool(on)) => {
                self.write_shell_soft_override(ShellKey::Spellcheck, on);
            }
            (ShellKey::CorrectionPopup, PrefValue::Bool(on)) => {
                self.write_shell_soft_override(ShellKey::CorrectionPopup, on);
            }
            (ShellKey::FileTooltips, PrefValue::Bool(on)) => {
                self.write_shell_soft_override(ShellKey::FileTooltips, on);
                // A card already on screen when the reader turns the row off is the row failing to
                // take effect. It is the one soft row whose *current* state is visible chrome, so
                // the write has to reach the pixels as well as the next hover.
                if !on && self.file_tooltip_overlay.take().is_some() {
                    self.file_tooltip_pending_key = None;
                    self.file_tooltip_pending_preview = None;
                    self.file_tooltip_pending_details = None;
                }
            }
            (ShellKey::Tabs, PrefValue::Bool(on)) => {
                self.app.settings.show_tabs = on;
                self.persist_app_settings();
            }
            (ShellKey::SidebarFilter, PrefValue::Bool(on)) => {
                self.app.settings.name_filters_visible = on;
                self.persist_app_settings();
            }
            (ShellKey::SidebarActions, PrefValue::Bool(on)) => {
                self.app.settings.sidebar_actions_visible = on;
                self.persist_app_settings();
            }
            (ShellKey::StatusBar, PrefValue::Bool(on)) => {
                self.app.settings.status_bar_visible = on;
                self.persist_app_settings();
            }
            (ShellKey::StatusReadouts, PrefValue::Bool(on)) => {
                self.app.settings.show_status_bar = on;
                self.persist_app_settings();
            }
            (ShellKey::FlatTwoLine, PrefValue::Bool(on)) => {
                self.app.settings.flat_list_two_line = on;
                self.persist_app_settings();
            }
            (ShellKey::LineNumbers, PrefValue::Bool(on)) => {
                self.app.settings.show_line_numbers = on;
                self.persist_app_settings();
            }
            (ShellKey::Minimap, PrefValue::Minimap(mode)) => {
                self.app.settings.minimap_mode = mode;
                self.persist_app_settings();
                // The snapshot pump is armed by a reset, and `Off -> Auto` is exactly the transition
                // that leaves it disarmed: without this the strip stays blank until some unrelated
                // event re-arms it, which reads as "the row did nothing" (iteration 79, item 7).
                self.reset_minimap_for_navigation();
            }
            (ShellKey::RightPane, PrefValue::Bool(on)) => self.set_right_pane_visible(on, cx),
            (ShellKey::SidebarVisible, PrefValue::Bool(on)) => self.set_sidebar_visible(on, cx),
            (ShellKey::FileSurface, PrefValue::SidebarSurface(surface)) => {
                self.show_file_surface(surface, cx);
            }
            _ => {
                // A key with no ordinary writer here: the profile is free for it, but this build has
                // no control that sets it. Returning `Ok` keeps the contract ("free rows are not
                // refusals") without inventing a writer.
                return Ok(());
            }
        }
        self.refresh_effective_shell();
        cx.notify();
        Ok(())
    }

    /// Write one soft override and persist the vault metadata.
    fn write_shell_soft_override(&mut self, key: ShellKey, value: bool) {
        let presentation = self.vault_metadata.presentation.get_or_insert_with(|| {
            VaultPresentationSettings::from_app_settings(
                &self.app.settings,
                self.app.sidebar_visible,
            )
        });
        if presentation.set_shell_soft_override(key, value) {
            self.persist_vault_metadata();
        }
    }

    /// Switch the *file* surface the sidebar shows.
    ///
    /// Only the three surfaces a profile can pin are routed here; the two search surfaces are
    /// temporary panels and go through [`WorkspaceWindow::reveal_panel`], which is the one place that
    /// asks whether the profile allows them.
    pub(super) fn show_file_surface(&mut self, surface: SidebarSurface, cx: &mut Context<Self>) {
        match surface {
            SidebarSurface::FilesTree => self.show_file_tree(cx),
            SidebarSurface::FlatFiles => self.show_flat_files(cx),
            SidebarSurface::GitChanges => self.show_git_changes(cx),
            SidebarSurface::GlobalSearch | SidebarSurface::ReadAloud => {
                tracing::debug!(?surface, "a temporary surface is not a file surface");
            }
        }
    }

    /// The panel choke point: may a temporary surface open right now?
    ///
    /// Every opener of Git / vault search / Read Aloud asks this first, so the answer — and the
    /// notice that explains a refusal — is written once. `Ok` does not open anything: the caller
    /// opens the panel it already knows how to open, which keeps this function free of the window
    /// handle some of those openers need.
    pub(super) fn allow_temporary_surface(
        &mut self,
        surface: SidebarSurface,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if !surface.is_temporary() {
            return Ok(());
        }
        let effective = self.shell();
        let allowed = AllowedSidebarSurfaces::flag_for(surface)
            .is_some_and(|flag| effective.allowed_temporary_surfaces.contains(flag));
        if allowed {
            return Ok(());
        }
        let error = ShellError::LockedBy {
            profile: effective.profile,
            key: ShellKey::FileSurface,
        };
        self.shell_notice(
            ShellNoticeKind::BlockedSurface,
            tr_args(
                "{surface} is available after exiting to Standard.",
                &[("surface", surface_label(surface))],
            ),
        );
        cx.notify();
        Err(error)
    }

    /// Return to the profile's own file list when the panel on screen is no longer allowed.
    ///
    /// A temporary surface is *temporary*, so a profile change that disallows one has to close it —
    /// otherwise a shell that promises no Git panel would keep painting the Git panel the previous
    /// profile opened. Called after the id has moved and the shell has been recomputed, so it is the
    /// new composition that decides.
    pub(super) fn close_disallowed_surface(&mut self, cx: &mut Context<Self>) -> bool {
        let runtime = self.shell_surface();
        let target = self.shell().resolved_surface(runtime);
        if target == runtime {
            return false;
        }
        self.show_file_surface(target, cx);
        true
    }

    /// Switch profile: the only public profile command.
    ///
    /// The order matters and is the one the contract fixes. The transient surfaces that cannot
    /// survive the new composition are closed *before* the id changes, so the resolver never has to
    /// describe a composition that no longer exists; then the id is written, the shell recomputed,
    /// and the anchor restored — the editor's own model, undo history and tabs are never touched,
    /// because a profile is a change of chrome and not of document.
    pub(super) fn select_profile(
        &mut self,
        target: ShellProfile,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.is_temporary_workspace() {
            let error = ShellError::UnsupportedWorkspace;
            self.shell_notice(ShellNoticeKind::UnsupportedWorkspace, error.to_string());
            cx.notify();
            return Err(error);
        }
        if self.shell_profile.effective() == target && self.shell_profile.is_known() {
            // Selecting the profile already in force is a no-op, not a rewrite: a rewrite would be a
            // metadata write for a gesture that changed nothing.
            return Ok(());
        }
        self.apply_profile_transition(cx);
        self.shell_profile = PersistedShellProfile::Known(target);
        let presentation = self.vault_metadata.presentation.get_or_insert_with(|| {
            VaultPresentationSettings::from_app_settings(
                &self.app.settings,
                self.app.sidebar_visible,
            )
        });
        presentation.set_shell_profile(target);
        // The raw id is now the known one, so the unknown-id notice has been answered.
        self.shell_unknown_profile_noticed = true;
        if let Err(error) = save_metadata(&self.vault.root.native, &self.vault_metadata) {
            tracing::warn!(%error, "failed to persist the shell profile");
            self.shell_dirty = true;
            self.shell_notice(
                ShellNoticeKind::LockedRow,
                tr_args(
                    "Profile saved in memory only: {error}",
                    &[("error", &error.to_string())],
                ),
            );
        } else {
            self.shell_dirty = false;
        }
        self.refresh_effective_shell();
        // The new composition decides whether the panel that was on screen may stay. Git opened
        // temporarily under Code, for instance, is closed by a move to Notes.
        self.close_disallowed_surface(cx);
        self.show_notice(tr_args(
            "{profile} profile",
            &[("profile", shell_profile_label(target))],
        ));
        cx.notify();
        Ok(())
    }

    /// Leaving a profile is exactly `select_profile(Standard)`.
    ///
    /// Deliberately not a snapshot restore: the resolver naturally exposes the base values, and a
    /// snapshot would overwrite anything the reader changed while the profile was active.
    pub(super) fn exit_profile(&mut self, cx: &mut Context<Self>) -> Result<(), ShellError> {
        self.select_profile(ShellProfile::Standard, cx)
    }

    /// The three profile chords' handlers (`Cmd/Ctrl+Alt+S`, `C`, `N`).
    ///
    /// Deliberately thin. The refusal rules — a temporary workspace takes no profile, the profile
    /// already in force is a no-op rather than a rewrite, a failed persist stays in memory with a
    /// notice — are `select_profile`'s, and the menu rows dispatch through the same function, so a
    /// chord and a click cannot disagree about what a profile change means. `exit_profile` exists
    /// as its own method for the same reason these three do: the action type names the reader's
    /// intent, the shared function owns the consequences.
    pub(super) fn on_select_standard_profile(
        &mut self,
        _: &SelectStandardProfile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = self.select_profile(ShellProfile::Standard, cx);
    }

    pub(super) fn on_select_code_profile(
        &mut self,
        _: &SelectCodeProfile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = self.select_profile(ShellProfile::Code, cx);
    }

    pub(super) fn on_select_notes_profile(
        &mut self,
        _: &SelectNotesProfile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = self.select_profile(ShellProfile::Notes, cx);
    }

    /// The cleanup half of a profile change, run before the id moves.
    ///
    /// Every transient thing that the new composition may not contain is retired here: the find bar
    /// and the rename are closed because the surfaces that own them can disappear, the pointer
    /// gestures are cancelled because their bands may be gone, and the keyboard focus is released
    /// because a hidden control must not keep it. The editor's scroll anchor is *not* disturbed —
    /// nothing here touches the list.
    pub(super) fn apply_profile_transition(&mut self, cx: &mut Context<Self>) {
        if self.find.open {
            self.close_find_in_file(cx);
        }
        if self.rename_edit.is_some() {
            let _ = self.commit_rename();
        }
        if self.sidebar_panel_mode == SidebarPanelMode::GitChanges {
            self.git_hovered_row = None;
        }
        self.sidebar_resize_active = false;
        self.sidebar_resize_hovered = false;
        self.minimap_pointer_gesture = None;
        self.tree_drag = None;
        self.tab_drag = None;
        self.activity_rail_drag = None;
        self.release_filter_fields();
        if self.search.input_focused {
            self.search.input_focused = false;
        }
        self.cancel_editor_scroll_tween();
    }

    /// Announce a stored profile id this build does not know, once per vault open.
    pub(super) fn notice_unknown_profile_if_needed(&mut self) {
        if self.shell_unknown_profile_noticed || self.shell_profile.is_known() {
            return;
        }
        if matches!(self.shell_profile, PersistedShellProfile::Missing) {
            return;
        }
        self.shell_unknown_profile_noticed = true;
        let raw = self.shell_profile.raw_id().unwrap_or_default().to_owned();
        self.shell_notice(
            ShellNoticeKind::UnknownProfile,
            // Single quotes around the id rather than double. Not a stylistic preference: this
            // message quotes a raw stored id, and nesting one pair of quotes inside another reads
            // worse than the single pair does. The extractor decodes `\"` correctly (iteration 95
            // fixed it — before that a message id containing a quote, or a newline, was recorded
            // with the escape still in it and could never be looked up).
            tr_args(
                "Unknown profile '{id}'; running as Standard. The stored id is kept.",
                &[("id", &raw)],
            ),
        );
    }
}

/// The label a blocked-surface notice names.
fn surface_label(surface: SidebarSurface) -> &'static str {
    match surface {
        SidebarSurface::FilesTree => tr("The file tree"),
        SidebarSurface::FlatFiles => tr("The file list"),
        SidebarSurface::GitChanges => tr("Git changes"),
        SidebarSurface::GlobalSearch => tr("Vault search"),
        SidebarSurface::ReadAloud => tr("Read Aloud"),
    }
}
