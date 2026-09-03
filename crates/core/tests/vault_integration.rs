use inkvault_core::{VaultRoot, vault::{VaultNodeKind, ensure_metadata, scan_vault}};
use std::fs;

#[test]
fn first_open_creates_metadata_and_scanner_ignores_it() {
    let temp = tempfile::tempdir().expect("tempdir");
    fs::write(temp.path().join("a.md"), "# A").expect("write note");
    fs::write(temp.path().join("x.png"), b"not decoded by scanner").expect("write image");
    let root = VaultRoot::open(temp.path()).expect("vault");

    ensure_metadata(&root.native, "0.1.0").expect("metadata");
    let tree = scan_vault(&root, 1).expect("scan");

    assert!(tree.nodes.iter().any(|n| matches!(n.kind, VaultNodeKind::Markdown)));
    assert!(tree.nodes.iter().any(|n| matches!(n.kind, VaultNodeKind::Image(_))));
    assert!(!tree.nodes.iter().any(|n| n.relative_path.0.as_str().starts_with(".inkvault")));
    assert!(temp.path().join(".inkvault/vault.json").is_file());
}

#[test]
fn metadata_is_not_required_to_read_notes() {
    let temp = tempfile::tempdir().expect("tempdir");
    fs::write(temp.path().join("note.md"), "portable source").expect("write note");
    let root = VaultRoot::open(temp.path()).expect("vault");
    ensure_metadata(&root.native, "0.1.0").expect("metadata");
    fs::remove_dir_all(temp.path().join(".inkvault")).expect("remove metadata");

    let tree = scan_vault(&root, 2).expect("scan without metadata");
    let note = tree.nodes.iter().find(|node| matches!(node.kind, VaultNodeKind::Markdown)).expect("note remains discoverable");
    assert_eq!(note.name, "note.md");
    assert_eq!(fs::read_to_string(temp.path().join("note.md")).unwrap(), "portable source");
}
