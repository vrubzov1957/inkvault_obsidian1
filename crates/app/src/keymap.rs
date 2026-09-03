use crate::commands::*;
use gpui::{App, KeyBinding};

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-p", QuickOpen, None),
        KeyBinding::new("ctrl-p", QuickOpen, None),
        KeyBinding::new("cmd-shift-f", SearchAll, None),
        KeyBinding::new("ctrl-shift-f", SearchAll, None),
        KeyBinding::new("cmd-n", NewNote, None),
        KeyBinding::new("ctrl-n", NewNote, None),
        KeyBinding::new("cmd-shift-n", NewFolder, None),
        KeyBinding::new("ctrl-shift-n", NewFolder, None),
        KeyBinding::new("cmd-s", SaveNote, None),
        KeyBinding::new("ctrl-s", SaveNote, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        KeyBinding::new("f2", RenameSelected, None),
        KeyBinding::new("cmd-\\", ToggleSidebar, None),
        KeyBinding::new("ctrl-\\", ToggleSidebar, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("ctrl-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
        KeyBinding::new("ctrl-shift-z", Redo, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("ctrl-x", Cut, None),
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("ctrl-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("ctrl-v", Paste, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        KeyBinding::new("ctrl-a", SelectAll, None),
    ]);
}
