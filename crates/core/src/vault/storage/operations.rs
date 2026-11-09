//! Storage-neutral naming operations used by the UI. The editor never needs to know whether a
//! collision was found in a native directory or in Cryptomator's encrypted name tree.
//!
//! Naming has two authorities, not one (iteration 110, item 2). The disk is the obvious one: a name
//! that already exists there is taken. The second is the **open document set**: a note the app holds
//! in memory owns its path even when the disk no longer holds the file — that is exactly the state a
//! note deleted in Finder leaves behind, and the app used to hand that path to the next new note.
//! The new note then resolved to the deleted note's document, showed its buffer, and refused to be
//! renamed or trashed because that document was still `Missing`. The caller passes the live paths in
//! [`create_note_in_storage`]'s `reserved` set so the two authorities answer together.

use super::{StorageError, VaultStorage};
use crate::VaultRelativePath;
use std::collections::HashSet;

pub fn create_note_in_storage(
    storage: &dyn VaultStorage,
    parent: Option<&VaultRelativePath>,
    stem: &str,
    reserved: &HashSet<VaultRelativePath>,
) -> Result<VaultRelativePath, StorageError> {
    let base = sanitize_stem(stem);
    for suffix in 1u32..=10_000 {
        let name = if suffix == 1 {
            format!("{base}.md")
        } else {
            format!("{base} {suffix}.md")
        };
        let path = join(parent, &name);
        // A path a live document owns is taken even when the disk does not hold it. Skipping it is
        // the same decision `Collision` makes below, taken before the filesystem is asked, so the
        // two authorities cannot disagree and no second owner of one path can be created.
        if reserved.contains(&path) {
            continue;
        }
        match storage.create_file(&path, b"") {
            Ok(_) => return Ok(path),
            Err(StorageError::Collision) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(StorageError::Collision)
}

pub fn create_folder_in_storage(
    storage: &dyn VaultStorage,
    parent: Option<&VaultRelativePath>,
    stem: &str,
) -> Result<VaultRelativePath, StorageError> {
    let base = sanitize_stem(stem);
    for suffix in 1u32..=10_000 {
        let name = if suffix == 1 {
            base.clone()
        } else {
            format!("{base} {suffix}")
        };
        let path = join(parent, &name);
        match storage.create_folder(&path) {
            Ok(()) => return Ok(path),
            Err(StorageError::Collision) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(StorageError::Collision)
}

fn join(parent: Option<&VaultRelativePath>, name: &str) -> VaultRelativePath {
    match parent {
        Some(parent) if !parent.0.as_str().is_empty() => {
            VaultRelativePath(format!("{}/{}", parent.0, name).into())
        }
        _ => VaultRelativePath(name.into()),
    }
}

fn sanitize_stem(stem: &str) -> String {
    let trimmed = stem.trim();
    if trimmed.is_empty() {
        "Untitled".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VaultRoot;
    use crate::vault::storage::PlainFolderStorage;
    use std::collections::HashSet;
    use tempfile::tempdir;

    fn p(value: &str) -> VaultRelativePath {
        VaultRelativePath(value.into())
    }

    /// A storage whose disk holds `on_disk` and whose live documents own `reserved`.
    fn fixture(
        dir: &tempfile::TempDir,
        on_disk: &[&str],
        reserved: &[&str],
    ) -> (PlainFolderStorage, HashSet<VaultRelativePath>) {
        for path in on_disk {
            let full = dir.path().join(path);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).expect("parent");
            }
            std::fs::write(full, b"x").expect("seed");
        }
        let root = VaultRoot::open(dir.path()).expect("root");
        let storage = PlainFolderStorage::open(root);
        (storage, reserved.iter().map(|path| p(path)).collect())
    }

    #[test]
    fn a_free_name_is_taken_as_is() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(&dir, &[], &[]);
        let created =
            create_note_in_storage(&storage, None, "Untitled", &reserved).expect("created");
        assert_eq!(created, p("Untitled.md"));
    }

    #[test]
    fn a_name_the_disk_holds_is_skipped() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(&dir, &["Untitled.md"], &[]);
        let created =
            create_note_in_storage(&storage, None, "Untitled", &reserved).expect("created");
        assert_eq!(created, p("Untitled 2.md"));
    }

    /// The reader's report: the note at `Untitled 2.md` was deleted in Finder and rescued into the
    /// trash, so the disk is free — but the app still holds its document. The next new note must not
    /// be given that path, or it inherits the deleted note's buffer and its `Missing` state.
    #[test]
    fn a_name_a_live_document_owns_is_skipped_even_though_the_disk_is_free() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(&dir, &["Untitled.md"], &["Untitled 2.md"]);
        let created =
            create_note_in_storage(&storage, None, "Untitled", &reserved).expect("created");
        assert_eq!(created, p("Untitled 3.md"));
        assert!(
            !dir.path().join("Untitled 2.md").exists(),
            "the reserved path is never created, so it never becomes a second owner"
        );
    }

    #[test]
    fn a_reserved_path_in_a_folder_is_skipped_too() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(&dir, &["Notes/Untitled.md"], &["Notes/Untitled 2.md"]);
        let created = create_note_in_storage(&storage, Some(&p("Notes")), "Untitled", &reserved)
            .expect("created");
        assert_eq!(created, p("Notes/Untitled 3.md"));
    }

    #[test]
    fn the_suffix_walks_past_a_reserved_gap() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(
            &dir,
            &["Untitled.md", "Untitled 3.md"],
            &["Untitled 2.md", "Untitled 4.md"],
        );
        let created =
            create_note_in_storage(&storage, None, "Untitled", &reserved).expect("created");
        assert_eq!(created, p("Untitled 5.md"));
    }

    #[test]
    fn an_empty_stem_falls_back_to_untitled() {
        let dir = tempdir().unwrap();
        let (storage, reserved) = fixture(&dir, &[], &[]);
        let created = create_note_in_storage(&storage, None, "   ", &reserved).expect("created");
        assert_eq!(created, p("Untitled.md"));
    }
}
