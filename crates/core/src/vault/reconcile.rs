use super::scan::scan_vault_preserving_ids;
use super::{VaultDelta, VaultTreeSnapshot};
use crate::{CoreResult, VaultRoot};
use std::collections::HashMap;

pub fn full_reconcile(
    root: &VaultRoot,
    previous: &VaultTreeSnapshot,
) -> CoreResult<(VaultTreeSnapshot, Vec<VaultDelta>)> {
    let next = scan_vault_preserving_ids(root, previous.version.wrapping_add(1), Some(previous))?;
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
    let mut deltas = Vec::new();
    for (path, node) in &new {
        if let Some(old_node) = old.get(path) {
            if old_node.modified != node.modified || old_node.size != node.size {
                deltas.push(VaultDelta::Changed(super::model::FileObservation {
                    path: path.clone(),
                    modified: node.modified,
                    size: node.size,
                }));
            }
        } else {
            deltas.push(VaultDelta::Created(super::model::FileObservation {
                path: path.clone(),
                modified: node.modified,
                size: node.size,
            }));
        }
    }
    for (path, node) in &old {
        if !new.contains_key(path) {
            deltas.push(VaultDelta::Deleted {
                file_id: Some(node.id),
                path: path.clone(),
            });
        }
    }
    Ok((next, deltas))
}
