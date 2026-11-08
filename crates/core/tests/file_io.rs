use inkvault_core::document::load_note_file;
use std::fs;

#[test]
fn load_note_file_preserves_encoding_metadata_and_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("note.md");
    let raw = b"\xef\xbb\xbfhello\r\nworld\r\n";
    fs::write(&path, raw).unwrap();

    let loaded = load_note_file(&path).unwrap();
    assert_eq!(loaded.decoded.text, "hello\nworld\n");
    assert!(loaded.decoded.had_utf8_bom);
    assert_eq!(loaded.raw_len, raw.len() as u64);
    assert_eq!(
        loaded.fingerprint,
        inkvault_core::save::ContentFingerprint::from_bytes(raw)
    );
}

/// A read through the storage and a scan of the same path must report the same file.
///
/// This is the invariant the search index's health audit stands on: it compares the `(mtime, size)`
/// pair it derives from the vault tree with the pair the index recorded, so a reader that answers a
/// different pair — or `None`, which the index turns into `0` — makes every note permanently
/// "outdated" and the audit can never converge. Measured before iteration 108: 889 full reindexes of
/// 550 notes in one day, because `load_note_from_storage` hard-coded `modified: None`
/// (`docs/working/inkvault-iteration-108-worklog-leak-audit.md` §3, ADR-0234).
#[test]
fn a_storage_read_reports_the_same_mtime_and_size_a_scan_does() {
    use inkvault_core::document::load_note_from_storage;
    use inkvault_core::vault::storage::PlainFolderStorage;
    use inkvault_core::vault::{VaultNodeKind, scan_vault};
    use inkvault_core::{VaultRelativePath, VaultRoot};

    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("note.md"), "hello world").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub/nested.md"), "# nested\n").unwrap();

    let root = VaultRoot::open(dir.path()).unwrap();
    let tree = scan_vault(&root, 1).unwrap();
    let storage = PlainFolderStorage::open(root.clone());
    assert_eq!(
        tree.nodes
            .iter()
            .filter(|node| matches!(node.kind, VaultNodeKind::Markdown))
            .count(),
        2
    );

    for node in tree
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, VaultNodeKind::Markdown))
    {
        let loaded = load_note_from_storage(&storage, &node.relative_path).unwrap();
        assert!(
            loaded.modified.is_some(),
            "{} must report an mtime; a `None` here is what the index stores as 0",
            node.relative_path.0
        );
        assert_eq!(
            loaded.modified, node.modified,
            "{} was read with a different mtime than the scan reported",
            node.relative_path.0
        );
        assert_eq!(
            loaded.stored_len, node.size,
            "{} was read with a different size than the scan reported",
            node.relative_path.0
        );
    }

    // The same two numbers through the other entry point, which the editor uses.
    let direct = load_note_file(&dir.path().join("note.md")).unwrap();
    let relative = VaultRelativePath("note.md".into());
    let through_storage = load_note_from_storage(&storage, &relative).unwrap();
    assert_eq!(direct.modified, through_storage.modified);
    assert_eq!(direct.stored_len, through_storage.stored_len);
    assert_eq!(direct.raw_len, through_storage.raw_len);
}

#[cfg(unix)]
#[test]
fn load_note_file_rejects_symlinked_note() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target.md");
    let link = dir.path().join("link.md");
    fs::write(&target, "hello").unwrap();
    symlink(&target, &link).unwrap();

    let error = load_note_file(&link).unwrap_err();
    assert!(matches!(error, inkvault_core::CoreError::SymlinkNote(_)));
}
