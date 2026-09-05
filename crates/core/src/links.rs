use crate::{
    FileId, SourceOffset, VaultRelativePath,
    markdown::wikilink::scan_wikilinks,
    vault::{VaultNodeKind, VaultTreeSnapshot},
};
use regex::Regex;
use std::{ops::Range, sync::OnceLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkResolution {
    Resolved(FileId),
    Ambiguous(Vec<FileId>),
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InternalLink {
    pub source_range: Range<SourceOffset>,
    pub target: String,
}

/// Return an internal Markdown/wikilink containing `offset`.
///
/// This intentionally recognizes only the MVP link forms rendered by the display map. External
/// schemes and same-note `#fragment` links are excluded because navigation here is vault-file
/// navigation rather than browser launching or heading scrolling.
#[must_use]
pub fn internal_link_at(source: &str, offset: SourceOffset) -> Option<InternalLink> {
    if let Some(link) = scan_wikilinks(source)
        .into_iter()
        .find(|link| offset.0 >= link.source_range.start.0 && offset.0 < link.source_range.end.0)
    {
        return Some(InternalLink {
            source_range: link.source_range,
            target: link.target,
        });
    }

    static MARKDOWN_LINK: OnceLock<Regex> = OnceLock::new();
    let re = MARKDOWN_LINK.get_or_init(|| {
        Regex::new(r"(?m)(^|[^!])\[([^\]\n]*)\]\(([^)\n]+)\)").expect("markdown link regex")
    });
    re.captures_iter(source).find_map(|capture| {
        let whole = capture.get(0)?;
        let prefix = capture.get(1)?;
        let syntax_start = whole.start() + prefix.as_str().len();
        let syntax_end = whole.end();
        if offset.0 < syntax_start || offset.0 >= syntax_end {
            return None;
        }
        let raw_target = capture.get(3)?.as_str().trim();
        let target = normalize_markdown_destination(raw_target)?;
        is_internal_target(&target).then_some(InternalLink {
            source_range: SourceOffset(syntax_start)..SourceOffset(syntax_end),
            target,
        })
    })
}

fn normalize_markdown_destination(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let destination = if let Some(rest) = raw.strip_prefix('<') {
        rest.split_once('>')?.0
    } else {
        // MVP accepts the common `path.md "optional title"` form without trying to become a
        // second CommonMark parser. The syntax worker remains authoritative for presentation.
        raw.split_ascii_whitespace().next()?
    };
    let destination = destination.replace("%20", " ");
    (!destination.is_empty()).then_some(destination)
}

fn is_internal_target(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    !target.starts_with('#')
        && !lower.starts_with("http://")
        && !lower.starts_with("https://")
        && !lower.starts_with("mailto:")
        && !lower.starts_with("file:")
        && !lower.starts_with("obsidian:")
        && !lower.starts_with("data:")
        && !lower.starts_with("javascript:")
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

    // Prefer a path relative to the current note (or vault root for `/foo`). This matters even
    // for `[[Note]]`: two folders can contain the same stem, while a sibling should resolve
    // deterministically before falling back to global stem matching.
    if let Some(path) = relative_markdown_path(current, normalized)
        && let Some(node) = tree
            .nodes
            .iter()
            .find(|n| matches!(n.kind, VaultNodeKind::Markdown) && n.relative_path.0 == path)
    {
        return LinkResolution::Resolved(node.id);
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

fn relative_markdown_path(
    current: &VaultRelativePath,
    target: &str,
) -> Option<camino::Utf8PathBuf> {
    let absolute = target.starts_with('/');
    let mut parts = if absolute {
        Vec::<String>::new()
    } else {
        current
            .0
            .parent()
            .map(|parent| {
                parent
                    .as_str()
                    .split('/')
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    for component in target.trim_start_matches('/').split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            value => parts.push(value.to_owned()),
        }
    }
    if parts.is_empty() {
        return None;
    }
    let mut path = camino::Utf8PathBuf::new();
    for part in parts {
        path.push(part);
    }
    if path.extension().is_none() {
        path.set_extension("md");
    }
    Some(path)
}
