use inkvault_core::document::{LineEnding, decode_utf8, encode_utf8};
use std::path::Path;

#[test]
fn preserves_bom_and_crlf_policy() {
    let bytes = b"\xEF\xBB\xBFhello\r\nworld\r\n";
    let decoded = decode_utf8(Path::new("note.md"), bytes).expect("decode");
    assert!(decoded.had_utf8_bom);
    assert_eq!(decoded.line_ending, LineEnding::Crlf);
    assert_eq!(decoded.text, "hello\nworld\n");
    assert_eq!(
        encode_utf8(&decoded.text, decoded.line_ending, decoded.had_utf8_bom),
        bytes
    );
}

#[test]
fn rejects_invalid_utf8_without_lossy_decode() {
    let result = decode_utf8(Path::new("note.md"), &[0xff, 0xfe]);
    assert!(result.is_err());
}
