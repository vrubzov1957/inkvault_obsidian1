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

/// Turn a host-relative `Path` into the logical, slash-separated spelling every storage backend
/// validates.
///
/// `Utf8PathBuf::from_path_buf` preserves the host separator, so a Windows scan would answer
/// `notes\daily.md` and `validate_logical_path` would reject it as `InvalidPath` (iteration 119,
/// the Windows CI job). A literal backslash is a legal file-name character on Unix and is left
/// alone there; on Windows it can only be a separator.
pub(crate) fn normalized_relative(relative: &Path) -> Result<Utf8PathBuf, PathBuf> {
    let utf8 = Utf8PathBuf::from_path_buf(relative.to_path_buf())?;
    if cfg!(windows) {
        Ok(Utf8PathBuf::from(utf8.as_str().replace('\\', "/")))
    } else {
        Ok(utf8)
    }
}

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
        let rel = normalized_relative(rel).map_err(CoreError::NonUtf8Path)?;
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

    /// `self` with the `from` prefix replaced by `to`, or `None` when `self` is not under `from`.
    ///
    /// The separator that follows the prefix is dropped before the join. A remainder that still
    /// starts with one is an *absolute* path as far as `Path::join` is concerned, and joining it
    /// replaces the base instead of extending it: on Windows `archive`.join("/a.md") is `\a.md`,
    /// so every descendant of a renamed folder would be rewritten to a path at the vault root
    /// instead of under the new name -- a silently wrong session entry or tree label rather than a
    /// visible failure.
    #[must_use]
    pub fn replacing_prefix(&self, from: &Self, to: &Self) -> Option<Self> {
        if self == from {
            return Some(to.clone());
        }
        let suffix = self.0.strip_prefix(&from.0).ok()?.as_str();
        let suffix = suffix
            .trim_start_matches(std::path::MAIN_SEPARATOR)
            .trim_start_matches('/');
        if suffix.is_empty() {
            return Some(to.clone());
        }
        Some(VaultRelativePath(to.0.join(suffix)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The logical spelling is slash-separated on Windows even though the host hands back
    /// `notes\daily.md`; on Unix a backslash is a legal file-name character and must survive.
    #[test]
    fn a_native_relative_path_becomes_the_logical_spelling() {
        let logical = normalized_relative(Path::new("notes\\daily.md")).expect("utf8");
        if cfg!(windows) {
            assert_eq!(logical.as_str(), "notes/daily.md");
        } else {
            assert_eq!(logical.as_str(), "notes\\daily.md");
        }
    }
}
