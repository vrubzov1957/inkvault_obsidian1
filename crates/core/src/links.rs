use crate::{
    FileId, VaultRelativePath,
    vault::{VaultNodeKind, VaultTreeSnapshot},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkResolution {
    Resolved(FileId),
    Ambiguous(Vec<FileId>),
    Missing,
}

#[must_use]
pub fn resolve_wikilink(
    tree: &VaultTreeSnapshot,
    current: &VaultRelativePath,
    raw_target: &str,
) -> LinkResolution {
    let target = raw_target
        .split(['#', '^'])
        .next()
        .unwrap_or(raw_target)
        .trim();
    if target.is_empty() {
        return LinkResolution::Missing;
    }
    let normalized = target.strip_suffix(".md").unwrap_or(target);

    if normalized.contains('/') {
        let mut path = current
            .0
            .parent()
            .map_or_else(camino::Utf8PathBuf::new, ToOwned::to_owned);
        path.push(normalized);
        path.set_extension("md");
        if let Some(node) = tree
            .nodes
            .iter()
            .find(|n| matches!(n.kind, VaultNodeKind::Markdown) && n.relative_path.0 == path)
        {
            return LinkResolution::Resolved(node.id);
        }
    }

    let mut matches = tree
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, VaultNodeKind::Markdown))
        .filter(|node| {
            node.relative_path
                .0
                .file_stem()
                .is_some_and(|stem| stem == normalized)
        })
        .map(|node| node.id)
        .collect::<Vec<_>>();
    matches.sort_by_key(|id| id.0);
    match matches.len() {
        0 => LinkResolution::Missing,
        1 => LinkResolution::Resolved(matches[0]),
        _ => LinkResolution::Ambiguous(matches),
    }
}
