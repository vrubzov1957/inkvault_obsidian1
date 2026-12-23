use gpui::actions;

actions!(
    inkvault,
    [
        OpenVault,
        ToggleSidebar,
        ToggleEditorFocus,
        NewNote,
        NewFolder,
        SaveNote,
        CloseTab,
        NextTab,
        PreviousTab,
        RenameSelected,
        QuickOpen,
        SearchAll,
        FindInFile,
        ToggleFindReplace,
        OpenLink,
        OpenSettings,
        // The application menu's About (iteration 104, item 2). One action for both platforms: the
        // menu item is native on macOS, and the same window is reachable from Settings everywhere.
        AboutInkVault,
        OpenVaultManager,
        // The Dock menu's recent vaults (iteration 109, item 8). Three unit actions rather than one
        // action with an index payload: a GPUI payload action needs `Deserialize` + `JsonSchema`
        // and a `build` that parses JSON, while a menu item only needs a type to dispatch. Three
        // slots is what the Dock shows without a submenu of its own.
        OpenRecentVault1,
        OpenRecentVault2,
        OpenRecentVault3,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        Undo,
        Redo,
        Cut,
        Copy,
        Paste,
        PastePlainText,
        SelectAll,
        ToggleBold,
        ToggleItalic,
        ToggleStrikethrough,
        ToggleInlineCode,
        ToggleCodeBlock,
        ToggleHeading1,
        ToggleHeading2,
        ToggleHeading3,
        InsertSeparator,
        InsertMarkdownLink,
        ToggleReadAloud,
        ToggleReadAloudPanel,
        ReadAloudPrevious,
        ReadAloudNext,
        ReadAloudPreviousParagraph,
        ReadAloudNextParagraph,
        StopReadAloud,
        ToggleReadAloudFollow,
        // The three shell profiles (ADR-0094). One action per profile rather than one action with
        // a payload: a unit action is what `KeyBinding::new` binds and what the menu row dispatches,
        // and the profile order in `ShellProfile::ALL` is a layout fact, not something a keymap
        // entry should carry. The chords are the profile initials under all three modifiers -- the
        // two-modifier spelling was consumed by the OS on `N` -- see `keymap.rs` for the reasoning.
        SelectStandardProfile,
        SelectCodeProfile,
        SelectNotesProfile,
        // The correction popup's two keys. They are declared here and bound in `keymap.rs` under the
        // `SpellingPopup` context, which the editor only carries while a proposal is on screen —
        // so in every other state these chords mean exactly what they meant before (handbook §11.3).
        SpellingAccept,
        SpellingDismiss,
        KeepMine,
        ReloadDisk,
        SaveCopy,
        // The encrypted vault's own command (handbook §7.3 and §11.4). It is a domain command —
        // flush, stop the watchers, release the container — and not a screen transition, so it is
        // dispatched like any other action and the workspace decides whether it is applicable.
        LockVault,
    ]
);
