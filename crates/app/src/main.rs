mod app_events;
mod assets;
mod bootstrap;
mod commands;
mod diagnostics;
mod find_in_file;
mod font_catalog;
mod git;
mod inline_image;
mod keymap;
mod minimap;
mod models;
mod platform;
mod plugins;
mod render_telemetry;
// Rich clipboard conversion is retained as a tested converter/reference path, but normal editor
// paste is intentionally the GPUI-provided plain text path so foreground input never spawns
// osascript/PowerShell/xclip. Re-enable the module in production only behind an explicit,
// asynchronous "Paste as Markdown" command.
#[cfg(test)]
mod rich_clipboard;
mod search_highlight;
mod spellcheck;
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
    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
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
