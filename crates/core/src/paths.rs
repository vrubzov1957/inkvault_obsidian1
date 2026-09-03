use crate::{CoreError, CoreResult, FileId};
use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct VaultRoot {
    pub native: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VaultRelativePath(pub Utf8PathBuf);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultEntryKind {
    Folder,
    Markdown,
    Image,
    Unsupported,
}

#[derive(Clone, Debug)]
pub struct TrackedFile {
    pub id: FileId,
    pub relative_path: VaultRelativePath,
    pub kind: VaultEntryKind,
}

impl VaultRoot {
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        let path = path.as_ref();
        if !path.is_dir() {
            return Err(CoreError::NotDirectory(path.to_path_buf()));
        }
        let canonical = path
            .canonicalize()
            .map_err(|e| crate::errors::io_error(path, e))?;
        Ok(Self { native: canonical })
    }

    pub fn relative_utf8(&self, path: &Path) -> CoreResult<VaultRelativePath> {
        let rel = path
            .strip_prefix(&self.native)
            .map_err(|_| CoreError::OutsideVault(path.to_path_buf()))?;
        let rel = Utf8PathBuf::from_path_buf(rel.to_path_buf()).map_err(CoreError::NonUtf8Path)?;
        Ok(VaultRelativePath(rel))
    }

    #[must_use]
    pub fn resolve(&self, rel: &VaultRelativePath) -> PathBuf {
        self.native.join(rel.0.as_std_path())
    }
}

impl VaultRelativePath {
    #[must_use]
    pub fn file_name(&self) -> &str {
        self.0.file_name().unwrap_or("")
    }

    #[must_use]
    pub fn parent(&self) -> Option<&Utf8Path> {
        self.0.parent()
    }
}
