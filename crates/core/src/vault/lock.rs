use crate::{CoreError, CoreResult, VaultRoot};
use directories::ProjectDirs;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Who holds a vault's instance lock, as published by the holder (iteration 95, item 1).
///
/// The lock file itself says only "someone is here". This record is what lets the *refused* process
/// say who, and offer to switch to it instead of opening a second window over the same database.
///
/// It is deliberately plain data with no behaviour: the core owns the file, the app owns the loopback
/// endpoint the port names. A record with `activation_port == 0` is a holder that published nothing —
/// an older build, or one whose publish failed — and the app then offers no switch rather than a
/// button that cannot work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultOwner {
    pub pid: u32,
    /// The loopback port the holder's activation endpoint listens on, or 0 when it published none.
    pub activation_port: u16,
    /// The token that endpoint demands. Not a secret in the cryptographic sense — it is a
    /// same-machine handshake that keeps an unrelated local process from driving the window.
    pub activation_token: String,
}

impl VaultOwner {
    /// Whether the app can ask this holder to come forward.
    #[must_use]
    pub fn can_activate(&self) -> bool {
        self.activation_port != 0 && !self.activation_token.is_empty()
    }
}

pub struct VaultInstanceLock {
    _file: File,
    pub cache_dir: PathBuf,
    /// The owner record this process published, removed on drop.
    published_owner: bool,
}

impl VaultInstanceLock {
    pub fn acquire(root: &VaultRoot) -> CoreResult<Self> {
        Self::acquire_path(&root.native)
    }

    /// Acquire the same path-identity lock for a container before password derivation or any
    /// state-dependent read. Unlike `VaultRoot`, this entry point does not imply that the directory
    /// is a plaintext folder and is therefore suitable for encrypted vault bootstrap.
    pub fn acquire_path(path: impl AsRef<Path>) -> CoreResult<Self> {
        let path = path.as_ref();
        let canonical = path
            .canonicalize()
            .map_err(|error| crate::errors::io_error(path, error))?;
        if !canonical.is_dir() {
            return Err(CoreError::NotDirectory(canonical));
        }
        let cache_dir = cache_dir_for_vault(&canonical)?;
        fs::create_dir_all(&cache_dir).map_err(|e| crate::errors::io_error(&cache_dir, e))?;
        let lock_path = cache_dir.join("vault.lock");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| crate::errors::io_error(&lock_path, e))?;
        file.try_lock_exclusive()
            .map_err(|_| CoreError::VaultBusy {
                // The holder publishes its record *after* taking the lock, so a record can lag by a
                // moment. A missing one is therefore an ordinary answer, not an error: the caller still
                // knows the vault is busy, it just cannot name the window.
                owner: read_owner_in(&cache_dir),
            })?;
        Ok(Self {
            _file: file,
            cache_dir,
            published_owner: false,
        })
    }

    /// Publish this process as the vault's owner, for the next process that is refused.
    ///
    /// Best-effort by design: the lock is the authority, and a failed publish costs the refused
    /// process the *name* of the window, not the protection. The caller logs it.
    pub fn publish_owner(&mut self, owner: &VaultOwner) -> CoreResult<()> {
        let path = self.cache_dir.join(OWNER_FILE);
        let bytes = serde_json::to_vec(owner).map_err(|e| CoreError::Metadata(e.to_string()))?;
        fs::write(&path, bytes).map_err(|e| crate::errors::io_error(&path, e))?;
        self.published_owner = true;
        Ok(())
    }
}

impl Drop for VaultInstanceLock {
    fn drop(&mut self) {
        // Only the process that wrote the record may remove it: a second process that was refused
        // never published, and deleting the holder's record as it exits would blind the next one.
        if self.published_owner {
            let _ = fs::remove_file(self.cache_dir.join(OWNER_FILE));
        }
        // The lock itself is released when `_file` closes.
    }
}

const OWNER_FILE: &str = "owner.json";

/// The owner record in `cache_dir`, if one is there and readable.
#[must_use]
pub fn read_owner_in(cache_dir: &Path) -> Option<VaultOwner> {
    let bytes = fs::read(cache_dir.join(OWNER_FILE)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The owner of `root`'s lock **if another process holds it**, without taking or disturbing it.
///
/// This is the question the landing window asks about each vault it is about to draw a row for, and
/// the question it asks again when the reader clicks one. It is answered by asking the filesystem for
/// a *shared* lock: a held exclusive lock refuses it, a free vault grants it and it is released at
/// once. Nothing is created — a vault that was never opened has no lock file, and a probe must not
/// bring one into existence — and nothing is written.
#[must_use]
pub fn vault_owner_if_busy(root: &Path) -> Option<VaultOwner> {
    let cache_dir = cache_dir_for_vault(root).ok()?;
    let lock_path = cache_dir.join("vault.lock");
    let file = File::open(&lock_path).ok()?;
    // Named through the trait on purpose: `std::fs::File` grew inherent lock methods, and an
    // inherent method wins over a trait one. Taking the shared lock through `fs2` and releasing it
    // through `std` (or the other way round) would be two different locks on one handle.
    if fs2::FileExt::try_lock_shared(&file).is_ok() {
        // Nobody holds it exclusively; our shared lock is released here rather than at drop so the
        // window between the probe and the caller's own `acquire` is as short as it can be.
        let _ = fs2::FileExt::unlock(&file);
        return None;
    }
    Some(read_owner_in(&cache_dir).unwrap_or(VaultOwner {
        pid: 0,
        activation_port: 0,
        activation_token: String::new(),
    }))
}

pub fn cache_dir_for_vault(root: &Path) -> CoreResult<PathBuf> {
    let dirs = ProjectDirs::from("io", "inkvault", "InkVault")
        .ok_or_else(|| CoreError::Metadata("platform cache directory unavailable".into()))?;
    Ok(dirs.cache_dir().join("vaults").join(vault_key(root)))
}

/// Path-and-vault-identity namespace for disposable encrypted cache data. This is deliberately
/// separate from the container lock directory: replacing a vault at the same path must not make
/// the new `jti` share old cache state, while two copies with the same `jti` must not share caches.
pub fn encrypted_cache_dir_for_vault(path: &Path, jti: &str) -> CoreResult<PathBuf> {
    if jti.is_empty() || jti.len() > 128 || jti.contains('\0') {
        return Err(CoreError::Metadata(
            "invalid encrypted vault identity".into(),
        ));
    }
    let canonical = path
        .canonicalize()
        .map_err(|error| crate::errors::io_error(path, error))?;
    let lock_namespace = cache_dir_for_vault(&canonical)?;
    let identity = blake3::hash(jti.as_bytes()).to_hex().to_string();
    Ok(lock_namespace.join("encrypted").join(&identity[..24]))
}

/// Outcome of removing a vault's derived cache directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultCacheCleanup {
    /// The derived cache directory was removed; `bytes` is the size measured before deletion.
    Removed { path: PathBuf, bytes: u64 },
    /// There was no cache directory for this vault path.
    Missing { path: PathBuf },
    /// Another live instance holds the vault lock; the cache was left untouched.
    Busy {
        path: PathBuf,
        owner: Option<VaultOwner>,
    },
}

/// Remove the derived cache (index, WAL/SHM, session, owner record and encrypted derived cache) of
/// a vault that is no longer in the reader's list.
///
/// Safety rules:
/// - the key is derived from the canonical vault path when it still exists, else the remembered
///   path, and the target must be the exact `vaults/<key>` directory under InkVault's cache root;
/// - a symlinked or non-directory cache path is refused rather than followed;
/// - the source vault directory is never opened for writing; only the derived cache is removed;
/// - the vault's own `vault.lock` is acquired exclusively first. If any live window (another
///   process or another open description in this one) holds it, the answer is [`Busy`] and nothing
///   is deleted. The directory is renamed aside while the lock is held so a concurrent opener
///   creates a fresh cache instead of racing a half-deleted one.
pub fn remove_vault_cache(root: &Path) -> CoreResult<VaultCacheCleanup> {
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let dirs = ProjectDirs::from("io", "inkvault", "InkVault")
        .ok_or_else(|| CoreError::Metadata("platform cache directory unavailable".into()))?;
    let cache_root = dirs.cache_dir().join("vaults");
    let key = vault_key(&canonical);
    let cache_dir = cache_root.join(&key);
    match fs::symlink_metadata(&cache_dir) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(CoreError::Metadata(format!(
                "refusing to remove non-directory or symlinked vault cache {}",
                cache_dir.display()
            )));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(VaultCacheCleanup::Missing { path: cache_dir });
        }
        Err(error) => return Err(crate::errors::io_error(&cache_dir, error)),
    }
    let bytes = derived_cache_size(&cache_dir);

    let lock_path = cache_dir.join("vault.lock");
    let lock_file = match OpenOptions::new().read(true).write(true).open(&lock_path) {
        Ok(file) => Some(file),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(crate::errors::io_error(&lock_path, error)),
    };
    if let Some(file) = lock_file.as_ref()
        && fs2::FileExt::try_lock_exclusive(file).is_err()
    {
        return Ok(VaultCacheCleanup::Busy {
            owner: read_owner_in(&cache_dir),
            path: cache_dir,
        });
    }

    static CLEANUP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let tombstone = cache_root.join(format!(
        ".{}.cleanup-{}-{}",
        key,
        std::process::id(),
        CLEANUP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    // Renaming works while the lock file is open on Unix; Windows may refuse the rename while the
    // handle is held, in which case direct removal with the lock still held is the fallback.
    let renamed = fs::rename(&cache_dir, &tombstone).is_ok();
    let target = if renamed { &tombstone } else { &cache_dir };
    let removal = fs::remove_dir_all(target);
    drop(lock_file);
    if !renamed && removal.is_err() && cache_dir.exists() {
        // Last resort after the handle closed (some Windows configurations refuse deleting an open
        // file). Re-checking that the old lock file is free is already the state we just dropped.
        let _ = fs::remove_dir_all(&cache_dir);
    }
    if !renamed && cache_dir.exists() {
        return Err(removal.err().map_or_else(
            || {
                CoreError::Metadata(format!(
                    "could not remove vault cache {}",
                    cache_dir.display()
                ))
            },
            |error| crate::errors::io_error(&cache_dir, error),
        ));
    }
    if renamed && tombstone.exists() {
        return Err(CoreError::Metadata(format!(
            "vault cache was detached but its cleanup directory remains at {}",
            tombstone.display()
        )));
    }
    Ok(VaultCacheCleanup::Removed {
        path: cache_dir,
        bytes,
    })
}

fn derived_cache_size(dir: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            total = total.saturating_add(derived_cache_size(&entry.path()));
        } else if metadata.is_file() {
            total = total.saturating_add(metadata.len());
        }
    }
    total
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn root(dir: &tempfile::TempDir) -> VaultRoot {
        VaultRoot::open(dir.path()).expect("vault root")
    }

    /// The two-process rule, proved in one process: an exclusive lock held through one handle is
    /// exactly what a second process's `try_lock_exclusive` sees, and the probe reports the owner the
    /// holder published.
    #[test]
    fn encrypted_cache_identity_is_separate_for_copied_vaults_and_new_jti() {
        let first = tempdir().expect("first vault");
        let second = tempdir().expect("second vault");
        let first_a = encrypted_cache_dir_for_vault(first.path(), "jti-a").expect("cache A");
        let first_b = encrypted_cache_dir_for_vault(first.path(), "jti-b").expect("cache B");
        let second_a = encrypted_cache_dir_for_vault(second.path(), "jti-a").expect("copied cache");
        assert_ne!(first_a, first_b);
        assert_ne!(first_a, second_a);
    }

    #[test]
    fn a_held_vault_is_busy_and_names_its_owner() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        let mut lock = VaultInstanceLock::acquire(&vault).expect("first lock");
        // Busy, but not yet named: the record is published a moment after the lock.
        let unnamed = vault_owner_if_busy(&vault.native).expect("a held vault is busy");
        assert_eq!(unnamed.pid, 0);
        assert!(!unnamed.can_activate());
        // The probe took and released a shared lock, so the holder is intact.
        lock.publish_owner(&VaultOwner {
            pid: 4242,
            activation_port: 5150,
            activation_token: "token".into(),
        })
        .expect("publish");
        let owner = vault_owner_if_busy(&vault.native).expect("busy");
        assert_eq!(owner.pid, 4242);
        assert_eq!(owner.activation_port, 5150);
        assert!(owner.can_activate());

        match VaultInstanceLock::acquire(&vault) {
            Err(CoreError::VaultBusy { owner: Some(owner) }) => {
                assert_eq!(owner.pid, 4242, "the refused process is told who holds it");
            }
            Err(other) => panic!("expected a busy vault, got {other}"),
            // A second acquire in the same process must still be refused; if it succeeds, the lock
            // is not exclusive at all and every other assertion here is meaningless.
            Ok(_) => panic!("a held vault was locked twice"),
        }
    }

    /// A probe on a vault nobody opened must not create the lock file, or every landing window would
    /// leave one behind for a vault the reader never opened.
    #[test]
    fn probing_an_unopened_vault_writes_nothing() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        assert!(vault_owner_if_busy(&vault.native).is_none());
        let cache_dir = cache_dir_for_vault(&vault.native).expect("cache dir");
        assert!(
            !cache_dir.join("vault.lock").exists(),
            "a probe created the lock file"
        );
    }

    /// Dropping the holder removes its record, so the next process sees a free vault rather than a
    /// stale pid it would offer to switch to.
    #[test]
    fn dropping_the_holder_removes_the_record() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        {
            let mut lock = VaultInstanceLock::acquire(&vault).expect("lock");
            lock.publish_owner(&VaultOwner {
                pid: 7,
                activation_port: 9,
                activation_token: "t".into(),
            })
            .expect("publish");
            let cache_dir = lock.cache_dir.clone();
            assert!(cache_dir.join(OWNER_FILE).exists());
        }
        let cache_dir = cache_dir_for_vault(&vault.native).expect("cache dir");
        assert!(
            !cache_dir.join(OWNER_FILE).exists(),
            "record outlived its lock"
        );
        assert!(vault_owner_if_busy(&vault.native).is_none());
    }

    fn write_cache_fixture(vault: &VaultRoot) -> PathBuf {
        let cache_dir = cache_dir_for_vault(&vault.native).expect("cache dir");
        fs::create_dir_all(cache_dir.join("encrypted").join("identity")).expect("cache dirs");
        fs::write(cache_dir.join("index.sqlite"), vec![7u8; 4096]).expect("index fixture");
        fs::write(cache_dir.join("index.sqlite-wal"), b"wal").expect("wal fixture");
        fs::write(cache_dir.join("session.json"), b"{}").expect("session fixture");
        fs::write(cache_dir.join("owner.json"), b"{}").expect("owner fixture");
        fs::write(cache_dir.join("vault.lock"), b"").expect("lock fixture");
        fs::write(
            cache_dir
                .join("encrypted")
                .join("identity")
                .join("index.sqlite"),
            b"enc",
        )
        .expect("encrypted cache fixture");
        cache_dir
    }

    #[test]
    fn removing_a_forgotten_vault_cache_deletes_only_derived_data() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        fs::write(vault.native.join("note.md"), b"source note").expect("source note");
        let cache_dir = write_cache_fixture(&vault);

        let outcome = remove_vault_cache(&vault.native).expect("cleanup");
        assert!(matches!(outcome, VaultCacheCleanup::Removed { bytes, .. } if bytes >= 4096));
        assert!(!cache_dir.exists(), "derived cache directory stays on disk");
        assert_eq!(
            fs::read(vault.native.join("note.md")).expect("source note survived"),
            b"source note"
        );
        // A second cleanup is an idempotent miss.
        assert!(matches!(
            remove_vault_cache(&vault.native).expect("second cleanup"),
            VaultCacheCleanup::Missing { .. }
        ));
    }

    #[test]
    fn removing_a_live_vault_cache_is_refused_while_the_instance_lock_is_held() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        let cache_dir = write_cache_fixture(&vault);
        let _lock = VaultInstanceLock::acquire(&vault).expect("instance lock");
        assert!(matches!(
            remove_vault_cache(&vault.native).expect("cleanup"),
            VaultCacheCleanup::Busy { .. }
        ));
        assert!(cache_dir.join("index.sqlite").exists());
        drop(_lock);
        assert!(matches!(
            remove_vault_cache(&vault.native).expect("cleanup after unlock"),
            VaultCacheCleanup::Removed { .. }
        ));
        assert!(!cache_dir.exists());
    }

    #[test]
    fn removing_a_symlinked_cache_is_refused_and_leaves_its_target() {
        let dir = tempdir().expect("tempdir");
        let vault = root(&dir);
        let cache_dir = cache_dir_for_vault(&vault.native).expect("cache dir");
        let target = dir.path().join("precious");
        fs::create_dir_all(&target).expect("target dir");
        fs::write(target.join("keep.txt"), b"keep").expect("target file");
        if let Some(parent) = cache_dir.parent() {
            fs::create_dir_all(parent).expect("cache parent");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &cache_dir).expect("symlink cache");
        #[cfg(unix)]
        {
            assert!(remove_vault_cache(&vault.native).is_err());
            assert!(target.join("keep.txt").exists());
        }
    }
}
