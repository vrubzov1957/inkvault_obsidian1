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
