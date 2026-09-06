use inkvault_core::{
    FileId,
    session::TreeSortMode,
    vault::{VaultNode, VaultNodeKind, VaultTreeSnapshot},
};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

#[derive(Clone)]
pub struct VisibleTreeRow {
    pub node: VaultNode,
    pub depth: usize,
    pub expanded: bool,
}

#[must_use]
pub fn visible_rows(
    tree: &VaultTreeSnapshot,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
) -> Vec<VisibleTreeRow> {
    // Build sibling groups once. The old recursive implementation rescanned the complete vault
    // snapshot for every expanded directory, turning a root re-render during editor scrolling into
    // O(nodes * expanded-directories) work. Grouping once keeps the projection O(nodes) plus the
    // sibling sorts while preserving the exact visible-row ordering contract.
    let mut children_by_parent: HashMap<Option<FileId>, Vec<&VaultNode>> = HashMap::new();
    for node in tree.nodes.iter() {
        children_by_parent
            .entry(node.parent)
            .or_default()
            .push(node);
    }
    for children in children_by_parent.values_mut() {
        children.sort_by(|a, b| compare_nodes(a, b, sort_mode));
    }

    let mut rows = Vec::new();
    append_children(&children_by_parent, None, 0, expanded, &mut rows);
    rows
}

fn append_children(
    children_by_parent: &HashMap<Option<FileId>, Vec<&VaultNode>>,
    parent: Option<FileId>,
    depth: usize,
    expanded: &HashSet<String>,
    rows: &mut Vec<VisibleTreeRow>,
) {
    let Some(children) = children_by_parent.get(&parent) else {
        return;
    };
    for node in children {
        let is_open = expanded.contains(node.relative_path.0.as_str());
        let id = node.id;
        let is_folder = matches!(&node.kind, VaultNodeKind::Folder);
        rows.push(VisibleTreeRow {
            node: (*node).clone(),
            depth,
            expanded: is_folder && is_open,
        });
        if is_folder && is_open {
            append_children(children_by_parent, Some(id), depth + 1, expanded, rows);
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
        TreeSortMode::ModifiedNewest => b.modified.cmp(&a.modified).then_with(name_ascending),
        TreeSortMode::ModifiedOldest => a.modified.cmp(&b.modified).then_with(name_ascending),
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
        let names = rows
            .iter()
            .map(|row| row.node.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["A", "Alpha.md", "alpha.md", "beta.md"]);
    }

    #[test]
    fn expanded_nested_folders_preserve_depth_and_sibling_sorting() {
        let mut folder = node(10, "folder", true, None);
        folder.relative_path = VaultRelativePath("folder".into());
        let mut zeta = node(11, "zeta.md", false, None);
        zeta.parent = Some(FileId(10));
        zeta.relative_path = VaultRelativePath("folder/zeta.md".into());
        let mut inner = node(12, "inner", true, None);
        inner.parent = Some(FileId(10));
        inner.relative_path = VaultRelativePath("folder/inner".into());
        let mut alpha = node(13, "alpha.md", false, None);
        alpha.parent = Some(FileId(12));
        alpha.relative_path = VaultRelativePath("folder/inner/alpha.md".into());

        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([folder, zeta, inner, alpha]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let expanded = HashSet::from(["folder".to_owned(), "folder/inner".to_owned()]);
        let rows = visible_rows(&tree, &expanded, TreeSortMode::NameAscending);
        let projected = rows
            .iter()
            .map(|row| (row.node.relative_path.0.as_str(), row.depth, row.expanded))
            .collect::<Vec<_>>();
        assert_eq!(
            projected,
            vec![
                ("folder", 0, true),
                ("folder/inner", 1, true),
                ("folder/inner/alpha.md", 2, false),
                ("folder/zeta.md", 1, false),
            ]
        );
    }
}
