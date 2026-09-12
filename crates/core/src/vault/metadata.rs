use crate::{
    CoreError, CoreResult, VaultRelativePath,
    external_workspace::DocumentLanguage,
    session::{
        AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY,
        DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE,
        DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, ThemeSelection,
    },
};
use atomic_write_file::AtomicWriteFile;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const VAULT_METADATA_SCHEMA: u32 = 3;

/// Presentation state that belongs to one vault rather than to the application installation.
/// Theme definitions themselves remain in the application registry; the vault stores only the
/// selected preset plus typography and workspace composition needed before the first frame.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct VaultPresentationSettings {
    pub theme: ThemeSelection,
    pub ui_font_family: String,
    pub tree_font_family: String,
    pub editor_font_family: String,
    pub code_font_family: String,
    pub ui_font_size: f32,
    pub tree_font_size: f32,
    pub editor_font_size: f32,
    pub sidebar_visible: bool,
    pub editor_focus_path: Option<VaultRelativePath>,
}

impl Default for VaultPresentationSettings {
    fn default() -> Self {
        Self {
            theme: ThemeSelection::default(),
            ui_font_family: DEFAULT_UI_FONT_FAMILY.into(),
            tree_font_family: DEFAULT_TREE_FONT_FAMILY.into(),
            editor_font_family: DEFAULT_EDITOR_FONT_FAMILY.into(),
            code_font_family: DEFAULT_CODE_FONT_FAMILY.into(),
            ui_font_size: DEFAULT_UI_FONT_SIZE,
            tree_font_size: DEFAULT_TREE_FONT_SIZE,
            editor_font_size: DEFAULT_EDITOR_FONT_SIZE,
            sidebar_visible: true,
            editor_focus_path: None,
        }
    }
}

impl VaultPresentationSettings {
    #[must_use]
    pub fn from_app_settings(settings: &AppSettings, sidebar_visible: bool) -> Self {
        Self {
            theme: settings.theme.clone(),
            ui_font_family: settings.ui_font_family.clone(),
            tree_font_family: settings.tree_font_family.clone(),
            editor_font_family: settings.editor_font_family.clone(),
            code_font_family: settings.code_font_family.clone(),
            ui_font_size: settings.ui_font_size,
            tree_font_size: settings.tree_font_size,
            editor_font_size: settings.font_size,
            sidebar_visible,
            editor_focus_path: None,
        }
    }

    pub fn normalize(&mut self) {
        let defaults = Self::default();
        if self.ui_font_family.trim().is_empty() {
            self.ui_font_family = defaults.ui_font_family;
        }
        if self.tree_font_family.trim().is_empty() {
            self.tree_font_family = defaults.tree_font_family;
        }
        if self.editor_font_family.trim().is_empty() {
            self.editor_font_family = defaults.editor_font_family;
        }
        if self.code_font_family.trim().is_empty() {
            self.code_font_family = defaults.code_font_family;
        }
        self.ui_font_size = self.ui_font_size.clamp(10.0, 22.0);
        self.tree_font_size = self.tree_font_size.clamp(10.0, 22.0);
        self.editor_font_size = self.editor_font_size.clamp(12.0, 28.0);
        if self.theme.light.trim().is_empty() {
            self.theme.light = ThemeSelection::default().light;
        }
        if self.theme.dark.trim().is_empty() {
            self.theme.dark = ThemeSelection::default().dark;
        }
    }

    pub fn apply_to_app_settings(&self, settings: &mut AppSettings) {
        settings.theme = self.theme.clone();
        settings.ui_font_family = self.ui_font_family.clone();
        settings.tree_font_family = self.tree_font_family.clone();
        settings.editor_font_family = self.editor_font_family.clone();
        settings.code_font_family = self.code_font_family.clone();
        settings.ui_font_size = self.ui_font_size;
        settings.tree_font_size = self.tree_font_size;
        settings.font_size = self.editor_font_size;
        settings.sidebar_visible = self.sidebar_visible;
        settings.normalize();
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultDocumentMetadata {
    pub path: VaultRelativePath,
    pub language: DocumentLanguage,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VaultMetadata {
    pub schema: u32,
    pub vault_id: String,
    pub created_unix_ms: u128,
    pub last_opened_with: String,
    #[serde(default)]
    pub presentation: Option<VaultPresentationSettings>,
    /// Stable path order used only while tree sorting is in Manual mode. Entries from every
    /// directory may coexist here; sibling comparison simply uses their relative ranks.
    #[serde(default)]
    pub manual_tree_order: Vec<VaultRelativePath>,
    /// Independent manual order for the flat one-level Files view. Directory hierarchy is not
    /// represented in this sequence; folders are omitted.
    #[serde(default)]
    pub manual_flat_file_order: Vec<VaultRelativePath>,
    /// Per-note source language. Normal Markdown notes may omit an entry; managed external mirrors
    /// persist the original source language here so their opaque `.md` cache extension never
    /// changes rendering semantics.
    #[serde(default)]
    pub documents: Vec<VaultDocumentMetadata>,
}

impl VaultMetadata {
    #[must_use]
    pub fn document_language(&self, path: &VaultRelativePath) -> Option<&DocumentLanguage> {
        self.documents
            .iter()
            .find(|document| &document.path == path)
            .map(|document| &document.language)
    }

    /// Insert or update one per-note language entry. Returns true only when metadata changed.
    pub fn set_document_language(
        &mut self,
        path: VaultRelativePath,
        language: DocumentLanguage,
    ) -> bool {
        if let Some(document) = self
            .documents
            .iter_mut()
            .find(|document| document.path == path)
        {
            if document.language == language {
                return false;
            }
            document.language = language;
            return true;
        }
        self.documents
            .push(VaultDocumentMetadata { path, language });
        true
    }

    pub fn rewrite_document_path_prefix(
        &mut self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> bool {
        let mut changed = false;
        for document in &mut self.documents {
            let Ok(suffix) = document.path.0.strip_prefix(&from.0) else {
                continue;
            };
            let rewritten = if suffix.as_str().is_empty() {
                to.clone()
            } else {
                VaultRelativePath(to.0.join(suffix))
            };
            if document.path != rewritten {
                document.path = rewritten;
                changed = true;
            }
        }
        if changed {
            self.documents.sort_by(|a, b| a.path.0.cmp(&b.path.0));
            self.documents.dedup_by(|a, b| a.path == b.path);
        }
        changed
    }

    pub fn remove_document_path_prefix(&mut self, removed: &VaultRelativePath) -> bool {
        let before = self.documents.len();
        self.documents
            .retain(|document| document.path.0.strip_prefix(&removed.0).is_err());
        self.documents.len() != before
    }
}

pub fn ensure_metadata(root: &Path, app_version: &str) -> CoreResult<VaultMetadata> {
    let dir = root.join(".inkvault");
    fs::create_dir_all(&dir).map_err(|e| crate::errors::io_error(&dir, e))?;
    let path = dir.join("vault.json");
    if path.exists() {
        let bytes = fs::read(&path).map_err(|e| crate::errors::io_error(&path, e))?;
        let mut metadata: VaultMetadata =
            serde_json::from_slice(&bytes).map_err(|e| CoreError::Metadata(e.to_string()))?;
        if metadata.schema == 0 || metadata.schema > VAULT_METADATA_SCHEMA {
            return Err(CoreError::Metadata(format!(
                "unsupported schema {}",
                metadata.schema
            )));
        }
        let mut changed = false;
        if metadata.schema < VAULT_METADATA_SCHEMA {
            metadata.schema = VAULT_METADATA_SCHEMA;
            changed = true;
        }
        if metadata.last_opened_with != app_version {
            metadata.last_opened_with = app_version.to_owned();
            changed = true;
        }
        if let Some(presentation) = metadata.presentation.as_mut() {
            let before = presentation.clone();
            presentation.normalize();
            changed |= *presentation != before;
        }
        if changed {
            write_metadata(&path, &metadata)?;
        }
        return Ok(metadata);
    }
    let created_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let mut hasher = blake3::Hasher::new();
    hasher.update(native_path_bytes(root).as_slice());
    hasher.update(&created_unix_ms.to_le_bytes());
    let vault_id: String = hasher.finalize().as_bytes()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let metadata = VaultMetadata {
        schema: VAULT_METADATA_SCHEMA,
        vault_id,
        created_unix_ms,
        last_opened_with: app_version.to_owned(),
        presentation: None,
        manual_tree_order: Vec::new(),
        manual_flat_file_order: Vec::new(),
        documents: Vec::new(),
    };
    write_metadata(&path, &metadata)?;
    Ok(metadata)
}

pub fn save_metadata(root: &Path, value: &VaultMetadata) -> CoreResult<()> {
    let dir = root.join(".inkvault");
    fs::create_dir_all(&dir).map_err(|e| crate::errors::io_error(&dir, e))?;
    write_metadata(&dir.join("vault.json"), value)
}

fn write_metadata(path: &Path, value: &VaultMetadata) -> CoreResult<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| CoreError::Metadata(e.to_string()))?;
    let mut file = AtomicWriteFile::open(path).map_err(|e| crate::errors::io_error(path, e))?;
    file.write_all(&bytes)
        .map_err(|e| crate::errors::io_error(path, e))?;
    file.write_all(b"\n")
        .map_err(|e| crate::errors::io_error(path, e))?;
    file.commit().map_err(|e| crate::errors::io_error(path, e))
}

#[cfg(unix)]
fn native_path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}
#[cfg(windows)]
fn native_path_bytes(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_one_metadata_migrates_without_inventing_vault_presentation() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join(".inkvault")).unwrap();
        fs::write(
            temp.path().join(".inkvault/vault.json"),
            r#"{"schema":1,"vault_id":"v","created_unix_ms":1,"last_opened_with":"old"}"#,
        )
        .unwrap();
        let metadata = ensure_metadata(temp.path(), "new").unwrap();
        assert_eq!(metadata.schema, VAULT_METADATA_SCHEMA);
        assert!(metadata.presentation.is_none());
        assert!(metadata.manual_tree_order.is_empty());
        assert!(metadata.manual_flat_file_order.is_empty());
    }

    #[test]
    fn document_language_round_trip_survives_opaque_markdown_cache_name() {
        let temp = tempfile::tempdir().unwrap();
        let mut metadata = ensure_metadata(temp.path(), "test").unwrap();
        let mirror = VaultRelativePath("mirrors/opaque.md".into());
        assert!(
            metadata
                .set_document_language(mirror.clone(), DocumentLanguage::Code("python".into()),)
        );
        save_metadata(temp.path(), &metadata).unwrap();

        let loaded = ensure_metadata(temp.path(), "test").unwrap();
        assert_eq!(
            loaded.document_language(&mirror),
            Some(&DocumentLanguage::Code("python".into()))
        );
    }

    #[test]
    fn presentation_round_trip_preserves_theme_fonts_sidebar_and_focus_path() {
        let temp = tempfile::tempdir().unwrap();
        let mut metadata = ensure_metadata(temp.path(), "test").unwrap();
        metadata.presentation = Some(VaultPresentationSettings {
            theme: ThemeSelection::default(),
            editor_font_family: "PT Mono".into(),
            code_font_family: "PT Mono".into(),
            sidebar_visible: false,
            editor_focus_path: Some(VaultRelativePath("notes/focus.md".into())),
            ..VaultPresentationSettings::default()
        });
        metadata.manual_tree_order = vec![VaultRelativePath("b.md".into())];
        save_metadata(temp.path(), &metadata).unwrap();
        let loaded = ensure_metadata(temp.path(), "test").unwrap();
        assert_eq!(loaded, metadata);
    }
}
