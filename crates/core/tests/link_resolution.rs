use inkvault_core::{
    FileId, SourceOffset, VaultRelativePath,
    links::{LinkResolution, internal_link_at, resolve_wikilink},
    vault::{VaultNode, VaultNodeFlags, VaultNodeKind, VaultTreeSnapshot},
};
use std::sync::Arc;

fn note(id: u64, path: &str) -> VaultNode {
    VaultNode {
        id: FileId(id),
        parent: None,
        name: path.rsplit('/').next().unwrap_or(path).to_owned(),
        relative_path: VaultRelativePath(path.into()),
        kind: VaultNodeKind::Markdown,
        flags: VaultNodeFlags::None,
        created: None,
        modified: None,
        size: 0,
    }
}

fn tree(nodes: Vec<VaultNode>) -> VaultTreeSnapshot {
    VaultTreeSnapshot {
        version: 1,
        nodes: Arc::from(nodes),
        root_children: Arc::from([]),
        unsupported: Arc::from([]),
    }
}

#[test]
fn internal_link_at_finds_wikilinks_and_markdown_links_but_not_external_urls() {
    let source = "See [[Folder/Note|alias]] and [other](../Other.md). [web](https://example.com)";
    let wiki = internal_link_at(source, SourceOffset(source.find("alias").unwrap())).expect("wiki");
    assert_eq!(wiki.target, "Folder/Note");
    let md = internal_link_at(source, SourceOffset(source.find("other").unwrap())).expect("md");
    assert_eq!(md.target, "../Other.md");
    assert!(internal_link_at(source, SourceOffset(source.find("web").unwrap())).is_none());
}

#[test]
fn sibling_resolution_wins_before_global_stem_ambiguity() {
    let tree = tree(vec![note(1, "A/Note.md"), note(2, "B/Note.md")]);
    let current = VaultRelativePath("A/Current.md".into());
    assert_eq!(
        resolve_wikilink(&tree, &current, "Note"),
        LinkResolution::Resolved(FileId(1))
    );
    assert_eq!(
        resolve_wikilink(&tree, &current, "/B/Note.md"),
        LinkResolution::Resolved(FileId(2))
    );
}
