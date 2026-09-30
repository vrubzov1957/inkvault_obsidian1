use crate::commands::{
    FindInFile, InsertSeparator, OpenLink, OpenSettings, OpenVaultManager, ToggleEditorFocus,
    ZoomIn, ZoomOut, ZoomReset,
};
use gpui::{App, Menu, MenuItem, SystemMenuType};

/// Install InkVault's native application menus through GPUI rather than relying on whichever
/// process last owned the macOS menu bar. Menu actions are routed to the focused GPUI window.
pub fn install(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "InkVault".into(),
            items: vec![
                MenuItem::action("Settings…", OpenSettings),
                MenuItem::action("Vault Manager…", OpenVaultManager),
                MenuItem::separator(),
                MenuItem::os_submenu("Services", SystemMenuType::Services),
            ],
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::action("Find in Note", FindInFile),
                MenuItem::action("Open Link", OpenLink),
                MenuItem::separator(),
                // The chord alone would be undiscoverable: `Cmd+Alt+H` is not guessable and the
                // command has no toolbar button, so the menu is where a writer finds it.
                MenuItem::action("Insert Separator", InsertSeparator),
            ],
        },
        Menu {
            name: "View".into(),
            items: vec![
                MenuItem::action("Focus Editor", ToggleEditorFocus),
                MenuItem::separator(),
                MenuItem::action("Zoom In", ZoomIn),
                MenuItem::action("Zoom Out", ZoomOut),
                MenuItem::action("Actual Size", ZoomReset),
            ],
        },
    ]);
}
