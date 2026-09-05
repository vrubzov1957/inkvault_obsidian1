use crate::{CoreError, CoreResult, VaultRoot};
use directories::ProjectDirs;
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
};

pub struct VaultInstanceLock {
    _file: File,
    pub cache_dir: PathBuf,
}

impl VaultInstanceLock {
    pub fn acquire(root: &VaultRoot) -> CoreResult<Self> {
        let cache_dir = cache_dir_for_vault(&root.native)?;
        fs::create_dir_all(&cache_dir).map_err(|e| crate::errors::io_error(&cache_dir, e))?;
        let lock_path = cache_dir.join("vault.lock");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| crate::errors::io_error(&lock_path, e))?;
        file.try_lock_exclusive().map_err(|_| {
            CoreError::Metadata("This vault is already open in another InkVault process.".into())
        })?;
        Ok(Self {
            _file: file,
            cache_dir,
        })
    }
}

pub fn cache_dir_for_vault(root: &Path) -> CoreResult<PathBuf> {
    let dirs = ProjectDirs::from("io", "inkvault", "InkVault")
        .ok_or_else(|| CoreError::Metadata("platform cache directory unavailable".into()))?;
    Ok(dirs.cache_dir().join("vaults").join(vault_key(root)))
}

#[must_use]
pub fn vault_key(root: &Path) -> String {
    let bytes = native_path_bytes(root);
    let hex = blake3::hash(&bytes).to_hex().to_string();
    hex[..24].to_owned()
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
