use inkvault_core::{
    DocumentId, FileId, Revision,
    document::{decode_utf8, encode_utf8},
    save::{ContentFingerprint, SaveBase, SaveIntent, SaveRequest, worker::save_once},
};
use std::{fs, path::Path, sync::Arc, time::Instant};

#[test]
fn save_rejects_external_change_before_replace() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("note.md");
    fs::write(&path, "base").expect("base");
    let base = ContentFingerprint::from_bytes(b"base");
    fs::write(&path, "external").expect("external");
    let request = SaveRequest {
        document_id: DocumentId(1),
        file_id: FileId(1),
        snapshot_revision: Revision(2),
        target_path: Some(path.clone()),
        storage_context: None,
        expected_base: SaveBase::Existing(base),
        raw_bytes: Arc::from(&b"mine"[..]),
        intent: SaveIntent::Autosave,
        queued_at: Instant::now(),
    };
    assert!(save_once(&request).is_err());
    assert_eq!(fs::read_to_string(path).expect("read"), "external");
}

#[test]
fn encoding_used_for_save_roundtrips_crlf() {
    let decoded = decode_utf8(Path::new("n.md"), b"a\r\nb\r\n").expect("decode");
    assert_eq!(
        encode_utf8(&decoded.text, decoded.line_ending, decoded.had_utf8_bom),
        b"a\r\nb\r\n"
    );
}
