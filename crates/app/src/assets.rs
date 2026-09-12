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
            "icons/folder.svg" => Some(include_bytes!("../assets/icons/folder.svg")),
            "icons/chevron-right.svg" => Some(include_bytes!("../assets/icons/chevron-right.svg")),
            "icons/chevron-down.svg" => Some(include_bytes!("../assets/icons/chevron-down.svg")),
            "icons/chevron-up.svg" => Some(include_bytes!("../assets/icons/chevron-up.svg")),
            "icons/edit.svg" => Some(include_bytes!("../assets/icons/edit.svg")),
            "icons/folder-plus.svg" => Some(include_bytes!("../assets/icons/folder-plus.svg")),
            "icons/sort.svg" => Some(include_bytes!("../assets/icons/sort.svg")),
            "icons/panel-left.svg" => Some(include_bytes!("../assets/icons/panel-left.svg")),
            "icons/bookmark.svg" => Some(include_bytes!("../assets/icons/bookmark.svg")),
            "icons/more.svg" => Some(include_bytes!("../assets/icons/more.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/icons/check.svg")),
            "icons/x.svg" => Some(include_bytes!("../assets/icons/x.svg")),
            "icons/plus.svg" => Some(include_bytes!("../assets/icons/plus.svg")),
            "icons/book-open.svg" => Some(include_bytes!("../assets/icons/book-open.svg")),
            "icons/tts-speaker.svg" => Some(include_bytes!("../assets/icons/tts-speaker.svg")),
            "icons/arrow-left.svg" => Some(include_bytes!("../assets/icons/arrow-left.svg")),
            "icons/arrow-right.svg" => Some(include_bytes!("../assets/icons/arrow-right.svg")),
            "icons/arrow-up.svg" => Some(include_bytes!("../assets/icons/arrow-up.svg")),
            "icons/collapse.svg" => Some(include_bytes!("../assets/icons/collapse.svg")),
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
