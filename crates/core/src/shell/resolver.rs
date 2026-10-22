//! The pure resolver: ordinary preferences + profile + focus state -> [`EffectiveShell`].
//!
//! One function, one table, no I/O. Every renderer reads the answer; no renderer re-derives it. That
//! is the whole reason this is a value rather than a set of `if profile == …` branches: a rule that
//! lives in the resolver can be table-tested, and a rule that lives in a renderer cannot.

use crate::session::{AppSettings, MinimapMode, VaultSession};

use super::profile::{
    PersistedShellProfile, ShellKey, ShellProfile, ShellSoftOverrides, SidebarSurface,
    key_is_locked,
};

/// The five fixed sidebar surfaces, as a byte mask, so the policy needs no collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllowedSidebarSurfaces(u8);

impl AllowedSidebarSurfaces {
    /// Nothing temporary may open.
    pub const NONE: Self = Self(0);
    /// The Git changes panel.
    pub const GIT: u8 = 1 << 0;
    /// The vault-wide search results.
    pub const GLOBAL_SEARCH: u8 = 1 << 1;
    /// The Read Aloud panel.
    pub const READ_ALOUD: u8 = 1 << 2;
    /// Every temporary surface.
    pub const ALL: Self = Self(Self::GIT | Self::GLOBAL_SEARCH | Self::READ_ALOUD);

    /// Whether this flag is allowed.
    #[must_use]
    pub fn contains(self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    /// A set holding exactly one flag.
    #[must_use]
    pub const fn only(flag: u8) -> Self {
        Self(flag)
    }

    /// Allow one more surface.
    pub fn insert(&mut self, flag: u8) {
        self.0 |= flag;
    }

    /// The flag that names `surface`, if it is a temporary one.
    #[must_use]
    pub fn flag_for(surface: SidebarSurface) -> Option<u8> {
        match surface {
            SidebarSurface::GitChanges => Some(Self::GIT),
            SidebarSurface::GlobalSearch => Some(Self::GLOBAL_SEARCH),
            SidebarSurface::ReadAloud => Some(Self::READ_ALOUD),
            SidebarSurface::FilesTree | SidebarSurface::FlatFiles => None,
        }
    }
}

/// Which file surface the sidebar shows, and whether the profile pinned it.
///
/// The lock pins the **file list**, not the panel: `Code` may still open Git temporarily, and
/// closing it returns to this default. That is why "FlatFiles is locked" and "Git is reachable" are
/// not a contradiction — they are two different rows (`FileSurface` and
/// [`EffectiveShell::allowed_temporary_surfaces`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileSurfacePolicy {
    /// Whether the profile owns the choice.
    pub locked: bool,
    /// The surface to show when the runtime panel is not an allowed temporary one.
    pub default: SidebarSurface,
}

/// Everything the shell needs to compose itself for one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectiveShell {
    pub profile: ShellProfile,
    pub vault_selector_visible: bool,
    pub app_menu_visible: bool,
    pub document_controls_visible: bool,
    pub tabs_visible: bool,
    pub sidebar_visible: bool,
    pub file_surface: FileSurfacePolicy,
    pub sidebar_filter_visible: bool,
    pub sidebar_actions_visible: bool,
    pub status_bar_visible: bool,
    pub status_readouts_visible: bool,
    pub right_pane_visible: bool,
    pub minimap_mode: MinimapMode,
    pub line_numbers_visible: bool,
    pub flat_two_line: bool,
    pub follow_active_file: bool,
    pub spellcheck: bool,
    pub correction_popup: bool,
    /// Whether the hover card over a file row may appear (iteration 79, item 10).
    ///
    /// A composed value like the two spelling rows: `begin_file_tooltip` is the only reader, so a
    /// profile that proposes "off" cannot be bypassed by a surface that forgot to ask.
    pub file_tooltips: bool,
    pub allowed_temporary_surfaces: AllowedSidebarSurfaces,
}

impl EffectiveShell {
    /// The surface the sidebar must actually paint, given the panel the window is holding.
    ///
    /// A temporary surface is shown when the policy allows it; a file surface is shown as the
    /// runtime chose when the profile left it free, and as the profile's default when it did not.
    #[must_use]
    pub fn resolved_surface(&self, runtime: SidebarSurface) -> SidebarSurface {
        match AllowedSidebarSurfaces::flag_for(runtime) {
            Some(flag) if self.allowed_temporary_surfaces.contains(flag) => runtime,
            Some(_) => self.file_surface.default,
            None => {
                if self.file_surface.locked {
                    self.file_surface.default
                } else {
                    runtime
                }
            }
        }
    }

    /// Whether a hard-locked row may be changed under this shell.
    #[must_use]
    pub fn is_locked(&self, key: ShellKey) -> bool {
        key_is_locked(self.profile, key)
    }
}

/// The inputs the resolver reads. Borrowed rather than cloned: this runs once per input change and
/// once before each shell render.
#[derive(Clone, Copy, Debug)]
pub struct ShellInput<'a> {
    /// The id exactly as the vault stored it. Borrowed, so the whole input stays `Copy`.
    pub profile: &'a PersistedShellProfile,
    /// Ordinary application preferences.
    pub base: &'a AppSettings,
    /// The vault's soft overrides for the two spelling rows.
    pub soft_overrides: ShellSoftOverrides,
    /// Per-vault session, which carries the follow preference.
    pub session: &'a VaultSession,
    /// The sidebar panel the window is holding right now.
    pub runtime_surface: SidebarSurface,
    /// Whether the sidebar is composed at all, as the reader last left it.
    ///
    /// A separate input from `base.sidebar_visible` on purpose: the window keeps its own field
    /// (`AppModel::sidebar_visible`) and mirrors it into the preference, and the resolver has to read
    /// the same authority the toggle writes. It is the *base* value — a profile may force the sidebar
    /// visible without touching it, and exiting the profile restores whatever this said.
    pub base_sidebar_visible: bool,
    /// The managed Temporary-files workspace, which has no profile semantics.
    pub temporary_workspace: bool,
    /// Whether the editor-focus overlay is active.
    pub focus_active: bool,
}

/// Resolve the effective shell. Pure and deterministic.
#[must_use]
pub fn resolve(input: ShellInput<'_>) -> EffectiveShell {
    let profile = if input.temporary_workspace {
        // A managed Temporary-files workspace has no profile: its paths are virtual and its
        // composition is fixed, so it opens in Standard and the profile id is not consulted.
        ShellProfile::Standard
    } else {
        input.profile.effective()
    };
    let base = input.base;
    let soft = input.soft_overrides;

    let mut shell = match profile {
        ShellProfile::Standard => EffectiveShell {
            profile,
            vault_selector_visible: true,
            app_menu_visible: true,
            document_controls_visible: true,
            tabs_visible: base.show_tabs,
            sidebar_visible: input.base_sidebar_visible,
            file_surface: FileSurfacePolicy {
                locked: false,
                default: if input.runtime_surface == SidebarSurface::FilesTree {
                    SidebarSurface::FilesTree
                } else {
                    SidebarSurface::FlatFiles
                },
            },
            // The three chrome rows the Standard profile leaves free. Before iteration 80 they were
            // hard-coded `true` here, which made their Settings switches inert: the row was Free in
            // the policy table but no value the reader chose could reach the answer. Now they read
            // the same preferences the Settings rows write.
            sidebar_filter_visible: base.name_filters_visible,
            sidebar_actions_visible: base.sidebar_actions_visible,
            status_bar_visible: base.status_bar_visible,
            status_readouts_visible: base.show_status_bar,
            right_pane_visible: base.right_pane_visible,
            minimap_mode: base.minimap_mode,
            line_numbers_visible: base.show_line_numbers,
            flat_two_line: base.flat_list_two_line,
            follow_active_file: input.session.sidebar_follow_active_file,
            spellcheck: soft.spellcheck.unwrap_or(base.spellcheck),
            correction_popup: soft
                .correction_popup
                .unwrap_or(base.spelling_autocorrect_popup),
            // On unless the reader turned it off. The card is the ordinary way to learn a file's
            // size and modification time, so "absent" must mean "present" here.
            file_tooltips: soft.file_tooltips.unwrap_or(true),
            allowed_temporary_surfaces: AllowedSidebarSurfaces::ALL,
        },
        ShellProfile::Code => EffectiveShell {
            profile,
            // The vault switcher and the document controls are the "where am I / what can I do to
            // this file" cluster; a minimal editing shell keeps neither. The `⋯` menu stays, because
            // it is the way back to Settings and out of the profile.
            vault_selector_visible: false,
            app_menu_visible: true,
            document_controls_visible: false,
            // Tabs and the bottom bar stay the reader's own choice: the request named no canonical
            // arrangement for them, and inventing one would be an unrequested constraint.
            tabs_visible: base.show_tabs,
            sidebar_visible: true,
            file_surface: FileSurfacePolicy {
                locked: true,
                default: SidebarSurface::FlatFiles,
            },
            sidebar_filter_visible: false,
            sidebar_actions_visible: false,
            status_bar_visible: true,
            status_readouts_visible: base.show_status_bar,
            right_pane_visible: false,
            minimap_mode: MinimapMode::Auto,
            line_numbers_visible: true,
            flat_two_line: base.flat_list_two_line,
            follow_active_file: input.session.sidebar_follow_active_file,
            // Both spelling rows are *soft*: the profile proposes "off" and the reader may turn
            // either back on without leaving the profile.
            spellcheck: soft.spellcheck.unwrap_or(false),
            correction_popup: soft.correction_popup.unwrap_or(false),
            // A code shell reads filenames; the hover card covers the row under the pointer, which
            // is the same reason the spelling rows are off here. Soft, so the reader may ask for it.
            file_tooltips: soft.file_tooltips.unwrap_or(false),
            // Git is the one temporary surface a code shell needs — a change you are reviewing is
            // part of editing — and it returns to Flat when it closes.
            allowed_temporary_surfaces: AllowedSidebarSurfaces::only(AllowedSidebarSurfaces::GIT),
        },
        ShellProfile::Notes => EffectiveShell {
            profile,
            vault_selector_visible: false,
            app_menu_visible: true,
            document_controls_visible: false,
            tabs_visible: false,
            sidebar_visible: true,
            file_surface: FileSurfacePolicy {
                locked: true,
                default: SidebarSurface::FlatFiles,
            },
            // The name filter stays: it is the search entry of a note list, and it is not the
            // full-text search the request asked to keep out of the minimal shells.
            sidebar_filter_visible: true,
            sidebar_actions_visible: false,
            status_bar_visible: false,
            status_readouts_visible: false,
            right_pane_visible: false,
            minimap_mode: MinimapMode::Off,
            line_numbers_visible: false,
            flat_two_line: true,
            // Effective on: a note list that does not follow the note being read makes the reader
            // hunt for it. Manual scrolling still suspends it (the session keeps that behaviour).
            follow_active_file: true,
            spellcheck: soft.spellcheck.unwrap_or(true),
            correction_popup: soft.correction_popup.unwrap_or(true),
            // Off: a note list is read by skimming titles, and a card that follows the pointer is
            // the one piece of chrome this profile exists to remove. Soft, so it can come back.
            file_tooltips: soft.file_tooltips.unwrap_or(false),
            // Nothing temporary: Git, the vault switcher and the tree are all reachable after
            // exiting to Standard, and a blocked request says so rather than opening a panel.
            allowed_temporary_surfaces: AllowedSidebarSurfaces::NONE,
        },
    };

    // The managed Temporary-files workspace paints a one-line file list (iteration 93, item 4).
    // Its rows are mirrors of external files whose names are the reader's only handle on them, and a
    // two-line row buys a preview of content that is not the vault's own. This is a composition rule
    // rather than a default because the workspace has no profile to hold a default — the same reason
    // `profile` above ignores the stored id there.
    if input.temporary_workspace {
        shell.flat_two_line = false;
    }

    // The focus overlay is a composition layer *above* the profile, exactly as it is above the
    // ordinary preferences. It hides chrome for as long as it is active and gives the profile back
    // on exit, which is why it writes nothing: a profile that forced the sidebar visible and a
    // focus mode that hid it are not in conflict, they are two layers of the same picture.
    if input.focus_active {
        shell.sidebar_visible = false;
        shell.tabs_visible = false;
        shell.status_bar_visible = false;
        shell.right_pane_visible = false;
    }

    shell
}
