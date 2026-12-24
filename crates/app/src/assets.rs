use crate::plugins::store::validate_icon_bytes;
use gpui::{App, AssetSource, Result, SharedString};
use inkvault_core::session::config_dir;
use std::{borrow::Cow, fs};

pub const BUNDLED_FONT_FAMILIES: &[&str] = &["PT Sans", "PT Mono", "Inter", "JetBrains Mono"];

const BUNDLED_FONT_FACES: &[&[u8]] = &[
    include_bytes!("../assets/fonts/inter/Inter-VariableFont_opsz,wght.ttf"),
    include_bytes!("../assets/fonts/inter/Inter-Italic-VariableFont_opsz,wght.ttf"),
    include_bytes!("../assets/fonts/jetbrains-mono/JetBrainsMono-VariableFont_wght.ttf"),
    include_bytes!("../assets/fonts/jetbrains-mono/JetBrainsMono-Italic-VariableFont_wght.ttf"),
    include_bytes!("../assets/fonts/pt-mono/PTMono-Regular.ttf"),
    include_bytes!("../assets/fonts/pt-sans/PTSans-Regular.ttf"),
    include_bytes!("../assets/fonts/pt-sans/PTSans-Bold.ttf"),
    include_bytes!("../assets/fonts/pt-sans/PTSans-Italic.ttf"),
    include_bytes!("../assets/fonts/pt-sans/PTSans-BoldItalic.ttf"),
];

pub fn register_bundled_fonts(cx: &mut App) {
    if BUNDLED_FONT_FACES
        .iter()
        .any(|payload| !font_payload_looks_valid(payload))
    {
        tracing::error!("bundled font payload validation failed; keeping platform fallback fonts");
        return;
    }

    let fonts = BUNDLED_FONT_FACES
        .iter()
        .copied()
        .map(Cow::Borrowed)
        .collect::<Vec<Cow<'static, [u8]>>>();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::error!(%error, "bundled InkVault font pack could not be registered");
    } else {
        tracing::info!(
            faces = BUNDLED_FONT_FACES.len(),
            families = ?BUNDLED_FONT_FAMILIES,
            "registered bundled InkVault font pack"
        );
    }
}

fn font_payload_looks_valid(payload: &[u8]) -> bool {
    payload.len() >= 12
        && (payload.starts_with(b"\x00\x01\x00\x00")
            || payload.starts_with(b"OTTO")
            || payload.starts_with(b"ttcf")
            || payload.starts_with(b"true")
            || payload.starts_with(b"typ1"))
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(plugin_id) = plugin_icon_id(path) {
            let Some(root) = config_dir() else {
                return Ok(None);
            };
            let icon_path = root
                .join("plugins")
                .join("installed")
                .join(plugin_id)
                .join("icon.svg");
            let Ok(metadata) = fs::symlink_metadata(&icon_path) else {
                return Ok(None);
            };
            if metadata.file_type().is_symlink()
                || !metadata.is_file()
                || metadata.len() > 64 * 1024
            {
                return Ok(None);
            }
            let Ok(bytes) = fs::read(icon_path) else {
                return Ok(None);
            };
            if validate_icon_bytes(&bytes).is_err() {
                return Ok(None);
            }
            return Ok(Some(Cow::Owned(bytes)));
        }
        let bytes: Option<&'static [u8]> = match path {
            "icons/search.svg" => Some(include_bytes!("../assets/icons/search.svg")),
            "icons/search-regex.svg" => Some(include_bytes!("../assets/icons/search-regex.svg")),
            "icons/search-match-case.svg" => {
                Some(include_bytes!("../assets/icons/search-match-case.svg"))
            }
            "icons/search-whole-word.svg" => {
                Some(include_bytes!("../assets/icons/search-whole-word.svg"))
            }
            "icons/search-smart-match.svg" => {
                Some(include_bytes!("../assets/icons/search-smart-match.svg"))
            }
            "icons/folder.svg" => Some(include_bytes!("../assets/icons/folder.svg")),
            "icons/chevron-right.svg" => Some(include_bytes!("../assets/icons/chevron-right.svg")),
            "icons/chevron-down.svg" => Some(include_bytes!("../assets/icons/chevron-down.svg")),
            "icons/chevron-up.svg" => Some(include_bytes!("../assets/icons/chevron-up.svg")),
            "icons/edit.svg" => Some(include_bytes!("../assets/icons/edit.svg")),
            "icons/folder-plus.svg" => Some(include_bytes!("../assets/icons/folder-plus.svg")),
            "icons/sort.svg" => Some(include_bytes!("../assets/icons/sort.svg")),
            "icons/panel-left.svg" => Some(include_bytes!("../assets/icons/panel-left.svg")),
            "icons/panel-right.svg" => Some(include_bytes!("../assets/icons/panel-right.svg")),
            "icons/outline.svg" => Some(include_bytes!("../assets/icons/outline.svg")),
            "icons/tabs-vertical.svg" => Some(include_bytes!("../assets/icons/tabs-vertical.svg")),
            "icons/bookmark.svg" => Some(include_bytes!("../assets/icons/bookmark.svg")),
            "icons/more.svg" => Some(include_bytes!("../assets/icons/more.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/icons/check.svg")),
            "icons/lock.svg" => Some(include_bytes!("../assets/icons/lock.svg")),
            "icons/revert.svg" => Some(include_bytes!("../assets/icons/revert.svg")),
            "icons/x.svg" => Some(include_bytes!("../assets/icons/x.svg")),
            "icons/window-minimize.svg" => {
                Some(include_bytes!("../assets/icons/window-minimize.svg"))
            }
            "icons/window-maximize.svg" => {
                Some(include_bytes!("../assets/icons/window-maximize.svg"))
            }
            "icons/window-restore.svg" => {
                Some(include_bytes!("../assets/icons/window-restore.svg"))
            }
            "icons/plus.svg" => Some(include_bytes!("../assets/icons/plus.svg")),
            "icons/book-open.svg" => Some(include_bytes!("../assets/icons/book-open.svg")),
            "icons/tts-speaker.svg" => Some(include_bytes!("../assets/icons/tts-speaker.svg")),
            "icons/tts-download.svg" => Some(include_bytes!("../assets/icons/tts-download.svg")),
            "icons/read-aloud-minimize.svg" => {
                Some(include_bytes!("../assets/icons/read-aloud-minimize.svg"))
            }
            "icons/arrow-left.svg" => Some(include_bytes!("../assets/icons/arrow-left.svg")),
            "icons/arrow-right.svg" => Some(include_bytes!("../assets/icons/arrow-right.svg")),
            "icons/arrow-up.svg" => Some(include_bytes!("../assets/icons/arrow-up.svg")),
            "icons/collapse.svg" => Some(include_bytes!("../assets/icons/collapse.svg")),
            "icons/expand-all.svg" => Some(include_bytes!("../assets/icons/expand-all.svg")),
            "icons/collapse-all.svg" => Some(include_bytes!("../assets/icons/collapse-all.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
            "icons/git-history.svg" => Some(include_bytes!("../assets/icons/git-history.svg")),
            "icons/git-branch.svg" => Some(include_bytes!("../assets/icons/git-branch.svg")),
            "icons/files-flat.svg" => Some(include_bytes!("../assets/icons/files-flat.svg")),
            "icons/tree-folder.svg" => Some(include_bytes!("../assets/icons/tree-folder.svg")),
            "icons/tree-file.svg" => Some(include_bytes!("../assets/icons/tree-file.svg")),
            "icons/triangle-right.svg" => {
                Some(include_bytes!("../assets/icons/triangle-right.svg"))
            }
            "icons/triangle-down.svg" => Some(include_bytes!("../assets/icons/triangle-down.svg")),
            "icons/play.svg" => Some(include_bytes!("../assets/icons/play.svg")),
            "icons/tts-play.svg" => Some(include_bytes!("../assets/icons/tts-play.svg")),
            "icons/tts-pause.svg" => Some(include_bytes!("../assets/icons/tts-pause.svg")),
            "icons/tts-retry.svg" => Some(include_bytes!("../assets/icons/tts-retry.svg")),
            "icons/tts-stop.svg" => Some(include_bytes!("../assets/icons/tts-stop.svg")),
            "icons/tts-previous.svg" => Some(include_bytes!("../assets/icons/tts-previous.svg")),
            "icons/tts-next.svg" => Some(include_bytes!("../assets/icons/tts-next.svg")),
            "icons/tts-previous-paragraph.svg" => {
                Some(include_bytes!("../assets/icons/tts-previous-paragraph.svg"))
            }
            "icons/tts-next-paragraph.svg" => {
                Some(include_bytes!("../assets/icons/tts-next-paragraph.svg"))
            }
            "icons/tts-follow.svg" => Some(include_bytes!("../assets/icons/tts-follow.svg")),
            "icons/tts-record.svg" => Some(include_bytes!("../assets/icons/tts-record.svg")),
            "icons/focus-expand.svg" => Some(include_bytes!("../assets/icons/focus-expand.svg")),
            "icons/follow-active.svg" => Some(include_bytes!("../assets/icons/follow-active.svg")),
            "icons/find-replace-toggle.svg" => {
                Some(include_bytes!("../assets/icons/find-replace-toggle.svg"))
            }
            "icons/find-replace-up.svg" => {
                Some(include_bytes!("../assets/icons/find-replace-up.svg"))
            }
            "icons/find-replace-down.svg" => {
                Some(include_bytes!("../assets/icons/find-replace-down.svg"))
            }
            "icons/code.svg" => Some(include_bytes!("../assets/icons/code.svg")),
            "icons/settings-general.svg" => {
                Some(include_bytes!("../assets/icons/settings-general.svg"))
            }
            "icons/settings-appearance.svg" => {
                Some(include_bytes!("../assets/icons/settings-appearance.svg"))
            }
            "icons/settings-themes.svg" => {
                Some(include_bytes!("../assets/icons/settings-themes.svg"))
            }
            "icons/settings-terminal.svg" => {
                Some(include_bytes!("../assets/icons/settings-terminal.svg"))
            }
            "icons/settings-shell.svg" => {
                Some(include_bytes!("../assets/icons/settings-shell.svg"))
            }
            "icons/settings-search.svg" => {
                Some(include_bytes!("../assets/icons/settings-search.svg"))
            }
            "icons/settings-shortcuts.svg" => {
                Some(include_bytes!("../assets/icons/settings-shortcuts.svg"))
            }
            "icons/settings-ergonomics.svg" => {
                Some(include_bytes!("../assets/icons/settings-ergonomics.svg"))
            }
            "icons/settings-ai.svg" => Some(include_bytes!("../assets/icons/settings-ai.svg")),
            "icons/settings-about.svg" => {
                Some(include_bytes!("../assets/icons/settings-about.svg"))
            }
            "icons/settings-debug.svg" => {
                Some(include_bytes!("../assets/icons/settings-debug.svg"))
            }
            "icons/settings-history.svg" => {
                Some(include_bytes!("../assets/icons/settings-history.svg"))
            }
            "icons/InkVault.png" => Some(include_bytes!("../assets/icons/InkVault.png")),
            "themes/inkvault-classic.json" => {
                Some(include_bytes!("../assets/themes/inkvault-classic.json"))
            }
            "themes/inkvault-aurora.json" => {
                Some(include_bytes!("../assets/themes/inkvault-aurora.json"))
            }
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if matches!(path, "themes" | "themes/") {
            return Ok(vec![
                "themes/inkvault-classic.json".into(),
                "themes/inkvault-aurora.json".into(),
            ]);
        }
        Ok(Vec::new())
    }
}

fn plugin_icon_id(path: &str) -> Option<&str> {
    let id = path.strip_prefix("plugin-icons/")?.strip_suffix(".svg")?;
    if id.is_empty() || id.contains("..") {
        return None;
    }
    let bytes = id.as_bytes();
    let edge_ok = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    if !edge_ok(bytes[0]) || !edge_ok(*bytes.last()?) {
        return None;
    }
    id.bytes()
        .all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
        .then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_declared_icon_resolves_through_the_asset_source() {
        // `Assets::load` is an exhaustive whitelist, and a miss is silent: the `Svg` element simply
        // paints nothing, so the control looks empty instead of failing. Iteration 41 shipped five
        // new icons (`search-regex`, `search-match-case`, `search-whole-word`, `search-smart-match`,
        // `read-aloud-minimize`) whose constants were added to `ui::icons` but whose arms were never
        // added here, and every one of them rendered as a blank box. This test is the guard.
        for &path in crate::ui::icons::ALL {
            let loaded = Assets
                .load(path)
                .unwrap_or_else(|error| panic!("loading `{path}` failed: {error}"));
            let bytes =
                loaded.unwrap_or_else(|| panic!("icon `{path}` is declared but not registered"));
            assert!(!bytes.is_empty(), "icon `{path}` is registered but empty");
            assert!(
                bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml"),
                "icon `{path}` is registered but does not look like SVG"
            );
        }
    }

    #[test]
    fn every_bundled_icon_file_is_registered() {
        // The mirror image of the test below, and the half that cannot drift: this walks the icon
        // directory itself instead of a maintained list, so an SVG that is added to
        // `crates/app/assets/icons/` without a matching arm here is caught even if nobody remembered
        // to declare a constant for it. `CARGO_MANIFEST_DIR` is the crate root, and the directory is
        // guaranteed to exist because `include_bytes!` above already depends on it at compile time.
        let icon_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons");
        let mut checked = 0_usize;
        for entry in fs::read_dir(icon_dir).expect("icon directory must be readable") {
            let path = entry.expect("icon directory entry must be readable").path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("svg") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .expect("icon file name must be valid UTF-8");
            let virtual_path = format!("icons/{name}");
            let loaded = Assets
                .load(&virtual_path)
                .unwrap_or_else(|error| panic!("loading `{virtual_path}` failed: {error}"));
            assert!(
                loaded.is_some(),
                "`{virtual_path}` exists on disk but is not registered in Assets::load"
            );
            checked += 1;
        }
        // Guards against the scan silently finding nothing (a wrong directory, a moved asset tree).
        assert!(
            checked >= 40,
            "expected to scan the bundled icon set, only found {checked} SVGs"
        );
    }

    #[test]
    fn plugin_icon_virtual_paths_reject_traversal() {
        assert_eq!(
            plugin_icon_id("plugin-icons/example.clean.svg"),
            Some("example.clean")
        );
        assert_eq!(plugin_icon_id("plugin-icons/../escape.svg"), None);
        assert_eq!(plugin_icon_id("plugin-icons/Example.svg"), None);
    }

    #[test]
    fn bundled_font_payloads_are_nonempty_sfnt_faces() {
        assert_eq!(
            BUNDLED_FONT_FAMILIES,
            &["PT Sans", "PT Mono", "Inter", "JetBrains Mono"]
        );
        assert_eq!(BUNDLED_FONT_FACES.len(), 9);
        assert!(
            BUNDLED_FONT_FACES
                .iter()
                .all(|payload| font_payload_looks_valid(payload))
        );
        assert!(
            BUNDLED_FONT_FACES
                .iter()
                .all(|payload| payload.len() > 100_000)
        );
    }
}
