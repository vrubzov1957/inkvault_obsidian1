use super::model::VaultNodeKind;
use super::{ImageKind, UnsupportedEntry, VaultNode, VaultNodeFlags, VaultTreeSnapshot};
use crate::{
    CoreResult, FileId, VaultRelativePath, VaultRoot,
    vault::storage::{StorageLocation, UnsupportedReason},
};
use camino::Utf8PathBuf;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

const IGNORED_DIRS: &[&str] = &[".git", ".obsidian", ".inkvault"];
const IGNORED_FILES: &[&str] = &[".DS_Store", "Thumbs.db", "desktop.ini"];

pub fn scan_vault(root: &VaultRoot, version: u64) -> CoreResult<VaultTreeSnapshot> {
    scan_vault_preserving_ids(root, version, None)
}

pub(crate) fn scan_vault_preserving_ids(
    root: &VaultRoot,
    version: u64,
    previous: Option<&VaultTreeSnapshot>,
) -> CoreResult<VaultTreeSnapshot> {
    let previous_ids = previous
        .map(|snapshot| {
            snapshot
                .nodes
                .iter()
                .map(|node| (node.relative_path.clone(), node.id))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let mut next_id = previous
        .map(|snapshot| {
            snapshot
                .nodes
                .iter()
                .map(|node| node.id.0)
                .max()
                .unwrap_or(0)
                + 1
        })
        .unwrap_or(1);

    let mut nodes = Vec::new();
    let mut unsupported = Vec::new();
    let mut stack: Vec<(PathBuf, Option<FileId>)> = vec![(root.native.clone(), None)];
    let mut children: HashMap<Option<FileId>, Vec<FileId>> = HashMap::new();

    while let Some((dir, parent)) = stack.pop() {
        let read_dir = match fs::read_dir(&dir) {
            Ok(value) => value,
            Err(error) => {
                unsupported.push(UnsupportedEntry {
                    location: StorageLocation::PlainNative(dir.clone()),
                    display_name: dir
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("<directory>")
                        .to_owned(),
                    reason: if error.kind() == std::io::ErrorKind::NotFound {
                        UnsupportedReason::InvalidPath
                    } else {
                        UnsupportedReason::UnsupportedFileType
                    },
                });
                continue;
            }
        };
        let mut entries = read_dir.filter_map(Result::ok).collect::<Vec<_>>();
        entries.sort_by(|a, b| {
            sort_name(&a.file_name().to_string_lossy())
                .cmp(&sort_name(&b.file_name().to_string_lossy()))
        });
        entries.reverse();

        for entry in entries {
            let path = entry.path();
            let name_os = entry.file_name();
            let Some(name) = name_os.to_str() else {
                unsupported.push(UnsupportedEntry {
                    location: StorageLocation::PlainNative(path),
                    display_name: name_os.to_string_lossy().into_owned(),
                    reason: UnsupportedReason::NonUtf8Path,
                });
                continue;
            };
            let file_type = match entry.file_type() {
                Ok(value) => value,
                Err(_error) => {
                    unsupported.push(UnsupportedEntry {
                        location: StorageLocation::PlainNative(path),
                        display_name: name.to_owned(),
                        reason: UnsupportedReason::UnsupportedFileType,
                    });
                    continue;
                }
            };
            if file_type.is_symlink() {
                if name.to_ascii_lowercase().ends_with(".md") {
                    unsupported.push(UnsupportedEntry {
                        location: StorageLocation::PlainNative(path),
                        display_name: name.to_owned(),
                        reason: UnsupportedReason::Symlink,
                    });
                }
                continue;
            }
            if file_type.is_dir() {
                if IGNORED_DIRS.contains(&name) {
                    continue;
                }
                let Some(relative_path) = relative_or_unsupported(root, &path, &mut unsupported)
                else {
                    continue;
                };
                let id = stable_id(&relative_path, &previous_ids, &mut next_id);
                let metadata = entry.metadata().ok();
                nodes.push(VaultNode {
                    id,
                    parent,
                    name: name.to_owned(),
                    relative_path,
                    kind: VaultNodeKind::Folder,
                    flags: VaultNodeFlags::None,
                    created: metadata.as_ref().and_then(|value| value.created().ok()),
                    modified: metadata.as_ref().and_then(|value| value.modified().ok()),
                    size: 0,
                });
                children.entry(parent).or_default().push(id);
                stack.push((path, Some(id)));
                continue;
            }
            if IGNORED_FILES.contains(&name) {
                continue;
            }
            let Some(kind) = classify_file(&path) else {
                continue;
            };
            let Some(relative_path) = relative_or_unsupported(root, &path, &mut unsupported) else {
                continue;
            };
            let id = stable_id(&relative_path, &previous_ids, &mut next_id);
            let metadata = entry.metadata().ok();
            nodes.push(VaultNode {
                id,
                parent,
                name: name.to_owned(),
                relative_path,
                kind,
                flags: VaultNodeFlags::None,
                created: metadata.as_ref().and_then(|value| value.created().ok()),
                modified: metadata.as_ref().and_then(|value| value.modified().ok()),
                size: metadata.map_or(0, |value| value.len()),
            });
            children.entry(parent).or_default().push(id);
        }
    }

    nodes.sort_by(|a, b| {
        let folder_a = matches!(a.kind, VaultNodeKind::Folder);
        let folder_b = matches!(b.kind, VaultNodeKind::Folder);
        folder_b
            .cmp(&folder_a)
            .then_with(|| sort_name(&a.name).cmp(&sort_name(&b.name)))
            .then_with(|| a.name.cmp(&b.name))
    });
    let root_children = children.remove(&None).unwrap_or_default();
    Ok(VaultTreeSnapshot {
        version,
        nodes: Arc::from(nodes),
        root_children: Arc::from(root_children),
        unsupported: Arc::from(unsupported),
    })
}

fn stable_id(
    path: &VaultRelativePath,
    previous: &HashMap<VaultRelativePath, FileId>,
    next_id: &mut u64,
) -> FileId {
    if let Some(id) = previous.get(path) {
        return *id;
    }
    let id = FileId(*next_id);
    *next_id = next_id.saturating_add(1);
    id
}

fn relative_or_unsupported(
    root: &VaultRoot,
    path: &Path,
    unsupported: &mut Vec<UnsupportedEntry>,
) -> Option<VaultRelativePath> {
    let relative = match path.strip_prefix(&root.native) {
        Ok(value) => value,
        Err(_) => {
            unsupported.push(UnsupportedEntry {
                location: StorageLocation::PlainNative(path.to_path_buf()),
                display_name: path.to_string_lossy().into_owned(),
                reason: UnsupportedReason::InvalidPath,
            });
            return None;
        }
    };
    let utf8 = match Utf8PathBuf::from_path_buf(relative.to_path_buf()) {
        Ok(value) => value,
        Err(non_utf8) => {
            unsupported.push(UnsupportedEntry {
                location: StorageLocation::PlainNative(path.to_path_buf()),
                display_name: non_utf8.to_string_lossy().into_owned(),
                reason: UnsupportedReason::NonUtf8Path,
            });
            return None;
        }
    };
    Some(VaultRelativePath(utf8))
}

fn classify_file(path: &Path) -> Option<VaultNodeKind> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "md" => Some(VaultNodeKind::Markdown),
        "png" => Some(VaultNodeKind::Image(ImageKind::Png)),
        "jpg" | "jpeg" => Some(VaultNodeKind::Image(ImageKind::Jpeg)),
        "webp" => Some(VaultNodeKind::Image(ImageKind::Webp)),
        "gif" => Some(VaultNodeKind::Image(ImageKind::Gif)),
        "svg" => Some(VaultNodeKind::Image(ImageKind::Svg)),
        _ => None,
    }
}

fn sort_name(name: &str) -> String {
    name.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every picture container the decoder handles is also a node the tree can show (iteration 116,
    /// item 6). `.svg` is the new one; the raster spellings keep their existing answers.
    #[test]
    fn picture_extensions_classify_as_image_nodes() {
        assert_eq!(
            classify_file(Path::new("diagram.svg")),
            Some(VaultNodeKind::Image(ImageKind::Svg))
        );
        assert_eq!(
            classify_file(Path::new("photo.PNG")),
            Some(VaultNodeKind::Image(ImageKind::Png))
        );
        assert_eq!(
            classify_file(Path::new("note.md")),
            Some(VaultNodeKind::Markdown)
        );
        assert_eq!(classify_file(Path::new("archive.zip")), None);
    }
}
