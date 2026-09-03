use inkvault_core::{
    FileId,
    vault::{VaultNode, VaultTreeSnapshot},
};
use std::collections::HashSet;

#[derive(Clone)]
pub struct VisibleTreeRow {
    pub node: VaultNode,
    pub depth: usize,
}

#[must_use]
pub fn visible_rows(tree: &VaultTreeSnapshot, expanded: &HashSet<String>) -> Vec<VisibleTreeRow> {
    let mut rows = Vec::new();
    append_children(tree, None, 0, expanded, &mut rows);
    rows
}

fn append_children(
    tree: &VaultTreeSnapshot,
    parent: Option<FileId>,
    depth: usize,
    expanded: &HashSet<String>,
    rows: &mut Vec<VisibleTreeRow>,
) {
    let mut children = tree
        .nodes
        .iter()
        .filter(|node| node.parent == parent)
        .cloned()
        .collect::<Vec<_>>();
    children.sort_by(|a, b| {
        let a_folder = matches!(a.kind, inkvault_core::vault::VaultNodeKind::Folder);
        let b_folder = matches!(b.kind, inkvault_core::vault::VaultNodeKind::Folder);
        b_folder
            .cmp(&a_folder)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    for node in children {
        let is_open = expanded.contains(node.relative_path.0.as_str());
        let id = node.id;
        let is_folder = matches!(node.kind, inkvault_core::vault::VaultNodeKind::Folder);
        rows.push(VisibleTreeRow { node, depth });
        if is_folder && is_open {
            append_children(tree, Some(id), depth + 1, expanded, rows);
        }
    }
}
