use super::types::StorageError;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

const CACHE_SALT: &[u8] = b"inkvault/sqlcipher-cache/v1";
const CACHE_INFO_PREFIX: &[u8] = b"inkvault/sqlcipher-cache/v1\0";

/// Derive an app-local SQLCipher key from the unlocked Cryptomator master key.
///
/// Call this only inside the crypto engine's scoped raw-key callback. Never persist the result or
/// include it in logs. The cache identity includes both the Cryptomator `jti` and the canonical
/// container path so two copied vaults do not share an index.
pub fn derive_sqlcipher_cache_key(
    master_key_bytes: &[u8],
    jti: &str,
    canonical_path_bytes: &[u8],
) -> Result<Zeroizing<[u8; 32]>, StorageError> {
    if master_key_bytes.len() != 64
        || jti.is_empty()
        || jti.len() > 128
        || jti.contains('\0')
        || canonical_path_bytes.is_empty()
    {
        return Err(StorageError::InvalidPath);
    }
    let path_hash = blake3::hash(canonical_path_bytes);
    let mut info = Vec::with_capacity(CACHE_INFO_PREFIX.len() + jti.len() + 1 + 32);
    info.extend_from_slice(CACHE_INFO_PREFIX);
    info.extend_from_slice(jti.as_bytes());
    info.push(0);
    info.extend_from_slice(path_hash.as_bytes());

    let hkdf = Hkdf::<Sha256>::new(Some(CACHE_SALT), master_key_bytes);
    let mut key = Zeroizing::new([0u8; 32]);
    hkdf.expand(&info, &mut key[..])
        .map_err(|_| StorageError::EncryptedCacheUnavailable)?;
    info.zeroize();
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zeroize::Zeroize;

    #[test]
    fn cache_key_is_domain_separated_by_jti_and_container_path() {
        let master = [0x5au8; 64];
        let a = derive_sqlcipher_cache_key(&master, "jti-1", b"/vault/a").unwrap();
        let b = derive_sqlcipher_cache_key(&master, "jti-1", b"/vault/b").unwrap();
        let c = derive_sqlcipher_cache_key(&master, "jti-2", b"/vault/a").unwrap();
        assert_ne!(&*a, &*b);
        assert_ne!(&*a, &*c);
    }

    #[test]
    fn invalid_identity_is_rejected() {
        assert!(derive_sqlcipher_cache_key(&[1; 64], "", b"/vault").is_err());
        assert!(derive_sqlcipher_cache_key(&[1; 64], "jti", b"").is_err());
    }

    #[test]
    fn temporary_input_can_be_zeroized_by_the_caller() {
        let mut master = [0xacu8; 64];
        let _key = derive_sqlcipher_cache_key(&master, "jti", b"/vault").unwrap();
        master.zeroize();
        assert!(master.iter().all(|byte| *byte == 0));
    }
}
