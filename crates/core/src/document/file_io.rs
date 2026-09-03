use super::{DecodedText, decode_utf8};
use crate::{CoreError, CoreResult, save::ContentFingerprint};
use std::{fs, path::Path, time::SystemTime};

#[derive(Clone, Debug)]
pub struct LoadedTextFile {
    pub decoded: DecodedText,
    pub fingerprint: ContentFingerprint,
    pub raw_len: u64,
    pub modified: Option<SystemTime>,
}

/// Read an editable Markdown note without crossing the app/core filesystem boundary.
/// Symlinked notes are refused because atomic replacement would replace the link entry.
pub fn load_note_file(path: &Path) -> CoreResult<LoadedTextFile> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| crate::errors::io_error(path, error))?;
    if metadata.file_type().is_symlink() {
        return Err(CoreError::SymlinkNote(path.to_path_buf()));
    }
    if !metadata.is_file() {
        return Err(CoreError::UnsupportedEntry);
    }

    let bytes = fs::read(path).map_err(|error| crate::errors::io_error(path, error))?;
    let fingerprint = ContentFingerprint::from_bytes(&bytes);
    let decoded = decode_utf8(path, &bytes)?;
    let modified = metadata.modified().ok();

    Ok(LoadedTextFile {
        decoded,
        fingerprint,
        raw_len: bytes.len() as u64,
        modified,
    })
}
