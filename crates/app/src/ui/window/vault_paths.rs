//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use vault_paths::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// The vault selector's normal entries: the active vault first, then every known vault newest-first.
///
/// The timestamps decide the order (iteration 117, item 7). A vault with no timestamp — a settings
/// file written before the map existed, or a path only the launcher knows — keeps its position in
/// `recent_vaults`, which has always been newest-first. Sorting is stable, so equal timestamps do not
/// invent an order. The active vault is always first: it is, by definition, the vault opened last,
/// and a missing stamp must not push it under an older one.
pub(super) fn ordered_vault_entries(
    active: &Path,
    recent: &[PathBuf],
    opened: &HashMap<PathBuf, u64>,
) -> Vec<PathBuf> {
    let mut rest = Vec::<PathBuf>::new();
    for path in recent {
        if path != active && !rest.iter().any(|known| known == path) {
            rest.push(path.clone());
        }
    }
    rest.sort_by(|left, right| {
        let left_opened = opened.get(left).copied().unwrap_or(0);
        let right_opened = opened.get(right).copied().unwrap_or(0);
        right_opened.cmp(&left_opened)
    });
    let mut ordered = Vec::with_capacity(rest.len() + 1);
    ordered.push(active.to_path_buf());
    ordered.extend(rest);
    ordered
}

pub(super) fn path_is_within(path: &VaultRelativePath, parent: &VaultRelativePath) -> bool {
    path.0.strip_prefix(&parent.0).is_ok()
}

pub(super) fn rename_target_relative_path(
    source: &VaultRelativePath,
    new_stem: &str,
    is_file: bool,
) -> VaultRelativePath {
    let target_name = if is_file {
        source.0.extension().map_or_else(
            || new_stem.to_owned(),
            |extension| format!("{new_stem}.{extension}"),
        )
    } else {
        new_stem.to_owned()
    };
    VaultRelativePath(source.0.with_file_name(target_name))
}

pub(super) fn watcher_echo_matches_known_rename(
    deltas: &[VaultDelta],
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> bool {
    let saw_deleted_root = deltas
        .iter()
        .any(|delta| matches!(delta, VaultDelta::Deleted { path, .. } if path == from));
    let saw_created_root = deltas
        .iter()
        .any(|delta| matches!(delta, VaultDelta::Created(observation) if &observation.path == to));
    saw_deleted_root && saw_created_root
}

pub(super) fn rewritten_relative_path(
    path: &VaultRelativePath,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> Option<VaultRelativePath> {
    let suffix = path.0.strip_prefix(&from.0).ok()?;
    Some(if suffix.as_str().is_empty() {
        to.clone()
    } else {
        VaultRelativePath(to.0.join(suffix))
    })
}

pub(super) fn is_markdown_path(path: &inkvault_core::VaultRelativePath) -> bool {
    path.0
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_entries_are_newest_first_with_the_active_vault_at_the_top() {
        let active = PathBuf::from("/vault/active");
        let recent = vec![
            active.clone(),
            PathBuf::from("/vault/older"),
            PathBuf::from("/vault/newer"),
        ];
        let mut opened = HashMap::new();
        opened.insert(PathBuf::from("/vault/older"), 10);
        opened.insert(PathBuf::from("/vault/newer"), 30);

        assert_eq!(
            ordered_vault_entries(&active, &recent, &opened),
            vec![
                active,
                PathBuf::from("/vault/newer"),
                PathBuf::from("/vault/older")
            ]
        );
    }

    #[test]
    fn vault_entries_without_timestamps_keep_the_recent_order() {
        let active = PathBuf::from("/vault/active");
        let recent = vec![
            active.clone(),
            PathBuf::from("/vault/second"),
            PathBuf::from("/vault/third"),
        ];

        assert_eq!(
            ordered_vault_entries(&active, &recent, &HashMap::new()),
            vec![
                active,
                PathBuf::from("/vault/second"),
                PathBuf::from("/vault/third")
            ]
        );
    }
}
