use inkvault_core::{
    FileId, SourceOffset, VaultRelativePath,
    links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink},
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
fn external_link_at_is_the_complement_of_the_vault_link_lookup() {
    let source = concat!(
        "See [[Folder/Note|alias]], [other](../Other.md), ",
        "[web](https://example.com), [mail](mailto:someone@example.com) ",
        "and [anchor](#heading)."
    );
    // A scheme the system link handler can open is returned as the destination itself.
    assert_eq!(
        external_link_at(source, SourceOffset(source.find("web").unwrap())).as_deref(),
        Some("https://example.com")
    );
    assert_eq!(
        external_link_at(source, SourceOffset(source.find("mail").unwrap())).as_deref(),
        Some("mailto:someone@example.com")
    );
    // A vault path and a same-note fragment are not URLs, and a wikilink is not Markdown syntax at
    // all, so none of them is handed to the launcher.
    assert!(external_link_at(source, SourceOffset(source.find("other").unwrap())).is_none());
    assert!(external_link_at(source, SourceOffset(source.find("anchor").unwrap())).is_none());
    assert!(external_link_at(source, SourceOffset(source.find("alias").unwrap())).is_none());
}

#[test]
fn external_link_at_refuses_schemes_that_are_not_web_destinations() {
    // A launcher handed `javascript:` or `data:` is an execution primitive, and `file:` is a
    // disclosure one. Only a scheme this module names explicitly may be opened, so the check is a
    // positive list rather than "anything the vault resolver rejected".
    for destination in [
        "javascript:alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "file:///etc/passwd",
        "obsidian://open?vault=x",
        "vbscript:msgbox(1)",
    ] {
        let source = format!("[x]({destination})");
        assert!(
            external_link_at(&source, SourceOffset(1)).is_none(),
            "{destination} must not reach the system link handler"
        );
    }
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
