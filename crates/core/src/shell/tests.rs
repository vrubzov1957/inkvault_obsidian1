//! The shell policy, as tables.
//!
//! Two kinds of assertion live here and they are deliberately different. The **matrix** tests state
//! what each profile resolves to, row by row, so a rule change has to change a line of the table
//! rather than sneak past a `!=` on a whole struct. The **serde** tests state what happens to a
//! profile id this build does not know, which is the one behaviour that can destroy a reader's
//! choice if it is wrong.

use crate::{
    session::{AppSettings, MinimapMode, VaultSession},
    shell::{
        AllowedSidebarSurfaces, KeyPolicy, PersistedShellProfile, PrefValue, ShellInput, ShellKey,
        ShellProfile, ShellSoftOverrides, SidebarSurface, key_is_locked, key_is_soft, key_policy,
        resolve,
    },
    vault::VaultPresentationSettings,
};

/// Every key resolves to an explicitly stated policy for every profile, so a key added without a
/// decision fails here rather than defaulting to "free".
#[test]
fn the_policy_table_covers_every_profile_and_every_key() {
    use KeyPolicy::{Free, Locked, Soft};
    use ShellProfile::{Code, Notes, Standard};
    let expected: [[KeyPolicy; 3]; 18] = [
        //                                   Standard  Code     Notes
        /* VaultSelector     */
        [Free, Locked, Locked],
        /* AppMenu           */ [Free, Locked, Locked],
        /* DocumentControls  */ [Free, Locked, Locked],
        /* Tabs              */ [Free, Free, Locked],
        /* SidebarVisible    */ [Free, Locked, Locked],
        /* FileSurface       */ [Free, Locked, Locked],
        /* SidebarFilter     */ [Free, Locked, Free],
        /* SidebarActions    */ [Free, Locked, Locked],
        /* StatusBar         */ [Free, Free, Locked],
        /* StatusReadouts    */ [Free, Free, Locked],
        /* RightPane         */ [Free, Locked, Locked],
        /* Minimap           */ [Free, Locked, Locked],
        /* LineNumbers       */ [Free, Locked, Locked],
        /* FlatTwoLine       */ [Free, Free, Locked],
        /* FollowActiveFile  */ [Free, Free, Free],
        /* Spellcheck        */ [Free, Soft, Soft],
        /* CorrectionPopup   */ [Free, Soft, Soft],
        /* FileTooltips      */ [Soft, Soft, Soft],
    ];
    for (row, key) in ShellKey::ALL.into_iter().enumerate() {
        for (column, profile) in [Standard, Code, Notes].into_iter().enumerate() {
            assert_eq!(
                key_policy(profile, key),
                expected[row][column],
                "{} under {}",
                key.label(),
                profile.label()
            );
        }
    }
    // The two derived questions agree with the table they are derived from.
    for profile in ShellProfile::ALL {
        for key in ShellKey::ALL {
            let policy = key_policy(profile, key);
            assert_eq!(key_is_locked(profile, key), policy == Locked);
            assert_eq!(key_is_soft(profile, key), policy == Soft);
        }
    }
    // A row is never both.
    for profile in ShellProfile::ALL {
        for key in ShellKey::ALL {
            assert!(!(key_is_locked(profile, key) && key_is_soft(profile, key)));
        }
    }
}

/// Standard is the ordinary shell: every row reads the ordinary preference and nothing is pinned.
#[test]
fn standard_reads_the_ordinary_preferences_and_locks_nothing() {
    let settings = AppSettings {
        show_tabs: false,
        show_status_bar: false,
        name_filters_visible: false,
        sidebar_actions_visible: false,
        status_bar_visible: false,
        right_pane_visible: true,
        minimap_mode: MinimapMode::Always,
        show_line_numbers: false,
        flat_list_two_line: true,
        spellcheck: true,
        spelling_autocorrect_popup: false,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Standard),
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FilesTree,
        base_sidebar_visible: false,
        temporary_workspace: false,
        focus_active: false,
    });
    assert_eq!(shell.profile, ShellProfile::Standard);
    assert!(shell.vault_selector_visible);
    assert!(shell.app_menu_visible);
    assert!(shell.document_controls_visible);
    assert!(!shell.tabs_visible);
    // The base sidebar preference is read, and the profile does not touch it.
    assert!(!shell.sidebar_visible);
    assert!(!shell.file_surface.locked);
    assert_eq!(shell.file_surface.default, SidebarSurface::FilesTree);
    // The three chrome rows are the reader's own under Standard (iteration 80, item 4): each reads
    // the preference it is named for, rather than a hard-coded `true` that made its switch inert.
    assert!(!shell.sidebar_filter_visible);
    assert!(!shell.sidebar_actions_visible);
    assert!(!shell.status_bar_visible);
    assert!(!shell.status_readouts_visible);
    assert!(shell.right_pane_visible);
    assert_eq!(shell.minimap_mode, MinimapMode::Always);
    assert!(!shell.line_numbers_visible);
    assert!(shell.flat_two_line);
    assert!(shell.spellcheck);
    assert!(!shell.correction_popup);
    assert!(!shell.follow_active_file);
    // The hover card is soft here: the profile proposes "on", the reader may say otherwise.
    assert!(shell.file_tooltips);
    assert!(
        shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::GIT)
    );
    assert!(
        shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::GLOBAL_SEARCH)
    );
    assert!(
        shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::READ_ALOUD)
    );
    for key in ShellKey::ALL {
        assert!(!shell.is_locked(key), "{} must be free", key.label());
    }
}

/// Code pins the composition an editing shell needs and lets the rest through.
#[test]
fn code_pins_the_editing_shell_and_leaves_tabs_and_the_bar_free() {
    let settings = AppSettings {
        show_tabs: false,
        show_status_bar: false,
        right_pane_visible: true,
        minimap_mode: MinimapMode::Off,
        show_line_numbers: false,
        flat_list_two_line: true,
        spellcheck: true,
        spelling_autocorrect_popup: true,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings::default();
    let mut session = VaultSession::default();
    session.sidebar_follow_active_file = true;
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Code),
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FilesTree,
        base_sidebar_visible: false,
        temporary_workspace: false,
        focus_active: false,
    });
    assert_eq!(shell.profile, ShellProfile::Code);
    assert!(!shell.vault_selector_visible);
    assert!(shell.app_menu_visible);
    assert!(!shell.document_controls_visible);
    // Tabs and the bottom bar keep the reader's own choice rather than a canonical arrangement.
    assert!(!shell.tabs_visible);
    assert!(shell.status_bar_visible);
    assert!(!shell.status_readouts_visible);
    // The sidebar is composed even though the base preference hid it.
    assert!(shell.sidebar_visible);
    assert!(shell.file_surface.locked);
    assert_eq!(shell.file_surface.default, SidebarSurface::FlatFiles);
    assert!(!shell.sidebar_filter_visible);
    assert!(!shell.sidebar_actions_visible);
    assert!(!shell.right_pane_visible);
    assert_eq!(shell.minimap_mode, MinimapMode::Auto);
    assert!(shell.line_numbers_visible);
    // Left free by this profile.
    assert!(shell.flat_two_line);
    assert!(shell.follow_active_file);
    // Both spelling rows are soft, and with no override the profile's "off" applies.
    assert!(!shell.spellcheck);
    assert!(!shell.correction_popup);
    // The hover card follows them: a code shell reads filenames, not cards.
    assert!(!shell.file_tooltips);
    // Git is the one temporary surface, and only that one.
    assert!(
        shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::GIT)
    );
    assert!(
        !shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::GLOBAL_SEARCH)
    );
    assert!(
        !shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::READ_ALOUD)
    );
}

/// Notes is the list-and-editor shell: the bar is gone, the list is two-line and follows, and no
/// temporary surface is reachable.
#[test]
fn notes_hides_the_bar_and_allows_no_temporary_surface() {
    let settings = AppSettings {
        show_tabs: true,
        show_status_bar: true,
        right_pane_visible: true,
        minimap_mode: MinimapMode::Always,
        show_line_numbers: true,
        flat_list_two_line: false,
        spellcheck: false,
        spelling_autocorrect_popup: false,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Notes),
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::GitChanges,
        base_sidebar_visible: false,
        temporary_workspace: false,
        focus_active: false,
    });
    assert_eq!(shell.profile, ShellProfile::Notes);
    assert!(!shell.vault_selector_visible);
    assert!(shell.app_menu_visible);
    assert!(!shell.document_controls_visible);
    assert!(!shell.tabs_visible);
    assert!(shell.sidebar_visible);
    assert_eq!(shell.file_surface.default, SidebarSurface::FlatFiles);
    // The name filter is the one search entry a note list keeps.
    assert!(shell.sidebar_filter_visible);
    assert!(!shell.sidebar_actions_visible);
    assert!(!shell.status_bar_visible);
    assert!(!shell.status_readouts_visible);
    assert!(!shell.right_pane_visible);
    assert_eq!(shell.minimap_mode, MinimapMode::Off);
    assert!(!shell.line_numbers_visible);
    assert!(shell.flat_two_line);
    assert!(shell.follow_active_file);
    // Soft defaults are "on" here, so a reader who had them off sees them on.
    assert!(shell.spellcheck);
    assert!(shell.correction_popup);
    // The hover card is the exception: a note list is skimmed by title.
    assert!(!shell.file_tooltips);
    assert!(
        !shell
            .allowed_temporary_surfaces
            .contains(AllowedSidebarSurfaces::GIT)
    );
    assert_eq!(
        shell.allowed_temporary_surfaces,
        AllowedSidebarSurfaces::NONE
    );
    // Git was the runtime panel, and the profile does not allow it: the file list is shown instead.
    assert_eq!(
        shell.resolved_surface(SidebarSurface::GitChanges),
        SidebarSurface::FlatFiles
    );
}

/// An explicit soft override beats the profile's default and is shared by both profiles.
#[test]
fn a_soft_override_beats_the_profile_default_in_both_profiles() {
    let settings = AppSettings {
        spellcheck: false,
        spelling_autocorrect_popup: false,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings {
        shell_soft_overrides: ShellSoftOverrides {
            spellcheck: Some(true),
            correction_popup: None,
            file_tooltips: Some(true),
        },
        ..VaultPresentationSettings::default()
    };
    let session = VaultSession::default();
    for profile in [ShellProfile::Code, ShellProfile::Notes] {
        let shell = resolve(ShellInput {
            profile: &PersistedShellProfile::Known(profile),
            base: &settings,
            soft_overrides: presentation.shell_soft_overrides,
            session: &session,
            runtime_surface: SidebarSurface::FlatFiles,
            base_sidebar_visible: true,
            temporary_workspace: false,
            focus_active: false,
        });
        // The explicit override wins over both profiles' defaults.
        assert!(
            shell.spellcheck,
            "override must win under {}",
            profile.label()
        );
        // So does the override on the hover card, whose own default is "off" in both profiles.
        assert!(
            shell.file_tooltips,
            "the hover-card override must win under {}",
            profile.label()
        );
        // No override for the second row, so each profile's own default decides.
        assert_eq!(
            shell.correction_popup,
            profile == ShellProfile::Notes,
            "profile default must decide the un-overridden row under {}",
            profile.label()
        );
    }
}

/// Standard has no profile default for the soft rows, so an override — or, failing that, the
/// ordinary preference — decides.
#[test]
fn standard_uses_the_override_then_the_ordinary_value() {
    let settings = AppSettings {
        spellcheck: true,
        spelling_autocorrect_popup: true,
        ..AppSettings::default()
    };
    let session = VaultSession::default();
    let without = VaultPresentationSettings::default();
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Standard),
        base: &settings,
        soft_overrides: without.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FlatFiles,
        base_sidebar_visible: true,
        temporary_workspace: false,
        focus_active: false,
    });
    assert!(shell.spellcheck);
    assert!(shell.correction_popup);
    assert!(shell.file_tooltips);

    let with = VaultPresentationSettings {
        shell_soft_overrides: ShellSoftOverrides {
            spellcheck: Some(false),
            correction_popup: Some(false),
            file_tooltips: Some(false),
        },
        ..VaultPresentationSettings::default()
    };
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Standard),
        base: &settings,
        soft_overrides: with.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FlatFiles,
        base_sidebar_visible: true,
        temporary_workspace: false,
        focus_active: false,
    });
    assert!(!shell.spellcheck);
    assert!(!shell.correction_popup);
    assert!(!shell.file_tooltips);
}

/// A missing or unknown id runs as Standard, and the raw id is preserved so it can be written back.
#[test]
fn a_missing_or_unknown_id_runs_as_standard_without_being_replaced() {
    let settings = AppSettings::default();
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    for profile in [
        PersistedShellProfile::Missing,
        PersistedShellProfile::Unknown("zen".to_owned()),
    ] {
        let raw = profile.raw_id().map(str::to_owned);
        let shell = resolve(ShellInput {
            profile: &profile,
            base: &settings,
            soft_overrides: presentation.shell_soft_overrides,
            session: &session,
            runtime_surface: SidebarSurface::FilesTree,
            base_sidebar_visible: true,
            temporary_workspace: false,
            focus_active: false,
        });
        assert_eq!(shell.profile, ShellProfile::Standard);
        assert_eq!(profile.effective(), ShellProfile::Standard);
        assert!(!profile.is_known());
        assert_eq!(profile.raw_id().map(str::to_owned), raw);
    }
    assert_eq!(PersistedShellProfile::Missing.raw_id(), None);
    assert_eq!(
        PersistedShellProfile::Unknown("zen".to_owned()).raw_id(),
        Some("zen")
    );
    assert_eq!(
        PersistedShellProfile::Known(ShellProfile::Notes).raw_id(),
        Some("notes")
    );
    assert!(PersistedShellProfile::Known(ShellProfile::Code).is_known());
}

/// The serde contract: missing and `null` are the same absence, known ids parse, any other string
/// survives verbatim, and a non-string is an error rather than a reinterpretation.
#[test]
fn profile_id_serde_separates_absence_from_an_unknown_string() {
    // Missing field / explicit null both mean "nothing was stored".
    assert_eq!(
        serde_json::from_str::<PersistedShellProfile>("null").unwrap(),
        PersistedShellProfile::Missing
    );
    assert_eq!(
        serde_json::from_str::<Option<PersistedShellProfile>>("null")
            .unwrap()
            .unwrap_or_default(),
        PersistedShellProfile::Missing
    );
    // The known ids, in both directions.
    for profile in ShellProfile::ALL {
        let json = serde_json::to_string(&PersistedShellProfile::Known(profile)).unwrap();
        assert_eq!(json, format!("\"{}\"", profile.id()));
        assert_eq!(
            serde_json::from_str::<PersistedShellProfile>(&json).unwrap(),
            PersistedShellProfile::Known(profile)
        );
        assert_eq!(ShellProfile::from_id(profile.id()), Some(profile));
    }
    // An unknown string is kept exactly, and it is not the same value as an absent id.
    let unknown: PersistedShellProfile = serde_json::from_str(r#""zen-mode""#).unwrap();
    assert_eq!(
        unknown,
        PersistedShellProfile::Unknown("zen-mode".to_owned())
    );
    assert_eq!(serde_json::to_string(&unknown).unwrap(), r#""zen-mode""#);
    assert_ne!(unknown, PersistedShellProfile::Missing);
    // Case matters: only the exact lowercase ids are known.
    assert_eq!(
        serde_json::from_str::<PersistedShellProfile>(r#""Code""#).unwrap(),
        PersistedShellProfile::Unknown("Code".to_owned())
    );
    assert_eq!(
        serde_json::from_str::<PersistedShellProfile>(r#""""#).unwrap(),
        PersistedShellProfile::Unknown(String::new())
    );
    // A non-string is a load error, not a silent Standard.
    assert!(serde_json::from_str::<PersistedShellProfile>("7").is_err());
    assert!(serde_json::from_str::<PersistedShellProfile>("true").is_err());
    assert!(serde_json::from_str::<PersistedShellProfile>("{}").is_err());
}

/// The round trip through the raw field the vault actually stores.
#[test]
fn the_raw_field_round_trips_every_identity() {
    for profile in [
        PersistedShellProfile::Missing,
        PersistedShellProfile::Known(ShellProfile::Standard),
        PersistedShellProfile::Known(ShellProfile::Code),
        PersistedShellProfile::Known(ShellProfile::Notes),
        PersistedShellProfile::Unknown("zen".to_owned()),
    ] {
        let raw = profile.to_serialized();
        assert_eq!(
            PersistedShellProfile::from_serialized(raw.as_deref()),
            profile,
            "round trip through {raw:?}"
        );
    }
}

/// The focus overlay composes *above* the profile: it hides chrome for as long as it is on, and the
/// profile is unchanged underneath.
#[test]
fn focus_hides_the_shell_without_changing_the_profile() {
    let settings = AppSettings::default();
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    for profile in ShellProfile::ALL {
        let base = ShellInput {
            profile: &PersistedShellProfile::Known(profile),
            base: &settings,
            soft_overrides: presentation.shell_soft_overrides,
            session: &session,
            runtime_surface: SidebarSurface::FlatFiles,
            base_sidebar_visible: true,
            temporary_workspace: false,
            focus_active: false,
        };
        let focused = resolve(ShellInput {
            focus_active: true,
            ..base
        });
        let plain = resolve(base);
        assert_eq!(focused.profile, plain.profile);
        assert!(!focused.sidebar_visible, "{}", profile.label());
        assert!(!focused.tabs_visible, "{}", profile.label());
        assert!(!focused.status_bar_visible, "{}", profile.label());
        assert!(!focused.right_pane_visible, "{}", profile.label());
        // Everything the profile owns is untouched by the overlay.
        assert_eq!(focused.file_surface, plain.file_surface);
        assert_eq!(focused.sidebar_filter_visible, plain.sidebar_filter_visible);
        assert_eq!(focused.minimap_mode, plain.minimap_mode);
        assert_eq!(focused.line_numbers_visible, plain.line_numbers_visible);
        assert_eq!(focused.spellcheck, plain.spellcheck);
    }
}

/// The managed Temporary-files workspace runs as Standard whatever the vault stored, and locks
/// nothing, so its composition can never be pinned by a profile it does not have.
#[test]
fn the_temporary_workspace_forces_standard() {
    let settings = AppSettings {
        show_tabs: true,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings {
        shell_profile: Some("notes".to_owned()),
        ..VaultPresentationSettings::default()
    };
    let session = VaultSession::default();
    let stored = presentation.shell_profile();
    let shell = resolve(ShellInput {
        profile: &stored,
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FilesTree,
        base_sidebar_visible: true,
        temporary_workspace: true,
        focus_active: false,
    });
    assert_eq!(shell.profile, ShellProfile::Standard);
    assert!(shell.status_bar_visible);
    assert!(shell.tabs_visible);
    assert!(shell.vault_selector_visible);
    assert!(!shell.file_surface.locked);
    for key in ShellKey::ALL {
        assert!(!shell.is_locked(key), "{} must not be locked", key.label());
    }
}

/// The Temporary-files workspace's file list is one line per file, whatever the stored preference
/// says (iteration 93, item 4). Its rows are mirrors of external files, and the name is the only
/// thing about them the reader owns; a second line would preview content that is not vault content.
#[test]
fn the_temporary_workspace_paints_a_one_line_file_list() {
    let settings = AppSettings {
        flat_list_two_line: true,
        ..AppSettings::default()
    };
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    let shell = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Standard),
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FlatFiles,
        base_sidebar_visible: true,
        temporary_workspace: true,
        focus_active: false,
    });
    assert!(
        !shell.flat_two_line,
        "the Temporary-files list is one line per file, whatever the preference says"
    );
    // An ordinary vault still reads its own preference: the rule is about the workspace, not a
    // second default that would silently override the reader everywhere.
    let ordinary = resolve(ShellInput {
        profile: &PersistedShellProfile::Known(ShellProfile::Standard),
        base: &settings,
        soft_overrides: presentation.shell_soft_overrides,
        session: &session,
        runtime_surface: SidebarSurface::FlatFiles,
        base_sidebar_visible: true,
        temporary_workspace: false,
        focus_active: false,
    });
    assert!(ordinary.flat_two_line);
}

/// The file surface lock pins the file list and not the panel: a free profile follows the runtime
/// choice, a locked one returns to its default, and an allowed temporary surface is shown as it is.
#[test]
fn the_resolved_surface_separates_the_file_lock_from_temporary_panels() {
    let settings = AppSettings::default();
    let presentation = VaultPresentationSettings::default();
    let session = VaultSession::default();
    let shell_for = |profile: ShellProfile| {
        resolve(ShellInput {
            profile: &PersistedShellProfile::Known(profile),
            base: &settings,
            soft_overrides: presentation.shell_soft_overrides,
            session: &session,
            runtime_surface: SidebarSurface::FilesTree,
            base_sidebar_visible: true,
            temporary_workspace: false,
            focus_active: false,
        })
    };
    let standard = shell_for(ShellProfile::Standard);
    // Free: the runtime choice is honoured for both file surfaces.
    assert_eq!(
        standard.resolved_surface(SidebarSurface::FilesTree),
        SidebarSurface::FilesTree
    );
    assert_eq!(
        standard.resolved_surface(SidebarSurface::FlatFiles),
        SidebarSurface::FlatFiles
    );
    assert_eq!(
        standard.resolved_surface(SidebarSurface::ReadAloud),
        SidebarSurface::ReadAloud
    );

    let code = shell_for(ShellProfile::Code);
    // Locked: the file surface is the profile's, whatever the runtime panel was.
    assert_eq!(
        code.resolved_surface(SidebarSurface::FilesTree),
        SidebarSurface::FlatFiles
    );
    // But Git is an allowed temporary surface and is shown as itself.
    assert_eq!(
        code.resolved_surface(SidebarSurface::GitChanges),
        SidebarSurface::GitChanges
    );
    // And the surfaces it does not allow fall back to the file list.
    assert_eq!(
        code.resolved_surface(SidebarSurface::GlobalSearch),
        SidebarSurface::FlatFiles
    );
    assert_eq!(
        code.resolved_surface(SidebarSurface::ReadAloud),
        SidebarSurface::FlatFiles
    );

    let notes = shell_for(ShellProfile::Notes);
    for surface in [
        SidebarSurface::FilesTree,
        SidebarSurface::GitChanges,
        SidebarSurface::GlobalSearch,
        SidebarSurface::ReadAloud,
    ] {
        assert_eq!(
            notes.resolved_surface(surface),
            SidebarSurface::FlatFiles,
            "{surface:?} must fall back to the locked file list"
        );
    }
}

/// The value a row may be set to has to match the row, and the three soft rows are the only ones an
/// override can be stored for.
#[test]
fn a_row_accepts_only_the_value_shape_it_owns() {
    assert!(ShellKey::FileSurface.accepts(PrefValue::SidebarSurface(SidebarSurface::FlatFiles)));
    assert!(!ShellKey::FileSurface.accepts(PrefValue::Bool(true)));
    assert!(!ShellKey::FileSurface.accepts(PrefValue::Minimap(MinimapMode::Auto)));
    assert!(ShellKey::Minimap.accepts(PrefValue::Minimap(MinimapMode::Auto)));
    assert!(!ShellKey::Minimap.accepts(PrefValue::Bool(true)));
    assert!(ShellKey::Tabs.accepts(PrefValue::Bool(false)));
    assert!(!ShellKey::Tabs.accepts(PrefValue::Minimap(MinimapMode::Off)));
    // The hover card is a boolean row like the two spelling ones.
    assert!(ShellKey::FileTooltips.accepts(PrefValue::Bool(false)));
    assert!(!ShellKey::FileTooltips.accepts(PrefValue::Minimap(MinimapMode::Off)));
    assert_eq!(PrefValue::Bool(true).as_bool(), Some(true));
    assert_eq!(PrefValue::Minimap(MinimapMode::Off).as_bool(), None);

    let mut overrides = ShellSoftOverrides::default();
    assert_eq!(overrides.get(ShellKey::Spellcheck), None);
    assert!(overrides.set(ShellKey::Spellcheck, true));
    assert_eq!(overrides.get(ShellKey::Spellcheck), Some(true));
    // Storing the same value again is not a change.
    assert!(!overrides.set(ShellKey::Spellcheck, true));
    assert!(overrides.set(ShellKey::Spellcheck, false));
    assert_eq!(overrides.get(ShellKey::Spellcheck), Some(false));
    assert_eq!(overrides.get(ShellKey::CorrectionPopup), None);
    // The hover card stores its own override, and one row's value never lands in another's slot.
    assert_eq!(overrides.get(ShellKey::FileTooltips), None);
    assert!(overrides.set(ShellKey::FileTooltips, false));
    assert_eq!(overrides.get(ShellKey::FileTooltips), Some(false));
    assert!(!overrides.set(ShellKey::FileTooltips, false));
    assert_eq!(overrides.get(ShellKey::Spellcheck), Some(false));
    // A hard-locked row is not a soft row and stores nothing.
    assert!(!overrides.set(ShellKey::Tabs, true));
    assert_eq!(overrides.get(ShellKey::Tabs), None);
}

/// A soft-override block written before the hover-card row existed still loads, and the absent field
/// means "no opinion" rather than "off" — otherwise an upgrade would silently disable the card for
/// every reader who had ever expressed an opinion about spelling.
#[test]
fn a_soft_override_block_written_before_the_hover_row_still_loads() {
    let old = r#"{"spellcheck":true,"correction_popup":false}"#;
    let overrides: ShellSoftOverrides = serde_json::from_str(old).unwrap();
    assert_eq!(overrides.spellcheck, Some(true));
    assert_eq!(overrides.correction_popup, Some(false));
    assert_eq!(overrides.file_tooltips, None);
    // And the round trip carries it back out under its own name.
    let json = serde_json::to_string(&ShellSoftOverrides {
        file_tooltips: Some(false),
        ..ShellSoftOverrides::default()
    })
    .unwrap();
    assert!(json.contains("\"file_tooltips\":false"), "{json}");
    let back: ShellSoftOverrides = serde_json::from_str(&json).unwrap();
    assert_eq!(back.file_tooltips, Some(false));
    assert_eq!(back.spellcheck, None);
}

/// The notice a rejected write produces names the row and the way out.
#[test]
fn a_locked_row_reports_the_profile_and_the_way_out() {
    let error = crate::shell::ShellError::LockedBy {
        profile: ShellProfile::Notes,
        key: ShellKey::Tabs,
    };
    let message = error.to_string();
    assert!(message.contains("Tabs"), "{message}");
    assert!(message.contains("Notes"), "{message}");
    assert!(message.contains("Standard"), "{message}");
}
