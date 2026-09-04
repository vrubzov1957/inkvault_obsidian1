use inkvault_core::{
    FileId,
    session::TreeSortMode,
    vault::{VaultNode, VaultNodeKind, VaultTreeSnapshot},
};
use std::{cmp::Ordering, collections::HashSet};

#[derive(Clone)]
pub struct VisibleTreeRow {
    pub node: VaultNode,
    pub depth: usize,
}

#[must_use]
pub fn visible_rows(
    tree: &VaultTreeSnapshot,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
) -> Vec<VisibleTreeRow> {
    let mut rows = Vec::new();
    append_children(tree, None, 0, expanded, sort_mode, &mut rows);
    rows
}

fn append_children(
    tree: &VaultTreeSnapshot,
    parent: Option<FileId>,
    depth: usize,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
    rows: &mut Vec<VisibleTreeRow>,
) {
    let mut children = tree
        .nodes
        .iter()
        .filter(|node| node.parent == parent)
        .cloned()
        .collect::<Vec<_>>();
    children.sort_by(|a, b| compare_nodes(a, b, sort_mode));
    for node in children {
        let is_open = expanded.contains(node.relative_path.0.as_str());
        let id = node.id;
        let is_folder = matches!(node.kind, VaultNodeKind::Folder);
        rows.push(VisibleTreeRow { node, depth });
        if is_folder && is_open {
            append_children(tree, Some(id), depth + 1, expanded, sort_mode, rows);
        }
    }
}

fn compare_nodes(a: &VaultNode, b: &VaultNode, sort_mode: TreeSortMode) -> Ordering {
    let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
    let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
    let folder_order = b_folder.cmp(&a_folder);
    if folder_order != Ordering::Equal {
        return folder_order;
    }

    let name_ascending = || {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.relative_path.0.cmp(&b.relative_path.0))
    };

    match sort_mode {
        TreeSortMode::NameAscending => name_ascending(),
        TreeSortMode::NameDescending => name_ascending().reverse(),
        TreeSortMode::ModifiedNewest => b
            .modified
            .cmp(&a.modified)
            .then_with(name_ascending),
        TreeSortMode::ModifiedOldest => a
            .modified
            .cmp(&b.modified)
            .then_with(name_ascending),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::VaultRelativePath;
    use std::{sync::Arc, time::SystemTime};

    fn node(id: u64, name: &str, folder: bool, modified: Option<SystemTime>) -> VaultNode {
        VaultNode {
            id: FileId(id),
            parent: None,
            name: name.into(),
            relative_path: VaultRelativePath(name.into()),
            kind: if folder {
                VaultNodeKind::Folder
            } else {
                VaultNodeKind::Markdown
            },
            flags: inkvault_core::vault::VaultNodeFlags::None,
            modified,
            size: 0,
        }
    }

    #[test]
    fn folders_stay_first_and_default_name_sort_has_deterministic_tie_breaker() {
        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([
                node(1, "beta.md", false, None),
                node(2, "A", true, None),
                node(3, "alpha.md", false, None),
                node(4, "Alpha.md", false, None),
            ]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let rows = visible_rows(&tree, &HashSet::new(), TreeSortMode::NameAscending);
        let names = rows.iter().map(|row| row.node.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names, vec!["A", "Alpha.md", "alpha.md", "beta.md"]);
    }
}
