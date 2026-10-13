//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use vault_paths::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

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
