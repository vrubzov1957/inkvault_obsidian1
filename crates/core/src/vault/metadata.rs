use crate::{
    CoreError, CoreResult, VaultRelativePath,
    external_workspace::DocumentLanguage,
    session::{
        AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY,
        DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE,
        DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, ThemeSelection,
    },
    shell::{PersistedShellProfile, ShellKey, ShellProfile, ShellSoftOverrides},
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
/// Git behaviour that belongs to one vault (iteration 112, item 9).
///
/// The application settings stay the default, and each field here is an **override**: `None` means
/// "whatever the app settings say", `Some` means "this vault, regardless of the app". That shape is
/// what lets one vault commit every fifteen minutes while another stays off, and it also means a
/// vault written before this field existed costs nothing and an older build ignores the key.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct VaultGitSettings {
    /// Minutes between automatic commits, `0` for off. `None` follows the app setting.
    pub auto_commit_interval_minutes: Option<u32>,
    /// Whether media joins the automatic commit. `None` follows the app setting.
    pub auto_commit_media: Option<bool>,
}

impl VaultGitSettings {
    /// The interval this vault actually uses, with the application setting as the fallback.
    #[must_use]
    pub fn interval_minutes(&self, app_default: u32) -> u32 {
        self.auto_commit_interval_minutes.unwrap_or(app_default)
    }

    /// Whether media joins automatic commits here, with the application setting as the fallback.
    #[must_use]
    pub fn commit_media(&self, app_default: bool) -> bool {
        self.auto_commit_media.unwrap_or(app_default)
    }
}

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
    /// The shell profile id exactly as it was stored.
    ///
    /// A raw string rather than the enum, and deliberately so: an unknown id must survive every
    /// unrelated metadata write. `last_opened_with` alone means opening a vault writes the file, and
    /// a build that met a profile id from a newer build and serialised it as a known variant would
    /// silently destroy the reader's choice. See [`PersistedShellProfile`].
    ///
    /// Additive, so `VAULT_METADATA_SCHEMA` does not move: a file without the field reads as
    /// `None`/Standard, and an older build ignores it.
    ///
    /// [`PersistedShellProfile`]: crate::shell::PersistedShellProfile
    pub shell_profile: Option<String>,
    /// The per-vault soft overrides for the two spelling rows. See [`ShellSoftOverrides`].
    ///
    /// [`ShellSoftOverrides`]: crate::shell::ShellSoftOverrides
    pub shell_soft_overrides: ShellSoftOverrides,
    /// The reader pressed "Ignore" on the sidebar's "Git is available — initialize?" card.
    ///
    /// Per vault, because the card is about this folder: declining a repository for one vault says
    /// nothing about the next one. Additive and defaulted, so a file written before the field
    /// existed reads as "not dismissed" and an older build ignores the key (iteration 112, item 12).
    #[serde(default)]
    pub git_setup_prompt_dismissed: bool,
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
            shell_profile: None,
            shell_soft_overrides: ShellSoftOverrides::default(),
            git_setup_prompt_dismissed: false,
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
            shell_profile: None,
            shell_soft_overrides: ShellSoftOverrides::default(),
            git_setup_prompt_dismissed: false,
        }
    }

    /// The persisted profile identity, parsed from the stored raw id.
    #[must_use]
    pub fn shell_profile(&self) -> PersistedShellProfile {
        PersistedShellProfile::from_serialized(self.shell_profile.as_deref())
    }

    /// The **only** explicit profile mutation.
    ///
    /// Writes the raw id and nothing else. Selecting a profile must not copy the effective shell
    /// back into the base presentation — the profile is an overlay, and a copy would make the
    /// overlay survive its own exit.
    pub fn set_shell_profile(&mut self, profile: ShellProfile) {
        self.shell_profile = Some(profile.id().to_owned());
    }

    /// Store a soft override for one of the two spelling rows. Returns whether it changed.
    pub fn set_shell_soft_override(&mut self, key: ShellKey, value: bool) -> bool {
        self.shell_soft_overrides.set(key, value)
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
    /// The reader's standing answer to this note's network-image prompt.
    ///
    /// Additive and optional, so `VAULT_METADATA_SCHEMA` does not move: a file written before this
    /// field existed reads as `None`, which means "never asked" — the prompt appears — and an older
    /// build ignores the key entirely.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_images: Option<NetworkImagePolicy>,
}

/// What one note does with images it would have to fetch over the network.
///
/// Deliberately three states, not a boolean: "never asked" is not "no". A boolean would make the
/// prompt disappear for every note the reader has merely looked at, and a note that arrives later
/// with new remote images could never be asked about again.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NetworkImagePolicy {
    /// No answer yet: the note shows the prompt and fetches nothing.
    #[default]
    Unset,
    /// The reader declined. Remote targets stay literal text.
    Ignore,
    /// The reader accepted: `http(s)` targets are fetched, as Obsidian does by default.
    Load,
}

impl NetworkImagePolicy {
    #[must_use]
    pub fn allows_network(self) -> bool {
        matches!(self, Self::Load)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VaultMetadata {
    pub schema: u32,
    pub vault_id: String,
    pub created_unix_ms: u128,
    pub last_opened_with: String,
    #[serde(default)]
    pub presentation: Option<VaultPresentationSettings>,
    /// Per-vault Git overrides. Additive and defaulted (iteration 112, item 9).
    #[serde(default)]
    pub git: VaultGitSettings,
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
    /// Construct in-memory metadata for a Cryptomator vault without writing into the container.
    /// The caller persists the serialized value in SQLCipher private state, never as `vault.json`.
    #[must_use]
    pub fn empty_for_encrypted(vault_id: String, app_version: &str) -> Self {
        let created_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        Self {
            schema: VAULT_METADATA_SCHEMA,
            vault_id,
            created_unix_ms,
            last_opened_with: app_version.to_owned(),
            presentation: None,
            git: VaultGitSettings::default(),
            manual_tree_order: Vec::new(),
            manual_flat_file_order: Vec::new(),
            documents: Vec::new(),
        }
    }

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
        self.documents.push(VaultDocumentMetadata {
            path,
            language,
            network_images: None,
        });
        true
    }

    /// The reader's standing answer for one note's network images, or `None` when never asked.
    #[must_use]
    pub fn document_network_images(&self, path: &VaultRelativePath) -> Option<NetworkImagePolicy> {
        self.documents
            .iter()
            .find(|document| &document.path == path)
            .and_then(|document| document.network_images)
    }

    /// Record one note's network-image answer. Returns true only when metadata changed.
    ///
    /// The entry is written even for [`NetworkImagePolicy::Unset`] so that a note which previously
    /// said `Ignore` and was then reset keeps an entry rather than silently falling back to a stale
    /// one. A note that is only ever left at `Unset` still gets no entry, because
    /// [`NetworkImagePolicy::Unset`] is the default for a missing entry too.
    pub fn set_document_network_images(
        &mut self,
        path: VaultRelativePath,
        policy: NetworkImagePolicy,
    ) -> bool {
        if let Some(document) = self
            .documents
            .iter_mut()
            .find(|document| document.path == path)
        {
            if document.network_images == Some(policy) {
                return false;
            }
            document.network_images = (policy != NetworkImagePolicy::Unset).then_some(policy);
            return true;
        }
        if policy == NetworkImagePolicy::Unset {
            return false;
        }
        // A note can gain this entry before it has any language entry at all. Deriving the language
        // from the path is what keeps `document_language` answering `None` for a note that never had
        // an opinion, instead of asserting `Markdown` for a `.txt` file.
        let language = DocumentLanguage::from_original_path(Path::new(&path.0));
        self.documents.push(VaultDocumentMetadata {
            path,
            language,
            network_images: Some(policy),
        });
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
        git: VaultGitSettings::default(),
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

    /// Iteration 112, item 9: the Git overrides are additive and defaulted. A file written before
    /// them reads as `None`/`None` (follow the app), and a stored override survives a save/load
    /// round trip, because the point of the field is to travel with the vault.
    #[test]
    fn vault_git_overrides_are_optional_and_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join(".inkvault")).unwrap();
        fs::write(
            temp.path().join(".inkvault/vault.json"),
            r#"{"schema":3,"vault_id":"v","created_unix_ms":1,"last_opened_with":"old"}"#,
        )
        .unwrap();
        let metadata = ensure_metadata(temp.path(), "new").unwrap();
        assert_eq!(metadata.git, VaultGitSettings::default());
        assert_eq!(metadata.git.interval_minutes(15), 15);
        assert!(!metadata.git.commit_media(false));

        let mut metadata = metadata;
        metadata.git.auto_commit_interval_minutes = Some(30);
        metadata.git.auto_commit_media = Some(true);
        save_metadata(temp.path(), &metadata).unwrap();
        let loaded = ensure_metadata(temp.path(), "new").unwrap();
        assert_eq!(loaded.git.auto_commit_interval_minutes, Some(30));
        assert_eq!(loaded.git.auto_commit_media, Some(true));
        // The override wins over the app default, including the explicit "off" the reader chose
        // for this vault.
        assert_eq!(loaded.git.interval_minutes(5), 30);
        let off = VaultGitSettings {
            auto_commit_interval_minutes: Some(0),
            ..VaultGitSettings::default()
        };
        assert_eq!(off.interval_minutes(15), 0);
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

    /// A vault with no profile field opens as Standard and writes nothing about it.
    #[test]
    fn a_vault_without_a_profile_field_stays_standard_and_schema_three() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join(".inkvault")).unwrap();
        fs::write(
            temp.path().join(".inkvault/vault.json"),
            r#"{"schema":3,"vault_id":"v","created_unix_ms":1,"last_opened_with":"old",
                "presentation":{"theme":{"light":"light","dark":"dark"},
                "ui_font_family":"Inter","tree_font_family":"Inter",
                "editor_font_family":"Inter","code_font_family":"Mono",
                "ui_font_size":13.0,"tree_font_size":13.0,"editor_font_size":15.0,
                "sidebar_visible":true}}"#,
        )
        .unwrap();
        let metadata = ensure_metadata(temp.path(), "test").unwrap();
        assert_eq!(metadata.schema, VAULT_METADATA_SCHEMA);
        let presentation = metadata.presentation.expect("presentation");
        assert_eq!(presentation.shell_profile, None);
        assert_eq!(presentation.shell_profile(), PersistedShellProfile::Missing);
        assert_eq!(
            presentation.shell_soft_overrides,
            ShellSoftOverrides::default()
        );
    }

    /// The raw id survives an unrelated write, including one that normalises the presentation.
    ///
    /// This is the behaviour the whole raw-string design exists for: opening a vault writes
    /// `last_opened_with` and normalises the presentation, so an id this build does not know would
    /// be destroyed on the very first open if it were held as an enum.
    #[test]
    fn an_unknown_profile_id_survives_an_unrelated_metadata_write() {
        let temp = tempfile::tempdir().unwrap();
        let mut metadata = ensure_metadata(temp.path(), "test").unwrap();
        metadata.presentation = Some(VaultPresentationSettings {
            shell_profile: Some("zen-mode".to_owned()),
            shell_soft_overrides: ShellSoftOverrides {
                spellcheck: Some(false),
                correction_popup: None,
                file_tooltips: None,
            },
            ..VaultPresentationSettings::default()
        });
        save_metadata(temp.path(), &metadata).unwrap();

        // An unrelated mutation: a per-note language entry, then a normalise-on-open pass.
        let mirror = VaultRelativePath("mirrors/opaque.md".into());
        let mut loaded = ensure_metadata(temp.path(), "test").unwrap();
        assert!(loaded.set_document_language(mirror.clone(), DocumentLanguage::Code("lua".into())));
        loaded.manual_tree_order = vec![VaultRelativePath("z.md".into())];
        save_metadata(temp.path(), &loaded).unwrap();

        let reloaded = ensure_metadata(temp.path(), "test").unwrap();
        let presentation = reloaded.presentation.expect("presentation");
        assert_eq!(presentation.shell_profile.as_deref(), Some("zen-mode"));
        assert_eq!(
            presentation.shell_profile(),
            PersistedShellProfile::Unknown("zen-mode".to_owned())
        );
        assert_eq!(
            presentation.shell_profile().effective(),
            ShellProfile::Standard
        );
        assert_eq!(
            presentation.shell_soft_overrides,
            ShellSoftOverrides {
                spellcheck: Some(false),
                correction_popup: None,
                file_tooltips: None,
            }
        );
    }

    /// Selecting a profile writes the raw id and leaves every other presentation field alone.
    #[test]
    fn set_shell_profile_writes_only_the_id() {
        let mut presentation = VaultPresentationSettings {
            editor_font_family: "PT Mono".into(),
            sidebar_visible: false,
            ..VaultPresentationSettings::default()
        };
        presentation.set_shell_profile(ShellProfile::Notes);
        assert_eq!(presentation.shell_profile.as_deref(), Some("notes"));
        assert_eq!(
            presentation.shell_profile(),
            PersistedShellProfile::Known(ShellProfile::Notes)
        );
        assert_eq!(presentation.editor_font_family, "PT Mono");
        assert!(!presentation.sidebar_visible);
        // And it is the way back to Standard, too.
        presentation.set_shell_profile(ShellProfile::Standard);
        assert_eq!(presentation.shell_profile.as_deref(), Some("standard"));
    }

    /// A malformed profile field is a load error rather than a silent Standard.
    #[test]
    fn a_non_string_profile_field_is_a_metadata_error() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join(".inkvault")).unwrap();
        fs::write(
            temp.path().join(".inkvault/vault.json"),
            r#"{"schema":3,"vault_id":"v","created_unix_ms":1,"last_opened_with":"old",
                "presentation":{"shell_profile":7}}"#,
        )
        .unwrap();
        assert!(ensure_metadata(temp.path(), "test").is_err());
    }
}
