// A release build on Windows is a GUI program: without this the linker produces a console-subsystem
// executable and Explorer opens a black terminal window next to the editor for as long as it runs.
// Debug builds keep the console, because `just debug-dev`, the render telemetry and `--diagnostics`
// are read from a terminal. The trade is that a *release* build started from Explorer keeps no
// stderr; everything still reaches the rolling `inkvault.log` under the app's local data directory,
// which `diagnostics::init` writes unconditionally.
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod app_events;
mod assets;
mod bootstrap;
mod commands;
mod diagnostics;
mod find_in_file;
mod font_catalog;
mod git;
mod image_media;
mod inline_image;
mod keymap;
mod minimap;
mod models;
mod platform;
mod plugins;
mod render_telemetry;
// Rich clipboard conversion for the editor paste path. Iteration 41 took it out of production
// because the platform bridge spawned a helper process on the foreground input path; the macOS
// read is now in-process (`NSPasteboard`, tens of microseconds) and the module is live again.
mod rich_clipboard;
mod search_highlight;
mod spellcheck;
// The spelling & autocorrect subsystem: its worker thread, the popup's decision table, and the
// vault-frequency adapter. The engine itself is `inkvault_core::spelling`; this module is only the
// app's half (handbook §6).
mod spelling;
mod spotlight;
mod theme;
mod ui;

use bootstrap::LaunchOptions;
use gpui::{App, Application};
use std::path::PathBuf;

fn main() {
    let mut diagnostics_enabled = false;
    let mut clear_derived_cache = false;
    let mut paths: Vec<PathBuf> = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--diagnostics" => diagnostics_enabled = true,
            "--clear-derived-cache" => clear_derived_cache = true,
            value if value.starts_with('-') => {
                eprintln!("Unknown option: {value}");
                std::process::exit(2);
            }
            value => paths.push(PathBuf::from(value)),
        }
    }
    let _diagnostics_guard = diagnostics::init(diagnostics_enabled);
    render_telemetry::init_from_env();
    let application = Application::new().with_assets(assets::Assets);
    // A registered `.md` association delivers the open through the platform, not through `argv`:
    // macOS LaunchServices posts `application:openURLs:`, and Windows and the Linux desktop do the
    // equivalent. GPUI's callback is handed no `App` and no window and may run on the platform
    // thread, so it only deposits paths into a process-global queue; `WorkspaceWindow::tick` drains
    // them and routes each one into the live session.
    application.on_open_urls(|urls| {
        platform::open_requests::queue_open_paths(platform::open_requests::file_urls_to_paths(
            urls,
        ));
    });
    // Closing the last window leaves the process alive on macOS -- correctly, that is what the Dock
    // icon means -- so the app needs a way back. Without a reopen handler the Dock click was
    // swallowed and the window could not be brought back at all. Registered here rather than inside
    // `launch` because it has to outlive the window it may have to recreate; on Linux and Windows
    // GPUI stores the callback but never invokes it, so this is inert there.
    application.on_reopen(bootstrap::reopen_main_window);
    application.run(move |cx: &mut App| {
        assets::register_bundled_fonts(cx);
        keymap::bind(cx);
        platform::app_menu::install(cx);
        cx.activate(true);
        bootstrap::launch(
            cx,
            LaunchOptions {
                paths: paths.clone(),
                diagnostics: diagnostics_enabled,
                clear_derived_cache,
            },
        );
    });
}
