use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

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
