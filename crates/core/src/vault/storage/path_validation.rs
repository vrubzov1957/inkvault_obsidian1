use crate::{
    VaultRelativePath,
    vault::storage::types::{StorageError, UnsupportedReason},
};
use std::path::Path;

/// Validate the cross-platform logical path contract before any backend sees the path.
/// The representation is slash-separated regardless of the host platform.
pub fn validate_logical_path(path: &VaultRelativePath) -> Result<(), StorageError> {
    let value = path.0.as_str();
    if value.is_empty()
        || value.starts_with('/')
        || value.starts_with('\\')
        || value.contains('\\')
        || value.contains('\0')
        || value.starts_with("//")
        || (value.len() >= 2 && value.as_bytes()[1] == b':')
    {
        return Err(StorageError::InvalidPath);
    }
    for component in value.split('/') {
        if component.is_empty() || component == "." || component == ".." || component.contains(':')
        {
            return Err(StorageError::InvalidPath);
        }
    }
    Ok(())
}

/// Conservative comparison key for create/rename collision checks. Unicode case folding is not
/// full Unicode normalization; names that are not already NFC must be rejected by the backend's
/// normalization-aware bridge before cross-platform import/export is enabled.
pub fn collision_key(path: &VaultRelativePath) -> Result<String, StorageError> {
    validate_logical_path(path)?;
    Ok(path.0.as_str().to_lowercase())
}

pub fn validate_export_component(component: &str) -> Result<(), UnsupportedReason> {
    if component.is_empty()
        || component == "."
        || component == ".."
        || component.contains(['/', '\\', ':', '\0'])
        || component.ends_with('.')
        || component.ends_with(' ')
    {
        return Err(UnsupportedReason::InvalidPath);
    }
    let stem = component
        .split('.')
        .next()
        .unwrap_or(component)
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    if reserved {
        return Err(UnsupportedReason::WindowsReservedName);
    }
    Ok(())
}

pub(crate) fn native_path_is_safe(
    root: &Path,
    relative: &VaultRelativePath,
) -> Result<std::path::PathBuf, StorageError> {
    validate_logical_path(relative)?;
    let path = root.join(relative.0.as_std_path());
    if !path.starts_with(root) {
        return Err(StorageError::InvalidPath);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(value: &str) -> VaultRelativePath {
        VaultRelativePath(value.into())
    }

    #[test]
    fn accepts_nested_logical_paths() {
        assert!(validate_logical_path(&p("notes/Привет.md")).is_ok());
        assert!(validate_logical_path(&p("assets/photo.webp")).is_ok());
    }

    #[test]
    fn rejects_traversal_absolute_and_platform_paths() {
        for value in [
            "",
            ".",
            "..",
            "../secret.md",
            "a/../secret.md",
            "/etc/passwd",
            "C:/secret.md",
            "\\\\server\\share",
            "a\\b.md",
            "a//b.md",
            "note.md:stream",
        ] {
            assert!(
                validate_logical_path(&p(value)).is_err(),
                "accepted {value:?}"
            );
        }
    }

    #[test]
    fn export_rejects_windows_reserved_and_ads_names() {
        assert_eq!(
            validate_export_component("CON.txt"),
            Err(UnsupportedReason::WindowsReservedName)
        );
        assert_eq!(
            validate_export_component("note.md:stream"),
            Err(UnsupportedReason::InvalidPath)
        );
        assert!(validate_export_component("normal.md").is_ok());
    }
}
