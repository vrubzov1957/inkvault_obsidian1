use super::scan::scan_vault_preserving_ids;
use super::{VaultDelta, VaultTreeSnapshot};
use crate::{CoreResult, FileId, VaultRelativePath, VaultRoot};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub fn full_reconcile(
    root: &VaultRoot,
    previous: &VaultTreeSnapshot,
) -> CoreResult<(VaultTreeSnapshot, Vec<VaultDelta>)> {
    let next = scan_vault_preserving_ids(root, previous.version.wrapping_add(1), Some(previous))?;
    let deltas = diff_snapshots(previous, &next, &[]);
    Ok((next, deltas))
}

/// Reconciles a filesystem rename initiated by InkVault while preserving logical file identities.
///
/// A plain path-based rescan cannot infer that `from` and `to` are the same entry and would model
/// the operation as delete+create. The caller has authoritative knowledge of the rename operation,
/// so this narrow reconcile path carries that identity through the renamed subtree and emits
/// `VaultDelta::Renamed` entries instead.
pub fn full_reconcile_after_rename(
    root: &VaultRoot,
    previous: &VaultTreeSnapshot,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> CoreResult<(VaultTreeSnapshot, Vec<VaultDelta>)> {
    let scanned =
        scan_vault_preserving_ids(root, previous.version.wrapping_add(1), Some(previous))?;
    let (next, renames) = preserve_known_rename(previous, scanned, from, to);
    let deltas = diff_snapshots(previous, &next, &renames);
    Ok((next, deltas))
}

/// Reinterprets a scanner-produced delete/create echo for a rename that InkVault already knows
/// it initiated. This is the watcher-side companion to `full_reconcile_after_rename`: it accepts
/// an already-scanned snapshot, restores stable logical identities through the renamed subtree,
/// and recomputes deltas as `Renamed` instead of `Deleted + Created`.
#[must_use]
pub fn reconcile_snapshot_after_known_rename(
    previous: &VaultTreeSnapshot,
    scanned: VaultTreeSnapshot,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> (VaultTreeSnapshot, Vec<VaultDelta>) {
    let (next, renames) = preserve_known_rename(previous, scanned, from, to);
    let deltas = diff_snapshots(previous, &next, &renames);
    (next, deltas)
}

fn preserve_known_rename(
    previous: &VaultTreeSnapshot,
    scanned: VaultTreeSnapshot,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> (
    VaultTreeSnapshot,
    Vec<(FileId, VaultRelativePath, VaultRelativePath)>,
) {
    let previous_by_path = previous
        .nodes
        .iter()
        .map(|node| (node.relative_path.clone(), node.id))
        .collect::<HashMap<_, _>>();
    let mut id_remap = HashMap::new();
    let mut renames = Vec::new();

    for node in scanned.nodes.iter() {
        let Some(old_path) = path_before_known_rename(&node.relative_path, from, to) else {
            continue;
        };
        let Some(old_id) = previous_by_path.get(&old_path).copied() else {
            continue;
        };
        id_remap.insert(node.id, old_id);
        renames.push((old_id, old_path, node.relative_path.clone()));
    }

    let nodes = scanned
        .nodes
        .iter()
        .cloned()
        .map(|mut node| {
            node.id = id_remap.get(&node.id).copied().unwrap_or(node.id);
            node.parent = node
                .parent
                .map(|parent| id_remap.get(&parent).copied().unwrap_or(parent));
            node
        })
        .collect::<Vec<_>>();
    let root_children = scanned
        .root_children
        .iter()
        .map(|id| id_remap.get(id).copied().unwrap_or(*id))
        .collect::<Vec<_>>();

    renames.sort_by(|a, b| a.1.0.cmp(&b.1.0));
    (
        VaultTreeSnapshot {
            version: scanned.version,
            nodes: Arc::from(nodes),
            root_children: Arc::from(root_children),
            unsupported: scanned.unsupported,
        },
        renames,
    )
}

fn path_before_known_rename(
    current: &VaultRelativePath,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> Option<VaultRelativePath> {
    let suffix = current.0.strip_prefix(&to.0).ok()?;
    if suffix.as_str().is_empty() {
        return Some(from.clone());
    }
    Some(VaultRelativePath(from.0.join(suffix)))
}

/// Diff two backend-produced logical snapshots without assuming that either one has native paths.
/// Storage adapters and polling watchers use this instead of rescanning the container as a plain
/// filesystem directory.
pub fn diff_vault_snapshots(
    previous: &VaultTreeSnapshot,
    next: &VaultTreeSnapshot,
) -> Vec<VaultDelta> {
    diff_snapshots(previous, next, &[])
}

fn diff_snapshots(
    previous: &VaultTreeSnapshot,
    next: &VaultTreeSnapshot,
    renames: &[(FileId, VaultRelativePath, VaultRelativePath)],
) -> Vec<VaultDelta> {
    let old = previous
        .nodes
        .iter()
        .map(|n| (n.relative_path.clone(), n))
        .collect::<HashMap<_, _>>();
    let new = next
        .nodes
        .iter()
        .map(|n| (n.relative_path.clone(), n))
        .collect::<HashMap<_, _>>();
    let renamed_from = renames
        .iter()
        .map(|(_, from, _)| from.clone())
        .collect::<HashSet<_>>();
    let renamed_to = renames
        .iter()
        .map(|(_, _, to)| to.clone())
        .collect::<HashSet<_>>();

    let mut deltas = renames
        .iter()
        .map(|(file_id, from, to)| VaultDelta::Renamed {
            file_id: Some(*file_id),
            from: from.clone(),
            to: to.clone(),
        })
        .collect::<Vec<_>>();

    for (path, node) in &new {
        if renamed_to.contains(path) {
            continue;
        }
        if let Some(old_node) = old.get(path) {
            if old_node.created != node.created
                || old_node.modified != node.modified
                || old_node.size != node.size
            {
                deltas.push(VaultDelta::Changed(super::model::FileObservation {
                    path: path.clone(),
                    created: node.created,
                    modified: node.modified,
                    size: node.size,
                }));
            }
        } else {
            deltas.push(VaultDelta::Created(super::model::FileObservation {
                path: path.clone(),
                created: node.created,
                modified: node.modified,
                size: node.size,
            }));
        }
    }
    for (path, node) in &old {
        if renamed_from.contains(path) {
            continue;
        }
        if !new.contains_key(path) {
            deltas.push(VaultDelta::Deleted {
                file_id: Some(node.id),
                path: path.clone(),
            });
        }
    }
    deltas
}

#[cfg(test)]
mod known_rename_tests {
    use super::*;
    use crate::vault::{VaultNode, VaultNodeFlags, VaultNodeKind};
    use std::sync::Arc;

    fn node(id: u64, path: &str) -> VaultNode {
        VaultNode {
            id: FileId(id),
            parent: None,
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            relative_path: VaultRelativePath(path.into()),
            kind: VaultNodeKind::Markdown,
            flags: VaultNodeFlags::None,
            created: None,
            modified: None,
            size: 1,
        }
    }

    #[test]
    fn watcher_delete_create_echo_becomes_stable_rename() {
        let previous = VaultTreeSnapshot {
            version: 1,
            nodes: Arc::from(vec![node(7, "old.md")]),
            root_children: Arc::from(vec![FileId(7)]),
            unsupported: Arc::from([]),
        };
        let scanned = VaultTreeSnapshot {
            version: 2,
            nodes: Arc::from(vec![node(99, "new.md")]),
            root_children: Arc::from(vec![FileId(99)]),
            unsupported: Arc::from([]),
        };
        let from = VaultRelativePath("old.md".into());
        let to = VaultRelativePath("new.md".into());
        let (next, deltas) = reconcile_snapshot_after_known_rename(&previous, scanned, &from, &to);
        assert_eq!(next.by_path(&to).map(|node| node.id), Some(FileId(7)));
        assert!(matches!(
            deltas.as_slice(),
            [VaultDelta::Renamed { file_id: Some(FileId(7)), from: actual_from, to: actual_to }]
                if actual_from == &from && actual_to == &to
        ));
    }
}
