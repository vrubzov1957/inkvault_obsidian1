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
// The process's activation endpoint (iteration 95, item 1): a loopback socket a refused second
// window uses to ask the holder of a vault to come forward.
mod activation;
mod assets;
mod bootstrap;
mod commands;
// The development-only control channel (iteration 92, item 4). Compiled into every build because the
// `--debug-bridge` flag is parsed here, but `install` refuses to run in a release build.
mod debug_bridge;
mod diagnostics;
mod find_in_file;
mod font_catalog;
mod git;
// The interface's translation layer (iteration 94, item 5). The message id is the English text, so
// English needs no catalog and every other language falls back to it message by message.
mod i18n;
mod image_media;
mod image_preview;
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
// The build's own version, in one place (iteration 103, item 3).
mod version;

use bootstrap::LaunchOptions;
use gpui::App;
use std::path::PathBuf;

fn main() {
    let mut diagnostics_enabled = false;
    let mut clear_derived_cache = false;
    let mut debug_bridge_port: Option<u16> = None;
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--diagnostics" => diagnostics_enabled = true,
            "--clear-derived-cache" => clear_derived_cache = true,
            // `--debug-bridge 7420` and `--debug-bridge=7420` are the same request; `0` asks the OS
            // for a free port, which is what a script uses when several runs may overlap.
            "--debug-bridge" => {
                let Some(value) = args.next() else {
                    eprintln!("--debug-bridge needs a port (0 asks the OS for a free one)");
                    std::process::exit(2);
                };
                debug_bridge_port = Some(parse_bridge_port(&value));
            }
            value if value.starts_with("--debug-bridge=") => {
                debug_bridge_port = Some(parse_bridge_port(&value["--debug-bridge=".len()..]));
            }
            value if value.starts_with('-') => {
                eprintln!("Unknown option: {value}");
                std::process::exit(2);
            }
            value => paths.push(PathBuf::from(value)),
        }
    }
    let _diagnostics_guard = diagnostics::init(diagnostics_enabled);
    if let Some(port) = debug_bridge_port {
        match debug_bridge::install(port) {
            Ok(bound) => eprintln!("debug bridge listening on 127.0.0.1:{bound}"),
            Err(error) => {
                eprintln!("debug bridge unavailable: {error}");
                std::process::exit(2);
            }
        }
    }
    render_telemetry::init_from_env();
    // GPUI 0.3.x builds an application through the platform crate: `gpui::Application::new()`
    // named a renderer directly, and the platform is now chosen by `gpui_platform` for the host.
    let application = gpui_platform::application().with_assets(assets::Assets);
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

/// Parse the `--debug-bridge` value. A bad value exits 2 rather than starting a window nobody can
/// drive: a tool that silently listens on the wrong port is worse than one that refuses to start.
fn parse_bridge_port(value: &str) -> u16 {
    match value.parse::<u16>() {
        Ok(port) => port,
        Err(_) => {
            eprintln!("--debug-bridge needs a port number, got {value}");
            std::process::exit(2);
        }
    }
}
