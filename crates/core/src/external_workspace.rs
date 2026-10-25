use crate::{VaultRelativePath, save::ContentFingerprint};
use atomic_write_file::AtomicWriteFile;
use camino::Utf8PathBuf;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use thiserror::Error;

pub const EXTERNAL_FILE_MAX_BYTES: u64 = 64 * 1024 * 1024;
pub const EXTERNAL_WORKSPACE_MARKER: &str = "external-workspace-v1";
const SESSION_FILE: &str = "external-session.json";
const SESSION_VERSION: u32 = 3;
const UNTITLED_DISPLAY_NAME: &str = "Untitled";
const DISPLAY_NAME_MAX_CHARS: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "language", rename_all = "snake_case")]
pub enum DocumentLanguage {
    #[default]
    Markdown,
    PlainText,
    Code(String),
}

impl DocumentLanguage {
    #[must_use]
    pub fn from_original_path(path: &Path) -> Self {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "md" | "markdown" | "mdown" | "mkd" => Self::Markdown,
            "txt" | "text" | "log" => Self::PlainText,
            "rs" => Self::Code("rust".into()),
            "py" | "pyw" => Self::Code("python".into()),
            "js" | "mjs" | "cjs" | "jsx" => Self::Code("javascript".into()),
            "ts" | "mts" | "cts" | "tsx" => Self::Code("typescript".into()),
            "java" => Self::Code("java".into()),
            "c" | "h" => Self::Code("c".into()),
            "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Self::Code("cpp".into()),
            "cs" => Self::Code("csharp".into()),
            "go" => Self::Code("go".into()),
            "kt" | "kts" => Self::Code("kotlin".into()),
            "swift" => Self::Code("swift".into()),
            "php" => Self::Code("php".into()),
            "rb" => Self::Code("ruby".into()),
            "sh" | "bash" | "zsh" | "fish" => Self::Code("bash".into()),
            "json" | "jsonc" => Self::Code("json".into()),
            "yaml" | "yml" => Self::Code("yaml".into()),
            "toml" => Self::Code("toml".into()),
            "sql" => Self::Code("sql".into()),
            "lua" => Self::Code("lua".into()),
            "html" | "htm" => Self::Code("html".into()),
            "xml" => Self::Code("xml".into()),
            "css" | "scss" | "sass" => Self::Code("css".into()),
            // Unknown/no extension follows the product requirement: retain Markdown behavior
            // unless there is a positive signal that the source is plain text or code.
            _ => Self::Markdown,
        }
    }

    #[must_use]
    pub fn syntax_language(&self) -> Option<&str> {
        match self {
            Self::Code(language) => Some(language.as_str()),
            Self::Markdown | Self::PlainText => None,
        }
    }

    #[must_use]
    pub const fn is_markdown(&self) -> bool {
        matches!(self, Self::Markdown)
    }

    #[must_use]
    pub const fn is_code(&self) -> bool {
        matches!(self, Self::Code(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalFileStatus {
    Synced,
    Dirty,
    Unsourced,
    MissingOriginal,
    MissingCache,
    Conflict,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalEntry {
    #[serde(default)]
    pub entry_id: String,
    #[serde(default)]
    pub mirror_file_name: String,
    #[serde(default)]
    pub original_path: Option<PathBuf>,
    pub cache_relative_path: VaultRelativePath,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub language: DocumentLanguage,
    #[serde(default)]
    pub base_external_fingerprint: Option<ContentFingerprint>,
    #[serde(default)]
    pub observed_external_fingerprint: Option<ContentFingerprint>,
    #[serde(default)]
    pub cache_fingerprint: Option<ContentFingerprint>,
    #[serde(default)]
    pub original_missing: bool,
}

impl ExternalEntry {
    #[must_use]
    pub fn status(&self) -> ExternalFileStatus {
        let Some(cache_fingerprint) = self.cache_fingerprint else {
            return ExternalFileStatus::MissingCache;
        };
        let Some(_) = self.original_path else {
            return ExternalFileStatus::Unsourced;
        };
        if self.original_missing {
            return ExternalFileStatus::MissingOriginal;
        }
        if self.observed_external_fingerprint != self.base_external_fingerprint {
            return ExternalFileStatus::Conflict;
        }
        if Some(cache_fingerprint) != self.base_external_fingerprint {
            return ExternalFileStatus::Dirty;
        }
        ExternalFileStatus::Synced
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalWorkspaceSession {
    pub version: u32,
    pub entries: Vec<ExternalEntry>,
}

impl Default for ExternalWorkspaceSession {
    fn default() -> Self {
        Self {
            version: SESSION_VERSION,
            entries: Vec::new(),
        }
    }
}

impl ExternalWorkspaceSession {
    #[must_use]
    pub fn entry_for_cache(&self, relative: &VaultRelativePath) -> Option<&ExternalEntry> {
        self.entries
            .iter()
            .find(|entry| &entry.cache_relative_path == relative)
    }

    pub fn entry_for_cache_mut(
        &mut self,
        relative: &VaultRelativePath,
    ) -> Option<&mut ExternalEntry> {
        self.entries
            .iter_mut()
            .find(|entry| &entry.cache_relative_path == relative)
    }

    /// Keep metadata bound to the mirror identity when a mirror or a containing folder moves.
    /// The physical mirror path is presentation/organization; it is never the external identity.
    pub fn rewrite_cache_path_prefix(
        &mut self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> bool {
        let mut changed = false;
        for entry in &mut self.entries {
            let Ok(suffix) = entry.cache_relative_path.0.strip_prefix(&from.0) else {
                continue;
            };
            entry.cache_relative_path = if suffix.as_str().is_empty() {
                to.clone()
            } else {
                VaultRelativePath(to.0.join(suffix))
            };
            changed = true;
        }
        changed
    }

    /// Update durable mirror metadata after InkVault has atomically saved the cache document.
    pub fn mark_cache_saved(
        &mut self,
        relative: &VaultRelativePath,
        fingerprint: ContentFingerprint,
        source: &str,
    ) -> bool {
        let Some(entry) = self.entry_for_cache_mut(relative) else {
            return false;
        };
        entry.cache_fingerprint = Some(fingerprint);
        if entry.original_path.is_none() {
            entry.display_name = display_name_from_source(source);
        }
        true
    }
}

#[derive(Clone, Debug)]
pub struct PreparedExternalWorkspace {
    pub root: PathBuf,
    pub session: ExternalWorkspaceSession,
    pub active_relative_path: Option<VaultRelativePath>,
}

#[derive(Debug, Error)]
pub enum ExternalWorkspaceError {
    #[error("InkVault could not locate its system data directory")]
    MissingSystemDirectory,
    #[error("external file does not exist: {0}")]
    Missing(PathBuf),
    #[error("external path is not a regular file: {0}")]
    NotAFile(PathBuf),
    #[error("external file is larger than the 64 MiB safety limit: {0}")]
    TooLarge(PathBuf),
    #[error("external file looks binary (contains NUL bytes): {0}")]
    Binary(PathBuf),
    #[error("external file is not UTF-8 text: {0}")]
    NonUtf8(PathBuf),
    #[error("external path is not valid UTF-8 and is outside the current path contract: {0:?}")]
    NonUtf8Path(PathBuf),
    #[error("external file changed since it was imported; refusing to overwrite: {0}")]
    Conflict(PathBuf),
    #[error("external cache has unsaved data and cannot be removed safely: {0}")]
    DirtyRemoval(PathBuf),
    #[error("external workspace session is invalid: {0}")]
    InvalidSession(String),
    #[error("external workspace I/O failed at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub fn external_workspace_root() -> Result<PathBuf, ExternalWorkspaceError> {
    ProjectDirs::from("io", "inkvault", "InkVault")
        .map(|dirs| dirs.data_local_dir().join("external-vault-v1"))
        .ok_or(ExternalWorkspaceError::MissingSystemDirectory)
}

pub fn ensure_external_workspace_root() -> Result<PathBuf, ExternalWorkspaceError> {
    let root = external_workspace_root()?;
    fs::create_dir_all(root.join(".inkvault")).map_err(|source| ExternalWorkspaceError::Io {
        path: root.clone(),
        source,
    })?;
    ensure_marker(&root)?;
    Ok(root)
}

#[must_use]
pub fn is_external_workspace_root(root: &Path) -> bool {
    marker_path(root).is_file()
}

/// Open the managed workspace without importing a new external file. This is used by the
/// dedicated Vault chooser entry and deliberately keeps the workspace out of normal recents.
pub fn open_external_workspace() -> Result<PreparedExternalWorkspace, ExternalWorkspaceError> {
    let root = ensure_external_workspace_root()?;
    let mut session = load_external_session(&root)?;
    refresh_missing_entries(&root, &mut session)?;
    save_external_session(&root, &session)?;
    let active_relative_path = session
        .entries
        .iter()
        .rev()
        .find(|entry| entry.cache_fingerprint.is_some())
        .map(|entry| entry.cache_relative_path.clone());
    Ok(PreparedExternalWorkspace {
        root,
        session,
        active_relative_path,
    })
}

pub fn prepare_external_workspace(
    paths: &[PathBuf],
) -> Result<PreparedExternalWorkspace, ExternalWorkspaceError> {
    if paths.is_empty() {
        return open_external_workspace();
    }
    let root = ensure_external_workspace_root()?;
    let mut session = load_external_session(&root)?;
    let mut active_relative_path = None;
    for path in paths {
        active_relative_path = Some(import_one(&root, &mut session, path)?);
    }
    refresh_missing_entries(&root, &mut session)?;
    save_external_session(&root, &session)?;
    Ok(PreparedExternalWorkspace {
        root,
        session,
        active_relative_path,
    })
}

/// Create an unsourced Markdown mirror. Content is durable in the managed vault immediately;
/// Cmd+S may later attach an external source without changing mirror identity or organization.
///
/// `display_name` is the reader's word for a note with no name yet, and it is an argument for the same
/// reason [`crate::vault::create_note`] takes its stem as one (iteration 96, item 1): the core holds no
/// translatable text, so a localized name can only arrive from the app.
pub fn create_unsourced_mirror(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
    parent: Option<&VaultRelativePath>,
    display_name: &str,
) -> Result<VaultRelativePath, ExternalWorkspaceError> {
    let entry = create_unsourced_mirror_entry(root, session, parent, display_name)?;
    let relative = entry.cache_relative_path.clone();
    session.entries.push(entry);
    save_external_session(root, session)?;
    Ok(relative)
}

/// Create only the durable mirror file and return its metadata entry. The caller may merge the
/// entry into the live session on its owner thread. This avoids a stale background session clone
/// overwriting a newer external-path/fingerprint update made by another operation.
pub fn create_unsourced_mirror_entry(
    root: &Path,
    session: &ExternalWorkspaceSession,
    parent: Option<&VaultRelativePath>,
    display_name: &str,
) -> Result<ExternalEntry, ExternalWorkspaceError> {
    let (entry_id, mirror_file_name) = allocate_mirror_identity(root, session, None)?;
    let relative = parent.map_or_else(
        || VaultRelativePath(Utf8PathBuf::from(&mirror_file_name)),
        |parent| VaultRelativePath(parent.0.join(&mirror_file_name)),
    );
    let cache_path = root.join(relative.0.as_std_path());
    create_empty_new(&cache_path)?;
    let fingerprint = ContentFingerprint::from_bytes(b"");
    Ok(ExternalEntry {
        entry_id,
        mirror_file_name,
        original_path: None,
        cache_relative_path: relative.clone(),
        display_name: display_name.into(),
        language: DocumentLanguage::Markdown,
        base_external_fingerprint: None,
        observed_external_fingerprint: None,
        cache_fingerprint: Some(fingerprint),
        original_missing: false,
    })
}

pub fn save_external_session(
    root: &Path,
    session: &ExternalWorkspaceSession,
) -> Result<(), ExternalWorkspaceError> {
    let path = session_path(root);
    let bytes = serde_json::to_vec_pretty(session)
        .map_err(|error| ExternalWorkspaceError::InvalidSession(error.to_string()))?;
    atomic_write(&path, &bytes)
}

pub fn export_external_entry(
    root: &Path,
    entry: &ExternalEntry,
) -> Result<ExternalEntry, ExternalWorkspaceError> {
    let Some(target) = entry.original_path.as_deref() else {
        return Err(ExternalWorkspaceError::InvalidSession(
            "unsourced mirror requires a Save As target".into(),
        ));
    };
    export_external_entry_to(root, entry, target)
}

/// Attach/export a mirror to a concrete external path. Unsourced entries never overwrite an
/// existing target; sourced entries retain fingerprint-based lost-update protection.
pub fn export_external_entry_to(
    root: &Path,
    entry: &ExternalEntry,
    requested_target: &Path,
) -> Result<ExternalEntry, ExternalWorkspaceError> {
    let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
    let cache = read_external_text(&cache_path)?;
    let cache_fingerprint = ContentFingerprint::from_bytes(&cache);
    let target = absolute_target_path(requested_target)?;
    if target.starts_with(root) {
        return Err(ExternalWorkspaceError::InvalidSession(
            "external source must stay outside InkVault's managed mirror Vault".into(),
        ));
    }
    let observed = fingerprint_if_regular_file(&target)?;

    if entry.original_path.is_none() && observed.is_some() {
        return Err(ExternalWorkspaceError::Conflict(target));
    }
    if entry.original_path.is_some() {
        if observed.is_some()
            && entry.base_external_fingerprint.is_some()
            && observed != entry.base_external_fingerprint
        {
            return Err(ExternalWorkspaceError::Conflict(target));
        }
        if observed.is_some() && entry.base_external_fingerprint.is_none() {
            return Err(ExternalWorkspaceError::Conflict(target));
        }
    }

    atomic_write(&target, &cache)?;
    let mut updated = entry.clone();
    updated.original_path = Some(target.clone());
    updated.base_external_fingerprint = Some(cache_fingerprint);
    updated.observed_external_fingerprint = Some(cache_fingerprint);
    updated.cache_fingerprint = Some(cache_fingerprint);
    updated.original_missing = false;
    updated.display_name = display_name_from_path(&target)
        .unwrap_or_else(|| display_name_from_source(std::str::from_utf8(&cache).unwrap_or("")));
    updated.language = DocumentLanguage::from_original_path(&target);
    Ok(updated)
}

pub fn remove_external_entry_if_safe(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
    relative: &VaultRelativePath,
) -> Result<(), ExternalWorkspaceError> {
    // Re-observe both the mirror and external source immediately before a destructive history
    // removal. Stored fingerprints alone may be stale if the mirror changed outside the editor.
    refresh_missing_entries(root, session)?;
    let Some(index) = session
        .entries
        .iter()
        .position(|entry| &entry.cache_relative_path == relative)
    else {
        return Ok(());
    };
    // An unsourced mirror may be the only durable copy of the user's text. Treat it like a dirty
    // outward buffer: history removal is safe without a discard flow only when the mirror and its
    // external source are synchronized.
    if session.entries[index].status() != ExternalFileStatus::Synced {
        let path = session.entries[index]
            .original_path
            .clone()
            .unwrap_or_else(|| root.join(relative.0.as_std_path()));
        return Err(ExternalWorkspaceError::DirtyRemoval(path));
    }
    let cache = root.join(session.entries[index].cache_relative_path.0.as_std_path());
    if cache.exists() {
        fs::remove_file(&cache).map_err(|source| ExternalWorkspaceError::Io {
            path: cache,
            source,
        })?;
    }
    session.entries.remove(index);
    save_external_session(root, session)
}

/// Permanently remove a managed mirror and its metadata without touching the external source.
///
/// This is the explicit discard path for dirty/conflicting/unsourced entries. Callers must provide
/// their own user confirmation before invoking it; unlike `remove_external_entry_if_safe`, this
/// intentionally does not require the mirror to be synchronized first.
pub fn discard_external_entry(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
    relative: &VaultRelativePath,
) -> Result<(), ExternalWorkspaceError> {
    let Some(index) = session
        .entries
        .iter()
        .position(|entry| &entry.cache_relative_path == relative)
    else {
        return Ok(());
    };
    let cache = root.join(session.entries[index].cache_relative_path.0.as_std_path());
    if cache.exists() {
        fs::remove_file(&cache).map_err(|source| ExternalWorkspaceError::Io {
            path: cache,
            source,
        })?;
    }
    session.entries.remove(index);
    save_external_session(root, session)
}

fn import_one(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
    requested: &Path,
) -> Result<VaultRelativePath, ExternalWorkspaceError> {
    let original = requested
        .canonicalize()
        .map_err(|source| match source.kind() {
            std::io::ErrorKind::NotFound => {
                ExternalWorkspaceError::Missing(requested.to_path_buf())
            }
            _ => ExternalWorkspaceError::Io {
                path: requested.to_path_buf(),
                source,
            },
        })?;
    if original.to_str().is_none() {
        return Err(ExternalWorkspaceError::NonUtf8Path(original));
    }
    if original.starts_with(root) {
        return Err(ExternalWorkspaceError::InvalidSession(
            "a managed mirror cannot be imported as its own external source".into(),
        ));
    }
    let bytes = read_external_text(&original)?;
    let observed = ContentFingerprint::from_bytes(&bytes);

    if let Some(entry) = session
        .entries
        .iter_mut()
        .find(|entry| entry.original_path.as_deref() == Some(original.as_path()))
    {
        let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
        match read_external_text(&cache_path) {
            Ok(cache) => {
                let cache_fingerprint = ContentFingerprint::from_bytes(&cache);
                if Some(cache_fingerprint) == entry.base_external_fingerprint {
                    atomic_write(&cache_path, &bytes)?;
                    entry.cache_fingerprint = Some(observed);
                    entry.base_external_fingerprint = Some(observed);
                } else {
                    entry.cache_fingerprint = Some(cache_fingerprint);
                }
            }
            Err(ExternalWorkspaceError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound =>
            {
                atomic_write(&cache_path, &bytes)?;
                entry.cache_fingerprint = Some(observed);
                entry.base_external_fingerprint = Some(observed);
            }
            Err(error) => return Err(error),
        }
        entry.observed_external_fingerprint = Some(observed);
        entry.original_missing = false;
        entry.display_name =
            display_name_from_path(&original).unwrap_or_else(|| UNTITLED_DISPLAY_NAME.into());
        entry.language = DocumentLanguage::from_original_path(&original);
        return Ok(entry.cache_relative_path.clone());
    }

    let (entry_id, mirror_file_name) = allocate_mirror_identity(root, session, Some(&original))?;
    let cache_relative_path = VaultRelativePath(Utf8PathBuf::from(&mirror_file_name));
    let cache_path = root.join(cache_relative_path.0.as_std_path());
    atomic_write(&cache_path, &bytes)?;
    session.entries.push(ExternalEntry {
        entry_id,
        mirror_file_name,
        original_path: Some(original.clone()),
        cache_relative_path: cache_relative_path.clone(),
        display_name: display_name_from_path(&original)
            .unwrap_or_else(|| UNTITLED_DISPLAY_NAME.into()),
        language: DocumentLanguage::from_original_path(&original),
        base_external_fingerprint: Some(observed),
        observed_external_fingerprint: Some(observed),
        cache_fingerprint: Some(observed),
        original_missing: false,
    });
    Ok(cache_relative_path)
}

/// Re-check only whether each mirror and its external source still **exist**.
///
/// [`refresh_missing_entries`] reads every mirror and every external file. That is the right cost
/// when the workspace is opened, and the wrong cost on a timer or on every window activation — but a
/// file that was *deleted* is exactly the change a watcher cannot report once its event has been
/// missed, and it is the change the reader notices. This pass answers only the existence question,
/// with a `stat` per file and no content read at all, so it is cheap enough to run whenever the
/// window comes back.
///
/// It is deliberately **add-only**: it can establish that something is gone, and it can never
/// retract that news. Retracting it would mean knowing the new content — a read this pass exists to
/// avoid — and guessing would either claim "in step" about a file nobody has looked at or invent a
/// conflict. The full refresh, on workspace open, is where news is retracted.
///
/// The mirror-filename repair [`refresh_missing_entries`] performs is left out on purpose: a mirror
/// that *moved* is a migration concern, and looking for it means walking the vault root on every
/// pass. A missing mirror is simply reported as such.
///
/// Returns whether anything changed, so a caller can skip a repaint. Nothing is written to disk:
/// the session file is persisted by the paths that already own it.
pub fn reobserve_external_existence(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
) -> Result<bool, ExternalWorkspaceError> {
    let mut changed = false;
    for entry in &mut session.entries {
        let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
        // A missing mirror is a fact this pass can establish: drop the stored content fingerprint so
        // `status()` answers `MissingCache`. A *present* mirror cannot be confirmed without reading
        // it, so a fingerprint that is already `None` is left alone rather than guessed at.
        if entry.cache_fingerprint.is_some() && !cache_path.is_file() {
            entry.cache_fingerprint = None;
            changed = true;
        }
        if let Some(original_path) = entry.original_path.as_ref()
            && !entry.original_missing
            && !original_path.is_file()
        {
            entry.original_missing = true;
            // The stored observation describes a file that is not there; keep it in step with the
            // full refresh so nothing downstream compares a live mirror against a stale fingerprint.
            entry.observed_external_fingerprint = None;
            changed = true;
        }
    }
    Ok(changed)
}

fn refresh_missing_entries(
    root: &Path,
    session: &mut ExternalWorkspaceSession,
) -> Result<(), ExternalWorkspaceError> {
    // Never drop metadata merely because a mirror is not at its recorded presentation path. First
    // repair by the stable opaque mirror filename; if it truly disappeared, keep the entry as
    // MissingCache so the external association can still be diagnosed/recovered.
    for entry in &mut session.entries {
        let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
        if !cache_path.is_file()
            && !entry.mirror_file_name.is_empty()
            && let Some(found) = find_mirror_by_file_name(root, &entry.mirror_file_name)?
        {
            entry.cache_relative_path = relative_from_root(root, &found)?;
        }

        let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
        entry.cache_fingerprint = match read_external_text(&cache_path) {
            Ok(cache) => Some(ContentFingerprint::from_bytes(&cache)),
            Err(ExternalWorkspaceError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound =>
            {
                None
            }
            Err(error) => return Err(error),
        };

        if let Some(original_path) = entry.original_path.as_ref() {
            let observed = fingerprint_if_regular_file(original_path)?;
            entry.observed_external_fingerprint = observed;
            entry.original_missing = observed.is_none();
            if entry.display_name.is_empty() {
                entry.display_name = display_name_from_path(original_path)
                    .unwrap_or_else(|| UNTITLED_DISPLAY_NAME.into());
            }
        } else {
            entry.observed_external_fingerprint = None;
            entry.original_missing = false;
            if entry.display_name.is_empty() {
                entry.display_name = read_external_text(&cache_path)
                    .ok()
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .map(|source| display_name_from_source(&source))
                    .unwrap_or_else(|| UNTITLED_DISPLAY_NAME.into());
            }
        }
    }
    Ok(())
}

fn allocate_mirror_identity(
    root: &Path,
    session: &ExternalWorkspaceSession,
    seed_path: Option<&Path>,
) -> Result<(String, String), ExternalWorkspaceError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let pid = std::process::id();
    let origin = seed_path.map_or_else(
        || "scratch".to_owned(),
        |path| path.to_string_lossy().into_owned(),
    );
    for attempt in 0u32..1024 {
        let seed = format!("{origin}:{now}:{pid}:{attempt}");
        let digest = blake3::hash(seed.as_bytes()).to_hex().to_string();
        let entry_id = digest[..32].to_owned();
        let mirror_file_name = format!("{entry_id}.md");
        if !session
            .entries
            .iter()
            .any(|entry| entry.entry_id == entry_id)
            && find_mirror_by_file_name(root, &mirror_file_name)?.is_none()
        {
            return Ok((entry_id, mirror_file_name));
        }
    }
    Err(ExternalWorkspaceError::InvalidSession(
        "could not allocate a unique external mirror identity".into(),
    ))
}

fn normalize_loaded_session(
    root: &Path,
    mut session: ExternalWorkspaceSession,
) -> Result<ExternalWorkspaceSession, ExternalWorkspaceError> {
    if !(1..=SESSION_VERSION).contains(&session.version) {
        return Err(ExternalWorkspaceError::InvalidSession(format!(
            "unsupported external session version {}",
            session.version
        )));
    }
    let legacy_v1 = session.version == 1;
    let legacy_language = session.version < 3;
    for entry in &mut session.entries {
        if entry.entry_id.is_empty() {
            let seed = entry.original_path.as_ref().map_or_else(
                || entry.cache_relative_path.0.to_string(),
                |path| path.to_string_lossy().into_owned(),
            );
            entry.entry_id = blake3::hash(seed.as_bytes()).to_hex().to_string()[..32].to_owned();
        }
        if legacy_v1 {
            migrate_legacy_mirror_identity(root, entry)?;
        } else if entry.mirror_file_name.is_empty() {
            entry.mirror_file_name = entry.cache_relative_path.file_name().to_owned();
        }
        if entry.display_name.is_empty() {
            entry.display_name = entry
                .original_path
                .as_ref()
                .and_then(|path| display_name_from_path(path))
                .unwrap_or_else(|| UNTITLED_DISPLAY_NAME.into());
        }
        if legacy_language {
            entry.language = entry
                .original_path
                .as_deref()
                .map(DocumentLanguage::from_original_path)
                .unwrap_or_default();
        }
        if entry.cache_fingerprint.is_none() {
            let cache_path = root.join(entry.cache_relative_path.0.as_std_path());
            if let Ok(cache) = read_external_text(&cache_path) {
                entry.cache_fingerprint = Some(ContentFingerprint::from_bytes(&cache));
            }
        }
    }
    session.version = SESSION_VERSION;
    Ok(session)
}

fn migrate_legacy_mirror_identity(
    root: &Path,
    entry: &mut ExternalEntry,
) -> Result<(), ExternalWorkspaceError> {
    let legacy_name = entry.cache_relative_path.file_name().to_owned();
    let desired_name = format!("{}.md", entry.entry_id);
    let recorded = root.join(entry.cache_relative_path.0.as_std_path());
    let located = if recorded.is_file() {
        Some(recorded)
    } else {
        find_mirror_by_file_name(root, &legacy_name)?
    };

    let Some(located) = located else {
        // Keep the previous basename as the repair key. If the mirror reappears later, no
        // association is guessed or dropped merely to force the new filename convention.
        entry.mirror_file_name = legacy_name;
        return Ok(());
    };
    let target = located.with_file_name(&desired_name);
    if located != target {
        if target.exists() {
            return Err(ExternalWorkspaceError::InvalidSession(format!(
                "cannot migrate legacy mirror {} because {} already exists",
                located.display(),
                target.display()
            )));
        }
        fs::rename(&located, &target).map_err(|source| ExternalWorkspaceError::Io {
            path: located.clone(),
            source,
        })?;
    }
    entry.cache_relative_path = relative_from_root(root, &target)?;
    entry.mirror_file_name = desired_name;
    Ok(())
}

fn find_mirror_by_file_name(
    root: &Path,
    file_name: &str,
) -> Result<Option<PathBuf>, ExternalWorkspaceError> {
    let mut stack = vec![root.to_path_buf()];
    let mut found = None;
    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|source| ExternalWorkspaceError::Io {
            path: directory.clone(),
            source,
        })?;
        for item in entries {
            let item = item.map_err(|source| ExternalWorkspaceError::Io {
                path: directory.clone(),
                source,
            })?;
            let path = item.path();
            let ty = item
                .file_type()
                .map_err(|source| ExternalWorkspaceError::Io {
                    path: path.clone(),
                    source,
                })?;
            if ty.is_dir() {
                if path.file_name().and_then(|name| name.to_str()) == Some(".inkvault") {
                    continue;
                }
                stack.push(path);
            } else if ty.is_file()
                && path.file_name().and_then(|name| name.to_str()) == Some(file_name)
            {
                if found.is_some() {
                    return Err(ExternalWorkspaceError::InvalidSession(format!(
                        "multiple managed mirrors share the stable filename {file_name}"
                    )));
                }
                found = Some(path);
            }
        }
    }
    Ok(found)
}

fn relative_from_root(
    root: &Path,
    path: &Path,
) -> Result<VaultRelativePath, ExternalWorkspaceError> {
    let relative = path.strip_prefix(root).map_err(|_| {
        ExternalWorkspaceError::InvalidSession("mirror escaped managed root".into())
    })?;
    let utf8 = relative
        .to_str()
        .ok_or_else(|| ExternalWorkspaceError::NonUtf8Path(path.to_path_buf()))?;
    Ok(VaultRelativePath(Utf8PathBuf::from(utf8)))
}

fn display_name_from_path(path: &Path) -> Option<String> {
    path.file_stem()
        .or_else(|| path.file_name())
        .and_then(|value| value.to_str())
        .map(|value| truncate_chars(value.trim(), DISPLAY_NAME_MAX_CHARS))
        .filter(|value| !value.is_empty())
}

#[must_use]
pub fn display_name_from_source(source: &str) -> String {
    let candidate = source
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(UNTITLED_DISPLAY_NAME)
        .trim_start_matches('#')
        .trim_start_matches('>')
        .trim_start_matches(['-', '*', '+'])
        .trim();
    let normalized = candidate.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        UNTITLED_DISPLAY_NAME.into()
    } else {
        truncate_chars(&normalized, DISPLAY_NAME_MAX_CHARS)
    }
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_owned();
    }
    value.chars().take(max_chars).collect()
}

fn absolute_target_path(path: &Path) -> Result<PathBuf, ExternalWorkspaceError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .map_err(|source| ExternalWorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })
}

fn read_external_text(path: &Path) -> Result<Vec<u8>, ExternalWorkspaceError> {
    let metadata = fs::metadata(path).map_err(|source| ExternalWorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.is_file() {
        return Err(ExternalWorkspaceError::NotAFile(path.to_path_buf()));
    }
    if metadata.len() > EXTERNAL_FILE_MAX_BYTES {
        return Err(ExternalWorkspaceError::TooLarge(path.to_path_buf()));
    }
    let bytes = fs::read(path).map_err(|source| ExternalWorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if bytes.len() as u64 > EXTERNAL_FILE_MAX_BYTES {
        return Err(ExternalWorkspaceError::TooLarge(path.to_path_buf()));
    }
    if bytes.contains(&0) {
        return Err(ExternalWorkspaceError::Binary(path.to_path_buf()));
    }
    let utf8 = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    if std::str::from_utf8(utf8).is_err() {
        return Err(ExternalWorkspaceError::NonUtf8(path.to_path_buf()));
    }
    Ok(bytes)
}

fn fingerprint_if_regular_file(
    path: &Path,
) -> Result<Option<ContentFingerprint>, ExternalWorkspaceError> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(ExternalWorkspaceError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    if !metadata.is_file() {
        return Ok(None);
    }
    if metadata.len() > EXTERNAL_FILE_MAX_BYTES {
        return Err(ExternalWorkspaceError::TooLarge(path.to_path_buf()));
    }
    let bytes = fs::read(path).map_err(|source| ExternalWorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if bytes.len() as u64 > EXTERNAL_FILE_MAX_BYTES {
        return Err(ExternalWorkspaceError::TooLarge(path.to_path_buf()));
    }
    Ok(Some(ContentFingerprint::from_bytes(&bytes)))
}

fn load_external_session(root: &Path) -> Result<ExternalWorkspaceSession, ExternalWorkspaceError> {
    let path = session_path(root);
    if !path.exists() {
        return Ok(ExternalWorkspaceSession::default());
    }
    let bytes = fs::read(&path).map_err(|source| ExternalWorkspaceError::Io {
        path: path.clone(),
        source,
    })?;
    let session: ExternalWorkspaceSession = serde_json::from_slice(&bytes)
        .map_err(|error| ExternalWorkspaceError::InvalidSession(error.to_string()))?;
    normalize_loaded_session(root, session)
}

fn ensure_marker(root: &Path) -> Result<(), ExternalWorkspaceError> {
    let path = marker_path(root);
    if path.exists() {
        return Ok(());
    }
    atomic_write(&path, b"InkVault managed external workspace v1\n")
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), ExternalWorkspaceError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| ExternalWorkspaceError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let mut file = AtomicWriteFile::open(path).map_err(|source| ExternalWorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    file.write_all(bytes)
        .map_err(|source| ExternalWorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    file.sync_all()
        .map_err(|source| ExternalWorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    file.commit().map_err(|source| ExternalWorkspaceError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn create_empty_new(path: &Path) -> Result<(), ExternalWorkspaceError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| ExternalWorkspaceError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|source| ExternalWorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    file.sync_all()
        .map_err(|source| ExternalWorkspaceError::Io {
            path: path.to_path_buf(),
            source,
        })
}

fn marker_path(root: &Path) -> PathBuf {
    root.join(".inkvault").join(EXTERNAL_WORKSPACE_MARKER)
}

fn session_path(root: &Path) -> PathBuf {
    root.join(".inkvault").join(SESSION_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn prepared_in(root: &Path, original: &Path) -> PreparedExternalWorkspace {
        fs::create_dir_all(root.join(".inkvault")).unwrap();
        ensure_marker(root).unwrap();
        let mut session = ExternalWorkspaceSession::default();
        let relative = import_one(root, &mut session, original).unwrap();
        save_external_session(root, &session).unwrap();
        PreparedExternalWorkspace {
            root: root.to_path_buf(),
            session,
            active_relative_path: Some(relative),
        }
    }

    #[test]
    fn import_keeps_original_untouched_and_uses_opaque_markdown_mirror() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "hello\n").unwrap();
        let workspace_root = temp.path().join("managed");
        let prepared = prepared_in(&workspace_root, &original);
        let relative = prepared.active_relative_path.as_ref().unwrap();
        assert_eq!(fs::read_to_string(&original).unwrap(), "hello\n");
        assert!(relative.file_name().ends_with(".md"));
        assert_ne!(relative.file_name(), "sample.txt.md");
        assert_eq!(prepared.session.entries[0].display_name, "sample");
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::Synced
        );
    }

    #[test]
    fn imported_language_tracks_original_extension_and_survives_mirror_indirection() {
        let temp = tempdir().unwrap();
        let python = temp.path().join("script.py");
        fs::write(&python, "print('ok')\n").unwrap();
        let workspace_root = temp.path().join("managed");
        let prepared = prepared_in(&workspace_root, &python);
        assert_eq!(
            prepared.session.entries[0].language,
            DocumentLanguage::Code("python".into())
        );
        assert!(
            prepared.session.entries[0]
                .cache_relative_path
                .file_name()
                .ends_with(".md")
        );

        assert_eq!(
            DocumentLanguage::from_original_path(Path::new("README")),
            DocumentLanguage::Markdown
        );
        assert_eq!(
            DocumentLanguage::from_original_path(Path::new("notes.txt")),
            DocumentLanguage::PlainText
        );
    }

    #[test]
    fn unsourced_mirror_gets_title_from_content_and_can_attach_source() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("managed");
        fs::create_dir_all(root.join(".inkvault")).unwrap();
        ensure_marker(&root).unwrap();
        let mut session = ExternalWorkspaceSession::default();
        let relative = create_unsourced_mirror(&root, &mut session, None, "Untitled").unwrap();
        let cache = root.join(relative.0.as_std_path());
        fs::write(&cache, "# Draft name\nbody").unwrap();
        let fp = ContentFingerprint::from_bytes(b"# Draft name\nbody");
        assert!(session.mark_cache_saved(&relative, fp, "# Draft name\nbody"));
        assert_eq!(session.entries[0].display_name, "Draft name");
        assert_eq!(session.entries[0].status(), ExternalFileStatus::Unsourced);

        let external = temp.path().join("created.txt");
        let updated = export_external_entry_to(&root, &session.entries[0], &external).unwrap();
        assert_eq!(fs::read_to_string(&external).unwrap(), "# Draft name\nbody");
        assert_eq!(updated.display_name, "created");
        assert_eq!(updated.status(), ExternalFileStatus::Synced);
    }

    #[test]
    fn moved_mirror_repairs_path_without_losing_external_identity() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        let before_id = prepared.session.entries[0].entry_id.clone();
        let before_name = prepared.session.entries[0].mirror_file_name.clone();
        let old = root.join(
            prepared.session.entries[0]
                .cache_relative_path
                .0
                .as_std_path(),
        );
        let nested = root.join("research");
        fs::create_dir_all(&nested).unwrap();
        let moved = nested.join(&before_name);
        fs::rename(old, &moved).unwrap();

        refresh_missing_entries(&root, &mut prepared.session).unwrap();

        assert_eq!(prepared.session.entries[0].entry_id, before_id);
        let canonical_original = original.canonicalize().unwrap();
        assert_eq!(
            prepared.session.entries[0].original_path.as_deref(),
            Some(canonical_original.as_path())
        );
        // Joined, not formatted: a cache path is built by joining onto a prefix, so it carries the
        // platform separator, and an expectation spelled with "/" would only match on macOS and Linux.
        assert_eq!(
            prepared.session.entries[0].cache_relative_path.0,
            camino::Utf8PathBuf::from("research").join(&before_name)
        );
    }

    #[test]
    fn reobserve_reports_a_deleted_original_without_reading_any_content() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::Synced
        );

        fs::remove_file(&original).unwrap();
        let changed = reobserve_external_existence(&root, &mut prepared.session).unwrap();

        assert!(changed, "a deleted source is a change the pass must report");
        assert!(prepared.session.entries[0].original_missing);
        assert_eq!(
            prepared.session.entries[0].observed_external_fingerprint, None,
            "the stored observation describes a file that is no longer there"
        );
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::MissingOriginal
        );

        // Idempotent: the second pass has nothing left to learn, and says so.
        assert!(!reobserve_external_existence(&root, &mut prepared.session).unwrap());
    }

    #[test]
    fn reobserve_is_add_only_and_never_retracts_that_a_source_is_gone() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);

        fs::remove_file(&original).unwrap();
        assert!(reobserve_external_existence(&root, &mut prepared.session).unwrap());
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::MissingOriginal
        );

        // The source comes back byte-for-byte, but confirming that means reading it — a read this
        // pass exists to avoid. It must not retract news it cannot stand behind.
        fs::write(&original, "v1").unwrap();
        assert!(
            !reobserve_external_existence(&root, &mut prepared.session).unwrap(),
            "the pass must not retract news it cannot confirm"
        );
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::MissingOriginal,
            "only the full refresh retracts a missing source"
        );
    }

    #[test]
    fn reobserve_leaves_a_synced_entry_alone_and_reports_a_missing_mirror() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);

        // Everything present: nothing to report, so a caller can skip a repaint.
        assert!(!reobserve_external_existence(&root, &mut prepared.session).unwrap());
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::Synced
        );

        // The mirror itself is gone, but its external source is untouched.
        let mirror = root.join(
            prepared.session.entries[0]
                .cache_relative_path
                .0
                .as_std_path(),
        );
        fs::remove_file(&mirror).unwrap();
        assert!(reobserve_external_existence(&root, &mut prepared.session).unwrap());
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::MissingCache
        );
    }

    #[test]
    fn legacy_v1_session_migrates_without_losing_original_or_mirror() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("legacy.txt");
        fs::write(&original, "legacy body").unwrap();
        let root = temp.path().join("managed");
        let prepared = prepared_in(&root, &original);
        let current_relative = prepared.session.entries[0].cache_relative_path.clone();
        let current_cache = root.join(current_relative.0.as_std_path());
        let legacy_relative = VaultRelativePath(Utf8PathBuf::from("legacy.txt.md"));
        let legacy_cache = root.join(legacy_relative.0.as_std_path());
        fs::rename(&current_cache, &legacy_cache).unwrap();

        let mut value = serde_json::to_value(&prepared.session).unwrap();
        value["version"] = serde_json::json!(1);
        let entry = value["entries"][0].as_object_mut().unwrap();
        entry.remove("entry_id");
        entry.remove("mirror_file_name");
        entry.remove("display_name");
        entry.insert(
            "cache_relative_path".into(),
            serde_json::to_value(&legacy_relative).unwrap(),
        );
        fs::write(
            session_path(&root),
            serde_json::to_vec_pretty(&value).unwrap(),
        )
        .unwrap();

        let migrated = load_external_session(&root).unwrap();
        assert_eq!(migrated.version, SESSION_VERSION);
        let canonical_original = original.canonicalize().unwrap();
        assert_eq!(
            migrated.entries[0].original_path.as_deref(),
            Some(canonical_original.as_path())
        );
        assert!(!migrated.entries[0].entry_id.is_empty());
        assert_eq!(
            migrated.entries[0].mirror_file_name,
            format!("{}.md", migrated.entries[0].entry_id)
        );
        assert_eq!(
            migrated.entries[0].cache_relative_path.file_name(),
            migrated.entries[0].mirror_file_name
        );
        assert!(!legacy_cache.exists());
        assert!(
            root.join(migrated.entries[0].cache_relative_path.0.as_std_path())
                .is_file()
        );
        assert_eq!(migrated.entries[0].display_name, "legacy");
    }

    #[test]
    fn ambiguous_duplicate_mirror_repair_fails_closed() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        let mirror_name = prepared.session.entries[0].mirror_file_name.clone();
        let old = root.join(
            prepared.session.entries[0]
                .cache_relative_path
                .0
                .as_std_path(),
        );
        fs::remove_file(old).unwrap();
        for folder in ["a", "b"] {
            let directory = root.join(folder);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join(&mirror_name), "v1").unwrap();
        }

        assert!(matches!(
            refresh_missing_entries(&root, &mut prepared.session),
            Err(ExternalWorkspaceError::InvalidSession(message))
                if message.contains("multiple managed mirrors")
        ));
    }

    #[test]
    fn dirty_cache_survives_reimport_and_external_change_becomes_conflict() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        let entry = prepared.session.entries[0].clone();
        let cache = root.join(entry.cache_relative_path.0.as_std_path());
        fs::write(&cache, "local edit").unwrap();
        fs::write(&original, "external edit").unwrap();
        import_one(&root, &mut prepared.session, &original).unwrap();
        refresh_missing_entries(&root, &mut prepared.session).unwrap();
        assert_eq!(fs::read_to_string(cache).unwrap(), "local edit");
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::Conflict
        );
    }

    #[test]
    fn empty_dirty_cache_is_not_replaced_on_reimport() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "important text").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        let cache = root.join(
            prepared.session.entries[0]
                .cache_relative_path
                .0
                .as_std_path(),
        );
        fs::write(&cache, b"").unwrap();
        import_one(&root, &mut prepared.session, &original).unwrap();
        refresh_missing_entries(&root, &mut prepared.session).unwrap();
        assert!(fs::read(&cache).unwrap().is_empty());
        assert_eq!(
            prepared.session.entries[0].status(),
            ExternalFileStatus::Dirty
        );
    }

    #[test]
    fn export_refuses_changed_external_file_but_recreates_a_missing_original() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let prepared = prepared_in(&root, &original);
        let entry = prepared.session.entries[0].clone();
        let cache = root.join(entry.cache_relative_path.0.as_std_path());
        fs::write(&cache, "local").unwrap();
        fs::write(&original, "external").unwrap();
        assert!(matches!(
            export_external_entry(&root, &entry),
            Err(ExternalWorkspaceError::Conflict(_))
        ));
        fs::remove_file(&original).unwrap();
        let updated = export_external_entry(&root, &entry).unwrap();
        assert_eq!(fs::read_to_string(&original).unwrap(), "local");
        assert_eq!(updated.status(), ExternalFileStatus::Synced);
    }

    #[test]
    fn unsourced_save_as_never_overwrites_existing_target() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("managed");
        fs::create_dir_all(root.join(".inkvault")).unwrap();
        ensure_marker(&root).unwrap();
        let mut session = ExternalWorkspaceSession::default();
        create_unsourced_mirror(&root, &mut session, None, "Untitled").unwrap();
        let target = temp.path().join("existing.txt");
        fs::write(&target, "keep").unwrap();
        assert!(matches!(
            export_external_entry_to(&root, &session.entries[0], &target),
            Err(ExternalWorkspaceError::Conflict(path)) if path == target
        ));
        assert_eq!(fs::read_to_string(target).unwrap(), "keep");
    }

    #[test]
    fn unsourced_mirror_cannot_be_removed_as_history_without_an_external_copy() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("managed");
        fs::create_dir_all(root.join(".inkvault")).unwrap();
        ensure_marker(&root).unwrap();
        let mut session = ExternalWorkspaceSession::default();
        let relative = create_unsourced_mirror(&root, &mut session, None, "Untitled").unwrap();
        let cache = root.join(relative.0.as_std_path());
        fs::write(&cache, "only durable copy").unwrap();
        let fingerprint = ContentFingerprint::from_bytes(b"only durable copy");
        assert!(session.mark_cache_saved(&relative, fingerprint, "only durable copy"));

        assert!(matches!(
            remove_external_entry_if_safe(&root, &mut session, &relative),
            Err(ExternalWorkspaceError::DirtyRemoval(path)) if path == cache
        ));
        assert_eq!(fs::read_to_string(cache).unwrap(), "only durable copy");
        assert_eq!(session.entries.len(), 1);
    }

    #[test]
    fn explicit_discard_removes_only_the_mirror_and_metadata() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "external source").unwrap();
        let root = temp.path().join("managed");
        let mut prepared = prepared_in(&root, &original);
        let relative = prepared.session.entries[0].cache_relative_path.clone();
        let cache = root.join(relative.0.as_std_path());
        fs::write(&cache, "local-only edit").unwrap();

        discard_external_entry(&root, &mut prepared.session, &relative).unwrap();

        assert!(!cache.exists());
        assert_eq!(fs::read_to_string(&original).unwrap(), "external source");
        assert!(prepared.session.entries.is_empty());
        assert!(load_external_session(&root).unwrap().entries.is_empty());
    }

    #[test]
    fn oversized_cache_is_never_exported_to_the_original() {
        let temp = tempdir().unwrap();
        let original = temp.path().join("sample.txt");
        fs::write(&original, "v1").unwrap();
        let root = temp.path().join("managed");
        let prepared = prepared_in(&root, &original);
        let entry = prepared.session.entries[0].clone();
        let cache = root.join(entry.cache_relative_path.0.as_std_path());
        let file = fs::OpenOptions::new().write(true).open(&cache).unwrap();
        file.set_len(EXTERNAL_FILE_MAX_BYTES + 1).unwrap();
        assert!(matches!(
            export_external_entry(&root, &entry),
            Err(ExternalWorkspaceError::TooLarge(path)) if path == cache
        ));
        assert_eq!(fs::read_to_string(&original).unwrap(), "v1");
    }

    #[test]
    fn binary_and_oversized_files_are_rejected_before_cache_creation() {
        let temp = tempdir().unwrap();
        let binary = temp.path().join("binary.dat");
        fs::write(&binary, b"a\0b").unwrap();
        assert!(matches!(
            read_external_text(&binary),
            Err(ExternalWorkspaceError::Binary(_))
        ));

        let huge = temp.path().join("huge.txt");
        let file = fs::File::create(&huge).unwrap();
        file.set_len(EXTERNAL_FILE_MAX_BYTES + 1).unwrap();
        assert!(matches!(
            read_external_text(&huge),
            Err(ExternalWorkspaceError::TooLarge(_))
        ));
    }
}
