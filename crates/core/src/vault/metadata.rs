use crate::{CoreError, CoreResult};
use atomic_write_file::AtomicWriteFile;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultMetadata {
    pub schema: u32,
    pub vault_id: String,
    pub created_unix_ms: u128,
    pub last_opened_with: String,
}

pub fn ensure_metadata(root: &Path, app_version: &str) -> CoreResult<VaultMetadata> {
    let dir = root.join(".inkvault");
    fs::create_dir_all(&dir).map_err(|e| crate::errors::io_error(&dir, e))?;
    let path = dir.join("vault.json");
    if path.exists() {
        let bytes = fs::read(&path).map_err(|e| crate::errors::io_error(&path, e))?;
        let mut metadata: VaultMetadata =
            serde_json::from_slice(&bytes).map_err(|e| CoreError::Metadata(e.to_string()))?;
        if metadata.schema != 1 {
            return Err(CoreError::Metadata(format!(
                "unsupported schema {}",
                metadata.schema
            )));
        }
        if metadata.last_opened_with != app_version {
            metadata.last_opened_with = app_version.to_owned();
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
        schema: 1,
        vault_id,
        created_unix_ms,
        last_opened_with: app_version.to_owned(),
    };
    write_metadata(&path, &metadata)?;
    Ok(metadata)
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
