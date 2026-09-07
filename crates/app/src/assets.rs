use gpui::{App, AssetSource, Result, SharedString};
use std::borrow::Cow;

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
            "icons/arrow-left.svg" => Some(include_bytes!("../assets/icons/arrow-left.svg")),
            "icons/arrow-right.svg" => Some(include_bytes!("../assets/icons/arrow-right.svg")),
            "icons/arrow-up.svg" => Some(include_bytes!("../assets/icons/arrow-up.svg")),
            "icons/collapse.svg" => Some(include_bytes!("../assets/icons/collapse.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
            "icons/git-history.svg" => Some(include_bytes!("../assets/icons/git-history.svg")),
            "icons/play.svg" => Some(include_bytes!("../assets/icons/play.svg")),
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

#[cfg(test)]
mod tests {
    use super::*;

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
