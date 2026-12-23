use crate::commands::{
    AboutInkVault, FindInFile, InsertMarkdownLink, InsertSeparator, LockVault, OpenLink,
    OpenSettings, OpenVaultManager, ToggleEditorFocus, ZoomIn, ZoomOut, ZoomReset,
};
use crate::i18n::tr;
use gpui::{App, Menu, MenuItem, SystemMenuType};

/// Install InkVault's native application menus through GPUI rather than relying on whichever
/// process last owned the macOS menu bar. Menu actions are routed to the focused GPUI window.
pub fn install(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "InkVault".into(),
            disabled: false,
            items: vec![
                // First, where macOS puts it: About, then Settings, then the rest (iteration 104,
                // item 2). The item opens InkVault's own About window rather than AppKit's standard
                // panel, because the version, the build profile and the commit are ours to know.
                MenuItem::action(tr("About InkVault"), AboutInkVault),
                MenuItem::separator(),
                MenuItem::action(tr("Settings…"), OpenSettings),
                MenuItem::action(tr("Vault Manager…"), OpenVaultManager),
                // Lock is a vault command, so it lives in the vault menu next to the manager. The
                // row is always installed and the workspace answers it with a short notice for a
                // plain vault: the menu is built once at startup, long before any vault is open.
                MenuItem::action(tr("Lock Vault"), LockVault),
                MenuItem::separator(),
                MenuItem::os_submenu(tr("Services"), SystemMenuType::Services),
            ],
        },
        Menu {
            name: tr("Edit").into(),
            disabled: false,
            items: vec![
                MenuItem::action(tr("Find in Note"), FindInFile),
                MenuItem::action(tr("Open Link"), OpenLink),
                MenuItem::separator(),
                // The chord alone would be undiscoverable: `Cmd+Alt+H` is not guessable and the
                // command has no toolbar button, so the menu is where a writer finds it.
                MenuItem::action(tr("Insert Separator"), InsertSeparator),
                MenuItem::action(tr("Insert Markdown Link"), InsertMarkdownLink),
            ],
        },
        Menu {
            name: tr("View").into(),
            disabled: false,
            items: vec![
                MenuItem::action(tr("Focus Editor"), ToggleEditorFocus),
                MenuItem::separator(),
                MenuItem::action(tr("Zoom In"), ZoomIn),
                MenuItem::action(tr("Zoom Out"), ZoomOut),
                MenuItem::action(tr("Actual Size"), ZoomReset),
            ],
        },
    ]);
}
