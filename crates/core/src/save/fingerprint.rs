use serde::{Deserialize, Serialize};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentFingerprint {
    pub blake3: [u8; 32],
    pub len: u64,
}

impl ContentFingerprint {
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            blake3: *blake3::hash(bytes).as_bytes(),
            len: bytes.len() as u64,
        }
    }

    #[must_use]
    pub fn short_hex(&self) -> String {
        self.blake3[..6]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ObservedDiskVersion {
    pub fingerprint: ContentFingerprint,
    pub modified: Option<SystemTime>,
}
