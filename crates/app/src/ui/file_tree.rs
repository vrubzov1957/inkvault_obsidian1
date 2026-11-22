use inkvault_core::{
    FileId, VaultRelativePath,
    session::TreeSortMode,
    vault::{ImageKind, VaultNode, VaultNodeKind, VaultTreeSnapshot},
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

/// The short format label an image row shows at its right edge (iteration 116, item 5).
///
/// Extension names rather than the enum's spelling, and `JPG` for both `.jpg` and `.jpeg` because
/// that is what a reader recognises. `None` for a folder or a note, which have no container format.
#[must_use]
pub fn image_format_label(kind: &VaultNodeKind) -> Option<&'static str> {
    match kind {
        VaultNodeKind::Image(ImageKind::Png) => Some("PNG"),
        VaultNodeKind::Image(ImageKind::Jpeg) => Some("JPG"),
        VaultNodeKind::Image(ImageKind::Webp) => Some("WEBP"),
        VaultNodeKind::Image(ImageKind::Gif) => Some("GIF"),
        VaultNodeKind::Image(ImageKind::Svg) => Some("SVG"),
        VaultNodeKind::Folder | VaultNodeKind::Markdown => None,
    }
}

#[cfg(test)]
#[must_use]
pub fn visible_rows(
    tree: &VaultTreeSnapshot,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
) -> Vec<VisibleTreeRow> {
    visible_rows_with_manual_order(tree, expanded, sort_mode, &[])
}

/// Project visible tree rows while honoring a vault-owned manual sibling order.
///
/// Manual order is stored as one flat relative-path sequence. Sibling groups consult the same
/// rank map, so directory hierarchy remains authoritative while drag sorting never mutates disk
/// paths. Paths absent from the stored sequence sort after ranked siblings using the deterministic
/// default comparator until the workspace inserts them into the manual order.
#[must_use]
pub fn visible_rows_with_manual_order(
    tree: &VaultTreeSnapshot,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
) -> Vec<VisibleTreeRow> {
    let children_by_parent = sorted_children(tree, sort_mode, manual_order);
    let mut rows = Vec::new();
    append_children(&children_by_parent, None, 0, expanded, &mut rows);
    rows
}

/// Project the tree through a name filter.
///
/// A row survives when its own name contains `query` or when a row below it does. Keeping the
/// ancestors of a match is what leaves the match a path back to the root, so the indentation still
/// means what it means everywhere else and the reader can see *where* the file is, not just that it
/// exists.
///
/// The projection is taken with every folder open. A filter that could not see inside a collapsed
/// folder would answer "no matches" for a file the user knows is in the vault, which is the one
/// answer a filter must never give; the expansion state belongs to the unfiltered tree.
///
/// This is a filter over the names already on screen, not a search: nothing here reads the index,
/// the file contents or the disk, and an empty `query` is the ordinary projection.
#[must_use]
pub fn matching_rows_with_manual_order(
    tree: &VaultTreeSnapshot,
    expanded: &HashSet<String>,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
    query: &str,
) -> Vec<VisibleTreeRow> {
    let folded = query.trim().to_lowercase();
    if folded.is_empty() {
        return visible_rows_with_manual_order(tree, expanded, sort_mode, manual_order);
    }
    let children_by_parent = sorted_children(tree, sort_mode, manual_order);
    let all_open = tree
        .nodes
        .iter()
        .filter(|node| matches!(&node.kind, VaultNodeKind::Folder))
        .map(|node| node.relative_path.0.to_string())
        .collect::<HashSet<_>>();
    let mut projected = Vec::new();
    append_children(&children_by_parent, None, 0, &all_open, &mut projected);

    // One reverse pass. `append_children` is a pre-order walk, so a row's descendants are the
    // contiguous run of deeper rows immediately after it -- which makes "something below me
    // survived" exactly "the row that survived most recently is deeper than I am". No prefix
    // matching and no per-row subtree scan, so a query that matches everything stays linear.
    let mut kept: Vec<VisibleTreeRow> = Vec::new();
    let mut deepest_kept: Option<usize> = None;
    for row in projected.iter().rev() {
        let name_matches = row.node.name.to_lowercase().contains(&folded);
        if name_matches || deepest_kept.is_some_and(|depth| depth > row.depth) {
            deepest_kept = Some(row.depth);
            kept.push(row.clone());
        }
    }
    kept.reverse();

    // A surviving folder's disclosure state has to answer "is there anything of mine left", not
    // "was I open when this projection was taken" -- the projection opens everything, so leaving
    // the flag alone would draw every kept folder as expanded even when its matches were its own
    // name and nothing below it.
    for index in 0..kept.len() {
        if matches!(&kept[index].node.kind, VaultNodeKind::Folder) {
            let depth = kept[index].depth;
            let has_kept_child = kept.get(index + 1).is_some_and(|next| next.depth > depth);
            kept[index].expanded = has_kept_child;
        }
    }
    kept
}

/// Stable full-tree order used to seed Manual mode before the first drag. Unlike `visible_rows`,
/// this includes descendants of collapsed folders so later expansion does not reshuffle items.
#[must_use]
pub fn ordered_paths(
    tree: &VaultTreeSnapshot,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
) -> Vec<VaultRelativePath> {
    let children_by_parent = sorted_children(tree, sort_mode, manual_order);
    let mut paths = Vec::with_capacity(tree.nodes.len());
    append_all_paths(&children_by_parent, None, &mut paths);
    paths
}

/// Project every note into a one-level list. Folder hierarchy remains filesystem
/// authority; this view intentionally omits folders and owns an independent manual order.
///
/// Images are omitted too, and that is a statement about the *view*, not about the files: the
/// tree is the surface that shows everything the vault scan found, while the flat list is the
/// reader's queue of *notes*. A picture has no body to preview, no links to follow and nothing
/// the flat view's two-line rows could say about it, so a picture there was noise — it lives in
/// the tree, where opening it previews it.
#[must_use]
pub fn flat_files_with_manual_order(
    tree: &VaultTreeSnapshot,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
) -> Vec<VaultNode> {
    let manual_rank = manual_order
        .iter()
        .enumerate()
        .map(|(rank, path)| (path.0.as_str(), rank))
        .collect::<HashMap<_, _>>();
    let mut files = tree
        .nodes
        .iter()
        .filter(|node| matches!(&node.kind, VaultNodeKind::Markdown))
        .cloned()
        .collect::<Vec<_>>();
    files.sort_by(|a, b| compare_flat_nodes(a, b, sort_mode, &manual_rank));
    files
}

/// Stable one-level path order used to seed flat Manual mode before the first drag.
#[must_use]
pub fn ordered_flat_file_paths(
    tree: &VaultTreeSnapshot,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
) -> Vec<VaultRelativePath> {
    flat_files_with_manual_order(tree, sort_mode, manual_order)
        .into_iter()
        .map(|node| node.relative_path)
        .collect()
}

/// Move one already-ranked path immediately before another path.
///
/// Drag targets represent a visible insertion position, not a direction-dependent swap. Adjust
/// the target index after removing a source that was originally above it so dragging upward and
/// downward has the same semantics.
pub fn move_manual_path_before(
    order: &mut Vec<VaultRelativePath>,
    source: &VaultRelativePath,
    target: &VaultRelativePath,
) -> bool {
    if source == target {
        return false;
    }
    let Some(source_index) = order.iter().position(|path| path == source) else {
        return false;
    };
    let Some(target_index) = order.iter().position(|path| path == target) else {
        return false;
    };
    let moved = order.remove(source_index);
    let insert_at = if source_index < target_index {
        target_index.saturating_sub(1)
    } else {
        target_index
    };
    order.insert(insert_at.min(order.len()), moved);
    true
}

fn sorted_children<'a>(
    tree: &'a VaultTreeSnapshot,
    sort_mode: TreeSortMode,
    manual_order: &[VaultRelativePath],
) -> HashMap<Option<FileId>, Vec<&'a VaultNode>> {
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
    let manual_rank = manual_order
        .iter()
        .enumerate()
        .map(|(rank, path)| (path.0.as_str(), rank))
        .collect::<HashMap<_, _>>();
    for children in children_by_parent.values_mut() {
        children.sort_by(|a, b| compare_nodes(a, b, sort_mode, &manual_rank));
    }
    children_by_parent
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

fn append_all_paths(
    children_by_parent: &HashMap<Option<FileId>, Vec<&VaultNode>>,
    parent: Option<FileId>,
    paths: &mut Vec<VaultRelativePath>,
) {
    let Some(children) = children_by_parent.get(&parent) else {
        return;
    };
    for node in children {
        paths.push(node.relative_path.clone());
        if matches!(&node.kind, VaultNodeKind::Folder) {
            append_all_paths(children_by_parent, Some(node.id), paths);
        }
    }
}

fn compare_nodes(
    a: &VaultNode,
    b: &VaultNode,
    sort_mode: TreeSortMode,
    manual_rank: &HashMap<&str, usize>,
) -> Ordering {
    let name_ascending = || {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.relative_path.0.cmp(&b.relative_path.0))
    };
    let default_with_folders_first = || {
        let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
        let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
        b_folder.cmp(&a_folder).then_with(name_ascending)
    };

    match sort_mode {
        TreeSortMode::Manual => manual_rank
            .get(a.relative_path.0.as_str())
            .copied()
            .unwrap_or(usize::MAX)
            .cmp(
                &manual_rank
                    .get(b.relative_path.0.as_str())
                    .copied()
                    .unwrap_or(usize::MAX),
            )
            .then_with(default_with_folders_first),
        TreeSortMode::NameAscending => default_with_folders_first(),
        TreeSortMode::NameDescending => {
            let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
            let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
            b_folder
                .cmp(&a_folder)
                .then_with(|| name_ascending().reverse())
        }
        TreeSortMode::ModifiedNewest => {
            let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
            let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
            b_folder
                .cmp(&a_folder)
                .then_with(|| b.modified.cmp(&a.modified))
                .then_with(name_ascending)
        }
        TreeSortMode::ModifiedOldest => {
            let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
            let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
            b_folder
                .cmp(&a_folder)
                .then_with(|| a.modified.cmp(&b.modified))
                .then_with(name_ascending)
        }
        TreeSortMode::CreatedNewest => {
            let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
            let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
            b_folder
                .cmp(&a_folder)
                .then_with(|| b.created.cmp(&a.created))
                .then_with(name_ascending)
        }
        TreeSortMode::CreatedOldest => {
            let a_folder = matches!(&a.kind, VaultNodeKind::Folder);
            let b_folder = matches!(&b.kind, VaultNodeKind::Folder);
            b_folder
                .cmp(&a_folder)
                .then_with(|| a.created.cmp(&b.created))
                .then_with(name_ascending)
        }
    }
}

fn compare_flat_nodes(
    a: &VaultNode,
    b: &VaultNode,
    sort_mode: TreeSortMode,
    manual_rank: &HashMap<&str, usize>,
) -> Ordering {
    let name_ascending = || {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.relative_path.0.cmp(&b.relative_path.0))
    };
    match sort_mode {
        TreeSortMode::Manual => manual_rank
            .get(a.relative_path.0.as_str())
            .copied()
            .unwrap_or(usize::MAX)
            .cmp(
                &manual_rank
                    .get(b.relative_path.0.as_str())
                    .copied()
                    .unwrap_or(usize::MAX),
            )
            .then_with(name_ascending),
        TreeSortMode::NameAscending => name_ascending(),
        TreeSortMode::NameDescending => name_ascending().reverse(),
        TreeSortMode::ModifiedNewest => b.modified.cmp(&a.modified).then_with(name_ascending),
        TreeSortMode::ModifiedOldest => a.modified.cmp(&b.modified).then_with(name_ascending),
        TreeSortMode::CreatedNewest => b.created.cmp(&a.created).then_with(name_ascending),
        TreeSortMode::CreatedOldest => a.created.cmp(&b.created).then_with(name_ascending),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            created: None,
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

    #[test]
    fn manual_order_can_put_files_before_folders_without_changing_hierarchy() {
        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([
                node(1, "a-folder", true, None),
                node(2, "a.md", false, None),
                node(3, "b.md", false, None),
            ]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let manual = [
            VaultRelativePath("b.md".into()),
            VaultRelativePath("a-folder".into()),
            VaultRelativePath("a.md".into()),
        ];
        let rows =
            visible_rows_with_manual_order(&tree, &HashSet::new(), TreeSortMode::Manual, &manual);
        assert_eq!(
            rows.iter()
                .map(|row| row.node.name.as_str())
                .collect::<Vec<_>>(),
            vec!["b.md", "a-folder", "a.md"]
        );
        assert_eq!(
            ordered_paths(&tree, TreeSortMode::Manual, &manual),
            manual.to_vec()
        );
    }

    #[test]
    fn created_time_sorting_is_available_to_tree_and_flat_views() {
        let mut older = node(1, "older.md", false, None);
        older.created = Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(10));
        let mut newer = node(2, "newer.md", false, None);
        newer.created = Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(20));
        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([older, newer]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };

        let tree_rows = visible_rows(&tree, &HashSet::new(), TreeSortMode::CreatedNewest);
        assert_eq!(
            tree_rows
                .iter()
                .map(|row| row.node.name.as_str())
                .collect::<Vec<_>>(),
            vec!["newer.md", "older.md"]
        );
        assert_eq!(
            ordered_flat_file_paths(&tree, TreeSortMode::CreatedOldest, &[]),
            vec![
                VaultRelativePath("older.md".into()),
                VaultRelativePath("newer.md".into()),
            ]
        );
    }

    #[test]
    fn flat_files_ignore_folders_and_have_independent_manual_order() {
        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([
                node(1, "folder", true, None),
                node(2, "a.md", false, None),
                node(3, "b.md", false, None),
            ]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let manual = [
            VaultRelativePath("b.md".into()),
            VaultRelativePath("a.md".into()),
        ];
        assert_eq!(
            ordered_flat_file_paths(&tree, TreeSortMode::Manual, &manual),
            manual.to_vec()
        );
    }

    #[test]
    fn the_flat_list_is_notes_only_and_leaves_images_to_the_tree() {
        // An image in the flat list was noise: no body, no preview line, nothing the two-line
        // row could say. The tree is the surface that shows (and previews) it.
        let mut picture = node(4, "picture.png", false, None);
        picture.kind = VaultNodeKind::Image(inkvault_core::vault::ImageKind::Png);
        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([node(1, "a.md", false, None), picture]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let names = flat_files_with_manual_order(&tree, TreeSortMode::NameAscending, &[])
            .into_iter()
            .map(|node| node.name)
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["a.md"]);
        // The tree's own ordering still sees the image: the exclusion is the flat view's choice,
        // not the snapshot's.
        assert_eq!(
            ordered_paths(&tree, TreeSortMode::NameAscending, &[]).len(),
            2
        );
    }

    #[test]
    fn name_filter_finds_a_match_inside_collapsed_folders_and_keeps_its_ancestors() {
        let mut folder = node(10, "folder", true, None);
        folder.relative_path = VaultRelativePath("folder".into());
        let mut inner = node(12, "inner", true, None);
        inner.parent = Some(FileId(10));
        inner.relative_path = VaultRelativePath("folder/inner".into());
        let mut target = node(13, "Target.md", false, None);
        target.parent = Some(FileId(12));
        target.relative_path = VaultRelativePath("folder/inner/Target.md".into());
        let mut other = node(14, "other.md", false, None);
        other.parent = Some(FileId(12));
        other.relative_path = VaultRelativePath("folder/inner/other.md".into());

        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([folder, inner, target, other]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        // Nothing is expanded: the filter has to reach a match the tree is not currently showing.
        let rows = matching_rows_with_manual_order(
            &tree,
            &HashSet::new(),
            TreeSortMode::NameAscending,
            &[],
            "target",
        );
        assert_eq!(
            rows.iter()
                .map(|row| (row.node.relative_path.0.as_str(), row.depth, row.expanded))
                .collect::<Vec<_>>(),
            vec![
                ("folder", 0, true),
                ("folder/inner", 1, true),
                ("folder/inner/Target.md", 2, false),
            ]
        );
    }

    #[test]
    fn a_folder_kept_only_by_its_own_name_shows_no_children() {
        let mut folder = node(10, "notes", true, None);
        folder.relative_path = VaultRelativePath("notes".into());
        let mut child = node(11, "unrelated.md", false, None);
        child.parent = Some(FileId(10));
        child.relative_path = VaultRelativePath("notes/unrelated.md".into());

        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([folder, child]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let rows = matching_rows_with_manual_order(
            &tree,
            &HashSet::new(),
            TreeSortMode::NameAscending,
            &[],
            "notes",
        );
        assert_eq!(
            rows.iter()
                .map(|row| (row.node.name.as_str(), row.expanded))
                .collect::<Vec<_>>(),
            vec![("notes", false)]
        );
    }

    #[test]
    fn an_empty_filter_is_the_ordinary_projection() {
        let mut folder = node(10, "folder", true, None);
        folder.relative_path = VaultRelativePath("folder".into());
        let mut child = node(11, "note.md", false, None);
        child.parent = Some(FileId(10));
        child.relative_path = VaultRelativePath("folder/note.md".into());

        let tree = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from([folder, child]),
            root_children: Arc::from([]),
            unsupported: Arc::from([]),
        };
        let plain = visible_rows_with_manual_order(
            &tree,
            &HashSet::new(),
            TreeSortMode::NameAscending,
            &[],
        );
        let filtered = matching_rows_with_manual_order(
            &tree,
            &HashSet::new(),
            TreeSortMode::NameAscending,
            &[],
            "   ",
        );
        assert_eq!(
            filtered
                .iter()
                .map(|row| row.node.relative_path.0.clone())
                .collect::<Vec<_>>(),
            plain
                .iter()
                .map(|row| row.node.relative_path.0.clone())
                .collect::<Vec<_>>(),
        );
        assert_eq!(
            filtered.len(),
            1,
            "a collapsed child stays hidden when there is nothing to filter by"
        );
    }

    #[test]
    fn manual_drop_position_is_direction_independent() {
        let a = VaultRelativePath("a.md".into());
        let b = VaultRelativePath("b.md".into());
        let c = VaultRelativePath("c.md".into());
        let d = VaultRelativePath("d.md".into());

        let mut down = vec![a.clone(), b.clone(), c.clone(), d.clone()];
        assert!(move_manual_path_before(&mut down, &b, &d));
        assert_eq!(down, vec![a.clone(), c.clone(), b.clone(), d.clone()]);

        let mut up = vec![a.clone(), b.clone(), c.clone(), d.clone()];
        assert!(move_manual_path_before(&mut up, &d, &b));
        assert_eq!(up, vec![a, d, b, c]);
    }

    /// The tree's format badge names every image container this build knows, and nothing else.
    ///
    /// The reader's report was specifically about pictures: a folder and a note are not formats, and
    /// an extension chip beside either would be a second, weaker kind of name. `JPG` rather than
    /// `JPEG` is what the row shows for both `.jpg` and `.jpeg`.
    #[test]
    fn image_rows_name_their_container_and_other_rows_do_not() {
        assert_eq!(
            image_format_label(&VaultNodeKind::Image(ImageKind::Png)),
            Some("PNG")
        );
        assert_eq!(
            image_format_label(&VaultNodeKind::Image(ImageKind::Jpeg)),
            Some("JPG")
        );
        assert_eq!(
            image_format_label(&VaultNodeKind::Image(ImageKind::Webp)),
            Some("WEBP")
        );
        assert_eq!(
            image_format_label(&VaultNodeKind::Image(ImageKind::Gif)),
            Some("GIF")
        );
        assert_eq!(
            image_format_label(&VaultNodeKind::Image(ImageKind::Svg)),
            Some("SVG")
        );
        assert_eq!(image_format_label(&VaultNodeKind::Markdown), None);
        assert_eq!(image_format_label(&VaultNodeKind::Folder), None);
    }
}
