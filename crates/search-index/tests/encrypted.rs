use inkvault_search_index::{SearchDatabase, SearchError};
use tempfile::tempdir;

#[test]
fn encrypted_open_uses_sqlcipher_and_creates_an_encrypted_database() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("encrypted-index.db");
    let database = SearchDatabase::open_encrypted(&path, &[0x42; 32])
        .expect("SQLCipher must be enabled; encrypted storage must not ship without it");
    assert_eq!(database.document_count().unwrap(), 0);
    drop(database);
    assert!(path.exists());
    let bytes = std::fs::read(&path).unwrap();
    assert_ne!(&bytes[..bytes.len().min(16)], b"SQLite format 3\0");
}

#[test]
fn wrong_key_or_plain_database_is_never_repaired_as_plaintext() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("preexisting.db");
    {
        let plain = SearchDatabase::open(&path).unwrap();
        drop(plain);
    }
    let result = SearchDatabase::open_encrypted(&path, &[0x77; 32]);
    assert!(matches!(
        result,
        Err(SearchError::EncryptedCacheUnavailable)
    ));
    // A failed encrypted open never deletes or overwrites a pre-existing cache file.
    assert!(path.exists());
}

#[test]
fn encrypted_private_state_is_encrypted_at_rest_in_database_and_sidecars() {
    use inkvault_search_index::EncryptedSearchDatabase;

    let temp = tempdir().unwrap();
    let path = temp.path().join("private-state.db");
    let fixture = b"INKVAULT-PLAINTEXT-LEAK-CANARY-4f8c61b7";
    {
        let database = EncryptedSearchDatabase::open(&path, &[0x29; 32])
            .expect("SQLCipher and FTS5 must be available for encrypted vaults");
        database
            .put_private_state("fixture", "known-secret", fixture)
            .unwrap();
        assert_eq!(
            database
                .get_private_state("fixture", "known-secret")
                .unwrap()
                .unwrap()
                .as_slice(),
            fixture
        );
    }

    for suffix in ["", "-wal", "-shm"] {
        let file = std::path::PathBuf::from(format!("{}{}", path.display(), suffix));
        if !file.exists() {
            continue;
        }
        let bytes = std::fs::read(&file).unwrap();
        assert!(
            !bytes.windows(fixture.len()).any(|window| window == fixture),
            "known plaintext leaked into {}",
            file.file_name().unwrap().to_string_lossy()
        );
    }
}

#[cfg(unix)]
#[test]
fn encrypted_open_rejects_database_symlinks_before_sqlite_can_follow_them() {
    use std::os::unix::fs::symlink;

    let temp = tempdir().unwrap();
    let target = temp.path().join("important-file");
    let database = temp.path().join("encrypted.db");
    std::fs::write(&target, b"must remain untouched").unwrap();
    symlink(&target, &database).unwrap();
    assert!(matches!(
        SearchDatabase::open_encrypted(&database, &[0x31; 32]),
        Err(SearchError::EncryptedCacheUnavailable)
    ));
    assert_eq!(
        std::fs::read(&target).unwrap().as_slice(),
        b"must remain untouched"
    );
}
