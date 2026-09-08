use super::types::AutomationError;
use inkvault_core::{save::worker::write_copy_atomic, session::config_dir};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::PathBuf};

pub const MAX_AUTOMATION_STORAGE_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug)]
pub struct AutomationStorage {
    path: PathBuf,
    vault_identity: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct StorageEnvelope {
    schema: u32,
    vault_identity: String,
    value: Value,
}

impl AutomationStorage {
    pub fn system(plugin_id: &str, vault_identity: &str) -> Result<Self, AutomationError> {
        if !is_safe_identifier(plugin_id) || plugin_id.len() > 128 {
            return Err(AutomationError::InvalidArgument(
                "plugin id is not a safe storage namespace".into(),
            ));
        }
        if vault_identity.is_empty() || vault_identity.len() > 16 * 1024 {
            return Err(AutomationError::InvalidArgument(
                "vault storage identity is empty or too large".into(),
            ));
        }
        let root = config_dir()
            .unwrap_or_else(|| std::env::temp_dir().join("inkvault"))
            .join("plugins")
            .join("data")
            .join(plugin_id);
        let vault_key = stable_vault_key(vault_identity.as_bytes());
        Ok(Self {
            path: root.join(format!("{vault_key}.json")),
            vault_identity: vault_identity.to_owned(),
        })
    }

    pub fn load(&self) -> Result<Value, AutomationError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Value::Null),
            Err(error) => return Err(AutomationError::Internal(error.to_string())),
        };
        if bytes.len() > MAX_AUTOMATION_STORAGE_BYTES {
            return Err(AutomationError::Policy(
                "stored plugin data exceeds the vault-scoped quota".into(),
            ));
        }
        let envelope: StorageEnvelope = serde_json::from_slice(&bytes)
            .map_err(|error| AutomationError::Internal(format!("invalid plugin data: {error}")))?;
        if envelope.schema != 1 {
            return Err(AutomationError::Unsupported(format!(
                "unsupported plugin storage envelope schema {}",
                envelope.schema
            )));
        }
        if envelope.vault_identity != self.vault_identity {
            return Err(AutomationError::Internal(
                "vault storage key collision detected; refusing to expose another vault's data"
                    .into(),
            ));
        }
        Ok(envelope.value)
    }

    pub fn save(&self, value: &Value) -> Result<(), AutomationError> {
        let envelope = StorageEnvelope {
            schema: 1,
            vault_identity: self.vault_identity.clone(),
            value: value.clone(),
        };
        let bytes = serde_json::to_vec(&envelope)
            .map_err(|error| AutomationError::InvalidArgument(error.to_string()))?;
        if bytes.len() > MAX_AUTOMATION_STORAGE_BYTES {
            return Err(AutomationError::Policy(format!(
                "plugin data is {} bytes; vault-scoped quota is {MAX_AUTOMATION_STORAGE_BYTES}",
                bytes.len()
            )));
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| AutomationError::Internal(error.to_string()))?;
        }
        write_copy_atomic(&self.path, &bytes).map_err(AutomationError::Internal)
    }

    pub fn clear(&self) -> Result<(), AutomationError> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(AutomationError::Internal(error.to_string())),
        }
    }

    #[cfg(test)]
    fn at(path: PathBuf, vault_identity: &str) -> Self {
        Self {
            path,
            vault_identity: vault_identity.to_owned(),
        }
    }
}

fn stable_vault_key(bytes: &[u8]) -> String {
    // Two independent FNV-1a streams give a deterministic 128-bit filesystem key without adding
    // a crypto dependency. The full vault identity remains inside the envelope and is checked on
    // every read, so a theoretical hash collision fails closed rather than mixing vault data.
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut left = 0xcbf2_9ce4_8422_2325_u64;
    let mut right = 0x8422_2325_cbf2_9ce4_u64;
    for byte in bytes {
        left ^= u64::from(*byte);
        left = left.wrapping_mul(PRIME);
        right ^= u64::from(*byte).wrapping_add(0x9d);
        right = right.rotate_left(5).wrapping_mul(PRIME);
    }
    format!("{left:016x}{right:016x}")
}

fn is_safe_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some(first) = bytes.first().copied() else {
        return false;
    };
    let Some(last) = bytes.last().copied() else {
        return false;
    };
    let edge = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    edge(first)
        && edge(last)
        && !value.contains("..")
        && bytes
            .iter()
            .all(|byte| edge(*byte) || matches!(byte, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "inkvault-automation-storage-{}-{nonce}",
                std::process::id()
            ))
            .join(name)
    }

    #[test]
    fn storage_round_trip_is_vault_scoped_and_bounded() {
        let path = temp_file("data.json");
        let storage = AutomationStorage::at(path.clone(), "vault-a");
        storage
            .save(&serde_json::json!({"enabled": true}))
            .expect("save");
        assert_eq!(storage.load().expect("load")["enabled"], true);

        let other_vault = AutomationStorage::at(path.clone(), "vault-b");
        assert!(matches!(
            other_vault.load(),
            Err(AutomationError::Internal(_))
        ));
        storage.clear().expect("clear");
        let _ = path
            .parent()
            .and_then(|parent| fs::remove_dir_all(parent).ok());
    }

    #[test]
    fn stable_key_is_deterministic_and_not_plaintext_identity() {
        let first = stable_vault_key(b"/Users/alice/Notes");
        assert_eq!(first, stable_vault_key(b"/Users/alice/Notes"));
        assert_ne!(first, stable_vault_key(b"/Users/alice/Other"));
        assert!(!first.contains("alice"));
    }
}
