use crate::{CoreError, CoreResult, VaultRelativePath, VaultRoot};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Create an empty note named after `stem`.
///
/// `stem` is the reader's word for "a note with no name yet", and it is an **argument** rather than a
/// constant here (iteration 96, item 1). The core owns `Language` because the preference is persisted,
/// but it does not own the interface, so it cannot hold a translatable string: a hardcoded `"Untitled"`
/// is exactly how a Russian reader got an English filename from a Russian rename suggestion. The app
/// passes `tr("Untitled")`, and the collision rule below appends the number to whatever it was given.
pub fn create_note(
    root: &VaultRoot,
    parent: Option<&VaultRelativePath>,
    stem: &str,
) -> CoreResult<PathBuf> {
    let dir = parent.map_or_else(|| root.native.clone(), |p| root.resolve(p));
    validate_rename_stem(stem)?;
    create_unique(&dir, stem, ".md", false)
}

/// Create an empty folder named after `stem`; see [`create_note`] for why the name is an argument.
pub fn create_folder(
    root: &VaultRoot,
    parent: Option<&VaultRelativePath>,
    stem: &str,
) -> CoreResult<PathBuf> {
    let dir = parent.map_or_else(|| root.native.clone(), |p| root.resolve(p));
    validate_rename_stem(stem)?;
    create_unique(&dir, stem, "", true)
}

pub fn rename(root: &VaultRoot, source: &VaultRelativePath, new_stem: &str) -> CoreResult<PathBuf> {
    validate_rename_stem(new_stem)?;
    let source_path = root.resolve(source);
    let parent = source_path.parent().ok_or(CoreError::UnsupportedEntry)?;
    let target_name = if source_path.is_file() {
        source_path
            .extension()
            .and_then(|extension| extension.to_str())
            .map_or_else(
                || new_stem.to_owned(),
                |extension| format!("{new_stem}.{extension}"),
            )
    } else {
        new_stem.to_owned()
    };
    let target = parent.join(target_name);
    if target.exists() {
        return Err(CoreError::Metadata("target already exists".into()));
    }
    fs::rename(&source_path, &target).map_err(|e| crate::errors::io_error(&source_path, e))?;
    Ok(target)
}

pub fn move_to(
    root: &VaultRoot,
    source: &VaultRelativePath,
    folder: Option<&VaultRelativePath>,
) -> CoreResult<PathBuf> {
    let source_path = root.resolve(source);
    let target_dir = folder.map_or_else(|| root.native.clone(), |p| root.resolve(p));
    let name = source_path.file_name().ok_or(CoreError::UnsupportedEntry)?;
    let target = target_dir.join(name);
    if target.exists() {
        return Err(CoreError::Metadata("target already exists".into()));
    }
    fs::rename(&source_path, &target).map_err(|e| crate::errors::io_error(&source_path, e))?;
    Ok(target)
}

pub fn move_to_trash(root: &VaultRoot, source: &VaultRelativePath) -> CoreResult<()> {
    let path = root.resolve(source);
    trash::delete(&path)
        .map_err(|e| CoreError::Metadata(format!("failed to move to Trash/Recycle Bin: {e}")))
}

fn create_unique(dir: &Path, base: &str, suffix: &str, folder: bool) -> CoreResult<PathBuf> {
    for n in 1..=10_000u32 {
        let stem = if n == 1 {
            base.to_owned()
        } else {
            format!("{base} {n}")
        };
        let path = dir.join(format!("{stem}{suffix}"));
        let result = if folder {
            fs::create_dir(&path)
        } else {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map(|_| ())
        };
        match result {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(crate::errors::io_error(&path, e)),
        }
    }
    Err(CoreError::Metadata(
        "could not allocate a unique name".into(),
    ))
}

pub fn validate_rename_stem(value: &str) -> CoreResult<()> {
    if value.trim().is_empty() || matches!(value, "." | "..") || value.contains(['/', '\\']) {
        return Err(CoreError::Metadata("invalid filename".into()));
    }
    Ok(())
}
