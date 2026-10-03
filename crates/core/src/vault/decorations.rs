use super::vault_key;
use crate::VaultRelativePath;
use atomic_write_file::AtomicWriteFile;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const DECORATIONS_SCHEMA: u32 = 1;

/// Finder-style labels are UI metadata, not note content. They are deliberately stored in
/// InkVault application support, keyed by canonical vault root, so adding a label never creates
/// or mutates a file inside the user's vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeLabelColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VaultDecorations {
    pub schema: u32,
    pub tree_labels: BTreeMap<String, TreeLabelColor>,
    #[serde(skip)]
    persistence_blocked: bool,
}

impl Default for VaultDecorations {
    fn default() -> Self {
        Self {
            schema: DECORATIONS_SCHEMA,
            tree_labels: BTreeMap::new(),
            persistence_blocked: false,
        }
    }
}

impl VaultDecorations {
    #[must_use]
    pub const fn persistence_writable(&self) -> bool {
        !self.persistence_blocked
    }

    #[must_use]
    pub fn tree_label(&self, path: &VaultRelativePath) -> Option<TreeLabelColor> {
        self.tree_labels.get(path.0.as_str()).copied()
    }

    /// Set or clear one label. Returns whether persistent state actually changed.
    pub fn set_tree_label(
        &mut self,
        path: &VaultRelativePath,
        color: Option<TreeLabelColor>,
    ) -> bool {
        let key = path.0.to_string();
        match color {
            Some(color) => {
                if self.tree_labels.get(&key) == Some(&color) {
                    return false;
                }
                self.tree_labels.insert(key, color);
                true
            }
            None => self.tree_labels.remove(&key).is_some(),
        }
    }

    /// Follow an InkVault-observed rename/move, including descendants of a moved folder.
    pub fn rewrite_path_prefix(
        &mut self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> bool {
        let mut rewritten = Vec::new();
        for (key, color) in &self.tree_labels {
            let current = VaultRelativePath(key.as_str().into());
            if let Some(next) = rewritten_relative_path(&current, from, to) {
                rewritten.push((key.clone(), next.0.to_string(), *color));
            }
        }
        if rewritten.is_empty() {
            return false;
        }
        for (old, new, color) in rewritten {
            self.tree_labels.remove(&old);
            self.tree_labels.insert(new, color);
        }
        true
    }

    /// Remove labels for a deleted/trash target and all descendants if the target is a folder.
    pub fn remove_path_prefix(&mut self, target: &VaultRelativePath) -> bool {
        let before = self.tree_labels.len();
        self.tree_labels.retain(|key, _| {
            let current = VaultRelativePath(key.as_str().into());
            rewritten_relative_path(&current, target, target).is_none()
        });
        self.tree_labels.len() != before
    }
}

#[must_use]
pub fn decorations_dir_for_vault(root: &Path) -> Option<PathBuf> {
    ProjectDirs::from("io", "inkvault", "InkVault")
        .map(|dirs| dirs.data_local_dir().join("vaults").join(vault_key(root)))
}

#[must_use]
pub fn load_vault_decorations(root: &Path) -> VaultDecorations {
    let Some(dir) = decorations_dir_for_vault(root) else {
        return VaultDecorations::default();
    };
    let path = dir.join("decorations.json");
    let Ok(bytes) = fs::read(&path) else {
        return VaultDecorations::default();
    };
    let Ok(decorations) = serde_json::from_slice::<VaultDecorations>(&bytes) else {
        tracing::warn!(path = %path.display(), "vault decorations are corrupt; using defaults");
        return VaultDecorations::default();
    };
    if decorations.schema == DECORATIONS_SCHEMA {
        return decorations;
    }
    if decorations.schema > DECORATIONS_SCHEMA {
        tracing::warn!(
            path = %path.display(),
            schema = decorations.schema,
            "vault decorations schema is newer than this binary; persistence is disabled"
        );
        return VaultDecorations {
            persistence_blocked: true,
            ..Default::default()
        };
    }
    tracing::warn!(
        path = %path.display(),
        schema = decorations.schema,
        "unsupported vault decorations schema; using defaults"
    );
    VaultDecorations::default()
}

pub fn save_vault_decorations(root: &Path, decorations: &VaultDecorations) -> std::io::Result<()> {
    if !decorations.persistence_writable() {
        return Ok(());
    }
    let Some(dir) = decorations_dir_for_vault(root) else {
        return Ok(());
    };
    fs::create_dir_all(&dir)?;
    let path = dir.join("decorations.json");
    let bytes = serde_json::to_vec_pretty(decorations).map_err(std::io::Error::other)?;
    let mut file = AtomicWriteFile::open(&path)?;
    file.write_all(&bytes)?;
    file.write_all(b"\n")?;
    file.commit()
}

fn rewritten_relative_path(
    current: &VaultRelativePath,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> Option<VaultRelativePath> {
    current.replacing_prefix(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(value: &str) -> VaultRelativePath {
        VaultRelativePath(value.into())
    }

    /// A relative path built the way the production code builds one: by joining onto a prefix, so the
    /// separator is the platform's. Writing these as `"folder/note.md"` instead compares a
    /// backslash-keyed map against a slash-keyed lookup, which fails on Windows for a reason that has
    /// nothing to do with the label being asserted here.
    fn joined(prefix: &str, rest: &str) -> VaultRelativePath {
        VaultRelativePath(camino::Utf8PathBuf::from(prefix).join(rest))
    }

    #[test]
    fn tree_labels_set_clear_and_follow_folder_renames() {
        let mut decorations = VaultDecorations::default();
        assert!(decorations.set_tree_label(&path("folder"), Some(TreeLabelColor::Purple)));
        assert!(
            decorations.set_tree_label(&joined("folder", "note.md"), Some(TreeLabelColor::Green))
        );
        assert!(
            !decorations.set_tree_label(&joined("folder", "note.md"), Some(TreeLabelColor::Green))
        );

        assert!(decorations.rewrite_path_prefix(&path("folder"), &path("renamed")));
        assert_eq!(
            decorations.tree_label(&path("renamed")),
            Some(TreeLabelColor::Purple)
        );
        assert_eq!(
            decorations.tree_label(&joined("renamed", "note.md")),
            Some(TreeLabelColor::Green)
        );
        assert_eq!(decorations.tree_label(&joined("folder", "note.md")), None);
        assert!(decorations.set_tree_label(&path("renamed"), None));
    }

    #[test]
    fn removing_folder_prefix_drops_descendant_labels_only() {
        let mut decorations = VaultDecorations::default();
        decorations.set_tree_label(&path("folder/a.md"), Some(TreeLabelColor::Red));
        decorations.set_tree_label(&path("folder/sub/b.md"), Some(TreeLabelColor::Blue));
        decorations.set_tree_label(&path("other.md"), Some(TreeLabelColor::Yellow));

        assert!(decorations.remove_path_prefix(&path("folder")));
        assert_eq!(decorations.tree_label(&path("folder/a.md")), None);
        assert_eq!(decorations.tree_label(&path("folder/sub/b.md")), None);
        assert_eq!(
            decorations.tree_label(&path("other.md")),
            Some(TreeLabelColor::Yellow)
        );
    }
}
