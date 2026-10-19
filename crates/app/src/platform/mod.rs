pub mod app_menu;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
/// `NSSpellChecker` in-process. Its own module because it is the workspace's third audited
/// `unsafe` exception, and the audit guard pins the exception by path.
#[cfg(target_os = "macos")]
pub mod macos_spellcheck;
pub mod media_session;
pub mod open_requests;
pub mod paths;
#[cfg(target_os = "windows")]
pub mod windows;

use std::process::Command;

/// Start a console helper without the console window Windows flashes for it.
///
/// A release build is a GUI-subsystem process, and a GUI process that starts a *console* program
/// gets a console allocated for the child and torn down again when it exits -- and Windows paints it
/// while it is there. On Windows that means the spell checker, which runs a PowerShell bridge on
/// every keystroke, appears to the user as a terminal window blinking on every keypress in the
/// editor. `CREATE_NO_WINDOW` is the documented way to suppress it.
///
/// Nothing else about the child changes: it still gets valid standard handles, so `.output()` and
/// `.spawn()` behave exactly as before. Off Windows this is the identity, so a call site reads the
/// same on every platform.
#[cfg(target_os = "windows")]
pub fn hide_console_window(command: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;

    /// `CREATE_NO_WINDOW` from `winbase.h`. It cannot come from a crate: the `windows-sys` feature
    /// that carries it would be a new dependency for one constant.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    command.creation_flags(CREATE_NO_WINDOW)
}

#[cfg(not(target_os = "windows"))]
pub fn hide_console_window(command: &mut Command) -> &mut Command {
    command
}
